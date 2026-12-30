//! Comprehensive Phase 3 Equipment Atlas tests and 4-point release walk verification.
//! Consumes `valley` strictly through its public interface.

use second_bell::systems::ValleyWorldState;
use second_bell::systems::fleet::{
    BatteryLocation, C4_BASKET_SIZE_M, D_OPPOSITE_LANDING, DRIVABLE_STATS, DrivableKind,
    FLEET_ASSIGNMENTS, FLEET_PLATES, FleetRegistry, HornOutcome, INTERACTION_RANGE_M, RoadSurface,
    StartFailure, VEHICLE_INTERACTION_VERBS, VehicleState, WEST_ROAD_HATCHBACK_LOCAL_XZ,
};
use second_bell::systems::fragments::{
    CollectOutcome, DIRECTION_CUE_RANGE_M, FRAGMENT_SITES, FragmentHuntState, INSPECT_REACH_M,
    MAX_FACETS, PROP_HINT_DELAY_S, SHARD_MASTER,
};
use second_bell::systems::minigames::{
    ElbowRot, FLOAT_SLIP_LABELS, FloatTestGame, ShortLineGame, ShortLineOutcome, TWO_TAPS_ROUNDS,
    TapSymbol, TwoTapsGame,
};
use second_bell::systems::secrets::{
    ClueState, EASTER_EGGS, REWARD_CARD_SIZE_CM, SECRETS, SecretsState, egg_required_steps,
    reward_card_for,
};
use second_bell::systems::terrain::{
    DATUM_L2_TIDE_M, GRASS_INTERACTION, MAX_VEHICLE_GRADE_PCT, RAIL_GAUGE_M, RoadModuleKind,
    TERRAIN_ASSETS, anchor_elevation, cross_district_grade_reports, district_elevation,
    elevation_at, grade_percent, is_vehicle_grade_legal, widths_m,
};
use second_bell::systems::water_weather::{
    SpillStage, WATER_SITES, WaterDepth, WaterSiteId, WaterWeatherState, WeatherLook,
};
use second_bell::systems::wildlife::{
    CROW_PERCHES, EelStage, RescueDogStage, WILDLIFE, WildlifeState,
};
use second_bell::valley::atlas::{DISTRICTS, landmark};
use second_bell::valley::homes::{HOMES, HomeCondition};
use second_bell::valley::routes::all_cross_district_edges;
use second_bell::valley::{AnchorId, DistrictId, VALLEY_TARGET_TRAVERSABLE_KM2};
use second_bell::valley_bridge::{
    anchor_to_waypoint, build_valley_navigation, unlock_mission_links,
};
use second_bell::{Frame, Room};

#[test]
fn terrain_heightfield_assets_roads_and_grades() {
    assert_eq!(DATUM_L2_TIDE_M, 0.0);
    assert_eq!(MAX_VEHICLE_GRADE_PCT, 10.0);
    assert_eq!(RAIL_GAUGE_M, 1.435);
    assert_eq!(widths_m::TWO_WAY_ASPHALT, 6.0);
    assert_eq!(widths_m::ASPHALT_SHOULDER_EACH, 1.0);
    assert_eq!(widths_m::SERVICE_LANE, 3.5);
    assert_eq!(widths_m::FOOTPATH, 2.0);
    assert_eq!(widths_m::BRIDGE_PANEL, 4.0);
    assert_eq!(RoadModuleKind::TwoWayAsphalt.width_m(), 8.0);
    assert_eq!(RoadModuleKind::RailTrack.width_m(), RAIL_GAUGE_M);

    // Every anchor matches its authored elevation through the continuous heightfield.
    let l2 = landmark(AnchorId::new(DistrictId::L, 2)).expect("L2");
    assert!((elevation_at(l2.coord) - 0.0).abs() < 1e-6);
    let a3 = landmark(AnchorId::new(DistrictId::A, 3)).expect("A3");
    assert!((elevation_at(a3.coord) - 225.0).abs() < 1e-6);
    let e4 = landmark(AnchorId::new(DistrictId::E, 4)).expect("E4");
    assert!((elevation_at(e4.coord) - 52.0).abs() < 1e-6);
    let c1 = landmark(AnchorId::new(DistrictId::C, 1)).expect("C1");
    assert!((elevation_at(c1.coord) - 152.0).abs() < 1e-6);

    assert_eq!(district_elevation(DistrictId::I).low_m, 18.0);
    assert_eq!(district_elevation(DistrictId::D).high_m, 166.0);
    assert_eq!(anchor_elevation(AnchorId::new(DistrictId::B, 2)), 210.0);

    // Grass interaction & flora contracts.
    const {
        assert!(GRASS_INTERACTION.bend_near_feet_only);
        assert!(GRASS_INTERACTION.recover_from_base_outward);
        assert!(GRASS_INTERACTION.disable_distant_response);
        assert!(GRASS_INTERACTION.preserve_chalk_tracks_low_detail);
        assert!(GRASS_INTERACTION.preserve_dropped_items_low_detail);
    }
    assert_eq!(TERRAIN_ASSETS.len(), 11);
    assert!(TERRAIN_ASSETS.iter().all(|a| a.preserves_fire_stair_views));

    // Grade reporting covers all 18 cross-district links.
    let reports = cross_district_grade_reports();
    assert_eq!(reports.len(), all_cross_district_edges().count());
    assert!(is_vehicle_grade_legal(0.0, 9.0, 100.0));
    assert!(!is_vehicle_grade_legal(0.0, 10.0, 100.0));
    assert_eq!(grade_percent(0.0, 10.0, 0.0), f64::INFINITY);
}

