//! Phase 2 and Phase 3 exit tests and system verification against Second-Bell-Equipment-Atlas.md.

use second_bell::systems::ValleyWorldState;
use second_bell::systems::fleet::{
    C4_BASKET_SIZE_M, DRIVABLE_STATS, FLEET_ASSIGNMENTS, HornOutcome, StartFailure, VehicleState,
    WEST_ROAD_HATCHBACK_LOCAL_XZ,
};
use second_bell::systems::fragments::{
    CollectOutcome, FRAGMENT_SITES, FragmentHuntState, MAX_FACETS,
};
use second_bell::systems::minigames::{
    ElbowRot, FloatTestGame, ShortLineGame, ShortLineOutcome, TapSymbol, TwoTapsGame,
};
use second_bell::systems::secrets::{ClueState, EASTER_EGGS, SECRETS, SecretsState};
use second_bell::systems::terrain::{
    DATUM_L2_TIDE_M, district_elevation, grade_percent, is_vehicle_grade_legal, widths_m,
};
use second_bell::systems::water_weather::{SpillStage, WaterDepth, WaterWeatherState, WeatherLook};
use second_bell::systems::wildlife::{WILDLIFE, WildlifeState};
use second_bell::valley::atlas::{DISTRICTS, LANDMARKS, OUTPOSTS, landmark, outpost};
use second_bell::valley::cottage::{
    COTTAGE_DEPTH_M, COTTAGE_WIDTH_M, CottageChoice, CottageRoom, CottageState, MeterOwner,
};
use second_bell::valley::homes::{
    HOMES, HomeCondition, clearance, clears_footprint, homes_in_district,
};
use second_bell::valley::routes::{
    FOOT_SPEED_PRACTICAL_MPS, FOOT_SPEED_STRAIGHT_MPS, RAIL_CART_BASE_STOPS,
    RAIL_CART_EXTENDED_STOPS, SKIFF_MOORINGS, TransferContext, TransferResult, TravelMode,
    all_cross_district_edges, all_edges_have_powerless_return, request_transfer,
    test_car_evacuation_ready,
};
use second_bell::valley::streaming::{
    SECTOR_COLS, SECTOR_ROWS, SavedCrowd, SectorCoord, SectorPinReason, StreamingWindow,
    TOTAL_SECTORS,
};
use second_bell::valley::{
    AnchorId, CLINIC_DOOR_LOCAL_Z_M, DistrictId, KmCoord, SECTOR_07_AREA_KM2, SECTOR_07_CENTER_KM,
    SECTOR_07_EQUIVALENT_COUNT, SECTOR_07_PAD_KM, VALLEY_RESERVED_AREA_KM2,
    VALLEY_TARGET_TRAVERSABLE_KM2, VALLEY_TOTAL_AREA_KM2, WEST_ROAD_CLINIC_KM, WEST_ROAD_SPAWN_KM,
};

#[test]
fn p2_01_valley_geometry_and_sector_07_alignment() {
    assert_eq!(VALLEY_TOTAL_AREA_KM2, 48.0);
    assert_eq!(VALLEY_RESERVED_AREA_KM2, 6.0);
    assert_eq!(VALLEY_TARGET_TRAVERSABLE_KM2, 42.0);
    assert_eq!(SECTOR_07_EQUIVALENT_COUNT, 1875);
    assert!((SECTOR_07_AREA_KM2 * f64::from(SECTOR_07_EQUIVALENT_COUNT) - 48.0).abs() < 1e-6);

    assert_eq!(
        SECTOR_07_CENTER_KM,
        KmCoord {
            east: 1.0,
            north: 1.0
        }
    );
    assert_eq!(
        SECTOR_07_PAD_KM,
        KmCoord {
            east: 1.0,
            north: 1.0
        }
    );
    assert_eq!(
        WEST_ROAD_SPAWN_KM,
        KmCoord {
            east: 0.944,
            north: 0.964
        }
    );
    assert_eq!(
        WEST_ROAD_CLINIC_KM,
        KmCoord {
            east: 0.959,
            north: 0.959
        }
    );
    assert_eq!(CLINIC_DOOR_LOCAL_Z_M, [36.0, 46.0]);

    let spawn = KmCoord::from_sector_07_local(-56.0, 36.0);
    assert!((spawn.east - WEST_ROAD_SPAWN_KM.east).abs() < 1e-9);
    assert!((spawn.north - WEST_ROAD_SPAWN_KM.north).abs() < 1e-9);
    let (lx, lz) = spawn.to_sector_07_local();
    assert!((lx + 56.0).abs() < 1e-6);
    assert!((lz - 36.0).abs() < 1e-6);
    assert_eq!(spawn.district(), Some(DistrictId::I));
}

