//! Full fixed-tick input mapper implementing `docs/logic/04-input.md` §§04.1–04.3.
//!
//! Responsibilities:
//! - Ingests timestamped raw events via a bounded [`InputEventQueue`].
//! - Maintains a descending-priority [`InputContext`] stack with edge consumption and
//!   inherited-hold suppression.
//! - Tracks active physical source sets per action (two keys bound to one action keep it held
//!   until both release).
//! - Processes half-open tick windows `[t_start, t_end)`, preserving exact press/release edges
//!   (a 4 ms→9 ms tap produces one press and one release even if ending unheld).
//! - Integrates stick and gyroscope angular rates strictly over their active subintervals.
//! - Consumes mouse and touch drag deltas once without multiplying by `dt`.
//! - Carries fractional look quantization residuals across ticks so tiny motions are never lost.
//! - Maintains a live look-preview accumulator retired cleanly as ticks consume deltas.
//! - Emits synthetic [`ActionEdgeKind::Canceled`] on focus loss, disconnect, rotation, or
//!   context switches so charged actions never misfire.

use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;

use rg_contracts::{
    quant, ActionEdge, ActionEdgeKind, ActionId, AimAssistAdjustment, ConnectionGen, InputCategory,
    SeatId, Tick, TickCommand, Vec2, WorldEpoch,
};

use crate::bindings::{ActivationMode, InputContext, InputProfile, PhysicalControl};
use crate::device::{DisplayRotation, GamepadAxis, InputEventQueue, KeyCode, RawInputEvent};
use crate::touch::{TouchController, TouchOutput};

/// Playlist-level input policy governing allowed categories and optional aim assistance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaylistInputPolicy {
    /// Whether keyboard/mouse input is accepted.
    pub allow_kbm: bool,
    /// Whether gamepad input is accepted.
    pub allow_gamepad: bool,
    /// Whether touch input is accepted.
    pub allow_touch: bool,
    /// Whether gyroscope input is accepted.
    pub allow_gyro: bool,
    /// Optional capped aim assistance (default OFF per `docs/logic/04-input.md` §04.3).
    pub aim_assist: AimAssistConfig,
}

impl Default for PlaylistInputPolicy {
    fn default() -> Self {
        Self {
            allow_kbm: true,
            allow_gamepad: true,
            allow_touch: true,
            allow_gyro: true,
            aim_assist: AimAssistConfig::disabled(),
        }
    }
}

/// Optional explicit, capped aim-assist configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AimAssistConfig {
    /// Disabled by default in competitive playlists.
    pub enabled: bool,
    /// Maximum yaw correction per 60 Hz tick (radians).
    pub max_yaw_rad_per_tick: f32,
    /// Maximum pitch correction per 60 Hz tick (radians).
    pub max_pitch_rad_per_tick: f32,
}

impl AimAssistConfig {
    /// Aim assistance fully disabled.
    pub const fn disabled() -> Self {
        Self {
            enabled: false,
            max_yaw_rad_per_tick: 0.0,
            max_pitch_rad_per_tick: 0.0,
        }
    }
}

/// Candidate eligible visible target supplied by gameplay when playlist aim assist is enabled.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AimAssistTarget {
    /// Yaw error from current aim to target (radians).
    pub yaw_error_rad: f32,
    /// Pitch error from current aim to target (radians).
    pub pitch_error_rad: f32,
    /// Strength factor in `[0.0, 1.0]`.
    pub strength: f32,
}

/// Stationary-bias calibrator and orientation transformer for device gyroscopes.
#[derive(Debug, Clone, Copy)]
pub struct GyroCalibrator {
    /// Estimated stationary angular velocity bias (rad/s).
    pub bias: (f32, f32, f32),
    accum: (f64, f64, f64),
    samples: u32,
    /// Maximum valid sample gap in nanoseconds before dropping stale resume data (default 50 ms).
    pub max_sample_dt_ns: u64,
}

impl Default for GyroCalibrator {
    fn default() -> Self {
        Self {
            bias: (0.0, 0.0, 0.0),
            accum: (0.0, 0.0, 0.0),
            samples: 0,
            max_sample_dt_ns: 50_000_000,
        }
    }
}

impl GyroCalibrator {
    /// Clears calibration accumulators and starts a fresh stationary capture.
    pub fn begin_calibration(&mut self) {
        self.accum = (0.0, 0.0, 0.0);
        self.samples = 0;
    }

    /// Feeds a stationary sample while the device is explicitly held still.
    pub fn push_stationary_sample(&mut self, wx: f32, wy: f32, wz: f32) {
        if !wx.is_finite() || !wy.is_finite() || !wz.is_finite() {
            return;
        }
        self.accum.0 += wx as f64;
        self.accum.1 += wy as f64;
        self.accum.2 += wz as f64;
        self.samples += 1;
        let inv = 1.0 / self.samples as f64;
        self.bias = (
            (self.accum.0 * inv) as f32,
            (self.accum.1 * inv) as f32,
            (self.accum.2 * inv) as f32,
        );
    }

    /// Converts a raw gyroscope sample into `(yaw_delta_rad, pitch_delta_rad)` rotated for
    /// the current [`DisplayRotation`]. Returns `None` on invalid numbers or excessive resume gaps.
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
        let cx = wx - self.bias.0;
        let cy = wy - self.bias.1;
        let _cz = wz - self.bias.2;
        // Map device axes to display axes (yaw around screen up, pitch around screen right).
        let (yaw_rate, pitch_rate) = match rotation {
            DisplayRotation::Deg0 => (cy, cx),
            DisplayRotation::Deg90 => (-cx, cy),
            DisplayRotation::Deg180 => (-cy, -cx),
            DisplayRotation::Deg270 => (cx, -cy),
        };
        let dt_s = sample_dt_ns as f64 * 1e-9;
        let s = sensitivity as f64;
        Some((yaw_rate as f64 * dt_s * s, pitch_rate as f64 * dt_s * s))
    }
}