#[test]
fn water_weather_sites_safety_and_persistence() {
    assert_eq!(WATER_SITES.len(), 5);
    assert!(WATER_SITES.iter().all(|s| s.has_dry_bypass));

    assert_eq!(WaterDepth::from_meters(0.04), WaterDepth::Dry);
    assert_eq!(WaterDepth::from_meters(0.30), WaterDepth::Shin);
    assert_eq!(WaterDepth::from_meters(0.90), WaterDepth::Waist);
    assert_eq!(WaterDepth::from_meters(1.40), WaterDepth::Swim);
    assert!(WaterDepth::Swim.must_holster());
    assert!(!WaterDepth::Waist.must_holster());
    assert_eq!(WaterDepth::from_puddle_meters(2.0), WaterDepth::Shin);
    assert!(WaterDepth::Swim.safety_caption().contains("holster"));

    let mut ww = WaterWeatherState::default();
    assert_eq!(ww.l_tide_level_m(), 1.4);
    ww.complete_m11_lock();
    assert_eq!(ww.l_tide_level_m(), 0.0);

    ww.vent_f3_steam();
    assert!(ww.f3_steam_vented);
    assert!(ww.e4_top_ladder_usable());
    assert_eq!(ww.step_e4_pump(), 1);
    assert_eq!(ww.e4_wall_stain_bands_visible(), 1);
    assert_eq!(ww.step_e4_pump(), 2);
    assert_eq!(ww.step_e4_pump(), 3);
    assert_eq!(ww.step_e4_pump(), 3);

    ww.drain_c3_hotel_pool();
    assert!(ww.c3_pool_drained);
    assert!(ww.lake_vela_filled());
    assert!(ww.c_roof_routes_dry());
    assert!(ww.d_intake_fenced());

    ww.trigger_m24_spill_warning();
    ww.set_cosmetic_weather(WeatherLook::Blackout, false);
    assert_eq!(ww.spill_stage, SpillStage::Warning);
    ww.trigger_spill_release();
    assert_eq!(ww.spill_stage, SpillStage::Released);
    ww.complete_m39_still_lamps();
    assert_eq!(ww.spill_stage, SpillStage::Stilled);
    assert!(!ww.d_warning_lamps_on);

    for site in [
        WaterSiteId::IFPuddles,
        WaterSiteId::LDelta,
        WaterSiteId::E4Sump,
        WaterSiteId::CLakeAndPool,
        WaterSiteId::DSpillway,
    ] {
        let st = ww.site_status(site);
        assert!(st.dry_bypass_available);
        assert!(st.ladder_safe_at_current_level);
        assert!(st.plug_legible_reduced_particles);
    }
}

#[test]
fn wildlife_behaviors_and_water_sync() {
    assert_eq!(WILDLIFE.len(), 5);
    assert_eq!(CROW_PERCHES.len(), 3);
    assert!(
        WILDLIFE
            .iter()
            .all(|w| !w.can_steal_prompt && !w.can_spawn_in_active_cue)
    );

    let mut ws = WildlifeState::default();
    let mut ww = WaterWeatherState::default();
    assert_eq!(ws.rescue_dog_stage(), RescueDogStage::EmptyHarnessAtE1);
    ws.dog_heard_at_e3 = true;
    assert_eq!(ws.rescue_dog_stage(), RescueDogStage::DistantBarkAboveE3);
    ws.s15_completed = true;
    assert_eq!(ws.rescue_dog_stage(), RescueDogStage::LiveDogWithKim);

    assert!(!ws.deer_cleared_route());
    ws.react_to_horn();
    assert!(ws.deer_cleared_route());

    // Crows never answer the cup rhythm; regular noise lifts them in staggered order.
    assert_eq!(ws.react_to_noise(true), 0);
    assert_eq!(ws.react_to_noise(false), 1);
    assert_eq!(ws.react_to_noise(false), 2);
    assert_eq!(ws.react_to_noise(true), 2);
    assert_eq!(ws.react_to_noise(false), 3);
    assert_eq!(ws.react_to_noise(false), 3);
    ws.settle_crows();
    assert_eq!(ws.crows_airborne, 0);

    assert_eq!(ws.eel_stage(), EelStage::ThreadingExposedRack);
    assert_eq!(ws.trout_active_loops(), 3);
    ws.react_to_skiff(true);
    assert!(ws.trout_darting);

    ww.complete_m11_lock();
    ww.drain_c3_hotel_pool();
    ws.sync_water(&ww);
    assert_eq!(ws.eel_stage(), EelStage::HiddenInDeepPool);
    assert_eq!(ws.trout_active_loops(), 0);
    assert!(!ws.trout_in_pool());
}

