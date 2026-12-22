//! Parent-first skeleton sorting, inverse-bind validation, skin-weight normalization,
//! and semantic retargeting (`docs/logic/05.1`).

use crate::AnimationError;
use glam::{Mat4, Quat, Vec3};
use std::collections::{BTreeMap, BTreeSet};

/// Local bone transform in canonical right-handed Y-up meters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocalJointPose {
    /// Translation relative to parent.
    pub translation: Vec3,
    /// Unit quaternion rotation relative to parent.
    pub rotation: Quat,
    /// Positive scale relative to parent.
    pub scale: Vec3,
}

impl Default for LocalJointPose {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl LocalJointPose {
    /// Identity local joint pose.
    pub const IDENTITY: Self = Self {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        scale: Vec3::ONE,
    };

    pub(crate) fn is_valid(self) -> bool {
        let rotation_length = self.rotation.length_squared();
        self.translation.is_finite()
            && rotation_length.is_finite()
            && rotation_length > 1e-12
            && self.scale.is_finite()
            && self.scale.min_element() > 0.0
    }

    /// Converts to TRS column-vector matrix.
    pub fn to_matrix(self) -> Mat4 {
        Mat4::from_scale_rotation_translation(
            self.scale,
            self.rotation.normalize(),
            self.translation,
        )
    }

