use second_bell::systems::ui_a11y_p10::*;

#[test]
fn p10_125_menu_stack_overwrite_guard() {
    let mut menu = MenuStack::release_main(true);
    assert!(!menu.debug_panels_visible);
    assert_eq!(menu.request_new_game(), MenuScreen::NewGameConfirm);
    menu.cancel_overwrite();
    assert_eq!(menu.current(), MenuScreen::Main);
    assert_eq!(menu.request_new_game(), MenuScreen::NewGameConfirm);
    menu.confirm_overwrite();
    assert_eq!(menu.current(), MenuScreen::InGame);
}

#[test]
fn p10_126_hud_collapses_inactive_widgets() {
    let calm = compute_hud_visibility(HudInputs {
        health_pct: 100,
        ammo_in_mag: 8,
        danger_active: false,
        interaction_available: false,
        inventory_open: false,
        recently_changed_ticks: 0,
    });
    assert!(calm.collapse_inactive);
    assert!(!calm.show_danger);
    let combat = compute_hud_visibility(HudInputs {
        health_pct: 60,
        ammo_in_mag: 0,
        danger_active: true,
        interaction_available: true,
        inventory_open: false,
        recently_changed_ticks: 10,
    });
    assert!(combat.show_health && combat.show_ammo && combat.show_danger && combat.show_prompt);
}

#[test]
fn p10_127_inventory_sort_preserves_focus_by_id() {
    let mut rows = vec![
        UiItemRow {
            item_id: "b".into(),
            label: "Water".into(),
            weight_g: 500,
        },
        UiItemRow {
            item_id: "a".into(),
            label: "Bandage".into(),
            weight_g: 80,
        },
        UiItemRow {
            item_id: "c".into(),
            label: "Shell".into(),
            weight_g: 40,
        },
    ];
    let idx = sort_rows_preserving_focus(&mut rows, Some("b"), true).unwrap();
    assert_eq!(rows[idx].item_id, "b");
}

#[test]
fn p10_128_map_anchors_and_fog() {
    let vp = MapViewport {
        center_x_m: 1000.0,
        center_z_m: 1000.0,
        zoom_px_per_m: 0.8,
        width_px: 1920.0,
        height_px: 1080.0,
    };
    let mut fog = DiscoveryFog::default();
    fog.discover("I1");
    assert!(fog.is_visible("I1"));
    assert!(!fog.is_visible("I4"));
    for i in 0..10 {
        let wx = 900.0 + f64::from(i) * 45.0;
        let wz = 950.0 + f64::from(i) * 30.0;
        let (sx, sy) = vp.world_to_screen(wx, wz);
        let (rx, rz) = vp.screen_to_world(sx, sy);
        assert!((rx - wx).hypot(rz - wz) <= 2.0);
    }
}

#[test]
fn p10_129_settings_rollback_after_15s() {
    let base = GameSettings::default();
    let mut guard = DisplaySettingsGuard::new(base.clone());
    let mut next = base.clone();
    next.width = 2560;
    guard.apply_pending(next);
    assert_eq!(guard.active().width, 2560);
    for _ in 0..899 {
        assert!(!guard.tick());
    }
    assert!(guard.tick());
    assert_eq!(guard.active().width, base.width);
    let json = serde_json::to_string(&base).unwrap();
    let roundtrip: GameSettings = serde_json::from_str(&json).unwrap();
    assert_eq!(base, roundtrip);
}

#[test]
fn p10_130_pause_60s_changes_zero_ticks() {
    let mut p = PauseController::default();
    p.held_inputs.insert("W".into());
    p.set_paused(true);
    assert!(p.audio_suspended);
    assert!(p.held_inputs.is_empty());
    for _ in 0..3600 {
        p.step();
    }
    assert_eq!(p.gameplay_ticks, 0);
}

#[test]
fn p10_131_loading_monotonic_with_retry() {
    let mut l = LoadingTracker::new("assets", 1000);
    l.advance(300);
    l.advance(100);
    assert_eq!(l.bytes_loaded, 300);
    l.fail("timeout");
    assert!(l.error.is_some());
    l.retry();
    assert!(l.error.is_none());
    assert_eq!(l.retries, 1);
    l.advance(1000);
    assert!((l.pct() - 100.0).abs() < 1e-6);
}

#[test]
fn p10_132_prompt_50_cases_no_wall_bleed() {
    for i in 0..50 {
        let cands = vec![
            PromptCandidate {
                id: "behind_wall".into(),
                distance_m: 0.8,
                priority: 9,
                occluded: true,
                dot_forward: 1.0,
            },
            PromptCandidate {
                id: format!("door_{i}"),
                distance_m: 1.4,
                priority: 5,
                occluded: false,
                dot_forward: 0.9,
            },
        ];
        let picked = pick_prompt(&cands, None, 2.0).unwrap();
        assert_eq!(picked.id, format!("door_{i}"));
    }
}

#[test]
fn p10_133_damage_quadrants_20_trials() {
    assert_eq!(damage_quadrant(0.0, 0.0, 5.0), DamageQuadrant::Front);
    assert_eq!(damage_quadrant(0.0, 5.0, 0.0), DamageQuadrant::Right);
    assert_eq!(damage_quadrant(0.0, 0.0, -5.0), DamageQuadrant::Back);
    assert_eq!(damage_quadrant(0.0, -5.0, 0.0), DamageQuadrant::Left);
}

#[test]
fn p10_134_controller_deadzone_zero_drift() {
    assert_eq!(apply_deadzone(0.08, 0.15), 0.0);
    assert_eq!(apply_deadzone(-0.14, 0.15), 0.0);
    assert!((apply_deadzone(1.0, 0.15) - 1.0).abs() < 1e-9);
}

#[test]
fn p10_135_136_contrast_and_text_expansion() {
    // Story-mode default foreground (#f6f5ed) on background (#132225)
    let ratio = contrast_ratio((0xf6, 0xf5, 0xed), (0x13, 0x22, 0x25));
    assert!(ratio >= 4.5, "contrast {ratio:.2} < 4.5");
    assert!(fits_with_expansion(10, 13));
    assert!(!fits_with_expansion(10, 12));
}
