//! Canonical math validation, checked TRS reparenting, cell-offset quantization,
//! and fixed-point batch damage arithmetic (`docs/logic/06.3`, `09.3`, `12.4`, `15.1`).

use crate::InfraError;
use glam::{Mat3, Mat4, Quat, Vec3};
use rg_core::NumericTolerances;

/// Canonical right-handed Y-up transform (`T * R * S`) using meters and unit quaternion rotation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanonicalTransform {
    /// World or local translation in meters.
    pub translation: Vec3,
    /// Unit quaternion rotation (`-Z` is local forward).
    pub rotation: Quat,
    /// Positive non-zero local scale factors.
    pub scale: Vec3,
}

impl Default for CanonicalTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl CanonicalTransform {
    /// Identity transform at the origin with unit scale.
    pub const IDENTITY: Self = Self {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        scale: Vec3::ONE,
    };

    /// Constructs and validates a canonical transform, rejecting non-finite inputs,
    /// zero-length quaternions, and zero or negative scale.
    pub fn new(translation: Vec3, rotation: Quat, scale: Vec3) -> Result<Self, InfraError> {
        let q_len_sq = rotation.length_squared();
        if !translation.is_finite()
            || !q_len_sq.is_finite()
            || q_len_sq < 1e-12
            || !scale.is_finite()
            || scale.min_element() <= 1e-6
        {
            return Err(InfraError::Invalid("canonical transform components"));
        }
        Ok(Self {
            translation,
            rotation: rotation.normalize(),
            scale,
        })
    }

    /// Composes `T * R * S` column-vector matrix.
    pub fn to_matrix(self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.translation)
    }

    /// Computes the inverse-transpose normal matrix (`R * diag(1/s)`) for transforming normals
    /// under nonuniform scale without losing precision at small valid scales.
    pub fn normal_matrix(self) -> Result<Mat3, InfraError> {
        if !self.scale.is_finite() || self.scale.min_element() <= 1e-6 || !self.rotation.is_finite()
        {
            return Err(InfraError::SingularTransform(
                "degenerate scale or rotation",
            ));
        }
        let rot = Mat3::from_quat(self.rotation.normalize());
        let inv_s = Vec3::ONE / self.scale;
        let inv_t = Mat3::from_cols(
            rot.x_axis * inv_s.x,
            rot.y_axis * inv_s.y,
            rot.z_axis * inv_s.z,
        );
        if !inv_t.is_finite() {
            return Err(InfraError::SingularTransform("non-finite normal matrix"));
        }
        Ok(inv_t)
    }

    /// Returns `true` if scale is uniform and positive within `tol`.
    pub fn is_uniform_positive_scale(self, tol: f32) -> bool {
        self.scale.is_finite()
            && self.scale.min_element() > 1e-6
            && (self.scale.x - self.scale.y).abs() <= tol
            && (self.scale.y - self.scale.z).abs() <= tol
    }
}

/// Decomposes a column-vector TRS matrix into [`CanonicalTransform`], rejecting singular matrices,
/// non-finite values, reflections/negative scales, unsupported shear, or excessive reconstruction residual.
pub fn decompose_trs_checked(
    matrix: Mat4,
    residual_tol: f32,
    shear_tol: f32,
) -> Result<CanonicalTransform, InfraError> {
    if !matrix.is_finite() {
        return Err(InfraError::SingularTransform("non-finite matrix"));
    }
    // Reject projective last row.
    let rows = matrix.transpose().to_cols_array_2d();
    if (rows[3][0]).abs() > 1e-5
        || (rows[3][1]).abs() > 1e-5
        || (rows[3][2]).abs() > 1e-5
        || (rows[3][3] - 1.0).abs() > 1e-5
    {
        return Err(InfraError::SingularTransform("non-affine matrix"));
    }
    let translation = matrix.w_axis.truncate();
    let x_col = matrix.x_axis.truncate();
    let y_col = matrix.y_axis.truncate();
    let z_col = matrix.z_axis.truncate();
    let sx = x_col.length();
    let sy = y_col.length();
    let sz = z_col.length();
    if sx <= 1e-6 || sy <= 1e-6 || sz <= 1e-6 {
        return Err(InfraError::SingularTransform("zero or degenerate scale"));
    }
    let rx = x_col / sx;
    let ry = y_col / sy;
    let rz = z_col / sz;

    // Reject shear (non-orthogonal basis axes).
    if rx.dot(ry).abs() > shear_tol || rx.dot(rz).abs() > shear_tol || ry.dot(rz).abs() > shear_tol
    {
        return Err(InfraError::SingularTransform(
            "unsupported shear in transform",
        ));
    }
    let rot_mat = Mat3::from_cols(rx, ry, rz);
    if rot_mat.determinant() <= 0.0 {
        return Err(InfraError::SingularTransform(
            "reflection/negative scale unsupported",
        ));
    }
    let rotation = Quat::from_mat3(&rot_mat).normalize();
    let result = CanonicalTransform::new(translation, rotation, Vec3::new(sx, sy, sz))?;

    // Check relative recomposition residual so valid transforms far from origin are accepted.
    let recomposed = result.to_matrix();
    let diff = (recomposed - matrix).to_cols_array();
    let max_err = diff.iter().map(|v| v.abs()).fold(0.0f32, f32::max);
    let max_mag = matrix
        .to_cols_array()
        .iter()
        .map(|v| v.abs())
        .fold(1.0f32, f32::max);
    if !max_err.is_finite() || max_err > residual_tol * max_mag {
        return Err(InfraError::SingularTransform(
            "recomposition residual exceeds tolerance",
        ));
    }
    Ok(result)
}

