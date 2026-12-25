//! Animation state priority selection, clip sampling, sign-aligned weighted blends,
//! and 2D triangulated barycentric blend spaces (`docs/logic/05.2`).

use crate::AnimationError;
use crate::rig::LocalJointPose;
use glam::{Quat, Vec2};

/// Priority-ordered locomotion/action state (`docs/logic/05.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum AnimState {
    /// Priority 1: Elimination, stun, or exclusive scripted pose.
    ExclusiveOrDown = 1,
    /// Priority 2: Takeoff jump or airborne falling.
    Airborne = 2,
    /// Priority 3: First regained contact landing recovery.
    Landing = 3,
    /// Priority 4: Grounded locomotion or idle.
    Grounded = 4,
}

/// Hysteretic ground-locomotion speed tracker (`05.2`).
#[derive(Debug, Clone)]
pub struct LocomotionStateSelector {
    /// Speed above which actor enters moving state (m/s).
    pub start_speed_mps: f32,
    /// Lower speed below which actor counts toward settling into idle (m/s).
    pub stop_speed_mps: f32,
    /// Required consecutive ticks below `stop_speed_mps` before idling.
    pub settle_ticks: u32,
    moving: bool,
    below_stop_ticks: u32,
}

impl LocomotionStateSelector {
    /// Creates a selector with hysteresis thresholds.
    pub fn new(start_speed_mps: f32, stop_speed_mps: f32, settle_ticks: u32) -> Self {
        Self {
            start_speed_mps,
            stop_speed_mps: stop_speed_mps.min(start_speed_mps),
            settle_ticks,
            moving: false,
            below_stop_ticks: 0,
        }
    }

    /// Selects the highest-priority state from support-relative horizontal speed (`05.2`).
    /// Standing on a moving lift has zero support-relative speed and stays idle.
    pub fn select(
        &mut self,
        exclusive_pose: bool,
        grounded: bool,
        just_landed: bool,
        in_landing_window: bool,
        support_rel_speed_mps: f32,
    ) -> (AnimState, bool) {
        if exclusive_pose {
            self.moving = false;
            self.below_stop_ticks = 0;
            return (AnimState::ExclusiveOrDown, false);
        }
        if !grounded {
            self.moving = false;
            self.below_stop_ticks = 0;
            return (AnimState::Airborne, false);
        }
        if just_landed || in_landing_window {
            self.moving = false;
            self.below_stop_ticks = 0;
            return (AnimState::Landing, false);
        }
        let spd = if support_rel_speed_mps.is_finite() {
            support_rel_speed_mps.max(0.0)
        } else {
            0.0
        };
        if !self.moving {
            if spd > self.start_speed_mps {
                self.moving = true;
                self.below_stop_ticks = 0;
            }
        } else if spd < self.stop_speed_mps {
            self.below_stop_ticks = self.below_stop_ticks.saturating_add(1);
            if self.below_stop_ticks >= self.settle_ticks {
                self.moving = false;
                self.below_stop_ticks = 0;
            }
        } else {
            self.below_stop_ticks = 0;
        }
        (AnimState::Grounded, self.moving)
    }
}

/// One keyframe sample for a single animation channel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PoseKey {
    /// Strictly increasing timestamp in seconds.
    pub time_sec: f32,
    /// Joint pose sample.
    pub pose: LocalJointPose,
}

/// Single-track clip with wrap/clamp sampling and cached forward cursor (`05.2`).
#[derive(Debug, Clone)]
pub struct AnimClipTrack {
    /// Total duration in seconds (`> 0`).
    pub duration_sec: f32,
    /// Whether playback wraps modulo `duration_sec`.
    pub looping: bool,
    /// Strictly increasing keyframes.
    pub keys: Vec<PoseKey>,
}

impl AnimClipTrack {
    /// Validates strictly increasing key times and duration.
    pub fn new(
        duration_sec: f32,
        looping: bool,
        keys: Vec<PoseKey>,
    ) -> Result<Self, AnimationError> {
        if !duration_sec.is_finite() || duration_sec <= 0.0 || keys.is_empty() {
            return Err(AnimationError::Invalid(
                "invalid clip duration or empty keys",
            ));
        }
        if keys
            .iter()
            .any(|key| !(0.0..=duration_sec).contains(&key.time_sec) || !key.pose.is_valid())
            || keys.windows(2).any(|w| w[1].time_sec <= w[0].time_sec)
        {
            return Err(AnimationError::Invalid("invalid poses or key times"));
        }
        Ok(Self {
            duration_sec,
            looping,
            keys,
        })
    }

