//! Scoped identity types mirroring `docs/logic/00-world.md` §00.2.
//!
//! Never pass memory addresses or dense storage indices across subsystems or the wire.

use crate::time::Tick;

/// World epoch incremented on round reset, scene reload, or checkpoint restore.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct WorldEpoch(pub u64);

/// Connection generation incremented whenever a seat reconnects or replaces its transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ConnectionGen(pub u32);

/// Stable seat index within a session or local couch profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct SeatId(pub u16);

/// Stable simulation actor identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ActorId(pub u64);

/// Per-command action ordinal distinguishing multiple actions started by one command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ActionOrdinal(pub u32);

/// Repeated occurrence index within an action (e.g., burst shot 2, step 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct OccurrenceIndex(pub u32);

/// Layer index within an occurrence (e.g., transient = 0, mechanical = 1, tail = 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct LayerIndex(pub u16);

/// Revision counter advanced whenever a visibility/disclosure grant changes or is revoked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct GrantRevision(pub u64);

/// Live entity handle guarded by world generation, slot index, and slot generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SlotHandle {
    /// World generation in which this handle was issued.
    pub world_gen: u32,
    /// Slot index inside the registry.
    pub slot: u32,
    /// Slot reuse generation.
    pub generation: u32,
}

/// Network-scoped entity identity (never exposes storage indices).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct NetEntityId {
    /// Session epoch.
    pub session_epoch: u64,
    /// Session-scoped entity identifier.
    pub entity_id: u32,
    /// Spawn generation.
    pub spawn_gen: u32,
}

/// Uniquely identifies an action instance across prediction, confirmation, and replay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ActionInstanceId {
    /// World epoch.
    pub world_epoch: u64,
    /// Actor generation (prevents post-respawn collisions).
    pub actor_gen: u32,
    /// Initiating player command sequence (or system sequence).
    pub initiating_seq: u32,
    /// Ordinal within that command.
    pub action_ordinal: u32,
}

/// Deduplication key shared by predicted and confirmed audio/presentation cues.
///
/// Replaying input or receiving server confirmation with the same `CueKey` must never
/// double-play the same layer (`docs/logic/00-world.md` §00.2, `docs/logic/03-audio.md` §03.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct CueKey {
    /// Owning action instance.
    pub action: ActionInstanceId,
    /// Stage index (e.g., draw/fire/reload/recover).
    pub stage: u16,
    /// Occurrence index (e.g., step count, burst round index).
    pub occurrence: u32,
    /// Layer index (e.g., transient, mechanical, tail).
    pub layer: u16,
}

/// Owning subsystem identifier for committed events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum SystemId {
    /// Input mapper.
    Input = 1,
    /// Physics and character motor.
    Physics = 2,
    /// Equipment and attacks.
    Equipment = 3,
    /// Effects, abilities and health.
    Effects = 4,
    /// Modes and scoring.
    Modes = 5,
    /// Narrative/story graph.
    Story = 6,
    /// Audio occurrence emitter.
    Audio = 7,
    /// Scripting rules.
    Scripting = 8,
}

/// Committed event identity scoped to epoch, tick, producer, and deterministic order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventId {
    /// World epoch.
    pub epoch: u64,
    /// Simulation tick.
    pub tick: Tick,
    /// Producing system.
    pub system: SystemId,
    /// Deterministic order within the system and tick.
    pub order: u32,
}

/// Physical surface material tag (concrete, metal, wood, water, etc.).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct SurfaceMaterialId(pub u32);

/// Acoustic room identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct RoomId(pub u32);

/// Acoustic portal connecting two rooms (doorway, window, corridor opening).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct PortalId(pub u32);

/// Sound bank asset identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct SoundBankId(pub u32);

/// Coarse region identifier used for region-only hints and hearing uncertainty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct RegionId(pub u32);

/// Acoustic reverb / ambience zone identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ZoneId(pub u32);

/// Team affiliation identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct TeamId(pub u16);

/// Stable subtitle / caption key for localization lookup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct SubtitleKey(pub u64);

/// Compact BCP-47-style locale identifier (e.g., `"en"`, `"en-US"`, `"hi"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocaleId {
    bytes: [u8; 8],
    len: u8,
}

impl Default for LocaleId {
    fn default() -> Self {
        Self::EN
    }
}

impl LocaleId {
    /// Default English locale tag `"en"`.
    pub const EN: Self = Self {
        bytes: [b'e', b'n', 0, 0, 0, 0, 0, 0],
        len: 2,
    };

    /// Creates a `LocaleId` from up to 8 ASCII bytes (case-normalized to lowercase).
    pub fn from_tag(tag: &str) -> Self {
        let mut bytes = [0u8; 8];
        let raw = tag.as_bytes();
        let n = raw.len().min(8);
        for i in 0..n {
            bytes[i] = raw[i].to_ascii_lowercase();
        }
        Self {
            bytes,
            len: n as u8,
        }
    }

    /// Returns the locale tag as a UTF-8 string slice.
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len as usize]).unwrap_or("en")
    }
}