/// Computes the new local transform when reparenting a child under `new_parent_world`
/// while preserving its world transform (`docs/logic/06.3`).
pub fn reparent_keep_world(
    child_world: Mat4,
    new_parent_world: Mat4,
    residual_tol: f32,
    shear_tol: f32,
) -> Result<CanonicalTransform, InfraError> {
    if !child_world.is_finite() || !new_parent_world.is_finite() {
        return Err(InfraError::SingularTransform(
            "non-finite parent or child matrix",
        ));
    }
    let parent_linear_det = Mat3::from_mat4(new_parent_world).determinant();
    if !parent_linear_det.is_finite() || parent_linear_det.abs() < 1e-9 {
        return Err(InfraError::SingularTransform("singular parent transform"));
    }
    let inv_parent = new_parent_world.inverse();
    let new_local = inv_parent * child_world;
    decompose_trs_checked(new_local, residual_tol, shear_tol)
}

/// Normalizes a vector safely, returning `None` for non-finite or near-zero inputs.
pub fn safe_normalize(v: Vec3, min_len_eps: f32) -> Option<Vec3> {
    if !v.is_finite() {
        return None;
    }
    let len_sq = v.length_squared();
    if !len_sq.is_finite() || len_sq <= min_len_eps * min_len_eps {
        return None;
    }
    Some(v / len_sq.sqrt())
}

/// Compares squared distance between `a` and `b` against `max_range` in `f64` to avoid overflow.
pub fn distance_sq_within(a: Vec3, b: Vec3, max_range: f32) -> bool {
    if !a.is_finite() || !b.is_finite() || !max_range.is_finite() || max_range < 0.0 {
        return false;
    }
    let dx = f64::from(b.x) - f64::from(a.x);
    let dy = f64::from(b.y) - f64::from(a.y);
    let dz = f64::from(b.z) - f64::from(a.z);
    let r = f64::from(max_range);
    dx * dx + dy * dy + dz * dz <= r * r
}

/// Computes facing dot product between two direction vectors (returns `None` if either is degenerate).
pub fn safe_facing_dot(forward: Vec3, to_target: Vec3, tol: &NumericTolerances) -> Option<f32> {
    let f = safe_normalize(forward, tol.unit_length_eps)?;
    let t = safe_normalize(to_target, tol.unit_length_eps)?;
    Some(f.dot(t).clamp(-1.0, 1.0))
}

/// Validates that `(right, up, forward)` forms a finite, right-handed orthonormal basis
/// where camera forward points along local `-Z` (`right × up == -forward`).
pub fn validate_handed_basis(right: Vec3, up: Vec3, forward_neg_z: Vec3, eps: f32) -> bool {
    if !right.is_finite() || !up.is_finite() || !forward_neg_z.is_finite() {
        return false;
    }
    (right.length() - 1.0).abs() <= eps
        && (up.length() - 1.0).abs() <= eps
        && (forward_neg_z.length() - 1.0).abs() <= eps
        && right.dot(up).abs() <= eps
        && right.dot(forward_neg_z).abs() <= eps
        && up.dot(forward_neg_z).abs() <= eps
        && right.cross(up).dot(-forward_neg_z) > 1.0 - eps
}

