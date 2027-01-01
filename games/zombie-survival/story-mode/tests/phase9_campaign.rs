//! Phase 9 (M33–M36, R09, STEWARD, SCOUT) campaign, 3x8 group routes, and handoff tests.
use second_bell::{
    phase9,
    registry::{CampaignFlags, DecisionBranch, DecisionFlag, SideOutcome, SideStoryId},
    systems::travel::Pose,
};

fn walk_phase9(alt: bool, flags: &mut CampaignFlags) -> phase9::Phase9State {
    let mut state = phase9::Phase9State::default();
    for stop in phase9::stops() {
        let use_alt = alt && stop.alt.is_some();
        let (x, z) = if use_alt {
            stop.other.as_ref().map_or((stop.x, stop.z), |o| (o.x, o.z))
        } else {
            (stop.x, stop.z)
        };
        let pose = Pose { x, z, yaw: 0. };
        // Out-of-reach attempt must be rejected.
        assert!(
            state
                .interact(
                    Pose {
                        x: x + 3.0,
                        z,
                        yaw: 0.
                    },
                    &stop.id,
                    use_alt,
                    flags
                )
                .is_none(),
            "out-of-reach accepted for {}",
            stop.id
        );
        assert!(
            state.interact(pose, &stop.id, use_alt, flags).is_some(),
            "failed stop {} (alt={use_alt})",
            stop.id
        );
        // Round-trip save persistence after every step.
        state = serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
    }
    state
}

#[test]
fn phase9_mission_metadata_and_dialogue_sanitization() {
    let missions = phase9::missions();
    assert_eq!(
        missions.iter().map(|m| m.id.number()).collect::<Vec<_>>(),
        [33, 34, 35, 36]
    );
    assert_eq!(
        missions
            .iter()
            .map(|m| m.target_minutes)
            .collect::<Vec<_>>(),
        [55, 65, 60, 60]
    );
    assert_eq!(missions[0].route, ["K4", "J2", "I2"]);
    assert_eq!(missions[1].choices[0].flag, Some(DecisionFlag::Steward));
    assert_eq!(missions[3].choices[0].flag, Some(DecisionFlag::Scout));
    assert_eq!(missions[3].route, ["B4", "C1", "C3"]);
    for pair in missions.windows(2) {
        assert_eq!(pair[1].prerequisites, [pair[0].id]);
    }
    assert!(
        phase9::dialogue_script()
            .iter()
            .all(|l| !l.speaker.contains(',') && !l.text.contains('['))
    );
}

#[test]
fn phase9_handoff_no_optional_jobs_and_warm_dark_shelter_paths() {
    let mut flags = CampaignFlags::default();
    flags.set_decision(DecisionFlag::Power, DecisionBranch::A);
    flags.set_decision(DecisionFlag::Names, DecisionBranch::B);
    let st = walk_phase9(true, &mut flags);

    assert_eq!(
        st.m33_power_path.as_deref(),
        Some("clinic_lit_shutter_strip")
    );
    assert!(st.crossing_replayed && st.hooded_lamp_granted && st.volunteer_overlay_unlocked);
    assert_eq!(st.snags_cut, 3);
    assert!(st.noise_trap_perimeter && st.ridge_store_granted);
    assert_eq!(
        flags.decision(DecisionFlag::Steward),
        Some(DecisionBranch::B)
    );
    assert_eq!(st.horns_aimed, 3);
    assert!(st.horn_realigned_below && st.r09_return_path_intact);
    assert!(st.master_override_discovered && st.m39_diversion_earned);
    assert_eq!(flags.decision(DecisionFlag::Scout), Some(DecisionBranch::B));
    assert_eq!(st.m36_names_mode.as_deref(), Some("quiet_staging_room"));
    assert!(st.service_landing_fallback && st.token_punched);
    assert_eq!(st.residents_counted, 24);
    assert_eq!(st.group_routes.len(), 3);
    assert_eq!(st.group_routes.iter().map(|g| g.count).sum::<u8>(), 24);
    assert_eq!(st.group_routes[1].route, "service_landing");

    // Fallbacks when no side stories completed.
    assert_eq!(st.s01_check.as_deref(), Some("carry_long_way"));
    assert_eq!(st.s02_check.as_deref(), Some("exposed_road"));
    assert_eq!(
        st.s16_check.as_deref(),
        Some("carry_last_crates_switchback")
    );
    assert_eq!(st.s18_check.as_deref(), Some("do_both_repairs"));
    assert_eq!(st.s19_check.as_deref(), Some("follow_gap_indicators"));
    assert_eq!(st.s20_check.as_deref(), Some("test_both_sources"));
    assert_eq!(st.s08_check.as_deref(), Some("guide_all_three_groups"));
    assert_eq!(st.s17_check.as_deref(), Some("ordinary_formation"));
    assert_eq!(st.s21_check.as_deref(), Some("winding_kitchen_route"));
}

#[test]
fn phase9_handoff_with_all_optional_jobs_and_primary_branches() {
    let mut flags = CampaignFlags::default();
    flags.set_decision(DecisionFlag::Power, DecisionBranch::B);
    flags.set_decision(DecisionFlag::Names, DecisionBranch::A);
    for side_num in [1u8, 2, 8, 16, 17, 18, 19, 20, 21] {
        flags.record_side_outcome(SideStoryId::new(side_num).unwrap(), SideOutcome::ChoiceA);
    }
    let st = walk_phase9(false, &mut flags);

    assert_eq!(
        st.m33_power_path.as_deref(),
        Some("market_cold_door_packet")
    );
    assert_eq!(
        flags.decision(DecisionFlag::Steward),
        Some(DecisionBranch::A)
    );
    assert_eq!(flags.decision(DecisionFlag::Scout), Some(DecisionBranch::A));
    assert_eq!(
        st.m36_names_mode.as_deref(),
        Some("public_memorial_escort_crowd")
    );
    assert_eq!(st.s01_check.as_deref(), Some("patient_walks_drill_route"));
    assert_eq!(st.s02_check.as_deref(), Some("roof_crossing_open"));
    assert_eq!(st.s16_check.as_deref(), Some("brake_certificate_governor"));
    assert_eq!(st.s18_check.as_deref(), Some("winter_infirmary_ready"));
    assert_eq!(st.s19_check.as_deref(), Some("line_certificate_circuit"));
    assert_eq!(st.s20_check.as_deref(), Some("false_horn_marked"));
    assert_eq!(st.s08_check.as_deref(), Some("witness_certificate_yara"));
    assert_eq!(st.s17_check.as_deref(), Some("scouts_shorter_high_route"));
    assert_eq!(st.s21_check.as_deref(), Some("dry_staff_passage"));
    assert!(st.r09_return_path_intact && st.m39_diversion_earned && st.token_punched);
    assert_eq!(st.residents_counted, 24);
    assert_eq!(st.group_routes[0].route, "bed_sheets");
    assert_eq!(st.group_routes[1].route, "balcony");
    assert_eq!(st.group_routes[2].route, "sinks");
}