#[test]
fn fleet_physics_interactions_and_registry() {
    assert_eq!(DRIVABLE_STATS.len(), 3);
    assert_eq!(FLEET_ASSIGNMENTS.len(), 17);
    assert_eq!(FLEET_PLATES.len(), 10);
    assert_eq!(WEST_ROAD_HATCHBACK_LOCAL_XZ, (-59.5, 21.0));
    assert_eq!(C4_BASKET_SIZE_M, (3.6, 2.4));
    assert_eq!(INTERACTION_RANGE_M, 1.8);
    assert_eq!(VEHICLE_INTERACTION_VERBS.len(), 4);
    const { assert!(D_OPPOSITE_LANDING.has_hut && D_OPPOSITE_LANDING.has_return_bell) };
    assert_eq!(D_OPPOSITE_LANDING.numbered_lamps, 8);

    assert!(!FleetRegistry::is_drivable_asset("p6_art20_stripped_wreck"));
    assert_eq!(
        FleetRegistry::plate_for("p6_art10_west_road_hatchback"),
        Some("KV-I1-01")
    );
    let reg = FleetRegistry::with_drivables();
    assert_eq!(reg.vehicles.len(), 3);

    assert!(!VehicleState::fast_travel_allowed(true));
    assert!(VehicleState::fast_travel_allowed(false));

    let mut car = VehicleState::from_kind(DrivableKind::Hatchback);
    assert_eq!(car.try_start(), Err(StartFailure::MissingKey));
    car.has_key = true;
    assert!(car.take_visor_photo());
    assert!(!car.take_visor_photo());
    car.open_glovebox();
    assert!(car.duty_card_read);
    assert!(car.toggle_headlights());
    assert!(car.charge_pct < 100.0);

    let mud_factor = car.drive_km(2.0, RoadSurface::Mud).expect("drive");
    assert_eq!(mud_factor, 1.8);
    assert!((car.fuel_units - 10.0).abs() < 1e-6);
    car.set_reverse(true);
    assert!(car.reverse_lamps_on);

    // Cargo cap enforced.
    assert!(car.store_cargo("first_aid"));
    assert!(car.store_cargo("battery_spare"));
    assert!(car.store_cargo("rope"));
    assert!(car.store_cargo("map"));
    assert!(!car.store_cargo("overflow"));
    assert!(car.cargo_secured());
    assert_eq!(car.pry_rear_hatch(), 20);
    assert!(!car.cargo_secured());

    // Battery exclusivity.
    assert!(car.move_battery_to_pa());
    assert_eq!(car.battery, BatteryLocation::InShutteredPa);
    assert_eq!(car.press_horn(), HornOutcome::FlatClick);
    assert_eq!(car.try_start(), Err(StartFailure::DeadBattery));
    assert!(!car.toggle_headlights());

    // Collision trades speed for damage/heat without instant explosion.
    car.apply_collision(80.0);
    assert!(car.chassis_damage > 0.0);
    assert!(car.engine_heat > 0.0);
    assert!(!car.destroyed_by_explosion);
    car.wedged = true;
    assert_eq!(car.recover_to_turnout(), "I1");
    assert!(!car.wedged);
}

#[test]
fn fragments_cues_order_independence_and_max_facets() {
    assert_eq!(FRAGMENT_SITES.len(), 9);
    const {
        assert!(SHARD_MASTER.has_smooth_bowl_face && SHARD_MASTER.has_raw_silver_seam);
        assert!(SHARD_MASTER.journal_numeral_groove_only);
    }
    assert_eq!(DIRECTION_CUE_RANGE_M, 8.0);
    assert_eq!(INSPECT_REACH_M, 1.8);
    assert_eq!(PROP_HINT_DELAY_S, 30);

    let mut hunt = FragmentHuntState::default();
    let far_cue = hunt.cue_for(3, 12.0, 10, false).expect("cue");
    assert!(!far_cue.show_direction_cue);
    assert!(!far_cue.show_prop_hint);
    assert!(!far_cue.can_inspect);

    let near_hint_cue = hunt.cue_for(3, 1.5, 30, true).expect("cue");
    assert!(near_hint_cue.show_direction_cue);
    assert!(near_hint_cue.show_prop_hint);
    assert!(near_hint_cue.can_inspect);
    assert!(near_hint_cue.steady_wedge_reduced_motion);
    assert!(!near_hint_cue.empty_recess);

    // Collect out of order: R09..R02 then R01.
    for i in (1..=9).rev() {
        let out = hunt.collect(i);
        assert!(matches!(out, CollectOutcome::Collected { .. }));
        assert!(hunt.damaged_holder_exposes_recess(i));
    }
    assert_eq!(hunt.facets_earned, MAX_FACETS);
    assert!(hunt.knock_unlocked);
    for i in 1..=9 {
        assert_eq!(hunt.collect(i), CollectOutcome::EmptyRecess);
        let revisited = hunt.cue_for(i, 1.0, 60, false).expect("revisit");
        assert!(revisited.empty_recess);
        assert_eq!(revisited.caption, "Empty recess");
    }
}

#[test]
fn pa_all_districts_reward_cards_secrets_and_egg_steps() {
    assert_eq!(SECRETS.len(), 12);
    assert_eq!(EASTER_EGGS.len(), 12);
    assert_eq!(REWARD_CARD_SIZE_CM, (15, 10));

    let mut s = SecretsState::default();
    s.init_all_district_pa();
    assert_eq!(s.pa_nodes.len(), 48);
    assert_eq!(
        s.pa_nodes["I1"].wired_to,
        Some(AnchorId::new(DistrictId::I, 4))
    );
    assert_eq!(
        s.pa_nodes["I4"].wired_to,
        Some(AnchorId::new(DistrictId::I, 1))
    );
    for d in &DISTRICTS {
        let r_key = SecretsState::anchor_key(d.refuge);
        assert!(s.pa_nodes[&r_key].is_refuge_threshold_box);
        let card = reward_card_for(d.id).expect("reward card");
        assert_eq!((card.width_cm, card.height_cm), (15, 10));
    }

    assert!(!SecretsState::route_power_to_story_bell(
        1,
        AnchorId::new(DistrictId::D, 1)
    ));

    // Multi-step easter eggs (A3 = 3 muddy boots, K4 = 5 practice stamps).
    assert_eq!(egg_required_steps(DistrictId::A), 3);
    assert_eq!(s.advance_egg_step(DistrictId::A), ClueState::Untouched);
    assert_eq!(s.advance_egg_step(DistrictId::A), ClueState::Untouched);
    assert_eq!(s.advance_egg_step(DistrictId::A), ClueState::Solved);
    s.on_next_visit();
    assert!(s.tavi_turned_boot_backward);

    assert_eq!(egg_required_steps(DistrictId::K), 5);
    for step in 1..=5 {
        let res = s.advance_egg_step(DistrictId::K);
        if step < 5 {
            assert_eq!(res, ClueState::Untouched);
        } else {
            assert_eq!(res, ClueState::Solved);
        }
    }
}

