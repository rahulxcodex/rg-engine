//! Disclosure and audience filtering contracts (`docs/logic/03-audio.md` §03.2, `docs/logic/17-watchdog.md` §17.3).
//!
//! Hidden objectives must never leak through sound, exact panning, distance attenuation,
//! captions, or reverb tails before an authorized disclosure grant.

use crate::id::{GrantRevision, RegionId, SeatId, TeamId};
use crate::math::Vec3;

/// Authorized spatial precision allowed for a specific observer/listener.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DisclosureLevel {
    /// Observer may not know this event exists at all.
    Hidden,
    /// Observer may know only a coarse region (no exact position, pan, or distance).
    CoarseRegion {
        /// Publicly approved coarse region containing multiple plausible candidates.
        region: RegionId,
    },
    /// Observer is authorized to receive the exact world position.
    Exact {
        /// Authorized world position in meters.
        position: Vec3,
    },
}

/// Authorized position carried by a sound event or caption after filtering.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AuthorizedPosition {
    /// Exact world coordinate in meters (may be spatialized).
    Exact(Vec3),
    /// Coarse region only (must be nondirectional — never infer pan or exact range).
    CoarseRegion(RegionId),
    /// Nondirectional listener-space cue (UI, music, internal monologue).
    ListenerLocal,
}

/// Declares who may perceive a sound event before fine-grained disclosure checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudiencePolicy {
    /// Visible/audible to everyone within physical propagation limits.
    Public,
    /// Restricted to members of the given team.
    TeamOnly(TeamId),
    /// Restricted to one specific seat (e.g., local prediction, owner feedback).
    OwnerOnly(SeatId),
}

/// Result returned by a [`DisclosureOracle`] when authorizing an acoustic event for a listener.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DisclosureDecision {
    /// Permitted spatial precision.
    pub level: DisclosureLevel,
    /// Current grant revision (used to discard late updates after revocation).
    pub grant_revision: GrantRevision,
}

/// Policy hook implemented by the authoritative world / game mode (e.g., Watchdog).
pub trait DisclosureOracle {
    /// Evaluates what a listener (`seat`, `team`) may learn about an event from `source_team`
    /// located at `world_pos` with optional `coarse_region`.
    #[allow(clippy::too_many_arguments)]
    fn authorize(
        &self,
        source_team: Option<TeamId>,
        source_owner: Option<SeatId>,
        audience: AudiencePolicy,
        world_pos: Vec3,
        coarse_region: Option<RegionId>,
        listener_seat: SeatId,
        listener_team: Option<TeamId>,
    ) -> DisclosureDecision;
}

/// Default oracle for non-secret scenes: respects `AudiencePolicy` and otherwise grants `Exact`.
#[derive(Debug, Default, Clone, Copy)]
pub struct AllowAllDisclosure {
    /// Fixed revision reported on grants.
    pub revision: GrantRevision,
}

impl DisclosureOracle for AllowAllDisclosure {
    fn authorize(
        &self,
        _source_team: Option<TeamId>,
        _source_owner: Option<SeatId>,
        audience: AudiencePolicy,
        world_pos: Vec3,
        _coarse_region: Option<RegionId>,
        listener_seat: SeatId,
        listener_team: Option<TeamId>,
    ) -> DisclosureDecision {
        let allowed = match audience {
            AudiencePolicy::Public => true,
            AudiencePolicy::TeamOnly(t) => listener_team == Some(t),
            AudiencePolicy::OwnerOnly(s) => listener_seat == s,
        };
        DisclosureDecision {
            level: if allowed {
                DisclosureLevel::Exact {
                    position: world_pos,
                }
            } else {
                DisclosureLevel::Hidden
            },
            grant_revision: self.revision,
        }
    }
}

/// Simple rule helper for Watchdog-style team-owned secrets that downgrade to coarse hints or hidden.
#[derive(Debug, Clone, Copy)]
pub struct TeamDisclosureRule {
    /// Team that owns the hidden object.
    pub owner_team: TeamId,
    /// Whether enemies currently have an exact reveal grant.
    pub exact_revealed_to_enemies: bool,
    /// Optional coarse region disclosed at the stalemate hint timer (e.g., 75 s).
    pub hint_region: Option<RegionId>,
    /// Current grant revision.
    pub revision: GrantRevision,
}

impl DisclosureOracle for TeamDisclosureRule {
    fn authorize(
        &self,
        _source_team: Option<TeamId>,
        _source_owner: Option<SeatId>,
        _audience: AudiencePolicy,
        world_pos: Vec3,
        coarse_region: Option<RegionId>,
        _listener_seat: SeatId,
        listener_team: Option<TeamId>,
    ) -> DisclosureDecision {
        let level = if listener_team == Some(self.owner_team) || self.exact_revealed_to_enemies {
            DisclosureLevel::Exact {
                position: world_pos,
            }
        } else if let Some(region) = self.hint_region.or(coarse_region) {
            DisclosureLevel::CoarseRegion { region }
        } else {
            DisclosureLevel::Hidden
        };
        DisclosureDecision {
            level,
            grant_revision: self.revision,
        }
    }
}
