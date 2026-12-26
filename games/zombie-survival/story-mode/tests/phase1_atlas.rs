use second_bell::atlas::*;
use second_bell::gear::*;
use second_bell::weapons::*;

#[test]
fn twelve_ranged_weapons_and_exact_stats() {
    assert_eq!(WEAPONS.len(), 12);
    assert_eq!(REQUIRED_WEAPON_SOCKETS.len(), 6);

    // All 7 existing G02 weapons
    let ar = find_weapon("ar30").unwrap();
    assert_eq!(
        (
            ar.damage,
            ar.pellets,
            ar.mag_capacity,
            ar.cycle_ticks,
            ar.reload_ticks
        ),
        (35, 1, 30, 6, 87)
    );
    assert_eq!(
        (ar.useful_range_m, ar.noise_m, ar.mass_kg),
        (45.0, 95.0, 3.3)
    );
    assert_eq!(
        (ar.workshop_mark, ar.source_key),
        ("Switchback", "ART02_AR30_Rifle")
    );

    let s8 = find_weapon("s8_breacher").unwrap();
    assert_eq!(
        (
            s8.damage,
            s8.pellets,
            s8.mag_capacity,
            s8.cycle_ticks,
            s8.reload_ticks
        ),
        (20, 9, 8, 44, 114)
    );
    assert_eq!(
        (s8.useful_range_m, s8.noise_m, s8.mass_kg),
        (12.0, 115.0, 3.7)
    );
    assert_eq!(
        (s8.workshop_mark, s8.source_key),
        ("Door Eight", "ART03_S8_Breacher")
    );

    let p15 = find_weapon("p15").unwrap();
    assert_eq!(
        (
            p15.damage,
            p15.mag_capacity,
            p15.cycle_ticks,
            p15.reload_ticks
        ),
        (28, 15, 13, 65)
    );
    assert_eq!(
        (p15.useful_range_m, p15.noise_m, p15.mass_kg),
        (24.0, 55.0, 0.9)
    );
    assert_eq!(p15.ammo_pool, AmmoPool::UnlimitedP15);
    assert!(!p15.occupies_long_slot);

    let sr = find_weapon("service_rifle").unwrap();
    assert_eq!(
        (sr.damage, sr.mag_capacity, sr.cycle_ticks, sr.reload_ticks),
        (92, 5, 56, 108)
    );
    assert_eq!(
        (sr.useful_range_m, sr.noise_m, sr.mass_kg),
        (85.0, 120.0, 4.1)
    );
    assert_eq!(
        (sr.workshop_mark, sr.source_key),
        ("Milepost", "ART17_Service_Rifle")
    );

    let cc = find_weapon("coil_carbine").unwrap();
    assert_eq!(
        (cc.damage, cc.mag_capacity, cc.cycle_ticks, cc.reload_ticks),
        (27, 24, 5, 96)
    );
    assert_eq!(
        (cc.useful_range_m, cc.noise_m, cc.mass_kg),
        (30.0, 70.0, 2.8)
    );
    assert_eq!(
        cc.fire_pattern,
        FirePattern::Burst {
            count: 3,
            pause_ticks: 16
        }
    );
    assert_eq!(
        (cc.workshop_mark, cc.source_key),
        ("Bobbin", "ART17_Coil_Carbine")
    );

    let bow = find_weapon("rescue_bow").unwrap();
    assert_eq!(
        (
            bow.damage,
            bow.mag_capacity,
            bow.cycle_ticks,
            bow.reload_ticks
        ),
        (78, 1, 45, 48)
    );
    assert_eq!(
        (bow.useful_range_m, bow.noise_m, bow.mass_kg),
        (35.0, 9.0, 1.8)
    );
    assert_eq!(bow.ammo_pool, AmmoPool::Bolts);
    assert_eq!(
        (bow.workshop_mark, bow.source_key),
        ("Lifeline", "ART17_Rescue_Bow")
    );
    let mut bow_inst = WeaponInstance::loaded("rescue_bow").unwrap();
    let partial = bow_inst.fire(0, 0.5).unwrap();
    assert_eq!(partial.effective_range_m, 17.5);

    let fp = find_weapon("flare_pistol").unwrap();
    assert_eq!(
        (
            fp.damage,
            fp.mag_capacity,
            fp.cycle_ticks,
            fp.reload_ticks,
            fp.flare_light_secs
        ),
        (12, 1, 45, 80, 15)
    );
    assert_eq!(
        (fp.useful_range_m, fp.noise_m, fp.mass_kg),
        (28.0, 65.0, 0.7)
    );
    assert_eq!(fp.ammo_pool, AmmoPool::Flares);
    assert!(fp.occupies_long_slot);
    assert_eq!(
        (fp.workshop_mark, fp.source_key),
        ("Harbor", "ART17_Flare_Pistol")
    );

    // All 5 new fictional weapons (IC61–IC65)
    let tram = find_weapon("tram_clerk_t6").unwrap();
    assert_eq!(
        (
            tram.ic_id,
            tram.damage,
            tram.mag_capacity,
            tram.cycle_ticks,
            tram.reload_ticks,
            tram.seat_tick
        ),
        ("IC61", 48, 6, 23, 91, 68)
    );
    assert!(tram.occupies_long_slot);
    assert!(!tram.accepts_resonance_reader);

    let rain = find_weapon("rainline_r18").unwrap();
    assert_eq!(
        (
            rain.ic_id,
            rain.damage,
            rain.mag_capacity,
            rain.reload_ticks,
            rain.seat_tick
        ),
        ("IC62", 32, 18, 84, 61)
    );
    assert!(rain.accepts_resonance_reader);

    let kiln = find_weapon("kiln_bell_k4").unwrap();
    assert_eq!(
        (
            kiln.ic_id,
            kiln.damage,
            kiln.pellets,
            kiln.mag_capacity,
            kiln.cycle_ticks,
            kiln.reload_ticks,
            kiln.seat_tick
        ),
        ("IC63", 19, 7, 4, 39, 102, 79)
    );
    assert!(kiln.accepts_resonance_reader);

    let snow = find_weapon("snowglass_s3").unwrap();
    assert_eq!(
        (
            snow.ic_id,
            snow.damage,
            snow.mag_capacity,
            snow.cycle_ticks,
            snow.reload_ticks,
            snow.seat_tick
        ),
        ("IC64", 109, 3, 69, 121, 94)
    );
    assert!(snow.accepts_resonance_reader);

    let ferry = find_weapon("ferryman_f2").unwrap();
    assert_eq!(
        (
            ferry.ic_id,
            ferry.damage,
            ferry.mag_capacity,
            ferry.cycle_ticks,
            ferry.reload_ticks,
            ferry.seat_tick,
            ferry.flare_light_secs
        ),
        ("IC65", 8, 2, 55, 110, 88, 9)
    );
    assert_eq!(ferry.ammo_pool, AmmoPool::Flares);
    assert!(!ferry.accepts_resonance_reader);
}