/// Cell-plus-local-offset position for deterministic network quantization (`docs/logic/09.3`).
///
/// Each cell spans `cell_size_mm` millimeters (default `16_000` mm = `16 m`).
/// Local offsets are clamped/carried into `[0, cell_size_mm)` with explicit carry across cell boundaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct QuantizedCellPos {
    /// Coarse integer cell coordinate `(x, y, z)`.
    pub cell: [i32; 3],
    /// Local millimeter offset inside the cell `[0, cell_size_mm)`.
    pub local_mm: [i32; 3],
    /// Cell edge length in millimeters.
    pub cell_size_mm: i32,
}

impl QuantizedCellPos {
    /// Default 16-meter cell edge length in millimeters.
    pub const DEFAULT_CELL_SIZE_MM: i32 = 16_000;

    /// Quantizes a world position in meters using round-nearest (ties away from zero via `round()`).
    pub fn from_meters(pos: Vec3, cell_size_mm: i32) -> Result<Self, InfraError> {
        if !pos.is_finite() || cell_size_mm <= 0 {
            return Err(InfraError::Invalid("cell position or cell size"));
        }
        let mut cell = [0i32; 3];
        let mut local_mm = [0i32; 3];
        let size = i64::from(cell_size_mm);
        for i in 0..3 {
            let mm_f = f64::from(pos[i]) * 1000.0;
            if !mm_f.is_finite()
                || mm_f < (i32::MIN as f64) * (size as f64)
                || mm_f > (i32::MAX as f64) * (size as f64)
            {
                return Err(InfraError::Invalid("world position overflows cell grid"));
            }
            let total_mm = mm_f.round() as i64;
            let c = total_mm.div_euclid(size);
            let rem = total_mm.rem_euclid(size);
            cell[i] =
                i32::try_from(c).map_err(|_| InfraError::Invalid("cell coordinate overflow"))?;
            local_mm[i] = rem as i32;
        }
        Ok(Self {
            cell,
            local_mm,
            cell_size_mm,
        })
    }

    /// Applies an integer millimeter delta with explicit cell-boundary carry.
    pub fn apply_delta_mm(mut self, delta_mm: [i64; 3]) -> Result<Self, InfraError> {
        let size = i64::from(self.cell_size_mm);
        for i in 0..3 {
            let sum = i64::from(self.local_mm[i])
                .checked_add(delta_mm[i])
                .ok_or(InfraError::Invalid("delta overflow"))?;
            let cell_carry = sum.div_euclid(size);
            let rem = sum.rem_euclid(size);
            let next_cell = i64::from(self.cell[i])
                .checked_add(cell_carry)
                .ok_or(InfraError::Invalid("cell carry overflow"))?;
            self.cell[i] =
                i32::try_from(next_cell).map_err(|_| InfraError::Invalid("cell carry overflow"))?;
            self.local_mm[i] = rem as i32;
        }
        Ok(self)
    }

    /// Reconstructs world position in meters.
    pub fn to_meters(self) -> Vec3 {
        let size = f64::from(self.cell_size_mm);
        let x = (f64::from(self.cell[0]) * size + f64::from(self.local_mm[0])) / 1000.0;
        let y = (f64::from(self.cell[1]) * size + f64::from(self.local_mm[1])) / 1000.0;
        let z = (f64::from(self.cell[2]) * size + f64::from(self.local_mm[2])) / 1000.0;
        Vec3::new(x as f32, y as f32, z as f32)
    }
}

/// Rounds `numerator / denominator` with `denominator > 0` using **nearest, halves up** (`+0.5 -> +1`).
pub fn round_half_up_div(numerator: i64, denominator: i64) -> Result<i64, InfraError> {
    if denominator <= 0 {
        return Err(InfraError::Invalid("denominator must be positive"));
    }
    let half = denominator / 2;
    let sum = numerator
        .checked_add(half)
        .ok_or(InfraError::Invalid("fixed-point numerator overflow"))?;
    Ok(sum.div_euclid(denominator))
}