    /// Samples at `time_sec`, advancing `cursor` monotonically for forward playback or
    /// binary searching after a seek/jump.
    pub fn sample(&self, time_sec: f32, cursor: &mut usize) -> LocalJointPose {
        let t = if !time_sec.is_finite() {
            0.0
        } else if self.looping {
            time_sec.rem_euclid(self.duration_sec)
        } else {
            time_sec.clamp(0.0, self.duration_sec)
        };
        if self.keys.len() == 1 || t <= self.keys[0].time_sec {
            *cursor = 0;
            return self.keys[0].pose;
        }
        let last_idx = self.keys.len() - 1;
        if t >= self.keys[last_idx].time_sec {
            *cursor = last_idx - 1;
            return self.keys[last_idx].pose;
        }
        // Try cached forward cursor first.
        let mut idx = (*cursor).min(last_idx - 1);
        if self.keys[idx].time_sec <= t {
            while idx + 1 < last_idx && self.keys[idx + 1].time_sec <= t {
                idx += 1;
            }
        }
        if !(self.keys[idx].time_sec <= t && t <= self.keys[idx + 1].time_sec) {
            idx = match self.keys.binary_search_by(|k| k.time_sec.total_cmp(&t)) {
                Ok(i) => i.min(last_idx - 1),
                Err(ins) => ins.saturating_sub(1).min(last_idx - 1),
            };
        }
        *cursor = idx;
        let a = self.keys[idx];
        let b = self.keys[idx + 1];
        let span = b.time_sec - a.time_sec;
        a.pose.blend(b.pose, (t - a.time_sec) / span)
    }
}

/// Blends multiple `(pose, weight)` samples aligning quaternion signs to the strongest valid sample (`05.2`).
pub fn blend_weighted_poses(samples: &[(LocalJointPose, f32)]) -> LocalJointPose {
    if samples.is_empty() {
        return LocalJointPose::IDENTITY;
    }
    let strongest_q = samples
        .iter()
        .filter(|(_, w)| w.is_finite() && *w > 0.0)
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|s| s.0.rotation.normalize())
        .unwrap_or(Quat::IDENTITY);

    let mut sum_w = 0.0f32;
    let mut t_acc = glam::Vec3::ZERO;
    let mut s_acc = glam::Vec3::ZERO;
    let mut q_acc = glam::Vec4::ZERO;
    for &(pose, w) in samples {
        if !w.is_finite() || w <= 0.0 {
            continue;
        }
        let mut q = pose.rotation.normalize();
        if q.dot(strongest_q) < 0.0 {
            q = -q;
        }
        t_acc += pose.translation * w;
        s_acc += pose.scale * w;
        q_acc += glam::Vec4::from_array(q.to_array()) * w;
        sum_w += w;
    }
    if sum_w <= 1e-8 {
        return LocalJointPose::IDENTITY;
    }
    let rot = Quat::from_vec4(q_acc);
    LocalJointPose {
        translation: t_acc / sum_w,
        rotation: if rot.length_squared() > 1e-12 {
            rot.normalize()
        } else {
            strongest_q
        },
        scale: s_acc / sum_w,
    }
}

/// Critically-damped / quintic inertialization offset state for seamless single-pose
/// interrupted animation transitions (UE5 / Gears-style).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inertializer {
    offset_pos: glam::Vec3,
    vel_pos: glam::Vec3,
    offset_rot_vec: glam::Vec3,
    vel_rot_vec: glam::Vec3,
    elapsed: f32,
    duration: f32,
}

impl Default for Inertializer {
    fn default() -> Self {
        Self {
            offset_pos: glam::Vec3::ZERO,
            vel_pos: glam::Vec3::ZERO,
            offset_rot_vec: glam::Vec3::ZERO,
            vel_rot_vec: glam::Vec3::ZERO,
            elapsed: 0.0,
            duration: 0.0,
        }
    }
}

