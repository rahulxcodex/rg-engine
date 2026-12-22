//! Thin platform adapter translators for Android `MotionEvent`, Web Gamepad API, and AI bots.

use std::f64::consts::PI;

use glam::Vec2;
use rg_core::{
    ActionEdge, ActionEdgeKind, ActionId, AimAssistAdjustment, ConnectionGen, InputCategory,
    SeatId, TickCommand, quant,
};

use crate::device::{GamepadAxis, GamepadButton, RawInputEvent, TouchPhase};

/// Android `MotionEvent` action classification matching `android.view.MotionEvent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    /// Persistent Android pointer ID (`MotionEvent::getPointerId`; negative values are rejected).
    pub pointer_id: i32,
    /// Pointer action phase.
    pub action: AndroidMotionAction,
    /// Physical X pixel.
    pub x_px: f32,
    /// Physical Y pixel.
    pub y_px: f32,
}

impl AndroidMotionEvent {
    /// Converts this Android event into a [`RawInputEvent`], returning `None` for negative
    /// `pointer_id` values or non-finite pixel coordinates so invalid IDs never alias finger 0.
    pub fn try_into_raw(self) -> Option<RawInputEvent> {
        if self.pointer_id < 0 || !self.x_px.is_finite() || !self.y_px.is_finite() {
            return None;
        }
        let phase = match self.action {
            AndroidMotionAction::Down => TouchPhase::Started,
            AndroidMotionAction::Move => TouchPhase::Moved,
            AndroidMotionAction::Up => TouchPhase::Ended,
            AndroidMotionAction::Cancel => TouchPhase::Canceled,
        };
        Some(RawInputEvent::Touch {
            contact_id: u64::from(self.pointer_id as u32),
            phase,
            x_px: self.x_px,
            y_px: self.y_px,
        })
    }
}

const WEB_BUTTON_MAP: [(usize, GamepadButton); 14] = [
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

/// Snapshot mirroring the W3C Gamepad API `standard` mapping for WASM/browser hosts.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct WebGamepadSnapshot {
    /// Standard axes `[left_x, left_y, right_x, right_y]` (browser `+Y` down; inverted on emit).
    pub axes: [f32; 4],
    /// Standard button states (indices 6 and 7 correspond to analog triggers below).
    pub buttons_pressed: [bool; 16],
    /// Left trigger analog value `[0.0, 1.0]`.
    pub left_trigger: f32,
    /// Right trigger analog value `[0.0, 1.0]`.
    pub right_trigger: f32,
}

impl WebGamepadSnapshot {
    fn sanitized_axis(v: f32, invert: bool) -> f32 {
        if !v.is_finite() {
            return 0.0;
        }
        let clamped = v.clamp(-1.0, 1.0);
        if invert { -clamped } else { clamped }
    }

    fn sanitized_trigger(v: f32) -> f32 {
        if !v.is_finite() {
            return 0.0;
        }
        v.clamp(0.0, 1.0)
    }

    fn effective_trigger(&self, analog: f32, button_idx: usize) -> f32 {
        let a = Self::sanitized_trigger(analog);
        if a == 0.0 && self.buttons_pressed[button_idx] {
            1.0
        } else {
            a
        }
    }

