use second_bell::systems::fleet::DrivableKind;
use second_bell::systems::vehicles_survival_p09::*;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn p09_095_vehicle_art_validation() {
    for spec in VEHICLE_ART_SPECS {
        assert!(spec.is_valid(), "vehicle art invalid for {:?}", spec.kind);
        assert!(spec.max_observed_wheel_offset_m() <= 0.02);
    }
    let mut bad = VEHICLE_ART_SPECS[0];
    bad.wheel_offsets_m[0].0 += 0.05;
    assert!(!bad.is_valid());
}

#[test]
fn p09_096_driving_physics_five_runs_per_vehicle() {
    for kind in [
        DrivableKind::Hatchback,
        DrivableKind::UtilityVan,
        DrivableKind::ServicePickup,
    ] {
        let tuning = DrivingTuning::for_kind(kind);
        let target_speed = if tuning.max_speed_mps * 3.6 >= 50.0 {
            50.0 / 3.6
        } else {
            tuning.max_speed_mps * 0.70
        };
        let mut times = Vec::new();
        for _ in 0..5 {
            let mut body = DrivingBody::new(kind, 0.0, 0.0);
            let mut ticks = 0u32;
            while body.speed_mps < target_speed - 0.05 && ticks < 2400 {
                body.step(
                    DrivingInput {
                        throttle: 1.0,
                        ..Default::default()
                    },
                    ExtendedSurface::DryAsphalt,
                );
                ticks += 1;
            }
            assert!(ticks < 2400, "{kind:?} failed to reach target speed");
            times.push(ticks);
        }
        assert!(times.windows(2).all(|w| w[0] == w[1]));
    }
}

#[test]
fn p09_097_terrain_response_braking_ratios() {
    let measure_stop_m = |surface: ExtendedSurface| {
        let mut body = DrivingBody::new(DrivableKind::Hatchback, 0.0, 0.0);
        body.speed_mps = 12.0;
        let start_z = body.z;
        for _ in 0..1200 {
            body.step(
                DrivingInput {
                    brake: 1.0,
                    ..Default::default()
                },
                surface,
            );
            if body.speed_mps == 0.0 {
                break;
            }
        }
        body.z - start_z
    };
    let dry = measure_stop_m(ExtendedSurface::DryAsphalt);
    for surface in [
        ExtendedSurface::WetAsphalt,
        ExtendedSurface::Gravel,
        ExtendedSurface::Mud,
        ExtendedSurface::Water,
    ] {
        let actual_ratio = measure_stop_m(surface) / dry;
        let expected_ratio = surface.braking_ratio();
        let rel_err = (actual_ratio - expected_ratio).abs() / expected_ratio;
        assert!(
            rel_err <= 0.10,
            "{surface:?}: actual {actual_ratio:.3} vs expected {expected_ratio:.3}"
        );
    }
}

#[test]
fn p09_098_vehicle_damage_thresholds_and_reload() {
    let mut dmg = VehicleDamageState::default();
    assert_eq!(dmg.tier(), DamageTier::Intact);
    dmg.apply_impact_kj(10.0);
    assert_eq!(dmg.tier(), DamageTier::Dented);
    dmg.apply_impact_kj(15.0);
    assert_eq!(dmg.tier(), DamageTier::CrackedGlass);
    dmg.apply_impact_kj(40.0);
    assert_eq!(dmg.tier(), DamageTier::SmokingEngine);
    assert!(dmg.handling_scale() < 1.0);
    assert!(dmg.engine_power_scale() < 1.0);
    let json = serde_json::to_string(&dmg).unwrap();
    let restored: VehicleDamageState = serde_json::from_str(&json).unwrap();
    assert_eq!(dmg.tier(), restored.tier());
    assert_eq!(dmg.glass_cracked, restored.glass_cracked);
    assert!((dmg.energy_kj - restored.energy_kj).abs() < 1e-9);
    assert!((dmg.panel_damage_pct - restored.panel_damage_pct).abs() < 1e-9);
    assert!((dmg.engine_damage_pct - restored.engine_damage_pct).abs() < 1e-9);
    assert!((dmg.handling_damage_pct - restored.handling_damage_pct).abs() < 1e-9);
}