/// Actor defense pools in whole integer units (`docs/logic/15.1`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DefensePool {
    /// Shield absorbed first (100% absorption).
    pub shield: i64,
    /// Armor absorbing `armor_absorption_pct`% rounded down.
    pub armor: i64,
    /// Health absorbed last; reaching `0` kills the actor.
    pub health: i64,
    /// Percentage of post-shield damage routed to armor (`0..=100`).
    pub armor_absorption_pct: i64,
}

/// Breakdown of one applied damage hit.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DamageBreakdown {
    /// Shield units removed.
    pub shield_lost: i64,
    /// Armor units removed.
    pub armor_lost: i64,
    /// Health units removed.
    pub health_lost: i64,
}

/// Applies one whole-unit hit to `pool`: shields first, then armor absorption rounded down,
/// then remaining damage to health (`docs/logic/15.1` worked example).
pub fn apply_fixed_damage(pool: &mut DefensePool, amount: i64) -> DamageBreakdown {
    let dmg = amount.max(0);
    let shield_lost = dmg.min(pool.shield.max(0));
    pool.shield = (pool.shield - shield_lost).max(0);
    let rem = dmg - shield_lost;

    let pct = pool.armor_absorption_pct.clamp(0, 100);
    let desired_armor = (i128::from(rem) * i128::from(pct) / 100) as i64;
    let armor_lost = desired_armor.min(pool.armor.max(0));
    pool.armor = (pool.armor - armor_lost).max(0);

    let health_dmg = rem - armor_lost;
    let health_lost = health_dmg.min(pool.health.max(0));
    pool.health = (pool.health - health_lost).max(0);

    DamageBreakdown {
        shield_lost,
        armor_lost,
        health_lost,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reparent_keep_world_matches_06_3_worked_example() {
        let parent_a =
            CanonicalTransform::new(Vec3::new(10.0, 0.0, 0.0), Quat::IDENTITY, Vec3::splat(2.0))
                .unwrap();
        let child_local =
            CanonicalTransform::new(Vec3::new(2.0, 0.0, 0.0), Quat::IDENTITY, Vec3::ONE).unwrap();
        let child_world = parent_a.to_matrix() * child_local.to_matrix();
        assert!((child_world.w_axis.x - 14.0).abs() < 1e-5);

        let parent_b =
            CanonicalTransform::new(Vec3::new(5.0, 0.0, 0.0), Quat::IDENTITY, Vec3::ONE).unwrap();
        let kept = reparent_keep_world(child_world, parent_b.to_matrix(), 1e-4, 1e-4).unwrap();
        assert!((kept.translation.x - 9.0).abs() < 1e-5);

        // Singular parent rejected.
        let singular = Mat4::from_scale(Vec3::new(1.0, 0.0, 1.0));
        assert!(reparent_keep_world(child_world, singular, 1e-4, 1e-4).is_err());

        // Shear rejected.
        let mut sheared = Mat4::IDENTITY;
        sheared.y_axis.x = 0.5;
        assert!(decompose_trs_checked(sheared, 1e-4, 1e-4).is_err());
    }

    #[test]
    fn cell_quantization_carries_across_boundaries() {
        let q = QuantizedCellPos::from_meters(Vec3::new(15.999, 0.0, -0.001), 16_000).unwrap();
        assert_eq!(q.cell, [0, 0, -1]);
        assert_eq!(q.local_mm, [15_999, 0, 15_999]);
        let moved = q.apply_delta_mm([2, 0, 1]).unwrap();
        assert_eq!(moved.cell, [1, 0, 0]);
        assert_eq!(moved.local_mm, [1, 0, 0]);
        assert!((moved.to_meters() - Vec3::new(16.001, 0.0, 0.0)).length() < 1e-4);
    }

    #[test]
    fn fixed_damage_matches_15_1_worked_example() {
        let mut pool = DefensePool {
            shield: 10,
            armor: 8,
            health: 20,
            armor_absorption_pct: 50,
        };
        let a = apply_fixed_damage(&mut pool, 18);
        assert_eq!(
            a,
            DamageBreakdown {
                shield_lost: 10,
                armor_lost: 4,
                health_lost: 4,
            }
        );
        let b = apply_fixed_damage(&mut pool, 22);
        assert_eq!(
            b,
            DamageBreakdown {
                shield_lost: 0,
                armor_lost: 4,
                health_lost: 16,
            }
        );
        assert_eq!(pool.health, 0);
        assert_eq!(round_half_up_div(5, 2).unwrap(), 3);
    }
}