    /// Emits only changed axis and button transitions relative to `prev`, preventing spurious
    /// idle `Released` edges and unnecessary queue churn.
    pub fn diff_raw_events(&self, prev: Option<&Self>, out: &mut Vec<RawInputEvent>) {
        let axes_cur = [
            (
                GamepadAxis::LeftStickX,
                Self::sanitized_axis(self.axes[0], false),
            ),
            (
                GamepadAxis::LeftStickY,
                Self::sanitized_axis(self.axes[1], true),
            ),
            (
                GamepadAxis::RightStickX,
                Self::sanitized_axis(self.axes[2], false),
            ),
            (
                GamepadAxis::RightStickY,
                Self::sanitized_axis(self.axes[3], true),
            ),
            (
                GamepadAxis::LeftTrigger,
                self.effective_trigger(self.left_trigger, 6),
            ),
            (
                GamepadAxis::RightTrigger,
                self.effective_trigger(self.right_trigger, 7),
            ),
        ];

        match prev {
            None => {
                for (axis, value) in axes_cur {
                    if value != 0.0 {
                        out.push(RawInputEvent::GamepadAxis { axis, value });
                    }
                }
                for (idx, button) in WEB_BUTTON_MAP {
                    if self.buttons_pressed[idx] {
                        out.push(RawInputEvent::GamepadButton {
                            button,
                            pressed: true,
                        });
                    }
                }
            }
            Some(old) => {
                let axes_old = [
                    Self::sanitized_axis(old.axes[0], false),
                    Self::sanitized_axis(old.axes[1], true),
                    Self::sanitized_axis(old.axes[2], false),
                    Self::sanitized_axis(old.axes[3], true),
                    old.effective_trigger(old.left_trigger, 6),
                    old.effective_trigger(old.right_trigger, 7),
                ];
                for ((axis, cur), prev_val) in axes_cur.into_iter().zip(axes_old) {
                    if cur != prev_val {
                        out.push(RawInputEvent::GamepadAxis { axis, value: cur });
                    }
                }
                for (idx, button) in WEB_BUTTON_MAP {
                    let cur = self.buttons_pressed[idx];
                    if cur != old.buttons_pressed[idx] {
                        out.push(RawInputEvent::GamepadButton {
                            button,
                            pressed: cur,
                        });
                    }
                }
            }
        }
    }

    /// Emits active initial non-zero axes and currently pressed buttons (never idle releases).
    pub fn into_raw_events(&self) -> Vec<RawInputEvent> {
        let mut out = Vec::new();
        self.diff_raw_events(None, &mut out);
        out
    }
}

/// Stateful diff helper that converts polled [`WebGamepadSnapshot`]s into edge-clean raw events.
#[derive(Debug, Default, Clone)]
pub struct WebGamepadDiffer {
    prev: Option<WebGamepadSnapshot>,
    axis_epsilon: f32,
}

impl WebGamepadDiffer {
    /// Creates a fresh differ with no prior snapshot and exact (`0.0`) axis diffing.
    pub const fn new() -> Self {
        Self {
            prev: None,
            axis_epsilon: 0.0,
        }
    }

    /// Creates a differ suppressing analog jitter smaller than `epsilon` (endpoints `0.0`, `±1.0` always emit).
    pub fn with_axis_epsilon(epsilon: f32) -> Self {
        Self {
            prev: None,
            axis_epsilon: if epsilon.is_finite() && epsilon >= 0.0 {
                epsilon
            } else {
                0.0
            },
        }
    }

