//! End-to-end verification of all 40 Second Bell mission handoffs (M01–M40),
//! including recovery paths, S01–S24 downstream checks, and save/reload roundtrips.

use second_bell::{
    contracts::BossResolution,
    phase4, phase5, phase6, phase7, phase8, phase9, phase10,
    registry::{CampaignFlags, DecisionBranch, DecisionFlag, SideOutcome, SideStoryId, StormStage},
    systems::{
        ValleyWorldState,
        opening::{Opening, route},
        travel::Pose,
    },
    valley::{
        AnchorId,
        DistrictId::{A, C, K, L},
        atlas::landmark,
    },
};

fn pose(x: f64, z: f64) -> Pose {
    Pose { x, z, yaw: 0.0 }
}

fn roundtrip<T: serde::Serialize + serde::de::DeserializeOwned>(val: &T) -> T {
    let bytes = serde_json::to_vec(val).expect("serialize");
    serde_json::from_slice(&bytes).expect("deserialize")
}

#[test]
fn handoffs_m01_to_m12_states_recoveries_and_reloads() {
    let all = route();
    // Run alternate/recovery path so every recovery branch is verified.
    let mut op = Opening {
        dispatch_seen: true,
        ..Default::default()
    };
    while op.step < all.len() {
        let stop = &all[op.step];
        let use_alt = matches!(
            stop.id.as_str(),
            "hatch"
                | "garden"
                | "freezer"
                | "crossing"
                | "power"
                | "pipe"
                | "coach"
                | "points"
                | "dial"
                | "section2"
        );
        let failed = stop.id == "garden" || stop.id == "courier";
        let loc = match stop.id.as_str() {
            "hatch" if use_alt => pose(963.75, 960.5),
            "ledger" if op.alternate("ledger") => pose(3231.0, 1576.0),
            "fuse" if op.alternate("fuse") => pose(3685.0, 886.0),
            "key" if op.alternate("key") => pose(2350.0, 1203.0),
            _ => {
                let raw = serde_json::json!({ "step": op.step });
                let _ = raw;
                let json_files = [
                    include_str!("../opening.json"),
                    include_str!("../data/phase2/route.json"),
                    include_str!("../data/phase3/route.json"),
                ];
                let parsed: Vec<serde_json::Value> = json_files
                    .into_iter()
                    .flat_map(|s| serde_json::from_str::<Vec<serde_json::Value>>(s).unwrap())
                    .collect();
                let entry = &parsed[op.step];
                if use_alt && let Some(via) = entry.get("via") {
                    pose(via["x"].as_f64().unwrap(), via["z"].as_f64().unwrap())
                } else {
                    pose(entry["x"].as_f64().unwrap(), entry["z"].as_f64().unwrap())
                }
            }
        };
        let res = op.interact(loc, &stop.id, use_alt, failed);
        assert!(res.is_some(), "failed stop {}", stop.id);
        op = roundtrip(&op);
    }

    // M01
    assert!(op.inventory.contains(&"Pocket receiver".into()));
    assert!(op.inventory.contains(&"Dry cot".into()));
    assert!(op.horn_crowd_pos.is_some());
    // M02
    assert!(op.repair_lesson_heard);
    assert!(!op.stranded); // cleared by opening attic
    assert!(op.inventory.contains(&"Two-channel patch lead".into()));
    assert!(op.inventory.contains(&"Repair lesson (radio)".into()));
    // M03
    assert!(op.inventory.contains(&"Communal pantry".into()));
    assert!(op.inventory.contains(&"Field cooking".into()));
    assert!(op.inventory.contains(&"Shutter cover".into()));
    assert!(op.inventory.contains(&"Cool room exit".into()));
    assert!(op.inventory.contains(&"Ledger from till".into()));
    assert!(op.inventory.contains(&"Ration ledger".into()));
    // M04
    assert!(op.inventory.contains(&"Workshop key".into()));
    assert!(op.inventory.contains(&"Laundry drop recovery".into()));
    // M05
    assert!(op.first_tap_answered);
    assert!(op.inventory.contains(&"Pipe striker".into()));
    assert!(op.inventory.contains(&"Ticket office ladder".into()));
    assert!(op.inventory.contains(&"First tap answered".into()));
    // M06
    assert!(op.inventory.contains(&"Rail shuttle".into()));
    assert!(op.inventory.contains(&"Breacher case".into()));
    assert!(op.inventory.contains(&"North loop tug".into()));
    assert!(op.inventory.contains(&"Empty car sockets evidence".into()));
    // M07
    assert!(op.inventory.contains(&"Switch key".into()));
    assert!(op.inventory.contains(&"Dropped route punch".into()));
    assert!(op.inventory.contains(&"Seat refused (Lev)".into()));
    // M08
    assert_eq!(op.lever_positions.get("points"), Some(&true));
    assert_eq!(op.lever_positions.get("lever"), Some(&false));
    assert!(op.inventory.contains(&"Yard refuge".into()));
    assert!(op.inventory.contains(&"Freight travel".into()));
    // M09
    assert!(op.inventory.contains(&"Fixed moorings".into()));
    // M10
    assert!(op.inventory.contains(&"Boat never moved".into()));
    assert!(op.inventory.contains(&"Line launcher".into()));
    // M11
    assert!(op.inventory.contains(&"Lock refuge".into()));
    assert!(op.inventory.contains(&"Low-water shortcuts".into()));
    assert!(op.inventory.contains(&"Stamped truck lamp".into()));
    assert!(op.inventory.contains(&"Broken float read from stairs".into()));
    // M12
    assert!(op.inventory.contains(&"Inspection walkway used".into()));
    assert!(op.inventory.contains(&"Saye’s stamp · day before flood".into()));

    // M08 perch recovery preserves lever positions, M09 nearest pier keeps cargo, M10 engine room flag.
    let mut world = ValleyWorldState::new();
    world.travel.opening = op;
    world.travel.player = pose(5640.0, 940.0);
    assert!(world.recover_crossing(8));
    assert_eq!(world.travel.player.x, 5627.0);
    assert_eq!(world.travel.player.z, 923.0);
    assert_eq!(world.travel.opening.lever_positions.get("lever"), Some(&false));

    let l2 = landmark(AnchorId::new(L, 2)).unwrap().coord;
    world.travel.player = pose(l2.east * 1000.0 + 3.0, l2.north * 1000.0 + 30.0);
    assert!(world.recover_crossing(10));
    assert!(world.travel.opening.engine_room_recovery);
    assert!(
        world
            .travel
            .opening
            .inventory
            .contains(&"Dry engine room recovery".into())
    );

    let l3 = landmark(AnchorId::new(L, 3)).unwrap().coord;
    world.travel.player = pose(l3.east * 1000.0, l3.north * 1000.0 - 10.0);
    assert_eq!(world.recover_beached_skiff(9), Some("L3"));
    assert!(
        world
            .travel
            .opening
            .inventory
            .contains(&"Sealed transfer book".into())
    );
}

