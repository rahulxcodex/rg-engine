//! Phase 04 — Weapons and combat tests (`043`–`057`).

use second_bell::systems::combat_p04::{
    AttachmentDef, AttachmentLoadout, AttachmentSlot, CoverType, HandlingController, HandlingState,
    HitZone, MeleeSwingTracker, RecoilState, ReloadMarker, ReloadState, ResonanceLedger,
    SocketKind, SurfaceMaterial, Vec3, WeaponArtSpec, WeaponSwitcher, apply_damage,
    ballistic_position, blend_ads, classify_hit_zone, compute_blast_damage, emit_muzzle_effect,
    lookup_impact_response, reticle_impact_error_px, sweep_ballistic_to_plane_z,
    validate_weapon_art,
};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn p04_043_weapon_art_socket_validation() {
    let mut expected = BTreeMap::new();
    let mut exported = BTreeMap::new();
    for s in [
        SocketKind::Muzzle,
        SocketKind::Ejection,
        SocketKind::Sight,
        SocketKind::GripPrimary,
        SocketKind::GripOffhand,
        SocketKind::Magazine,
    ] {
        expected.insert(s, Vec3::new(0.0, 0.1, 0.5));
        exported.insert(s, Vec3::new(0.001, 0.1, 0.5)); // 1 mm <= 2 mm
    }
    let spec = WeaponArtSpec {
        weapon_id: "AR30".to_string(),
        materials_complete: true,
        expected_sockets: expected,
        exported_sockets: exported,
    };
    let err = validate_weapon_art(&spec).expect("valid sockets");
    assert!(err <= 0.002);

    let mut bad = spec.clone();
    bad.exported_sockets
        .insert(SocketKind::Muzzle, Vec3::new(0.005, 0.1, 0.5));
    assert!(validate_weapon_art(&bad).is_err());
}

#[test]
fn p04_044_handling_gates_fire_and_blends() {
    let mut h = HandlingController::new(0.2);
    assert!(h.can_fire());
    for i in 0..30 {
        h.request_state(if i % 2 == 0 {
            HandlingState::Sprinting
        } else {
            HandlingState::Ready
        });
        let b = h.tick();
        assert!((0.0..=1.0).contains(&b));
        if h.state != HandlingState::Ready {
            assert!(!h.can_fire());
        }
    }
}

#[test]
fn p04_045_aiming_zero_reticle_alignment() {
    let err_px = reticle_impact_error_px(0.06, 50.0, 50.0, 60.0_f64.to_radians(), 1080.0);
    assert!(err_px.abs() <= 2.0, "reticle error {err_px} px > 2 px");
    let mid_fov = blend_ads(75.0, 45.0, 0.5);
    assert!((mid_fov - 60.0).abs() < 1e-9);
}

#[test]
fn p04_046_recoil_separation_and_recovery() {
    let mut r = RecoilState::new(0.25, 0.15);
    r.apply_shot(0.04, 0.02);
    let peak_w = r.weapon_kick_rad;
    let peak_c = r.camera_impulse_rad;
    assert!(peak_w > peak_c);
    for _ in 0..60 {
        r.tick();
    }
    assert!(r.weapon_kick_rad < 0.001);
    assert!(r.camera_impulse_rad < 0.001);
}

#[test]
fn p04_047_reload_conserves_rounds_on_interrupt() {
    for interrupt_stage in 0..4 {
        let mut rs = ReloadState::new(10, 30, 90);
        let total = rs.total_rounds();
        assert!(rs.begin_reload());
        if interrupt_stage >= 1 {
            rs.commit_mag_remove();
            // idempotent replay
            rs.commit_mag_remove();
        }
        if interrupt_stage >= 2 {
            rs.commit_mag_insert();
            rs.commit_mag_insert();
        }
        if interrupt_stage >= 3 {
            rs.commit_chamber();
            assert_eq!(rs.marker, ReloadMarker::Idle);
        } else {
            rs.interrupt();
        }
        assert_eq!(rs.total_rounds(), total, "stage {interrupt_stage}");
    }
}

#[test]
fn p04_048_ballistics_within_5cm() {
    let origin = Vec3::new(0.0, 1.5, 0.0);
    let vel = Vec3::new(0.0, 0.0, 800.0);
    for dist in [10.0, 25.0, 50.0] {
        let hit = sweep_ballistic_to_plane_z(origin, vel, dist, 4).expect("hits plane");
        let analytic = ballistic_position(origin, vel, dist / vel.z);
        assert!(hit.distance(analytic) <= 0.05);
    }
}

