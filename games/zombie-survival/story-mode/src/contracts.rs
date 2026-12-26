//! Shared gameplay interfaces for NPCs, companions, interactions, enemies,
//! the common boss contract, and read-only atlas boundaries (A1, A2, A3).
//!
//! Campaign phase agents (phase1..phase10) consume these contracts and the
//! existing atlas modules without editing shared files.

use crate::atlas::Inventory;
use crate::dialogue::DialogueLine;
use crate::registry::{BossId, MissionId, SideStoryId};
use crate::systems::ValleyWorldState;
use crate::valley::{AnchorId, DistrictId};
use crate::weapons::WeaponDef;
use rg_abilities::Tick;
use serde::{Deserialize, Serialize};

/// Availability mode for a contact/NPC.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NpcAvailability {
    /// Available at their home base in daylight.
    BaseDaylight,
    /// Available at their district refuge at dusk.
    RefugeDusk,
    /// Available at a marked mission field station.
    FieldStation,
    /// Reachable by phone/radio before their job site opens.
    RemotePhone,
    /// Off-duty / asleep until woken by bell.
    Sleeping,
}

/// Conversation menu options offered when stopping outside arm's reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TalkOption {
    /// Ask about mission facts or world state.
    Ask,
    /// Offer or turn in help / side story.
    Help,
    /// Trade equipment or supplies.
    Trade,
    /// Leave or defer (uses common defer lines).
    Leave,
}

/// Serializable state for one named NPC contact.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NpcState {
    /// Stable NPC ID (e.g. `"CAST_Inez_Tal"`, `"WITNESS_Ota_Fen"`).
    pub id: String,
    /// Current anchor location.
    pub anchor: AnchorId,
    /// Availability state.
    pub availability: NpcAvailability,
    /// Unfinished line or action to resume on return ("Where were we?").
    pub resume_key: Option<String>,
    /// True if currently injured and awaiting aid.
    pub injured: bool,
    /// Remembers whether the player came back for them.
    pub helped_when_injured: bool,
}

/// Read/talk contract implemented by mission hosts for NPC encounters.
pub trait NpcHost {
    /// Returns the current NPC state if present.
    fn npc(&self, id: &str) -> Option<&NpcState>;
    /// Lists permitted talk options (combat is disabled inside occupied refuges).
    fn talk_options(&self, id: &str) -> Vec<TalkOption>;
    /// Returns deferred dialogue to resume on return, if any.
    fn resume_dialogue(&mut self, id: &str) -> Option<DialogueLine>;
}

/// Companion orders (strictly limited to one active follower).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CompanionCommand {
    /// "Wait here" — valid indefinitely at rally point.
    Wait,
    /// "With me" — follow player.
    Come,
    /// "Watch that door" — cover specified doorway/angle.
    CoverDoor,
    /// "Back to shelter" — return to refuge.
    Return,
}

impl CompanionCommand {
    /// Canonical Lev command line from `Second-Bell-Campaign.md`.
    pub const fn lev_line(self) -> &'static str {
        match self {
            Self::Wait => "Wait here.",
            Self::Come => "With me.",
            Self::CoverDoor => "Watch that door.",
            Self::Return => "Back to shelter.",
        }
    }

    /// Canonical companion acknowledgement line from `Second-Bell-Campaign.md`.
    pub const fn reply_line(self) -> &'static str {
        match self {
            Self::Wait => "I'll wait.",
            Self::Come => "On your left.",
            Self::CoverDoor => "I've got the door.",
            Self::Return => "See you at the cot.",
        }
    }
}

/// Runtime state of the single active companion follower.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompanionState {
    /// Stable companion ID.
    pub id: String,
    /// Current command.
    pub command: CompanionCommand,
    /// Rally anchor marked on the map when waiting or covering.
    pub rally_anchor: Option<AnchorId>,
    /// True if route is blocked ("I can't get a shoulder through.").
    pub route_blocked: bool,
    /// True if injured ("Down here. Give me a hand.").
    pub injured: bool,
    /// True if recovering slowly after aid.
    pub recovering: bool,
}

impl CompanionState {
    /// Issues a new command and updates the rally anchor when appropriate.
    pub fn issue(&mut self, command: CompanionCommand, rally_anchor: Option<AnchorId>) {
        self.command = command;
        match command {
            CompanionCommand::Wait | CompanionCommand::CoverDoor => {
                self.rally_anchor = rally_anchor;
            }
            CompanionCommand::Come => self.rally_anchor = None,
            CompanionCommand::Return => self.rally_anchor = rally_anchor,
        }
    }
}