/// Configuration for [`InputMapper`].
#[derive(Debug, Clone, Copy)]
pub struct InputMapperConfig {
    /// Owning seat ID.
    pub seat: SeatId,
    /// Active session/world epoch.
    pub session_epoch: WorldEpoch,
    /// Active connection generation.
    pub connection_gen: ConnectionGen,
    /// Fixed simulation rate in Hz (default 60).
    pub tick_hz: u64,
    /// Bounded queue capacity for raw device events.
    pub queue_capacity: usize,
    /// Pitch clamp in radians (default ±89°).
    pub max_pitch_rad: f64,
    /// Playlist fairness policy.
    pub policy: PlaylistInputPolicy,
}

impl Default for InputMapperConfig {
    fn default() -> Self {
        Self {
            seat: SeatId(0),
            session_epoch: WorldEpoch(0),
            connection_gen: ConnectionGen(0),
            tick_hz: 60,
            queue_capacity: 1024,
            max_pitch_rad: 89.0_f64.to_radians(),
            policy: PlaylistInputPolicy::default(),
        }
    }
}

#[derive(Debug, Default)]
struct ActionRuntimeState {
    active_sources: HashSet<PhysicalControl>,
    toggle_active: bool,
    held_ticks: u32,
    hold_fired: bool,
    suppressed_until_neutral: bool,
}

/// Local per-seat input mapper converting raw platform events into deterministic [`TickCommand`]s.
#[derive(Debug)]
pub struct InputMapper {
    config: InputMapperConfig,
    /// Editable profile (bindings, dead zones, sensitivity, toggles, accessibility).
    pub profile: InputProfile,
    /// Multitouch virtual controller and safe-area layout engine.
    pub touch: TouchController,
    /// Gyroscope calibrator.
    pub gyro: GyroCalibrator,
    queue: InputEventQueue,
    context_stack: Vec<InputContext>,
    focus_gen: u32,
    focused: bool,
    pointer_locked: bool,
    discard_next_mouse_warp: bool,
    gyro_available: bool,
    next_sequence: u32,
    tick_start_ns: u64,
    tick_accum_rem_num: u64,

    // Digital / continuous state
    key_move: (bool, bool, bool, bool), // (W, S, A, D)
    left_stick_raw: Vec2,
    right_stick_raw: Vec2,
    left_trigger_down: bool,
    right_trigger_down: bool,
    actions: HashMap<ActionId, ActionRuntimeState>,
    held_mask: u64,

    // Aim & quantization residuals
    yaw_rad: f64,
    pitch_rad: f64,
    yaw_delta_accum: f64,
    pitch_delta_accum: f64,
    yaw_residual: f64,
    pitch_residual: f64,
    preview_yaw_delta: f64,
    preview_pitch_delta: f64,
    current_zoom: f32,
    last_category: InputCategory,
    pending_edges: Vec<ActionEdge>,
    edge_order_counter: u16,
    /// Optional target hint when playlist aim assist is explicitly enabled.
    pub pending_aim_assist_target: Option<AimAssistTarget>,
    /// Cumulative number of synthetic cancellations issued.
    pub cancel_event_count: u64,
}

impl InputMapper {
    /// Creates a new input mapper anchored at `start_ns`.
    pub fn new(config: InputMapperConfig, profile: InputProfile, start_ns: u64) -> Self {
        let mut touch = TouchController::default_fps_layout();
        touch.apply_profile(profile.left_handed_touch, profile.touch_button_scale);
        Self {
            queue: InputEventQueue::new(config.queue_capacity),
            config,
            profile,
            touch,
            gyro: GyroCalibrator::default(),
            context_stack: vec![InputContext::Gameplay],
            focus_gen: 1,
            focused: true,
            pointer_locked: false,
            discard_next_mouse_warp: false,
            gyro_available: true,
            next_sequence: 1,
            tick_start_ns: start_ns,
            tick_accum_rem_num: 0,
            key_move: (false, false, false, false),
            left_stick_raw: Vec2::ZERO,
            right_stick_raw: Vec2::ZERO,
            left_trigger_down: false,
            right_trigger_down: false,
            actions: HashMap::new(),
            held_mask: 0,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
            yaw_delta_accum: 0.0,
            pitch_delta_accum: 0.0,
            yaw_residual: 0.0,
            pitch_residual: 0.0,
            preview_yaw_delta: 0.0,
            preview_pitch_delta: 0.0,
            current_zoom: 1.0,
            last_category: InputCategory::KeyboardMouse,
            pending_edges: Vec::new(),
            edge_order_counter: 0,
            pending_aim_assist_target: None,
            cancel_event_count: 0,
        }
    }

    /// Active highest-priority context on the stack.
    #[inline]
    pub fn active_context(&self) -> InputContext {
        self.context_stack
            .last()
            .copied()
            .unwrap_or(InputContext::Gameplay)
    }

    /// Current focus generation (advanced whenever ownership is lost/restored).
    #[inline]
    pub const fn focus_gen(&self) -> u32 {
        self.focus_gen
    }

    /// Current zoom magnification applied to look sensitivity.
    #[inline]
    pub const fn current_zoom(&self) -> f32 {
        self.current_zoom
    }