#[test]
fn p04_049_muzzle_effects_bound_to_committed_shot() {
    assert!(emit_muzzle_effect(None).is_none());
    let ev = emit_muzzle_effect(Some(42)).expect("committed shot emits effect");
    assert_eq!(ev.shot_id, 42);
    assert!(ev.flash && ev.smoke && ev.light && ev.casing);
}

#[test]
fn p04_050_impact_surface_lookup() {
    let mats = [
        SurfaceMaterial::Steel,
        SurfaceMaterial::Timber,
        SurfaceMaterial::Glass,
        SurfaceMaterial::Concrete,
        SurfaceMaterial::Soil,
        SurfaceMaterial::Flesh,
    ];
    for m in mats {
        let resp = lookup_impact_response(m);
        assert_eq!(resp.material, m);
        assert!(!resp.debris.is_empty());
        assert!(!resp.sound.is_empty());
        assert!(!resp.scar.is_empty());
    }
}

#[test]
fn p04_051_melee_unique_victim_and_wall_occlusion() {
    let mut swing = MeleeSwingTracker::default();
    swing.begin_swing();
    assert!(!swing.try_register_hit("walker_1", true));
    assert!(swing.try_register_hit("walker_1", false));
    assert!(!swing.try_register_hit("walker_1", false));
    swing.begin_swing();
    assert!(swing.try_register_hit("walker_1", false));
}

#[test]
fn p04_052_hit_detection_zones() {
    assert_eq!(classify_hit_zone(0.05, 1.65), HitZone::Head);
    assert_eq!(classify_hit_zone(0.10, 1.20), HitZone::Torso);
    assert_eq!(classify_hit_zone(0.10, 0.40), HitZone::Limb);
    assert_eq!(classify_hit_zone(0.60, 1.20), HitZone::Miss);
}

#[test]
fn p04_053_damage_order() {
    let out = apply_damage(40.0, HitZone::Torso, 20.0, 0.5, 100.0, true);
    assert_eq!(out.armor_damage_applied, 20.0);
    assert_eq!(out.armor_remaining, 0.0);
    assert_eq!(out.health_damage_applied, 20.0);
    assert_eq!(out.health_remaining, 80.0);
    assert!(!out.incapacitated);
}

#[test]
fn p04_054_attachments_rebuild_from_base() {
    let mut compat = BTreeSet::new();
    compat.insert("AR30".to_string());
    let att = AttachmentDef {
        id: "optic_red_dot".to_string(),
        slot: AttachmentSlot::Optic,
        compatible_weapons: compat,
        recoil_delta: -0.2,
        weight_delta_kg: 0.3,
    };
    let mut loadout = AttachmentLoadout::new("AR30", 1.0, 3.2);
    loadout.equip(att).expect("compatible");
    let with_att = loadout.derived_stats();
    assert!((with_att.recoil - 0.8).abs() < 1e-9);
    loadout.remove(AttachmentSlot::Optic);
    let restored = loadout.derived_stats();
    assert!((restored.recoil - 1.0).abs() < 1e-9);
    assert!((restored.weight_kg - 3.2).abs() < 1e-9);
}

#[test]
fn p04_055_switching_conserves_inventory() {
    let mut sw = WeaponSwitcher::new("AR30", ["P15".to_string(), "AR30".to_string()]);
    for i in 0..100 {
        let target = if i % 2 == 0 { "P15" } else { "AR30" };
        let _ = sw.request_swap(target, 2);
        sw.tick();
        sw.tick();
        assert_eq!(sw.inventory.len(), 2);
        assert!(sw.inventory.contains(&sw.active_weapon));
    }
}

#[test]
fn p04_056_explosives_falloff_and_cover() {
    let open = compute_blast_damage(100.0, 10.0, 5.0, CoverType::None);
    let soft = compute_blast_damage(100.0, 10.0, 5.0, CoverType::SoftCover);
    let hard = compute_blast_damage(100.0, 10.0, 5.0, CoverType::HardCover);
    assert!((open - 50.0).abs() < 1e-9);
    assert!((soft - 20.0).abs() < 1e-9);
    assert_eq!(hard, 0.0);
}

#[test]
fn p04_057_resonance_five_knocks_exhaust_sixth_rejected() {
    let mut ledger = ResonanceLedger::default();
    for id in 1..=5 {
        assert!(ledger.spend_knock(id).is_ok());
    }
    assert_eq!(ledger.charge, 0);
    assert!(ledger.spend_knock(6).is_err());
    assert!(ledger.spend_knock(1).is_err());
}