    /// Appends only transitions since the previous snapshot into `out`.
    pub fn ingest(&mut self, snapshot: &WebGamepadSnapshot, out: &mut Vec<RawInputEvent>) {
        if self.axis_epsilon <= 0.0 || self.prev.is_none() {
            snapshot.diff_raw_events(self.prev.as_ref(), out);
            self.prev = Some(snapshot.clone());
            return;
        }
        let start = out.len();
        let old = self.prev.as_ref().unwrap();
        let mut next_prev = snapshot.clone();
        snapshot.diff_raw_events(Some(old), out);
        let eps = self.axis_epsilon;
        let mut kept = Vec::with_capacity(out.len().saturating_sub(start));
        for ev in out.drain(start..) {
            let mut drop_ev = false;
            if let RawInputEvent::GamepadAxis { axis, value } = ev {
                let old_val = match axis {
                    GamepadAxis::LeftStickX => {
                        WebGamepadSnapshot::sanitized_axis(old.axes[0], false)
                    }
                    GamepadAxis::LeftStickY => {
                        WebGamepadSnapshot::sanitized_axis(old.axes[1], true)
                    }
                    GamepadAxis::RightStickX => {
                        WebGamepadSnapshot::sanitized_axis(old.axes[2], false)
                    }
                    GamepadAxis::RightStickY => {
                        WebGamepadSnapshot::sanitized_axis(old.axes[3], true)
                    }
                    GamepadAxis::LeftTrigger => {
                        WebGamepadSnapshot::sanitized_trigger(old.left_trigger)
                    }
                    GamepadAxis::RightTrigger => {
                        WebGamepadSnapshot::sanitized_trigger(old.right_trigger)
                    }
                };
                let at_endpoint = value == 0.0 || value.abs() >= 1.0;
                if !at_endpoint && (value - old_val).abs() < eps {
                    match axis {
                        GamepadAxis::LeftStickX => next_prev.axes[0] = old.axes[0],
                        GamepadAxis::LeftStickY => next_prev.axes[1] = old.axes[1],
                        GamepadAxis::RightStickX => next_prev.axes[2] = old.axes[2],
                        GamepadAxis::RightStickY => next_prev.axes[3] = old.axes[3],
                        GamepadAxis::LeftTrigger => next_prev.left_trigger = old.left_trigger,
                        GamepadAxis::RightTrigger => next_prev.right_trigger = old.right_trigger,
                    }
                    drop_ev = true;
                }
            }
            if !drop_ev {
                kept.push(ev);
            }
        }
        out.extend(kept);
        self.prev = Some(next_prev);
    }

    /// Clears stored snapshot state (call on gamepad disconnect).
    pub fn reset(&mut self) {
        self.prev = None;
    }
}

/// Autonomous AI bot intent converted into the exact same [`TickCommand`] contract as humans.
#[derive(Debug, Clone, Default)]
pub struct BotIntentInput {
    /// Desired movement in actor-local space (`+X` right, `+Y` forward along `-Z`).
    pub desired_move: Vec2,
    /// Desired look yaw delta this tick (radians).
    pub look_yaw_delta_rad: f32,
    /// Desired look pitch delta this tick (radians).
    pub look_pitch_delta_rad: f32,
    /// Resulting absolute yaw (radians, wrapped into `[-pi, pi)`).
    pub aim_yaw_rad: f32,
    /// Resulting absolute pitch (radians, clamped into `[-pi/2, pi/2]`).
    pub aim_pitch_rad: f32,
    /// Actions pressed this tick.
    pub pressed: Vec<ActionId>,
    /// Actions released normally this tick.
    pub released: Vec<ActionId>,
    /// Actions canceled this tick.
    pub canceled: Vec<ActionId>,
    /// Actions held at end of tick.
    pub held: Vec<ActionId>,
    /// Bot connection generation.
    pub connection_gen: ConnectionGen,
    /// Focus generation stamped on the command.
    pub focus_gen: u32,
    /// Optional rendered view tick for parity with human commands.
    pub rendered_view_tick: Option<u64>,
}

