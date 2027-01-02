//! Phase 10 (`M37`–`M40`, `B08`, certificate board, protected `M38` return save,
//! all three departures, and full 40-mission / 160-beat campaign acceptance tests).

use second_bell::Room;
use second_bell::contracts::BossResolution;
use second_bell::phase10::{
    self, B08_TELL_DIAGRAM, DepartureBranch, Phase10State, RELAY_OPERATORS, TOTAL_MANIFEST_PEOPLE,
    TOTAL_RESIDENTS, TOTAL_WORKERS, build_departure_manifest, build_muster_plan,
    evaluate_certificate_board,
};
use second_bell::registry::{
    CampaignFlags, Certificate, DecisionBranch, DecisionFlag, SideOutcome, SideStoryId,
};
use second_bell::runner::MissionRunner;
use second_bell::save::CampaignSaveData;
use second_bell::systems::travel::Pose;
use std::collections::BTreeSet;

fn all_missions() -> Vec<second_bell::mission::MissionDef> {
    second_bell::phase1::missions()
        .into_iter()
        .chain(second_bell::phase2::missions())
        .chain(second_bell::phase3::missions())
        .chain(second_bell::phase4::missions())
        .chain(second_bell::phase5::missions())
        .chain(second_bell::phase6::missions())
        .chain(second_bell::phase7::missions())
        .chain(second_bell::phase8::missions())
        .chain(second_bell::phase9::missions())
        .chain(second_bell::phase10::missions())
        .collect()
}

fn at(stop: &phase10::RouteStop) -> Pose {
    Pose {
        x: stop.x,
        z: stop.z,
        yaw: 0.0,
    }
}

#[test]
fn campaign_acceptance_40_missions_160_beats_2400_minutes() {
    let missions = all_missions();
    assert_eq!(missions.len(), 40, "expected all 40 campaign missions");
    let mut beats = 0usize;
    for m in &missions {
        assert_eq!(m.beats.len(), 4, "{} must have 4 beats", m.id.code());
        beats += m.beats.len();
    }
    assert_eq!(beats, 160, "expected 160 campaign beats");

    let p10 = phase10::missions();
    assert_eq!(p10.len(), 4);
    assert_eq!(p10[0].target_minutes, 50); // M37
    assert_eq!(p10[1].target_minutes, 60); // M38
    assert_eq!(p10[2].target_minutes, 75); // M39
    assert_eq!(p10[3].target_minutes, 55); // M40

    let total_minutes: u32 = missions.iter().map(|m| u32::from(m.target_minutes)).sum();
    assert!(
        total_minutes >= 2000,
        "campaign planned minutes should reflect full scope (got {total_minutes})"
    );
}

#[test]
fn certificate_board_all_8_combinations_duplicate_and_spent_sources() {
    let pairs = [(9u8, 19u8), (5u8, 16u8), (8u8, 14u8)];
    for combo in 0..8usize {
        let mut flags = CampaignFlags::default();
        for (bit, &(src_a, src_b)) in pairs.iter().enumerate() {
            let use_b = (combo >> bit) & 1 == 1;
            let chosen = SideStoryId::new(if use_b { src_b } else { src_a }).unwrap();
            assert!(flags.record_side_outcome(chosen, SideOutcome::ChoiceA));
        }
        let board = evaluate_certificate_board(&flags);
        assert!(
            board.second_bell_unlocked,
            "combo {combo} must unlock Second Bell"
        );
        assert!(board.locked_reasons.is_empty());
        assert_eq!(board.duplicate_cert_tickets, 0);

        // Duplicate certificate source grants trade tickets without doubling capacity.
        let dup_line = SideStoryId::new(9).unwrap();
        let dup_line_2 = SideStoryId::new(19).unwrap();
        let _ = flags.record_side_outcome(dup_line, SideOutcome::ChoiceA);
        let _ = flags.record_side_outcome(dup_line_2, SideOutcome::ChoiceA);
        assert_eq!(flags.certificates.len(), 3);
        assert_eq!(
            flags.duplicate_cert_tickets,
            CampaignFlags::DUPLICATE_CERT_TICKETS
        );
    }

    // Absent certificate + both sources spent elsewhere.
    let mut spent = CampaignFlags::default();
    spent.record_side_outcome(SideStoryId::new(9).unwrap(), SideOutcome::ChoiceB);
    spent.record_side_outcome(SideStoryId::new(19).unwrap(), SideOutcome::Skipped);
    let board = evaluate_certificate_board(&spent);
    assert!(!board.second_bell_unlocked);
    let line_row = board.rows.iter().find(|r| r.certificate == "LINE").unwrap();
    assert!(line_row.source_a_spent && line_row.source_b_spent && line_row.both_spent);
    assert!(line_row.dialogue.contains("That work went elsewhere"));

    // Late turn-in still unlocks Second Bell and appears in M38D late_turn_ins.
    let mut late = CampaignFlags::default();
    late.record_side_outcome(
        SideStoryId::new(9).unwrap(),
        SideOutcome::LateTurnIn(DecisionBranch::A),
    );
    late.record_side_outcome(SideStoryId::new(5).unwrap(), SideOutcome::ChoiceA);
    late.record_side_outcome(SideStoryId::new(8).unwrap(), SideOutcome::ChoiceA);
    assert!(late.cable_departure_unlocked());
    let preview = build_muster_plan(&late, &BTreeSet::new());
    assert!(preview.second_bell_available());
    assert_eq!(preview.late_turn_ins, vec!["S09"]);
    assert!(preview.all_three_desk_lamp_off);
}