#[test]
fn p2_02_and_p2_03_districts_landmarks_and_outposts() {
    assert_eq!(DISTRICTS.len(), 12);
    assert_eq!(LANDMARKS.len(), 48);
    assert_eq!(OUTPOSTS.len(), 12);

    // Every district has 4 landmarks, 1 refuge, valid 1-2-3-4-1 loop and 1-3 shortcut.
    for d in &DISTRICTS {
        assert_eq!(d.walking_loop.len(), 4);
        assert_eq!(d.shortcut, (AnchorId::new(d.id, 1), AnchorId::new(d.id, 3)));
        assert!(landmark(d.refuge).unwrap().is_refuge);
        let op = outpost(d.outpost).unwrap();
        assert!(op.coord().in_bounds(), "outpost {:?} out of bounds", op.id);
    }

    // Every landmark lies strictly inside its own 2x2 km district.
    for lm in &LANDMARKS {
        assert!(lm.coord.in_bounds());
        assert_eq!(
            lm.coord.district(),
            Some(lm.id.district),
            "landmark {:?} wrong district",
            lm.id
        );
        assert!(lm.p7_source.starts_with("BLDG_"));
    }

    // Spot-check exact coordinates from atlas.
    assert_eq!(
        landmark(AnchorId::new(DistrictId::I, 1)).unwrap().coord,
        WEST_ROAD_CLINIC_KM
    );
    assert_eq!(
        landmark(AnchorId::new(DistrictId::I, 2)).unwrap().coord,
        SECTOR_07_PAD_KM
    );
    assert_eq!(
        landmark(AnchorId::new(DistrictId::D, 4)).unwrap().coord,
        KmCoord {
            east: 6.62,
            north: 4.65
        }
    );
}

