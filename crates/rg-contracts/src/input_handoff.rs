//! Input → Gameplay / Networking handoff contracts (`docs/logic/04-input.md` §04.3, `docs/logic/09-multiplayer.md` §09.3).

use crate::hash::StateDigest;
use crate::id::{ConnectionGen, SeatId, WorldEpoch};
use crate::math::Vec2;
use crate::time::Tick;

/// Canonical logical actions shared across keyboard, mouse, controller, touch, and bots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u16)]
pub enum ActionId {
    /// Continuous 2D movement vector (clamped to unit disk).
    Move = 0,
    /// Continuous look delta (yaw/pitch in radians).
    Look = 1,
    /// Jump action.
    Jump = 2,
    /// Crouch stance.
    Crouch = 3,
    /// Sprint modifier.
    Sprint = 4,
    /// Primary fire / attack.
    Fire = 5,
    /// Secondary aim down sights / zoom.
    Aim = 6,
    /// Reload weapon.
    Reload = 7,
    /// Context interaction (doors, pickups, dialogue).
    Interact = 8,
    /// Melee swing / stab.
    Melee = 9,
    /// Throw grenade / utility.
    Throw = 10,
    /// Primary active ability.
    AbilityPrimary = 11,
    /// Secondary active ability.
    AbilitySecondary = 12,
    /// Next weapon cycle.
    WeaponNext = 13,
    /// Previous weapon cycle.
    WeaponPrev = 14,
    /// Toggle selectable fire mode.
    FireModeToggle = 15,
    /// Equip weapon slot 0..=9 (encoded directly via `WeaponSlot1`..`WeaponSlot4` or `Custom`).
    WeaponSlot1 = 16,
    /// Equip weapon slot 2.
    WeaponSlot2 = 17,
    /// Equip weapon slot 3.
    WeaponSlot3 = 18,
    /// Equip weapon slot 4.
    WeaponSlot4 = 19,
    /// Scoreboard display.
    Scoreboard = 20,
    /// Pause / menu toggle.
    Pause = 21,
    /// Menu / dialogue confirm.
    MenuConfirm = 22,
    /// Menu / dialogue cancel (must always remain reachable per accessibility rules).
    MenuCancel = 23,
    /// Select active dialogue choice.
    DialogueSelect = 24,
    /// Contextual team ping.
    Ping = 25,
    /// Push-to-talk (deferred feature, reserved ID).
    PushToTalk = 26,
    /// Directional menu navigation up.
    MenuUp = 27,
    /// Directional menu navigation down.
    MenuDown = 28,
    /// Directional menu navigation left.
    MenuLeft = 29,
    /// Directional menu navigation right.
    MenuRight = 30,
    /// Project-defined custom digital action (31..=63 fit in `held_mask: u64`).
    Custom(u8),
}

impl ActionId {
    /// Returns the bit index inside `held_mask: u64`, or `None` if continuous/unbounded.
    #[inline]
    pub const fn bit_index(self) -> Option<u32> {
        let raw = match self {
            Self::Move | Self::Look => return None,
            Self::Jump => 2,
            Self::Crouch => 3,
            Self::Sprint => 4,
            Self::Fire => 5,
            Self::Aim => 6,
            Self::Reload => 7,
            Self::Interact => 8,
            Self::Melee => 9,
            Self::Throw => 10,
            Self::AbilityPrimary => 11,
            Self::AbilitySecondary => 12,
            Self::WeaponNext => 13,
            Self::WeaponPrev => 14,
            Self::FireModeToggle => 15,
            Self::WeaponSlot1 => 16,
            Self::WeaponSlot2 => 17,
            Self::WeaponSlot3 => 18,
            Self::WeaponSlot4 => 19,
            Self::Scoreboard => 20,
            Self::Pause => 21,
            Self::MenuConfirm => 22,
            Self::MenuCancel => 23,
            Self::DialogueSelect => 24,
            Self::Ping => 25,
            Self::PushToTalk => 26,
            Self::MenuUp => 27,
            Self::MenuDown => 28,
            Self::MenuLeft => 29,
            Self::MenuRight => 30,
            Self::Custom(idx) => {
                if idx < 33 {
                    31 + idx as u32
                } else {
                    return None;
                }
            }
        };
        Some(raw)
    }