#[test]
fn reload_cancel_before_and_after_seat_and_ferryman_partial() {
    let mut r = WeaponInstance::loaded("rainline_r18").unwrap();
    r.mag = 1; // Final single is legal
    let single = r.fire(0, 1.0).unwrap();
    assert!(single.final_single);
    assert_eq!(single.rounds_fired, 1);
    assert_eq!(r.mag, 0);

    // Start reload, cancel BEFORE seat (61) -> old count (0) restored, reserve untouched
    let mut reserve = 30u32;
    assert!(r.begin_reload(10, reserve));
    assert!(!r.tick_reload(70, &mut reserve)); // seat is 10+61=71
    assert!(r.cancel_reload());
    assert_eq!((r.mag, reserve), (0, 30));

    // Start reload, tick AT seat (10+61=71), cancel BEFORE end (10+84=94) -> committed count preserved
    assert!(r.begin_reload(10, reserve));
    assert!(r.tick_reload(71, &mut reserve));
    assert_eq!((r.mag, reserve), (18, 12));
    assert!(r.cancel_reload());
    assert_eq!((r.mag, reserve), (18, 12));

    // Ferryman F2 partial reload preserves occupied side (only spends 1 flare refill)
    let mut f = WeaponInstance::loaded("ferryman_f2").unwrap();
    f.fire(0, 1.0).unwrap();
    assert_eq!(f.mag, 1);
    let mut flares = 3u32;
    assert!(f.begin_reload(100, flares));
    assert!(f.tick_reload(188, &mut flares));
    assert_eq!((f.mag, flares), (2, 2));
}