/// Kind of world interaction available on a prop or contact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InteractionKind {
    /// Speak with an NPC.
    Talk,
    /// Pick up or inspect a physical prop/clue.
    Inspect,
    /// Operate a door, hatch, lever, or switch.
    Operate,
    /// Hold interaction (e.g. POWER ceramic paddles).
    Hold,
    /// Knock or tap back (e.g. clinic shutter two taps).
    Tap,
}

/// Descriptor for an interactive prop/anchor in a mission scene.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Interactable {
    /// Stable prop/interaction ID.
    pub id: String,
    /// Interaction kind.
    pub kind: InteractionKind,
    /// Short HUD prompt.
    pub prompt: String,
    /// Hold duration in 60 Hz ticks (0 for instant press; accessible single-press alternative allowed).
    pub hold_ticks: u32,
    /// True if currently reachable/unlocked.
    pub enabled: bool,
}

/// Result emitted when the host processes an interaction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InteractionResult {
    /// Completed and emitted an optional fact ID.
    Completed {
        /// Optional story fact ID emitted on commit.
        fact: Option<String>,
    },
    /// Still holding; remaining ticks.
    Holding {
        /// Ticks left before commit.
        remaining_ticks: u32,
    },
    /// Unavailable or blocked.
    Blocked(&'static str),
}

/// The 10 infected enemy archetypes defined in `Second-Bell-Campaign.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EnemyKind {
    /// M01 debut · Walker.
    Walker,
    /// M03 debut · Runner.
    Runner,
    /// M04 debut · Breaker.
    Breaker,
    /// M06 debut · Brute.
    Brute,
    /// M10 debut · Wader.
    Wader,
    /// M13 debut · Listener.
    Listener,
    /// M17 debut · Sleeper.
    Sleeper,
    /// M19 debut · Clinger.
    Clinger,
    /// M26 debut · Bell carrier.
    BellCarrier,
    /// M26 debut · Shadow.
    Shadow,
}

/// Canonical base stats for an infected archetype.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnemySpec {
    /// Archetype.
    pub kind: EnemyKind,
    /// Debut mission.
    pub debut: MissionId,
    /// Hit points.
    pub hp: u16,
    /// Movement speed in m/s.
    pub speed_mps: f32,
    /// Damage per hit.
    pub damage: u16,
    /// Primary telegraph duration in 60 Hz ticks.
    pub telegraph_ticks: u32,
}

impl EnemyKind {
    /// Returns exact base stats from `Second-Bell-Campaign.md`.
    pub const fn spec(self) -> EnemySpec {
        match self {
            Self::Walker => EnemySpec {
                kind: self,
                debut: MissionId::new(1).expect("M01"),
                hp: 82,
                speed_mps: 1.34,
                damage: 12,
                telegraph_ticks: 48, // 0.8 s
            },
            Self::Runner => EnemySpec {
                kind: self,
                debut: MissionId::new(3).expect("M03"),
                hp: 65,
                speed_mps: 3.32,
                damage: 16,
                telegraph_ticks: 33, // 0.55 s
            },
            Self::Breaker => EnemySpec {
                kind: self,
                debut: MissionId::new(4).expect("M04"),
                hp: 115,
                speed_mps: 1.6,
                damage: 20,
                telegraph_ticks: 60, // 2 door tests before blow
            },
            Self::Brute => EnemySpec {
                kind: self,
                debut: MissionId::new(6).expect("M06"),
                hp: 220,
                speed_mps: 0.99,
                damage: 28,
                telegraph_ticks: 90, // 1.5 s shoulder turn
            },
            Self::Wader => EnemySpec {
                kind: self,
                debut: MissionId::new(10).expect("M10"),
                hp: 90,
                speed_mps: 2.0,
                damage: 14,
                telegraph_ticks: 60, // 1.0 s breach and pull
            },
            Self::Listener => EnemySpec {
                kind: self,
                debut: MissionId::new(13).expect("M13"),
                hp: 74,
                speed_mps: 1.9,
                damage: 18,
                telegraph_ticks: 36, // two dry clicks
            },
            Self::Sleeper => EnemySpec {
                kind: self,
                debut: MissionId::new(17).expect("M17"),
                hp: 52,
                speed_mps: 2.4,
                damage: 10,
                telegraph_ticks: 108, // 1.8 s rise
            },
            Self::Clinger => EnemySpec {
                kind: self,
                debut: MissionId::new(19).expect("M19"),
                hp: 68,
                speed_mps: 2.1,
                damage: 17,
                telegraph_ticks: 72, // 1.2 s shadow spread
            },
            Self::BellCarrier => EnemySpec {
                kind: self,
                debut: MissionId::new(26).expect("M26"),
                hp: 126,
                speed_mps: 1.8,
                damage: 12,
                telegraph_ticks: 120, // 2.0 s shake
            },
            Self::Shadow => EnemySpec {
                kind: self,
                debut: MissionId::new(26).expect("M26"),
                hp: 138,
                speed_mps: 2.6,
                damage: 21,
                telegraph_ticks: 60, // 1.0 s windup
            },
        }
    }
}