#[test]
fn handoffs_m13_to_m28_states_s_checks_and_reloads() {
    let mut flags = CampaignFlags::default();
    flags.record_side_outcome(SideStoryId::new(4).unwrap(), SideOutcome::ChoiceA);
    flags.record_side_outcome(SideStoryId::new(13).unwrap(), SideOutcome::ChoiceB);
    flags.record_side_outcome(SideStoryId::new(15).unwrap(), SideOutcome::ChoiceA);
    // Skipped S09 & S10 must NOT count as checked/resolved!
    flags.record_side_outcome(SideStoryId::new(9).unwrap(), SideOutcome::Skipped);
    flags.record_side_outcome(SideStoryId::new(10).unwrap(), SideOutcome::Skipped);

    // Phase 4 (M13–M16)
    let mut p4 = phase4::Phase4State::default();
    for stop in phase4::stops() {
        let alt = matches!(
            stop.id.as_str(),
            "press_wheel" | "ana_call" | "usher_boss" | "names_choice"
        );
        let (x, z) = if alt || p4.uses_alternate(&stop.id) {
            stop.other.as_ref().map_or((stop.x, stop.z), |o| (o.x, o.z))
        } else {
            (stop.x, stop.z)
        };
        assert!(
            p4.interact(pose(x, z), &stop.id, alt, &mut flags, Some(BossResolution::Contained))
                .is_some(),
            "p4 failed {}",
            stop.id
        );
        p4 = roundtrip(&p4);
    }
    assert!(p4.carbon_copies_unlocked && p4.jammed_press_negative && p4.bela_countermark_recognized);
    assert!(p4.remote_pa_routing_unlocked && p4.dropped_call_spool_used && p4.ana_confirmed_alive);
    assert!(p4.s04_check.as_deref() == Some("ChoiceA") && p4.public_seat_board_unlocked);
    assert!(p4.s13_check.as_deref() == Some("ChoiceB"));
    assert_eq!(p4.witness_statements.len(), 2);
    assert!(p4.hearing_restarted_from_last_witness);
    assert_eq!(p4.crowd_response.as_deref(), Some("suspicious_silence"));
    assert!(p4.service_rifle_unlocked && p4.gallery_access_plan_unlocked);

    // Phase 5 (M17–M20)
    let mut p5 = phase5::Phase5State::default();
    for stop in phase5::stops() {
        let alt = matches!(
            stop.id.as_str(),
            "sleepers_trail" | "cradle_ride" | "service_galleries" | "rigger_boss"
        );
        let (x, z) = if alt {
            stop.other.as_ref().map_or((stop.x, stop.z), |o| (o.x, o.z))
        } else {
            (stop.x, stop.z)
        };
        assert!(
            p5.interact(pose(x, z), &stop.id, alt, Some(BossResolution::Evaded))
                .is_some(),
            "p5 failed {}",
            stop.id
        );
        if stop.id == "rigger_boss" {
            p5.check_s15(&flags);
        }
        p5 = roundtrip(&p5);
    }
    assert!(p5.survey_lens_unlocked && p5.quarry_rim_route_unlocked && p5.scree_handrail_retreat && p5.rain_chalk_revealed);
    assert!(p5.lift_shortcut_unlocked && p5.tipped_cradle_escape_ladder && p5.ana_hand_line_instructed);
    assert!(p5.supply_hatch_secured && p5.soup_tin_trail_revealed && p5.dinner_count == 24);
    assert_eq!(p5.s15_check.as_deref(), Some("ChoiceA"));
    assert!(p5.safety_net_used && p5.workers_upstairs_unlocked && !p5.radio_with_kim);

    // Phase 6 (M21–M24)
    let mut p6 = phase6::Phase6State::default();
    for stop in phase6::stops() {
        let alt = matches!(stop.id.as_str(), "cable_station_seat" | "splice_phrase" | "infirmary_supplies");
        let (x, z) = if alt || p6.uses_alternate(&stop.id) {
            stop.other.as_ref().map_or((stop.x, stop.z), |o| (o.x, o.z))
        } else {
            (stop.x, stop.z)
        };
        assert!(
            p6.interact(pose(x, z), &stop.id, alt, &mut flags, Some(BossResolution::Contained))
                .is_some(),
            "p6 failed {}",
            stop.id
        );
        p6 = roundtrip(&p6);
    }
    assert!(p6.master_spool_obtained && p6.ana_clear_question_heard && p6.sandbag_used);
    assert!(p6.sal_duplicate_preserved && p6.remote_booth_used && p6.route_instruction.is_some());
    assert!(p6.emergency_shore_descent_unlocked && p6.railway_safe_departure_window && p6.flood_overlay_active);
    assert!(p6.model_wall_relief_seen && p6.ana_way_out_asked && p6.descent_gear_issued);
    assert_eq!(flags.storm, StormStage::SpillWarning);

    // Phase 7 (M25–M28)
    let mut p7 = phase7::Phase7State::default();
    for stop in phase7::stops() {
        let (x, z) = (stop.x, stop.z);
        assert!(
            p7.interact(pose(x, z), &stop.id, false, &mut flags, Some(BossResolution::Contained))
                .is_some(),
            "p7 failed {}",
            stop.id
        );
        p7 = roundtrip(&p7);
    }
    assert!(p7.crest_travel_unlocked && p7.failed_wheel_lower_controls_open);
    assert!(p7.temporary_rail_feed_secured && p7.shadow_running_fight_triggered && p7.bela_clinic_battery_reserved);
    assert!(!p7.s10_coats_checked && p7.s10_outcome.as_deref() == Some("Skipped"));
    assert!(p7.foundry_office_unlocked && p7.panicked_worker_heat_shield_saved);
    assert!(!p7.s09_crane_checked && p7.s09_outcome.as_deref() == Some("Skipped"));
    assert!(p7.hot_shop_traversable && p7.coil_carbine_unlocked && p7.saye_phone_revealed);
}