impl BotIntentInput {
    /// Converts bot intent into a validated, quantized [`TickCommand`].
    pub fn into_tick_command(&self, epoch: u64, seat: SeatId, seq: u32, tick: u64) -> TickCommand {
        let m = if self.desired_move.is_finite() {
            self.desired_move.clamp_length_max(1.0)
        } else {
            Vec2::ZERO
        };

        let mut held_mask = 0u64;
        for &a in &self.held {
            if let Some(bit) = a.bit_index() {
                held_mask |= 1u64 << bit;
            }
        }

        let mut edges = Vec::new();
        let mut truncated = false;
        let mut order = 0u16;
        let mut push_edge = |action: ActionId, kind: ActionEdgeKind| {
            if action.try_to_wire().is_none() {
                truncated = true;
                return;
            }
            if edges.len() >= quant::MAX_EDGES_PER_TICK {
                truncated = true;
                return;
            }
            edges.push(ActionEdge {
                action,
                kind,
                subtick_offset_ns: 0,
                order,
            });
            order = order.saturating_add(1);
        };

        for &a in &self.canceled {
            push_edge(a, ActionEdgeKind::Canceled);
        }
        for &a in &self.released {
            push_edge(a, ActionEdgeKind::Released);
        }
        for &a in &self.pressed {
            push_edge(a, ActionEdgeKind::Pressed);
        }

        let yaw_delta_q = quantize_look_delta(self.look_yaw_delta_rad);
        let pitch_delta_q = quantize_look_delta(self.look_pitch_delta_rad);
        let aim_yaw_q = quantize_wrapped_yaw(self.aim_yaw_rad);
        let aim_pitch_q = quantize_clamped_pitch(self.aim_pitch_rad);

        TickCommand {
            session_epoch: epoch,
            connection_gen: self.connection_gen,
            focus_gen: self.focus_gen,
            seat,
            sequence: seq,
            intended_tick: tick,
            rendered_view_tick: self.rendered_view_tick,
            category: InputCategory::Bot,
            move_x_q: (f64::from(m.x) * quant::MOVE_SCALE)
                .round_ties_even()
                .clamp(f64::from(quant::MIN_MOVE_Q), f64::from(quant::MAX_MOVE_Q))
                as i16,
            move_y_q: (f64::from(m.y) * quant::MOVE_SCALE)
                .round_ties_even()
                .clamp(f64::from(quant::MIN_MOVE_Q), f64::from(quant::MAX_MOVE_Q))
                as i16,
            look_yaw_delta_q: yaw_delta_q,
            look_pitch_delta_q: pitch_delta_q,
            aim_yaw_q,
            aim_pitch_q,
            edges,
            edges_truncated: truncated,
            held_mask,
            aim_assist: AimAssistAdjustment::default(),
            is_substituted: false,
        }
    }
}

fn quantize_look_delta(rad: f32) -> i32 {
    if !rad.is_finite() {
        return 0;
    }
    (f64::from(rad) * quant::ANGLE_STEPS_PER_RAD)
        .round_ties_even()
        .clamp(
            f64::from(-quant::MAX_LOOK_DELTA_Q),
            f64::from(quant::MAX_LOOK_DELTA_Q),
        ) as i32
}

pub(crate) fn wrap_yaw_rad(rad: f64) -> f64 {
    if !rad.is_finite() {
        return 0.0;
    }
    let two_pi = 2.0 * PI;
    let mut wrapped = (rad + PI).rem_euclid(two_pi) - PI;
    if wrapped >= PI {
        wrapped -= two_pi;
    }
    wrapped
}

/// Quantizes yaw strictly into `[-31_415, 31_415]` so decoded angles stay strictly within `[-pi, pi)`.
pub(crate) fn quantize_wrapped_yaw(rad: f32) -> i32 {
    if !rad.is_finite() {
        return 0;
    }
    let wrapped = wrap_yaw_rad(f64::from(rad));
    let mut q = (wrapped * quant::ANGLE_STEPS_PER_RAD).round_ties_even() as i32;
    if q > quant::MAX_AIM_YAW_Q {
        q = -quant::MAX_AIM_YAW_Q;
    } else if q < -quant::MAX_AIM_YAW_Q {
        q = quant::MAX_AIM_YAW_Q;
    }
    q
}

pub(crate) fn quantize_clamped_pitch(rad: f32) -> i16 {
    if !rad.is_finite() {
        return 0;
    }
    let clamped = f64::from(rad).clamp(-PI * 0.5, PI * 0.5);
    (clamped * quant::ANGLE_STEPS_PER_RAD)
        .round_ties_even()
        .clamp(
            f64::from(quant::MIN_AIM_PITCH_Q),
            f64::from(quant::MAX_AIM_PITCH_Q),
        ) as i16
}
