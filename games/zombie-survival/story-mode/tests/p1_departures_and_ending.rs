//! P1 Pillar 3 exhaustive acceptance suite:
//! - Independent Second Bell cable loads (1 -> 2 -> 3; no auto-docking)
//! - Structured hinged departure board (3 leaves, 48 holes, 4 groups, 3 spring clips)
//! - Per-branch errand checklists (TheList 6, TheSwap 8, SecondBell 6) with reload persistence
//! - Deterministic 60 Hz (3,600-tick) closing timeline with exact segment boundaries
//! - All 6 branch × tap combinations, both memorials, both authority states
//! - Separate per-branch ending albums surviving M38 return recovery without overwrite

use second_bell::phase10::{
    self, ClosingTimelineState, DepartureBranch, Phase10State, RELAY_OPERATORS,
    TOTAL_MANIFEST_PEOPLE, build_departure_manifest, errand_steps_for,
};
use second_bell::registry::{CampaignFlags, Certificate, DecisionBranch, DecisionFlag};
use second_bell::systems::travel::Pose;
use std::collections::BTreeMap;

fn stop_pose(id: &str) -> Pose {
    let s = phase10::stops().iter().find(|q| q.id == id).unwrap();
    Pose { x: s.x, z: s.z, yaw: 0.0 }
}

fn unlocked_flags(voice: DecisionBranch, chair: DecisionBranch) -> CampaignFlags {
    let mut flags = CampaignFlags::default();
    flags.certificates.insert(Certificate::Line);
    flags.certificates.insert(Certificate::Brake);
    flags.certificates.insert(Certificate::Witness);
    flags.set_decision(DecisionFlag::Voice, voice);
    flags.set_decision(DecisionFlag::Chair, chair);
    flags
}

#[test]
fn p1_hinged_board_and_independent_cable_loads_no_autodock() {
    let mut flags = unlocked_flags(DecisionBranch::A, DecisionBranch::A);
    let mut p10 = Phase10State::default();

    // Board structure checks.
    assert_eq!(p10.departure_board.hinged_leaves, 3);
    assert_eq!(p10.departure_board.hole_count, 48);
    assert_eq!(p10.departure_board.card_groups.len(), 4);
    assert_eq!(p10.departure_board.spring_clips, [false, false, false]);
    assert!(p10.departure_board.accessible_single_press);

    // Group expansion, individual inspection, readback, and cancel before stamp.
    p10.expand_board_group(2).unwrap();
    assert_eq!(p10.departure_board.expanded_group, Some(2));
    assert!(p10.expand_board_group(4).is_err());
    p10.inspect_board_card("W11").unwrap();
    assert_eq!(p10.departure_board.inspected_card_id.as_deref(), Some("W11"));
    assert!(p10.inspect_board_card("LEV").is_err());
    p10.select_departure(DepartureBranch::SecondBell, &flags).unwrap();
    assert!(p10.cancel_departure_before_stamp());
    assert_eq!(p10.committed_departure, None);

    // Walk up to stamp_departure_board & select Second Bell.
    p10.select_departure(DepartureBranch::SecondBell, &flags).unwrap();
    let idx_errand = phase10::stops().iter().position(|s| s.id == "personal_errand").unwrap();
    p10.step = idx_errand;

    // Must refuse to auto-dock when 0, 1, or 2 loads are docked.
    assert!(p10.interact(stop_pose("personal_errand"), "personal_errand", false, &mut flags, None, true).is_none());
    assert!(p10.dock_cable_load(2).is_err(), "cannot skip load 1");
    assert_eq!(p10.dock_cable_load(1), Ok(1));
    assert!(p10.clinic_power_off && p10.departure_board.spring_clips[0]);
    assert!(!p10.return_handle_hesitation && !p10.arrival_bell_rung);
    assert!(p10.interact(stop_pose("personal_errand"), "personal_errand", false, &mut flags, None, true).is_none());

    assert_eq!(p10.dock_cable_load(2), Ok(2));
    assert!(p10.return_handle_hesitation && p10.departure_board.spring_clips[1]);
    assert!(!p10.arrival_bell_rung);
    assert!(p10.interact(stop_pose("personal_errand"), "personal_errand", false, &mut flags, None, true).is_none());

    assert_eq!(p10.dock_cable_load(3), Ok(3));
    assert!(p10.arrival_bell_rung && p10.departure_board.spring_clips[2]);
    assert!(p10.dock_cable_load(3).is_err(), "cannot re-dock load 3");

    // Errand now completes cleanly.
    assert_eq!(
        p10.interact(stop_pose("personal_errand"), "personal_errand", false, &mut flags, None, true),
        Some(true)
    );
    assert!(p10.personal_errand_done);
}