    /// Blends two poses linearly for translation/scale and shortest-arc slerp for rotation (`05.2`).
    pub fn blend(self, other: Self, t: f32) -> Self {
        let f = if t.is_finite() {
            t.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let q1 = self.rotation.normalize();
        let mut q2 = other.rotation.normalize();
        if q1.dot(q2) < 0.0 {
            q2 = -q2;
        }
        Self {
            translation: self.translation.lerp(other.translation, f),
            rotation: q1.slerp(q2, f).normalize(),
            scale: self.scale.lerp(other.scale, f),
        }
    }
}

/// Authored joint definition prior to topological sorting.
#[derive(Debug, Clone, PartialEq)]
pub struct JointDef {
    /// Stable semantic bone name (e.g., `"pelvis"`, `"hand_r"`).
    pub name: String,
    /// Optional parent bone name.
    pub parent: Option<String>,
    /// Local rest pose in canonical space.
    pub rest_local: LocalJointPose,
    /// Inverse bind matrix in model space.
    pub inverse_bind: Mat4,
}

/// Socket attached to a validated joint.
#[derive(Debug, Clone, PartialEq)]
pub struct SocketDef {
    /// Socket name (e.g., `"muzzle"`, `"grip_l"`).
    pub name: String,
    /// Owning joint index in the sorted [`Skeleton`].
    pub joint: usize,
    /// Local offset from joint.
    pub local_offset: LocalJointPose,
}

/// Validated parent-first topologically sorted skeleton (`docs/logic/05.1`).
#[derive(Debug, Clone, PartialEq)]
pub struct Skeleton {
    /// Joints guaranteed sorted with every parent strictly preceding its children.
    pub joints: Vec<JointDef>,
    /// Parent index per joint (`None` for roots).
    pub parents: Vec<Option<usize>>,
    /// Lookup from semantic bone name to sorted index.
    pub by_name: BTreeMap<String, usize>,
    /// Model-space rest matrices.
    pub rest_model: Vec<Mat4>,
    /// Named attachment sockets.
    pub sockets: BTreeMap<String, SocketDef>,
}

impl Skeleton {
    /// Builds and validates a skeleton, sorting joints parent-first and rejecting cycles,
    /// singular binds, inconsistent inverse binds, and missing required semantic bones.
    pub fn build(
        defs: Vec<JointDef>,
        required_semantic_bones: &[&str],
        raw_sockets: &[(String, String, LocalJointPose)],
    ) -> Result<Self, AnimationError> {
        if defs.is_empty() {
            return Err(AnimationError::Invalid("skeleton has zero joints"));
        }
        let mut by_raw: BTreeMap<String, &JointDef> = BTreeMap::new();
        for d in &defs {
            if by_raw.insert(d.name.clone(), d).is_some() {
                return Err(AnimationError::Invalid("duplicate bone name"));
            }
        }
        for &req in required_semantic_bones {
            if !by_raw.contains_key(req) {
                return Err(AnimationError::Missing(req.into()));
            }
        }
        for d in &defs {
            if let Some(p) = &d.parent
                && !by_raw.contains_key(p)
            {
                return Err(AnimationError::Missing(format!("parent bone '{p}'")));
            }
        }

        // DFS parent-first topological sort with cycle detection.
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum State {
            Visiting,
            Done,
        }
        let mut state: BTreeMap<String, State> = BTreeMap::new();
        let mut ordered: Vec<JointDef> = Vec::with_capacity(defs.len());

        fn visit(
            name: &str,
            by_raw: &BTreeMap<String, &JointDef>,
            state: &mut BTreeMap<String, State>,
            ordered: &mut Vec<JointDef>,
        ) -> Result<(), AnimationError> {
            if let Some(&s) = state.get(name) {
                return if s == State::Done {
                    Ok(())
                } else {
                    Err(AnimationError::Cycle(name.to_string()))
                };
            }
            state.insert(name.to_string(), State::Visiting);
            let def = by_raw[name];
            if let Some(parent) = &def.parent {
                visit(parent, by_raw, state, ordered)?;
            }
            state.insert(name.to_string(), State::Done);
            ordered.push(def.clone());
            Ok(())
        }

        let names: Vec<String> = by_raw.keys().cloned().collect();
        for n in &names {
            visit(n, &by_raw, &mut state, &mut ordered)?;
        }

        let mut by_name = BTreeMap::new();
        let mut parents = Vec::with_capacity(ordered.len());
        let mut rest_model = Vec::with_capacity(ordered.len());
        for (idx, j) in ordered.iter().enumerate() {
            if !j.rest_local.is_valid() {
                return Err(AnimationError::SingularBind(j.name.clone()));
            }
            by_name.insert(j.name.clone(), idx);
            let p_idx = j.parent.as_ref().map(|p| by_name[p]);
            parents.push(p_idx);
            let local_m = j.rest_local.to_matrix();
            if !local_m.is_finite() || local_m.determinant().abs() < 1e-8 {
                return Err(AnimationError::SingularBind(j.name.clone()));
            }
            let model_m = match p_idx {
                Some(pi) => rest_model[pi] * local_m,
                None => local_m,
            };
            let inv_det = j.inverse_bind.determinant();
            if !j.inverse_bind.is_finite() || inv_det.abs() < 1e-8 {
                return Err(AnimationError::SingularBind(j.name.clone()));
            }
            let check = model_m * j.inverse_bind;
            let err = (check - Mat4::IDENTITY)
                .to_cols_array()
                .iter()
                .map(|v| v.abs())
                .fold(0.0f32, f32::max);
            if !check.is_finite() || err > 0.02 {
                return Err(AnimationError::SingularBind(format!(
                    "{} (inconsistent inverse bind, err={err:.4})",
                    j.name
                )));
            }
            rest_model.push(model_m);
        }

        let mut sockets = BTreeMap::new();
        let mut seen_sock = BTreeSet::new();
        for (sname, bname, offset) in raw_sockets {
            if !offset.is_valid() {
                return Err(AnimationError::Invalid("invalid socket pose"));
            }
            if !seen_sock.insert(sname.as_str()) {
                return Err(AnimationError::Invalid("duplicate socket name"));
            }
            let &joint = by_name
                .get(bname)
                .ok_or_else(|| AnimationError::Missing(format!("socket bone '{bname}'")))?;
            sockets.insert(
                sname.clone(),
                SocketDef {
                    name: sname.clone(),
                    joint,
                    local_offset: *offset,
                },
            );
        }

        Ok(Self {
            joints: ordered,
            parents,
            by_name,
            rest_model,
            sockets,
        })
    }