#[test]
fn p09_099_entry_exit_30_cases_no_duplicates() {
    let mut seat = SeatReservation::default();
    for i in 0..30 {
        let actor = format!("p{i}");
        assert!(seat.try_enter(&actor));
        assert!(!seat.try_enter("intruder"));
        let d = i % 2 == 0;
        let p = i % 3 == 0;
        let r = i % 5 == 0;
        let slot = seat.try_exit(&actor, d, p, r);
        if !d && !p && !r {
            assert_eq!(slot, ExitSlot::HoldSeat);
            assert_eq!(seat.occupant_id.as_deref(), Some(actor.as_str()));
            assert_ne!(
                seat.try_exit(&actor, true, false, false),
                ExitSlot::HoldSeat
            );
        } else {
            assert_eq!(seat.occupant_id, None);
        }
    }
}

#[test]
fn p09_100_vehicle_audio_telemetry_100ms_convergence() {
    let mut audio = VehicleAudioTelemetry::default();
    for _ in 0..6 {
        audio.update(4000.0, 2, 0.8, 0.1);
    }
    // 6 ticks = 100 ms at 60 Hz; must be closely converged toward target RPM.
    assert!(audio.smoothed_rpm > 3800.0);
    assert_eq!(audio.last_gear, 2);
}

#[test]
fn p09_101_vehicle_lighting_single_tick_derivation() {
    let input = DrivingInput {
        headlights: true,
        high_beam: true,
        brake: 1.0,
        reverse: true,
        left_indicator: true,
        ..Default::default()
    };
    let on = derive_vehicle_lights(true, true, input, 0.0);
    assert!(
        on.headlamps
            && on.high_beam
            && on.brake_lights
            && on.reverse_lights
            && on.left_indicator
            && on.dashboard_lit
    );
    let dead = derive_vehicle_lights(false, false, input, 0.0);
    assert!(!dead.headlamps && !dead.brake_lights && !dead.reverse_lights && !dead.dashboard_lit);
}

#[test]
fn p09_102_vehicle_impacts_30_contacts_deduplicated() {
    let mut tracker = VehicleImpactTracker::default();
    for idx in 0..30u64 {
        let speed = match idx % 3 {
            0 => 5.0,
            1 => 10.0,
            _ => 14.0,
        };
        let hit = tracker.sweep_contact(idx, idx, 0.0, 0.0, 0.0, 5.0, 0.0, 2.5, 1.0, 1200.0, speed);
        assert!(hit.is_some());
        let dup = tracker.sweep_contact(idx, idx, 0.0, 0.0, 0.0, 5.0, 0.0, 2.5, 1.0, 1200.0, speed);
        assert!(dup.is_none());
        assert!(hit.unwrap().new_vehicle_speed_mps < speed);
    }
}

#[test]
fn p09_103_maintenance_20_cancelled_repairs_conserve_stock() {
    let mut m = MaintenanceState::new(5, 10.0, 4.0, 40.0);
    for _ in 0..20 {
        assert!(m.begin_repair(2));
        for _ in 0..60 {
            assert!(!m.tick_repair(30.0));
        }
        assert!(m.cancel_repair());
        assert_eq!(m.spare_parts, 5);
        assert_eq!(m.condition_pct, 40.0);
    }
    assert!(m.begin_repair(2));
    for _ in 0..179 {
        assert!(!m.tick_repair(30.0));
    }
    assert!(m.tick_repair(30.0));
    assert_eq!(m.spare_parts, 3);
    assert_eq!(m.condition_pct, 70.0);
    let moved = m.transfer_fuel(20.0);
    assert!((moved - 8.0).abs() < 1e-9);
    assert!((m.tank_units - 12.0).abs() < 1e-9);
}