/// Resolution mode satisfying a boss encounter's story obligation equally.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BossResolution {
    /// Defeated directly.
    Defeated,
    /// Evaded via environment/route.
    Evaded,
    /// Contained/trapped (e.g. cage, office, net cut).
    Contained,
}

/// Per-phase checkpoint snapshot obeying the common boss contract.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BossPhaseCheckpoint {
    /// Boss identifier (`B01`–`B10`).
    pub boss: BossId,
    /// Phase index (1-based).
    pub phase: u8,
    /// Stored objective progress snapshot key.
    pub objective_state: String,
    /// Player kit summary preserved with checkpoint.
    pub kit_stock: u16,
    /// Remaining arena cache count.
    pub remaining_cache: u16,
    /// Simulation tick when the checkpoint was captured.
    pub tick: Tick,
}

/// Common boss contract state enforcing accessibility, checkpoints, and practice rules.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BossContractState {
    /// Boss identifier (`B01`–`B10`).
    pub boss: BossId,
    /// Current phase (1-based).
    pub phase: u8,
    /// Consecutive failed attempts on this phase.
    pub failed_attempts: u32,
    /// True if this is a practice copy (never awards campaign supplies).
    pub is_practice: bool,
    /// Last saved phase checkpoint.
    pub last_checkpoint: Option<BossPhaseCheckpoint>,
    /// Final resolution, if cleared.
    pub resolution: Option<BossResolution>,
}

impl BossContractState {
    /// Creates a new contract state starting at phase 1.
    pub const fn new(boss: BossId, is_practice: bool) -> Self {
        Self {
            boss,
            phase: 1,
            failed_attempts: 0,
            is_practice,
            last_checkpoint: None,
            resolution: None,
        }
    }

    /// Records a failed attempt and restores the phase checkpoint.
    pub fn record_failure(&mut self) -> Option<&BossPhaseCheckpoint> {
        self.failed_attempts = self.failed_attempts.saturating_add(1);
        self.last_checkpoint.as_ref()
    }

    /// On a 2nd failed attempt, show a diagram of the tell and one environmental answer.
    pub const fn show_tell_diagram(&self) -> bool {
        self.failed_attempts >= 2
    }

    /// On a 3rd failed attempt, offer slower telegraphs.
    pub const fn offer_slower_telegraphs(&self) -> bool {
        self.failed_attempts >= 3
    }

    /// Resolves the boss encounter. Returns whether campaign supplies may be awarded.
    pub fn resolve(&mut self, how: BossResolution) -> bool {
        self.resolution = Some(how);
        !self.is_practice
    }

    /// Stores a checkpoint before advancing into `phase`.
    pub fn checkpoint_phase(&mut self, cp: BossPhaseCheckpoint) {
        self.phase = cp.phase;
        self.last_checkpoint = Some(cp);
    }
}

/// Read-only interface for Atlas A1 (`weapons`, `gear`, `atlas` inventory).
/// Campaign agents read through this interface and never edit A1 modules.
pub trait AtlasA1View {
    /// Looks up a weapon definition by ID (e.g. `"ar30"`, `"rainline_r18"`).
    fn weapon(&self, id: &str) -> Option<&'static WeaponDef>;
    /// Current playable inventory snapshot.
    fn inventory(&self) -> &Inventory;
}

/// Read-only interface for Atlas A2 (`valley` geometry, districts, routes, homes).
/// Campaign agents read through this interface and never edit A2 modules.
pub trait AtlasA2View {
    /// True if a district's primary refuge anchor is accessible.
    fn refuge_anchor(&self, district: DistrictId) -> AnchorId;
    /// True if `side_story` or mission travel unlocked the given cross-district edge.
    fn edge_open(&self, from: AnchorId, to: AnchorId) -> bool;
}

/// Read-only interface for Atlas A3 (`systems` terrain, weather, fragments, secrets).
/// Campaign agents read through this interface and never edit A3 modules.
pub trait AtlasA3View {
    /// Returns the read-only valley world state snapshot.
    fn valley_state(&self) -> &ValleyWorldState;
}

/// Optional owning side story helper for contracts referencing optional bosses.
pub const fn boss_side_story(boss: BossId) -> Option<SideStoryId> {
    boss.side_story()
}
