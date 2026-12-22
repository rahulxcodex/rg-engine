//! Pre-replication Watchdog knowledge state machine: individual sight, 18 m / 30-tick
//! team-mark streak, 75 s coarse hint, 120 s exact reveal, and unified 14-surface disclosure
//! filter (`docs/logic/17.3`).

use rg_core::{GrantRevision, RegionId, SeatId, TeamId};
use std::collections::{BTreeMap, BTreeSet};

/// Active offset at which enemies receive a coarse hint zone (`75 s` at `60 Hz`).
pub const HINT_ZONE_OFFSET_TICKS: u64 = 4_500;
/// Active offset at which both teams receive exact reveals (`120 s` at `60 Hz`).
pub const EXACT_REVEAL_OFFSET_TICKS: u64 = 7_200;
/// Maximum distance in meters for earning the persistent team marker.
pub const TEAM_MARK_MAX_RANGE_M: f32 = 18.0;
/// Consecutive qualifying ticks (`0.5 s` at `60 Hz`) needed to earn a persistent team marker.
pub const TEAM_MARK_STREAK_TICKS: u32 = 30;

/// All 14 disclosure surfaces governed together by Watchdog secrecy policy (`docs/logic/17.3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DisclosureSurface {
    /// World transform.
    Transform,
    /// Remaining health bar.
    Health,
    /// Exact audio cue.
    ExactAudio,
    /// Exact subtitle/caption cue.
    Captions,
    /// Hit confirmation feedback.
    HitResponse,
    /// Projected shadow.
    Shadows,
    /// Reflection probe contribution.
    Reflections,
    /// Impact/idle particles.
    Particles,
    /// Team ping target.
    Pings,
    /// Minimap icon.
    Minimap,
    /// Spectator camera view (inherits selected teammate only, never union!).
    SpectatorView,
    /// Bot perception feed.
    BotFeed,
    /// Debug/trace output.
    DebugOutput,
    /// Reconnect baseline state.
    ReconnectState,
}

impl DisclosureSurface {
    /// Complete list of all 14 unified disclosure surfaces.
    pub const ALL: [Self; 14] = [
        Self::Transform,
        Self::Health,
        Self::ExactAudio,
        Self::Captions,
        Self::HitResponse,
        Self::Shadows,
        Self::Reflections,
        Self::Particles,
        Self::Pings,
        Self::Minimap,
        Self::SpectatorView,
        Self::BotFeed,
        Self::DebugOutput,
        Self::ReconnectState,
    ];
}

/// Permitted precision for an opposing team's objective on one viewer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectiveKnowledge {
    /// Completely hidden; only public candidate sockets exist.
    Hidden,
    /// Coarse hint zone containing multiple possible sockets.
    CoarseZone(RegionId),
    /// Exact location permitted (owner, current direct sight, team marker, or 120 s reveal).
    Exact,
}

/// Per-objective knowledge tracker enforcing `17.3` rules identically across all 14 surfaces.
#[derive(Debug, Clone)]
pub struct ObjectiveKnowledgeTracker {
    /// Team owning the hidden objective.
    pub owner_team: TeamId,
    /// Coarse region containing the selected socket (only revealed at offset `4,500`!).
    pub hint_region: RegionId,
    /// Monotonic grant revision bumped on every change.
    pub grant_revision: GrantRevision,
    /// Persistent attacking-team marker earned after 30 consecutive ticks within 18 m.
    pub team_marked: bool,
    /// Timed exact reveal active at offset `7,200`.
    pub exact_revealed: bool,
    /// Timed coarse hint active at offset `4,500`.
    pub hint_active: bool,
    /// Individual current sight grants (cleared immediately on lost sight!).
    current_sight: BTreeSet<SeatId>,
    /// Consecutive qualifying sight ticks `(<= 18 m)` per observer seat.
    streaks: BTreeMap<SeatId, u32>,
    last_sight_tick: Option<u64>,
}