#[test]
fn p2_04_cross_district_routes_and_travel_guards() {
    assert_eq!(all_cross_district_edges().count(), 18);
    assert!(all_edges_have_powerless_return());
    assert_eq!(FOOT_SPEED_STRAIGHT_MPS, 4.7);
    assert_eq!(FOOT_SPEED_PRACTICAL_MPS, 3.0);
    assert_eq!(RAIL_CART_BASE_STOPS.len(), 3);
    assert_eq!(RAIL_CART_EXTENDED_STOPS.len(), 5);
    assert_eq!(SKIFF_MOORINGS.len(), 4);

    let mut ctx = TransferContext {
        active_pursuit: true,
        ..Default::default()
    };
    // Pursuit, escort, and pinned block transfer.
    assert!(matches!(
        request_transfer(
            TravelMode::Foot,
            AnchorId::new(DistrictId::I, 1),
            AnchorId::new(DistrictId::I, 4),
            1000.0,
            &ctx
        ),
        TransferResult::Blocked(_)
    ));
    ctx.active_pursuit = false;
    ctx.loaded_escort = true;
    assert!(matches!(
        request_transfer(
            TravelMode::Foot,
            AnchorId::new(DistrictId::I, 1),
            AnchorId::new(DistrictId::I, 4),
            1000.0,
            &ctx
        ),
        TransferResult::Blocked(_)
    ));
    ctx.loaded_escort = false;
    ctx.player_pinned = true;
    assert!(matches!(
        request_transfer(
            TravelMode::Foot,
            AnchorId::new(DistrictId::I, 1),
            AnchorId::new(DistrictId::I, 4),
            1000.0,
            &ctx
        ),
        TransferResult::Blocked(_)
    ));
    ctx.player_pinned = false;

    // Rail cart unlocks after M06 for K2-J1-I2 and extends to L2/H1 after M12.
    ctx.completed_missions = 5;
    assert!(matches!(
        request_transfer(
            TravelMode::RailCart,
            AnchorId::new(DistrictId::K, 2),
            AnchorId::new(DistrictId::I, 2),
            4000.0,
            &ctx
        ),
        TransferResult::Blocked(_)
    ));
    ctx.completed_missions = 6;
    assert!(matches!(
        request_transfer(
            TravelMode::RailCart,
            AnchorId::new(DistrictId::K, 2),
            AnchorId::new(DistrictId::I, 2),
            4000.0,
            &ctx
        ),
        TransferResult::Approved {
            dialogue_lines: 2,
            skippable_after_boarding: true,
            ..
        }
    ));
    assert!(matches!(
        request_transfer(
            TravelMode::RailCart,
            AnchorId::new(DistrictId::K, 2),
            AnchorId::new(DistrictId::L, 2),
            2000.0,
            &ctx
        ),
        TransferResult::Blocked(_)
    ));
    ctx.completed_missions = 12;
    assert!(matches!(
        request_transfer(
            TravelMode::RailCart,
            AnchorId::new(DistrictId::K, 2),
            AnchorId::new(DistrictId::L, 2),
            2000.0,
            &ctx
        ),
        TransferResult::Approved { .. }
    ));

    // Scheduled transfer requires M32 + both visited refuges.
    ctx.completed_missions = 32;
    ctx.origin_visited = true;
    ctx.dest_visited = false;
    assert!(matches!(
        request_transfer(
            TravelMode::ScheduledTransfer,
            AnchorId::new(DistrictId::I, 1),
            AnchorId::new(DistrictId::D, 1),
            6000.0,
            &ctx
        ),
        TransferResult::Blocked(_)
    ));
    ctx.dest_visited = true;
    assert!(matches!(
        request_transfer(TravelMode::ScheduledTransfer, AnchorId::new(DistrictId::I, 1), AnchorId::new(DistrictId::D, 1), 6000.0, &ctx),
        TransferResult::Approved { daylight_seconds, .. } if (daylight_seconds - 600.0).abs() < 1e-6
    ));

    assert!(matches!(
        request_transfer(
            TravelMode::ScheduledTransfer,
            AnchorId::new(DistrictId::I, 2),
            AnchorId::new(DistrictId::D, 1),
            6000.0,
            &ctx
        ),
        TransferResult::Blocked(_)
    ));

    // Test car evacuation requires all 3 safety conditions.
    assert!(!test_car_evacuation_ready([true, true, false]));
    assert!(test_car_evacuation_ready([true, true, true]));
}

#[test]
fn p2_05_streaming_sectors_and_crowd_persistence() {
    assert_eq!(SECTOR_COLS, 32);
    assert_eq!(SECTOR_ROWS, 24);
    assert_eq!(TOTAL_SECTORS, 768);

    let mut sw = StreamingWindow::default();
    let center = KmCoord {
        east: 2.5,
        north: 2.5,
    };
    sw.update(center, (4.0, 0.0));
    assert_eq!(sw.live.len(), 9);
    assert_eq!(sw.preview.len(), 2);

    let ahead = *sw.preview.first().unwrap();
    sw.pin(ahead, SectorPinReason::ActivePursuit);
    assert!(sw.live.contains(&ahead) && !sw.preview.contains(&ahead));
    sw.update(center, (4.0, 0.0));
    assert!(sw.live.is_disjoint(&sw.preview));
    sw.unpin(ahead, SectorPinReason::ActivePursuit);

    let pinned_sec = SectorCoord::from_km(center).unwrap();
    sw.pin(pinned_sec, SectorPinReason::OccupiedVehicle);
    sw.update(
        KmCoord {
            east: 6.5,
            north: 5.5,
        },
        (0.0, 0.0),
    );
    assert!(sw.live.contains(&pinned_sec));
    assert!(!sw.try_unload(pinned_sec));
    sw.unpin(pinned_sec, SectorPinReason::OccupiedVehicle);
    assert!(sw.try_unload(pinned_sec));

    sw.record_crowd(SavedCrowd {
        count: 14,
        kind: "walker".into(),
        destination: KmCoord {
            east: 1.0,
            north: 1.0,
        }
        .into(),
        last_crossing_tick: 1200,
    });
    assert_eq!(sw.saved_crowds.len(), 1);
}