#[test]
fn three_audience_minigames_play_and_replay() {
    // Two taps · I1
    assert_eq!(TWO_TAPS_ROUNDS.len(), 3);
    let mut tt = TwoTapsGame::default();
    for _ in 0..3 {
        let target = tt.current_target().to_vec();
        assert!(tt.submit_round(&target, &target));
    }
    assert_eq!(tt.outcome(), Some(true));
    assert!(tt.cup_decorated);
    let first_reaction = tt.onlooker_reaction();
    tt.replay();
    assert_eq!(tt.outcome(), None);
    assert!(tt.cup_decorated);
    for _ in 0..3 {
        let target = tt.current_target().to_vec();
        assert!(tt.submit_round(&target, &target));
    }
    assert_ne!(tt.onlooker_reaction(), first_reaction);
    assert!(!tt.submit_round(&[TapSymbol::Short], &[TapSymbol::Short]));

    // Short line · K4 with Bo AI turn and draw replay
    let mut sl = ShortLineGame::default();
    assert!(sl.play_turn(0, 0));
    assert_eq!(sl.moves, 2);
    sl.replay();
    assert_eq!(sl.moves, 0);
    assert_eq!(sl.board[0][0], ElbowRot::NE);
    let mut sl_draw = ShortLineGame {
        moves: 12,
        ..Default::default()
    };
    assert_eq!(sl_draw.outcome(), Some(ShortLineOutcome::Draw));
    sl_draw.replay();
    assert!(sl_draw.player_goes_first);

    // Float test · L2 with colored/numbered slips & skiff name
    assert_eq!(FLOAT_SLIP_LABELS.len(), 2);
    let mut ft = FloatTestGame {
        untimed_mode: true,
        ..Default::default()
    };
    assert!(ft.float_slip_label(0).is_some());
    assert!(!ft.run_cycle());
    assert!(ft.toggle_gate(0));
    assert!(ft.toggle_gate(1));
    assert!(ft.run_cycle());
    assert_eq!(ft.skiff_name(), Some("LOW BELL"));
    ft.replay();
    assert_eq!(ft.step, 0);
    assert_eq!(ft.skiff_name(), Some("LOW BELL"));
}

#[test]
fn room_discover_keeps_ledger_and_fragments_synced() {
    let mut room = Room::new(1);
    // Out-of-order discover before R01 is rejected cleanly without mutating valley.fragments.
    assert!(!room.discover(2));
    assert!(!room.valley.fragments.is_empty_recess(2));
    assert!(room.discover(1));
    assert!(room.discover(2));
    assert!(room.valley.fragments.is_empty_recess(2));
    let bytes = room.checkpoint(false).expect("save after R01+R02");
    let restored = Room::restore(1, &bytes).expect("restore stays synced");
    assert_eq!(restored.valley.fragments.facets_earned, 1);

    // PA needle cools deterministically via Room::tick while preserving crowd destination.
    let i1 = AnchorId::new(DistrictId::I, 1);
    let i4 = AnchorId::new(DistrictId::I, 4);
    assert!(room.valley.secrets.trigger_pa(i1, i4, 2));
    assert!(room.valley.secrets.pa_nodes["I1"].needle_warm);
    let _ = room.tick(Frame::default());
    assert!(room.valley.secrets.pa_nodes["I1"].needle_warm);
    let _ = room.tick(Frame::default());
    assert!(!room.valley.secrets.pa_nodes["I1"].needle_warm);
    assert_eq!(room.valley.secrets.crowd_destination(i1), Some(i4));
}