    /// Updates the active optical magnification (1×, 2×, 4×, 8×, etc.).
    pub fn set_zoom(&mut self, magnification: f32) {
        self.current_zoom = if magnification.is_finite() && magnification >= 1.0 {
            magnification
        } else {
            1.0
        };
    }

    /// Updates session epoch and connection generation (e.g., on reconnect or round reset).
    pub fn set_session(&mut self, epoch: WorldEpoch, conn_gen: ConnectionGen) {
        self.config.session_epoch = epoch;
        self.config.connection_gen = conn_gen;
    }

    /// Updates playlist policy at match start or playlist change.
    pub fn set_playlist_policy(&mut self, policy: PlaylistInputPolicy) {
        self.config.policy = policy;
    }

    /// Pushes a higher-priority input context (e.g., opening Dialogue or ModalMenu).
    ///
    /// Suppresses all inherited held actions until they return to neutral so holding `Interact`
    /// to open dialogue never selects the first choice or fires on close!
    pub fn push_context(&mut self, ctx: InputContext) {
        if self.active_context() == ctx {
            return;
        }
        self.context_stack.push(ctx);
        self.context_stack.sort_unstable();
        self.suppress_and_cancel_active_holds();
    }

    /// Pops the specified context if present (keeps `Gameplay` as bottom floor).
    pub fn pop_context(&mut self, ctx: InputContext) {
        if ctx == InputContext::Gameplay {
            return;
        }
        if let Some(pos) = self.context_stack.iter().rposition(|&c| c == ctx) {
            self.context_stack.remove(pos);
            if self.context_stack.is_empty() {
                self.context_stack.push(InputContext::Gameplay);
            }
            self.suppress_and_cancel_active_holds();
        }
    }

    /// Synchronizes touch layout preferences after profile edits.
    pub fn sync_profile_to_touch(&mut self) {
        self.touch
            .apply_profile(self.profile.left_handed_touch, self.profile.touch_button_scale);
    }

    /// Enqueues a raw platform event stamped with a monotonic clock timestamp.
    ///
    /// Mouse and touch look deltas are immediately added to the low-latency look preview
    /// so the camera responds before the next fixed tick without ever applying the delta twice.
    pub fn push_event(&mut self, monotonic_ns: u64, device_id: crate::device::DeviceId, event: RawInputEvent) -> bool {
        // Preview relative mouse motion immediately only while focused & owning look.
        if self.focused && self.active_context().owns_action(ActionId::Look) {
            if let RawInputEvent::MouseMotion { dx, dy } = event {
                if !self.discard_next_mouse_warp && dx.is_finite() && dy.is_finite() && self.config.policy.allow_kbm {
                    let zoom_s = self.profile.sensitivity_for_zoom(self.current_zoom) as f64;
                    let base = self.profile.mouse_rad_per_unit as f64 * zoom_s;
                    let ix = if self.profile.invert_x { -1.0 } else { 1.0 };
                    let iy = if self.profile.invert_y { -1.0 } else { 1.0 };
                    // Standard screen coordinates: +dx looks right (negative yaw around +Y);
                    // +dy moves mouse down (negative pitch).
                    self.preview_yaw_delta += -dx as f64 * base * ix;
                    self.preview_pitch_delta += -dy as f64 * base * iy;
                }
            }
        }
        self.queue
            .push(monotonic_ns, self.config.seat, device_id, self.focus_gen, event)
    }

    /// Returns the unconsumed local look preview delta `(yaw_rad, pitch_rad)` beyond the last
    /// simulated command. Calling `build_next_tick_command` retires the consumed portion so it
    /// is never double-applied!
    #[inline]
    pub fn pending_look_preview_rad(&self) -> (f32, f32) {
        (self.preview_yaw_delta as f32, self.preview_pitch_delta as f32)
    }