impl ObjectiveKnowledgeTracker {
    /// Creates a fresh tracker at the start of active round time.
    pub const fn new(owner_team: TeamId, hint_region: RegionId) -> Self {
        Self {
            owner_team,
            hint_region,
            grant_revision: GrantRevision(1),
            team_marked: false,
            exact_revealed: false,
            hint_active: false,
            current_sight: BTreeSet::new(),
            streaks: BTreeMap::new(),
            last_sight_tick: None,
        }
    }

    /// Updates timed disclosures at `active_offset` (`4,500` hint, `7,200` exact reveal).
    pub fn update_timers(&mut self, active_offset: u64) {
        if active_offset >= HINT_ZONE_OFFSET_TICKS && !self.hint_active {
            self.hint_active = true;
            self.grant_revision.0 = self.grant_revision.0.saturating_add(1);
        }
        if active_offset >= EXACT_REVEAL_OFFSET_TICKS && !self.exact_revealed {
            self.exact_revealed = true;
            self.grant_revision.0 = self.grant_revision.0.saturating_add(1);
        }
    }

    /// Commits the post-motion sight samples of all opposing seats for one active tick.
    ///
    /// Offsets `10..=38` yield 29 ticks (no mark); holding through `39` yields 30 (persistent mark!).
    /// Leaving 18 m range resets streak even while visible.
    pub fn record_sight_tick(&mut self, active_offset: u64, samples: &[(SeatId, bool, f32)]) {
        if self
            .last_sight_tick
            .is_some_and(|tick| tick >= active_offset)
        {
            return;
        }
        if self.last_sight_tick.and_then(|tick| tick.checked_add(1)) != Some(active_offset) {
            self.streaks.clear();
        }
        self.last_sight_tick = Some(active_offset);
        self.update_timers(active_offset);

        let mut sight_map: std::collections::BTreeMap<SeatId, bool> =
            std::collections::BTreeMap::new();
        let mut qualify_map: std::collections::BTreeMap<SeatId, bool> =
            std::collections::BTreeMap::new();
        for &(seat, visible, distance_m) in samples {
            let entry_s = sight_map.entry(seat).or_insert(visible);
            *entry_s &= visible;
            let q = visible
                && distance_m.is_finite()
                && (0.0..=TEAM_MARK_MAX_RANGE_M).contains(&distance_m);
            let entry_q = qualify_map.entry(seat).or_insert(q);
            *entry_q &= q;
        }
        let sight: BTreeSet<SeatId> = sight_map
            .into_iter()
            .filter_map(|(s, v)| v.then_some(s))
            .collect();
        let qualifying: BTreeSet<SeatId> = qualify_map
            .into_iter()
            .filter_map(|(s, q)| q.then_some(s))
            .collect();
        if sight != self.current_sight {
            self.current_sight = sight;
            self.grant_revision.0 = self.grant_revision.0.saturating_add(1);
        }
        self.streaks.retain(|seat, _| qualifying.contains(seat));
        for seat in qualifying {
            let count = self.streaks.entry(seat).or_default();
            *count = count.saturating_add(1);
            if *count >= TEAM_MARK_STREAK_TICKS && !self.team_marked {
                self.team_marked = true;
                self.grant_revision.0 = self.grant_revision.0.saturating_add(1);
            }
        }
    }

    /// Disconnect breaks personal sight continuity while preserving already-earned team facts (`17.3`).
    pub fn on_disconnect(&mut self, seat: SeatId) {
        if self.current_sight.remove(&seat) {
            self.grant_revision.0 = self.grant_revision.0.saturating_add(1);
        }
        self.streaks.remove(&seat);
    }

    /// Authorizes visibility level identically across any of the 14 [`DisclosureSurface`]s.
    pub fn authorize(
        &self,
        seat: SeatId,
        team: TeamId,
        _surface: DisclosureSurface,
    ) -> ObjectiveKnowledge {
        if team == self.owner_team
            || self.team_marked
            || self.exact_revealed
            || self.current_sight.contains(&seat)
        {
            return ObjectiveKnowledge::Exact;
        }
        if self.hint_active {
            return ObjectiveKnowledge::CoarseZone(self.hint_region);
        }
        ObjectiveKnowledge::Hidden
    }