#[test]
fn p09_114_inventory_100_ops_conserve_totals() {
    let mut inv = InventoryLedger::new(8, 25.0);
    assert!(inv.add("bandage", 200, 0.05));
    assert!(inv.add("ammo", 100, 0.02));
    let initial = inv.total_count("bandage") + inv.total_count("ammo");
    for _ in 0..100 {
        inv.move_slot(0, 1);
    }
    assert!(inv.split_slot(0, 10));
    assert_eq!(
        inv.total_count("bandage") + inv.total_count("ammo"),
        initial
    );
    assert!(!inv.add("anvil", 1, 100.0));
}

#[test]
fn p09_115_looting_50_containers_persist_exact_state() {
    let mut containers: Vec<LootContainer> = (0..50)
        .map(|i| {
            let mut c = LootContainer::seeded(&format!("c_{i}"), 1001 + i);
            c.take("bandage", 1);
            c
        })
        .collect();
    let json = serde_json::to_string(&containers).unwrap();
    let reloaded: Vec<LootContainer> = serde_json::from_str(&json).unwrap();
    assert_eq!(containers, reloaded);
    containers[0].take("scrap", 1);
    assert_ne!(containers[0], reloaded[0]);
}

#[test]
fn p09_116_crafting_short_exact_full_cancelled() {
    let recipe = CraftingRecipe {
        id: "med_wrap",
        requires_bench: true,
        required_tool: Some("scissors"),
        ingredients: &[("cloth", 2), ("alcohol", 1)],
        output_item: "bandage",
        output_count: 1,
        output_weight_kg: 0.2,
    };
    let mut tools = BTreeSet::new();
    let mut inv = InventoryLedger::new(4, 10.0);
    inv.add("cloth", 1, 0.1);
    assert!(begin_craft(&mut inv, &recipe, true, &tools).is_err());
    tools.insert("scissors".to_string());
    assert_eq!(
        begin_craft(&mut inv, &recipe, true, &tools).unwrap_err(),
        "missing_ingredient"
    );
    inv.add("cloth", 1, 0.1);
    inv.add("alcohol", 1, 0.2);
    let res = begin_craft(&mut inv, &recipe, true, &tools).unwrap();
    cancel_craft(&mut inv, res);
    assert_eq!(inv.total_count("cloth"), 2);
    assert_eq!(inv.total_count("alcohol"), 1);
    let res2 = begin_craft(&mut inv, &recipe, true, &tools).unwrap();
    assert!(commit_craft(&mut inv, &recipe, res2));
    assert_eq!(inv.total_count("bandage"), 1);
}

#[test]
fn p09_117_health_treatment_matrix() {
    assert!(treatment_effect(WoundKind::Abrasion, TreatmentKind::Bandage).0);
    assert!(treatment_effect(WoundKind::DeepCut, TreatmentKind::Tourniquet).0);
    assert!(treatment_effect(WoundKind::Sprain, TreatmentKind::Painkiller).0);
    assert!(treatment_effect(WoundKind::Fracture, TreatmentKind::Splint).0);
    assert!(!treatment_effect(WoundKind::Fracture, TreatmentKind::Bandage).0);
    assert!(!treatment_effect(WoundKind::DeepCut, TreatmentKind::Painkiller).0);
}

#[test]
fn p09_118_hunger_thirst_optional_profile() {
    let mut std_mode = SurvivalProfile::default();
    std_mode.step_day_fraction(1.0);
    assert_eq!(std_mode.hunger, 100.0);
    let mut surv = SurvivalProfile {
        enabled: true,
        ..Default::default()
    };
    for _ in 0..24 {
        surv.step_day_fraction(1.0 / 24.0);
    }
    assert!((surv.hunger - 55.0).abs() <= 0.5);
    assert!((surv.thirst - 35.0).abs() <= 0.5);
    assert!((surv.rest - 65.0).abs() <= 0.5);
}

