use second_bell::systems::movement_p03::{
    CRAWL_HEIGHT_M, CROUCH_HEIGHT_M, CameraRigConfig, ClimbAnchor, ClimbState, HandAction,
    InjurySeverity, JumpState, LocomotionConfig, LocomotionState, Posture, PostureState,
    STAND_HEIGHT_M, StaminaConfig, StaminaState, VaultProbe, compute_full_body_visibility,
    compute_injury_feedback, evaluate_vault, sample_camera_offsets, solve_foot_placement,
    solve_offhand_grip, start_object_use, step_climb, step_jump, step_locomotion, step_object_use,
    step_posture, step_stamina,
};

#[test]
fn p03_031_locomotion_diagonal_normalized() {
    let cfg = LocomotionConfig::default();
    let mut fwd = LocomotionState::default();
    let mut diag = LocomotionState::default();
    for _ in 0..600 {
        step_locomotion(&mut fwd, 1.0, 0.0, 0.0, cfg.walk_speed_mps, &cfg);
        step_locomotion(&mut diag, 1.0, 1.0, 0.0, cfg.walk_speed_mps, &cfg);
    }
    let rel_diff = ((diag.distance_m - fwd.distance_m) / fwd.distance_m).abs();
    assert!(rel_diff <= 0.01, "diagonal diff {rel_diff} exceeded 1%");
}

#[test]
fn p03_032_camera_bob_disabled_zero_drift() {
    let cfg = CameraRigConfig {
        bob_enabled: false,
        bob_scale: 0.0,
        breath_scale: 0.0,
        impulse_scale: 0.0,
    };
    for tick in 0..120 {
        let off = sample_camera_offsets(tick, 0.0, 0.0, &cfg);
        assert_eq!(off.y_m, 0.0);
        assert_eq!(off.roll_rad, 0.0);
        assert_eq!(off.pitch_rad, 0.0);
    }
}

#[test]
fn p03_033_hands_and_034_full_body() {
    for action in [
        HandAction::Idle,
        HandAction::Aim,
        HandAction::Fire,
        HandAction::Reload,
        HandAction::Melee,
        HandAction::Interact,
    ] {
        let res = solve_offhand_grip(0.08, action);
        assert!(res.separation_m <= 0.02);
        assert!(res.constrained);
    }
    let vis = compute_full_body_visibility(-1.2, true);
    assert!(vis.show_torso && vis.show_boots && vis.show_equipment && vis.cast_head_shadow);
    assert!(!vis.render_head_first_person);
}

#[test]
fn p03_035_jumping_deterministic_apex() {
    let mut s = JumpState {
        grounded: true,
        ..JumpState::default()
    };
    let mut apex = 0.0_f64;
    for i in 0..120 {
        step_jump(&mut s, i == 0, 0.0);
        if s.y_m > apex {
            apex = s.y_m;
        }
    }
    assert!(s.grounded);
    assert!((apex - 0.81).abs() < 0.08);
}

#[test]
fn p03_036_crouch_crawl_clearance() {
    let mut p = PostureState::default();
    for _ in 0..30 {
        step_posture(&mut p, Posture::Stand, 1.0);
    }
    assert_eq!(p.posture, Posture::Crawl);
    assert!(p.capsule_height_m <= 1.0);
    assert!(p.capsule_height_m <= CRAWL_HEIGHT_M + 0.01);

    for _ in 0..30 {
        step_posture(&mut p, Posture::Stand, 1.4);
    }
    assert_eq!(p.posture, Posture::Crouch);
    assert!(p.capsule_height_m <= CROUCH_HEIGHT_M + 0.01);

    for _ in 0..60 {
        step_posture(&mut p, Posture::Stand, 2.2);
    }
    assert_eq!(p.posture, Posture::Stand);
    assert!((p.capsule_height_m - STAND_HEIGHT_M).abs() < 0.01);
}

#[test]
fn p03_037_vaulting_and_038_climbing() {
    assert!(evaluate_vault(&VaultProbe {
        obstacle_height_m: 0.9,
        far_clearance_m: 1.5,
        far_drop_m: 1.0,
        has_solid_landing: true,
    }));
    assert!(!evaluate_vault(&VaultProbe {
        obstacle_height_m: 0.9,
        far_clearance_m: 1.5,
        far_drop_m: 4.0,
        has_solid_landing: false,
    }));

    let anchor = ClimbAnchor {
        bottom_y_m: 0.0,
        top_y_m: 3.0,
        rung_spacing_m: 0.3,
        has_top_exit: true,
    };
    let mut c = ClimbState {
        active: true,
        y_m: 0.0,
        contact_error_m: 0.0,
    };
    for _ in 0..180 {
        step_climb(&mut c, &anchor, 1.0);
    }
    assert!(!c.active);
    assert!((c.y_m - 3.0).abs() < 1e-6);
    assert!(c.contact_error_m <= 0.04);
}

#[test]
fn p03_039_stamina_040_feet_041_use_042_injury() {
    let cfg = StaminaConfig::default();
    let mut st = StaminaState::default();
    for _ in 0..400 {
        step_stamina(&mut st, true, 1.0, &cfg);
        assert!(st.value >= 0.0 && st.value <= cfg.max);
    }
    assert!(st.exhausted);
    for _ in 0..600 {
        step_stamina(&mut st, false, 1.0, &cfg);
    }
    assert!(!st.exhausted);

    let fp = solve_foot_placement(0.0, 0.2);
    assert!(fp.max_stance_slide_m <= 0.03);
    assert!(fp.pelvis_offset_m < 0.0);

    let mut use_state = start_object_use(12, 24);
    let mut commits = 0;
    for _ in 0..30 {
        if step_object_use(&mut use_state) {
            commits += 1;
        }
    }
    assert_eq!(commits, 1);
    assert!(use_state.hand_miss_m <= 0.03);

    let severe = compute_injury_feedback(InjurySeverity::Severe);
    assert!(severe.speed_scale < 1.0 && severe.limp_strength > 0.0);
    let healed = compute_injury_feedback(InjurySeverity::None);
    assert_eq!(healed.speed_scale, 1.0);
    assert_eq!(healed.limp_strength, 0.0);
}