    /// Authorizes spectator view strictly as the selected teammate's view (never union — `17.3`).
    pub fn authorize_spectator(
        &self,
        spectated_seat: SeatId,
        spectated_team: TeamId,
        surface: DisclosureSurface,
    ) -> ObjectiveKnowledge {
        self.authorize(spectated_seat, spectated_team, surface)
    }

    /// Checks whether `seat` may deal direct weapon damage (immediate on current sight or exact grant;
    /// coarse hint alone never authorizes a precise target — `17.4`).
    pub fn allows_direct_damage(
        &self,
        seat: SeatId,
        team: TeamId,
        has_clear_weapon_path: bool,
    ) -> bool {
        has_clear_weapon_path
            && team != self.owner_team
            && self.authorize(seat, team, DisclosureSurface::HitResponse)
                == ObjectiveKnowledge::Exact
    }
}

/// Paired secrecy check confirming identical decisions across all 14 [`DisclosureSurface`]s (`17.3`).
pub fn verify_all_14_surfaces_consistent(
    tracker: &ObjectiveKnowledgeTracker,
    seat: SeatId,
    team: TeamId,
) -> bool {
    let first = tracker.authorize(seat, team, DisclosureSurface::ALL[0]);
    DisclosureSurface::ALL
        .iter()
        .all(|&s| tracker.authorize(seat, team, s) == first)
}

/// Adapter mapping [`ObjectiveKnowledgeTracker`] onto [`rg_core::DisclosureOracle`] so
/// audio, captions, and downstream subsystems share the exact same pre-replication gate.
#[derive(Debug, Clone)]
pub struct WatchdogDisclosureOracle<'a> {
    /// Underlying Watchdog knowledge state.
    pub tracker: &'a ObjectiveKnowledgeTracker,
}

impl rg_core::DisclosureOracle for WatchdogDisclosureOracle<'_> {
    fn authorize(
        &self,
        _source_team: Option<TeamId>,
        _source_owner: Option<SeatId>,
        audience: rg_core::AudiencePolicy,
        world_pos: glam::Vec3,
        _coarse_region: Option<RegionId>,
        listener_seat: SeatId,
        listener_team: Option<TeamId>,
    ) -> rg_core::DisclosureDecision {
        let rev = self.tracker.grant_revision;
        if !world_pos.is_finite() {
            return rg_core::DisclosureDecision {
                level: rg_core::DisclosureLevel::Hidden,
                grant_revision: rev,
            };
        }
        let audience_ok = match audience {
            rg_core::AudiencePolicy::Public => true,
            rg_core::AudiencePolicy::TeamOnly(team) => listener_team == Some(team),
            rg_core::AudiencePolicy::OwnerOnly(seat) => listener_seat == seat,
        };
        if !audience_ok {
            return rg_core::DisclosureDecision {
                level: rg_core::DisclosureLevel::Hidden,
                grant_revision: rev,
            };
        }
        let Some(team) = listener_team else {
            return rg_core::DisclosureDecision {
                level: rg_core::DisclosureLevel::Hidden,
                grant_revision: rev,
            };
        };
        let level = match self
            .tracker
            .authorize(listener_seat, team, DisclosureSurface::ExactAudio)
        {
            ObjectiveKnowledge::Hidden => rg_core::DisclosureLevel::Hidden,
            ObjectiveKnowledge::CoarseZone(region) => {
                rg_core::DisclosureLevel::CoarseRegion { region }
            }
            ObjectiveKnowledge::Exact => rg_core::DisclosureLevel::Exact {
                position: world_pos,
            },
        };
        rg_core::DisclosureDecision {
            level,
            grant_revision: rev,
        }
    }
}