impl Inertializer {
    /// Captures the discontinuity offset between the currently displayed pose and a new target pose.
    pub fn trigger(
        &mut self,
        prev_pose: LocalJointPose,
        prev_vel_pos: glam::Vec3,
        new_pose: LocalJointPose,
        blend_time_sec: f32,
    ) {
        self.offset_pos = prev_pose.translation - new_pose.translation;
        self.vel_pos = if prev_vel_pos.is_finite() {
            prev_vel_pos
        } else {
            glam::Vec3::ZERO
        };
        let mut diff = prev_pose.rotation.normalize() * new_pose.rotation.normalize().conjugate();
        if diff.w < 0.0 {
            diff = -diff;
        }
        let (axis, angle) = diff.to_axis_angle();
        self.offset_rot_vec = axis * angle;
        self.vel_rot_vec = glam::Vec3::ZERO;
        self.elapsed = 0.0;
        self.duration = if blend_time_sec.is_finite() && blend_time_sec > 1e-4 {
            blend_time_sec
        } else {
            0.0
        };
    }

    /// Evaluates the inertialized pose after advancing by `dt_sec`, decaying offsets via C² quintic Hermite.
    pub fn evaluate(&mut self, target: LocalJointPose, dt_sec: f32) -> LocalJointPose {
        if self.duration <= 0.0 {
            return target;
        }
        if dt_sec.is_finite() && dt_sec > 0.0 {
            self.elapsed = (self.elapsed + dt_sec).min(self.duration);
        }
        if self.elapsed >= self.duration {
            self.duration = 0.0;
            return target;
        }
        let u = (self.elapsed / self.duration).clamp(0.0, 1.0);
        // Quintic decay factor s(u) = 1 - (10u^3 - 15u^4 + 6u^5) guarantees C² zero endpoints.
        let s = 1.0 - (10.0 * u * u * u - 15.0 * u * u * u * u + 6.0 * u * u * u * u * u);
        let pos_off = self.offset_pos * s + self.vel_pos * (self.elapsed * s);
        let rot_off_vec = self.offset_rot_vec * s + self.vel_rot_vec * (self.elapsed * s);
        let angle = rot_off_vec.length();
        let rot_off = if angle > 1e-6 {
            Quat::from_axis_angle(rot_off_vec / angle, angle)
        } else {
            Quat::IDENTITY
        };
        LocalJointPose {
            translation: target.translation + pos_off,
            rotation: (rot_off * target.rotation.normalize()).normalize(),
            scale: target.scale,
        }
    }
}

/// Compact motion-matching feature descriptor (trajectory + foot kinematics).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionFeature {
    /// Source clip index.
    pub clip_id: u32,
    /// Sample time inside the clip (seconds).
    pub time_sec: f32,
    /// Future trajectory offsets `(dx, dz)` at 0.2s, 0.4s, 0.6s in actor-local space.
    pub trajectory_xz: [[f32; 2]; 3],
    /// Left and right foot positions in actor-local space.
    pub feet_pos: [[f32; 3]; 2],
    /// Left and right foot velocities in actor-local space.
    pub feet_vel: [[f32; 3]; 2],
}

/// Lightweight deterministic pose-matching database returning the lowest-cost clip frame.
#[derive(Debug, Default, Clone)]
pub struct MotionDatabase {
    entries: Vec<MotionFeature>,
}

impl MotionDatabase {
    /// Registers one pose feature sample.
    pub fn push(&mut self, feature: MotionFeature) {
        self.entries.push(feature);
    }

