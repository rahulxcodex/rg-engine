//! Thin platform adapter translators for Android `MotionEvent`, Web Gamepad API,
//! and AI Bot intent — keeping core `rg-input` free of OS/SDK dependencies.

use rg_contracts::{
    quant, ActionEdge, ActionEdgeKind, ActionId, ConnectionGen, InputCategory, SeatId, Tick,
    TickCommand, Vec2, WorldEpoch,
};

use crate::device::{GamepadAxis, GamepadButton, RawInputEvent, TouchPhase};

/// Android `MotionEvent` action classification (matches `android.view.MotionEvent` constants).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AndroidMotionAction {
    /// Primary or secondary pointer down.
    Down,
    /// Pointer moved.
    Move,
    /// Primary or secondary pointer lifted.
    Up,
    /// System canceled gesture.
    Cancel,
}

/// Platform-neutral representation of one Android touch pointer sample.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AndroidMotionEvent {
    /// Persistent Android pointer ID (`MotionEvent::getPointerId`).
    pub pointer_id: i32,
    /// Action phase.
    pub action: AndroidMotionAction,
    /// Physical X pixel.
    pub x_px: f32,
    /// Physical Y pixel.
    pub y_px: f32,
}

impl From<AndroidMotionEvent> for RawInputEvent {
    fn from(ev: AndroidMotionEvent) -> Self {
        let phase = match ev.action {
            AndroidMotionAction::Down => TouchPhase::Started,
            AndroidMotionAction::Move => TouchPhase::Moved,
            AndroidMotionAction::Up => TouchPhase::Ended,
            AndroidMotionAction::Cancel => TouchPhase::Canceled,
        };
        RawInputEvent::Touch {
            contact_id: ev.pointer_id.max(0) as u64,
            phase,
            x_px: ev.x_px,
            y_px: ev.y_px,
        }
    }
}

/// Snapshot mirroring the W3C Gamepad API `standard` mapping for WASM/browser hosts.
#[derive(Debug, Clone, PartialEq)]
pub struct WebGamepadSnapshot {
    /// Four standard axes: `[left_x, left_y, right_x, right_y]`.
    pub axes: [f32; 4],
    /// Standard buttons (index 6 = LT analog value, index 7 = RT analog value).
    pub buttons_pressed: [bool; 16],
    /// Left trigger analog value `[0.0, 1.0]`.
    pub left_trigger: f32,
    /// Right trigger analog value `[0.0, 1.0]`.
    pub right_trigger: f32,
}

impl WebGamepadSnapshot {
    /// Emits raw axis & button events (inverting browser Y axis so up = `+1.0`).
    pub fn into_raw_events(&self) -> Vec<RawInputEvent> {
        let mut out = Vec::with_capacity(22);
        out.push(RawInputEvent::GamepadAxis {
            axis: GamepadAxis::LeftStickX,
            value: self.axes[0],
        });
        out.push(RawInputEvent::GamepadAxis {
            axis: GamepadAxis::LeftStickY,
            value: -self.axes[1],
        });
        out.push(RawInputEvent::GamepadAxis {
            axis: GamepadAxis::RightStickX,
            value: self.axes[2],
        });
        out.push(RawInputEvent::GamepadAxis {
            axis: GamepadAxis::RightStickY,
            value: -self.axes[3],
        });
        out.push(RawInputEvent::GamepadAxis {
            axis: GamepadAxis::LeftTrigger,
            value: self.left_trigger,
        });
        out.push(RawInputEvent::GamepadAxis {
            axis: GamepadAxis::RightTrigger,
            value: self.right_trigger,
        });
        let mapping = [
            (0, GamepadButton::South),
            (1, GamepadButton::East),
            (2, GamepadButton::West),
            (3, GamepadButton::North),
            (4, GamepadButton::LeftBumper),
            (5, GamepadButton::RightBumper),
            (8, GamepadButton::Select),
            (9, GamepadButton::Start),
            (10, GamepadButton::LeftThumb),
            (11, GamepadButton::RightThumb),
            (12, GamepadButton::DPadUp),
            (13, GamepadButton::DPadDown),
            (14, GamepadButton::DPadLeft),
            (15, GamepadButton::DPadRight),
        ];
        for (idx, button) in mapping {
            out.push(RawInputEvent::GamepadButton {
                button,
                pressed: self.buttons_pressed[idx],
            });
        }
        out
    }
}

/// Ordinary command builder used by autonomous AI bots (`docs/systems/08-ai.md`:
/// bots emit the exact same command vocabulary as human players!).
#[derive(Debug, Clone)]
pub struct BotIntentInput {
    /// Desired movement in actor-local space (`x` = right, `y` = forward).
    pub desired_move: Vec2,
    /// Desired look yaw delta this tick (radians).
    pub look_yaw_delta_rad: f32,
    /// Desired look pitch delta this tick (radians).
    pub look_pitch_delta_rad: f32,
    /// Resulting absolute yaw (radians).
    pub aim_yaw_rad: f32,
    /// Resulting absolute pitch (radians).
    pub aim_pitch_rad: f32,
    /// Actions pressed this tick.
    pub pressed: Vec<ActionId>,
    /// Actions held at end of tick.
    pub held: Vec<ActionId>,
}

impl BotIntentInput {
    /// Converts bot intent into a quantized [`TickCommand`] indistinguishable at the motor boundary.
    pub fn into_tick_command(
        &self,
        epoch: WorldEpoch,
        seat: SeatId,
        seq: u32,
        tick: Tick,
    ) -> TickCommand {
        let m = self.desired_move.clamp_unit_disk();
        let mut held_mask = 0u64;
        for &a in &self.held {
            if let Some(bit) = a.bit_index() {
                held_mask |= 1u64 << bit;
            }
        }
        let edges: Vec<ActionEdge> = self
            .pressed
            .iter()
            .take(quant::MAX_EDGES_PER_TICK)
            .enumerate()
            .map(|(i, &action)| ActionEdge {
                action,
                kind: ActionEdgeKind::Pressed,
                subtick_offset_ns: 0,
                order: i as u16,
            })
            .collect();

        TickCommand {
            session_epoch: epoch,
            connection_gen: ConnectionGen(0),
            seat,
            sequence: seq,
            intended_tick: tick,
            category: InputCategory::Bot,
            move_x_q: (m.x as f64 * quant::MOVE_SCALE).round_ties_even() as i16,
            move_y_q: (m.y as f64 * quant::MOVE_SCALE).round_ties_even() as i16,
            look_yaw_delta_q: (self.look_yaw_delta_rad as f64 * quant::ANGLE_STEPS_PER_RAD)
                .round_ties_even()
                .clamp(-quant::MAX_LOOK_DELTA_Q as f64, quant::MAX_LOOK_DELTA_Q as f64)
                as i32,
            look_pitch_delta_q: (self.look_pitch_delta_rad as f64 * quant::ANGLE_STEPS_PER_RAD)
                .round_ties_even()
                .clamp(-quant::MAX_LOOK_DELTA_Q as f64, quant::MAX_LOOK_DELTA_Q as f64)
                as i32,
            aim_yaw_q: (self.aim_yaw_rad as f64 * quant::ANGLE_STEPS_PER_RAD).round_ties_even()
                as i32,
            aim_pitch_q: (self.aim_pitch_rad as f64 * quant::ANGLE_STEPS_PER_RAD)
                .round_ties_even()
                .clamp(i16::MIN as f64, i16::MAX as f64) as i16,
            edges,
            held_mask,
            aim_assist: Default::default(),
            is_substituted: false,
        }
    }
}