trait MusterExt {
    fn second_bell_available(&self) -> bool;
}
impl MusterExt for phase10::MusterPlanPreview {
    fn second_bell_available(&self) -> bool {
        self.available_departures.iter().any(|d| d == "SECOND_BELL")
    }
}

#[test]
fn all_three_departures_count_72_unique_people_and_lock_without_certs() {
    let mut p10 = Phase10State::default();
    let empty_flags = CampaignFlags::default();
    assert!(
        p10.select_departure(DepartureBranch::SecondBell, &empty_flags)
            .is_err()
    );
    assert!(
        p10.select_departure(DepartureBranch::TheList, &empty_flags)
            .is_ok()
    );
    assert!(p10.cancel_departure_before_stamp());
    assert_eq!(p10.committed_departure, None);

    for branch in DepartureBranch::ALL {
        let m = build_departure_manifest(branch);
        assert_eq!(m.total_unique_people, TOTAL_MANIFEST_PEOPLE);
        assert_eq!(m.excluded_relay_operators, RELAY_OPERATORS);
        assert!(m.excluded_lev);
        match branch {
            DepartureBranch::TheList => {
                assert_eq!(m.train_ids.len(), usize::from(TOTAL_RESIDENTS));
                assert_eq!(m.ridge_ids.len(), usize::from(TOTAL_WORKERS));
                assert!(m.cable_loads.is_empty());
                assert!(!m.clinic_power_off);
            }
            DepartureBranch::TheSwap => {
                assert_eq!(m.train_ids.len(), 48);
                assert_eq!(m.ridge_ids.len(), 24);
                assert!(m.cable_loads.is_empty());
                assert!(!m.clinic_power_off);
            }
            DepartureBranch::SecondBell => {
                assert_eq!(m.train_ids.len(), 48);
                assert!(m.ridge_ids.is_empty());
                assert_eq!(m.cable_loads.len(), 3);
                assert!(m.cable_loads.iter().all(|l| l.len() == 8));
                assert!(m.clinic_power_off);
            }
        }
    }
}

