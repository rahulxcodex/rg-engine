//! Comprehensive Phase 03 — First-Person Movement tests (`031`–`042`).

use second_bell::systems::movement_p03::{
    CRAWL_HEIGHT_M, CROUCH_HEIGHT_M, CameraRigConfig, ClimbAnchor, ClimbState,
    FixedTickAccumulator, FootContact, HEAD_CEILING_MARGIN_M, HandAction, InjurySeverity,
    JumpState, LocomotionConfig, LocomotionState, Posture, PostureState, STAND_HEIGHT_M,
    StaminaConfig, StaminaState, VaultProbe, VaultState, Vec3, aim_drift_px, cancel_object_use,
    compute_full_body_visibility, compute_injury_feedback, evaluate_vault, sample_camera_offsets,
    severity_from_hp, solve_foot_placement_contacts, solve_offhand_grip_vec, start_object_use_at,
    step_climb, step_jump, step_locomotion, step_object_use, step_posture, step_stamina,
};

#[test]
fn p03_031_locomotion_diagonal_strafe_backward_and_nan() {
    let cfg = LocomotionConfig::default();
    let mut fwd = LocomotionState::default();
    let mut diag = LocomotionState::default();
    let mut strafe = LocomotionState::default();
    let mut back = LocomotionState::default();
    for _ in 0..600 {
        step_locomotion(&mut fwd, 1.0, 0.0, 0.0, cfg.walk_speed_mps, &cfg);
        step_locomotion(&mut diag, 1.0, 1.0, 0.0, cfg.walk_speed_mps, &cfg);
        step_locomotion(&mut strafe, 0.0, 1.0, 0.0, cfg.walk_speed_mps, &cfg);
        step_locomotion(&mut back, -1.0, 0.0, 0.0, cfg.walk_speed_mps, &cfg);
    }
    let rel_diff = ((diag.distance_m - fwd.distance_m) / fwd.distance_m).abs();
    assert!(rel_diff <= 0.01, "diagonal diff {rel_diff} exceeded 1%");
    assert!(
        strafe.distance_m < fwd.distance_m,
        "strafe_scale must apply"
    );
    assert!(
        back.distance_m < strafe.distance_m,
        "backward_scale must apply"
    );

    // NaN / negative speed safety
    let mut bad = LocomotionState::default();
    step_locomotion(&mut bad, f64::NAN, f64::INFINITY, f64::NAN, -5.0, &cfg);
    assert!(bad.x.is_finite() && bad.z.is_finite() && bad.vx == 0.0 && bad.vz == 0.0);

    // Tuning.csv profile check
    let tcfg = LocomotionConfig::tuning_csv();
    assert!((tcfg.walk_speed_mps - 4.7).abs() < 1e-9);
    assert!((tcfg.sprint_speed_mps - 7.8).abs() < 1e-9);
}

#[test]
fn p03_032_camera_bob_disabled_and_aim_drift_px() {
    let reduced = CameraRigConfig::reduced_motion();
    for tick in 0..120 {
        let off = sample_camera_offsets(tick, 6.0, 3.0, &reduced);
        assert_eq!(off.y_m, 0.0);
        assert_eq!(off.roll_rad, 0.0);
        assert_eq!(off.pitch_rad, 0.0);
        assert!(aim_drift_px(off.pitch_rad, 64.0_f64.to_radians(), 1080.0).abs() <= 1.0);
    }
    let moving = sample_camera_offsets(15, 6.0, 0.0, &CameraRigConfig::default());
    assert!(moving.y_m.abs() > 0.0);
    let nobob = sample_camera_offsets(
        15,
        6.0,
        0.0,
        &CameraRigConfig {
            bob_enabled: false,
            bob_scale: 1.0,
            breath_scale: 0.0,
            impulse_scale: 0.0,
        },
    );
    assert_eq!(nobob.y_m, 0.0);
    assert_eq!(nobob.roll_rad, 0.0);
}

