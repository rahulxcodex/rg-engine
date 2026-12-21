//! Physics → Audio handoff contracts (`docs/logic/02-physics.md` §02.2, `docs/logic/03-audio.md` §03.1–03.2).
//!
//! ChatGPT's Physics subsystem produces [`MotionStepReport`] and implements [`AcousticOccluder`]
//! (or supplies [`PortalAcousticState`] updates).

use crate::id::{ActorId, PortalId, RoomId, SurfaceMaterialId};
use crate::math::Vec3;
use crate::time::Tick;

/// Character stance reported by physics after clearance checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Stance {
    /// Full standing capsule height.
    #[default]
    Standing,
    /// Crouched capsule height.
    Crouching,
    /// Prone (optional project capability).
    Prone,
}

/// Voluntary movement gait reported by the character motor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Gait {
    /// Stationary / settling.
    Idle,
    /// Quiet/slow walk.
    #[default]
    Walk,
    /// Crouch walk.
    CrouchWalk,
    /// Fast sprint.
    Sprint,
}

/// One accepted ground travel segment emitted by the character motor during a tick.
///
/// Matches `docs/logic/02-physics.md` §02.2 step 7 and `docs/logic/03-audio.md` §03.1:
/// lift transport, teleports, separation corrections, and airborne travel must be flagged
/// so the step accumulator excludes them from stride distance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundSegment {
    /// Segment start position in world meters.
    pub start: Vec3,
    /// Segment end position in world meters.
    pub end: Vec3,
    /// Supporting surface material tag.
    pub surface: SurfaceMaterialId,
    /// Accepted travel length in meters (computed from `end - start` or supplied explicitly).
    pub length: f32,
    /// `true` if caused by a moving platform/lift (excluded from voluntary stride distance).
    pub is_support_travel: bool,
    /// `true` if caused by a teleport or respawn (resets stride accumulator).
    pub is_teleport: bool,
    /// `true` if actor was airborne during this segment (excluded from stride distance).
    pub is_airborne: bool,
}

impl GroundSegment {
    /// Constructs a voluntary grounded segment from endpoints and surface material.
    pub fn grounded(start: Vec3, end: Vec3, surface: SurfaceMaterialId) -> Self {
        let length = if start.is_finite() && end.is_finite() {
            start.distance(end)
        } else {
            0.0
        };
        Self {
            start,
            end,
            surface,
            length,
            is_support_travel: false,
            is_teleport: false,
            is_airborne: false,
        }
    }

    /// Constructs a passive lift/platform carry segment (excluded from steps).
    pub fn support_carry(start: Vec3, end: Vec3, surface: SurfaceMaterialId) -> Self {
        let mut s = Self::grounded(start, end, surface);
        s.is_support_travel = true;
        s
    }

    /// Returns `true` when this segment contributes to voluntary footstep accumulation.
    #[inline]
    pub fn counts_toward_stride(&self) -> bool {
        !self.is_support_travel
            && !self.is_teleport
            && !self.is_airborne
            && self.length.is_finite()
            && self.length > 0.0
    }
}

/// Complete per-actor per-tick motion summary handed from Physics (Phase 2) to Audio & Animation.
#[derive(Debug, Clone, PartialEq)]
pub struct MotionStepReport {
    /// Actor identity.
    pub actor: ActorId,
    /// Actor spawn generation (resets step accumulator on change).
    pub actor_gen: u32,
    /// World tick index.
    pub tick: Tick,
    /// Ordered ground travel segments executed during this tick.
    pub segments: Vec<GroundSegment>,
    /// Supporting surface material at end of tick (`None` if airborne).
    pub support_material: Option<SurfaceMaterialId>,
    /// Was the actor grounded at the start of this tick?
    pub grounded_before: bool,
    /// Is the actor grounded at the end of this tick?
    pub grounded_after: bool,
    /// Downward impact speed in m/s when regaining ground contact.
    pub landing_impact_speed: f32,
    /// Ending stance.
    pub stance: Stance,
    /// Current voluntary gait.
    pub gait: Gait,
    /// Explicit teleport/respawn marker.
    pub teleported_or_respawned: bool,
}

/// Live acoustic transmission state of a doorway or room opening.
///
/// Door motion smoothly interpolates transmission loss (`open_fraction` in `[0.0, 1.0]`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PortalAcousticState {
    /// Stable portal ID.
    pub portal: PortalId,
    /// First connected room.
    pub room_a: RoomId,
    /// Second connected room.
    pub room_b: RoomId,
    /// World-space center of the opening (meters).
    pub position: Vec3,
    /// `0.0` = fully closed, `1.0` = fully open.
    pub open_fraction: f32,
    /// Transmission loss in dB when fully closed (e.g., `15.0` dB for a solid door).
    pub closed_loss_db: f32,
    /// Transmission loss in dB when fully open (e.g., `0.0` dB).
    pub open_loss_db: f32,
    /// Revision bumped whenever this portal changes state (invalidates cached Dijkstra paths).
    pub portal_revision: u64,
}

impl PortalAcousticState {
    /// Computes the interpolated transmission loss in decibels (`>= 0.0`).
    #[inline]
    pub fn current_loss_db(&self) -> f32 {
        let f = self.open_fraction.clamp(0.0, 1.0);
        let loss = self.closed_loss_db + (self.open_loss_db - self.closed_loss_db) * f;
        if loss.is_finite() {
            loss.max(0.0)
        } else {
            self.closed_loss_db.max(0.0)
        }
    }
}

/// Optional ray-query hook implemented by Physics for direct-path acoustic occlusion.
pub trait AcousticOccluder {
    /// Returns nonnegative direct-path transmission loss in decibels between `from` and `to`.
    ///
    /// Implementations should enforce a bounded query cost and return a conservative
    /// high loss (e.g., `24.0` dB) if the query budget is exhausted.
    fn trace_occlusion_loss_db(&self, from: Vec3, to: Vec3) -> f32;
}

/// Zero-occlusion stub used when only portal-graph propagation or dry testing is needed.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoOcclusion;

impl AcousticOccluder for NoOcclusion {
    fn trace_occlusion_loss_db(&self, _from: Vec3, _to: Vec3) -> f32 {
        0.0
    }
}
