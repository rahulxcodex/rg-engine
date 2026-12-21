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

    /// Records one post-motion sight sample for an opposing seat (`17.3`).
    ///
    /// Offsets `10..=38` yield 29 ticks (no mark); holding through `39` yields 30 (persistent mark!).
    /// Leaving 18 m range resets streak even while visible.
    pub fn record_sight_sample(&mut self, seat: SeatId, has_direct_sight: bool, distance_m: f32) {
        if has_direct_sight {
            if self.current_sight.insert(seat) {
                self.grant_revision.0 = self.grant_revision.0.saturating_add(1);
            }
            if distance_m.is_finite() && distance_m <= TEAM_MARK_MAX_RANGE_M {
                let s = self.streaks.entry(seat).or_insert(0);
                *s = s.saturating_add(1);
                if *s >= TEAM_MARK_STREAK_TICKS && !self.team_marked {
                    self.team_marked = true;
                    self.grant_revision.0 = self.grant_revision.0.saturating_add(1);
                }
            } else {
                // Leaving range resets streak even if still visible!
                self.streaks.remove(&seat);
            }
        } else {
            if self.current_sight.remove(&seat) {
                self.grant_revision.0 = self.grant_revision.0.saturating_add(1);
            }
            self.streaks.remove(&seat);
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
    pub fn authorize(&self, seat: SeatId, team: TeamId, _surface: DisclosureSurface) -> ObjectiveKnowledge {
        if team == self.owner_team || self.team_marked || self.exact_revealed || self.current_sight.contains(&seat) {
            return ObjectiveKnowledge::Exact;
        }
        if self.hint_active {
            return ObjectiveKnowledge::CoarseZone(self.hint_region);
        }
        ObjectiveKnowledge::Hidden
    }

    /// Authorizes spectator view strictly as the selected teammate's view (never union — `17.3`).
    pub fn authorize_spectator(&self, spectated_seat: SeatId, spectated_team: TeamId, surface: DisclosureSurface) -> ObjectiveKnowledge {
        self.authorize(spectated_seat, spectated_team, surface)
    }

    /// Checks whether `seat` may deal direct weapon damage (immediate on current sight or exact grant;
    /// coarse hint alone never authorizes a precise target — `17.4`).
    pub fn allows_direct_damage(&self, seat: SeatId, team: TeamId, has_clear_weapon_path: bool) -> bool {
        has_clear_weapon_path
            && team != self.owner_team
            && self.authorize(seat, team, DisclosureSurface::HitResponse) == ObjectiveKnowledge::Exact
    }
}