#[test]
fn p03_033_hands_3d_socket_constraint_all_actions() {
    let socket = Vec3::new(0.2, -0.15, -0.45);
    for action in [
        HandAction::Idle,
        HandAction::Aim,
        HandAction::Fire,
        HandAction::Reload,
        HandAction::Melee,
        HandAction::Interact,
    ] {
        // Large offset clamped within 2 cm (0.02 m) in 3D space.
        let far_hand = Vec3::new(0.32, -0.05, -0.40);
        let res = solve_offhand_grip_vec(far_hand, socket, action);
        assert!(res.constrained);
        assert!(res.separation_m <= 0.02 + 1e-12);
        assert!((res.constrained_pos.distance(socket) - res.separation_m).abs() < 1e-12);

        // Inside budget left unconstrained.
        let near_hand = Vec3::new(0.205, -0.15, -0.45);
        let near_res = solve_offhand_grip_vec(near_hand, socket, action);
        assert!(!near_res.constrained);
        assert_eq!(near_res.constrained_pos, near_hand);
    }

    // Non-finite input safe fallback
    let bad = solve_offhand_grip_vec(Vec3::new(f64::NAN, 0.0, 0.0), socket, HandAction::Aim);
    assert!(bad.constrained_pos.is_finite());
}

#[test]
fn p03_034_full_body_visibility_and_pelvis_alignment() {
    let standing = compute_full_body_visibility(0.0, false);
    let looking_down = compute_full_body_visibility(-1.4, false);
    let crouched = compute_full_body_visibility(-1.2, true);
    for vis in [standing, looking_down, crouched] {
        assert!(vis.show_torso && vis.show_boots && vis.show_equipment && vis.cast_head_shadow);
        assert!(!vis.render_head_first_person);
        assert!(vis.near_clip_safe);
    }
    assert!(crouched.pelvis_y_m < standing.pelvis_y_m);
    assert!(looking_down.torso_pitch_rad < 0.0);
}

#[test]
fn p03_035_jumping_30_trials_and_multi_fps_parity() {
    let mut results = Vec::new();
    for fps in [30.0_f64, 60.0_f64, 120.0_f64] {
        let mut acc = FixedTickAccumulator::default();
        let mut s = JumpState {
            grounded: true,
            ..JumpState::default()
        };
        let mut apex = 0.0_f64;
        let mut x = 0.0_f64;
        let mut fired = false;
        let frames = (2.0 * fps) as usize;
        for _ in 0..frames {
            let ticks = acc.consume(1.0 / fps);
            for _ in 0..ticks {
                let want = !fired;
                if want {
                    fired = true;
                }
                let was_air = !s.grounded;
                step_jump(&mut s, want, 0.0);
                if was_air || !s.grounded {
                    x += 3.0 / 60.0;
                }
                if s.y_m > apex {
                    apex = s.y_m;
                }
            }
        }
        assert!(s.grounded);
        assert!(
            apex > 0.78 && apex < 0.84,
            "unexpected apex {apex} at {fps} fps"
        );
        results.push((apex, x));
    }
    let (base_apex, base_x) = results[1]; // 60 fps
    for (apex, x) in results {
        assert!((apex - base_apex).abs() / base_apex <= 0.02);
        assert!((x - base_x).abs() / base_x <= 0.02);
    }

    // 30 consecutive jumps never allow midair double-jump
    let mut j = JumpState {
        grounded: true,
        ..JumpState::default()
    };
    for _ in 0..30 {
        step_jump(&mut j, true, 0.0);
        let first_vy = j.vy_mps;
        for _ in 0..5 {
            step_jump(&mut j, true, 0.0);
        }
        assert!(j.vy_mps < first_vy, "midair double jump must be rejected");
        for _ in 0..60 {
            step_jump(&mut j, false, 0.0);
        }
        assert!(j.grounded);
    }
}