#[test]
fn p2_06_and_p2_08_all_72_homes_and_exit_checks() {
    assert_eq!(HOMES.len(), 72);
    assert_eq!(clearance::EXITS_PER_OCCUPIED_FLOOR, 2);
    assert_eq!(clearance::PLAYER_RADIUS_M, 0.43);

    for d in DistrictId::ALL {
        let ds: Vec<_> = homes_in_district(d).collect();
        assert_eq!(ds.len(), 6);
        assert_eq!(
            ds.iter()
                .filter(|h| h.condition == HomeCondition::Authored)
                .count(),
            1
        );
        assert_eq!(
            ds.iter()
                .filter(|h| h.condition == HomeCondition::Adapted)
                .count(),
            3
        );
        assert_eq!(
            ds.iter()
                .filter(|h| h.condition == HomeCondition::Damaged)
                .count(),
            2
        );
        let op = outpost(AnchorId::new(d, 5)).unwrap();
        for h in ds {
            assert!(h.coord().in_bounds(), "home {} out of bounds", h.id);
            assert!(h.offset_m >= 90.0 && h.offset_m <= 180.0);
            assert!(
                clears_footprint(h, op.coord(), 12.0),
                "home {} overlaps outpost {:?}",
                h.id,
                op.id
            );
            let parent = landmark(h.near).unwrap();
            assert!(
                clears_footprint(h, parent.coord, 12.0),
                "home {} overlaps parent anchor {:?}",
                h.id,
                h.near
            );
            assert!(
                is_vehicle_grade_legal(0.0, 5.0, h.offset_m),
                "home {} offset grade exceeds 10%",
                h.id
            );
        }
    }

    // Verify all 48 anchor entry/alternate-exit loops declare two routes ("or").
    assert_eq!(LANDMARKS.len(), 48);
    for lm in &LANDMARKS {
        assert!(
            lm.access.contains(" or "),
            "landmark {:?} missing alternate exit: {}",
            lm.id,
            lm.access
        );
    }

    // Walk all 12 district circuits in reverse (4->3->2->1->4) and verify valid coords.
    for d in &DISTRICTS {
        for &a in d.walking_loop.iter().rev() {
            assert!(landmark(a).unwrap().coord.in_bounds());
        }
    }
}

#[test]
fn p2_07_denis_cottage_i4_prototype_and_tableau() {
    assert_eq!(COTTAGE_WIDTH_M, 10.0);
    assert_eq!(COTTAGE_DEPTH_M, 12.0);
    assert_eq!(CottageRoom::ALL.len(), 9);

    let mut c = CottageState::default();
    c.apply_choice(CottageChoice::Porch { quiet_knock: false });
    c.apply_choice(CottageChoice::Kitchen { quiet_ladle: false });
    c.apply_choice(CottageChoice::SittingRoom {
        quiet_volume: false,
    });
    c.apply_choice(CottageChoice::Stair { quiet_step: false });
    c.apply_choice(CottageChoice::Bedroom {
        return_meter: false,
    });
    c.mark_deni_return();

    assert!(!c.latch_intact);
    assert!(c.sleeper_alerted);
    assert!(c.answering_call_triggered);
    assert!(c.upstairs_watcher_lured);
    assert_eq!(c.meter_owner, MeterOwner::BorrowedByLev);
    assert!(c.shortcut_revealed_early);

    let t = c.final_tableau();
    assert!(!t.receiver_finished);
    assert!(t.handwritten_iou);
    assert!(t.door_needs_repair);
    assert!(t.fresh_boot_prints);
}