    /// Compact wire encoding (0..=63).
    pub const fn to_wire(self) -> u8 {
        match self {
            Self::Move => 0,
            Self::Look => 1,
            Self::Jump => 2,
            Self::Crouch => 3,
            Self::Sprint => 4,
            Self::Fire => 5,
            Self::Aim => 6,
            Self::Reload => 7,
            Self::Interact => 8,
            Self::Melee => 9,
            Self::Throw => 10,
            Self::AbilityPrimary => 11,
            Self::AbilitySecondary => 12,
            Self::WeaponNext => 13,
            Self::WeaponPrev => 14,
            Self::FireModeToggle => 15,
            Self::WeaponSlot1 => 16,
            Self::WeaponSlot2 => 17,
            Self::WeaponSlot3 => 18,
            Self::WeaponSlot4 => 19,
            Self::Scoreboard => 20,
            Self::Pause => 21,
            Self::MenuConfirm => 22,
            Self::MenuCancel => 23,
            Self::DialogueSelect => 24,
            Self::Ping => 25,
            Self::PushToTalk => 26,
            Self::MenuUp => 27,
            Self::MenuDown => 28,
            Self::MenuLeft => 29,
            Self::MenuRight => 30,
            Self::Custom(idx) => 31 + if idx < 32 { idx } else { 32 },
        }
    }

    /// Decodes from wire byte, returning `None` if invalid.
    pub const fn from_wire(v: u8) -> Option<Self> {
        Some(match v {
            0 => Self::Move,
            1 => Self::Look,
            2 => Self::Jump,
            3 => Self::Crouch,
            4 => Self::Sprint,
            5 => Self::Fire,
            6 => Self::Aim,
            7 => Self::Reload,
            8 => Self::Interact,
            9 => Self::Melee,
            10 => Self::Throw,
            11 => Self::AbilityPrimary,
            12 => Self::AbilitySecondary,
            13 => Self::WeaponNext,
            14 => Self::WeaponPrev,
            15 => Self::FireModeToggle,
            16 => Self::WeaponSlot1,
            17 => Self::WeaponSlot2,
            18 => Self::WeaponSlot3,
            19 => Self::WeaponSlot4,
            20 => Self::Scoreboard,
            21 => Self::Pause,
            22 => Self::MenuConfirm,
            23 => Self::MenuCancel,
            24 => Self::DialogueSelect,
            25 => Self::Ping,
            26 => Self::PushToTalk,
            27 => Self::MenuUp,
            28 => Self::MenuDown,
            29 => Self::MenuLeft,
            30 => Self::MenuRight,
            31..=63 => Self::Custom(v - 31),
            _ => return None,
        })
    }
}

/// Recorded input category for playlist fairness policies (`docs/RG-Engine.md` §06).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[repr(u8)]
pub enum InputCategory {
    /// Keyboard and mouse.
    #[default]
    KeyboardMouse = 0,
    /// Gamepad / controller.
    Gamepad = 1,
    /// Touch screen controls without gyroscope.
    Touch = 2,
    /// Touch screen controls with gyroscope look.
    TouchGyro = 3,
    /// Autonomous AI bot issuing ordinary player commands.
    Bot = 4,
    /// Host-generated neutral fallback after missing input or disconnect.
    NeutralFallback = 5,
}

impl InputCategory {
    /// Decodes from wire byte.
    pub const fn from_wire(v: u8) -> Option<Self> {
        Some(match v {
            0 => Self::KeyboardMouse,
            1 => Self::Gamepad,
            2 => Self::Touch,
            3 => Self::TouchGyro,
            4 => Self::Bot,
            5 => Self::NeutralFallback,
            _ => return None,
        })
    }
}