#[test]
fn p03_036_crouch_crawl_30_low_passages_no_ceiling_poke() {
    for i in 0..30 {
        let clearance = 0.72 + (i as f64) * 0.02; // 0.72 m .. 1.30 m
        let mut p = PostureState::default();
        // Verify even on tick 1 neither capsule nor eye penetrates the low ceiling.
        for _ in 0..40 {
            step_posture(&mut p, Posture::Stand, clearance);
            assert!(
                p.capsule_height_m <= clearance + 1e-9,
                "capsule {} > clearance {}",
                p.capsule_height_m,
                clearance
            );
            assert!(
                p.eye_height_m <= (clearance - HEAD_CEILING_MARGIN_M).max(0.1) + 1e-9,
                "eye {} poked ceiling {}",
                p.eye_height_m,
                clearance
            );
        }
        if clearance < CROUCH_HEIGHT_M {
            assert_eq!(p.posture, Posture::Crawl);
        } else if clearance < STAND_HEIGHT_M {
            assert_eq!(p.posture, Posture::Crouch);
        }
    }

    // Open ceiling recovers full stand cleanly
    let mut p = PostureState {
        posture: Posture::Crawl,
        capsule_height_m: CRAWL_HEIGHT_M,
        eye_height_m: 0.48,
    };
    for _ in 0..60 {
        step_posture(&mut p, Posture::Stand, 2.5);
    }
    assert_eq!(p.posture, Posture::Stand);
    assert!((p.capsule_height_m - STAND_HEIGHT_M).abs() < 0.01);
}

#[test]
fn p03_037_vaulting_30_valid_and_unsafe_rejections() {
    let mut valid_ok = 0;
    for i in 0..30 {
        let h = 0.50 + (i as f64) * 0.025; // 0.50..=1.225
        let probe = VaultProbe {
            obstacle_height_m: h,
            far_clearance_m: 1.5,
            far_drop_m: 0.8,
            has_solid_landing: true,
        };
        let mut v = VaultState::default();
        if v.try_start(
            &probe,
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.8),
            18,
        ) {
            valid_ok += 1;
            let mut last = Vec3::default();
            while let Some(pos) = v.tick() {
                last = pos;
            }
            assert!((last.z - 1.8).abs() < 1e-9);
        }
    }
    assert!(valid_ok >= 29);

    // Unsafe landings rejected
    for bad in [
        VaultProbe {
            obstacle_height_m: 0.9,
            far_clearance_m: 1.5,
            far_drop_m: 4.0,
            has_solid_landing: true,
        },
        VaultProbe {
            obstacle_height_m: 0.9,
            far_clearance_m: 1.5,
            far_drop_m: 1.0,
            has_solid_landing: false,
        },
        VaultProbe {
            obstacle_height_m: 0.9,
            far_clearance_m: 0.8,
            far_drop_m: 1.0,
            has_solid_landing: true,
        },
        VaultProbe {
            obstacle_height_m: 1.8,
            far_clearance_m: 1.8,
            far_drop_m: 0.5,
            has_solid_landing: true,
        },
        VaultProbe {
            obstacle_height_m: f64::NAN,
            far_clearance_m: 1.8,
            far_drop_m: 0.5,
            has_solid_landing: true,
        },
    ] {
        assert!(!evaluate_vault(&bad));
    }
}

#[test]
fn p03_038_climbing_30_climbs_and_no_top_overflow() {
    let anchor = ClimbAnchor {
        bottom_y_m: 0.0,
        top_y_m: 3.0,
        rung_spacing_m: 0.3,
        has_top_exit: true,
    };
    for _ in 0..30 {
        let mut c = ClimbState::default();
        assert!(c.mount(&anchor, 0.0));
        for _ in 0..180 {
            step_climb(&mut c, &anchor, 1.0);
            assert!(c.contact_error_m <= 0.04);
            assert!(c.y_m >= 0.0 && c.y_m <= 3.0);
        }
        assert!(!c.active);
        assert!((c.y_m - 3.0).abs() < 1e-9);
    }

    // Without top exit, player clamps strictly at top_y_m and can detach cleanly.
    let closed_top = ClimbAnchor {
        bottom_y_m: 0.0,
        top_y_m: 3.0,
        rung_spacing_m: 0.3,
        has_top_exit: false,
    };
    let mut c = ClimbState::default();
    assert!(c.mount(&closed_top, 2.5));
    for _ in 0..120 {
        step_climb(&mut c, &closed_top, 1.0);
    }
    assert_eq!(c.y_m, 3.0);
    assert!(c.active);
    c.detach();
    assert!(!c.active);
}