#[test]
fn release_walk_four_points() {
    use second_bell::valley_bridge::second_bell_fire_mode;
    use second_bell::weapons::WEAPONS;
    use second_bell::{Goal, HUSH, KNOCK, RECOIL};
    use std::collections::BTreeSet;

    // Point 1: I1-I4 in rain with all powers unused, P15 swap, all 12 weapons + 3 readers,
    // and saving while a walker is actively investigating across the arena edge.
    let mut room = Room::new(1);
    room.complete(1);
    room.complete(2);
    room.world.rain = true;
    assert!(room.progress().learned().is_empty(), "all powers unused");
    assert_eq!(WEAPONS.len(), 12);
    for w in WEAPONS {
        assert!(
            second_bell_fire_mode(w.id).is_some(),
            "fire mode for {}",
            w.id
        );
    }
    assert!(second_bell_fire_mode("P15").is_some());
    let _ = room.tick(Frame {
        horn: true,
        ..Default::default()
    });
    let now = room.actor().now();
    assert!(
        room.world
            .walkers
            .iter()
            .any(|w| matches!(w.goal(now), Goal::Investigate(_)))
    );
    let saved = room
        .checkpoint(false)
        .expect("checkpoint mid-crowd in rain");
    let restored = Room::restore(1, &saved).expect("restore mid-crowd in rain");
    assert!(restored.world.rain);
    assert!(
        restored
            .world
            .walkers
            .iter()
            .any(|w| matches!(w.goal(now), Goal::Investigate(_)))
    );
    // Unlock all 3 readers and verify access.
    assert!(room.discover(2) && room.discover(3) && room.discover(4));
    let access = room.progress().access();
    assert!(access.contains(&KNOCK) && access.contains(&HUSH) && access.contains(&RECOIL));

    // Point 2: All 18 interdistrict links checked BEFORE unlock (closed) and AFTER per-mission unlock
    // (open both ways), all 3 drivable vehicles recover cleanly, and dry save -> all 5 wet zones stay safe.
    let mut nav = build_valley_navigation().expect("nav");
    for edge in all_cross_district_edges() {
        let wa = anchor_to_waypoint(edge.from);
        let wb = anchor_to_waypoint(edge.to);
        assert!(
            nav.route(wa, wb, 128).expect("route ok").is_none(),
            "should start locked {:?}->{:?}",
            edge.from,
            edge.to
        );
    }
    for m in 1..=40 {
        let _ = unlock_mission_links(&mut nav, m);
    }
    for edge in all_cross_district_edges() {
        let wa = anchor_to_waypoint(edge.from);
        let wb = anchor_to_waypoint(edge.to);
        assert!(
            nav.route(wa, wb, 128).expect("route ok").is_some(),
            "forward {:?}",
            edge.from
        );
        if edge.bidirectional {
            assert!(
                nav.route(wb, wa, 128).expect("route ok").is_some(),
                "reverse {:?}",
                edge.to
            );
        }
    }
    let mut fleet = FleetRegistry::with_drivables();
    assert_eq!(fleet.vehicles.len(), 3);
    for (id, v) in &mut fleet.vehicles {
        v.wedged = true;
        assert!(!v.recover_to_turnout().is_empty(), "recover {id}");
        assert!(!v.wedged);
    }
    let dry_bytes = ValleyWorldState::new().to_bytes().expect("dry save");
    let mut wet_world = ValleyWorldState::from_bytes(&dry_bytes).expect("restore dry");
    wet_world.water_weather.vent_f3_steam();
    wet_world.water_weather.complete_m11_lock();
    wet_world.water_weather.complete_m18_pump();
    wet_world.water_weather.drain_c3_hotel_pool();
    wet_world.water_weather.trigger_m24_spill_warning();
    wet_world.water_weather.complete_m39_still_lamps();
    for site in [
        WaterSiteId::IFPuddles,
        WaterSiteId::LDelta,
        WaterSiteId::E4Sump,
        WaterSiteId::CLakeAndPool,
        WaterSiteId::DSpillway,
    ] {
        let st = wet_world.water_weather.site_status(site);
        assert!(st.dry_bypass_available);
        assert!(st.ladder_safe_at_current_level);
        assert!(st.plug_legible_reduced_particles);
    }

    // Point 3: Compare normal vs reduced-motion detail at every clue, open all 72 unique households twice,
    // revisit all 9 shard recesses after machine state change, max 8 facets, all 12 district loops open pre-M38.
    let mut home_ids = BTreeSet::new();
    assert_eq!(HOMES.len(), 72);
    for visit in 0..2 {
        for h in &HOMES {
            assert!(matches!(
                h.condition,
                HomeCondition::Authored | HomeCondition::Adapted | HomeCondition::Damaged
            ));
            if visit == 0 {
                assert!(home_ids.insert(h.id), "duplicate home {}", h.id);
            }
        }
    }
    const {
        assert!(GRASS_INTERACTION.preserve_chalk_tracks_low_detail);
        assert!(GRASS_INTERACTION.preserve_dropped_items_low_detail);
    }
    let mut world = ValleyWorldState::new();
    for i in 1..=9 {
        let hi = world.fragments.cue_for(i, 2.0, 35, false).expect("hi");
        let lo = world.fragments.cue_for(i, 2.0, 35, true).expect("lo");
        assert_eq!(hi.caption, lo.caption);
        assert!(lo.steady_wedge_reduced_motion);
        world.fragments.collect(i);
    }
    world.water_weather.complete_m11_lock();
    world.water_weather.complete_m18_pump();
    world.water_weather.trigger_m24_spill_warning();
    world.water_weather.complete_m39_still_lamps();
    assert_eq!(world.fragments.facets_earned, MAX_FACETS);
    for i in 1..=9 {
        assert_eq!(world.fragments.collect(i), CollectOutcome::EmptyRecess);
    }
    let pre_m38_nav = build_valley_navigation().expect("pre-m38 nav");
    for d in &DISTRICTS {
        for i in 0..4 {
            let a = anchor_to_waypoint(d.walking_loop[i]);
            let b = anchor_to_waypoint(d.walking_loop[(i + 1) % 4]);
            assert!(pre_m38_nav.route(a, b, 32).expect("loop").is_some());
        }
    }

    // Point 4: Exercise 3 separate departure archives/freezes (independent slots), 42 km² target,
    // deterministic round-trip, and full atlas counts.
    for slot in [1, 2, 3] {
        let mut r = Room::new(slot);
        r.complete(1);
        r.complete(11);
        r.complete(18);
        let pre = r.departure().expect("departure archive");
        assert!(Room::restore(slot, &pre).is_ok());
        assert!(r.departure().is_err(), "slot {slot} cannot depart twice");
    }
    assert_eq!(VALLEY_TARGET_TRAVERSABLE_KM2, 42.0);
    assert_eq!(DISTRICTS.len(), 12);
    assert_eq!(FLEET_ASSIGNMENTS.len(), 17);
    let bytes = world.to_bytes().expect("serialize");
    let round_trip = ValleyWorldState::from_bytes(&bytes).expect("deserialize");
    assert_eq!(round_trip.secrets.pa_nodes.len(), 48);
    assert_eq!(round_trip.fleet.vehicles.len(), 3);
    assert_eq!(round_trip.fragments.facets_earned, MAX_FACETS);
}