#[test]
fn resonance_reader_rules_and_no_stack_with_padded_stock() {
    assert_eq!(READER_DIMS_MM, [55.0, 32.0, 8.0]);

    let mut rain = WeaponInstance::loaded("rainline_r18").unwrap();
    assert!(fit_weapon_part(&mut rain, FittingId::Sling));
    // Cannot fit at camp below Workshop rank 3
    assert!(
        fit_resonance_reader(
            &mut rain,
            ResonanceReaderKind::RainlineKnock,
            false,
            true,
            2
        )
        .is_err()
    );
    // Can fit at camp at Workshop rank 3 and returns displaced handling fitting
    let displaced = fit_resonance_reader(
        &mut rain,
        ResonanceReaderKind::RainlineKnock,
        false,
        true,
        3,
    )
    .unwrap();
    assert_eq!(displaced.as_deref(), Some("IC43"));
    assert!(rain.resonance_reader_fitted);
    // Cannot stack a handling part while reader is fitted
    assert!(!fit_weapon_part(&mut rain, FittingId::PaddedStock));
    remove_resonance_reader(&mut rain);
    assert!(!rain.resonance_reader_fitted);

    let mut state = ResonanceReaderState::default();
    state.mark_knock_surface(10, [12.0, 0.0], true, true);
    assert_eq!(state.active_knock_mark(189, true, false), Some([12.0, 0.0]));
    // Lost through a door
    assert_eq!(state.active_knock_mark(189, true, true), None);

    // Snowglass felt leaf halves walking aim bob during Hush; shot/sprint/damage unfolds
    assert_eq!(state.update_snowglass_leaf(true, false, false, false), 0.5);
    assert!(state.snowglass_leaf_folded);
    assert_eq!(state.update_snowglass_leaf(true, true, false, false), 1.0);
    assert!(!state.snowglass_leaf_folded);

    // Kiln Bell: bosses never arm notch; non-boss arms 180 ticks, spent on shot, never multiplies with padded stock
    state.record_kiln_bell_stagger(50, true);
    assert_eq!(state.consume_kiln_bell_recovery_factor(60, false), 1.0);
    state.record_kiln_bell_stagger(50, false);
    assert_eq!(state.consume_kiln_bell_recovery_factor(60, true), 0.8);
    assert_eq!(state.consume_kiln_bell_recovery_factor(70, false), 1.0);
}

#[test]
fn melee_tools_fittings_and_wearables() {
    let mut pry = ToolInstance::new(ToolId::PryBar);
    let normal = pry.swing(0, false, 0);
    assert_eq!(
        (normal.damage, normal.stamina_cost, normal.recovery_ticks),
        (38, 42, 30)
    );
    let charged = pry.swing(30, false, 0);
    assert_eq!((charged.damage, charged.stamina_cost), (57, 63));
    let blocked = pry.swing(30, true, 0);
    assert!(blocked.blocked_by_friendly && blocked.damage == 0);

    // Zero condition slows recovery but never breaks tool
    pry.condition = 0;
    let worn = pry.swing(0, false, 10);
    assert_eq!(worn.recovery_ticks, 37);
    assert_eq!(pry.condition, 0);

    // Timed shove within 12 ticks interrupts ordinary bite, never boss
    assert!(ToolInstance::timed_shove(12, false));
    assert!(!ToolInstance::timed_shove(13, false));
    assert!(!ToolInstance::timed_shove(1, true));

    // Fitting modifiers & no double handling
    assert_eq!(FittingId::LowOptic.zoom_factor(), 2.5);
    assert_eq!(FittingId::LowOptic.ads_raise_penalty_ticks(), 7);
    assert_eq!(FittingId::Reflector.zoom_factor(), 1.0);
    assert_eq!(FittingId::MuzzleBrake.vertical_rise_factor(), 0.75);
    assert_eq!(FittingId::MuzzleBrake.noise_bonus_m(), 12.0);
    assert_eq!(FittingId::Sling.swap_tick_reduction(), 3);
    assert_eq!(FittingId::RubberGrip.wet_sway_factor(), 0.5);
    assert_eq!(FittingId::PaddedStock.recovery_delay_factor(), 0.8);
    assert_eq!(FittingId::from_ic_id("IC40"), Some(FittingId::LowOptic));

    let mut ar = WeaponInstance::loaded("ar30").unwrap();
    assert!(fit_weapon_part(&mut ar, FittingId::LowOptic));
    assert!(fit_weapon_part(&mut ar, FittingId::MuzzleBrake));
    assert!(!fit_weapon_part(&mut ar, FittingId::Sling));
    let shot = ar.fire(0, 1.0).unwrap();
    assert_eq!(shot.noise_m, 95.0 + 12.0);

    // Wearables: max 1 per slot + downsides
    let mut w = Wearables::default();
    assert_eq!(w.equip(WearableId::RainShell), None);
    assert_eq!(w.rain_gain_factor(), 0.5);
    assert_eq!(w.sprint_rustle_penalty_m(), 2.0);
    assert_eq!(w.equip(WearableId::MechanicGloves), None);
    assert_eq!(w.repair_scrap_cost(2), 1);
    assert_eq!(w.repair_scrap_cost(1), 1); // minimum 1
    assert_eq!(w.container_search_penalty_ticks(), 3);
    assert_eq!(
        w.equip(WearableId::ClimberGloves),
        Some(WearableId::MechanicGloves)
    );
    assert_eq!(w.climb_stamina_factor(), 0.5);
    assert_eq!(w.container_search_penalty_ticks(), 0);
}

