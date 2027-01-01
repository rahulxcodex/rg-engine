//! Phase 8 (M29–M32, R08, B07, TAG, CHAIR) campaign, branch matrix, and persistence tests.
use second_bell::{
    contracts::BossResolution,
    phase8,
    registry::{CampaignFlags, DecisionBranch, DecisionFlag, SideOutcome, SideStoryId},
    systems::travel::Pose,
};

fn walk_phase8(
    tag_alt: bool,
    chair_alt: bool,
    other_alt: bool,
    boss_res: BossResolution,
    flags: &mut CampaignFlags,
) -> phase8::Phase8State {
    let mut state = phase8::Phase8State::default();
    for stop in phase8::stops() {
        let use_alt = match stop.id.as_str() {
            "tag_choice" => tag_alt,
            "chair_choice" => chair_alt,
            _ => other_alt && stop.alt.is_some(),
        };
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
                    flags,
                    Some(boss_res)
                )
                .is_none(),
            "out-of-reach accepted for {}",
            stop.id
        );
        assert!(
            state
                .interact(pose, &stop.id, use_alt, flags, Some(boss_res))
                .is_some(),
            "failed stop {} (alt={use_alt})",
            stop.id
        );
        // Round-trip save persistence after every step.
        state = serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
    }
    state
}

#[test]
fn phase8_mission_metadata_and_dialogue_sanitization() {
    let missions = phase8::missions();
    assert_eq!(
        missions.iter().map(|m| m.id.number()).collect::<Vec<_>>(),
        [29, 30, 31, 32]
    );
    assert_eq!(
        missions
            .iter()
            .map(|m| m.target_minutes)
            .collect::<Vec<_>>(),
        [55, 65, 55, 65]
    );
    assert_eq!(missions[0].route, ["H1", "G4", "G3"]);
    assert_eq!(missions[0].choices[0].flag, Some(DecisionFlag::Tag));
    assert_eq!(missions[1].choices[0].flag, Some(DecisionFlag::Chair));
    assert_eq!(missions[3].route, ["K3", "K1", "K4"]);
    for pair in missions.windows(2) {
        assert_eq!(pair[1].prerequisites, [pair[0].id]);
    }
    assert!(
        phase8::dialogue_script()
            .iter()
            .all(|l| !l.speaker.contains(',') && !l.text.contains('['))
    );
}

#[test]
fn phase8_all_tag_chair_combinations_and_seat_resolution() {
    for tag_alt in [false, true] {
        for chair_alt in [false, true] {
            let mut flags = CampaignFlags::default();
            flags.set_decision(
                DecisionFlag::Voice,
                if tag_alt {
                    DecisionBranch::B
                } else {
                    DecisionBranch::A
                },
            );
            let st = walk_phase8(
                tag_alt,
                chair_alt,
                false,
                BossResolution::Contained,
                &mut flags,
            );
            assert_eq!(
                flags.decision(DecisionFlag::Tag),
                Some(if tag_alt {
                    DecisionBranch::B
                } else {
                    DecisionBranch::A
                })
            );
            assert_eq!(
                flags.decision(DecisionFlag::Chair),
                Some(if chair_alt {
                    DecisionBranch::B
                } else {
                    DecisionBranch::A
                })
            );
            assert_eq!(st.tag_guide_earned, !tag_alt);
            assert_eq!(st.tag_exhibit_retained, tag_alt);
            assert_eq!(
                st.seat_resolution.as_deref(),
                Some(phase8::SEAT_RESOLUTION_SUMMARY)
            );
            assert!(st.coupling_permit_released);
            assert_eq!(st.shelter_beds_numbered, 48);
            assert_eq!(st.overflow_name_slots, 24);
            assert!(st.final_timetable_unlocked && st.washout_coach_seen);
        }
    }
}

#[test]
fn phase8_crew_brake_modes_and_optional_job_handoff_parity() {
    // 1. Hand brake + NO optional jobs.
    let mut no_help = CampaignFlags::default();
    no_help.set_decision(DecisionFlag::Crew, DecisionBranch::A);
    let st_none = walk_phase8(false, false, true, BossResolution::Defeated, &mut no_help);
    assert_eq!(st_none.m32_brake_mode.as_deref(), Some("hand_brake_silent"));
    assert_eq!(st_none.s11_check.as_deref(), Some("two_occupied_landings"));
    assert_eq!(
        st_none.s12_check.as_deref(),
        Some("lev_demonstrates_mismatch")
    );
    assert_eq!(st_none.s14_check.as_deref(), Some("clerk_accepts_lev_only"));
    assert_eq!(st_none.s03_check.as_deref(), Some("lev_moves_cart_solo"));
    assert_eq!(st_none.s05_check.as_deref(), Some("close_both_manually"));
    assert_eq!(st_none.s06_check.as_deref(), Some("bo_audible_warning"));
    assert!(st_none.cut_line_carbon_order && st_none.alarm_hatch_used);
    assert!(st_none.volunteer_turned_back && st_none.test_wagon_uncoupled);
    assert_eq!(st_none.cart_route.as_deref(), Some("buses"));

    // 2. Powered switch + ALL available optional help + Market POWER bonus.
    let mut all_help = CampaignFlags::default();
    all_help.set_decision(DecisionFlag::Power, DecisionBranch::B);
    all_help.set_decision(DecisionFlag::Crew, DecisionBranch::B);
    for side_num in [3u8, 5, 6, 11, 12, 14] {
        all_help.record_side_outcome(SideStoryId::new(side_num).unwrap(), SideOutcome::ChoiceA);
    }
    let st_full = walk_phase8(true, true, false, BossResolution::Contained, &mut all_help);
    assert_eq!(
        st_full.m32_brake_mode.as_deref(),
        Some("powered_switch_runners")
    );
    assert_eq!(
        st_full.m31_power_bonus.as_deref(),
        Some("market_ration_cache")
    );
    assert_eq!(st_full.s11_check.as_deref(), Some("party_line_invited_in"));
    assert_eq!(
        st_full.s12_check.as_deref(),
        Some("witness_reads_duplicate_tag")
    );
    assert_eq!(
        st_full.s14_check.as_deref(),
        Some("witness_certificate_declaration")
    );
    assert_eq!(st_full.s03_check.as_deref(), Some("residents_clear_arcade"));
    assert_eq!(
        st_full.s05_check.as_deref(),
        Some("brake_certificate_cradle")
    );
    assert_eq!(
        st_full.s06_check.as_deref(),
        Some("high_flags_steam_visible")
    );
    assert_eq!(st_full.cart_route.as_deref(), Some("shops"));
}

#[test]
fn phase8_b07_common_boss_contract_and_practice_copy() {
    let mut practice = phase8::Phase8State::new_b07_practice().unwrap();
    assert!(practice.is_practice);
    practice.record_failure();
    assert!(!practice.show_tell_diagram());
    practice.record_failure();
    assert!(practice.show_tell_diagram());
    practice.record_failure();
    assert!(practice.offer_slower_telegraphs());
    // Practice copy returns false (never awards campaign supplies).
    assert!(!practice.resolve(BossResolution::Evaded));
    assert_eq!(practice.resolution, Some(BossResolution::Evaded));
}
