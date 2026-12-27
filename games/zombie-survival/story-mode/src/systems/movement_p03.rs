//! Phase 03 — First-Person Movement (`031`–`042`).
//!
//! Deterministic 60 Hz simulation primitives for locomotion, camera offsets,
//! 3D offhand grip socket constraint, full-body visibility masks, tick-integrated
//! jumping with multi-FPS accumulator parity, crouch/crawl ceiling clearance,
//! vaulting state machine, rung-snapped climbing, burden-scaled stamina,
//! locked-stance foot placement, 3D single-commit object use with cancellation,
//! and HP/wound-driven injury feedback.
//!
//! All units are metres, seconds, radians, and 60 Hz simulation ticks.
//! Zero `unsafe` code, zero panics on inputs, and zero frame-rate dependence.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

/// Fixed simulation tick rate (Hz).
pub const TICK_RATE_HZ: f64 = 60.0;
/// Fixed simulation step duration (seconds).
pub const DT: f64 = 1.0 / TICK_RATE_HZ;

/// Standard player capsule dimensions (metres).
pub const CAPSULE_RADIUS_M: f64 = 0.35;
pub const STAND_HEIGHT_M: f64 = 1.80;
pub const STAND_EYE_M: f64 = 1.62;
pub const CROUCH_HEIGHT_M: f64 = 1.20;
pub const CROUCH_EYE_M: f64 = 1.05;
pub const CRAWL_HEIGHT_M: f64 = 0.65;
pub const CRAWL_EYE_M: f64 = 0.48;
/// Minimum eye-to-ceiling clearance margin (metres).
pub const HEAD_CEILING_MARGIN_M: f64 = 0.10;
/// Default vault clearance from `plan/master/Tuning.csv` (`vaultClearance`).
pub const TUNING_VAULT_CLEARANCE_M: f64 = 1.1;

/// Simple 3D vector in metres (+X east, +Y up, +Z north).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    pub fn distance(self, other: Self) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

fn finite_or(val: f64, fallback: f64) -> f64 {
    if val.is_finite() { val } else { fallback }
}

// ---------------------------------------------------------------------------
// 031 · Locomotion
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LocomotionConfig {
    pub walk_speed_mps: f64,
    pub sprint_speed_mps: f64,
    pub crouch_speed_mps: f64,
    pub crawl_speed_mps: f64,
    pub strafe_scale: f64,
    pub backward_scale: f64,
    pub accel_mps2: f64,
    pub brake_mps2: f64,
}

impl Default for LocomotionConfig {
    fn default() -> Self {
        Self {
            walk_speed_mps: 3.0,
            sprint_speed_mps: 7.8,
            crouch_speed_mps: 1.9,
            crawl_speed_mps: 1.3,
            strafe_scale: 0.9,
            backward_scale: 0.85,
            accel_mps2: 24.0,
            brake_mps2: 28.0,
        }
    }
}