    /// Computes model-space matrices parent-first from `locals`.
    pub fn compute_model_poses(
        &self,
        locals: &[LocalJointPose],
    ) -> Result<Vec<Mat4>, AnimationError> {
        if locals.len() != self.joints.len() {
            return Err(AnimationError::Invalid("pose joint count mismatch"));
        }
        let mut model = Vec::with_capacity(self.joints.len());
        for (i, local) in locals.iter().enumerate() {
            let m = local.to_matrix();
            let world = match self.parents[i] {
                Some(p) => model[p] * m,
                None => m,
            };
            model.push(world);
        }
        Ok(model)
    }

    /// Forms the final GPU skinning palette (`model_pose * inverse_bind`) (`05.3`).
    pub fn skin_palette(&self, model_poses: &[Mat4]) -> Result<Vec<Mat4>, AnimationError> {
        if model_poses.len() != self.joints.len() {
            return Err(AnimationError::Invalid("model pose count mismatch"));
        }
        Ok(model_poses
            .iter()
            .zip(self.joints.iter())
            .map(|(&m, j)| m * j.inverse_bind)
            .collect())
    }

    /// Forms dual-quaternion skinning palette entries avoiding candy-wrapper twist collapse.
    pub fn dual_quat_skin_palette(
        &self,
        model_poses: &[Mat4],
    ) -> Result<Vec<DualQuat>, AnimationError> {
        let mats = self.skin_palette(model_poses)?;
        mats.into_iter().map(DualQuat::from_rigid_mat4).collect()
    }

    /// Evaluates a named socket transform in model space.
    pub fn socket_matrix(
        &self,
        model_poses: &[Mat4],
        socket: &str,
    ) -> Result<Mat4, AnimationError> {
        let def = self
            .sockets
            .get(socket)
            .ok_or_else(|| AnimationError::Missing(format!("socket '{socket}'")))?;
        let joint_m = *model_poses
            .get(def.joint)
            .ok_or(AnimationError::Invalid("socket joint out of bounds"))?;
        Ok(joint_m * def.local_offset.to_matrix())
    }
}

/// Unit dual quaternion (`real + eps * dual`) for volume-preserving skinning.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DualQuat {
    /// Real rotation quaternion (unit length).
    pub real: Quat,
    /// Dual translation quaternion (`0.5 * Quat(t, 0) * real`).
    pub dual: Quat,
}

impl DualQuat {
    /// Converts a rigid `Mat4` (rotation + translation) into a unit dual quaternion.
    pub fn from_rigid_mat4(m: Mat4) -> Result<Self, AnimationError> {
        if !m.is_finite() {
            return Err(AnimationError::Invalid("non-finite skinning matrix"));
        }
        let (_, rot, trans) = m.to_scale_rotation_translation();
        if !rot.is_finite() || rot.length_squared() <= 1e-12 || !trans.is_finite() {
            return Err(AnimationError::Invalid("degenerate rigid skinning matrix"));
        }
        let r = rot.normalize();
        let d = Quat::from_xyzw(trans.x, trans.y, trans.z, 0.0) * r * 0.5;
        Ok(Self { real: r, dual: d })
    }

    /// Blends weighted dual quaternions with antipodal sign alignment and renormalizes.
    pub fn blend(samples: &[(DualQuat, f32)]) -> Self {
        let Some(ref_r) = samples
            .iter()
            .filter(|(_, w)| w.is_finite() && *w > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(dq, _)| dq.real)
        else {
            return Self {
                real: Quat::IDENTITY,
                dual: Quat::from_xyzw(0.0, 0.0, 0.0, 0.0),
            };
        };
        let mut r_acc = glam::Vec4::ZERO;
        let mut d_acc = glam::Vec4::ZERO;
        for &(dq, w) in samples {
            if !w.is_finite() || w <= 0.0 {
                continue;
            }
            let sign = if dq.real.dot(ref_r) < 0.0 { -w } else { w };
            r_acc += glam::Vec4::from_array(dq.real.to_array()) * sign;
            d_acc += glam::Vec4::from_array(dq.dual.to_array()) * sign;
        }
        let len = r_acc.length();
        if len <= 1e-8 {
            return Self {
                real: ref_r,
                dual: Quat::from_xyzw(0.0, 0.0, 0.0, 0.0),
            };
        }
        let real = Quat::from_vec4(r_acc / len);
        let dual = Quat::from_vec4(d_acc / len);
        Self { real, dual }
    }