/// Transition kind for a discrete action edge.
///
/// Crucially distinguishes real `Released` from synthetic `Canceled` (focus loss, disconnect,
/// context switch) so charged attacks are never accidentally fired (`docs/logic/04-input.md` §04.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ActionEdgeKind {
    /// Button/control transitioned to active.
    Pressed = 0,
    /// User deliberately released the button/control.
    Released = 1,
    /// Control was forcibly canceled by focus loss, disconnect, substitution, or context switch.
    Canceled = 2,
}

impl ActionEdgeKind {
    /// Decodes from wire byte.
    pub const fn from_wire(v: u8) -> Option<Self> {
        Some(match v {
            0 => Self::Pressed,
            1 => Self::Released,
            2 => Self::Canceled,
            _ => return None,
        })
    }
}

/// Ordered edge event captured within one fixed tick window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ActionEdge {
    /// Action affected.
    pub action: ActionId,
    /// Kind of transition.
    pub kind: ActionEdgeKind,
    /// Offset from the start of the tick window in nanoseconds.
    pub subtick_offset_ns: u32,
    /// Deterministic local ordering counter.
    pub order: u16,
}

/// Recorded bounded aim-assistance correction applied under an explicit playlist policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AimAssistAdjustment {
    /// Quantized yaw adjustment added (same units as `look_yaw_delta_q`).
    pub yaw_q: i32,
    /// Quantized pitch adjustment added (same units as `look_pitch_delta_q`).
    pub pitch_q: i16,
}

/// Quantization scale constants shared by client prediction, replay, and server decoding.
pub mod quant {
    /// `move_x_q` / `move_y_q` represent `[-1.0, 1.0]` mapped to `[-32767, 32767]`.
    pub const MOVE_SCALE: f64 = 32_767.0;
    /// Look angles quantized at `10000` steps per radian (~0.0057° per step, exact enough for 8× optics).
    pub const ANGLE_STEPS_PER_RAD: f64 = 10_000.0;
    /// Maximum allowed delta per tick on decode (~31.4 rad = 1800° per tick sanity bound).
    pub const MAX_LOOK_DELTA_Q: i32 = 314_159;
    /// Maximum quantized edges accepted in a single tick command.
    pub const MAX_EDGES_PER_TICK: usize = 16;
}

/// Deterministic fixed-tick player command shared by input, physics, replay, and multiplayer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickCommand {
    /// Session/world epoch.
    pub session_epoch: WorldEpoch,
    /// Connection generation (rejects stale connections after reconnect).
    pub connection_gen: ConnectionGen,
    /// Seat issuing this command.
    pub seat: SeatId,
    /// Monotonic per-seat command sequence number.
    pub sequence: u32,
    /// Intended server/world simulation tick.
    pub intended_tick: Tick,
    /// Input device category.
    pub category: InputCategory,
    /// Quantized horizontal strafe axis (`-32767..=32767`).
    pub move_x_q: i16,
    /// Quantized forward axis (`-32767..=32767`, positive = forward along `-Z`).
    pub move_y_q: i16,
    /// Quantized yaw delta for this tick (radians * `ANGLE_STEPS_PER_RAD`).
    pub look_yaw_delta_q: i32,
    /// Quantized pitch delta for this tick (radians * `ANGLE_STEPS_PER_RAD`).
    pub look_pitch_delta_q: i32,
    /// Resulting wrapped quantized yaw in `[-pi, pi)`.
    pub aim_yaw_q: i32,
    /// Resulting clamped quantized pitch.
    pub aim_pitch_q: i16,
    /// Ordered edges occurring inside this tick window.
    pub edges: Vec<ActionEdge>,
    /// Ending held bitmask (`ActionId::bit_index`).
    pub held_mask: u64,
    /// Recorded aim-assist contribution (zero unless playlist explicitly permits it).
    pub aim_assist: AimAssistAdjustment,
    /// `true` if the server substituted this command after a missing/late packet.
    pub is_substituted: bool,
}