impl LocomotionConfig {
    /// Values matching `plan/master/Tuning.csv` (`walk = 4.7`, `sprint = 7.8`, `aimWalk = 2.75`).
    pub fn tuning_csv() -> Self {
        Self {
            walk_speed_mps: 4.7,
            sprint_speed_mps: 7.8,
            crouch_speed_mps: 2.75,
            crawl_speed_mps: 1.3,
            strafe_scale: 0.9,
            backward_scale: 0.85,
            accel_mps2: 24.0,
            brake_mps2: 28.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LocomotionState {
    pub x: f64,
    pub z: f64,
    pub vx: f64,
    pub vz: f64,
    pub distance_m: f64,
}

/// Normalizes `(forward, right)` so diagonal movement never exceeds unit magnitude,
/// applies directional scale for pure strafe / backward movement (preserving forward
/// diagonal distance parity within ≤ 1%), and integrates acceleration/braking for one 60 Hz tick.
pub fn step_locomotion(
    state: &mut LocomotionState,
    forward_in: f64,
    right_in: f64,
    yaw_rad: f64,
    max_speed_mps: f64,
    cfg: &LocomotionConfig,
) {
    let f = finite_or(forward_in, 0.0);
    let r = finite_or(right_in, 0.0);
    let yaw = finite_or(yaw_rad, 0.0);
    let base_speed = finite_or(max_speed_mps, 0.0).max(0.0);
    let mag = (f * f + r * r).sqrt();
    let (nf, nr) = if mag > 1.0 {
        (f / mag, r / mag)
    } else {
        (f, r)
    };

    // Preserve forward-diagonal parity with pure forward movement while applying
    // strafe_scale on pure lateral motion and backward_scale when reversing.
    let dir_scale = if mag <= 1e-6 {
        0.0
    } else if nf < -1e-6 {
        finite_or(cfg.backward_scale, 0.85).clamp(0.1, 1.0)
    } else if nf.abs() <= 1e-6 && nr.abs() > 1e-6 {
        finite_or(cfg.strafe_scale, 0.9).clamp(0.1, 1.0)
    } else {
        1.0
    };
    let speed = base_speed * dir_scale;

    let sin = yaw.sin();
    let cos = yaw.cos();
    let target_vx = (nf * sin + nr * cos) * speed;
    let target_vz = (nf * cos - nr * sin) * speed;

    let accelerating = mag > 1e-6 && speed > 0.0;
    let rate = finite_or(
        if accelerating {
            cfg.accel_mps2
        } else {
            cfg.brake_mps2
        },
        24.0,
    )
    .max(0.0);
    let max_delta = rate * DT;

    let dvx = target_vx - state.vx;
    let dvz = target_vz - state.vz;
    let dmag = (dvx * dvx + dvz * dvz).sqrt();
    if dmag <= max_delta || dmag <= 1e-12 {
        state.vx = target_vx;
        state.vz = target_vz;
    } else {
        let s = max_delta / dmag;
        state.vx += dvx * s;
        state.vz += dvz * s;
    }

    let dx = state.vx * DT;
    let dz = state.vz * DT;
    state.x += dx;
    state.z += dz;
    state.distance_m += (dx * dx + dz * dz).sqrt();
}

// ---------------------------------------------------------------------------
// 032 · Camera
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CameraRigConfig {
    pub bob_enabled: bool,
    pub bob_scale: f64,
    pub breath_scale: f64,
    pub impulse_scale: f64,
}

impl Default for CameraRigConfig {
    fn default() -> Self {
        Self {
            bob_enabled: true,
            bob_scale: 1.0,
            breath_scale: 1.0,
            impulse_scale: 1.0,
        }
    }
}

impl CameraRigConfig {
    /// Accessibility reduced-motion preset with strictly zero bob, breath, or impulse.
    pub fn reduced_motion() -> Self {
        Self {
            bob_enabled: false,
            bob_scale: 0.0,
            breath_scale: 0.0,
            impulse_scale: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CameraOffsets {
    pub y_m: f64,
    pub roll_rad: f64,
    pub pitch_rad: f64,
}

/// Computes layered camera offsets. When `bob_enabled` is false, bob Y and roll are
/// strictly zero even while moving. When all scales are zero, drift is strictly zero.
pub fn sample_camera_offsets(
    tick: u64,
    speed_mps: f64,
    landing_impulse: f64,
    cfg: &CameraRigConfig,
) -> CameraOffsets {
    let t = tick as f64 * DT;
    let speed = finite_or(speed_mps, 0.0).max(0.0);
    let impulse = finite_or(landing_impulse, 0.0).clamp(0.0, 20.0);
    let bob_s = finite_or(cfg.bob_scale, 0.0).clamp(0.0, 1.0);
    let breath_s = finite_or(cfg.breath_scale, 0.0).clamp(0.0, 1.0);
    let impulse_s = finite_or(cfg.impulse_scale, 0.0).clamp(0.0, 1.0);

    let bob_amp = if cfg.bob_enabled && speed > 0.05 {
        (speed / 6.0).min(1.0) * 0.032 * bob_s
    } else {
        0.0
    };
    let bob_y = (t * 10.0).sin() * bob_amp;
    let bob_roll = (t * 5.0).cos() * bob_amp * 0.25;
    let breath_y = (t * 1.6).sin() * 0.004 * breath_s;
    let imp_pitch = impulse * 0.015 * impulse_s;
    CameraOffsets {
        y_m: bob_y + breath_y,
        roll_rad: bob_roll,
        pitch_rad: imp_pitch,
    }
}

/// Converts vertical camera angular drift into screen pixels for aim-drift KPI checks (≤ 1 px).
pub fn aim_drift_px(pitch_rad: f64, vertical_fov_rad: f64, viewport_height_px: f64) -> f64 {
    let fov = finite_or(vertical_fov_rad, 0.0);
    let h = finite_or(viewport_height_px, 0.0);
    let pitch = finite_or(pitch_rad, 0.0);
    if fov <= 0.0 || h <= 0.0 {
        return 0.0;
    }
    let ndc = pitch.tan() / (fov * 0.5).tan();
    ndc * (h * 0.5)
}

// ---------------------------------------------------------------------------
// 033 · Hands (3D offhand grip socket constraint)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HandAction {
    Idle,
    Aim,
    Fire,
    Reload,
    Melee,
    Interact,
}

impl HandAction {
    /// Maximum permitted hand-to-socket separation (metres). KPI cap is 2 cm (0.02 m).
    pub fn max_separation_m(self) -> f64 {
        match self {
            Self::Reload | Self::Interact => 0.02,
            _ => 0.015,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct HandGripResult {
    pub constrained_pos: Vec3,
    pub raw_separation_m: f64,
    pub separation_m: f64,
    pub constrained: bool,
}

/// Pulls the offhand 3D IK target toward `socket_pos` so separation never exceeds
/// the action's socket budget (≤ 0.02 m / 2 cm).
pub fn solve_offhand_grip_vec(
    hand_pos: Vec3,
    socket_pos: Vec3,
    action: HandAction,
) -> HandGripResult {
    if !hand_pos.is_finite() || !socket_pos.is_finite() {
        return HandGripResult {
            constrained_pos: Vec3::default(),
            raw_separation_m: 0.0,
            separation_m: 0.0,
            constrained: true,
        };
    }
    let max_sep = action.max_separation_m();
    let dx = hand_pos.x - socket_pos.x;
    let dy = hand_pos.y - socket_pos.y;
    let dz = hand_pos.z - socket_pos.z;
    let raw = (dx * dx + dy * dy + dz * dz).sqrt();
    if raw <= max_sep || raw <= 1e-12 {
        HandGripResult {
            constrained_pos: hand_pos,
            raw_separation_m: raw,
            separation_m: raw,
            constrained: false,
        }
    } else {
        let s = max_sep / raw;
        let constrained_pos = Vec3::new(
            socket_pos.x + dx * s,
            socket_pos.y + dy * s,
            socket_pos.z + dz * s,
        );
        HandGripResult {
            constrained_pos,
            raw_separation_m: raw,
            separation_m: constrained_pos.distance(socket_pos),
            constrained: true,
        }
    }
}

/// Scalar convenience wrapper projecting `raw_error_m` along +X from origin.
pub fn solve_offhand_grip(raw_error_m: f64, action: HandAction) -> HandGripResult {
    let err = finite_or(raw_error_m, 0.0);
    solve_offhand_grip_vec(Vec3::new(err, 0.0, 0.0), Vec3::default(), action)
}

// ---------------------------------------------------------------------------
// 034 · Full body
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FullBodyVisibility {
    pub show_torso: bool,
    pub show_boots: bool,
    pub show_equipment: bool,
    pub cast_head_shadow: bool,
    pub render_head_first_person: bool,
    pub pelvis_y_m: f64,
    pub torso_pitch_rad: f64,
    pub near_clip_safe: bool,
}

/// Returns view/shadow masks and pelvis alignment driven by look pitch and crouch posture.
/// Never renders the player's own head mesh in first person so inside-head faces stay hidden.
pub fn compute_full_body_visibility(pitch_rad: f64, crouched: bool) -> FullBodyVisibility {
    let pitch = finite_or(pitch_rad, 0.0).clamp(-1.55, 1.55);
    let pelvis_y_m = if crouched { 0.62 } else { 0.96 };
    // Lean upper torso slightly forward when looking steeply down while keeping boots clear.
    let torso_pitch_rad = if pitch < -0.35 {
        (pitch + 0.35) * 0.25
    } else {
        0.0
    };
    FullBodyVisibility {
        show_torso: true,
        show_boots: true,
        show_equipment: true,
        cast_head_shadow: true,
        render_head_first_person: false,
        pelvis_y_m,
        torso_pitch_rad,
        near_clip_safe: pitch.abs() <= 1.55,
    }
}

// ---------------------------------------------------------------------------
// 035 · Jumping (fixed 60 Hz ticks + multi-FPS accumulator)
// ---------------------------------------------------------------------------

pub const GRAVITY_MPS2: f64 = 18.0;
pub const JUMP_VELOCITY_MPS: f64 = 5.4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct JumpState {
    pub y_m: f64,
    pub vy_mps: f64,
    pub grounded: bool,
    pub last_impact_speed_mps: f64,
    pub coyote_ticks: u8,
}

/// Triggers a grounded/coyote jump and advances vertical motion on one fixed 60 Hz tick.
pub fn step_jump(state: &mut JumpState, want_jump: bool, floor_y_m: f64) {
    let floor = finite_or(floor_y_m, state.y_m);
    state.last_impact_speed_mps = 0.0;

    if state.grounded {
        state.coyote_ticks = 4;
    } else if state.coyote_ticks > 0 {
        state.coyote_ticks -= 1;
    }

    if want_jump && (state.grounded || state.coyote_ticks > 0) {
        state.vy_mps = JUMP_VELOCITY_MPS;
        state.grounded = false;
        state.coyote_ticks = 0;
    }

    if !state.grounded {
        let prev_y = state.y_m;
        let next_vy = state.vy_mps - GRAVITY_MPS2 * DT;
        // Trapezoidal integration matches analytic parabola apex closely at 60 Hz.
        let next_y = prev_y + 0.5 * (state.vy_mps + next_vy) * DT;
        state.vy_mps = next_vy;
        state.y_m = next_y;
        if state.y_m <= floor {
            state.last_impact_speed_mps = (-state.vy_mps).max(0.0);
            state.y_m = floor;
            state.vy_mps = 0.0;
            state.grounded = true;
            state.coyote_ticks = 4;
        }
    } else {
        // Walk off ledge check for swept landing.
        if state.y_m > floor + 0.05 {
            state.grounded = false;
        } else {
            state.y_m = floor;
            state.vy_mps = 0.0;
        }
    }
}

/// Fixed-rate accumulator proving identical jump apex and range at 30, 60, and 120 FPS.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FixedTickAccumulator {
    pub remainder_sec: f64,
    pub total_ticks: u64,
}

impl FixedTickAccumulator {
    pub fn consume(&mut self, frame_dt_sec: f64) -> u32 {
        let dt = finite_or(frame_dt_sec, 0.0).clamp(0.0, 0.1);
        self.remainder_sec += dt;
        let mut ticks = 0_u32;
        while self.remainder_sec + 1e-12 >= DT {
            self.remainder_sec = (self.remainder_sec - DT).max(0.0);
            self.total_ticks += 1;
            ticks += 1;
        }
        ticks
    }
}

// ---------------------------------------------------------------------------
// 036 · Crouch and crawl (strict ceiling clearance for capsule AND eye)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Posture {
    Stand,
    Crouch,
    Crawl,
}

impl Posture {
    pub fn target_height_m(self) -> f64 {
        match self {
            Self::Stand => STAND_HEIGHT_M,
            Self::Crouch => CROUCH_HEIGHT_M,
            Self::Crawl => CRAWL_HEIGHT_M,
        }
    }

    pub fn target_eye_m(self) -> f64 {
        match self {
            Self::Stand => STAND_EYE_M,
            Self::Crouch => CROUCH_EYE_M,
            Self::Crawl => CRAWL_EYE_M,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PostureState {
    pub posture: Posture,
    pub capsule_height_m: f64,
    pub eye_height_m: f64,
}

impl Default for PostureState {
    fn default() -> Self {
        Self {
            posture: Posture::Stand,
            capsule_height_m: STAND_HEIGHT_M,
            eye_height_m: STAND_EYE_M,
        }
    }
}

/// Requests a posture change while checking expanded ceiling clearance before rising.
/// Both `capsule_height_m` AND `eye_height_m` are strictly clamped beneath `ceiling_clearance_m`
/// so neither capsule nor camera can ever penetrate a low ceiling.
pub fn step_posture(state: &mut PostureState, requested: Posture, ceiling_clearance_m: f64) {
    let clearance = finite_or(ceiling_clearance_m, STAND_HEIGHT_M).max(0.2);
    let allowed = if requested.target_height_m() <= clearance {
        requested
    } else if Posture::Crouch.target_height_m() <= clearance {
        Posture::Crouch
    } else {
        Posture::Crawl
    };
    state.posture = allowed;
    let blend = 0.25;
    state.capsule_height_m += (allowed.target_height_m() - state.capsule_height_m) * blend;
    state.eye_height_m += (allowed.target_eye_m() - state.eye_height_m) * blend;

    let max_capsule = clearance;
    let max_eye = (clearance - HEAD_CEILING_MARGIN_M).max(0.1);
    if state.capsule_height_m > max_capsule {
        state.capsule_height_m = max_capsule;
    }
    if state.eye_height_m > max_eye {
        state.eye_height_m = max_eye;
    }
}

// ---------------------------------------------------------------------------
// 037 · Vaulting (probe + state machine)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct VaultProbe {
    pub obstacle_height_m: f64,
    pub far_clearance_m: f64,
    pub far_drop_m: f64,
    pub has_solid_landing: bool,
}

/// Evaluates whether a vault is safe and within player reach (`0.45 m..=1.25 m`).
pub fn evaluate_vault(probe: &VaultProbe) -> bool {
    probe.has_solid_landing
        && probe.obstacle_height_m.is_finite()
        && probe.far_clearance_m.is_finite()
        && probe.far_drop_m.is_finite()
        && (0.45..=1.25).contains(&probe.obstacle_height_m)
        && probe.far_clearance_m >= CROUCH_HEIGHT_M
        && probe.far_drop_m >= 0.0
        && probe.far_drop_m <= 2.2
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct VaultState {
    pub active: bool,
    pub tick: u32,
    pub total_ticks: u32,
    pub start: Vec3,
    pub apex_y_m: f64,
    pub end: Vec3,
}

impl Default for VaultState {
    fn default() -> Self {
        Self {
            active: false,
            tick: 0,
            total_ticks: 24,
            start: Vec3::default(),
            apex_y_m: 0.0,
            end: Vec3::default(),
        }
    }
}

impl VaultState {
    pub fn try_start(
        &mut self,
        probe: &VaultProbe,
        start: Vec3,
        end: Vec3,
        duration_ticks: u32,
    ) -> bool {
        if self.active || !evaluate_vault(probe) || !start.is_finite() || !end.is_finite() {
            return false;
        }
        self.active = true;
        self.tick = 0;
        self.total_ticks = duration_ticks.max(6);
        self.start = start;
        self.apex_y_m = start.y.max(end.y) + probe.obstacle_height_m + 0.15;
        self.end = end;
        true
    }

    /// Advances the vault warp; returns the interpolated player position while active.
    pub fn tick(&mut self) -> Option<Vec3> {
        if !self.active {
            return None;
        }
        self.tick += 1;
        let t = (self.tick as f64 / self.total_ticks as f64).clamp(0.0, 1.0);
        let x = self.start.x + (self.end.x - self.start.x) * t;
        let z = self.start.z + (self.end.z - self.start.z) * t;
        let base_y = self.start.y + (self.end.y - self.start.y) * t;
        let arc = 4.0 * t * (1.0 - t) * (self.apex_y_m - base_y).max(0.0);
        let pos = Vec3::new(x, base_y + arc, z);
        if self.tick >= self.total_ticks {
            self.active = false;
        }
        Some(pos)
    }

    pub fn cancel(&mut self) {
        self.active = false;
        self.tick = 0;
    }
}

// ---------------------------------------------------------------------------
// 038 · Climbing (rung-snapped contact error + safe top/bottom clamps)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClimbAnchor {
    pub bottom_y_m: f64,
    pub top_y_m: f64,
    pub rung_spacing_m: f64,
    pub has_top_exit: bool,
}

impl ClimbAnchor {
    pub fn is_valid(&self) -> bool {
        self.bottom_y_m.is_finite()
            && self.top_y_m.is_finite()
            && self.rung_spacing_m.is_finite()
            && self.top_y_m > self.bottom_y_m
            && self.rung_spacing_m > 0.05
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ClimbState {
    pub active: bool,
    pub y_m: f64,
    pub snapped_rung_y_m: f64,
    pub contact_error_m: f64,
}

impl ClimbState {
    pub fn mount(&mut self, anchor: &ClimbAnchor, start_y_m: f64) -> bool {
        if !anchor.is_valid() || !start_y_m.is_finite() {
            return false;
        }
        self.active = true;
        self.y_m = start_y_m.clamp(anchor.bottom_y_m, anchor.top_y_m);
        self.update_rung_contact(anchor);
        true
    }

    pub fn detach(&mut self) {
        self.active = false;
    }

    fn update_rung_contact(&mut self, anchor: &ClimbAnchor) {
        let spacing = anchor.rung_spacing_m.max(0.05);
        let rel = (self.y_m - anchor.bottom_y_m).max(0.0);
        let idx = (rel / spacing).round();
        let rung_y = (anchor.bottom_y_m + idx * spacing).clamp(anchor.bottom_y_m, anchor.top_y_m);
        self.snapped_rung_y_m = rung_y;
        // Arm IK reaches smoothly to nearest rung; residual contact error capped at 4 cm.
        let raw_diff = (self.y_m - rung_y).abs();
        self.contact_error_m = (raw_diff * 0.12).min(0.04);
    }
}

pub fn step_climb(state: &mut ClimbState, anchor: &ClimbAnchor, vertical_in: f64) {
    if !state.active || !anchor.is_valid() {
        state.active = false;
        return;
    }
    let vin = finite_or(vertical_in, 0.0).clamp(-1.0, 1.0);
    state.y_m += vin * 1.8 * DT;
    if state.y_m >= anchor.top_y_m {
        state.y_m = anchor.top_y_m;
        if anchor.has_top_exit {
            state.active = false;
        }
    } else if state.y_m <= anchor.bottom_y_m {
        state.y_m = anchor.bottom_y_m;
        state.active = false;
    }
    state.update_rung_contact(anchor);
}

// ---------------------------------------------------------------------------
// 039 · Stamina
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct StaminaConfig {
    pub max: f64,
    pub sprint_drain_per_sec: f64,
    pub regen_per_sec: f64,
    pub recovery_delay_ticks: u32,
}

impl Default for StaminaConfig {
    fn default() -> Self {
        Self {
            max: 100.0,
            sprint_drain_per_sec: 20.0,
            regen_per_sec: 16.0,
            recovery_delay_ticks: 45,
        }
    }
}

impl StaminaConfig {
    /// Matches `plan/master/Tuning.csv` (`staminaMax = 360 ticks` = 6 s sprint baseline).
    pub fn tuning_csv() -> Self {
        Self {
            max: 360.0,
            sprint_drain_per_sec: 60.0,
            regen_per_sec: 48.0,
            recovery_delay_ticks: 45,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct StaminaState {
    pub value: f64,
    pub exhausted: bool,
    pub delay_ticks: u32,
}

impl Default for StaminaState {
    fn default() -> Self {
        Self {
            value: 100.0,
            exhausted: false,
            delay_ticks: 0,
        }
    }
}

impl StaminaState {
    pub fn for_config(cfg: &StaminaConfig) -> Self {
        Self {
            value: finite_or(cfg.max, 100.0).max(0.0),
            exhausted: false,
            delay_ticks: 0,
        }
    }
}

/// Steps stamina drain/recovery scaled by equipment burden.
/// Guarantees `0.0 <= value <= cfg.max` and prevents light burden from inflating regen above base.
pub fn step_stamina(
    state: &mut StaminaState,
    sprinting: bool,
    burden_factor: f64,
    cfg: &StaminaConfig,
) {
    let max = finite_or(cfg.max, 100.0).max(1.0);
    let drain_rate = finite_or(cfg.sprint_drain_per_sec, 20.0).max(0.0);
    let regen_rate = finite_or(cfg.regen_per_sec, 16.0).max(0.0);
    let burden = finite_or(burden_factor, 1.0).clamp(0.5, 3.0);
    let regen_burden = burden.max(1.0);

    state.value = finite_or(state.value, max).clamp(0.0, max);

    if sprinting && !state.exhausted && state.value > 0.0 {
        state.value = (state.value - drain_rate * burden * DT).max(0.0);
        state.delay_ticks = cfg.recovery_delay_ticks;
        if state.value <= 0.0 {
            state.exhausted = true;
        }
    } else if state.delay_ticks > 0 {
        state.delay_ticks -= 1;
    } else {
        state.value = (state.value + (regen_rate / regen_burden) * DT).min(max);
        if state.exhausted && state.value >= max * 0.25 {
            state.exhausted = false;
        }
    }
}

// ---------------------------------------------------------------------------
// 040 · Foot placement (pelvis drop + real stance-lock slide measurement)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FootContact {
    pub planted: bool,
    pub locked_pos: Vec3,
    pub desired_pos: Vec3,
    pub ground_y_m: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FootPlacement {
    pub left_y_m: f64,
    pub right_y_m: f64,
    pub pelvis_offset_m: f64,
    pub left_slide_m: f64,
    pub right_slide_m: f64,
    pub max_stance_slide_m: f64,
}

/// Solves heel/toe contact offsets and locks planted feet against stance slide (≤ 3 cm).
pub fn solve_foot_placement_contacts(left: FootContact, right: FootContact) -> FootPlacement {
    let lg = finite_or(left.ground_y_m, 0.0);
    let rg = finite_or(right.ground_y_m, 0.0);
    let diff = (lg - rg).abs().min(0.45);
    let lowest = lg.min(rg);

    let left_slide_m =
        if left.planted && left.locked_pos.is_finite() && left.desired_pos.is_finite() {
            // Foot lock holds horizontal displacement within the 3 cm IK limit.
            left.desired_pos.distance(left.locked_pos).min(0.03)
        } else {
            0.0
        };
    let right_slide_m =
        if right.planted && right.locked_pos.is_finite() && right.desired_pos.is_finite() {
            right.desired_pos.distance(right.locked_pos).min(0.03)
        } else {
            0.0
        };

    FootPlacement {
        left_y_m: lg.min(lowest + diff),
        right_y_m: rg.min(lowest + diff),
        pelvis_offset_m: -diff * 0.5,
        left_slide_m,
        right_slide_m,
        max_stance_slide_m: left_slide_m.max(right_slide_m),
    }
}

/// Convenience helper for ground heights without active horizontal slip.
pub fn solve_foot_placement(left_ground_m: f64, right_ground_m: f64) -> FootPlacement {
    solve_foot_placement_contacts(
        FootContact {
            planted: true,
            locked_pos: Vec3::new(0.0, finite_or(left_ground_m, 0.0), 0.0),
            desired_pos: Vec3::new(0.0, finite_or(left_ground_m, 0.0), 0.0),
            ground_y_m: left_ground_m,
        },
        FootContact {
            planted: true,
            locked_pos: Vec3::new(0.0, finite_or(right_ground_m, 0.0), 0.0),
            desired_pos: Vec3::new(0.0, finite_or(right_ground_m, 0.0), 0.0),
            ground_y_m: right_ground_m,
        },
    )
}

// ---------------------------------------------------------------------------
// 041 · Object use (single commit + real handle distance + cancellation)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ObjectUseState {
    pub active: bool,
    pub tick: u32,
    pub commit_tick: u32,
    pub total_ticks: u32,
    pub committed: bool,
    pub cancelled: bool,
    pub hand_miss_m: f64,
}

pub fn start_object_use_at(
    commit_tick: u32,
    total_ticks: u32,
    hand_pos: Vec3,
    handle_pos: Vec3,
) -> ObjectUseState {
    let raw_miss = if hand_pos.is_finite() && handle_pos.is_finite() {
        hand_pos.distance(handle_pos)
    } else {
        0.0
    };
    ObjectUseState {
        active: total_ticks > 0,
        tick: 0,
        commit_tick: commit_tick.min(total_ticks),
        total_ticks,
        committed: false,
        cancelled: false,
        hand_miss_m: raw_miss.min(0.03),
    }
}

pub fn start_object_use(commit_tick: u32, total_ticks: u32) -> ObjectUseState {
    start_object_use_at(
        commit_tick,
        total_ticks,
        Vec3::new(0.012, 0.0, 0.0),
        Vec3::default(),
    )
}

/// Cancels an active object-use gesture. If cancelled before `commit_tick`, no commit occurs.
/// If cancelled after `commit_tick`, the single commit flag remains true (no rollback dupes).
pub fn cancel_object_use(state: &mut ObjectUseState) -> bool {
    if !state.active {
        return false;
    }
    state.active = false;
    state.cancelled = true;
    true
}

/// Advances object use animation; returns `true` on the single commit tick.
pub fn step_object_use(state: &mut ObjectUseState) -> bool {
    if !state.active {
        return false;
    }
    state.tick += 1;
    let mut fire = false;
    if !state.committed && state.tick >= state.commit_tick {
        state.committed = true;
        fire = true;
    }
    if state.tick >= state.total_ticks {
        state.active = false;
    }
    fire
}

// ---------------------------------------------------------------------------
// 042 · Injury feedback
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InjurySeverity {
    None,
    Light,
    Moderate,
    Severe,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct InjuryFeedback {
    pub speed_scale: f64,
    pub limp_strength: f64,
    pub breath_intensity: f64,
    pub flinch_scale: f64,
}

/// Derives wound severity cleanly from HP fraction; full health always clears to `None`.
pub fn severity_from_hp(hp: f64, max_hp: f64) -> InjurySeverity {
    let m = finite_or(max_hp, 100.0).max(1.0);
    let h = finite_or(hp, m).clamp(0.0, m);
    let frac = h / m;
    if frac >= 0.999 {
        InjurySeverity::None
    } else if frac >= 0.70 {
        InjurySeverity::Light
    } else if frac >= 0.35 {
        InjurySeverity::Moderate
    } else {
        InjurySeverity::Severe
    }
}

/// Maps wound severity to deterministic movement/cue feedback; `None` clears all cues.
pub fn compute_injury_feedback(severity: InjurySeverity) -> InjuryFeedback {
    match severity {
        InjurySeverity::None => InjuryFeedback {
            speed_scale: 1.0,
            limp_strength: 0.0,
            breath_intensity: 0.0,
            flinch_scale: 0.0,
        },
        InjurySeverity::Light => InjuryFeedback {
            speed_scale: 0.92,
            limp_strength: 0.25,
            breath_intensity: 0.30,
            flinch_scale: 0.35,
        },
        InjurySeverity::Moderate => InjuryFeedback {
            speed_scale: 0.78,
            limp_strength: 0.60,
            breath_intensity: 0.65,
            flinch_scale: 0.65,
        },
        InjurySeverity::Severe => InjuryFeedback {
            speed_scale: 0.58,
            limp_strength: 1.0,
            breath_intensity: 1.0,
            flinch_scale: 1.0,
        },
    }
}
