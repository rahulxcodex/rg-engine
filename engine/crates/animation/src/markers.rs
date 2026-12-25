//! Strict half-open `(prev, current]` marker crossings split at loop boundaries,
//! scrub/restore side-effect suppression, and root-motion delta extraction (`docs/logic/05.4`).

use crate::rig::LocalJointPose;
use glam::Vec3;
use rg_core::ActionInstanceId;
use std::collections::{BTreeMap, BTreeSet};

/// Authored clip marker firing at an exact elapsed tick or normalized time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClipMarker {
    /// Tick offset within one clip loop.
    pub tick_offset: u64,
    /// Stable marker identifier (e.g. reload transfer = `40`).
    pub marker_id: u32,
    /// Layer tag distinguishing arms vs observer vs audio layers.
    pub layer: u16,
}

/// Deduplicated emitted marker key (`docs/logic/05.4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FiredMarkerKey {
    /// Shared FP/observer action instance ID.
    pub action: ActionInstanceId,
    /// Loop index containing the crossed marker.
    pub loop_index: u64,
    /// Marker ID.
    pub marker_id: u32,
    /// Layer tag.
    pub layer: u16,
}

/// Tracks emitted markers and ensures skipping `38 -> 42` crosses marker `40` once while
/// restoring/scrubbing to `42` never replays side effects (`docs/logic/05.4`).
#[derive(Debug, Default, Clone)]
pub struct MarkerTracker {
    emitted: BTreeSet<FiredMarkerKey>,
    restored_through: BTreeMap<ActionInstanceId, u64>,
}

impl MarkerTracker {
    /// Collects newly crossed markers in `(prev_tick, current_tick]` splitting across loops.
    /// Passing `suppress_side_effects = true` (e.g. scrub/restore) marks them seen without returning events.
    #[allow(clippy::too_many_arguments)]
    pub fn advance(
        &mut self,
        action: ActionInstanceId,
        loop_duration_ticks: u64,
        looping: bool,
        prev_tick: Option<u64>,
        current_tick: u64,
        markers: &[ClipMarker],
        suppress_side_effects: bool,
    ) -> Vec<FiredMarkerKey> {
        if loop_duration_ticks == 0 || markers.is_empty() {
            return Vec::new();
        }
        if suppress_side_effects && prev_tick.is_none() {
            let end = self.restored_through.entry(action).or_default();
            *end = (*end).max(current_tick);
            return Vec::new();
        }
        let first_tick = match (prev_tick, self.restored_through.get(&action).copied()) {
            (None, None) => 0,
            (a, b) => {
                let Some(first) = a.into_iter().chain(b).max().and_then(|t| t.checked_add(1))
                else {
                    return Vec::new();
                };
                first
            }
        };
        if first_tick > current_tick {
            return Vec::new();
        }
        let mut fired = Vec::new();
        for &m in markers {
            if m.tick_offset > loop_duration_ticks || m.tick_offset > current_tick {
                continue;
            }
            let (first_loop, last_loop) = if looping {
                let first = first_tick
                    .saturating_sub(m.tick_offset)
                    .div_ceil(loop_duration_ticks);
                let last = (current_tick - m.tick_offset) / loop_duration_ticks;
                (first, last)
            } else if m.tick_offset >= first_tick {
                (0, 0)
            } else {
                continue;
            };
            for lp in first_loop..=last_loop {
                let key = FiredMarkerKey {
                    action,
                    loop_index: lp,
                    marker_id: m.marker_id,
                    layer: m.layer,
                };
                if self.emitted.insert(key) && !suppress_side_effects {
                    fired.push((lp * loop_duration_ticks + m.tick_offset, key));
                }
            }
        }
        fired.sort();
        fired.into_iter().map(|(_, key)| key).collect()
    }

    /// Evicts marker dedup state for one completed action instance to bound memory.
    pub fn finish_action(&mut self, action: ActionInstanceId) {
        self.emitted.retain(|k| k.action != action);
        self.restored_through.remove(&action);
    }

    /// Clears state on action end or new actor generation.
    pub fn clear(&mut self) {
        self.emitted.clear();
        self.restored_through.clear();
    }
}

