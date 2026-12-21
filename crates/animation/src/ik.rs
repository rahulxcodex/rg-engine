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

    let raw_pole = (pole_hint - root) - dir * (pole_hint - root).dot(dir);
    let bend_dir = raw_pole.try_normalize().unwrap_or_else(|| {
        let fb = last_bend_normal.cross(dir);
        fb.try_normalize().unwrap_or_else(|| {
            let ortho = if dir.x.abs() < 0.9 { Vec3::X } else { Vec3::Z };
            (ortho - dir * dir.dot(ortho)).normalize()
        })
    });
    let bend_normal = dir.cross(bend_dir).try_normalize().unwrap_or(last_bend_normal);
    let mid = root + dir * (upper_len * cos_a) + bend_dir * (upper_len * sin_a);
    Ok(TwoBoneIkResult {
        root,
        mid,
        end,
        clamped,
        bend_normal,
    })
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
