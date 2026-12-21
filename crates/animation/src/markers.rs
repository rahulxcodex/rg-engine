//! Strict half-open `(prev, current]` marker crossings split at loop boundaries,
//! scrub/restore side-effect suppression, and root-motion delta extraction (`docs/logic/05.4`).

use crate::rig::LocalJointPose;
use glam::Vec3;
use rg_core::ActionInstanceId;
use std::collections::BTreeSet;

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
        let mut fired = Vec::new();
        for &m in markers {
            if m.tick_offset >= loop_duration_ticks {
                continue;
            }
            let crossed_loops: Vec<u64> = match prev_tick {
                None => {
                    // Entry fires markers <= current (or silently marks all loops <= current on restore).
                    if suppress_side_effects {
                        (0..=current_tick)
                            .filter_map(|t| {
                                let lp = if looping { t / loop_duration_ticks } else { 0 };
                                let off = if looping { t % loop_duration_ticks } else { t };
                                (off == m.tick_offset).then_some(lp)
                            })
                            .collect()
                    } else if m.tick_offset <= current_tick {
                        vec![0]
                    } else {
                        Vec::new()
                    }
                }
                Some(prev) => {
                    if current_tick <= prev {
                        Vec::new()
                    } else if !looping {
                        let start_off = prev + 1;
                        if m.tick_offset >= start_off && m.tick_offset <= current_tick {
                            vec![0]
                        } else {
                            Vec::new()
                        }
                    } else {
                        let mut loops = Vec::new();
                        let first_loop = (prev + 1) / loop_duration_ticks;
                        let last_loop = current_tick / loop_duration_ticks;
                        for lp in first_loop..=last_loop {
                            let abs = lp.saturating_mul(loop_duration_ticks).saturating_add(m.tick_offset);
                            if abs > prev && abs <= current_tick {
                                loops.push(lp);
                            }
                        }
                        loops
                    }
                }
            };
            for lp in crossed_loops {
                let key = FiredMarkerKey {
                    action,
                    loop_index: lp,
                    marker_id: m.marker_id,
                    layer: m.layer,
                };
                if self.emitted.insert(key) && !suppress_side_effects {
                    fired.push(key);
                }
            }
        }
        fired.sort();
        fired
    }

    /// Clears state on action end or new actor generation.
    pub fn clear(&mut self) {
        self.emitted.clear();
    }
}

/// Extracts root-motion translation delta as a character-motor request and strips it
/// from the rendered root pose (`docs/logic/05.4`).
pub fn extract_root_motion(prev_root: LocalJointPose, mut cur_root: LocalJointPose) -> (Vec3, LocalJointPose) {
    let delta = cur_root.translation - prev_root.translation;
    cur_root.translation = Vec3::ZERO;
    (delta, cur_root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ik::solve_two_bone_ik;
    use crate::pose::{AnimClipTrack, BlendSpace2D, BlendTriangle, LocomotionStateSelector, PoseKey};
    use crate::rig::{JointDef, Skeleton, retarget_joint_pose, truncate_and_normalize_weights};
    use glam::{Mat4, Quat, Vec2};
    use rg_core::{ActionOrigin, EntityId, SeatId};

    #[test]
    fn reload_marker_39_40_41_42_and_silent_restore() {
        let action = ActionInstanceId {
            epoch: 1,
            actor: EntityId::new(1, 5),
            actor_gen: 1,
            origin: ActionOrigin::Command { seat: SeatId(0), seq: 1 },
            ordinal: 1,
        };
        let markers = [ClipMarker { tick_offset: 40, marker_id: 7, layer: 0 }];

        let mut t1 = MarkerTracker::default();
        assert!(t1.advance(action, 60, false, Some(0), 39, &markers, false).is_empty());
        assert_eq!(t1.advance(action, 60, false, Some(39), 41, &markers, false).len(), 1);

        // Skip 38 -> 42 crosses marker 40 once.
        let mut t2 = MarkerTracker::default();
        assert_eq!(t2.advance(action, 60, false, Some(38), 42, &markers, false).len(), 1);
        assert!(t2.advance(action, 60, false, Some(42), 45, &markers, false).is_empty());

        // Silent restore at 42 emits zero side effects and blocks repeat at 43.
        let mut t3 = MarkerTracker::default();
        assert!(t3.advance(action, 60, false, None, 42, &markers, true).is_empty());
        assert!(t3.advance(action, 60, false, Some(42), 43, &markers, false).is_empty());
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
                JointDef { name: "arm".into(), parent: Some("root".into()), rest_local: arm_local, inverse_bind: arm_model.inverse() },
                JointDef { name: "root".into(), parent: None, rest_local: root_local, inverse_bind: Mat4::IDENTITY },
            ],
            &["root", "arm"],
            &[("grip".into(), "arm".into(), LocalJointPose::IDENTITY)],
        )
        .unwrap();
        assert_eq!(skel.joints[0].name, "root");
        let models = skel.compute_model_poses(&[root_local, arm_local]).unwrap();
        assert!(skel.socket_matrix(&models, "grip").is_ok());
        assert_eq!(truncate_and_normalize_weights(&[(1, 0.5), (2, 0.5), (3, 0.2)], 2).unwrap().len(), 2);

        let bs = BlendSpace2D {
            samples: vec![Vec2::ZERO, Vec2::X, Vec2::Y],
            triangles: vec![BlendTriangle { indices: [0, 1, 2] }],
        };
        let w = bs.weights(Vec2::new(0.25, 0.25)).unwrap();
        assert!((w[0].1 - 0.5).abs() < 1e-4);

        let ik = solve_two_bone_ik(Vec3::ZERO, Vec3::new(0.0, 1.2, 0.0), Vec3::Z, 1.0, 1.0, Vec3::X).unwrap();
        assert!(!ik.clamped && (ik.end - Vec3::new(0.0, 1.2, 0.0)).length() < 1e-4);

        let mut sel = LocomotionStateSelector::new(0.5, 0.2, 3);
        assert_eq!(sel.select(false, true, false, false, 0.0), (crate::pose::AnimState::Grounded, false));
        assert_eq!(sel.select(false, true, false, false, 1.0), (crate::pose::AnimState::Grounded, true));

        let clip = AnimClipTrack::new(
            1.0,
            true,
            vec![
                PoseKey { time_sec: 0.0, pose: LocalJointPose::IDENTITY },
                PoseKey { time_sec: 1.0, pose: LocalJointPose { rotation: Quat::from_rotation_y(1.0), ..LocalJointPose::IDENTITY } },
            ],
        )
        .unwrap();
        let mut cursor = 0;
        let _ = clip.sample(0.5, &mut cursor);
        assert!(retarget_joint_pose(root_local, arm_local, root_local, 1.2).is_ok());
    }
}
