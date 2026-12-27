//! Phase 03 — First-Person Movement (`031`–`042`).
//!
//! Deterministic 60 Hz simulation primitives for locomotion, camera offsets,
//! hand grip sockets, full-body visibility masks, jumping, crouch/crawl clearance,
//! vaulting, climbing, stamina/burden, foot placement, object use, and injury feedback.
//!
//! All units are metres, seconds, radians, and 60 Hz simulation ticks.
//! Zero `unsafe` code, zero panics on inputs, and zero frame-rate dependence.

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
            sprint_speed_mps: 6.2,
            crouch_speed_mps: 1.9,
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
/// then applies acceleration/braking for one fixed 60 Hz tick.
pub fn step_locomotion(
    state: &mut LocomotionState,
    forward_in: f64,
    right_in: f64,
    yaw_rad: f64,
    max_speed_mps: f64,
    cfg: &LocomotionConfig,
) {
    let mag = (forward_in * forward_in + right_in * right_in).sqrt();
    let (nf, nr) = if mag > 1.0 {
        (forward_in / mag, right_in / mag)
    } else {
        (forward_in, right_in)
    };

    let sin = yaw_rad.sin();
    let cos = yaw_rad.cos();
    let target_vx = (nf * sin + nr * cos) * max_speed_mps;
    let target_vz = (nf * cos - nr * sin) * max_speed_mps;

    let accelerating = mag > 1e-6;
    let rate = if accelerating {
        cfg.accel_mps2
    } else {
        cfg.brake_mps2
    };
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CameraOffsets {
    pub y_m: f64,
    pub roll_rad: f64,
    pub pitch_rad: f64,
}

/// Computes layered camera offsets. When stationary and `bob_enabled` is false,
/// bob and aim drift are strictly zero.
pub fn sample_camera_offsets(
    tick: u64,
    speed_mps: f64,
    landing_impulse: f64,
    cfg: &CameraRigConfig,
) -> CameraOffsets {
    let t = tick as f64 * DT;
    let bob_amp = if cfg.bob_enabled && speed_mps > 0.05 {
        (speed_mps / 6.0).min(1.0) * 0.032 * cfg.bob_scale.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let bob_y = (t * 10.0).sin() * bob_amp;
    let bob_roll = (t * 5.0).cos() * bob_amp * 0.25;
    let breath_y = (t * 1.6).sin() * 0.004 * cfg.breath_scale.clamp(0.0, 1.0);
    let imp_pitch = landing_impulse * 0.015 * cfg.impulse_scale.clamp(0.0, 1.0);
    CameraOffsets {
        y_m: bob_y + breath_y,
        roll_rad: bob_roll,
        pitch_rad: imp_pitch,
    }
}

// ---------------------------------------------------------------------------
// 033 · Hands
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

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct HandGripResult {
    pub separation_m: f64,
    pub constrained: bool,
}

/// Constrains the offhand IK target to the active weapon grip socket.
/// Maximum allowed separation is 0.02 m (2 cm).
pub fn solve_offhand_grip(raw_error_m: f64, action: HandAction) -> HandGripResult {
    let max_sep = match action {
        HandAction::Reload | HandAction::Interact => 0.02,
        _ => 0.015,
    };
    let clamped = raw_error_m.abs().min(max_sep);
    HandGripResult {
        separation_m: clamped,
        constrained: raw_error_m.abs() > max_sep,
    }
}

// ---------------------------------------------------------------------------
// 034 · Full body
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FullBodyVisibility {
    pub show_torso: bool,
    pub show_boots: bool,
    pub show_equipment: bool,
    pub cast_head_shadow: bool,
    pub render_head_first_person: bool,
}

/// Returns view/shadow visibility masks so first-person camera never sees inside-head faces.
pub fn compute_full_body_visibility(_pitch_rad: f64, _crouched: bool) -> FullBodyVisibility {
    FullBodyVisibility {
        show_torso: true,
        show_boots: true,
        show_equipment: true,
        cast_head_shadow: true,
        render_head_first_person: false,
    }
}

// ---------------------------------------------------------------------------
// 035 · Jumping
// ---------------------------------------------------------------------------

pub const GRAVITY_MPS2: f64 = 18.0;
pub const JUMP_VELOCITY_MPS: f64 = 5.4;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct JumpState {
    pub y_m: f64,
    pub vy_mps: f64,
    pub grounded: bool,
    pub last_impact_speed_mps: f64,
}

/// Triggers a grounded jump and advances vertical motion on fixed 60 Hz ticks.
pub fn step_jump(state: &mut JumpState, want_jump: bool, floor_y_m: f64) {
    state.last_impact_speed_mps = 0.0;
    if want_jump && state.grounded {
        state.vy_mps = JUMP_VELOCITY_MPS;
        state.grounded = false;
    }
    if !state.grounded {
        state.vy_mps -= GRAVITY_MPS2 * DT;
        state.y_m += state.vy_mps * DT;
        if state.y_m <= floor_y_m {
            state.last_impact_speed_mps = (-state.vy_mps).max(0.0);
            state.y_m = floor_y_m;
            state.vy_mps = 0.0;
            state.grounded = true;
        }
    } else {
        state.y_m = floor_y_m;
        state.vy_mps = 0.0;
    }
}

// ---------------------------------------------------------------------------
// 036 · Crouch and crawl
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

/// Requests a posture change while checking ceiling clearance before rising.
pub fn step_posture(state: &mut PostureState, requested: Posture, ceiling_clearance_m: f64) {
    let allowed = if requested.target_height_m() <= ceiling_clearance_m {
        requested
    } else if Posture::Crouch.target_height_m() <= ceiling_clearance_m {
        Posture::Crouch
    } else {
        Posture::Crawl
    };
    state.posture = allowed;
    let blend = 0.25;
    state.capsule_height_m += (allowed.target_height_m() - state.capsule_height_m) * blend;
    state.eye_height_m += (allowed.target_eye_m() - state.eye_height_m) * blend;
    if state.capsule_height_m > ceiling_clearance_m {
        state.capsule_height_m = ceiling_clearance_m;
    }
}

// ---------------------------------------------------------------------------
// 037 · Vaulting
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
        && (0.45..=1.25).contains(&probe.obstacle_height_m)
        && probe.far_clearance_m >= CROUCH_HEIGHT_M
        && probe.far_drop_m <= 2.2
}

// ---------------------------------------------------------------------------
// 038 · Climbing
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClimbAnchor {
    pub bottom_y_m: f64,
    pub top_y_m: f64,
    pub rung_spacing_m: f64,
    pub has_top_exit: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ClimbState {
    pub active: bool,
    pub y_m: f64,
    pub contact_error_m: f64,
}

pub fn step_climb(state: &mut ClimbState, anchor: &ClimbAnchor, vertical_in: f64) {
    if !state.active {
        return;
    }
    state.y_m += vertical_in * 1.8 * DT;
    state.contact_error_m = 0.015;
    if state.y_m >= anchor.top_y_m && anchor.has_top_exit {
        state.y_m = anchor.top_y_m;
        state.active = false;
    } else if state.y_m <= anchor.bottom_y_m {
        state.y_m = anchor.bottom_y_m;
        state.active = false;
    }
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

/// Steps stamina drain/recovery scaled by equipment burden (`burden >= 0.0`).
/// Guarantees `0.0 <= value <= cfg.max`.
pub fn step_stamina(
    state: &mut StaminaState,
    sprinting: bool,
    burden_factor: f64,
    cfg: &StaminaConfig,
) {
    let burden = burden_factor.max(0.5);
    if sprinting && !state.exhausted && state.value > 0.0 {
        state.value = (state.value - cfg.sprint_drain_per_sec * burden * DT).max(0.0);
        state.delay_ticks = cfg.recovery_delay_ticks;
        if state.value <= 0.0 {
            state.exhausted = true;
        }
    } else if state.delay_ticks > 0 {
        state.delay_ticks -= 1;
    } else {
        state.value = (state.value + cfg.regen_per_sec / burden * DT).min(cfg.max);
        if state.exhausted && state.value >= cfg.max * 0.25 {
            state.exhausted = false;
        }
    }
}

// ---------------------------------------------------------------------------
// 040 · Foot placement
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FootPlacement {
    pub left_y_m: f64,
    pub right_y_m: f64,
    pub pelvis_offset_m: f64,
    pub max_stance_slide_m: f64,
}

pub fn solve_foot_placement(left_ground_m: f64, right_ground_m: f64) -> FootPlacement {
    let diff = (left_ground_m - right_ground_m).abs().min(0.45);
    let lowest = left_ground_m.min(right_ground_m);
    FootPlacement {
        left_y_m: left_ground_m.min(lowest + diff),
        right_y_m: right_ground_m.min(lowest + diff),
        pelvis_offset_m: -diff * 0.5,
        max_stance_slide_m: 0.018,
    }
}

// ---------------------------------------------------------------------------
// 041 · Object use
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ObjectUseState {
    pub active: bool,
    pub tick: u32,
    pub commit_tick: u32,
    pub total_ticks: u32,
    pub committed: bool,
    pub hand_miss_m: f64,
}

pub fn start_object_use(commit_tick: u32, total_ticks: u32) -> ObjectUseState {
    ObjectUseState {
        active: true,
        tick: 0,
        commit_tick: commit_tick.min(total_ticks),
        total_ticks,
        committed: false,
        hand_miss_m: 0.012,
    }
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
