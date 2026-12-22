//! Upper-body mask layering, support-relative foot planting, analytical two-bone IK,
//! and bounded facial/speech morph blending (`docs/logic/05.3`).

use crate::AnimationError;
use crate::rig::LocalJointPose;
use glam::{Quat, Vec3};

/// Result of solving one analytical two-bone IK chain (`docs/logic/05.3`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwoBoneIkResult {
    /// Solved upper bone world position (unchanged root).
    pub root: Vec3,
    /// Solved elbow/knee hinge world position.
    pub mid: Vec3,
    /// Solved end effector world position (clamped if target exceeded reach).
    pub end: Vec3,
    /// Whether the target required clamping (unreachable without fade/clamp).
    pub clamped: bool,
    /// Bend plane normal retained for collinear fallback on the next frame.
    pub bend_normal: Vec3,
}

/// Solves a two-bone chain analytically using the cosine rule and pole vector,
/// reusing `last_bend_normal` when nearly collinear (`docs/logic/05.3`).
pub fn solve_two_bone_ik(
    root: Vec3,
    target: Vec3,
    pole_hint: Vec3,
    upper_len: f32,
    lower_len: f32,
    last_bend_normal: Vec3,
) -> Result<TwoBoneIkResult, AnimationError> {
    if !root.is_finite()
        || !target.is_finite()
        || !upper_len.is_finite()
        || !lower_len.is_finite()
        || upper_len <= 1e-4
        || lower_len <= 1e-4
    {
        return Err(AnimationError::Invalid("invalid two-bone IK input"));
    }
    let margin = 1e-4;
    let min_d = (upper_len - lower_len).abs() + margin;
    let max_d = (upper_len + lower_len - margin).max(min_d);
    let to_target = target - root;
    let raw_dist = to_target.length();
    let dir = to_target
        .try_normalize()
        .unwrap_or(Vec3::NEG_Y);
    let clamped = raw_dist < min_d || raw_dist > max_d;
    let dist = raw_dist.clamp(min_d, max_d);
    let end = root + dir * dist;

    // Cosine rule: cos(angle at root) = (u^2 + d^2 - l^2) / (2 * u * d)
    let cos_a = ((upper_len * upper_len + dist * dist - lower_len * lower_len)
        / (2.0 * upper_len * dist))
        .clamp(-1.0, 1.0);
    let sin_a = (1.0 - cos_a * cos_a).max(0.0).sqrt();

    let safe_last_normal = if last_bend_normal.is_finite() {
        last_bend_normal.try_normalize().unwrap_or(Vec3::Z)
    } else {
        Vec3::Z
    };
    let raw_pole = (pole_hint - root) - dir * (pole_hint - root).dot(dir);
    let bend_dir = raw_pole.try_normalize().unwrap_or_else(|| {
        let fb = safe_last_normal.cross(dir);
        fb.try_normalize().unwrap_or_else(|| {
            let ortho = if dir.x.abs() < 0.9 { Vec3::X } else { Vec3::Z };
            (ortho - dir * dir.dot(ortho)).normalize()
        })
    });
    let bend_normal = dir.cross(bend_dir).try_normalize().unwrap_or(safe_last_normal);
    let mid = root + dir * (upper_len * cos_a) + bend_dir * (upper_len * sin_a);
    Ok(TwoBoneIkResult {
        root,
        mid,
        end,
        clamped,
        bend_normal,
    })
}

/// Solves an N-bone kinematic chain toward `target` using iterative FABRIK (Forward And Backward Reaching IK).
pub fn solve_fabrik(
    points: &mut [Vec3],
    target: Vec3,
    tolerance: f32,
    max_iterations: u32,
) -> Result<bool, AnimationError> {
    if points.len() < 2
        || !target.is_finite()
        || !tolerance.is_finite()
        || tolerance <= 0.0
        || points.iter().any(|p| !p.is_finite())
    {
        return Err(AnimationError::Invalid("invalid FABRIK chain"));
    }
    let lengths: Vec<f32> = points.windows(2).map(|w| w[0].distance(w[1])).collect();
    let total_len: f32 = lengths.iter().sum();
    let root = points[0];
    let to_target = target - root;
    let dist = to_target.length();
    if dist >= total_len {
        let dir = to_target.try_normalize().unwrap_or(Vec3::Y);
        for i in 0..lengths.len() {
            points[i + 1] = points[i] + dir * lengths[i];
        }
        return Ok(false);
    }
    let last = points.len() - 1;
    for _ in 0..max_iterations.max(1) {
        if points[last].distance(target) <= tolerance {
            return Ok(true);
        }
        // Backward pass (end effector -> root).
        points[last] = target;
        for i in (0..last).rev() {
            let dir = (points[i] - points[i + 1]).try_normalize().unwrap_or(Vec3::Y);
            points[i] = points[i + 1] + dir * lengths[i];
        }
        // Forward pass (root -> end effector).
        points[0] = root;
        for i in 0..last {
            let dir = (points[i + 1] - points[i]).try_normalize().unwrap_or(Vec3::Y);
            points[i + 1] = points[i] + dir * lengths[i];
        }
    }
    Ok(points[last].distance(target) <= tolerance)
}

/// Support-relative foot-lock anchor (`docs/logic/05.3`) storing world/local lock target per foot.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct FootLockTracker {
    locked_support_id: Option<u64>,
    local_anchor: Vec3,
    weight: f32,
}