#[test]
fn p03_039_stamina_10_cycles_and_burden_regen_cap() {
    let cfg = StaminaConfig::default();
    for _ in 0..10 {
        let mut st = StaminaState::for_config(&cfg);
        let mut drain_ticks = 0;
        while !st.exhausted {
            step_stamina(&mut st, true, 1.0, &cfg);
            assert!(st.value >= 0.0 && st.value <= cfg.max);
            drain_ticks += 1;
        }
        // 100 / 20 = 5 s = 300 ticks (+/- 1 tick)
        assert!(
            (drain_ticks - 300_i32).abs() <= 1,
            "drain_ticks={drain_ticks}"
        );
        for _ in 0..600 {
            step_stamina(&mut st, false, 1.0, &cfg);
            assert!(st.value >= 0.0 && st.value <= cfg.max);
        }
        assert!(!st.exhausted);
    }

    // Light burden (< 1.0) must NOT inflate regen above base rate.
    let mut light = StaminaState {
        value: 0.0,
        exhausted: true,
        delay_ticks: 0,
    };
    let mut normal = light;
    for _ in 0..60 {
        step_stamina(&mut light, false, 0.5, &cfg);
        step_stamina(&mut normal, false, 1.0, &cfg);
    }
    assert!((light.value - normal.value).abs() < 1e-9);

    // Tuning.csv 360-tick stamina baseline
    let tcfg = StaminaConfig::tuning_csv();
    let mut tst = StaminaState::for_config(&tcfg);
    let mut ticks = 0;
    while !tst.exhausted {
        step_stamina(&mut tst, true, 1.0, &tcfg);
        ticks += 1;
    }
    assert!((ticks - 360_i32).abs() <= 1);
}

#[test]
fn p03_040_foot_placement_041_object_use_042_injury() {
    // 040: real stance slide clamped <= 3 cm
    let fp = solve_foot_placement_contacts(
        FootContact {
            planted: true,
            locked_pos: Vec3::new(0.0, 0.0, 0.0),
            desired_pos: Vec3::new(0.02, 0.0, 0.0),
            ground_y_m: 0.0,
        },
        FootContact {
            planted: true,
            locked_pos: Vec3::new(0.0, 0.2, 0.0),
            desired_pos: Vec3::new(0.0, 0.2, 0.015),
            ground_y_m: 0.2,
        },
    );
    assert!((fp.left_slide_m - 0.02).abs() < 1e-9);
    assert!(fp.max_stance_slide_m <= 0.03);
    assert!(fp.pelvis_offset_m < 0.0);

    // 041: 30 pickups/doors — single commit, cancel before commit fires 0, cancel after fires 1.
    for i in 0..30 {
        let mut u = start_object_use_at(12, 24, Vec3::new(0.018, 0.0, 0.0), Vec3::default());
        assert!(u.hand_miss_m <= 0.03);
        let mut commits = 0;
        for t in 0..30 {
            if i % 3 == 0 && t == 6 {
                assert!(cancel_object_use(&mut u));
            }
            if step_object_use(&mut u) {
                commits += 1;
            }
            if i % 3 == 1 && t == 15 {
                let _ = cancel_object_use(&mut u);
            }
        }
        if i % 3 == 0 {
            assert_eq!(commits, 0, "cancel before commit must not commit");
        } else {
            assert_eq!(commits, 1, "must commit exactly once");
        }
    }

    // 042: HP-linked injury clears cleanly to 1.0 / 0.0 with no lingering limp
    assert_eq!(severity_from_hp(100.0, 100.0), InjurySeverity::None);
    assert_eq!(severity_from_hp(80.0, 100.0), InjurySeverity::Light);
    assert_eq!(severity_from_hp(50.0, 100.0), InjurySeverity::Moderate);
    assert_eq!(severity_from_hp(20.0, 100.0), InjurySeverity::Severe);
    let severe = compute_injury_feedback(severity_from_hp(20.0, 100.0));
    let healed = compute_injury_feedback(severity_from_hp(100.0, 100.0));
    assert!(severe.speed_scale < 0.7 && severe.limp_strength == 1.0);
    assert_eq!(healed.speed_scale, 1.0);
    assert_eq!(healed.limp_strength, 0.0);
    assert_eq!(healed.breath_intensity, 0.0);
    assert_eq!(healed.flinch_scale, 0.0);
}
