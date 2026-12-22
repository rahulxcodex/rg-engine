//! Fixed-tick input mapper converting raw timestamped device events into [`rg_core::TickCommand`]s.

use std::collections::{BTreeMap, VecDeque};

use glam::Vec2;
use rg_core::{
    ActionEdge, ActionEdgeKind, ActionId, AimAssistAdjustment, ConnectionGen, InputCategory,
    SeatId, TickCommand, TouchControlKind, quant,
};

use crate::adapter::{quantize_clamped_pitch, quantize_wrapped_yaw, wrap_yaw_rad};
use crate::bindings::{ActivationMode, InputContext, InputProfile, PhysicalControl};
use crate::device::{
    DeviceId, DisplayRotation, GamepadAxis, InputEventQueue, KeyCode, RawInputEvent,
    TimestampedEvent, TouchPhase,
};
use crate::touch::{TouchController, TouchOutput};

/// Playlist-level input policy governing allowed device categories and optional aim assistance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaylistInputPolicy {
    /// Whether keyboard/mouse input is permitted.
    pub allow_kbm: bool,
    /// Whether gamepad input is permitted.
    pub allow_gamepad: bool,
    /// Whether touch input is permitted.
    pub allow_touch: bool,
    /// Whether gyroscope input is permitted.
    pub allow_gyro: bool,
    /// Whether `InputCategory::Bot` commands are accepted on server ingest (default `false`).
    pub allow_bot: bool,
    /// Optional capped aim assistance (disabled by default).
    pub aim_assist: AimAssistConfig,
}

impl Default for PlaylistInputPolicy {
    fn default() -> Self {
        Self {
            allow_kbm: true,
            allow_gamepad: true,
            allow_touch: true,
            allow_gyro: true,
            allow_bot: false,
            aim_assist: AimAssistConfig::disabled(),
        }
    }
}

/// Optional explicit, capped aim-assist configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AimAssistConfig {
    /// Disabled by default for fair competitive playlists.
    pub enabled: bool,
    /// Maximum yaw correction per fixed tick (radians).
    pub max_yaw_rad_per_tick: f32,
    /// Maximum pitch correction per fixed tick (radians).
    pub max_pitch_rad_per_tick: f32,
}

impl AimAssistConfig {
    /// Returns a disabled aim-assist config.
    pub const fn disabled() -> Self {
        Self {
            enabled: false,
            max_yaw_rad_per_tick: 0.0,
            max_pitch_rad_per_tick: 0.0,
        }
    }
}

/// Candidate visible target supplied by gameplay when playlist aim assist is enabled.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AimAssistTarget {
    /// Yaw error from current aim to target (radians).
    pub yaw_error_rad: f32,
    /// Pitch error from current aim to target (radians).
    pub pitch_error_rad: f32,
    /// Pull strength factor in `[0.0, 1.0]`.
    pub strength: f32,
}

/// Stationary-bias calibrator and display-rotation transformer for device gyroscopes.
///
/// # Axis Convention & `wz` Limitation
///
/// Assumes right-handed portrait `Deg0` device coordinates (`+X` right, `+Y` up, `+Z` out toward
/// viewer, camera looking along `-Z`) matching RG world yaw (`+` left around `+Y`) and pitch
/// (`+` up around `+X`). Screen-normal roll velocity `wz` is currently NOT projected onto yaw/pitch
/// because doing so accurately requires gravity/tilt estimation (e.g., accelerometer fusion).
#[derive(Debug, Clone, Copy)]
pub struct GyroCalibrator {
    /// Estimated stationary angular velocity bias `(wx, wy, wz)` in rad/s.
    pub bias: (f32, f32, f32),
    accum: (f64, f64, f64),
    samples: u32,
    /// Maximum accepted sample duration in nanoseconds before rejecting resume gaps (default 50 ms).
    pub max_sample_dt_ns: u64,
    /// Maximum angular speed (rad/s) considered stationary during bias calibration (default `0.35`).
    pub max_stationary_rate_rad_per_sec: f32,
}

impl Default for GyroCalibrator {
    fn default() -> Self {
        Self {
            bias: (0.0, 0.0, 0.0),
            accum: (0.0, 0.0, 0.0),
            samples: 0,
            max_sample_dt_ns: 50_000_000,
            max_stationary_rate_rad_per_sec: 0.35,
        }
    }
}

impl GyroCalibrator {
    /// Clears prior `bias` and calibration accumulators to begin a fresh stationary capture.
    pub fn begin_calibration(&mut self) {
        self.bias = (0.0, 0.0, 0.0);
        self.accum = (0.0, 0.0, 0.0);
        self.samples = 0;
    }

    /// Feeds one stationary gyro sample while rejecting non-finite values and motion outliers.
    /// Returns `true` if the sample was accepted into the running bias estimate.
    pub fn push_stationary_sample(&mut self, wx: f32, wy: f32, wz: f32) -> bool {
        if !wx.is_finite() || !wy.is_finite() || !wz.is_finite() {
            return false;
        }
        let max_rate = if self.max_stationary_rate_rad_per_sec.is_finite()
            && self.max_stationary_rate_rad_per_sec > 0.0
        {
            f64::from(self.max_stationary_rate_rad_per_sec)
        } else {
            0.35
        };
        let mag_sq = f64::from(wx) * f64::from(wx)
            + f64::from(wy) * f64::from(wy)
            + f64::from(wz) * f64::from(wz);
        if mag_sq > max_rate * max_rate {
            return false;
        }

        self.accum.0 += f64::from(wx);
        self.accum.1 += f64::from(wy);
        self.accum.2 += f64::from(wz);
        self.samples = self.samples.saturating_add(1);
        let inv = 1.0 / f64::from(self.samples);
        self.bias = (
            (self.accum.0 * inv) as f32,
            (self.accum.1 * inv) as f32,
            (self.accum.2 * inv) as f32,
        );
        true
    }

    /// Rotates a bias-corrected gyroscope sample into `(yaw_delta_rad, pitch_delta_rad)` for
    /// `rotation` (CCW from portrait `Deg0`). Returns `None` on non-finite input or stale resume gaps.
    pub fn integrate_sample(
        &self,
        wx: f32,
        wy: f32,
        wz: f32,
        sample_dt_ns: u64,
        rotation: DisplayRotation,
        sensitivity: f32,
    ) -> Option<(f64, f64)> {
        if !wx.is_finite() || !wy.is_finite() || !wz.is_finite() || !sensitivity.is_finite() {
            return None;
        }
        if sample_dt_ns == 0 || sample_dt_ns > self.max_sample_dt_ns {
            return None;
        }
        let cx = f64::from(wx - self.bias.0);
        let cy = f64::from(wy - self.bias.1);
        let _cz = f64::from(wz - self.bias.2);
        // Right-handed portrait Deg0 (+X right, +Y up, +Z out, camera -Z):
        // Deg0:   yaw = +cy, pitch = +cx
        // Deg90:  device rotated 90° CCW => physical +X points screen-UP, +Y points screen-LEFT
        //         => yaw = +cx, pitch = -cy
        // Deg180: yaw = -cy, pitch = -cx
        // Deg270: yaw = -cx, pitch = +cy
        let (yaw_rate, pitch_rate) = match rotation {
            DisplayRotation::Deg0 => (cy, cx),
            DisplayRotation::Deg90 => (cx, -cy),
            DisplayRotation::Deg180 => (-cy, -cx),
            DisplayRotation::Deg270 => (-cx, cy),
        };
        let dt_s = sample_dt_ns as f64 * 1e-9;
        let sens = f64::from(sensitivity.max(0.0));
        Some((yaw_rate * dt_s * sens, pitch_rate * dt_s * sens))
    }

    /// Like [`Self::integrate_sample`], additionally cross-checking `sample_dt_ns` against
    /// monotonic elapsed time since the previous accepted gyro event when available.
    #[allow(clippy::too_many_arguments)]
    pub fn integrate_sample_checked(
        &self,
        wx: f32,
        wy: f32,
        wz: f32,
        sample_dt_ns: u64,
        monotonic_ns: u64,
        prev_monotonic_ns: Option<u64>,
        rotation: DisplayRotation,
        sensitivity: f32,
    ) -> Option<(f64, f64)> {
        if let Some(prev) = prev_monotonic_ns {
            let elapsed = monotonic_ns.saturating_sub(prev);
            if elapsed == 0 || sample_dt_ns > elapsed.saturating_mul(2) {
                return None;
            }
        }
        self.integrate_sample(wx, wy, wz, sample_dt_ns, rotation, sensitivity)
    }
}

/// Configuration for [`InputMapper`].
#[derive(Debug, Clone, Copy)]
pub struct InputMapperConfig {
    /// Owning seat ID.
    pub seat: SeatId,
    /// Session/world epoch.
    pub session_epoch: u64,
    /// Active connection generation.
    pub connection_gen: ConnectionGen,
    /// Fixed simulation tick rate in Hz (default 60).
    pub tick_hz: u64,
    /// Bounded raw event queue capacity (default 1024).
    pub queue_capacity: usize,
    /// Maximum absolute pitch angle in radians (default `89°`, clamped to `<= 89.9°`).
    pub max_pitch_rad: f64,
}

