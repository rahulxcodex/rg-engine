//! Minimal zero-dependency shared types and subsystem handoff contracts for **RG Engine**.
//!
//! These types mirror the canonical contracts documented in `docs/logic/00-world.md`,
//! `docs/logic/02-physics.md`, `docs/logic/03-audio.md`, `docs/logic/04-input.md`,
//! `docs/logic/06-scenes.md`, `docs/logic/12-infrastructure.md`, and `docs/logic/17-watchdog.md`.
//!
//! Coordinate system:
//! - Right-handed
//! - Meters for distance
//! - `+Y` up
//! - Camera / listener forward along local `-Z`
//! - Radians internally (degrees only in editor/UI display)
//!
//! *Authored by Gemini for the Audio & Input iteration. Designed for direct integration
//! with the Rendering & Physics subsystems (owned by ChatGPT).*

#![forbid(unsafe_code)]

pub mod disclosure;
pub mod hash;
pub mod id;
pub mod input_handoff;
pub mod math;
pub mod physics_handoff;
pub mod presentation_handoff;
pub mod time;

pub use disclosure::{
    AllowAllDisclosure, AudiencePolicy, AuthorizedPosition, DisclosureDecision, DisclosureLevel,
    DisclosureOracle, TeamDisclosureRule,
};
pub use hash::StateDigest;
pub use id::{
    ActionInstanceId, ActionOrdinal, ActorId, ConnectionGen, CueKey, EventId, GrantRevision,
    LayerIndex, LocaleId, OccurrenceIndex, PortalId, RegionId, RoomId, SeatId, SlotHandle,
    SoundBankId, SubtitleKey, SurfaceMaterialId, SystemId, TeamId, WorldEpoch, ZoneId,
};
pub use input_handoff::{
    quant, ActionEdge, ActionEdgeKind, ActionId, AimAssistAdjustment, InputCategory, TickCommand,
};
pub use math::{Basis, NumericError, Quat, Vec2, Vec3};
pub use physics_handoff::{
    AcousticOccluder, Gait, GroundSegment, MotionStepReport, NoOcclusion, PortalAcousticState,
    Stance,
};
pub use presentation_handoff::{
    AudioStatusSnapshot, CaptionCue, CaptionDirection, TouchControlKind,
    TouchControlLayoutSnapshot, TouchControlRect,
};
pub use time::{ClockAdvance, FixedStepClock, MonotonicNanos, Tick, TickDuration};