#[test]
fn certificate_all_eight_combinations_and_duplicate_rules() {
    use second_bell::registry::{
        CampaignFlags, Certificate, FavorFaction, SideOutcome, SideStoryId,
    };
    for mask in 0u8..8 {
        let mut flags = CampaignFlags::default();
        let has_line = mask & 1 != 0;
        let has_brake = mask & 2 != 0;
        let has_witness = mask & 4 != 0;
        if has_line {
            assert!(flags.record_side_outcome(SideStoryId::new(9).unwrap(), SideOutcome::ChoiceA));
        }
        if has_brake {
            assert!(flags.record_side_outcome(SideStoryId::new(5).unwrap(), SideOutcome::ChoiceA));
        }
        if has_witness {
            assert!(flags.record_side_outcome(SideStoryId::new(8).unwrap(), SideOutcome::ChoiceA));
        }
        // Favor never unlocks cable departure.
        flags.add_favor(FavorFaction::Clinic, 10);
        flags.add_favor(FavorFaction::Rail, 10);
        flags.add_favor(FavorFaction::Ridge, 10);
        flags.add_favor(FavorFaction::Dock, 10);
        let unlocked = mask == 7;
        assert_eq!(flags.cable_departure_unlocked(), unlocked, "mask={mask}");
        let missing = flags.missing_certificates();
        assert_eq!(missing.contains(&Certificate::Line), !has_line);
        assert_eq!(missing.contains(&Certificate::Brake), !has_brake);
        assert_eq!(missing.contains(&Certificate::Witness), !has_witness);
        if has_line {
            // Duplicate Choice A awards 10 tickets without adding extra certificates.
            assert!(flags.record_side_outcome(SideStoryId::new(19).unwrap(), SideOutcome::ChoiceA));
            assert_eq!(
                flags.duplicate_cert_tickets,
                CampaignFlags::DUPLICATE_CERT_TICKETS
            );
            assert_eq!(
                flags.certificates.len(),
                usize::from(has_line) + usize::from(has_brake) + usize::from(has_witness)
            );
        }
    }
}

#[test]
fn horn_battery_gate_wildlife_persistence_and_terrain_continuity() {
    use second_bell::Goal;
    use second_bell::valley::KmCoord;

    // Horn with battery disconnected must produce FlatClick and NO walker Investigate stimulus.
    let mut room = Room::new(1);
    assert!(room.valley.west_road_car.move_battery_to_pa());
    assert_eq!(
        room.valley.west_road_car.press_horn(),
        HornOutcome::FlatClick
    );
    let _ = room.tick(Frame {
        horn: true,
        ..Default::default()
    });
    let now = room.actor().now();
    assert!(
        room.world
            .walkers
            .iter()
            .all(|w| !matches!(w.goal(now), Goal::Investigate(_))),
        "FlatClick must not alert walkers"
    );
    // Refit battery: horn sounds once and alerts walkers.
    room.valley.west_road_car.install_battery_in_car();
    assert!(matches!(
        room.valley.west_road_car.press_horn(),
        HornOutcome::Sounded { radius_m: 80 }
    ));
    let _ = room.tick(Frame {
        horn: true,
        ..Default::default()
    });
    let now = room.actor().now();
    assert!(
        room.world
            .walkers
            .iter()
            .any(|w| matches!(w.goal(now), Goal::Investigate(_))),
        "connected horn must alert walkers"
    );

    // B3: both may_spawn branches, midpoint terrain continuity, authored steep link, wildlife persist.
    let mut ws = WildlifeState::default();
    assert!(ws.may_spawn(false));
    assert!(!ws.may_spawn(true));
    let a1 = landmark(AnchorId::new(DistrictId::A, 1)).expect("A1");
    let a3 = landmark(AnchorId::new(DistrictId::A, 3)).expect("A3");
    let mid = KmCoord {
        east: (a1.coord.east + a3.coord.east) * 0.5,
        north: (a1.coord.north + a3.coord.north) * 0.5,
    };
    let elev_mid = elevation_at(mid);
    assert!(elev_mid.is_finite() && (150.0..=230.0).contains(&elev_mid));
    assert!(
        cross_district_grade_reports()
            .iter()
            .any(|r| r.needs_viaduct_or_switchback),
        "at least one authored cross-district link must require viaduct/switchback"
    );
    ws.dog_heard_at_e3 = true;
    ws.m35_started = true;
    ws.react_to_skiff(true);
    let mut v = ValleyWorldState::new();
    v.wildlife = ws;
    v.water_weather.trigger_spill_release();
    let rt = ValleyWorldState::from_bytes(&v.to_bytes().expect("ser")).expect("de");
    assert!(rt.wildlife.dog_heard_at_e3);
    assert!(rt.wildlife.m35_started);
    assert!(rt.wildlife.trout_darting);
    assert_eq!(rt.water_weather.spill_stage, SpillStage::Released);
}

#[test]
fn fleet_toggles_failures_and_fragment_reload_per_grant() {
    // B4: toggle helpers + all 5 StartFailure variants + 17 fleet assignments without dup save vehicles.
    assert_eq!(
        FLEET_ASSIGNMENTS
            .iter()
            .filter(|a| a.notes.contains("Four") || a.notes.contains("four"))
            .count(),
        1
    );
    assert_eq!(FleetRegistry::with_drivables().vehicles.len(), 3);
    let mut v = VehicleState::from_kind(DrivableKind::Hatchback);
    assert!(v.toggle_door());
    assert!(!v.toggle_door());
    assert!(v.toggle_hood());
    assert!(!v.toggle_hood());
    assert!(v.toggle_hazards());
    assert!(v.toggle_wipers());
    assert!(v.move_battery_to_pa());
    assert!(!v.toggle_hazards());
    assert!(!v.toggle_wipers());
    assert!(!v.hazards_on && !v.wipers_on);

    assert_eq!(v.try_start(), Err(StartFailure::MissingKey));
    v.has_key = true;
    assert_eq!(v.try_start(), Err(StartFailure::DeadBattery));
    v.install_battery_in_car();
    v.belt_intact = false;
    assert_eq!(v.try_start(), Err(StartFailure::MissingBelt));
    v.belt_intact = true;
    v.fuel_units = 0.0;
    assert_eq!(v.try_start(), Err(StartFailure::EmptyTank));
    v.fuel_units = 10.0;
    v.engine_heat = 100.0;
    assert_eq!(v.try_start(), Err(StartFailure::EngineOverheated));

    // B5: reload after every single Room::discover grant R01..=R09 and verify repeat => false.
    let mut room = Room::new(2);
    for premature in 2..=9 {
        assert!(!room.discover(premature));
    }
    assert_eq!(room.valley.fragments.facets_earned, 0);
    for idx in 1..=9u32 {
        assert!(room.discover(idx), "grant R{idx:02}");
        assert!(!room.discover(idx), "repeat R{idx:02} rejected");
        let bytes = room.checkpoint(false).expect("save");
        room = Room::restore(2, &bytes).expect("restore");
        assert!(room.valley.fragments.is_empty_recess(idx as u8));
        assert_eq!(room.valley.fragments.facets_earned, (idx - 1) as u8);
        assert!(!room.discover(idx), "post-restore repeat R{idx:02}");
    }
    assert_eq!(room.valley.fragments.facets_earned, MAX_FACETS);
}