impl Default for InputMapperConfig {
    fn default() -> Self {
        Self {
            seat: SeatId(0),
            session_epoch: 0,
            connection_gen: ConnectionGen(0),
            tick_hz: u64::from(rg_core::TICK_HZ),
            queue_capacity: 1024,
            max_pitch_rad: 89.0_f64.to_radians(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum ContextOp {
    Push(InputContext),
    Pop(InputContext),
}

#[derive(Debug, Clone, Copy)]
struct TimestampedContextOp {
    monotonic_ns: u64,
    local_counter: u64,
    op: ContextOp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SourceActivation {
    mode: ActivationMode,
    phys_down: bool,
    held_ns: u64,
    hold_fired: bool,
    logical_active: bool,
    device_id: DeviceId,
    last_eval_ns: u64,
}

/// Fixed-tick input mapper transforming raw device events into deterministic [`TickCommand`]s.
///
/// Tracks per-`(context, action, physical_control)` activation states, individual movement keys,
/// per-device disconnect cleanup, chronological focus and context transitions, drift-free look
/// preview computed directly from unconsumed queued events, and reusable scratch buffers.
#[derive(Debug)]
pub struct InputMapper {
    config: InputMapperConfig,
    profile: InputProfile,
    policy: PlaylistInputPolicy,
    queue: InputEventQueue,
    context_ops: VecDeque<TimestampedContextOp>,
    context_stack: Vec<InputContext>,
    staged_context_stack: Vec<InputContext>,
    touch: TouchController,
    gyro: GyroCalibrator,
    gyro_available: bool,
    last_gyro_ns: Option<u64>,

    focused: bool,
    pointer_locked: bool,
    focus_gen: u32,
    discard_next_mouse_warp: bool,
    zoom_magnification: f32,
    rendered_view_tick: Option<u64>,
    last_enqueued_ns: u64,

    tick_index: u64,
    tick_start_ns: u64,
    tick_rem: u64,
    next_sequence: u32,
    last_category: InputCategory,

    aim_yaw_rad: f64,
    aim_pitch_rad: f64,
    yaw_residual_steps: f64,
    pitch_residual_steps: f64,

    // Separate per-source look accumulators prevent disconnecting one device from erasing another.
    mouse_yaw_accum: f64,
    mouse_pitch_accum: f64,
    touch_yaw_accum: f64,
    touch_pitch_accum: f64,
    gyro_yaw_accum: f64,
    gyro_pitch_accum: f64,
    stick_yaw_accum: f64,
    stick_pitch_accum: f64,
    mouse_device: Option<DeviceId>,
    touch_device: Option<DeviceId>,

    // Individual physical movement keys prevent aliasing `W` with `ArrowUp`.
    pressed_move_keys: BTreeMap<KeyCode, DeviceId>,
    left_stick_raw: (f32, f32),
    right_stick_raw: (f32, f32),
    left_stick_device: Option<DeviceId>,
    right_stick_device: Option<DeviceId>,
    touch_stick: Vec2,
    trigger_down: BTreeMap<GamepadAxis, DeviceId>,

    source_states: BTreeMap<(InputContext, ActionId, PhysicalControl), SourceActivation>,
    suppressed_sources: BTreeMap<(InputContext, ActionId, PhysicalControl), DeviceId>,

    // Reusable per-tick scratch buffers avoid steady-state heap allocations.
    scratch_events: Vec<TimestampedEvent>,
    scratch_ops: Vec<TimestampedContextOp>,
    scratch_edges: Vec<ActionEdge>,
    scratch_kept_edges: Vec<ActionEdge>,
    scratch_touch_out: Vec<TouchOutput>,
    scratch_keys: Vec<(InputContext, ActionId, PhysicalControl)>,
    scratch_actions: Vec<ActionId>,
    scratch_move_remove: Vec<KeyCode>,
    scratch_trigger_remove: Vec<GamepadAxis>,
    next_edge_order: u16,
}

impl InputMapper {
    /// Creates a new mapper with sanitized tick rate (`>= 1` Hz) and clamped pitch limit.
    pub fn new(
        mut config: InputMapperConfig,
        profile: InputProfile,
        policy: PlaylistInputPolicy,
    ) -> Self {
        config.tick_hz = config.tick_hz.max(1);
        config.max_pitch_rad = if config.max_pitch_rad.is_finite() && config.max_pitch_rad > 0.0 {
            config.max_pitch_rad.min(89.9_f64.to_radians())
        } else {
            89.0_f64.to_radians()
        };
        let mut touch = TouchController::default_fps_layout();
        let _ = touch.apply_profile(
            profile.left_handed_touch,
            profile.effective_touch_button_scale(),
        );
        Self {
            queue: InputEventQueue::new(config.queue_capacity),
            config,
            profile,
            policy,
            context_ops: VecDeque::new(),
            context_stack: vec![InputContext::Gameplay],
            staged_context_stack: vec![InputContext::Gameplay],
            touch,
            gyro: GyroCalibrator::default(),
            gyro_available: false,
            last_gyro_ns: None,
            focused: true,
            pointer_locked: false,
            focus_gen: 1,
            discard_next_mouse_warp: false,
            zoom_magnification: 1.0,
            rendered_view_tick: None,
            last_enqueued_ns: 0,
            tick_index: 0,
            tick_start_ns: 0,
            tick_rem: 0,
            next_sequence: 0,
            last_category: InputCategory::KeyboardMouse,
            aim_yaw_rad: 0.0,
            aim_pitch_rad: 0.0,
            yaw_residual_steps: 0.0,
            pitch_residual_steps: 0.0,
            mouse_yaw_accum: 0.0,
            mouse_pitch_accum: 0.0,
            touch_yaw_accum: 0.0,
            touch_pitch_accum: 0.0,
            gyro_yaw_accum: 0.0,
            gyro_pitch_accum: 0.0,
            stick_yaw_accum: 0.0,
            stick_pitch_accum: 0.0,
            mouse_device: None,
            touch_device: None,
            pressed_move_keys: BTreeMap::new(),
            left_stick_raw: (0.0, 0.0),
            right_stick_raw: (0.0, 0.0),
            left_stick_device: None,
            right_stick_device: None,
            touch_stick: Vec2::ZERO,
            trigger_down: BTreeMap::new(),
            source_states: BTreeMap::new(),
            suppressed_sources: BTreeMap::new(),
            scratch_events: Vec::with_capacity(64),
            scratch_ops: Vec::with_capacity(8),
            scratch_edges: Vec::with_capacity(16),
            scratch_kept_edges: Vec::with_capacity(16),
            scratch_touch_out: Vec::with_capacity(8),
            scratch_keys: Vec::with_capacity(16),
            scratch_actions: Vec::with_capacity(16),
            scratch_move_remove: Vec::with_capacity(8),
            scratch_trigger_remove: Vec::with_capacity(4),
            next_edge_order: 0,
        }
    }

    /// Returns the currently staged highest-priority [`InputContext`].
    pub fn active_context(&self) -> InputContext {
        self.staged_context_stack
            .last()
            .copied()
            .unwrap_or(InputContext::Gameplay)
    }

    /// Returns the current focus generation counter.
    pub const fn focus_gen(&self) -> u32 {
        self.focus_gen
    }

    /// Returns whether the mapper currently holds window/activity focus.
    pub const fn is_focused(&self) -> bool {
        self.focused
    }

    /// Returns the current profile reference.
    pub const fn profile(&self) -> &InputProfile {
        &self.profile
    }

    /// Returns the mutable gyroscope calibrator.
    pub fn gyro_calibrator_mut(&mut self) -> &mut GyroCalibrator {
        &mut self.gyro
    }

    /// Returns the read-only touch controller (for HUD snapshots).
    pub const fn touch_controller(&self) -> &TouchController {
        &self.touch
    }

    /// Updates the rendered view tick stamped onto subsequent commands.
    pub fn set_rendered_view_tick(&mut self, tick: Option<u64>) {
        self.rendered_view_tick = tick;
    }

    /// Updates the optical zoom magnification used for look scaling (sanitized `>= 1.0`).
    pub fn set_zoom_magnification(&mut self, magnification: f32) {
        self.zoom_magnification = if magnification.is_finite() && magnification >= 1.0 {
            magnification
        } else {
            1.0
        };
    }

    /// Replaces the active [`InputProfile`], canceling touch contacts if handedness or scale changes.
    pub fn set_profile(&mut self, profile: InputProfile) {
        let _ = self.touch.apply_profile(
            profile.left_handed_touch,
            profile.effective_touch_button_scale(),
        );
        self.profile = profile;
    }

    /// Updates the active [`PlaylistInputPolicy`].
    pub fn set_policy(&mut self, policy: PlaylistInputPolicy) {
        self.policy = policy;
    }

    /// Updates the active [`ConnectionGen`] (e.g. after reconnect).
    pub fn set_connection_gen(&mut self, connection_gen: ConnectionGen) {
        self.config.connection_gen = connection_gen;
    }

    /// Returns the current `(aim_yaw_rad, aim_pitch_rad)`.
    pub const fn aim_angles_rad(&self) -> (f64, f64) {
        (self.aim_yaw_rad, self.aim_pitch_rad)
    }

    /// Returns the total events dropped or evicted by the bounded queue.
    pub const fn overflow_dropped(&self) -> u64 {
        self.queue.overflow_dropped
    }

    /// Enqueues a context push stamped at `monotonic_ns` so mid-frame transitions apply in exact order.
    pub fn push_context_at(&mut self, ctx: InputContext, monotonic_ns: u64) {
        self.last_enqueued_ns = self.last_enqueued_ns.max(monotonic_ns);
        let counter = self.queue.allocate_order_counter();
        self.context_ops.push_back(TimestampedContextOp {
            monotonic_ns,
            local_counter: counter,
            op: ContextOp::Push(ctx),
        });
        apply_context_op(&mut self.staged_context_stack, ContextOp::Push(ctx));
    }

    /// Enqueues a context push ordered immediately after the most recently pushed event.
    pub fn push_context(&mut self, ctx: InputContext) {
        self.push_context_at(ctx, self.last_enqueued_ns);
    }

    /// Enqueues a context pop stamped at `monotonic_ns`.
    pub fn pop_context_at(&mut self, ctx: InputContext, monotonic_ns: u64) {
        self.last_enqueued_ns = self.last_enqueued_ns.max(monotonic_ns);
        let counter = self.queue.allocate_order_counter();
        self.context_ops.push_back(TimestampedContextOp {
            monotonic_ns,
            local_counter: counter,
            op: ContextOp::Pop(ctx),
        });
        apply_context_op(&mut self.staged_context_stack, ContextOp::Pop(ctx));
    }

    /// Enqueues a context pop ordered immediately after the most recently pushed event.
    pub fn pop_context(&mut self, ctx: InputContext) {
        self.pop_context_at(ctx, self.last_enqueued_ns);
    }

    /// Enqueues a timestamped raw input event. Returns `false` if ignored or dropped.
    pub fn push_event(
        &mut self,
        monotonic_ns: u64,
        device_id: DeviceId,
        event: RawInputEvent,
    ) -> bool {
        let accepted = self.queue.push(
            monotonic_ns,
            self.config.seat,
            device_id,
            self.focus_gen,
            event,
        );
        if accepted {
            self.last_enqueued_ns = self.last_enqueued_ns.max(monotonic_ns);
        }
        accepted
    }

    /// Computes drift-free unconsumed `(yaw_delta_rad, pitch_delta_rad)` preview strictly from
    /// queued `MouseMotion` and `Touch` look-drag events under current zoom/sensitivity/invert.
    ///
    /// Because preview never stores pre-scaled deltas, mid-tick zoom, sensitivity, invert, warp,
    /// focus loss, context switch, or queue-overflow changes can never drift preview state.
    pub fn preview_look_delta(&self) -> (f32, f32) {
        if self.queue.overflow_cancel_pending || self.queue.is_empty() {
            return (0.0, 0.0);
        }

        let mut events: Vec<&TimestampedEvent> = self.queue.iter().collect();
        events.sort_by(|a, b| a.cmp_order(b));

        let mut ops: Vec<&TimestampedContextOp> = self.context_ops.iter().collect();
        ops.sort_by_key(|o| (o.monotonic_ns, o.local_counter));

        let mut ctx_stack = self.context_stack.clone();
        let mut focused = self.focused;
        let mut discard_warp = self.discard_next_mouse_warp;
        let mut yaw_rad = 0.0_f64;
        let mut pitch_rad = 0.0_f64;

        let has_touch = events
            .iter()
            .any(|e| matches!(e.event, RawInputEvent::Touch { .. }));
        let mut preview_contacts = if has_touch {
            Some(self.touch.seed_preview_contacts())
        } else {
            None
        };

        let zoom = self.profile.sensitivity_for_zoom(self.zoom_magnification) as f64;
        let inv_x = if self.profile.invert_x { -1.0 } else { 1.0 };
        let inv_y = if self.profile.invert_y { -1.0 } else { 1.0 };
        let mouse_scale = f64::from(self.profile.effective_mouse_rad_per_unit()) * zoom;
        let touch_scale = f64::from(self.profile.effective_touch_rad_per_px()) * zoom;

        let mut ei = 0usize;
        let mut oi = 0usize;
        while ei < events.len() || oi < ops.len() {
            let take_op = match (events.get(ei), ops.get(oi)) {
                (Some(e), Some(o)) => {
                    (o.monotonic_ns, o.local_counter) < (e.monotonic_ns, e.local_counter)
                }
                (None, Some(_)) => true,
                _ => false,
            };

            if take_op {
                let op = ops[oi].op;
                oi += 1;
                if apply_context_op(&mut ctx_stack, op) {
                    yaw_rad = 0.0;
                    pitch_rad = 0.0;
                    if let Some(map) = preview_contacts.as_mut() {
                        map.clear();
                    }
                }
                continue;
            }

            let ev = events[ei];
            ei += 1;
            if ev.focus_gen < self.focus_gen {
                continue;
            }
            let ctx = ctx_stack.last().copied().unwrap_or(InputContext::Gameplay);

            match &ev.event {
                RawInputEvent::FocusChanged { focused: f } => {
                    focused = *f;
                    if !*f {
                        discard_warp = false;
                        yaw_rad = 0.0;
                        pitch_rad = 0.0;
                        if let Some(map) = preview_contacts.as_mut() {
                            map.clear();
                        }
                    }
                }
                RawInputEvent::Suspended => {
                    focused = false;
                    discard_warp = false;
                    yaw_rad = 0.0;
                    pitch_rad = 0.0;
                    if let Some(map) = preview_contacts.as_mut() {
                        map.clear();
                    }
                }
                RawInputEvent::PointerLockChanged { locked } => {
                    if *locked {
                        discard_warp = true;
                    } else {
                        discard_warp = false;
                        yaw_rad = 0.0;
                        pitch_rad = 0.0;
                    }
                }
                RawInputEvent::DeviceDisconnected => {
                    if self.mouse_device == Some(ev.device_id) {
                        discard_warp = false;
                        yaw_rad = 0.0;
                        pitch_rad = 0.0;
                    }
                }
                RawInputEvent::ViewportChanged { .. } => {
                    if let Some(map) = preview_contacts.as_mut() {
                        map.clear();
                    }
                }
                RawInputEvent::MouseMotion { dx, dy } => {
                    if !focused || !self.policy.allow_kbm || !ctx.owns_action(ActionId::Look) {
                        continue;
                    }
                    if discard_warp {
                        discard_warp = false;
                        continue;
                    }
                    yaw_rad += -f64::from(*dx) * mouse_scale * inv_x;
                    pitch_rad += -f64::from(*dy) * mouse_scale * inv_y;
                }
                RawInputEvent::Touch {
                    contact_id,
                    phase,
                    x_px,
                    y_px,
                } => {
                    if !focused || !self.policy.allow_touch || !ctx.owns_action(ActionId::Look) {
                        continue;
                    }
                    let Some(map) = preview_contacts.as_mut() else {
                        continue;
                    };
                    let (lx, ly) = self.touch.to_safe_logical(*x_px, *y_px);
                    match phase {
                        TouchPhase::Started => {
                            map.remove(contact_id);
                            if let Some((wid, kind)) = self.touch.hit_test_kind(*x_px, *y_px) {
                                map.insert(*contact_id, (wid, kind, lx, ly));
                            }
                        }
                        TouchPhase::Moved => {
                            if let Some((_, kind, last_x, last_y)) = map.get_mut(contact_id) {
                                let dx = lx - *last_x;
                                let dy = ly - *last_y;
                                *last_x = lx;
                                *last_y = ly;
                                if matches!(kind, TouchControlKind::LookDragRegion)
                                    && dx.is_finite()
                                    && dy.is_finite()
                                {
                                    yaw_rad += -f64::from(dx) * touch_scale * inv_x;
                                    pitch_rad += -f64::from(dy) * touch_scale * inv_y;
                                }
                            }
                        }
                        TouchPhase::Ended | TouchPhase::Canceled => {
                            map.remove(contact_id);
                        }
                    }
                }
                _ => {}
            }
        }

        (yaw_rad as f32, pitch_rad as f32)
    }

    /// Returns unconsumed preview yaw delta in radians.
    pub fn preview_yaw_delta(&self) -> f32 {
        self.preview_look_delta().0
    }

    /// Returns unconsumed preview pitch delta in radians.
    pub fn preview_pitch_delta(&self) -> f32 {
        self.preview_look_delta().1
    }

    /// Advances the fixed-tick half-open window `[t_start, t_end)` using exact remainder carry and
    /// emits the resulting quantized [`TickCommand`].
    pub fn build_next_tick_command(
        &mut self,
        aim_assist_target: Option<AimAssistTarget>,
    ) -> TickCommand {
        let tick_hz = self.config.tick_hz;
        let base_dt = 1_000_000_000u64 / tick_hz;
        self.tick_rem += 1_000_000_000u64 % tick_hz;
        let tick_dt_ns = if self.tick_rem >= tick_hz {
            self.tick_rem -= tick_hz;
            base_dt + 1
        } else {
            base_dt
        };
        let tick_start_ns = self.tick_start_ns;
        let tick_end_ns = tick_start_ns.saturating_add(tick_dt_ns);
        let tick_index = self.tick_index;
        let tick_start_focus_gen = self.focus_gen;

        self.scratch_events.clear();
        self.scratch_ops.clear();
        self.scratch_edges.clear();
        self.next_edge_order = 0;

        self.mouse_yaw_accum = 0.0;
        self.mouse_pitch_accum = 0.0;
        self.touch_yaw_accum = 0.0;
        self.touch_pitch_accum = 0.0;
        self.gyro_yaw_accum = 0.0;
        self.gyro_pitch_accum = 0.0;
        self.stick_yaw_accum = 0.0;
        self.stick_pitch_accum = 0.0;

        if self.queue.take_overflow_cancel() {
            self.cancel_all_clear_suppress(0);
        }

        self.queue
            .drain_before(tick_end_ns, &mut self.scratch_events);
        self.drain_context_ops_before(tick_end_ns);

        // Interleave drained raw events and context transitions chronologically.
        let mut cursor_ns = tick_start_ns;
        let mut ei = 0usize;
        let mut oi = 0usize;
        let max_offset = tick_dt_ns.saturating_sub(1);

        while ei < self.scratch_events.len() || oi < self.scratch_ops.len() {
            let take_op = match (self.scratch_events.get(ei), self.scratch_ops.get(oi)) {
                (Some(e), Some(o)) => {
                    (o.monotonic_ns, o.local_counter) < (e.monotonic_ns, e.local_counter)
                }
                (None, Some(_)) => true,
                _ => false,
            };

            if take_op {
                let op = self.scratch_ops[oi];
                oi += 1;
                let ev_ns = op
                    .monotonic_ns
                    .clamp(tick_start_ns, tick_end_ns.saturating_sub(1));
                self.integrate_right_stick(cursor_ns, ev_ns);
                cursor_ns = ev_ns;
                let subtick = ev_ns.saturating_sub(tick_start_ns).min(max_offset) as u32;
                if apply_context_op(&mut self.context_stack, op.op) {
                    self.cancel_on_context_switch(subtick);
                }
                continue;
            }

            let ev = self.scratch_events[ei].clone();
            ei += 1;
            let ev_ns = ev
                .monotonic_ns
                .clamp(tick_start_ns, tick_end_ns.saturating_sub(1));
            self.integrate_right_stick(cursor_ns, ev_ns);
            cursor_ns = ev_ns;
            let subtick = ev_ns.saturating_sub(tick_start_ns).min(max_offset) as u32;

            // Reject events captured under a focus generation strictly older than this tick's start,
            // while allowing same-tick [FocusChanged(false), FocusChanged(true), Key] sequences.
            if ev.focus_gen < tick_start_focus_gen {
                continue;
            }
            self.process_event(&ev, ev_ns, tick_start_ns, subtick);
        }

        // Integrate trailing right-stick interval through the end of the tick window.
        self.integrate_right_stick(cursor_ns, tick_end_ns);
        self.advance_hold_timers(tick_start_ns, tick_end_ns, tick_dt_ns);

        // Compute movement vector gated on `owns_action(ActionId::Move)` (enables EditorCapture).
        let active_ctx = self
            .context_stack
            .last()
            .copied()
            .unwrap_or(InputContext::Gameplay);
        let (move_x_q, move_y_q) = if self.focused && active_ctx.owns_action(ActionId::Move) {
            self.compute_move_quantized()
        } else {
            (0, 0)
        };

        // Quantize look deltas with residual carry (ties to even; zero residual when clamped).
        let total_raw_yaw = self.mouse_yaw_accum
            + self.touch_yaw_accum
            + self.gyro_yaw_accum
            + self.stick_yaw_accum;
        let total_raw_pitch = self.mouse_pitch_accum
            + self.touch_pitch_accum
            + self.gyro_pitch_accum
            + self.stick_pitch_accum;

        let steps_per_rad = quant::ANGLE_STEPS_PER_RAD;
        let yaw_steps_f64 = total_raw_yaw * steps_per_rad + self.yaw_residual_steps;
        let unclamped_yaw_q = yaw_steps_f64.round_ties_even();
        let raw_yaw_q = unclamped_yaw_q.clamp(
            f64::from(-quant::MAX_LOOK_DELTA_Q),
            f64::from(quant::MAX_LOOK_DELTA_Q),
        ) as i32;
        self.yaw_residual_steps = if f64::from(raw_yaw_q) == unclamped_yaw_q {
            yaw_steps_f64 - f64::from(raw_yaw_q)
        } else {
            0.0
        };

        let pitch_steps_f64 = total_raw_pitch * steps_per_rad + self.pitch_residual_steps;
        let unclamped_pitch_q = pitch_steps_f64.round_ties_even();
        let raw_pitch_q = unclamped_pitch_q.clamp(
            f64::from(-quant::MAX_LOOK_DELTA_Q),
            f64::from(quant::MAX_LOOK_DELTA_Q),
        ) as i32;
        let mut pitch_hit_clamp = f64::from(raw_pitch_q) != unclamped_pitch_q;

        // Apply sanitized playlist-gated aim assist and keep `aim_assist` consistent with clamps.
        let (mut aa_yaw_q, mut aa_pitch_q) =
            self.compute_aim_assist_q(aim_assist_target, active_ctx);
        let look_yaw_delta_q = raw_yaw_q
            .saturating_add(aa_yaw_q)
            .clamp(-quant::MAX_LOOK_DELTA_Q, quant::MAX_LOOK_DELTA_Q);
        aa_yaw_q = look_yaw_delta_q - raw_yaw_q;

        let prev_yaw_rad = self.aim_yaw_rad;
        self.aim_yaw_rad = wrap_yaw_rad(prev_yaw_rad + f64::from(look_yaw_delta_q) / steps_per_rad);
        let aim_yaw_q = quantize_wrapped_yaw(self.aim_yaw_rad as f32);

        let max_pitch_rad = self.config.max_pitch_rad;
        let prev_pitch_q = (self.aim_pitch_rad * steps_per_rad)
            .round_ties_even()
            .clamp(
                f64::from(quant::MIN_AIM_PITCH_Q),
                f64::from(quant::MAX_AIM_PITCH_Q),
            ) as i32;
        let desired_pitch_delta_q = raw_pitch_q
            .saturating_add(aa_pitch_q)
            .clamp(-quant::MAX_LOOK_DELTA_Q, quant::MAX_LOOK_DELTA_Q);
        let min_pitch_q_limit =
            ((-max_pitch_rad * steps_per_rad).ceil() as i32).max(i32::from(quant::MIN_AIM_PITCH_Q));
        let max_pitch_q_limit =
            ((max_pitch_rad * steps_per_rad).floor() as i32).min(i32::from(quant::MAX_AIM_PITCH_Q));
        let new_pitch_q = prev_pitch_q
            .saturating_add(desired_pitch_delta_q)
            .clamp(min_pitch_q_limit, max_pitch_q_limit);
        let look_pitch_delta_q =
            (new_pitch_q - prev_pitch_q).clamp(-quant::MAX_LOOK_DELTA_Q, quant::MAX_LOOK_DELTA_Q);
        if look_pitch_delta_q != desired_pitch_delta_q {
            pitch_hit_clamp = true;
            // Reduce aim-assist contribution first so player input takes priority at pitch stops.
            let max_aa = look_pitch_delta_q
                - raw_pitch_q.clamp(look_pitch_delta_q.min(0), look_pitch_delta_q.max(0));
            aa_pitch_q = if aa_pitch_q >= 0 {
                aa_pitch_q.min(max_aa.max(0))
            } else {
                aa_pitch_q.max(max_aa.min(0))
            };
        }
        self.pitch_residual_steps = if pitch_hit_clamp {
            0.0
        } else {
            pitch_steps_f64 - f64::from(raw_pitch_q)
        };
        self.aim_pitch_rad = f64::from(new_pitch_q) / steps_per_rad;
        let aim_pitch_q = quantize_clamped_pitch(self.aim_pitch_rad as f32);

        // Sort edges chronologically and truncate safely while prioritizing Canceled/Released edges.
        self.scratch_edges
            .sort_by_key(|e| (e.subtick_offset_ns, e.order));
        let (edges, edges_truncated) = self.finalize_edges();

        let held_mask = self.compute_held_mask();
        let seq = self.next_sequence;
        self.next_sequence = self.next_sequence.wrapping_add(1);
        self.tick_index = self.tick_index.saturating_add(1);
        self.tick_start_ns = tick_end_ns;

        TickCommand {
            session_epoch: self.config.session_epoch,
            connection_gen: self.config.connection_gen,
            focus_gen: self.focus_gen,
            seat: self.config.seat,
            sequence: seq,
            intended_tick: tick_index,
            rendered_view_tick: self.rendered_view_tick,
            category: self.last_category,
            move_x_q,
            move_y_q,
            look_yaw_delta_q,
            look_pitch_delta_q,
            aim_yaw_q,
            aim_pitch_q,
            edges,
            edges_truncated,
            held_mask,
            aim_assist: AimAssistAdjustment {
                yaw_q: aa_yaw_q,
                pitch_q: aa_pitch_q.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16,
            },
            is_substituted: false,
        }
    }

    fn drain_context_ops_before(&mut self, end_ns: u64) {
        let needs_sort = self
            .context_ops
            .iter()
            .zip(self.context_ops.iter().skip(1))
            .any(|(a, b)| (a.monotonic_ns, a.local_counter) > (b.monotonic_ns, b.local_counter));
        if needs_sort {
            let mut v: Vec<_> = self.context_ops.drain(..).collect();
            v.sort_by_key(|o| (o.monotonic_ns, o.local_counter));
            self.context_ops.extend(v);
        }
        while let Some(front) = self.context_ops.front() {
            if front.monotonic_ns < end_ns {
                if let Some(op) = self.context_ops.pop_front() {
                    self.scratch_ops.push(op);
                }
            } else {
                break;
            }
        }
    }

    fn process_event(
        &mut self,
        ev: &TimestampedEvent,
        ev_ns: u64,
        tick_start_ns: u64,
        subtick: u32,
    ) {
        let ctx = self
            .context_stack
            .last()
            .copied()
            .unwrap_or(InputContext::Gameplay);

        match &ev.event {
            RawInputEvent::FocusChanged { focused } => {
                if *focused != self.focused {
                    self.focused = *focused;
                    self.focus_gen = self.focus_gen.wrapping_add(1);
                    if !*focused {
                        self.cancel_all_clear_suppress(subtick);
                        self.discard_next_mouse_warp = false;
                        self.last_gyro_ns = None;
                    }
                }
            }
            RawInputEvent::Suspended => {
                self.focused = false;
                self.focus_gen = self.focus_gen.wrapping_add(1);
                self.cancel_all_clear_suppress(subtick);
                self.discard_next_mouse_warp = false;
                self.last_gyro_ns = None;
            }
            RawInputEvent::PointerLockChanged { locked } => {
                self.pointer_locked = *locked;
                if *locked {
                    self.discard_next_mouse_warp = true;
                } else {
                    self.discard_next_mouse_warp = false;
                    self.mouse_yaw_accum = 0.0;
                    self.mouse_pitch_accum = 0.0;
                    self.cancel_all_clear_suppress(subtick);
                }
            }
            RawInputEvent::DeviceDisconnected => {
                self.cancel_device(ev.device_id, subtick);
            }
            RawInputEvent::GyroAvailabilityChanged { available } => {
                self.gyro_available = *available;
                if !*available {
                    self.last_gyro_ns = None;
                    self.gyro_yaw_accum = 0.0;
                    self.gyro_pitch_accum = 0.0;
                }
            }
            RawInputEvent::ViewportChanged {
                width_px,
                height_px,
                scale_factor,
                safe_insets,
                rotation,
            } => {
                self.scratch_touch_out.clear();
                self.touch.set_viewport_into(
                    *width_px,
                    *height_px,
                    *scale_factor,
                    *safe_insets,
                    *rotation,
                    &mut self.scratch_touch_out,
                );
                self.process_touch_outputs(ctx, ev.device_id, ev_ns, tick_start_ns, subtick);
            }
            RawInputEvent::TextInput(_) | RawInputEvent::ImeCommit(_) => {
                // Intentionally retained in event vocabulary for future editor/chat consumers.
            }
            RawInputEvent::Key { key, pressed } => {
                if !self.focused || !self.policy.allow_kbm {
                    return;
                }
                if !*pressed {
                    self.clear_suppressed_control(PhysicalControl::Key(*key));
                }
                if is_move_key(*key) && ctx.owns_action(ActionId::Move) {
                    if *pressed {
                        self.pressed_move_keys.insert(*key, ev.device_id);
                        self.last_category = InputCategory::KeyboardMouse;
                    } else if self.pressed_move_keys.remove(key).is_some() {
                        self.last_category = InputCategory::KeyboardMouse;
                    }
                }
                let control = PhysicalControl::Key(*key);
                self.dispatch_control_bindings(
                    ctx,
                    control,
                    *pressed,
                    ev.device_id,
                    InputCategory::KeyboardMouse,
                    ev_ns,
                    subtick,
                );
            }
            RawInputEvent::MouseButton { button, pressed } => {
                if !self.focused || !self.policy.allow_kbm {
                    return;
                }
                let control = PhysicalControl::Mouse(*button);
                if !*pressed {
                    self.clear_suppressed_control(control);
                }
                self.dispatch_control_bindings(
                    ctx,
                    control,
                    *pressed,
                    ev.device_id,
                    InputCategory::KeyboardMouse,
                    ev_ns,
                    subtick,
                );
            }
            RawInputEvent::MouseMotion { dx, dy } => {
                if !self.focused || !self.policy.allow_kbm || !ctx.owns_action(ActionId::Look) {
                    return;
                }
                if self.discard_next_mouse_warp {
                    self.discard_next_mouse_warp = false;
                    return;
                }
                self.mouse_device = Some(ev.device_id);
                let zoom = f64::from(self.profile.sensitivity_for_zoom(self.zoom_magnification));
                let scale = f64::from(self.profile.effective_mouse_rad_per_unit()) * zoom;
                let inv_x = if self.profile.invert_x { -1.0 } else { 1.0 };
                let inv_y = if self.profile.invert_y { -1.0 } else { 1.0 };
                self.mouse_yaw_accum += -f64::from(*dx) * scale * inv_x;
                self.mouse_pitch_accum += -f64::from(*dy) * scale * inv_y;
                self.last_category = InputCategory::KeyboardMouse;
            }
            RawInputEvent::MouseWheel { .. } => {
                if self.focused && self.policy.allow_kbm {
                    // Reserved for weapon-cycle / editor zoom bindings.
                }
            }
            RawInputEvent::GamepadButton { button, pressed } => {
                if !self.focused || !self.policy.allow_gamepad {
                    return;
                }
                let control = PhysicalControl::GamepadButton(*button);
                if !*pressed {
                    self.clear_suppressed_control(control);
                }
                self.dispatch_control_bindings(
                    ctx,
                    control,
                    *pressed,
                    ev.device_id,
                    InputCategory::Gamepad,
                    ev_ns,
                    subtick,
                );
            }
            RawInputEvent::GamepadAxis { axis, value } => {
                if !self.focused || !self.policy.allow_gamepad || !value.is_finite() {
                    return;
                }
                match axis {
                    GamepadAxis::LeftStickX => {
                        let old = self
                            .profile
                            .apply_stick_deadzone(self.left_stick_raw.0, self.left_stick_raw.1);
                        self.left_stick_raw.0 = value.clamp(-1.0, 1.0);
                        self.left_stick_device = Some(ev.device_id);
                        let new = self
                            .profile
                            .apply_stick_deadzone(self.left_stick_raw.0, self.left_stick_raw.1);
                        if new != old {
                            self.last_category = InputCategory::Gamepad;
                        }
                    }
                    GamepadAxis::LeftStickY => {
                        let old = self
                            .profile
                            .apply_stick_deadzone(self.left_stick_raw.0, self.left_stick_raw.1);
                        self.left_stick_raw.1 = value.clamp(-1.0, 1.0);
                        self.left_stick_device = Some(ev.device_id);
                        let new = self
                            .profile
                            .apply_stick_deadzone(self.left_stick_raw.0, self.left_stick_raw.1);
                        if new != old {
                            self.last_category = InputCategory::Gamepad;
                        }
                    }
                    GamepadAxis::RightStickX => {
                        let old = self
                            .profile
                            .apply_stick_deadzone(self.right_stick_raw.0, self.right_stick_raw.1);
                        self.right_stick_raw.0 = value.clamp(-1.0, 1.0);
                        self.right_stick_device = Some(ev.device_id);
                        let new = self
                            .profile
                            .apply_stick_deadzone(self.right_stick_raw.0, self.right_stick_raw.1);
                        if new != old {
                            self.last_category = InputCategory::Gamepad;
                        }
                    }
                    GamepadAxis::RightStickY => {
                        let old = self
                            .profile
                            .apply_stick_deadzone(self.right_stick_raw.0, self.right_stick_raw.1);
                        self.right_stick_raw.1 = value.clamp(-1.0, 1.0);
                        self.right_stick_device = Some(ev.device_id);
                        let new = self
                            .profile
                            .apply_stick_deadzone(self.right_stick_raw.0, self.right_stick_raw.1);
                        if new != old {
                            self.last_category = InputCategory::Gamepad;
                        }
                    }
                    GamepadAxis::LeftTrigger | GamepadAxis::RightTrigger => {
                        let (press_t, release_t) = self.profile.effective_trigger_thresholds();
                        let v = value.clamp(0.0, 1.0);
                        let was_down = self.trigger_down.contains_key(axis);
                        let control = PhysicalControl::GamepadTrigger(*axis);
                        if !was_down && v >= press_t {
                            self.trigger_down.insert(*axis, ev.device_id);
                            self.dispatch_control_bindings(
                                ctx,
                                control,
                                true,
                                ev.device_id,
                                InputCategory::Gamepad,
                                ev_ns,
                                subtick,
                            );
                        } else if v <= release_t {
                            self.clear_suppressed_control(control);
                            if was_down {
                                self.trigger_down.remove(axis);
                                self.dispatch_control_bindings(
                                    ctx,
                                    control,
                                    false,
                                    ev.device_id,
                                    InputCategory::Gamepad,
                                    ev_ns,
                                    subtick,
                                );
                            }
                        }
                    }
                }
            }
            RawInputEvent::Touch {
                contact_id,
                phase,
                x_px,
                y_px,
            } => {
                if !self.focused || !self.policy.allow_touch {
                    return;
                }
                self.touch_device = Some(ev.device_id);
                self.scratch_touch_out.clear();
                self.touch.handle_touch_into(
                    *contact_id,
                    *phase,
                    *x_px,
                    *y_px,
                    &mut self.scratch_touch_out,
                );
                self.process_touch_outputs(ctx, ev.device_id, ev_ns, tick_start_ns, subtick);
            }
            RawInputEvent::Gyroscope {
                wx,
                wy,
                wz,
                sample_dt_ns,
            } => {
                if !self.focused
                    || !self.policy.allow_gyro
                    || !self.profile.gyro_enabled
                    || !self.gyro_available
                    || !ctx.owns_action(ActionId::Look)
                {
                    return;
                }
                let sens = self.profile.effective_gyro_sensitivity()
                    * self.profile.sensitivity_for_zoom(self.zoom_magnification);
                if let Some((dyaw, dpitch)) = self.gyro.integrate_sample_checked(
                    *wx,
                    *wy,
                    *wz,
                    *sample_dt_ns,
                    ev.monotonic_ns,
                    self.last_gyro_ns,
                    self.touch.rotation(),
                    sens,
                ) {
                    self.last_gyro_ns = Some(ev.monotonic_ns);
                    let inv_x = if self.profile.invert_x { -1.0 } else { 1.0 };
                    let inv_y = if self.profile.invert_y { -1.0 } else { 1.0 };
                    self.gyro_yaw_accum += dyaw * inv_x;
                    self.gyro_pitch_accum += dpitch * inv_y;
                    self.last_category = InputCategory::TouchGyro;
                }
            }
        }
    }

    fn process_touch_outputs(
        &mut self,
        ctx: InputContext,
        device_id: DeviceId,
        ev_ns: u64,
        _tick_start_ns: u64,
        subtick: u32,
    ) {
        let count = self.scratch_touch_out.len();
        for idx in 0..count {
            let out = self.scratch_touch_out[idx];
            match out {
                TouchOutput::None => {}
                TouchOutput::StickMoved(offset) => {
                    if ctx.owns_action(ActionId::Move) {
                        if offset != self.touch_stick && offset != Vec2::ZERO {
                            self.last_category = InputCategory::Touch;
                        }
                        self.touch_stick = offset;
                    } else {
                        self.touch_stick = Vec2::ZERO;
                    }
                }
                TouchOutput::LookDragged { dx, dy } => {
                    if ctx.owns_action(ActionId::Look) {
                        let zoom =
                            f64::from(self.profile.sensitivity_for_zoom(self.zoom_magnification));
                        let scale = f64::from(self.profile.effective_touch_rad_per_px()) * zoom;
                        let inv_x = if self.profile.invert_x { -1.0 } else { 1.0 };
                        let inv_y = if self.profile.invert_y { -1.0 } else { 1.0 };
                        self.touch_yaw_accum += -f64::from(dx) * scale * inv_x;
                        self.touch_pitch_accum += -f64::from(dy) * scale * inv_y;
                        self.last_category = InputCategory::Touch;
                    }
                }
                TouchOutput::ButtonPressed { action, widget_id } => {
                    if ctx.owns_action(action) {
                        self.process_action_source(
                            ctx,
                            action,
                            PhysicalControl::TouchWidget(widget_id),
                            true,
                            device_id,
                            InputCategory::Touch,
                            ev_ns,
                            subtick,
                        );
                    }
                }
                TouchOutput::ButtonReleased { action, widget_id } => {
                    let control = PhysicalControl::TouchWidget(widget_id);
                    self.clear_suppressed_control(control);
                    self.process_action_source(
                        ctx,
                        action,
                        control,
                        false,
                        device_id,
                        InputCategory::Touch,
                        ev_ns,
                        subtick,
                    );
                }
                TouchOutput::ButtonCanceled { action, widget_id } => {
                    let control = PhysicalControl::TouchWidget(widget_id);
                    self.clear_suppressed_control(control);
                    let key = (ctx, action, control);
                    if let Some(st) = self.source_states.remove(&key)
                        && st.logical_active
                        && !self.is_action_active(ctx, action)
                    {
                        self.emit_edge(action, ActionEdgeKind::Canceled, subtick);
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn dispatch_control_bindings(
        &mut self,
        ctx: InputContext,
        control: PhysicalControl,
        pressed: bool,
        device_id: DeviceId,
        category: InputCategory,
        ev_ns: u64,
        subtick: u32,
    ) {
        self.scratch_actions.clear();
        for entry in self.profile.bindings.entries_for_control(ctx, control) {
            if ctx.owns_action(entry.action) && !self.scratch_actions.contains(&entry.action) {
                self.scratch_actions.push(entry.action);
            }
        }
        let n = self.scratch_actions.len();
        for i in 0..n {
            let action = self.scratch_actions[i];
            self.process_action_source(
                ctx, action, control, pressed, device_id, category, ev_ns, subtick,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn process_action_source(
        &mut self,
        ctx: InputContext,
        action: ActionId,
        control: PhysicalControl,
        pressed: bool,
        device_id: DeviceId,
        category: InputCategory,
        ev_ns: u64,
        subtick: u32,
    ) {
        let key = (ctx, action, control);
        let mode = self
            .profile
            .bindings
            .effective_mode(ctx, action, control, &self.profile);

        if !pressed {
            let Some(mut st) = self.source_states.get(&key).copied() else {
                // Never emit a spurious Released edge for a source that was not active.
                return;
            };
            // Evaluate pending hold threshold right up to the release timestamp.
            if st.phys_down
                && !st.hold_fired
                && let Some(threshold_ns) = hold_threshold_ns(st.mode, self.config.tick_hz)
                && threshold_ns > 0
            {
                let dt = ev_ns.saturating_sub(st.last_eval_ns);
                if u128::from(st.held_ns) + u128::from(dt) >= threshold_ns {
                    let was_active = self.is_action_active(ctx, action);
                    st.hold_fired = true;
                    st.logical_active = true;
                    st.held_ns = st.held_ns.saturating_add(dt);
                    st.last_eval_ns = ev_ns;
                    self.source_states.insert(key, st);
                    if !was_active {
                        self.emit_edge(action, ActionEdgeKind::Pressed, subtick);
                    }
                }
            }

            match st.mode {
                ActivationMode::Press | ActivationMode::Hold { .. } => {
                    self.source_states.remove(&key);
                    if st.logical_active {
                        self.last_category = category;
                        if !self.is_action_active(ctx, action) {
                            self.emit_edge(action, ActionEdgeKind::Released, subtick);
                        }
                    }
                }
                ActivationMode::Toggle => {
                    if let Some(entry) = self.source_states.get_mut(&key) {
                        entry.phys_down = false;
                        if !entry.logical_active {
                            self.source_states.remove(&key);
                        }
                    }
                }
                ActivationMode::TapOrHold { hold_ticks } => {
                    self.source_states.remove(&key);
                    self.last_category = category;
                    if st.hold_fired {
                        if !self.is_action_active(ctx, action) {
                            self.emit_edge(action, ActionEdgeKind::Released, subtick);
                        }
                    } else if hold_ticks > 0 && !self.is_action_active(ctx, action) {
                        self.emit_edge(action, ActionEdgeKind::Pressed, subtick);
                        self.emit_edge(action, ActionEdgeKind::Released, subtick);
                    }
                }
            }
            return;
        }

        if self.suppressed_sources.contains_key(&key) {
            return;
        }
        if self.source_states.get(&key).is_some_and(|s| s.phys_down) {
            return;
        }

        self.last_category = category;
        match mode {
            ActivationMode::Press => {
                let was_active = self.is_action_active(ctx, action);
                self.source_states.insert(
                    key,
                    SourceActivation {
                        mode,
                        phys_down: true,
                        held_ns: 0,
                        hold_fired: true,
                        logical_active: true,
                        device_id,
                        last_eval_ns: ev_ns,
                    },
                );
                if !was_active {
                    self.emit_edge(action, ActionEdgeKind::Pressed, subtick);
                }
            }
            ActivationMode::Toggle => {
                let already_on = self
                    .source_states
                    .get(&key)
                    .is_some_and(|s| s.logical_active);
                if already_on {
                    self.source_states.remove(&key);
                    if !self.is_action_active(ctx, action) {
                        self.emit_edge(action, ActionEdgeKind::Released, subtick);
                    }
                } else {
                    let was_active = self.is_action_active(ctx, action);
                    self.source_states.insert(
                        key,
                        SourceActivation {
                            mode,
                            phys_down: true,
                            held_ns: 0,
                            hold_fired: true,
                            logical_active: true,
                            device_id,
                            last_eval_ns: ev_ns,
                        },
                    );
                    if !was_active {
                        self.emit_edge(action, ActionEdgeKind::Pressed, subtick);
                    }
                }
            }
            ActivationMode::Hold { threshold_ticks } => {
                let immediate = threshold_ticks == 0;
                let was_active = self.is_action_active(ctx, action);
                self.source_states.insert(
                    key,
                    SourceActivation {
                        mode,
                        phys_down: true,
                        held_ns: 0,
                        hold_fired: immediate,
                        logical_active: immediate,
                        device_id,
                        last_eval_ns: ev_ns,
                    },
                );
                if immediate && !was_active {
                    self.emit_edge(action, ActionEdgeKind::Pressed, subtick);
                }
            }
            ActivationMode::TapOrHold { hold_ticks } => {
                let immediate = hold_ticks == 0;
                let was_active = self.is_action_active(ctx, action);
                self.source_states.insert(
                    key,
                    SourceActivation {
                        mode,
                        phys_down: true,
                        held_ns: 0,
                        hold_fired: immediate,
                        logical_active: immediate,
                        device_id,
                        last_eval_ns: ev_ns,
                    },
                );
                if immediate && !was_active {
                    self.emit_edge(action, ActionEdgeKind::Pressed, subtick);
                }
            }
        }
    }

    fn advance_hold_timers(&mut self, tick_start_ns: u64, tick_end_ns: u64, tick_dt_ns: u64) {
        self.scratch_keys.clear();
        for (&key, st) in &self.source_states {
            if st.phys_down && !st.hold_fired {
                self.scratch_keys.push(key);
            }
        }
        let max_offset = tick_dt_ns.saturating_sub(1);
        for i in 0..self.scratch_keys.len() {
            let key = self.scratch_keys[i];
            let Some(mut st) = self.source_states.get(&key).copied() else {
                continue;
            };
            let Some(threshold_ns) = hold_threshold_ns(st.mode, self.config.tick_hz) else {
                continue;
            };
            let eval_start = st.last_eval_ns.max(tick_start_ns);
            let dt = tick_end_ns.saturating_sub(eval_start);
            if u128::from(st.held_ns) + u128::from(dt) >= threshold_ns {
                let rem = threshold_ns.saturating_sub(u128::from(st.held_ns)) as u64;
                let cross_ns = eval_start.saturating_add(rem);
                let subtick = cross_ns.saturating_sub(tick_start_ns).min(max_offset) as u32;
                let was_active = self.is_action_active(key.0, key.1);
                st.held_ns = st.held_ns.saturating_add(dt);
                st.last_eval_ns = tick_end_ns;
                st.hold_fired = true;
                st.logical_active = true;
                self.source_states.insert(key, st);
                if !was_active {
                    self.emit_edge(key.1, ActionEdgeKind::Pressed, subtick);
                }
            } else {
                st.held_ns = st.held_ns.saturating_add(dt);
                st.last_eval_ns = tick_end_ns;
                self.source_states.insert(key, st);
            }
        }
    }

    fn integrate_right_stick(&mut self, start_ns: u64, end_ns: u64) {
        if end_ns <= start_ns || !self.focused || !self.policy.allow_gamepad {
            return;
        }
        let ctx = self
            .context_stack
            .last()
            .copied()
            .unwrap_or(InputContext::Gameplay);
        if !ctx.owns_action(ActionId::Look) {
            return;
        }
        let (sx, sy) = self
            .profile
            .apply_stick_deadzone(self.right_stick_raw.0, self.right_stick_raw.1);
        if sx == 0.0 && sy == 0.0 {
            return;
        }
        let dt_s = (end_ns - start_ns) as f64 * 1e-9;
        let speed = f64::from(self.profile.effective_stick_turn_speed())
            * f64::from(self.profile.sensitivity_for_zoom(self.zoom_magnification));
        let inv_x = if self.profile.invert_x { -1.0 } else { 1.0 };
        let inv_y = if self.profile.invert_y { -1.0 } else { 1.0 };
        // Pushing right stick right (+X) turns right (-yaw); pushing up (+Y) looks up (+pitch).
        self.stick_yaw_accum += -f64::from(sx) * speed * dt_s * inv_x;
        self.stick_pitch_accum += f64::from(sy) * speed * dt_s * inv_y;
    }

    fn compute_move_quantized(&self) -> (i16, i16) {
        let mut kx = 0.0_f32;
        let mut ky = 0.0_f32;
        for &key in self.pressed_move_keys.keys() {
            match key {
                KeyCode::KeyW | KeyCode::ArrowUp => ky += 1.0,
                KeyCode::KeyS | KeyCode::ArrowDown => ky -= 1.0,
                KeyCode::KeyD | KeyCode::ArrowRight => kx += 1.0,
                KeyCode::KeyA | KeyCode::ArrowLeft => kx -= 1.0,
                _ => {}
            }
        }
        let (gx, gy) = self
            .profile
            .apply_stick_deadzone(self.left_stick_raw.0, self.left_stick_raw.1);
        let mut combined = Vec2::new(
            kx.clamp(-1.0, 1.0) + gx + self.touch_stick.x,
            ky.clamp(-1.0, 1.0) + gy + self.touch_stick.y,
        );
        if !combined.is_finite() {
            combined = Vec2::ZERO;
        }
        combined = combined.clamp_length_max(1.0);
        let mx = (f64::from(combined.x) * quant::MOVE_SCALE)
            .round_ties_even()
            .clamp(f64::from(quant::MIN_MOVE_Q), f64::from(quant::MAX_MOVE_Q))
            as i16;
        let my = (f64::from(combined.y) * quant::MOVE_SCALE)
            .round_ties_even()
            .clamp(f64::from(quant::MIN_MOVE_Q), f64::from(quant::MAX_MOVE_Q))
            as i16;
        (mx, my)
    }

    fn compute_aim_assist_q(
        &self,
        target: Option<AimAssistTarget>,
        ctx: InputContext,
    ) -> (i32, i32) {
        let cfg = self.policy.aim_assist;
        if !cfg.enabled || !self.focused || !ctx.owns_action(ActionId::Look) {
            return (0, 0);
        }
        let Some(t) = target else {
            return (0, 0);
        };
        if !t.yaw_error_rad.is_finite()
            || !t.pitch_error_rad.is_finite()
            || !t.strength.is_finite()
            || !cfg.max_yaw_rad_per_tick.is_finite()
            || !cfg.max_pitch_rad_per_tick.is_finite()
        {
            return (0, 0);
        }
        let strength = t.strength.clamp(0.0, 1.0) as f64;
        let max_y = f64::from(cfg.max_yaw_rad_per_tick.max(0.0));
        let max_p = f64::from(cfg.max_pitch_rad_per_tick.max(0.0));
        let dy = (f64::from(t.yaw_error_rad) * strength).clamp(-max_y, max_y);
        let dp = (f64::from(t.pitch_error_rad) * strength).clamp(-max_p, max_p);
        let y_q = (dy * quant::ANGLE_STEPS_PER_RAD).round_ties_even().clamp(
            f64::from(-quant::MAX_AIM_ASSIST_YAW_Q),
            f64::from(quant::MAX_AIM_ASSIST_YAW_Q),
        ) as i32;
        let p_q = (dp * quant::ANGLE_STEPS_PER_RAD).round_ties_even().clamp(
            f64::from(-quant::MAX_AIM_ASSIST_PITCH_Q),
            f64::from(quant::MAX_AIM_ASSIST_PITCH_Q),
        ) as i32;
        (y_q, p_q)
    }

    fn clear_suppressed_control(&mut self, control: PhysicalControl) {
        self.scratch_keys.clear();
        for &key in self.suppressed_sources.keys() {
            if key.2 == control {
                self.scratch_keys.push(key);
            }
        }
        for i in 0..self.scratch_keys.len() {
            self.suppressed_sources.remove(&self.scratch_keys[i]);
        }
    }

    fn cancel_on_context_switch(&mut self, subtick: u32) {
        self.scratch_actions.clear();
        self.scratch_keys.clear();
        for (&key, st) in &self.source_states {
            if st.logical_active && !self.scratch_actions.contains(&key.1) {
                self.scratch_actions.push(key.1);
            }
            if st.phys_down {
                self.suppressed_sources.insert(key, st.device_id);
            }
            self.scratch_keys.push(key);
        }
        self.source_states.clear();
        for i in 0..self.scratch_actions.len() {
            let a = self.scratch_actions[i];
            self.emit_edge(a, ActionEdgeKind::Canceled, subtick);
        }
        self.pressed_move_keys.clear();
        self.touch_stick = Vec2::ZERO;
        let new_ctx = self
            .context_stack
            .last()
            .copied()
            .unwrap_or(InputContext::Gameplay);
        if !new_ctx.owns_action(ActionId::Look) {
            self.mouse_yaw_accum = 0.0;
            self.mouse_pitch_accum = 0.0;
            self.touch_yaw_accum = 0.0;
            self.touch_pitch_accum = 0.0;
            self.gyro_yaw_accum = 0.0;
            self.gyro_pitch_accum = 0.0;
            self.stick_yaw_accum = 0.0;
            self.stick_pitch_accum = 0.0;
        }
        self.trigger_down.clear();
        self.scratch_touch_out.clear();
        self.touch.cancel_all_into(&mut self.scratch_touch_out);
        for i in 0..self.scratch_touch_out.len() {
            if let TouchOutput::ButtonCanceled { action, .. } = self.scratch_touch_out[i]
                && !self.scratch_actions.contains(&action)
            {
                self.scratch_actions.push(action);
                self.emit_edge(action, ActionEdgeKind::Canceled, subtick);
            }
        }
        self.touch_stick = Vec2::ZERO;
    }

    fn cancel_all_clear_suppress(&mut self, subtick: u32) {
        self.scratch_actions.clear();
        for (&(_, action, _), st) in &self.source_states {
            if st.logical_active && !self.scratch_actions.contains(&action) {
                self.scratch_actions.push(action);
            }
        }
        self.source_states.clear();
        self.suppressed_sources.clear();
        self.pressed_move_keys.clear();
        self.trigger_down.clear();
        self.left_stick_raw = (0.0, 0.0);
        self.right_stick_raw = (0.0, 0.0);
        self.touch_stick = Vec2::ZERO;
        self.mouse_yaw_accum = 0.0;
        self.mouse_pitch_accum = 0.0;
        self.touch_yaw_accum = 0.0;
        self.touch_pitch_accum = 0.0;
        self.gyro_yaw_accum = 0.0;
        self.gyro_pitch_accum = 0.0;
        self.stick_yaw_accum = 0.0;
        self.stick_pitch_accum = 0.0;

        self.scratch_touch_out.clear();
        self.touch.cancel_all_into(&mut self.scratch_touch_out);
        for i in 0..self.scratch_touch_out.len() {
            if let TouchOutput::ButtonCanceled { action, .. } = self.scratch_touch_out[i]
                && !self.scratch_actions.contains(&action)
            {
                self.scratch_actions.push(action);
            }
        }

        for i in 0..self.scratch_actions.len() {
            let a = self.scratch_actions[i];
            self.emit_edge(a, ActionEdgeKind::Canceled, subtick);
        }
    }

    fn cancel_device(&mut self, device_id: DeviceId, subtick: u32) {
        self.scratch_keys.clear();
        self.scratch_actions.clear();
        for (&key, st) in &self.source_states {
            if st.device_id == device_id {
                self.scratch_keys.push(key);
                if st.logical_active && !self.scratch_actions.contains(&key.1) {
                    self.scratch_actions.push(key.1);
                }
            }
        }
        for i in 0..self.scratch_keys.len() {
            self.source_states.remove(&self.scratch_keys[i]);
        }

        // Remove suppressed entries owned by the disconnected device so reconnecting works cleanly.
        self.scratch_keys.clear();
        for (&key, &dev) in &self.suppressed_sources {
            if dev == device_id {
                self.scratch_keys.push(key);
            }
        }
        for i in 0..self.scratch_keys.len() {
            self.suppressed_sources.remove(&self.scratch_keys[i]);
        }

        // Emit Canceled only for actions that have zero remaining logical_active sources.
        for i in 0..self.scratch_actions.len() {
            let action = self.scratch_actions[i];
            let still_held = self
                .source_states
                .iter()
                .any(|(&(_, a, _), st)| a == action && st.logical_active);
            if !still_held {
                self.emit_edge(action, ActionEdgeKind::Canceled, subtick);
            }
        }

        self.scratch_move_remove.clear();
        for (&k, &dev) in &self.pressed_move_keys {
            if dev == device_id {
                self.scratch_move_remove.push(k);
            }
        }
        for i in 0..self.scratch_move_remove.len() {
            self.pressed_move_keys.remove(&self.scratch_move_remove[i]);
        }

        self.scratch_trigger_remove.clear();
        for (&axis, &dev) in &self.trigger_down {
            if dev == device_id {
                self.scratch_trigger_remove.push(axis);
            }
        }
        for i in 0..self.scratch_trigger_remove.len() {
            self.trigger_down.remove(&self.scratch_trigger_remove[i]);
        }

        if self.left_stick_device == Some(device_id) {
            self.left_stick_raw = (0.0, 0.0);
            self.left_stick_device = None;
        }
        if self.right_stick_device == Some(device_id) {
            self.right_stick_raw = (0.0, 0.0);
            self.right_stick_device = None;
            self.stick_yaw_accum = 0.0;
            self.stick_pitch_accum = 0.0;
        }
        if self.mouse_device == Some(device_id) {
            self.mouse_yaw_accum = 0.0;
            self.mouse_pitch_accum = 0.0;
            self.discard_next_mouse_warp = false;
            self.mouse_device = None;
        }
        if self.touch_device == Some(device_id) {
            self.touch_yaw_accum = 0.0;
            self.touch_pitch_accum = 0.0;
            self.touch_stick = Vec2::ZERO;
            self.touch_device = None;
            self.scratch_touch_out.clear();
            self.touch.cancel_all_into(&mut self.scratch_touch_out);
            for i in 0..self.scratch_touch_out.len() {
                if let TouchOutput::ButtonCanceled { action, .. } = self.scratch_touch_out[i]
                    && !self.scratch_actions.contains(&action)
                {
                    let still_held = self
                        .source_states
                        .iter()
                        .any(|(&(_, a, _), st)| a == action && st.logical_active);
                    if !still_held {
                        self.scratch_actions.push(action);
                        self.emit_edge(action, ActionEdgeKind::Canceled, subtick);
                    }
                }
            }
        }
    }

    fn is_action_active(&self, ctx: InputContext, action: ActionId) -> bool {
        self.source_states
            .iter()
            .any(|(&(c, a, _), st)| c == ctx && a == action && st.logical_active)
    }

    fn compute_held_mask(&self) -> u64 {
        let mut mask = 0u64;
        for (&(_, action, _), st) in &self.source_states {
            if st.logical_active
                && let Some(bit) = action.bit_index()
            {
                mask |= 1u64 << bit;
            }
        }
        mask
    }

    fn emit_edge(&mut self, action: ActionId, kind: ActionEdgeKind, subtick_offset_ns: u32) {
        if action.try_to_wire().is_none() {
            return;
        }
        let order = self.next_edge_order;
        self.next_edge_order = self.next_edge_order.saturating_add(1);
        self.scratch_edges.push(ActionEdge {
            action,
            kind,
            subtick_offset_ns,
            order,
        });
    }

    fn finalize_edges(&mut self) -> (Vec<ActionEdge>, bool) {
        if self.scratch_edges.len() <= quant::MAX_EDGES_PER_TICK {
            return (self.scratch_edges.clone(), false);
        }
        // Prioritize Canceled > Released > Pressed, and high-impact combat actions first.
        self.scratch_kept_edges.clear();
        self.scratch_kept_edges
            .extend_from_slice(&self.scratch_edges);
        self.scratch_kept_edges.sort_by_key(|e| {
            let kind_rank = match e.kind {
                ActionEdgeKind::Canceled => 0u8,
                ActionEdgeKind::Released => 1u8,
                ActionEdgeKind::Pressed => 2u8,
            };
            (
                kind_rank,
                action_priority(e.action),
                e.subtick_offset_ns,
                e.order,
            )
        });
        self.scratch_kept_edges.truncate(quant::MAX_EDGES_PER_TICK);
        self.scratch_kept_edges
            .sort_by_key(|e| (e.subtick_offset_ns, e.order));
        (self.scratch_kept_edges.clone(), true)
    }
}

/// Returns `true` if `ctx` stack top changed. Deduplicates entries and preserves `Gameplay` floor.
fn apply_context_op(stack: &mut Vec<InputContext>, op: ContextOp) -> bool {
    let prev_top = stack.last().copied().unwrap_or(InputContext::Gameplay);
    match op {
        ContextOp::Push(ctx) => {
            if !stack.contains(&ctx) {
                stack.push(ctx);
                stack.sort_unstable();
            }
        }
        ContextOp::Pop(ctx) => {
            if ctx != InputContext::Gameplay {
                stack.retain(|&c| c != ctx);
            }
        }
    }
    let new_top = stack.last().copied().unwrap_or(InputContext::Gameplay);
    new_top != prev_top
}

const fn is_move_key(key: KeyCode) -> bool {
    matches!(
        key,
        KeyCode::KeyW
            | KeyCode::KeyA
            | KeyCode::KeyS
            | KeyCode::KeyD
            | KeyCode::ArrowUp
            | KeyCode::ArrowDown
            | KeyCode::ArrowLeft
            | KeyCode::ArrowRight
    )
}

const fn hold_threshold_ns(mode: ActivationMode, tick_hz: u64) -> Option<u128> {
    let ticks = match mode {
        ActivationMode::Hold { threshold_ticks } => threshold_ticks,
        ActivationMode::TapOrHold { hold_ticks } => hold_ticks,
        ActivationMode::Press | ActivationMode::Toggle => return None,
    };
    Some((ticks as u128) * 1_000_000_000u128 / tick_hz as u128)
}

/// Priority ordering for overflow cancellation / edge retention (lower value = higher priority).
pub(crate) const fn action_priority(action: ActionId) -> u8 {
    match action {
        ActionId::Fire => 0,
        ActionId::Throw => 1,
        ActionId::AbilityPrimary => 2,
        ActionId::AbilitySecondary => 3,
        ActionId::Melee => 4,
        ActionId::Aim => 5,
        ActionId::Reload => 6,
        ActionId::Interact => 7,
        ActionId::Jump => 8,
        ActionId::Sprint => 9,
        ActionId::Crouch => 10,
        _ => 20,
    }
}