#[test]
fn handoffs_m29_to_m40_transfers_supervision_freeze_and_ending() {
    let mut flags = CampaignFlags::default();
    flags.set_decision(DecisionFlag::Steward, DecisionBranch::B); // Inez if no workers

    // Phase 8 (M29–M32)
    let mut p8 = phase8::Phase8State::default();
    for stop in phase8::stops() {
        let alt = stop.id == "tag_choice";
        let (x, z) = if alt || p8.uses_alternate(&stop.id) {
            stop.other.as_ref().map_or((stop.x, stop.z), |o| (o.x, o.z))
        } else {
            (stop.x, stop.z)
        };
        assert!(
            p8.interact(pose(x, z), &stop.id, alt, &mut flags, Some(BossResolution::Contained))
                .is_some(),
            "p8 failed {}",
            stop.id
        );
        p8 = roundtrip(&p8);
    }
    assert!(p8.family_delegate_sent && p8.tag_exhibit_retained);
    assert_eq!(p8.m30_tag_effect.as_deref(), Some("original_tag_on_hearing_table"));
    assert!(p8.coupling_permit_released && p8.delivery_hatch_open);
    assert!(p8.muster_point_set && p8.green_flag_fallback);
    assert!(p8.passenger_coach_intact && p8.winter_plans_shown && p8.final_timetable_unlocked);

    // Phase 9 (M33–M36)
    let mut p9 = phase9::Phase9State::default();
    for stop in phase9::stops() {
        assert!(
            p9.interact(pose(stop.x, stop.z), &stop.id, stop.id == "steward_choice", &mut flags)
                .is_some(),
            "p9 failed {}",
            stop.id
        );
        if stop.id == "steward_choice" {
            // Without workers remaining, selected steward (Inez = B) supervises rear guard.
            p9.assign_rear_guard(false, &flags);
            assert_eq!(p9.rear_guard_supervisor.as_deref(), Some("Inez"));
            // With workers remaining, Ana leads rear guard.
            p9.assign_rear_guard(true, &flags);
            assert_eq!(p9.rear_guard_supervisor.as_deref(), Some("Ana"));
        }
        p9 = roundtrip(&p9);
    }
    assert!(p9.bowl_safe_edge_marked && p9.m39_diversion_earned && p9.token_punched);

    // Travel unlocks: M32 ScheduledTransfer (K2->A3) and M37 CableStaging (K2->C4->A3).
    let mut world = ValleyWorldState::new();
    let k2 = landmark(AnchorId::new(K, 2)).unwrap().coord;
    let a3 = landmark(AnchorId::new(A, 3)).unwrap().coord;
    let c4 = landmark(AnchorId::new(C, 4)).unwrap().coord;
    world.travel.player = pose(k2.east * 1000.0, k2.north * 1000.0);
    assert!(!world.field_transfer("A3", 31, false));
    assert!(world.field_transfer("A3", 32, false));
    world.travel.player = pose(k2.east * 1000.0, k2.north * 1000.0);
    assert!(!world.field_transfer("C4", 36, false));
    assert!(world.field_transfer("C4", 37, false));
    world.travel.player = pose(c4.east * 1000.0, c4.north * 1000.0);
    assert!(world.field_transfer("A3", 37, false));
    let _ = a3;

    // Phase 10 (M37–M40)
    let mut p10 = phase10::Phase10State::default();
    for stop in phase10::stops() {
        assert!(
            p10.interact(
                pose(stop.x, stop.z),
                &stop.id,
                false,
                &mut flags,
                Some(BossResolution::Contained),
                p9.m39_diversion_earned,
            )
            .is_some(),
            "p10 failed {}",
            stop.id
        );
        if stop.id == "muster_plan_commit" {
            assert!(p10.protected_return_saved && p10.side_outcomes_frozen);
            assert!(p10.minimum_field_kit_issued && p10.escorts_on_standby);
            assert!(p10.committed_departure.is_none());
            // Side outcomes strictly frozen after M38D commitment!
            assert!(!flags.record_side_outcome(SideStoryId::new(1).unwrap(), SideOutcome::ChoiceA));
        }
        p10 = roundtrip(&p10);
    }
    assert!(p10.empty_test_car_retrievable && p10.staging_transfers_open);
    assert!(p10.choir.as_ref().unwrap().last_checkpoint.is_some());
    assert!(p10.escorted_return_started && p10.quiet_valley_committed);
    assert!(p10.doors_sealed_accessible && p10.ending_album.is_some());
}