impl FootLockTracker {
    /// Updates lock state for one foot; releases on lift-off, support change, or teleport.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        planted: bool,
        support_id: u64,
        support_world: rg_core::Pose,
        foot_world: Vec3,
        blend_rate: f32,
        dt_sec: f32,
        max_unlock_dist_m: f32,
    ) -> Option<Vec3> {
        if !planted || !foot_world.is_finite() {
            self.locked_support_id = None;
            self.weight = (self.weight - blend_rate.max(0.0) * dt_sec.max(0.0)).max(0.0);
            return None;
        }
        if self.locked_support_id != Some(support_id) {
            self.locked_support_id = Some(support_id);
            self.local_anchor = support_world.local_point(foot_world);
            self.weight = 1.0;
        }
        let world_anchor = support_world.point(self.local_anchor);
        if world_anchor.distance(foot_world) > max_unlock_dist_m.max(0.05) {
            self.locked_support_id = None;
            self.weight = 0.0;
            return None;
        }
        Some(foot_world.lerp(world_anchor, self.weight))
    }
}

/// Critically damped scalar spring-damper (exact analytical solution; stable for any `dt`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringDamper {
    /// Current scalar value.
    pub value: f32,
    /// Current scalar velocity.
    pub velocity: f32,
}

impl SpringDamper {
    /// Advances `value` toward `target` with angular frequency `omega = 2*pi/half_life_approx`.
    pub fn step(&mut self, target: f32, omega: f32, dt_sec: f32) -> f32 {
        if !target.is_finite() || !omega.is_finite() || !dt_sec.is_finite() || dt_sec <= 0.0 {
            return self.value;
        }
        let w = omega.max(0.01);
        let x0 = self.value - target;
        let v0 = self.velocity;
        let exp = (-w * dt_sec).exp();
        let c1 = x0;
        let c2 = v0 + w * x0;
        self.value = target + (c1 + c2 * dt_sec) * exp;
        self.velocity = (v0 - w * c2 * dt_sec) * exp;
        self.value
    }
}

/// Critically damped 3D vector spring-damper for weapon sway, recoil recovery, and secondary motion.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringDamperVec3 {
    /// Current position/offset vector.
    pub value: Vec3,
    /// Current velocity vector.
    pub velocity: Vec3,
}

impl SpringDamperVec3 {
    /// Steps each axis independently toward `target` using the exact critically damped solution.
    pub fn step(&mut self, target: Vec3, omega: f32, dt_sec: f32) -> Vec3 {
        let mut sx = SpringDamper { value: self.value.x, velocity: self.velocity.x };
        let mut sy = SpringDamper { value: self.value.y, velocity: self.velocity.y };
        let mut sz = SpringDamper { value: self.value.z, velocity: self.velocity.z };
        self.value = Vec3::new(
            sx.step(target.x, omega, dt_sec),
            sy.step(target.y, omega, dt_sec),
            sz.step(target.z, omega, dt_sec),
        );
        self.velocity = Vec3::new(sx.velocity, sy.velocity, sz.velocity);
        self.value
    }
}

/// Overlays an upper-body action layer onto a base full-body pose using per-bone mask weights (`05.3`).
pub fn apply_masked_layer(
    base: &[LocalJointPose],
    overlay: &[LocalJointPose],
    mask_weights: &[f32],
) -> Result<Vec<LocalJointPose>, AnimationError> {
    if base.len() != overlay.len() || base.len() != mask_weights.len() {
        return Err(AnimationError::Invalid("layer pose or mask length mismatch"));
    }
    Ok(base
        .iter()
        .zip(overlay.iter())
        .zip(mask_weights.iter())
        .map(|((&b, &o), &w)| b.blend(o, w))
        .collect())
}

/// Applies bounded additive aim/breathing/recoil rotation relative to a reference pose (`05.3`).
pub fn apply_additive_rotation(base: LocalJointPose, reference: Quat, sample: Quat, weight: f32) -> LocalJointPose {
    let w = if weight.is_finite() { weight.clamp(0.0, 1.0) } else { 0.0 };
    let delta = sample.normalize() * reference.normalize().conjugate();
    let scaled = Quat::IDENTITY.slerp(delta, w).normalize();
    LocalJointPose {
        rotation: (scaled * base.rotation.normalize()).normalize(),
        ..base
    }
}

/// Bounds pelvis vertical drop when planting feet on uneven terrain (`05.3`).
pub fn clamp_pelvis_drop(left_foot_delta_y: f32, right_foot_delta_y: f32, max_drop_m: f32) -> f32 {
    let lowest = left_foot_delta_y.min(right_foot_delta_y).min(0.0);
    lowest.max(-max_drop_m.max(0.0))
}

/// Applies bounded facial/speech morph weights in mesh space before skinning (`05.3`).
pub fn apply_morph_weights(base_positions: &[Vec3], deltas: &[(&[Vec3], f32)]) -> Result<Vec<Vec3>, AnimationError> {
    let mut out = base_positions.to_vec();
    for &(shape, raw_w) in deltas {
        if shape.len() != out.len() {
            return Err(AnimationError::Invalid("morph target vertex count mismatch"));
        }
        let w = if raw_w.is_finite() { raw_w.clamp(0.0, 1.0) } else { 0.0 };
        if w > 0.0 {
            for (p, &d) in out.iter_mut().zip(shape.iter()) {
                *p += d * w;
            }
        }
    }
    Ok(out)
}