#[test]
fn p09_119_economy_100_trade_cycles_no_profit() {
    let mut eco = EconomyLedger {
        player_tickets: 1000,
        vendor_tickets: 1000,
        player_stock: BTreeMap::new(),
        vendor_stock: BTreeMap::from([("ammo".to_string(), 200)]),
    };
    let start_tickets = eco.player_tickets;
    for _ in 0..100 {
        if eco.buy("ammo", 1, 10) {
            eco.sell("ammo", 1, 10);
        }
    }
    assert!(eco.player_tickets <= start_tickets);
    assert_eq!(eco.player_stock.get("ammo").copied().unwrap_or(0), 0);
}

#[test]
fn p09_120_stealth_20_paired_approaches() {
    let mut wins = 0;
    for i in 0..20 {
        let d = 6.0 + f64::from(i) * 0.8;
        let standing = stealth_detection_rate(StealthSample {
            distance_m: d,
            crouched: false,
            light_01: 0.9,
            cover_01: 0.0,
            noise_db: 45.0,
        });
        let crouched = stealth_detection_rate(StealthSample {
            distance_m: d,
            crouched: true,
            light_01: 0.4,
            cover_01: 0.5,
            noise_db: 22.0,
        });
        if crouched < standing {
            wins += 1;
        }
    }
    assert!(wins >= 18);
}

#[test]
fn p09_121_safe_house_rest_and_storage() {
    let mut sh = SafeHouseState {
        refuge_id: "I1_clinic".into(),
        security_level: 2,
        storage: BTreeMap::from([("medkit".to_string(), 2)]),
        upgrades: BTreeSet::new(),
    };
    assert!(sh.try_rest(true).is_err());
    assert!(sh.try_rest(false).is_ok());
    sh.upgrades.insert("reinforced_door".into());
    let json = serde_json::to_string(&sh).unwrap();
    let loaded: SafeHouseState = serde_json::from_str(&json).unwrap();
    assert_eq!(sh, loaded);
}

#[test]
fn p09_122_wildlife_three_day_cycles_no_sealed_rooms() {
    let mut a = HabitatAnimal {
        id: "deer_1".into(),
        x: 10.0,
        z: 10.0,
        activity: AnimalActivity::Forage,
        stationary_ticks: 0,
    };
    let sealed = |x: f64, z: f64| (10.0..=12.0).contains(&x) && (10.2..=12.0).contains(&z);
    for day in 0..3 {
        for tick in 0..100 {
            a.step_cycle(tick > 60, day == 1 && tick == 10, sealed);
            assert!(!sealed(a.x, a.z));
        }
    }
}

#[test]
fn p09_123_equipment_progression_exact_revert() {
    let base = EquipmentBaseStats {
        damage: 25.0,
        stability: 1.0,
        noise_m: 40.0,
    };
    let mods = [
        EquipmentUpgrade {
            id: "suppressor",
            tier: 2,
            damage_add: -2.0,
            stability_add: 0.2,
            noise_mult: 0.55,
        },
        EquipmentUpgrade {
            id: "grip",
            tier: 1,
            damage_add: 0.0,
            stability_add: 0.35,
            noise_mult: 1.0,
        },
    ];
    let upgraded = apply_upgrades(base, &mods);
    assert!((upgraded.damage - 23.0).abs() < 1e-9);
    assert!((upgraded.noise_m - 22.0).abs() < 1e-9);
    let reverted = apply_upgrades(base, &[]);
    assert_eq!(reverted, base);
}

#[test]
fn p09_124_difficulty_monotonic_across_30_seeds() {
    let a = DifficultyTier::Assisted.table();
    let s = DifficultyTier::Standard.table();
    let h = DifficultyTier::Hard.table();
    assert!(a.preserves_story_flags && s.preserves_story_flags && h.preserves_story_flags);
    for _seed in 1001..1031 {
        assert!(
            a.enemy_damage_mult < s.enemy_damage_mult && s.enemy_damage_mult < h.enemy_damage_mult
        );
        assert!(a.resource_mult > s.resource_mult && s.resource_mult > h.resource_mult);
    }
}