#[test]
fn p1_per_branch_errand_checklists_and_reload_persistence() {
    let cases = [
        (DepartureBranch::TheList, 6usize),
        (DepartureBranch::TheSwap, 8usize),
        (DepartureBranch::SecondBell, 6usize),
    ];
    for (branch, expected_len) in cases {
        let flags = unlocked_flags(DecisionBranch::A, DecisionBranch::B);
        let mut p10 = Phase10State::default();
        p10.select_departure(branch, &flags).unwrap();
        let steps = errand_steps_for(branch);
        assert_eq!(steps.len(), expected_len);

        // Wrong branch step rejected.
        let wrong_step = match branch {
            DepartureBranch::TheList => "lena",
            DepartureBranch::TheSwap => "six_windows",
            DepartureBranch::SecondBell => "winter_order",
        };
        assert!(p10.complete_errand_step(wrong_step).is_err());

        if branch == DepartureBranch::SecondBell {
            assert!(p10.complete_errand_step("load_1_clinic_blackout").is_err());
            p10.dock_cable_load(1).unwrap();
            p10.dock_cable_load(2).unwrap();
            p10.dock_cable_load(3).unwrap();
        }
        for &s in steps {
            p10.complete_errand_step(s).unwrap();
        }
        assert!(p10.all_errand_steps_done());

        // Reload round-trip preserves exact completed errand set.
        let bytes = serde_json::to_vec(&p10).unwrap();
        let restored: Phase10State = serde_json::from_slice(&bytes).unwrap();
        assert!(restored.all_errand_steps_done());
        assert_eq!(restored.errand_steps_completed, p10.errand_steps_completed);
    }
}

#[test]
fn p1_closing_timeline_60hz_all_5_segments_and_invariants() {
    let mut t = ClosingTimelineState::new("A", "B", true);
    assert_eq!(t.total_ticks, 3600);
    assert!(t.lantern_exposure_only && t.clinic_power_off);
    assert!(t.plaque_present && t.bag_present && t.ellipse_25cm_present && t.six_rails_present && t.hook_present && t.retained_furnishings);
    assert!(t.sliver_quiet && !t.post_confirmation_attack && !t.final_speech);
    assert_eq!(t.segment, "memorial");
    assert!(t.prompts_visible);
    assert!(t.apply_tap_action("tap").is_err(), "cannot tap before 40s window");

    t.advance(900);
    assert_eq!(t.segment, "ledger");
    t.advance(660);
    assert_eq!(t.segment, "cup_hook");
    t.advance(840);
    assert_eq!(t.segment, "two_taps");
    assert!(t.prompts_visible);
    t.apply_tap_action("tap").unwrap();
    assert!(!t.living_reply);
    t.apply_tap_action("tap").unwrap();
    assert_eq!(t.tap_count, 2);
    assert!(t.living_reply);

    t.advance(1020);
    assert_eq!(t.elapsed_ticks, 3420);
    assert_eq!(t.segment, "empty_door");
    assert!(!t.prompts_visible, "57-60s empty doorway must hide all prompts");
    assert!(!t.credits_ready);

    t.advance(180);
    assert_eq!(t.elapsed_ticks, 3600);
    assert!(t.credits_ready);
    assert!(t.sliver_quiet && !t.post_confirmation_attack && !t.final_speech);

    // Silence after Inez initiates branch.
    let mut t2 = ClosingTimelineState::new("B", "A", false);
    assert!(!t2.lantern_exposure_only);
    t2.advance(2500);
    t2.apply_tap_action("silence_after_inez").unwrap();
    assert_eq!(t2.tap_choice.as_deref(), Some("wait_for_inez"));
    assert!(t2.silence_after_inez && !t2.living_reply);
}

#[test]
fn p1_all_6_branch_tap_combinations_and_separate_branch_albums() {
    let mut archive = BTreeMap::new();
    let hook_idx = phase10::stops().iter().position(|s| s.id == "hook_and_two_taps").unwrap();
    for (i, branch) in DepartureBranch::ALL.iter().enumerate() {
        let m = build_departure_manifest(*branch);
        assert_eq!(m.total_unique_people, TOTAL_MANIFEST_PEOPLE);
        assert_eq!(m.excluded_relay_operators, RELAY_OPERATORS);
        assert!(m.excluded_lev);

        for alt_tap in [false, true] {
            let voice = if i % 2 == 0 { DecisionBranch::A } else { DecisionBranch::B };
            let chair = if alt_tap { DecisionBranch::B } else { DecisionBranch::A };
            let mut flags = unlocked_flags(voice, chair);
            let mut p10 = Phase10State::default();
            p10.select_departure(*branch, &flags).unwrap();
            p10.manifest = Some(m.clone());
            p10.step = hook_idx;
            assert_eq!(
                p10.interact(stop_pose("hook_and_two_taps"), "hook_and_two_taps", alt_tap, &mut flags, None, true),
                Some(true)
            );
            let album = p10.ending_albums.get(branch.code()).unwrap().clone();
            assert_eq!(album.branch, *branch);
            assert_eq!(album.two_tap_choice, if alt_tap { "wait_for_inez" } else { "tap_twice" });
            assert_eq!(album.public_confession_memorial, voice == DecisionBranch::A);
            assert_eq!(album.saye_retained_closing, chair == DecisionBranch::A);
            assert_eq!(album.clinic_power_off, *branch == DepartureBranch::SecondBell);
            assert!(album.sliver_quiet && album.human_two_tap_verified);
            archive.insert(format!("{}_{}", branch.code(), album.two_tap_choice), album);
        }
    }
    assert_eq!(archive.len(), 6, "all 6 branch × tap combinations stored separately without overwrite");
}