#[test]
fn p3_01_terrain_datum_widths_and_grade_limits() {
    assert_eq!(DATUM_L2_TIDE_M, 0.0);
    assert_eq!(district_elevation(DistrictId::L).low_m, 0.0);
    assert_eq!(district_elevation(DistrictId::I).low_m, 18.0);
    assert_eq!(district_elevation(DistrictId::J).low_m, 15.0);
    assert_eq!(district_elevation(DistrictId::K).low_m, 9.0);
    assert_eq!(district_elevation(DistrictId::H).low_m, 32.0);
    assert_eq!(district_elevation(DistrictId::E).low_m, 52.0);
    assert_eq!(district_elevation(DistrictId::E).high_m, 120.0);
    assert_eq!(district_elevation(DistrictId::A).low_m, 160.0);
    assert_eq!(district_elevation(DistrictId::A).high_m, 225.0);
    assert_eq!(district_elevation(DistrictId::B).low_m, 210.0);
    assert_eq!(district_elevation(DistrictId::C).low_m, 152.0);
    assert_eq!(district_elevation(DistrictId::D).low_m, 166.0);
    assert_eq!(widths_m::TWO_WAY_ASPHALT, 6.0);
    assert_eq!(widths_m::SERVICE_LANE, 3.5);
    assert_eq!(widths_m::FOOTPATH, 2.0);
    assert_eq!(widths_m::BRIDGE_PANEL, 4.0);
    assert!((grade_percent(0.0, 8.0, 100.0) - 8.0).abs() < 1e-9);
    assert!(is_vehicle_grade_legal(0.0, 8.0, 100.0));
    assert!(!is_vehicle_grade_legal(0.0, 15.0, 100.0));
}

#[test]
fn p3_02_water_weather_and_pool_lake_isolation() {
    assert!(!WaterDepth::from_meters(0.3).must_holster());
    assert!(WaterDepth::from_meters(0.3).is_wading());
    assert!(WaterDepth::from_meters(1.5).must_holster());
    assert_eq!(WaterDepth::from_puddle_meters(0.4), WaterDepth::Shin);

    let mut ww = WaterWeatherState::default();
    ww.drain_c3_hotel_pool();
    assert!(ww.c3_pool_drained);
    assert!(
        ww.lake_vela_filled(),
        "pool drain must never drain Lake Vela"
    );

    ww.trigger_m24_spill_warning();
    ww.set_cosmetic_weather(WeatherLook::ColdMorning, false);
    assert_eq!(
        ww.spill_stage,
        SpillStage::Warning,
        "cosmetic weather must not change spill stage"
    );

    ww.complete_m11_lock();
    ww.complete_m18_pump();
    ww.complete_m39_still_lamps();
    assert!(ww.l_tide_low_m11);
    assert_eq!(ww.e4_pump_stage, 3);
    assert!(!ww.d_warning_lamps_on);
    assert_eq!(ww.spill_stage, SpillStage::Stilled);
}

#[test]
fn p3_03_wildlife_invariants() {
    assert_eq!(WILDLIFE.len(), 5);
    assert!(
        WILDLIFE
            .iter()
            .all(|w| !w.can_steal_prompt && !w.can_spawn_in_active_cue)
    );

    let mut ws = WildlifeState::default();
    assert!(!ws.may_spawn(true));
    assert!(ws.may_spawn(false));
    assert!(ws.trout_in_pool());
    ws.c3_pool_drained = true;
    assert!(!ws.trout_in_pool());
    ws.s15_completed = true;
    assert!(ws.dog_with_kim());
    ws.m35_started = true;
    assert!(ws.deer_cleared_route());
}