#[test]
fn inventory_65_subjects_m01_start_pack_doubling_mass_and_utility_loan() {
    assert_eq!(PICKUP_REGISTER.len(), 65);
    assert_eq!(PICKUP_REGISTER[0].ic_id, "IC01");
    assert_eq!(PICKUP_REGISTER[59].ic_id, "IC60");
    assert_eq!(PICKUP_REGISTER[64].ic_id, "IC65");

    let mut inv = Inventory::standard_m01_start();
    assert_eq!(inv.count("IC01"), 90);
    assert_eq!(inv.count("IC02"), 2);
    assert_eq!(inv.count("IC03"), 1);
    assert_eq!(inv.count("IC04"), 1);
    assert_eq!(inv.count("IC05"), 2);
    assert_eq!(inv.count("IC06"), 1);
    assert_eq!(inv.count("IC07"), 1);
    assert!(!inv.olive_pack);
    assert_eq!(inv.cap_for("IC01", false), 150);
    assert_eq!(inv.cap_for("IC02", false), 3);

    // Total mass includes fitted weapon attachments
    let base_mass = inv.total_mass_kg();
    fit_weapon_part(inv.long_slots[0].as_mut().unwrap(), FittingId::LowOptic);
    let fitted_mass = inv.total_mass_kg();
    assert!((fitted_mass - (base_mass + 0.25)).abs() < 1e-4);

    // Olive pack doubles caps
    inv.olive_pack = true;
    assert_eq!(inv.cap_for("IC01", false), 300);
    assert_eq!(inv.cap_for("IC02", false), 6);
    assert_eq!(inv.cap_for("IC02", true), 7); // Field Care rank 3 +1 kit

    // Storage chest never duplicates
    inv.store_in_chest("IC02", 1).unwrap();
    assert_eq!((inv.count("IC02"), inv.chest["IC02"]), (1, 1));
    inv.withdraw_from_chest("IC02", 1, false).unwrap();
    assert_eq!((inv.count("IC02"), inv.chest["IC02"]), (2, 0));

    // Consumable hurt-interrupt & throw cancel/wall block never consume stock
    assert_eq!(
        inv.use_consumable("IC02", true),
        UseOutcome::InterruptedNoSpend
    );
    assert_eq!(inv.count("IC02"), 2);
    assert_eq!(inv.throw_item("IC05", true, false), UseOutcome::Canceled);
    assert_eq!(
        inv.throw_item("IC05", false, true),
        UseOutcome::BlockedByWall
    );
    assert_eq!(inv.count("IC05"), 2);
    assert_eq!(inv.throw_item("IC05", false, false), UseOutcome::Consumed);
    assert_eq!(inv.count("IC05"), 1);

    // Utility wheel loan & restore preferred belt
    inv.wheel_utility = Some("IC52".to_string()); // preferred bottle
    inv.select_utility_loan("IC54"); // loan cold flare stick
    assert_eq!(inv.wheel_utility.as_deref(), Some("IC54"));
    inv.restore_preferred_utility();
    assert_eq!(inv.wheel_utility.as_deref(), Some("IC52"));

    // Empty reserve fallback still playable via permanent P15
    inv.items.insert("IC01".to_string(), 0);
    assert!(inv.can_fallback_at_empty_reserve());
}