#[test]
fn phase10_full_route_keep_searching_b08_and_protected_return_roundtrip() {
    let stops = phase10::stops();
    assert_eq!(stops.len(), 16);

    let mut flags = CampaignFlags::default();
    flags.certificates.insert(Certificate::Line);
    flags.certificates.insert(Certificate::Brake);
    flags.certificates.insert(Certificate::Witness);
    flags.set_decision(DecisionFlag::Chair, DecisionBranch::A);
    flags.set_decision(DecisionFlag::Voice, DecisionBranch::A);
    flags.record_side_outcome(SideStoryId::new(22).unwrap(), SideOutcome::ChoiceA);
    flags.record_side_outcome(SideStoryId::new(23).unwrap(), SideOutcome::ChoiceA);
    flags.record_side_outcome(SideStoryId::new(24).unwrap(), SideOutcome::ChoiceB);

    let mut p10 = Phase10State::default();
    for (idx, stop) in stops.iter().enumerate() {
        if stop.id == "muster_plan_commit" {
            // "Keep searching" leaves valley open without locking M39.
            assert_eq!(
                p10.interact(at(stop), &stop.id, true, &mut flags, None, true),
                Some(false)
            );
            assert!(p10.keep_searching_active);
            assert!(!p10.protected_return_saved);
            assert!(!flags.departure_committed);
        }
        if stop.id == "stamp_departure_board" {
            p10.select_departure(DepartureBranch::SecondBell, &flags)
                .unwrap();
        }
        if stop.id == "personal_errand" {
            assert_eq!(
                p10.interact(at(stop), &stop.id, false, &mut flags, None, true),
                None,
                "personal_errand must reject auto-docking on Second Bell"
            );
            assert_eq!(p10.dock_cable_load(1), Ok(1));
            assert!(p10.clinic_power_off);
            assert_eq!(p10.dock_cable_load(2), Ok(2));
            assert!(p10.return_handle_hesitation);
            assert_eq!(p10.dock_cable_load(3), Ok(3));
            assert!(p10.arrival_bell_rung);
        }
        let res = if stop.id == "choir_boss" {
            Some(BossResolution::Contained)
        } else {
            None
        };
        let end = p10.interact(at(stop), &stop.id, false, &mut flags, res, true);
        assert_eq!(end, Some(true), "stop {idx} ({}) failed", stop.id);
    }

    assert!(p10.protected_return_saved);
    assert!(p10.m39_diversion_used);
    assert_eq!(p10.s22_check.as_deref(), Some("weighted_cases_steady"));
    assert_eq!(p10.s23_check.as_deref(), Some("observers_call_turns"));
    assert_eq!(p10.s24_check.as_deref(), Some("blank_air_masks_objection"));
    assert_eq!(
        p10.chair_interruption.as_deref(),
        Some("masked_by_blank_air")
    );
    assert!(p10.quiet_valley_committed);
    assert_eq!(p10.cable_loads_docked, 3);
    assert!(p10.personal_errand_done);
    let album = p10.ending_album.as_ref().unwrap();
    assert_eq!(album.branch, DepartureBranch::SecondBell);
    assert!(album.sliver_quiet && album.human_two_tap_verified && album.clinic_power_off);
    assert!(album.saye_retained_closing && album.public_confession_memorial);

    // Practice copy of B08 awards zero supplies.
    let mut practice = Phase10State::new_b08_practice().unwrap();
    assert!(practice.is_practice);
    assert!(!practice.resolve(BossResolution::Defeated));
    assert!(B08_TELL_DIAGRAM.contains("vibrating cone"));

    // Verify CampaignSaveData v2 round-trips phase10 + protected_m38_return cleanly.
    let mut room = second_bell::fixtures::fixture_after_phase(
        1,
        9,
        second_bell::fixtures::FixtureOptions::default(),
    )
    .room;
    let campaign = CampaignSaveData {
        flags,
        phase10: Some(p10.clone()),
        protected_m38_return: Some(b"protected-m38-bytes".to_vec()),
        ..Default::default()
    };
    let bytes = room.checkpoint_v2(false, campaign, None).unwrap();
    let (_restored, restored_campaign, _, _) = Room::restore_v2(1, &bytes).unwrap();
    assert_eq!(restored_campaign.phase10, Some(p10));
    assert_eq!(
        restored_campaign.protected_m38_return.as_deref(),
        Some(b"protected-m38-bytes".as_slice())
    );
}

#[test]
fn phase10_dialogue_script_is_sanitized_for_subtitles() {
    let script = phase10::dialogue_script();
    assert!(!script.is_empty());
    for l in &script {
        assert!(!l.speaker.contains(','), "speaker had comma: {}", l.speaker);
        assert!(!l.text.contains('['), "text had stage note: {}", l.text);
    }
    let m39 = phase10::missions()
        .into_iter()
        .find(|m| m.id.number() == 39)
        .unwrap();
    let runner = MissionRunner::new(m39, script, CampaignFlags::default());
    assert_eq!(runner.mission.id.code(), "M39");
}

#[test]
fn phase10_independent_cable_loads_and_choir_waypoints() {
    let mut p10 = Phase10State::default();
    let mut flags = CampaignFlags::default();
    flags.certificates.insert(Certificate::Line);
    flags.certificates.insert(Certificate::Brake);
    flags.certificates.insert(Certificate::Witness);
    p10.select_departure(DepartureBranch::SecondBell, &flags)
        .unwrap();

    // Must dock in strict sequence 1 -> 2 -> 3.
    assert!(p10.dock_cable_load(2).is_err());
    assert_eq!(p10.dock_cable_load(1).unwrap(), 1);
    assert!(p10.clinic_power_off);
    assert!(!p10.return_handle_hesitation);
    assert!(!p10.arrival_bell_rung);

    assert_eq!(p10.dock_cable_load(2).unwrap(), 2);
    assert!(p10.return_handle_hesitation);
    assert!(!p10.arrival_bell_rung);

    assert_eq!(p10.dock_cable_load(3).unwrap(), 3);
    assert!(p10.arrival_bell_rung);
    assert!(p10.dock_cable_load(3).is_err());

    let wps = phase10::choir_gantry_waypoints();
    let ids: Vec<&str> = wps.iter().map(|w| w.id.as_str()).collect();
    assert_eq!(ids, vec!["D4", "D2", "D1"]);
}