/// Extracts root-motion translation delta as a character-motor request and strips it
/// from the rendered root pose (`docs/logic/05.4`).
pub fn extract_root_motion(
    prev_root: LocalJointPose,
    mut cur_root: LocalJointPose,
) -> (Vec3, LocalJointPose) {
    let delta = cur_root.translation - prev_root.translation;
    cur_root.translation = Vec3::ZERO;
    (delta, cur_root)
}

/// Extracts planar XZ translation delta and shortest-arc yaw rotation delta (radians),
/// keeping vertical `Y` motion on the rendered root pose (`docs/logic/05.4`).
pub fn extract_root_motion_delta(
    prev_root: LocalJointPose,
    mut cur_root: LocalJointPose,
) -> (Vec3, f32, LocalJointPose) {
    let dx = cur_root.translation.x - prev_root.translation.x;
    let dz = cur_root.translation.z - prev_root.translation.z;
    let prev_yaw = prev_root
        .rotation
        .normalize()
        .to_euler(glam::EulerRot::YXZ)
        .0;
    let cur_yaw = cur_root
        .rotation
        .normalize()
        .to_euler(glam::EulerRot::YXZ)
        .0;
    let mut dyaw = cur_yaw - prev_yaw;
    while dyaw > std::f32::consts::PI {
        dyaw -= std::f32::consts::TAU;
    }
    while dyaw < -std::f32::consts::PI {
        dyaw += std::f32::consts::TAU;
    }
    cur_root.translation.x = 0.0;
    cur_root.translation.z = 0.0;
    (Vec3::new(dx, 0.0, dz), dyaw, cur_root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ik::solve_two_bone_ik;
    use crate::pose::{
        AnimClipTrack, BlendSpace2D, BlendTriangle, LocomotionStateSelector, PoseKey,
    };
    use crate::rig::{JointDef, Skeleton, retarget_joint_pose, truncate_and_normalize_weights};
    use glam::{Mat4, Quat, Vec2};
    use rg_core::{ActionOrigin, EntityId, SeatId};

    #[test]
    fn reload_marker_39_40_41_42_and_silent_restore() {
        let action = ActionInstanceId {
            epoch: 1,
            actor: EntityId::new(1, 5),
            actor_gen: 1,
            origin: ActionOrigin::Command {
                seat: SeatId(0),
                seq: 1,
            },
            ordinal: 1,
        };
        let markers = [ClipMarker {
            tick_offset: 40,
            marker_id: 7,
            layer: 0,
        }];

        let mut t1 = MarkerTracker::default();
        assert!(
            t1.advance(action, 60, false, Some(0), 39, &markers, false)
                .is_empty()
        );
        assert_eq!(
            t1.advance(action, 60, false, Some(39), 41, &markers, false)
                .len(),
            1
        );

        // Skip 38 -> 42 crosses marker 40 once.
        let mut t2 = MarkerTracker::default();
        assert_eq!(
            t2.advance(action, 60, false, Some(38), 42, &markers, false)
                .len(),
            1
        );
        assert!(
            t2.advance(action, 60, false, Some(42), 45, &markers, false)
                .is_empty()
        );

        // Silent restore at 42 emits zero side effects and blocks repeat at 43.
        let mut t3 = MarkerTracker::default();
        assert!(
            t3.advance(action, 60, false, None, 42, &markers, true)
                .is_empty()
        );
        assert!(
            t3.advance(action, 60, false, Some(42), 43, &markers, false)
                .is_empty()
        );
    }

    #[test]
    fn looping_markers_begin_each_loop_in_timestamp_order() {
        let action = ActionInstanceId {
            epoch: 1,
            actor: EntityId::new(1, 5),
            actor_gen: 1,
            origin: ActionOrigin::System { seq: 0 },
            ordinal: 0,
        };
        let markers = [
            ClipMarker {
                tick_offset: 0,
                marker_id: 9,
                layer: 0,
            },
            ClipMarker {
                tick_offset: 2,
                marker_id: 1,
                layer: 0,
            },
            ClipMarker {
                tick_offset: 4,
                marker_id: 3,
                layer: 0,
            },
        ];
        let mut tracker = MarkerTracker::default();
        let fired = tracker.advance(action, 4, true, None, 6, &markers, false);
        assert_eq!(
            fired
                .into_iter()
                .map(|f| (f.loop_index, f.marker_id))
                .collect::<Vec<_>>(),
            [(0, 9), (0, 1), (0, 3), (1, 9), (1, 1)]
        );
        tracker.clear();
        assert!(
            tracker
                .advance(action, 4, true, None, u64::MAX - 1, &markers, true)
                .is_empty()
        );
        assert!(
            tracker
                .advance(
                    action,
                    4,
                    true,
                    Some(u64::MAX - 2),
                    u64::MAX,
                    &markers,
                    false
                )
                .is_empty()
        );
    }

    #[test]
    fn skeleton_blend_space_ik_and_retargeting() {
        let root_local = LocalJointPose::IDENTITY;
        let arm_local = LocalJointPose {
            translation: Vec3::new(0.0, 1.0, 0.0),
            ..LocalJointPose::IDENTITY
        };
        let arm_model = root_local.to_matrix() * arm_local.to_matrix();
        let skel = Skeleton::build(
            vec![
                JointDef {
                    name: "arm".into(),
                    parent: Some("root".into()),
                    rest_local: arm_local,
                    inverse_bind: arm_model.inverse(),
                },
                JointDef {
                    name: "root".into(),
                    parent: None,
                    rest_local: root_local,
                    inverse_bind: Mat4::IDENTITY,
                },
            ],
            &["root", "arm"],
            &[("grip".into(), "arm".into(), LocalJointPose::IDENTITY)],
        )
        .unwrap();
        assert_eq!(skel.joints[0].name, "root");
        let models = skel.compute_model_poses(&[root_local, arm_local]).unwrap();
        assert!(skel.socket_matrix(&models, "grip").is_ok());
        assert_eq!(
            truncate_and_normalize_weights(&[(1, 0.5), (2, 0.5), (3, 0.2)], 2)
                .unwrap()
                .len(),
            2
        );

        let bs = BlendSpace2D {
            samples: vec![Vec2::ZERO, Vec2::X, Vec2::Y],
            triangles: vec![BlendTriangle { indices: [0, 1, 2] }],
        };
        let w = bs.weights(Vec2::new(0.25, 0.25)).unwrap();
        assert!((w[0].1 - 0.5).abs() < 1e-4);
        let w = bs.weights(Vec2::new(1.5, 1.0)).unwrap();
        assert_eq!(w, [(0, 0.0), (1, 0.75), (2, 0.25)]);
        assert!(bs.weights(Vec2::NAN).is_err());
        assert!(
            BlendSpace2D {
                samples: vec![Vec2::ZERO],
                triangles: bs.triangles.clone()
            }
            .weights(Vec2::ZERO)
            .is_err()
        );

        let ik = solve_two_bone_ik(
            Vec3::ZERO,
            Vec3::new(0.0, 1.2, 0.0),
            Vec3::Z,
            1.0,
            1.0,
            Vec3::X,
        )
        .unwrap();
        assert!(!ik.clamped && (ik.end - Vec3::new(0.0, 1.2, 0.0)).length() < 1e-4);

        let mut sel = LocomotionStateSelector::new(0.5, 0.2, 3);
        assert_eq!(
            sel.select(false, true, false, false, 0.0),
            (crate::pose::AnimState::Grounded, false)
        );
        assert_eq!(
            sel.select(false, true, false, false, 1.0),
            (crate::pose::AnimState::Grounded, true)
        );

        let clip = AnimClipTrack::new(
            1.0,
            true,
            vec![
                PoseKey {
                    time_sec: 0.0,
                    pose: LocalJointPose::IDENTITY,
                },
                PoseKey {
                    time_sec: 1.0,
                    pose: LocalJointPose {
                        rotation: Quat::from_rotation_y(1.0),
                        ..LocalJointPose::IDENTITY
                    },
                },
            ],
        )
        .unwrap();
        let mut cursor = 0;
        let _ = clip.sample(0.5, &mut cursor);
        assert!(retarget_joint_pose(root_local, arm_local, root_local, 1.2).is_ok());
    }
}