    /// Finds the nearest matching `(clip_id, time_sec, cost)` to `query`.
    pub fn find_best(
        &self,
        query: &MotionFeature,
        trajectory_weight: f32,
        foot_weight: f32,
    ) -> Option<(u32, f32, f32)> {
        let mut best: Option<(u32, f32, f32)> = None;
        for e in &self.entries {
            let mut t_err = 0.0_f32;
            for i in 0..3 {
                let dx = e.trajectory_xz[i][0] - query.trajectory_xz[i][0];
                let dz = e.trajectory_xz[i][1] - query.trajectory_xz[i][1];
                t_err += dx * dx + dz * dz;
            }
            let mut f_err = 0.0_f32;
            for f in 0..2 {
                for a in 0..3 {
                    let dp = e.feet_pos[f][a] - query.feet_pos[f][a];
                    let dv = e.feet_vel[f][a] - query.feet_vel[f][a];
                    f_err += dp * dp + 0.25 * dv * dv;
                }
            }
            let cost = t_err * trajectory_weight + f_err * foot_weight;
            if !cost.is_finite() {
                continue;
            }
            let better = match best {
                None => true,
                Some((bc, bt, bcost)) => {
                    cost < bcost
                        || (cost == bcost && (e.clip_id, e.time_sec.to_bits()) < (bc, bt.to_bits()))
                }
            };
            if better {
                best = Some((e.clip_id, e.time_sec, cost));
            }
        }
        best
    }
}

/// Triangle inside a 2D locomotion blend space (`right`, `forward`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlendTriangle {
    /// Three vertex indices into `BlendSpace2D::samples`.
    pub indices: [usize; 3],
}

/// 2D triangulated barycentric blend space with out-of-range boundary projection (`05.2`).
#[derive(Debug, Clone)]
pub struct BlendSpace2D {
    /// `(right_mps, forward_mps)` coordinates per clip sample.
    pub samples: Vec<Vec2>,
    /// Triangulation covering the authored speed envelope.
    pub triangles: Vec<BlendTriangle>,
}

impl BlendSpace2D {
    /// Returns normalized barycentric weights `[(sample_index, weight); 3]` for `(right, forward)`.
    pub fn weights(&self, point: Vec2) -> Result<[(usize, f32); 3], AnimationError> {
        if !point.is_finite()
            || self.triangles.is_empty()
            || self.triangles.iter().any(|tri| {
                tri.indices
                    .iter()
                    .any(|&i| self.samples.get(i).is_none_or(|p| !p.is_finite()))
            })
        {
            return Err(AnimationError::Invalid(
                "invalid blend space or sample point",
            ));
        }
        let mut best_proj: Option<(f32, [usize; 3], [f32; 3])> = None;
        for tri in &self.triangles {
            let [ia, ib, ic] = tri.indices;
            let a = self.samples[ia];
            let b = self.samples[ib];
            let c = self.samples[ic];
            let v0 = b - a;
            let v1 = c - a;
            let v2 = point - a;
            let d00 = v0.dot(v0);
            let d01 = v0.dot(v1);
            let d11 = v1.dot(v1);
            let d20 = v2.dot(v0);
            let d21 = v2.dot(v1);
            let denom = d00 * d11 - d01 * d01;
            if !denom.is_finite() || denom < 1e-8 {
                continue;
            }
            let v = (d11 * d20 - d01 * d21) / denom;
            let w = (d00 * d21 - d01 * d20) / denom;
            let u = 1.0 - v - w;
            if u >= -1e-5 && v >= -1e-5 && w >= -1e-5 {
                let cu = u.max(0.0);
                let cv = v.max(0.0);
                let cw = w.max(0.0);
                let s = (cu + cv + cw).max(1e-8);
                return Ok([(ia, cu / s), (ib, cv / s), (ic, cw / s)]);
            }
            let vertices = [a, b, c];
            for (from, to) in [(0, 1), (1, 2), (2, 0)] {
                let start = vertices[from];
                let edge = vertices[to] - start;
                let fraction = ((point - start).dot(edge) / edge.length_squared()).clamp(0.0, 1.0);
                let dist_sq = (point - (start + edge * fraction)).length_squared();
                if best_proj.is_none_or(|(bd, _, _)| dist_sq < bd) {
                    let mut weights = [0.0; 3];
                    weights[from] = 1.0 - fraction;
                    weights[to] = fraction;
                    best_proj = Some((dist_sq, tri.indices, weights));
                }
            }
        }
        let (_, idx, bary) = best_proj.ok_or(AnimationError::Invalid("degenerate blend space"))?;
        Ok([(idx[0], bary[0]), (idx[1], bary[1]), (idx[2], bary[2])])
    }
}