#[test]
fn pa_all_48_nodes_eggs_all_12_and_shortline_outcomes() {
    // B6: trigger, cool, and restore all 48 PA nodes.
    let mut room = Room::new(3);
    let keys: Vec<AnchorId> = DISTRICTS
        .iter()
        .flat_map(|d| d.walking_loop.into_iter())
        .collect();
    assert_eq!(keys.len(), 48);
    for (i, &src) in keys.iter().enumerate() {
        let dst = keys[(i + 1) % keys.len()];
        assert!(room.valley.secrets.trigger_pa(src, dst, 2));
        assert!(!room.valley.secrets.trigger_pa(src, dst, 2));
    }
    let _ = room.tick(Frame::default());
    let _ = room.tick(Frame::default());
    let restored = Room::restore(3, &room.checkpoint(false).expect("save")).expect("restore");
    for (i, &src) in keys.iter().enumerate() {
        let dst = keys[(i + 1) % keys.len()];
        let key = SecretsState::anchor_key(src);
        assert!(!restored.valley.secrets.pa_nodes[&key].needle_warm);
        assert_eq!(restored.valley.secrets.crowd_destination(src), Some(dst));
    }

    // Premature next_visit does not flip Tavi boot flag; all 12 eggs reach Solved after required steps.
    let mut s = SecretsState::default();
    s.on_next_visit();
    assert!(!s.tavi_turned_boot_backward);
    for d in DistrictId::ALL {
        let need = egg_required_steps(d);
        for step in 1..need {
            assert_eq!(s.advance_egg_step(d), ClueState::Untouched, "{d:?} {step}");
        }
        assert_eq!(s.advance_egg_step(d), ClueState::Solved, "{d:?} final");
        assert_eq!(s.advance_egg_step(d), ClueState::Solved, "{d:?} duplicate");
    }
    s.on_next_visit();
    assert!(s.tavi_turned_boot_backward);

    // B7: ShortLine W-E win, N-S win, and incomplete path.
    let incomplete = ShortLineGame::default();
    assert_eq!(incomplete.outcome(), None);
    // W->E: (0,0)[W,S] -> (1,0)[N,E] -> (1,1)[W,S] -> (2,1)[N,E] -> (2,2)[W,N] -> (1,2)[S,E]
    let we_path = ShortLineGame {
        board: [
            [ElbowRot::SW, ElbowRot::NE, ElbowRot::NE],
            [ElbowRot::NE, ElbowRot::SW, ElbowRot::ES],
            [ElbowRot::NE, ElbowRot::NE, ElbowRot::WN],
        ],
        ..Default::default()
    };
    assert!(we_path.has_west_east_path());
    assert_eq!(we_path.outcome(), Some(ShortLineOutcome::PlayerWestEast));
    // N->S: (0,0)[N,E] -> (0,1)[W,S] -> (1,1)[N,E] -> (1,2)[W,S] -> (2,2)[N,W] -> (2,1)[E,S]
    let ns_path = ShortLineGame {
        board: [
            [ElbowRot::NE, ElbowRot::SW, ElbowRot::NE],
            [ElbowRot::NE, ElbowRot::NE, ElbowRot::SW],
            [ElbowRot::NE, ElbowRot::ES, ElbowRot::WN],
        ],
        ..Default::default()
    };
    assert!(ns_path.has_north_south_path());
    assert_eq!(ns_path.outcome(), Some(ShortLineOutcome::BoNorthSouth));
}