    /// Extracts the reconstructed translation vector from the dual quaternion.
    pub fn translation(self) -> Vec3 {
        let t = self.dual * self.real.conjugate() * 2.0;
        Vec3::new(t.x, t.y, t.z)
    }
}

/// Merges duplicate joint indices, truncates skin weights to at most `max_influences`,
/// rejects invalid entries, and normalizes remaining nonzero weights to sum to `1.0` (`docs/logic/05.1`).
pub fn truncate_and_normalize_weights(
    weights: &[(u16, f32)],
    max_influences: usize,
) -> Result<Vec<(u16, f32)>, AnimationError> {
    if max_influences == 0 {
        return Err(AnimationError::Invalid("max_influences must be > 0"));
    }
    let mut merged: BTreeMap<u16, f32> = BTreeMap::new();
    for &(joint, w) in weights {
        if !w.is_finite() || w < 0.0 {
            return Err(AnimationError::Invalid(
                "negative or non-finite skin weight",
            ));
        }
        if w > 0.0 {
            *merged.entry(joint).or_insert(0.0) += w;
        }
    }
    let mut filtered: Vec<(u16, f32)> = merged.into_iter().collect();
    filtered.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    filtered.truncate(max_influences);
    let sum: f32 = filtered.iter().map(|(_, w)| *w).sum();
    if sum <= 1e-8 {
        return Err(AnimationError::Invalid("vertex has zero valid skin weight"));
    }
    for (_, w) in &mut filtered {
        *w /= sum;
    }
    Ok(filtered)
}

/// Retargets a local joint rotation and translation from source rest basis to destination rest basis,
/// scaling translations by `limb_ratio` (`docs/logic/05.1`).
pub fn retarget_joint_pose(
    src_rest: LocalJointPose,
    src_sample: LocalJointPose,
    dst_rest: LocalJointPose,
    limb_ratio: f32,
) -> Result<LocalJointPose, AnimationError> {
    if !limb_ratio.is_finite()
        || limb_ratio <= 0.0
        || !src_rest.is_valid()
        || !src_sample.is_valid()
        || !dst_rest.is_valid()
    {
        return Err(AnimationError::Invalid(
            "invalid retargeting pose or limb_ratio",
        ));
    }
    let delta_rot = src_sample.rotation.normalize() * src_rest.rotation.normalize().conjugate();
    let dst_rot = (delta_rot * dst_rest.rotation.normalize()).normalize();
    let basis_rot = dst_rest.rotation.normalize() * src_rest.rotation.normalize().conjugate();
    let delta_pos = basis_rot * ((src_sample.translation - src_rest.translation) * limb_ratio);
    Ok(LocalJointPose {
        translation: dst_rest.translation + delta_pos,
        rotation: dst_rot,
        scale: dst_rest.scale,
    })
}

/// Validates hand grip reach against limb length (`05.1`).
pub fn validate_grip_reach(
    shoulder: Vec3,
    grip_target: Vec3,
    upper_len: f32,
    lower_len: f32,
) -> Result<(), AnimationError> {
    let dist = (grip_target - shoulder).length();
    let max_reach = upper_len + lower_len;
    let min_reach = (upper_len - lower_len).abs();
    if !dist.is_finite() || dist > max_reach + 1e-4 || dist < min_reach - 1e-4 {
        return Err(AnimationError::UnreachableGrip(format!(
            "target distance {dist:.3} m outside [{min_reach:.3}, {max_reach:.3}]"
        )));
    }
    Ok(())
}