    /// Advances the local mapper by exactly one fixed simulation tick window
    /// `[tick_start_ns, tick_end_ns)` (half-open: events AT `tick_end_ns` belong to the next tick).
    pub fn build_next_tick_command(&mut self, intended_tick: Tick) -> TickCommand {
        let t_start = self.tick_start_ns;
        let t_end = self.advance_window_end_ns();
        let tick_dt_ns = t_end.saturating_sub(t_start).max(1);

        if self.queue.take_overflow_cancel() {
            self.lose_ownership();
        }

        let mut window_events = Vec::new();
        self.queue.drain_before(t_end, &mut window_events);

        // Track subinterval start for exact right-stick angular-rate integration.
        let mut stick_cursor_ns = t_start;
        let mut stick_yaw_accum = 0.0_f64;
        let mut stick_pitch_accum = 0.0_f64;

        let active_ctx = self.active_context();
        let mut any_gameplay_edge_canceled = false;

        for ev in window_events {
            // Drop events captured under a stale focus generation unless they are lifecycle updates.
            let is_lifecycle = matches!(
                ev.event,
                RawInputEvent::FocusChanged { .. }
                    | RawInputEvent::Suspended
                    | RawInputEvent::ViewportChanged { .. }
                    | RawInputEvent::DeviceDisconnected
                    | RawInputEvent::PointerLockChanged { .. }
                    | RawInputEvent::GyroAvailabilityChanged { .. }
            );
            if !is_lifecycle && ev.focus_gen != self.focus_gen {
                continue;
            }

            let ev_ns = ev.monotonic_ns.clamp(t_start, t_end);
            let subtick_offset_ns = ev_ns.saturating_sub(t_start) as u32;

            // Integrate right stick over [stick_cursor_ns, ev_ns) before mutating stick state.
            if ev_ns > stick_cursor_ns && self.config.policy.allow_gamepad && active_ctx.owns_action(ActionId::Look) {
                let (dy, dp) = self.integrate_right_stick_interval(ev_ns - stick_cursor_ns);
                stick_yaw_accum += dy;
                stick_pitch_accum += dp;
                stick_cursor_ns = ev_ns;
            }

            match ev.event {
                RawInputEvent::Key {
                    code,
                    pressed,
                    is_os_repeat,
                } => {
                    if !self.config.policy.allow_kbm {
                        continue;
                    }
                    // Ignore OS auto-repeat for presses (`docs/logic/04-input.md` §04.1).
                    if pressed && is_os_repeat {
                        continue;
                    }
                    self.last_category = InputCategory::KeyboardMouse;
                    self.update_wasd_key(code, pressed);
                    let ctrl = PhysicalControl::Key(code);
                    self.process_physical_digital(ctrl, pressed, subtick_offset_ns);
                }
                RawInputEvent::MouseButton { button, pressed } => {
                    if !self.config.policy.allow_kbm {
                        continue;
                    }
                    self.last_category = InputCategory::KeyboardMouse;
                    let ctrl = PhysicalControl::Mouse(button);
                    self.process_physical_digital(ctrl, pressed, subtick_offset_ns);
                }
                RawInputEvent::MouseMotion { dx, dy } => {
                    if !self.config.policy.allow_kbm || !self.focused || !active_ctx.owns_action(ActionId::Look) {
                        continue;
                    }
                    if self.discard_next_mouse_warp {
                        self.discard_next_mouse_warp = false;
                        continue;
                    }
                    if !dx.is_finite() || !dy.is_finite() {
                        continue;
                    }
                    self.last_category = InputCategory::KeyboardMouse;
                    let zoom_s = self.profile.sensitivity_for_zoom(self.current_zoom) as f64;
                    let base = self.profile.mouse_rad_per_unit as f64 * zoom_s;
                    let ix = if self.profile.invert_x { -1.0 } else { 1.0 };
                    let iy = if self.profile.invert_y { -1.0 } else { 1.0 };
                    self.yaw_delta_accum += -dx as f64 * base * ix;
                    self.pitch_delta_accum += -dy as f64 * base * iy;
                }
                RawInputEvent::MouseWheel { dy, .. } => {
                    if !self.config.policy.allow_kbm || !dy.is_finite() || dy == 0.0 {
                        continue;
                    }
                    let action = if dy > 0.0 {
                        ActionId::WeaponPrev
                    } else {
                        ActionId::WeaponNext
                    };
                    if active_ctx.owns_action(action) {
                        self.push_edge(action, ActionEdgeKind::Pressed, subtick_offset_ns);
                        self.push_edge(action, ActionEdgeKind::Released, subtick_offset_ns);
                    }
                }
                RawInputEvent::PointerLockChanged { locked } => {
                    let was_locked = self.pointer_locked;
                    self.pointer_locked = locked;
                    if !locked && was_locked {
                        self.suppress_and_cancel_active_holds();
                        any_gameplay_edge_canceled = true;
                    } else if locked && !was_locked {
                        // Discard the first synthetic cursor warp emitted on recapture!
                        self.discard_next_mouse_warp = true;
                        self.preview_yaw_delta = 0.0;
                        self.preview_pitch_delta = 0.0;
                    }
                }
                RawInputEvent::GamepadButton { button, pressed } => {
                    if !self.config.policy.allow_gamepad {
                        continue;
                    }
                    self.last_category = InputCategory::Gamepad;
                    let ctrl = PhysicalControl::GamepadButton(button);
                    self.process_physical_digital(ctrl, pressed, subtick_offset_ns);
                }
                RawInputEvent::GamepadAxis { axis, value } => {
                    if !self.config.policy.allow_gamepad || !value.is_finite() {
                        continue;
                    }
                    self.last_category = InputCategory::Gamepad;
                    match axis {
                        GamepadAxis::LeftStickX => self.left_stick_raw.x = value.clamp(-1.0, 1.0),
                        GamepadAxis::LeftStickY => self.left_stick_raw.y = value.clamp(-1.0, 1.0),
                        GamepadAxis::RightStickX => self.right_stick_raw.x = value.clamp(-1.0, 1.0),
                        GamepadAxis::RightStickY => self.right_stick_raw.y = value.clamp(-1.0, 1.0),
                        GamepadAxis::LeftTrigger => {
                            let next = self.eval_trigger_hysteresis(self.left_trigger_down, value);
                            if next != self.left_trigger_down {
                                self.left_trigger_down = next;
                                self.process_physical_digital(
                                    PhysicalControl::GamepadTrigger(axis),
                                    next,
                                    subtick_offset_ns,
                                );
                            }
                        }
                        GamepadAxis::RightTrigger => {
                            let next = self.eval_trigger_hysteresis(self.right_trigger_down, value);
                            if next != self.right_trigger_down {
                                self.right_trigger_down = next;
                                self.process_physical_digital(
                                    PhysicalControl::GamepadTrigger(axis),
                                    next,
                                    subtick_offset_ns,
                                );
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
                    if !self.config.policy.allow_touch {
                        continue;
                    }
                    self.last_category = if self.profile.gyro_enabled && self.gyro_available {
                        InputCategory::TouchGyro
                    } else {
                        InputCategory::Touch
                    };
                    match self.touch.process_touch(contact_id, phase, x_px, y_px) {
                        TouchOutput::None | TouchOutput::StickMoved(_) => {}
                        TouchOutput::LookDragged { dx, dy } => {
                            if active_ctx.owns_action(ActionId::Look) {
                                let zoom_s =
                                    self.profile.sensitivity_for_zoom(self.current_zoom) as f64;
                                let base = self.profile.touch_rad_per_px as f64 * zoom_s;
                                let ix = if self.profile.invert_x { -1.0 } else { 1.0 };
                                let iy = if self.profile.invert_y { -1.0 } else { 1.0 };
                                self.yaw_delta_accum += -dx as f64 * base * ix;
                                self.pitch_delta_accum += -dy as f64 * base * iy;
                            }
                        }
                        TouchOutput::ButtonPressed { action, widget_id } => {
                            self.process_action_source(
                                action,
                                PhysicalControl::TouchWidget(widget_id),
                                true,
                                ActivationMode::Press,
                                subtick_offset_ns,
                            );
                        }
                        TouchOutput::ButtonReleased { action, widget_id } => {
                            self.process_action_source(
                                action,
                                PhysicalControl::TouchWidget(widget_id),
                                false,
                                ActivationMode::Press,
                                subtick_offset_ns,
                            );
                        }
                        TouchOutput::ButtonCanceled { action, widget_id } => {
                            self.cancel_action_source(
                                action,
                                PhysicalControl::TouchWidget(widget_id),
                                subtick_offset_ns,
                            );
                            any_gameplay_edge_canceled = true;
                        }
                    }
                }
                RawInputEvent::Gyroscope {
                    wx,
                    wy,
                    wz,
                    sample_dt_ns,
                } => {
                    if !self.config.policy.allow_gyro
                        || !self.profile.gyro_enabled
                        || !self.gyro_available
                        || !active_ctx.owns_action(ActionId::Look)
                    {
                        continue;
                    }
                    let zoom_s = self.profile.sensitivity_for_zoom(self.current_zoom);
                    if let Some((dyaw, dpitch)) = self.gyro.integrate_sample(
                        wx,
                        wy,
                        wz,
                        sample_dt_ns,
                        self.touch.rotation(),
                        self.profile.gyro_sensitivity * zoom_s,
                    ) {
                        let ix = if self.profile.invert_x { -1.0 } else { 1.0 };
                        let iy = if self.profile.invert_y { -1.0 } else { 1.0 };
                        self.yaw_delta_accum += dyaw * ix;
                        self.pitch_delta_accum += dpitch * iy;
                        self.last_category = InputCategory::TouchGyro;
                    }
                }
                RawInputEvent::GyroAvailabilityChanged { available } => {
                    self.gyro_available = available;
                    if !available && self.last_category == InputCategory::TouchGyro {
                        self.last_category = InputCategory::Touch;
                    }
                }
                RawInputEvent::FocusChanged { focused } => {
                    self.focused = focused;
                    if !focused {
                        self.lose_ownership();
                        any_gameplay_edge_canceled = true;
                    } else {
                        self.focus_gen = self.focus_gen.wrapping_add(1);
                    }
                }
                RawInputEvent::DeviceDisconnected | RawInputEvent::Suspended => {
                    self.lose_ownership();
                    any_gameplay_edge_canceled = true;
                }
                RawInputEvent::ViewportChanged {
                    width_px,
                    height_px,
                    scale_factor,
                    safe_insets,
                    rotation,
                } => {
                    let canceled = self.touch.update_viewport(
                        width_px,
                        height_px,
                        scale_factor,
                        safe_insets,
                        rotation,
                    );
                    for (action, widget_id) in canceled {
                        self.cancel_action_source(
                            action,
                            PhysicalControl::TouchWidget(widget_id),
                            subtick_offset_ns,
                        );
                        any_gameplay_edge_canceled = true;
                    }
                }
            }
        }

        // Integrate remaining interval of the right stick up to `t_end`.
        if t_end > stick_cursor_ns && self.config.policy.allow_gamepad && active_ctx.owns_action(ActionId::Look) {
            let (dy, dp) = self.integrate_right_stick_interval(t_end - stick_cursor_ns);
            stick_yaw_accum += dy;
            stick_pitch_accum += dp;
        }
        self.yaw_delta_accum += stick_yaw_accum;
        self.pitch_delta_accum += stick_pitch_accum;

        // Tick-based hold/tap-or-hold progression.
        self.update_hold_timers(tick_dt_ns);

        // Compute normalized movement vector (zero if Move not owned by active context or unfocused).
        let move_vec = if self.focused && active_ctx.owns_action(ActionId::Move) {
            self.compute_combined_move_vec()
        } else {
            Vec2::ZERO
        };

        // Quantize move using round-nearest (ties away from zero for deterministic symmetry).
        let move_x_q = round_nearest_i16(move_vec.x as f64 * quant::MOVE_SCALE);
        let move_y_q = round_nearest_i16(move_vec.y as f64 * quant::MOVE_SCALE);

        // Quantize look delta carrying fractional residual across ticks so tiny motions never vanish.
        let (raw_yaw_delta, raw_pitch_delta) = if self.focused && active_ctx.owns_action(ActionId::Look) {
            (self.yaw_delta_accum, self.pitch_delta_accum)
        } else {
            (0.0, 0.0)
        };
        self.yaw_delta_accum = 0.0;
        self.pitch_delta_accum = 0.0;

        let yaw_total_steps = raw_yaw_delta * quant::ANGLE_STEPS_PER_RAD + self.yaw_residual;
        let pitch_total_steps = raw_pitch_delta * quant::ANGLE_STEPS_PER_RAD + self.pitch_residual;

        let mut look_yaw_delta_q = yaw_total_steps.round_ties_even() as i32;
        let mut look_pitch_delta_q = pitch_total_steps.round_ties_even() as i32;
        self.yaw_residual = yaw_total_steps - look_yaw_delta_q as f64;
        self.pitch_residual = pitch_total_steps - look_pitch_delta_q as f64;

        // Optional explicit playlist aim assist (OFF by default).
        let mut aim_assist = AimAssistAdjustment::default();
        if self.config.policy.aim_assist.enabled && active_ctx.owns_action(ActionId::Look) {
            if let Some(target) = self.pending_aim_assist_target.take() {
                let s = target.strength.clamp(0.0, 1.0);
                let ay = (target.yaw_error_rad * s).clamp(
                    -self.config.policy.aim_assist.max_yaw_rad_per_tick,
                    self.config.policy.aim_assist.max_yaw_rad_per_tick,
                );
                let ap = (target.pitch_error_rad * s).clamp(
                    -self.config.policy.aim_assist.max_pitch_rad_per_tick,
                    self.config.policy.aim_assist.max_pitch_rad_per_tick,
                );
                let ay_q = (ay as f64 * quant::ANGLE_STEPS_PER_RAD).round_ties_even() as i32;
                let ap_q = (ap as f64 * quant::ANGLE_STEPS_PER_RAD).round_ties_even() as i16;
                look_yaw_delta_q = look_yaw_delta_q.saturating_add(ay_q);
                look_pitch_delta_q = look_pitch_delta_q.saturating_add(ap_q as i32);
                aim_assist = AimAssistAdjustment {
                    yaw_q: ay_q,
                    pitch_q: ap_q,
                };
            }
        } else {
            self.pending_aim_assist_target = None;
        }

        // Clamp sanity bounds and retire consumed delta from look preview.
        look_yaw_delta_q =
            look_yaw_delta_q.clamp(-quant::MAX_LOOK_DELTA_Q, quant::MAX_LOOK_DELTA_Q);
        look_pitch_delta_q =
            look_pitch_delta_q.clamp(-quant::MAX_LOOK_DELTA_Q, quant::MAX_LOOK_DELTA_Q);

        self.preview_yaw_delta -= raw_yaw_delta;
        self.preview_pitch_delta -= raw_pitch_delta;
        if any_gameplay_edge_canceled {
            self.preview_yaw_delta = 0.0;
            self.preview_pitch_delta = 0.0;
        }

        // Update canonical wrapped yaw and clamped pitch using the exact decoded deltas!
        let decoded_dyaw = look_yaw_delta_q as f64 / quant::ANGLE_STEPS_PER_RAD;
        let decoded_dpitch = look_pitch_delta_q as f64 / quant::ANGLE_STEPS_PER_RAD;
        self.yaw_rad = wrap_angle_pi(self.yaw_rad + decoded_dyaw);
        self.pitch_rad = (self.pitch_rad + decoded_dpitch)
            .clamp(-self.config.max_pitch_rad, self.config.max_pitch_rad);

        let aim_yaw_q = (self.yaw_rad * quant::ANGLE_STEPS_PER_RAD).round_ties_even() as i32;
        let aim_pitch_q = (self.pitch_rad * quant::ANGLE_STEPS_PER_RAD)
            .round_ties_even()
            .clamp(i16::MIN as f64, i16::MAX as f64) as i16;

        let mut edges = core::mem::take(&mut self.pending_edges);
        if edges.len() > quant::MAX_EDGES_PER_TICK {
            edges.truncate(quant::MAX_EDGES_PER_TICK);
        }
        self.edge_order_counter = 0;

        let seq = self.next_sequence;
        self.next_sequence = self.next_sequence.wrapping_add(1);

        TickCommand {
            session_epoch: self.config.session_epoch,
            connection_gen: self.config.connection_gen,
            seat: self.config.seat,
            sequence: seq,
            intended_tick,
            category: self.last_category,
            move_x_q,
            move_y_q,
            look_yaw_delta_q,
            look_pitch_delta_q,
            aim_yaw_q,
            aim_pitch_q,
            edges,
            held_mask: self.held_mask,
            aim_assist,
            is_substituted: false,
        }
    }

    /// Forces immediate ownership loss (called on focus loss, unplug, interruption, or rotation).
    pub fn lose_ownership(&mut self) {
        self.focus_gen = self.focus_gen.wrapping_add(1);
        self.pointer_locked = false;
        self.discard_next_mouse_warp = false;
        self.key_move = (false, false, false, false);
        self.left_stick_raw = Vec2::ZERO;
        self.right_stick_raw = Vec2::ZERO;
        self.left_trigger_down = false;
        self.right_trigger_down = false;
        self.yaw_delta_accum = 0.0;
        self.pitch_delta_accum = 0.0;
        self.preview_yaw_delta = 0.0;
        self.preview_pitch_delta = 0.0;
        let canceled_touch = self.touch.cancel_all_contacts();
        for (action, widget_id) in canceled_touch {
            self.cancel_action_source(action, PhysicalControl::TouchWidget(widget_id), 0);
        }
        self.suppress_and_cancel_active_holds();
    }

    /// Exact drift-free tick boundary advance using integer remainder carry (`1_000_000_000 / tick_hz`).
    fn advance_window_end_ns(&mut self) -> u64 {
        let hz = self.config.tick_hz.max(1);
        let q = 1_000_000_000u64 / hz;
        let r = 1_000_000_000u64 % hz;
        let mut step = q;
        self.tick_accum_rem_num += r;
        if self.tick_accum_rem_num >= hz {
            self.tick_accum_rem_num -= hz;
            step += 1;
        }
        let end = self.tick_start_ns.saturating_add(step);
        self.tick_start_ns = end;
        end
    }

    fn update_wasd_key(&mut self, code: KeyCode, pressed: bool) {
        match code {
            KeyCode::KeyW | KeyCode::ArrowUp if self.active_context() == InputContext::Gameplay => {
                self.key_move.0 = pressed
            }
            KeyCode::KeyS | KeyCode::ArrowDown
                if self.active_context() == InputContext::Gameplay =>
            {
                self.key_move.1 = pressed
            }
            KeyCode::KeyA | KeyCode::ArrowLeft
                if self.active_context() == InputContext::Gameplay =>
            {
                self.key_move.2 = pressed
            }
            KeyCode::KeyD | KeyCode::ArrowRight
                if self.active_context() == InputContext::Gameplay =>
            {
                self.key_move.3 = pressed
            }
            _ => {}
        }
    }

    fn compute_combined_move_vec(&self) -> Vec2 {
        // Keyboard digital opposing axes cancel and diagonals normalize to <= 1.0.
        let mut kx = 0.0_f32;
        let mut ky = 0.0_f32;
        if self.config.policy.allow_kbm {
            if self.key_move.3 {
                kx += 1.0;
            }
            if self.key_move.2 {
                kx -= 1.0;
            }
            if self.key_move.0 {
                ky += 1.0;
            }
            if self.key_move.1 {
                ky -= 1.0;
            }
        }
        let k_vec = Vec2::new(kx, ky).clamp_unit_disk();

        let gp_vec = if self.config.policy.allow_gamepad {
            let (sx, sy) = self
                .profile
                .apply_stick_deadzone(self.left_stick_raw.x, self.left_stick_raw.y);
            Vec2::new(sx, sy).clamp_unit_disk()
        } else {
            Vec2::ZERO
        };

        let touch_vec = if self.config.policy.allow_touch {
            self.touch.stick_offset()
        } else {
            Vec2::ZERO
        };

        (k_vec + gp_vec + touch_vec).clamp_unit_disk()
    }

    fn integrate_right_stick_interval(&self, dt_ns: u64) -> (f64, f64) {
        let (sx, sy) = self
            .profile
            .apply_stick_deadzone(self.right_stick_raw.x, self.right_stick_raw.y);
        if sx == 0.0 && sy == 0.0 {
            return (0.0, 0.0);
        }
        let dt_s = dt_ns as f64 * 1e-9;
        let zoom_s = self.profile.sensitivity_for_zoom(self.current_zoom) as f64;
        let speed = self.profile.stick_turn_speed_rad_per_sec as f64 * zoom_s;
        let ix = if self.profile.invert_x { -1.0 } else { 1.0 };
        let iy = if self.profile.invert_y { -1.0 } else { 1.0 };
        // Right stick +X turns right (negative yaw); +Y looks up (positive pitch).
        (-sx as f64 * speed * dt_s * ix, sy as f64 * speed * dt_s * iy)
    }

    fn eval_trigger_hysteresis(&self, currently_down: bool, value: f32) -> bool {
        let v = value.clamp(0.0, 1.0);
        if currently_down {
            v > self.profile.trigger_release_threshold
        } else {
            v >= self.profile.trigger_press_threshold
        }
    }

    fn process_physical_digital(
        &mut self,
        ctrl: PhysicalControl,
        pressed: bool,
        subtick_offset_ns: u32,
    ) {
        let ctx = self.active_context();
        let bindings = self.profile.bindings.lookup(ctx, ctrl);
        for (action, mut mode) in bindings {
            if !ctx.owns_action(action) {
                continue;
            }
            // Apply profile toggle overrides for Aim / Crouch / Sprint.
            if (action == ActionId::Aim && self.profile.aim_toggle)
                || (action == ActionId::Crouch && self.profile.crouch_toggle)
                || (action == ActionId::Sprint && self.profile.sprint_toggle)
            {
                mode = ActivationMode::Toggle;
            }
            self.process_action_source(action, ctrl, pressed, mode, subtick_offset_ns);
        }
    }

    fn process_action_source(
        &mut self,
        action: ActionId,
        source: PhysicalControl,
        pressed: bool,
        mode: ActivationMode,
        subtick_offset_ns: u32,
    ) {
        let mut held_update: Option<bool> = None;
        let mut emit_edges: [Option<ActionEdgeKind>; 2] = [None, None];
        {
            let state = self.actions.entry(action).or_default();
            if pressed {
                let was_empty = state.active_sources.is_empty();
                state.active_sources.insert(source);
                if was_empty && !state.suppressed_until_neutral {
                    match mode {
                        ActivationMode::Press => {
                            held_update = Some(true);
                            emit_edges[0] = Some(ActionEdgeKind::Pressed);
                        }
                        ActivationMode::Toggle => {
                            state.toggle_active = !state.toggle_active;
                            let on = state.toggle_active;
                            held_update = Some(on);
                            emit_edges[0] = Some(if on {
                                ActionEdgeKind::Pressed
                            } else {
                                ActionEdgeKind::Released
                            });
                        }
                        ActivationMode::Hold { .. } | ActivationMode::TapOrHold { .. } => {
                            state.held_ticks = 0;
                            state.hold_fired = false;
                        }
                    }
                }
            } else {
                state.active_sources.remove(&source);
                if state.active_sources.is_empty() {
                    if state.suppressed_until_neutral {
                        state.suppressed_until_neutral = false;
                        return;
                    }
                    match mode {
                        ActivationMode::Press => {
                            held_update = Some(false);
                            emit_edges[0] = Some(ActionEdgeKind::Released);
                        }
                        ActivationMode::Toggle => {
                            // Toggle ignores release edges.
                        }
                        ActivationMode::Hold { .. } => {
                            if state.hold_fired {
                                held_update = Some(false);
                                emit_edges[0] = Some(ActionEdgeKind::Released);
                            }
                            state.hold_fired = false;
                            state.held_ticks = 0;
                        }
                        ActivationMode::TapOrHold { .. } => {
                            if state.hold_fired {
                                held_update = Some(false);
                                emit_edges[0] = Some(ActionEdgeKind::Released);
                            } else {
                                // Qualifying tap emitted on release before threshold.
                                emit_edges[0] = Some(ActionEdgeKind::Pressed);
                                emit_edges[1] = Some(ActionEdgeKind::Released);
                            }
                            state.hold_fired = false;
                            state.held_ticks = 0;
                        }
                    }
                }
            }
        }
        if let Some(held) = held_update {
            self.set_held_bit(action, held);
        }
        for kind in emit_edges.into_iter().flatten() {
            self.push_edge(action, kind, subtick_offset_ns);
        }
    }

    fn cancel_action_source(
        &mut self,
        action: ActionId,
        source: PhysicalControl,
        subtick_offset_ns: u32,
    ) {
        let emit_cancel = if let Some(state) = self.actions.get_mut(&action) {
            state.active_sources.remove(&source);
            if state.active_sources.is_empty() {
                state.held_ticks = 0;
                state.hold_fired = false;
                true
            } else {
                false
            }
        } else {
            false
        };
        if emit_cancel && self.is_held_bit(action) {
            self.set_held_bit(action, false);
            self.push_edge(action, ActionEdgeKind::Canceled, subtick_offset_ns);
            self.cancel_event_count = self.cancel_event_count.saturating_add(1);
        }
    }

    fn suppress_and_cancel_active_holds(&mut self) {
        let mut to_cancel = Vec::new();
        for (&action, state) in &mut self.actions {
            let had_sources = !state.active_sources.is_empty();
            if had_sources {
                state.suppressed_until_neutral = true;
            }
            state.hold_fired = false;
            state.held_ticks = 0;
            state.toggle_active = false;
            if action
                .bit_index()
                .map(|b| (self.held_mask & (1u64 << b)) != 0)
                .unwrap_or(false)
            {
                to_cancel.push(action);
            }
        }
        self.key_move = (false, false, false, false);
        for action in to_cancel {
            self.set_held_bit(action, false);
            self.push_edge(action, ActionEdgeKind::Canceled, 0);
            self.cancel_event_count = self.cancel_event_count.saturating_add(1);
        }
    }

    fn update_hold_timers(&mut self, _tick_dt_ns: u64) {
        let ctx = self.active_context();
        let mut to_fire = Vec::new();
        for (&action, state) in &mut self.actions {
            if state.active_sources.is_empty() || state.suppressed_until_neutral || state.hold_fired
            {
                continue;
            }
            let threshold = self
                .profile
                .bindings
                .entries()
                .iter()
                .find(|e| e.context == ctx && e.action == action)
                .and_then(|e| match e.mode {
                    ActivationMode::Hold { threshold_ticks } => Some(threshold_ticks),
                    ActivationMode::TapOrHold { hold_ticks } => Some(hold_ticks),
                    _ => None,
                });
            if let Some(th) = threshold {
                state.held_ticks = state.held_ticks.saturating_add(1);
                if state.held_ticks >= th {
                    state.hold_fired = true;
                    to_fire.push(action);
                }
            }
        }
        for action in to_fire {
            self.set_held_bit(action, true);
            self.push_edge(action, ActionEdgeKind::Pressed, 0);
        }
    }

    fn push_edge(&mut self, action: ActionId, kind: ActionEdgeKind, subtick_offset_ns: u32) {
        let order = self.edge_order_counter;
        self.edge_order_counter = self.edge_order_counter.saturating_add(1);
        self.pending_edges.push(ActionEdge {
            action,
            kind,
            subtick_offset_ns,
            order,
        });
    }

    #[inline]
    fn set_held_bit(&mut self, action: ActionId, held: bool) {
        if let Some(bit) = action.bit_index() {
            if held {
                self.held_mask |= 1u64 << bit;
            } else {
                self.held_mask &= !(1u64 << bit);
            }
        }
    }

    #[inline]
    fn is_held_bit(&self, action: ActionId) -> bool {
        action
            .bit_index()
            .map(|b| (self.held_mask & (1u64 << b)) != 0)
            .unwrap_or(false)
    }
}

/// Rounds `x` to nearest `i16` clamped to `[-32767, 32767]` (ties to even).
#[inline]
fn round_nearest_i16(x: f64) -> i16 {
    if !x.is_finite() {
        return 0;
    }
    x.round_ties_even().clamp(-32_767.0, 32_767.0) as i16
}

/// Wraps an angle in radians to `[-pi, pi)`.
#[inline]
fn wrap_angle_pi(angle: f64) -> f64 {
    let two_pi = 2.0 * PI;
    let mut a = (angle + PI) % two_pi;
    if a < 0.0 {
        a += two_pi;
    }
    a - PI
}