impl Default for TickCommand {
    fn default() -> Self {
        Self {
            session_epoch: WorldEpoch(0),
            connection_gen: ConnectionGen(0),
            seat: SeatId(0),
            sequence: 0,
            intended_tick: Tick(0),
            category: InputCategory::NeutralFallback,
            move_x_q: 0,
            move_y_q: 0,
            look_yaw_delta_q: 0,
            look_pitch_delta_q: 0,
            aim_yaw_q: 0,
            aim_pitch_q: 0,
            edges: Vec::new(),
            held_mask: 0,
            aim_assist: AimAssistAdjustment::default(),
            is_substituted: false,
        }
    }
}

impl TickCommand {
    /// Decodes the exact quantized movement vector (unit-disk clamped).
    pub fn move_vec(&self) -> Vec2 {
        let v = Vec2::new(
            self.move_x_q as f32 / quant::MOVE_SCALE as f32,
            self.move_y_q as f32 / quant::MOVE_SCALE as f32,
        );
        v.clamp_unit_disk()
    }

    /// Decodes the exact quantized look delta in radians `(yaw, pitch)`.
    pub fn look_delta_rad(&self) -> (f32, f32) {
        (
            (self.look_yaw_delta_q as f64 / quant::ANGLE_STEPS_PER_RAD) as f32,
            (self.look_pitch_delta_q as f64 / quant::ANGLE_STEPS_PER_RAD) as f32,
        )
    }

    /// Decodes the exact quantized absolute aim orientation in radians `(yaw, pitch)`.
    pub fn aim_angles_rad(&self) -> (f32, f32) {
        (
            (self.aim_yaw_q as f64 / quant::ANGLE_STEPS_PER_RAD) as f32,
            (self.aim_pitch_q as f64 / quant::ANGLE_STEPS_PER_RAD) as f32,
        )
    }

    /// Returns `true` if `action` is held at the end of this tick.
    #[inline]
    pub fn is_held(&self, action: ActionId) -> bool {
        action
            .bit_index()
            .map(|b| (self.held_mask & (1u64 << b)) != 0)
            .unwrap_or(false)
    }

    /// Counts how many `Pressed` edges occurred for `action` during this tick.
    pub fn press_count(&self, action: ActionId) -> usize {
        self.edges
            .iter()
            .filter(|e| e.action == action && e.kind == ActionEdgeKind::Pressed)
            .count()
    }

    /// Returns `true` if `action` had at least one `Pressed` edge in this tick.
    pub fn was_pressed(&self, action: ActionId) -> bool {
        self.press_count(action) > 0
    }

    /// Returns `true` if `action` had a deliberate `Released` edge (not `Canceled`).
    pub fn was_released(&self, action: ActionId) -> bool {
        self.edges
            .iter()
            .any(|e| e.action == action && e.kind == ActionEdgeKind::Released)
    }

    /// Returns `true` if `action` was forcibly canceled.
    pub fn was_canceled(&self, action: ActionId) -> bool {
        self.edges
            .iter()
            .any(|e| e.action == action && e.kind == ActionEdgeKind::Canceled)
    }

    /// Hashes this command into a deterministic replay digest.
    pub fn hash_into(&self, d: &mut StateDigest) {
        d.write_u64(self.session_epoch.0);
        d.write_u32(self.connection_gen.0);
        d.write_u16(self.seat.0);
        d.write_u32(self.sequence);
        d.write_u64(self.intended_tick.0);
        d.write_u8(self.category as u8);
        d.write_i16(self.move_x_q);
        d.write_i16(self.move_y_q);
        d.write_i32(self.look_yaw_delta_q);
        d.write_i32(self.look_pitch_delta_q);
        d.write_i32(self.aim_yaw_q);
        d.write_i16(self.aim_pitch_q);
        d.write_u64(self.held_mask);
        d.write_i32(self.aim_assist.yaw_q);
        d.write_i16(self.aim_assist.pitch_q);
        d.write_bool(self.is_substituted);
        d.write_u16(self.edges.len() as u16);
        for edge in &self.edges {
            d.write_u8(edge.action.to_wire());
            d.write_u8(edge.kind as u8);
            d.write_u32(edge.subtick_offset_ns);
            d.write_u16(edge.order);
        }
    }
}