#[test]
fn containers_crafting_trading_and_manifest_validation() {
    // Opening cache has 1 heal, 30 rounds, 1 utility
    let cache = opening_cache();
    assert_eq!(
        cache[1],
        LootDrop {
            ic_id: "IC01",
            qty: 30
        }
    );

    // Exercise all 6 container families across deterministic seeds to verify valid outputs
    let families = [
        (
            ContainerFamily::Clinic,
            &["IC35", "IC56", "IC02", "IC59"][..],
        ),
        (
            ContainerFamily::Kitchen,
            &["IC25", "IC52", "IC58", "IC04"][..],
        ),
        (
            ContainerFamily::Vehicle,
            &["IC20", "IC60", "IC24", "IC03"][..],
        ),
        (
            ContainerFamily::RailOrGuard,
            &["IC01", "IC03", "IC06", "IC07", "IC05"][..],
        ),
        (
            ContainerFamily::Workshop,
            &["IC20", "IC23", "IC22", "VOUCHER"][..],
        ),
        (
            ContainerFamily::TrailOrFerry,
            &["IC26", "IC37", "IC54", "IC27"][..],
        ),
    ];
    for (family, allowed) in families {
        for seed in 0..50u64 {
            let drop = roll_container(seed, family);
            Inventory::standard_m01_start()
                .pickup(drop.ic_id, drop.qty, false)
                .unwrap();
            assert!(
                allowed.contains(&drop.ic_id),
                "unexpected {drop:?} for {family:?}"
            );
        }
    }

    // Roughly 1 in 5 ordinary infected carries a drop (within expected bounds on 1000 samples)
    let drops = (0..1000u64).filter(|&s| infected_carries_drop(s)).count();
    assert!(
        (150..=250).contains(&drops),
        "expected ~200 drops, got {drops}"
    );

    // Container never rerolls; cleared home never refills; depot resupplies once
    let mut home = ContainerState::new(42, ContainerFamily::Kitchen, true);
    let initial = home.remaining;
    assert_eq!(home.take(initial), initial);
    assert_eq!(home.remaining, 0);
    assert!(!home.act_transition_resupply());
    assert_eq!(home.remaining, 0);

    let mut depot = ContainerState::new(42, ContainerFamily::RailOrGuard, false);
    let d_init = depot.remaining;
    depot.take(d_init);
    assert!(depot.act_transition_resupply());
    assert_eq!(depot.remaining, d_init);
    assert!(!depot.act_transition_resupply());

    // Crafting recipes including RepairTool with and without MechanicGloves (IC50)
    let mut inv = Inventory::standard_m01_start();
    inv.pickup("IC21", 4, false).unwrap(); // cloth
    inv.craft(RecipeId::FieldWrap, false).unwrap();
    assert_eq!((inv.count("IC21"), inv.count("IC35")), (2, 1));

    inv.tool.condition = 10;
    inv.pickup("IC20", 3, false).unwrap(); // 3 scrap
    inv.pickup("IC22", 2, false).unwrap(); // 2 resin
    inv.craft(RecipeId::RepairTool, false).unwrap(); // costs 2 scrap + 1 resin
    assert_eq!(
        (inv.tool.condition, inv.count("IC20"), inv.count("IC22")),
        (50, 1, 1)
    );
    inv.wearables.equip(WearableId::MechanicGloves);
    inv.craft(RecipeId::RepairTool, false).unwrap(); // IC50 cuts scrap cost 2 -> 1
    assert_eq!(
        (inv.tool.condition, inv.count("IC20"), inv.count("IC22")),
        (90, 0, 0)
    );

    // Trading prices & buyback
    assert_eq!(TradeItem::Ration.buy_price(), 3);
    assert_eq!(TradeItem::Wrap.buy_price(), 4);
    assert_eq!(TradeItem::Ammo.buy_price(), 8);
    assert_eq!(TradeItem::Fuel.buy_price(), 5);
    assert_eq!(TradeItem::Plate.buy_price(), 10);
    assert_eq!(TradeItem::Kit.buy_price(), 12);
    assert_eq!(TradeItem::Fitting(FittingId::Reflector).buy_price(), 20);
    assert_eq!(TradeItem::Fitting(FittingId::Reflector).ic_id(), "IC41");

    inv.depot_tickets = SALVAGE_BUNDLE_TICKETS + SIDE_STORY_TICKETS; // 16
    inv.buy_from_depot(TradeItem::Plate, false).unwrap(); // 10 tickets
    assert_eq!((inv.depot_tickets, inv.count("IC03")), (6, 2));
    assert_eq!(inv.sell_to_depot(TradeItem::Plate, false).unwrap(), 5); // half rounded down
    assert_eq!(inv.depot_tickets, 11);
    assert_eq!(inv.sell_to_depot(TradeItem::Plate, true).unwrap(), 10); // buyback full price
    assert_eq!(inv.depot_tickets, 21);

    // Field-by-field cross-check of all 65 subjects in Blender Phase 1 manifest JSON
    let manifest_bytes =
        std::fs::read_to_string("../blender/manifests/second_bell_phase1_atlas.json").unwrap();
    let v: serde_json::Value = serde_json::from_str(&manifest_bytes).unwrap();
    assert_eq!(v["subject_count"], 65);
    let arr = v["subjects"].as_array().unwrap();
    assert_eq!(arr.len(), 65);
    for (entry, json_row) in PICKUP_REGISTER.iter().zip(arr.iter()) {
        assert_eq!(json_row["ic_id"].as_str().unwrap(), entry.ic_id);
        assert_eq!(json_row["name"].as_str().unwrap(), entry.name);
        assert!((json_row["mass_kg"].as_f64().unwrap() - f64::from(entry.mass_kg)).abs() < 1e-6);
        assert_eq!(
            json_row["base_cap"].as_u64().unwrap(),
            u64::from(entry.base_cap)
        );
        assert_eq!(json_row["slot"].as_str().unwrap(), entry.slot);
        assert_eq!(
            json_row["doubled_by_pack"].as_bool().unwrap(),
            entry.doubled_by_pack
        );
    }
    assert_eq!(
        v["shared_weapon_brief"]["palette_hex"]["dark_blue_steel"],
        "#303B42"
    );
}

