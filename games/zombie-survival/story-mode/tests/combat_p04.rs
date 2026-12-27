//! Comprehensive Phase 04 — Weapons and combat tests (`043`–`057`).

use second_bell::gear::{ads_raise_ticks_for, ads_zoom_for, swap_ticks_for};
use second_bell::systems::combat_p04::{
    ADS_FOV_DEG, AttachmentDef, AttachmentLoadout, AttachmentSlot, BlastResolver, CoverType,
    HIP_FOV_DEG, HandlingController, HandlingState, HitZone, ImpactEffectDeduplicator, MeleeArc,
    MeleePhase, MeleeSwingTracker, MuzzleEffectEmitter, PLATE_ABSORB_FRACTION,
    RESONANCE_REGEN_DELAY_TICKS, RESONANCE_REGEN_INTERVAL_TICKS, RecoilState, ReloadMarker,
    ReloadState, ResonanceLedger, SocketKind, SurfaceMaterial, TargetPose, Vec3, WeaponArtSpec,
    WeaponSwitcher, apply_damage, ballistic_position, blend_ads, classify_hit_zone,
    classify_hit_zone_for_pose, compute_blast_damage, emit_muzzle_effect, fit_story_fitting,
    lookup_impact_response, lookup_impact_response_tag, resolve_surface_penetration,
    reticle_impact_error_px_ballistic, strip_story_fittings, sweep_ballistic_to_distance,
    sweep_ballistic_to_plane_z, validate_named_weapon_sockets, validate_weapon_art,
};
use second_bell::weapons::{REQUIRED_WEAPON_SOCKETS, WeaponInstance};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn p04_043_weapon_art_requires_all_six_sockets_and_2mm_tolerance() {
    let mut expected = BTreeMap::new();
    let mut exported = BTreeMap::new();
    for s in SocketKind::ALL {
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

    // Rejects empty expected_sockets map (previously passed silently!)
    let empty = WeaponArtSpec {
        weapon_id: "AR30".to_string(),
        materials_complete: true,
        expected_sockets: BTreeMap::new(),
        exported_sockets: BTreeMap::new(),
    };
    assert!(validate_weapon_art(&empty).is_err());

    // Rejects > 2 mm error and NaN coordinates
    let mut bad = spec.clone();
    bad.exported_sockets
        .insert(SocketKind::Muzzle, Vec3::new(0.005, 0.1, 0.5));
    assert!(validate_weapon_art(&bad).is_err());

    let mut nan_spec = spec.clone();
    nan_spec
        .exported_sockets
        .insert(SocketKind::Sight, Vec3::new(f64::NAN, 0.1, 0.5));
    assert!(validate_weapon_art(&nan_spec).is_err());

    // Blender socket name bridge
    assert!(validate_named_weapon_sockets("ar30", &REQUIRED_WEAPON_SOCKETS).is_ok());
    assert!(validate_named_weapon_sockets("ar30", &["Muzzle"]).is_err());
}

#[test]
fn p04_044_handling_gates_fire_obstruction_and_no_holster_snap() {
    let mut h = HandlingController::new(0.2);
    assert!(h.can_fire());

    // Holstered -> Ready routes through Raising and cannot fire immediately.
    h.request_state(HandlingState::Holstered);
    for _ in 0..10 {
        h.tick();
    }
    assert!(!h.can_fire());
    h.request_state(HandlingState::Ready);
    assert_eq!(h.state, HandlingState::Raising);
    assert!(!h.can_fire());
    for _ in 0..10 {
        h.tick();
    }
    assert_eq!(h.state, HandlingState::Ready);
    assert!(h.can_fire());

    // Obstruction hysteresis
    h.update_obstruction(0.3);
    assert_eq!(h.state, HandlingState::Obstructed);
    assert!(!h.can_fire());
    h.update_obstruction(0.8);
    assert_eq!(h.state, HandlingState::Raising);

    // 30 rapid transitions never allow firing outside Ready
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
fn p04_045_aiming_ballistic_zero_and_tuning_fov() {
    let err_px = reticle_impact_error_px_ballistic(
        0.06,
        50.0,
        800.0,
        50.0,
        ADS_FOV_DEG.to_radians(),
        1080.0,
    );
    assert!(err_px.abs() <= 2.0, "reticle error {err_px} px > 2 px");
    // A 50 m zero with 6 cm height-over-bore shoots slightly high at 100 m
    // and drops clearly below the line of sight past the ~157 m far zero (e.g. 300 m).
    let mid_err_px = reticle_impact_error_px_ballistic(
        0.06,
        50.0,
        800.0,
        100.0,
        ADS_FOV_DEG.to_radians(),
        1080.0,
    );
    let far_err_px = reticle_impact_error_px_ballistic(
        0.06,
        50.0,
        800.0,
        300.0,
        ADS_FOV_DEG.to_radians(),
        1080.0,
    );
    assert!(
        mid_err_px > 0.0,
        "100 m should impact slightly high on 50 m zero"
    );
    assert!(
        far_err_px < 0.0,
        "300 m should impact low past the ~157 m far zero"
    );

    let mid_fov = blend_ads(HIP_FOV_DEG, ADS_FOV_DEG, 0.5);
    assert!((mid_fov - 61.0).abs() < 1e-9);
}

#[test]
fn p04_046_recoil_separation_burst_climb_and_seed_determinism() {
    let ar30 = WeaponInstance::loaded("ar30").expect("ar30 exists");
    let mut r1 = RecoilState::new(0.25, 0.15);
    let mut r2 = RecoilState::new(0.25, 0.15);
    let mut kicks = Vec::new();
    for shot in 1..=6 {
        let climb = f64::from(ar30.vertical_climb_factor(shot));
        r1.apply_seeded_shot(0.04, 0.02, 11, climb);
        r2.apply_seeded_shot(0.04, 0.02, 11, climb);
        kicks.push(r1.weapon_kick_rad);
    }
    assert_eq!(r1, r2, "same seed must yield identical recoil");
    assert!(r1.weapon_kick_rad > r1.camera_impulse_rad);
    assert!(kicks[5] > kicks[0], "burst must climb");
    for _ in 0..60 {
        r1.tick();
    }
    assert!(r1.weapon_kick_rad < 0.001 && r1.camera_impulse_rad < 0.001);
    assert_eq!(r1.consecutive_shots, 0);
}

#[test]
fn p04_047_reload_conserves_rounds_and_restores_mag_on_early_interrupt() {
    for interrupt_stage in 0..4 {
        let mut rs = ReloadState::new(10, 30, 90);
        let total = rs.total_rounds();
        assert!(rs.begin_reload());
        if interrupt_stage >= 1 {
            rs.commit_mag_remove();
            rs.commit_mag_remove(); // idempotent replay
        }
        if interrupt_stage >= 2 {
            rs.commit_mag_insert();
            rs.commit_mag_insert(); // idempotent replay
        }
        if interrupt_stage >= 3 {
            rs.commit_chamber();
            assert_eq!(rs.marker, ReloadMarker::Idle);
            assert_eq!(rs.mag_rounds, 30);
            assert_eq!(rs.reserve_rounds, 70);
        } else {
            rs.interrupt();
            if interrupt_stage == 1 {
                // Critical fix check: interrupting BEFORE seat must restore the 10 rounds to mag!
                assert_eq!(rs.mag_rounds, 10, "early cancel must not empty magazine");
                assert_eq!(rs.reserve_rounds, 90);
            } else if interrupt_stage == 2 {
                // Interrupting AFTER seat keeps committed 30 rounds cleanly.
                assert_eq!(rs.mag_rounds, 30);
                assert_eq!(rs.reserve_rounds, 70);
            }
        }
        assert_eq!(rs.total_rounds(), total, "stage {interrupt_stage}");
    }

    // Zero-capacity magazine rejected cleanly
    let mut zero_cap = ReloadState::new(0, 0, 50);
    assert!(!zero_cap.begin_reload());
}

#[test]
fn p04_048_ballistics_3d_within_5cm_and_penetration_ricochet() {
    let origin = Vec3::new(1.0, 1.5, 2.0);
    let vel_z = Vec3::new(0.0, 0.0, 800.0);
    let vel_diag = Vec3::new(565.685424949238, 12.0, 565.685424949238);
    let vel_neg = Vec3::new(-800.0, 0.0, 0.0);

    for dist in [10.0, 25.0, 50.0] {
        let hit_z = sweep_ballistic_to_plane_z(origin, vel_z, origin.z + dist, 4).expect("hits +Z");
        let ana_z = ballistic_position(origin, vel_z, dist / vel_z.z);
        assert!(hit_z.distance(ana_z) <= 0.05);

        let hit_d = sweep_ballistic_to_distance(origin, vel_diag, dist, 4).expect("hits diag");
        let horiz = (vel_diag.x * vel_diag.x + vel_diag.z * vel_diag.z).sqrt();
        let ana_d = ballistic_position(origin, vel_diag, dist / horiz);
        assert!(hit_d.distance(ana_d) <= 0.05);

        let hit_n = sweep_ballistic_to_distance(origin, vel_neg, dist, 4).expect("hits -X");
        let ana_n = ballistic_position(origin, vel_neg, dist / 800.0);
        assert!(hit_n.distance(ana_n) <= 0.05);
    }

    let glass = resolve_surface_penetration(SurfaceMaterial::Glass, 0.02, 0.0, 0.5);
    assert!(glass.penetrated && !glass.ricocheted);
    let ric = resolve_surface_penetration(SurfaceMaterial::Steel, 0.05, 80.0, 0.5);
    assert!(!ric.penetrated && ric.ricocheted);
    let wall = resolve_surface_penetration(SurfaceMaterial::Concrete, 1.0, 0.0, 0.5);
    assert!(!wall.penetrated && !wall.ricocheted);
}

#[test]
fn p04_049_muzzle_effects_100_shots_dry_fire_and_dedup() {
    assert!(emit_muzzle_effect(None).is_none());
    let mut emitter = MuzzleEffectEmitter::default();
    let muzzle = Vec3::new(0.1, 1.4, 0.8);
    let eject = Vec3::new(0.15, 1.42, 0.3);
    for id in 1..=100 {
        assert!(emitter.emit(None, muzzle, eject).is_none());
        let ev = emitter
            .emit(Some(id), muzzle, eject)
            .expect("unique shot emits");
        assert_eq!(ev.shot_id, id);
        assert_eq!(ev.muzzle_pos, muzzle);
        assert!(ev.flash && ev.smoke && ev.light && ev.casing);
        assert!(
            emitter.emit(Some(id), muzzle, eject).is_none(),
            "duplicate shot rejected"
        );
    }
}

#[test]
fn p04_050_impact_surface_lookup_tags_and_dedup() {
    let mut dedup = ImpactEffectDeduplicator::default();
    for (i, tag) in [
        "steel", "metal", "timber", "wood", "glass", "concrete", "soil", "mud", "flesh", "unknown",
    ]
    .into_iter()
    .enumerate()
    {
        let resp = lookup_impact_response_tag(tag);
        assert!(!resp.debris.is_empty() && !resp.sound.is_empty() && !resp.scar.is_empty());
        if tag == "unknown" {
            assert_eq!(resp.material, SurfaceMaterial::Concrete);
        }
        assert!(dedup.emit_once(i as u64, resp.material).is_some());
        assert!(dedup.emit_once(i as u64, resp.material).is_none());
    }
    assert_eq!(
        lookup_impact_response(SurfaceMaterial::Glass).debris,
        "shards"
    );
}

#[test]
fn p04_051_melee_50_swings_geometric_arc_and_wall_occlusion() {
    let mut swing = MeleeSwingTracker::default();
    for i in 0..50 {
        swing.begin_swing();
        assert_eq!(swing.phase, MeleePhase::Active);
        let arc = MeleeArc {
            origin: Vec3::new(0.0, 0.0, 0.0),
            facing_yaw_rad: 0.0,
            arc_half_rad: 0.8,
            reach_m: 2.4,
        };
        // Occluded blocked
        assert!(!swing.try_sweep_hit("w1", arc, Vec3::new(0.0, 0.0, 1.5), true));
        // Behind player blocked
        assert!(!swing.try_sweep_hit("w2", arc, Vec3::new(0.0, 0.0, -1.5), false));
        // Out of reach blocked
        assert!(!swing.try_sweep_hit("w3", arc, Vec3::new(0.0, 0.0, 4.0), false));
        // Valid front hit registered exactly once
        let vid = format!("walker_{i}");
        assert!(swing.try_sweep_hit(&vid, arc, Vec3::new(0.2, 0.0, 1.5), false));
        assert!(!swing.try_sweep_hit(&vid, arc, Vec3::new(0.2, 0.0, 1.5), false));
    }
}

#[test]
fn p04_052_hit_detection_100_pose_aware_samples() {
    let mut hits = 0;
    for i in 0..100 {
        match i % 4 {
            0 => hits += usize::from(classify_hit_zone(0.05, 1.65) == HitZone::Head),
            1 => hits += usize::from(classify_hit_zone(0.10, 1.20) == HitZone::Torso),
            2 => hits += usize::from(classify_hit_zone(0.10, 0.40) == HitZone::Limb),
            _ => hits += usize::from(classify_hit_zone(0.60, 1.20) == HitZone::Miss),
        }
    }
    assert!(hits >= 98);
    assert_eq!(
        classify_hit_zone_for_pose(0.05, 1.65, TargetPose::Crouched),
        HitZone::Miss
    );
    assert_eq!(
        classify_hit_zone_for_pose(0.05, 1.15, TargetPose::Crouched),
        HitZone::Head
    );
    assert_eq!(classify_hit_zone(f64::NAN, 1.2), HitZone::Miss);
}

#[test]
fn p04_053_damage_matrix_and_nan_safety() {
    let head = apply_damage(40.0, HitZone::Head, 0.0, PLATE_ABSORB_FRACTION, 100.0, true);
    assert_eq!(head.health_damage_applied, 80.0);
    assert_eq!(head.health_remaining, 20.0);
    assert!((head.bleed_added - 8.0).abs() < 1e-9);

    let armored = apply_damage(
        40.0,
        HitZone::Torso,
        100.0,
        PLATE_ABSORB_FRACTION,
        100.0,
        true,
    );
    assert_eq!(armored.armor_damage_applied, 30.0);
    assert_eq!(armored.health_damage_applied, 10.0);

    let depleted = apply_damage(
        40.0,
        HitZone::Torso,
        10.0,
        PLATE_ABSORB_FRACTION,
        100.0,
        false,
    );
    assert_eq!(depleted.armor_damage_applied, 10.0);
    assert_eq!(depleted.health_damage_applied, 30.0);
    assert_eq!(depleted.bleed_added, 0.0);

    let lethal = apply_damage(
        120.0,
        HitZone::Torso,
        0.0,
        PLATE_ABSORB_FRACTION,
        50.0,
        false,
    );
    assert!(lethal.incapacitated && lethal.health_remaining == 0.0);

    let miss = apply_damage(
        100.0,
        HitZone::Miss,
        10.0,
        PLATE_ABSORB_FRACTION,
        100.0,
        true,
    );
    assert_eq!(miss.health_remaining, 100.0);
    assert_eq!(miss.armor_remaining, 10.0);

    let nan = apply_damage(f64::NAN, HitZone::Torso, f64::NAN, f64::NAN, 50.0, true);
    assert_eq!(nan.health_remaining, 50.0);
}

#[test]
fn p04_054_attachments_and_story_fitting_bridge() {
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

    // Real gear::FittingId bridge on AR-30 and P15 (P15 lacks sight socket).
    let mut ar30 = WeaponInstance::loaded("ar30").expect("ar30");
    assert!(fit_story_fitting(&mut ar30, "IC40").is_ok()); // LowOptic
    assert!(ads_zoom_for(&ar30) > 1.0);
    assert!(ads_raise_ticks_for(&ar30, 12) > 12);
    assert!(fit_story_fitting(&mut ar30, "IC43").is_ok()); // Sling
    assert!(swap_ticks_for(&ar30, 18) < 18);
    assert!(fit_story_fitting(&mut ar30, "IC44").is_err()); // Second handling rejected
    strip_story_fittings(&mut ar30);
    assert_eq!(ads_zoom_for(&ar30), 1.0);
    assert_eq!(ads_raise_ticks_for(&ar30, 12), 12);
    assert_eq!(swap_ticks_for(&ar30, 18), 18);

    let mut p15 = WeaponInstance::loaded("p15").expect("p15");
    assert!(fit_story_fitting(&mut p15, "IC40").is_err());
}

#[test]
fn p04_055_switching_100_swaps_and_cancel_pending() {
    let mut sw = WeaponSwitcher::new("AR30", ["P15".to_string(), "AR30".to_string()]);
    // Cancel pending swap back to active weapon
    assert!(sw.request_swap("P15", 10));
    sw.tick();
    assert!(
        sw.request_swap("AR30", 10),
        "requesting active cancels pending swap"
    );
    assert!(sw.pending_weapon.is_none());
    for _ in 0..12 {
        sw.tick();
    }
    assert_eq!(sw.active_weapon, "AR30");

    // 100 rapid swaps strictly conserve inventory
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
fn p04_056_explosives_10_radii_3_covers_and_dedup() {
    for i in 0..10 {
        let d = i as f64;
        let open = compute_blast_damage(100.0, 10.0, d, CoverType::None);
        let soft = compute_blast_damage(100.0, 10.0, d, CoverType::SoftCover);
        let hard = compute_blast_damage(100.0, 10.0, d, CoverType::HardCover);
        assert!((open - (100.0 - d * 10.0)).abs() < 1e-9);
        assert!((soft - open * 0.4).abs() < 1e-9);
        assert_eq!(hard, 0.0);
    }
    let mut resolver = BlastResolver::default();
    let first = resolver
        .apply_once("w1", 100.0, 10.0, 5.0, CoverType::None, true)
        .expect("first hits");
    assert!(first.ignited && first.fragment_damage > 0.0);
    assert!(
        resolver
            .apply_once("w1", 100.0, 10.0, 5.0, CoverType::None, true)
            .is_none()
    );
    let hard = resolver
        .apply_once("w2", 100.0, 10.0, 5.0, CoverType::HardCover, true)
        .expect("hard cover evaluated");
    assert!(!hard.ignited && hard.damage == 0.0 && hard.fragment_damage == 0.0);
}

#[test]
fn p04_057_resonance_five_knocks_guards_and_210_tick_regen() {
    let mut ledger = ResonanceLedger::default();
    // Zero-cost rejected
    assert!(ledger.spend(999, 0).is_err());
    // Locked rejected
    ledger.unlocked = false;
    assert!(ledger.spend_knock(998).is_err());
    ledger.unlocked = true;

    for id in 1..=5 {
        assert!(ledger.spend_knock(id).is_ok());
    }
    assert_eq!(ledger.charge, 0);
    assert!(ledger.spend_knock(6).is_err());
    assert!(ledger.spend_knock(1).is_err());

    // Tuning.csv: first +1 charge arrives at commit + 180 + 30 = 210 ticks.
    for _ in 0..(RESONANCE_REGEN_DELAY_TICKS + RESONANCE_REGEN_INTERVAL_TICKS - 1) {
        ledger.tick();
        assert_eq!(ledger.charge, 0);
    }
    ledger.tick();
    assert_eq!(ledger.charge, 1);
}