#[test]
fn p3_04_and_p3_05_fleet_and_west_road_hatchback() {
    assert_eq!(DRIVABLE_STATS.len(), 3);
    assert_eq!(FLEET_ASSIGNMENTS.len(), 17);
    assert_eq!(WEST_ROAD_HATCHBACK_LOCAL_XZ, (-59.5, 21.0));
    assert_eq!(C4_BASKET_SIZE_M, (3.6, 2.4));

    let mut car = VehicleState::default();
    assert_eq!(car.try_start(), Err(StartFailure::MissingKey));
    car.has_key = true;
    assert_eq!(car.press_horn(), HornOutcome::Sounded { radius_m: 80 });
    assert!(car.try_start().is_ok());

    // Battery exclusivity: moving to PA disables car horn & start.
    assert!(car.move_battery_to_pa());
    assert_eq!(car.press_horn(), HornOutcome::FlatClick);
    assert_eq!(car.try_start(), Err(StartFailure::DeadBattery));

    assert_eq!(car.pry_rear_hatch(), 20);
    assert!(car.hatch_latch_broken);
    assert!(car.break_side_glass("driver_side"));
    assert!(
        !car.break_side_glass("driver_side"),
        "no repeated smash reward"
    );
    car.apply_collision(50.0);
    assert!(!car.destroyed_by_explosion);
    assert_eq!(VehicleState::safe_exit(true, false), "other_front_seat");
    assert_eq!(VehicleState::safe_exit(true, true), "roof_hatch");
}

#[test]
fn p3_06_fragments_order_independent_and_empty_recess() {
    assert_eq!(FRAGMENT_SITES.len(), 9);
    let mut hunt = FragmentHuntState::default();
    // Collect out of order: R05 then R01 then R01 repeat.
    assert_eq!(
        hunt.collect(5),
        CollectOutcome::Collected {
            knock_unlocked: false,
            charge_set: None,
            facets_gained: 1
        }
    );
    assert_eq!(
        hunt.collect(1),
        CollectOutcome::Collected {
            knock_unlocked: true,
            charge_set: Some(100),
            facets_gained: 0
        }
    );
    assert_eq!(hunt.collect(1), CollectOutcome::EmptyRecess);
    assert!(hunt.is_empty_recess(1));

    for i in 2..=9 {
        hunt.collect(i);
    }
    assert_eq!(hunt.facets_earned, MAX_FACETS);
    assert_eq!(hunt.collect(9), CollectOutcome::EmptyRecess);
}

#[test]
fn p3_07_and_p3_08_pa_secrets_and_easter_eggs() {
    assert_eq!(SECRETS.len(), 12);
    assert_eq!(EASTER_EGGS.len(), 12);

    let mut s = SecretsState::default();
    s.init_west_road_pa();
    assert_eq!(s.pa_nodes.len(), 4);
    let i1 = AnchorId::new(DistrictId::I, 1);
    let i2 = AnchorId::new(DistrictId::I, 2);
    let i4 = AnchorId::new(DistrictId::I, 4);
    assert!(s.pa_nodes["I1"].is_refuge_threshold_box);
    assert_eq!(s.pa_nodes["I1"].wired_to, Some(i4));
    assert!(s.pa_nodes["I2"].facing_away_clockwise);
    assert!(s.pa_nodes["I3"].is_isolated_horn);
    assert!(s.pa_nodes["I4"].is_isolated_horn);

    // Warm needle blocks re-trigger until cooled; crowd destination stays preserved.
    assert!(s.trigger_pa(i1, i2, 60));
    assert!(!s.trigger_pa(i1, i4, 60));
    assert_eq!(s.crowd_destination(i1), Some(i2));
    s.cool_all_pa(30);
    assert!(s.pa_nodes["I1"].needle_warm);
    s.cool_all_pa(30);
    assert!(!s.pa_nodes["I1"].needle_warm);
    assert_eq!(s.crowd_destination(i1), Some(i2));

    assert!(!SecretsState::route_power_to_story_bell(
        1,
        AnchorId::new(DistrictId::D, 1)
    ));

    assert!(s.solve_secret(DistrictId::I));
    assert!(!s.solve_secret(DistrictId::I));
    assert_eq!(s.secret_state(DistrictId::I), ClueState::Solved);
    assert!(s.collect_secret(DistrictId::I));
    assert_eq!(s.secret_state(DistrictId::I), ClueState::Collected);

    assert!(s.trigger_egg(DistrictId::K));
    assert!(!s.trigger_egg(DistrictId::K));
}