#[test]
fn pack_effects_follow_possession_and_invalid_actions_preserve_stock() {
    let mut inv = Inventory::standard_m01_start();
    let initial = inv.total_mass_kg();
    inv.pickup("IC08", 1, false).unwrap();
    assert_eq!(inv.cap_for("IC01", false), 300);
    assert!((inv.total_mass_kg() - initial - 0.6).abs() < 1e-5);
    inv.pickup("IC01", 61, false).unwrap();
    assert_eq!(
        inv.store_in_chest("IC08", 1),
        Err(InventoryError::PackRequired)
    );
    inv.store_in_chest("IC01", 1).unwrap();
    inv.store_in_chest("IC08", 1).unwrap();
    assert_eq!(inv.cap_for("IC01", false), 150);
    inv.withdraw_from_chest("IC08", 1, false).unwrap();
    inv.pickup("IC30", 1, false).unwrap();
    let before = inv.clone();
    assert_eq!(
        inv.throw_item("IC30", false, false),
        UseOutcome::Unavailable
    );
    assert_eq!(inv.use_consumable("IC05", false), UseOutcome::Unavailable);
    assert_eq!(inv, before);
}

#[test]
fn phase1_exit_test_all_combat_modifiers_and_register_snapshot() {
    // AR-30 climbs after 3 rounds; MuzzleBrake cuts rise by 25%.
    let mut ar = WeaponInstance::loaded("ar30").unwrap();
    assert_eq!(ar.vertical_climb_factor(1), 1.0);
    assert_eq!(ar.vertical_climb_factor(2), 1.0);
    let climb_3 = ar.vertical_climb_factor(3);
    assert!(climb_3 > 1.0);
    assert!(fit_weapon_part(&mut ar, FittingId::MuzzleBrake));
    assert!((ar.vertical_climb_factor(3) - climb_3 * 0.75).abs() < 1e-5);

    // S8 Breacher pushes unarmored attackers at close range only.
    let s8 = WeaponInstance::loaded("s8_breacher").unwrap();
    assert!(s8.pushes_unarmored(4.0, false));
    assert!(!s8.pushes_unarmored(4.0, true));
    assert!(!s8.pushes_unarmored(10.0, false));

    // Rescue bow: let down without spending, bolt recoverable on clean hit.
    let mut bow = WeaponInstance::loaded("rescue_bow").unwrap();
    assert!(bow.let_down_bow());
    assert_eq!(bow.mag, 1);
    assert!(bow.bolt_recoverable(true));
    assert!(!bow.bolt_recoverable(false));

    // Flare diversion: 15 s (900 ticks) flare pistol, 9 s (540 ticks) Ferryman, newest wins.
    let mut flares = FlareDiversionState::default();
    let f1 = flares.launch(0, [10.0, 0.0], "flare_pistol").unwrap();
    assert_eq!(flares.current_diversion(100).unwrap().id, f1);
    let f2 = flares.launch(100, [20.0, 5.0], "ferryman_f2").unwrap();
    assert_eq!(flares.current_diversion(200).unwrap().id, f2);
    // Once f2 expires at 100 + 540 = 640, f1 still burns until 900.
    assert_eq!(flares.current_diversion(640).unwrap().id, f1);
    assert!(flares.current_diversion(900).is_none());

    // DockHook miss takes longer to reset; EmptyHands brace never staggers boss.
    let mut hook = ToolInstance::new(ToolId::DockHook);
    let hit = hook.swing_with_hit(0, false, true, 0);
    let miss = hook.swing_with_hit(0, false, false, 0);
    assert!(miss.recovery_ticks > hit.recovery_ticks);
    assert!(ToolInstance::brace_blocks_ordinary_lunge(false));
    assert!(!ToolInstance::brace_blocks_ordinary_lunge(true));

    // Footwork rank 4: free shove after timed brace, 20 s (1200 ticks) cooldown.
    let mut fw = FootworkBraceState::default();
    assert!(!fw.on_timed_brace(10, false, false));
    assert!(fw.on_timed_brace(10, true, false));
    assert!(fw.consume_free_shove(15));
    assert!(!fw.on_timed_brace(500, true, false));
    assert!(fw.on_timed_brace(1215, true, false));

    // Fittings live helpers & QuietSoles deep mud penalty.
    let mut rifle = WeaponInstance::loaded("snowglass_s3").unwrap();
    assert!(fit_weapon_part(&mut rifle, FittingId::LowOptic));
    assert_eq!(ads_raise_ticks_for(&rifle, 12), 19);
    assert_eq!(ads_zoom_for(&rifle), 2.5);
    assert!(fit_weapon_part(&mut rifle, FittingId::Sling));
    assert_eq!(swap_ticks_for(&rifle, 18), 15);
    let mut grip_gun = WeaponInstance::loaded("rainline_r18").unwrap();
    assert!(fit_weapon_part(&mut grip_gun, FittingId::RubberGrip));
    assert_eq!(wet_sway_for(&grip_gun, true), 0.5);
    assert_eq!(wet_sway_for(&grip_gun, false), 1.0);
    let mut stock_gun = WeaponInstance::loaded("kiln_bell_k4").unwrap();
    assert!(fit_weapon_part(&mut stock_gun, FittingId::PaddedStock));
    assert_eq!(recovery_delay_for(&stock_gun, 20), 16);

    let mut w = Wearables::default();
    assert_eq!(w.deep_mud_speed_factor(), 1.0);
    w.equip(WearableId::QuietSoles);
    assert_eq!(w.deep_mud_speed_factor(), 0.75);

    // Filter durability: 1 IC27 filter cleans 3 fills.
    let mut inv = Inventory::standard_m01_start();
    inv.pickup("IC27", 1, false).unwrap();
    let mut uses_left = 0u8;
    inv.clean_flask_fill(&mut uses_left).unwrap();
    assert_eq!((inv.count("IC27"), uses_left), (0, 2));
    inv.clean_flask_fill(&mut uses_left).unwrap();
    inv.clean_flask_fill(&mut uses_left).unwrap();
    assert_eq!(uses_left, 0);
    assert_eq!(
        inv.clean_flask_fill(&mut uses_left),
        Err(InventoryError::InsufficientStock)
    );

    // Full 65-subject register snapshot for browser host.
    let snap = inv.register_snapshot(false);
    assert_eq!(snap.len(), 65);
    assert_eq!(snap[0].ic_id, "IC01");
    assert_eq!(snap[64].ic_id, "IC65");
}