#[test]
fn evacuation_manifests_all_routes_certs_and_reload() {
    use second_bell::registry::{
        CampaignFlags, Certificate, DecisionBranch, DecisionFlag, SideOutcome, SideStoryId,
    };
    use second_bell::systems::evacuation::{
        BoardingManifest, DepartureRoute, DepartureState, ManifestError, TOTAL_CARDS,
        canonical_roll, check_route_eligibility,
    };

    assert_eq!(canonical_roll().len(), TOTAL_CARDS);

    // Exercise all 8 LINE/BRAKE/WITNESS combinations across all 3 routes.
    for mask in 0u8..8 {
        let mut flags = CampaignFlags::default();
        flags.set_decision(
            DecisionFlag::Power,
            if mask & 1 == 0 {
                DecisionBranch::A
            } else {
                DecisionBranch::B
            },
        );
        if mask & 1 != 0 {
            flags.record_side_outcome(SideStoryId::new(9).unwrap(), SideOutcome::ChoiceA);
        }
        if mask & 2 != 0 {
            flags.record_side_outcome(SideStoryId::new(5).unwrap(), SideOutcome::ChoiceA);
        }
        if mask & 4 != 0 {
            flags.record_side_outcome(SideStoryId::new(8).unwrap(), SideOutcome::ChoiceA);
        }
        assert!(check_route_eligibility(DepartureRoute::TheList, &flags).is_ok());
        assert!(check_route_eligibility(DepartureRoute::TheSwap, &flags).is_ok());
        match check_route_eligibility(DepartureRoute::SecondBell, &flags) {
            Ok(()) => assert_eq!(mask, 7),
            Err(missing) => {
                assert_ne!(mask, 7);
                assert_eq!(missing.contains(&Certificate::Line), mask & 1 == 0);
                assert_eq!(missing.contains(&Certificate::Brake), mask & 2 == 0);
                assert_eq!(missing.contains(&Certificate::Witness), mask & 4 == 0);
            }
        }
    }

    // Validate all three canonical manifests strictly.
    for route in [
        DepartureRoute::TheList,
        DepartureRoute::TheSwap,
        DepartureRoute::SecondBell,
    ] {
        let m = BoardingManifest::for_route(route);
        assert_eq!(m.validate(), Ok(()));
    }

    // Reject duplicate, missing, overcapacity, and forbidden passenger manifests before mutation.
    let mut flags = CampaignFlags::default();
    flags.record_side_outcome(SideStoryId::new(9).unwrap(), SideOutcome::ChoiceA);
    flags.record_side_outcome(SideStoryId::new(5).unwrap(), SideOutcome::ChoiceA);
    flags.record_side_outcome(SideStoryId::new(8).unwrap(), SideOutcome::ChoiceA);
    let mut water = WaterWeatherState::default();
    let mut state = DepartureState::default();

    let mut dup = BoardingManifest::for_route(DepartureRoute::SecondBell);
    dup.train_bays[0][1] = dup.train_bays[0][0].clone();
    assert!(matches!(
        state.stamp(&dup, &mut flags, &water),
        Err(ManifestError::DuplicateCard(_))
    ));
    assert!(!flags.departure_committed);

    let mut over = BoardingManifest::for_route(DepartureRoute::TheList);
    over.train_bays[0].push("W01".into());
    assert!(matches!(
        state.stamp(&over, &mut flags, &water),
        Err(ManifestError::Overcapacity { .. })
    ));

    let mut lev = BoardingManifest::for_route(DepartureRoute::TheList);
    lev.train_bays[0][0] = "LEV".into();
    assert!(matches!(
        state.stamp(&lev, &mut flags, &water),
        Err(ManifestError::ForbiddenPassenger(_))
    ));

    // Cancel before stamp causes zero mutation.
    assert_eq!(state.cancel_before_stamp(), Ok(()));
    assert!(!flags.departure_committed);
    assert_eq!(state.committed_route, None);

    // Stamp SecondBell, serialize/reload between each of the 3 cable loads of 8,
    // verify power transfer flips west_road_winter_power_lost ONLY on SecondBell.
    let sb = BoardingManifest::for_route(DepartureRoute::SecondBell);
    water.complete_m11_lock();
    water.complete_m18_pump();
    let snap0 = state.stamp(&sb, &mut flags, &water).expect("stamp sb");
    assert!(!snap0.west_road_winter_power_lost);
    assert_eq!(
        state.cancel_before_stamp(),
        Err(ManifestError::AlreadyCommitted)
    );
    assert_eq!(
        state.stamp(&sb, &mut flags, &water),
        Err(ManifestError::AlreadyCommitted)
    );
    for load_idx in 1..=3 {
        let json = serde_json::to_string(&state).expect("ser");
        state = serde_json::from_str(&json).expect("de");
        let snap = state.advance_transfer(&water, &flags).expect("transfer");
        assert_eq!(state.completed_transfers, load_idx);
        assert!(snap.west_road_winter_power_lost);
        assert!(snap.cable_feed_transferred);
        assert!(snap.l_tide_low_m11);
        assert_eq!(snap.e4_pump_stage, 3);
    }
    assert_eq!(
        state.advance_transfer(&water, &flags),
        Err(ManifestError::TransferComplete)
    );

    // TheList never loses West Road winter power on transfer.
    let mut list_flags = CampaignFlags::default();
    let mut list_state = DepartureState::default();
    list_state
        .stamp(
            &BoardingManifest::for_route(DepartureRoute::TheList),
            &mut list_flags,
            &water,
        )
        .expect("stamp list");
    let list_snap = list_state
        .advance_transfer(&water, &list_flags)
        .expect("list xfer");
    assert!(!list_snap.west_road_winter_power_lost);
    assert!(!list_snap.cable_feed_transferred);
}

#[test]
fn fleet_flat_tire_and_float_test_modes() {
    let mut car = VehicleState::from_kind(DrivableKind::Hatchback);
    assert!(!car.repair_flat_tire());
    car.set_flat_tire(Some("left"));
    assert_eq!(car.flat_tire_side.as_deref(), Some("left"));
    assert!(car.repair_flat_tire());
    assert_eq!(car.flat_tire_side, None);

    // Float test timed vs untimed mode behavior & no repeat skiff name loss.
    let mut timed = FloatTestGame {
        untimed_mode: false,
        ..Default::default()
    };
    timed.toggle_gate(0);
    timed.toggle_gate(1);
    assert!(timed.run_cycle());
    assert_eq!(timed.step, 0);
    assert_eq!(timed.skiff_name(), Some("LOW BELL"));

    let mut untimed = FloatTestGame {
        untimed_mode: true,
        ..Default::default()
    };
    untimed.toggle_gate(0);
    untimed.toggle_gate(1);
    assert!(untimed.run_cycle());
    assert_eq!(untimed.step, 1);
    assert_eq!(untimed.skiff_name(), Some("LOW BELL"));
    untimed.replay();
    assert_eq!(untimed.skiff_name(), Some("LOW BELL"));
}