#[test]
fn p3_09_three_audience_minigames() {
    let mut tt = TwoTapsGame::default();
    let pat = [TapSymbol::Short, TapSymbol::Long, TapSymbol::Short];
    assert!(
        !tt.submit_round(&[TapSymbol::Short], &[TapSymbol::Short]),
        "len < 2 invalid"
    );
    assert!(tt.submit_round(&pat, &pat));
    assert!(!tt.submit_round(&pat, &[TapSymbol::Short, TapSymbol::Short]));
    assert!(tt.submit_round(&pat, &pat));
    assert!(tt.submit_round(&pat, &pat));
    assert_eq!(tt.outcome(), Some(true));
    assert!(tt.cup_decorated);

    let mut tt_loss = TwoTapsGame::default();
    assert!(!tt_loss.submit_round(&pat, &[TapSymbol::Long, TapSymbol::Long]));
    assert!(!tt_loss.submit_round(&pat, &[TapSymbol::Long, TapSymbol::Long]));
    assert!(!tt_loss.submit_round(&pat, &pat));
    assert_eq!(tt_loss.outcome(), Some(false));

    // Short line: draw at 12 moves
    let mut sl = ShortLineGame::default();
    for _ in 0..12 {
        assert!(sl.rotate_tile(0, 0));
    }
    assert!(!sl.rotate_tile(0, 0));
    assert_eq!(sl.board[0][0], ElbowRot::NE);
    assert_eq!(sl.outcome(), Some(ShortLineOutcome::Draw));
    sl.finish_draw();
    assert!(sl.player_goes_first);

    // Short line: West-East player win stamps practice card
    // Valid elbow chain: (0,0) W->S, (1,0) N->E, (1,1) W->S, (2,1) N->E, (2,2) W->N, (1,2) S->E
    let mut sl_win = ShortLineGame {
        moves: 11,
        board: [
            [ElbowRot::SW, ElbowRot::NE, ElbowRot::NE],
            [ElbowRot::NE, ElbowRot::SW, ElbowRot::NE], // rotate (1,2) from NE to ES to exit E
            [ElbowRot::NE, ElbowRot::NE, ElbowRot::WN],
        ],
        ..Default::default()
    };
    assert_eq!(sl_win.outcome(), None);
    assert!(sl_win.rotate_tile(1, 2));
    assert!(!sl_win.is_draw());
    assert!(!sl_win.rotate_tile(0, 0));
    assert_eq!(sl_win.outcome(), Some(ShortLineOutcome::PlayerWestEast));
    assert!(sl_win.practice_card_stamped);

    // Float test: deterministic routing through gates [false,false] -> 1 match (lose); [true,true] -> 3 matches (win).
    let mut ft = FloatTestGame {
        untimed_mode: true,
        ..Default::default()
    };
    assert!(!ft.run_cycle());
    assert_eq!(ft.matched_floats, 1);
    assert!(ft.toggle_gate(0));
    assert!(ft.toggle_gate(1));
    assert!(ft.run_cycle());
    assert_eq!(ft.matched_floats, 3);
    assert!(ft.skiff_named);
    assert_eq!(ft.step, 2);
}

#[test]
fn p3_10_valley_world_state_round_trip() {
    let mut state = ValleyWorldState::new();
    state.cottage_i4.apply_choice(CottageChoice::Bedroom {
        return_meter: false,
    });
    state.water_weather.complete_m18_pump();
    state.west_road_car.move_battery_to_pa();
    state.fragments.collect(1);
    state.fragments.collect(4);
    state.secrets.solve_secret(DistrictId::A);

    let bytes = state.to_bytes().expect("serialize ValleyWorldState");
    let restored = ValleyWorldState::from_bytes(&bytes).expect("restore ValleyWorldState");
    assert_eq!(restored.cottage_i4.meter_owner, MeterOwner::BorrowedByLev);
    assert_eq!(restored.water_weather.e4_pump_stage, 3);
    assert_eq!(restored.west_road_car.press_horn(), HornOutcome::FlatClick);
    assert_eq!(restored.fragments.facets_earned, 1);
    assert_eq!(
        restored.secrets.secret_state(DistrictId::A),
        ClueState::Solved
    );
}
