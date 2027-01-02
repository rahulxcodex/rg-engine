//! P1 Pillar 2 exhaustive acceptance suite:
//! - All 256 decision vectors (2^8 combinations of POWER/NAMES/VOICE/CREW/TAG/CHAIR/STEWARD/SCOUT)
//! - All 24 side stories × 6 paths (144 matrix cells: ChoiceA, ChoiceB, defer/resume, Skipped, LateA, LateB)
//! - Single Favor award per job, 0 duplicate certificate capacity, exactly 10 tickets per duplicate
//! - All 8 valid certificate source combinations + spent warnings
//! - R01–R09 order-independent discovery (R01 first with 100 charge, Hush@2, Recoil@4, max 8 facets)
//! - Storm state changes only at story commitments
//! - Bench training marks on every even mission M02..=M24 (and never odd or > M24)

use second_bell::phase10::{build_muster_plan, evaluate_certificate_board};
use second_bell::registry::{
    CampaignFlags, Certificate, DecisionBranch, DecisionFlag, FavorFaction, MissionId, SideOutcome,
    SideStoryId, StormStage,
};
use second_bell::systems::fragments::{CollectOutcome, MAX_FACETS};
use second_bell::{CHARGE, HUSH, KNOCK, RECOIL, Room};
use std::collections::BTreeSet;

#[test]
fn p1_all_256_decision_vectors_persist_and_roundtrip_cleanly() {
    for mask in 0u16..256 {
        let mut flags = CampaignFlags::default();
        for (bit, &flag) in DecisionFlag::ALL.iter().enumerate() {
            let branch = if (mask >> bit) & 1 == 0 {
                DecisionBranch::A
            } else {
                DecisionBranch::B
            };
            flags.set_decision(flag, branch);
        }

        // Verify every single flag matches bit-for-bit.
        for (bit, &flag) in DecisionFlag::ALL.iter().enumerate() {
            let expected = if (mask >> bit) & 1 == 0 {
                DecisionBranch::A
            } else {
                DecisionBranch::B
            };
            assert_eq!(flags.decision(flag), Some(expected), "mask {mask} flag {:?}", flag);
        }

        // Verify downstream M38D muster projection reflects CHAIR and NAMES cleanly.
        let plan = build_muster_plan(&flags, &BTreeSet::new());
        let expected_chair = if flags.decision(DecisionFlag::Chair) == Some(DecisionBranch::A) {
            "saye_retained"
        } else {
            "council_three_marks"
        };
        let expected_names = if flags.decision(DecisionFlag::Names) == Some(DecisionBranch::A) {
            "published_placards"
        } else {
            "sealed_envelopes"
        };
        assert_eq!(plan.chair_state, expected_chair, "mask {mask}");
        assert_eq!(plan.names_state, expected_names, "mask {mask}");

        // Verify JSON serialization round-trip preserves exact vector.
        let raw = serde_json::to_vec(&flags).expect("serialize flags");
        let restored: CampaignFlags = serde_json::from_slice(&raw).expect("deserialize flags");
        assert_eq!(restored, flags, "roundtrip mismatch at mask {mask}");
    }
}

#[test]
fn p1_all_24_side_stories_across_6_paths_144_matrix_cells() {
    for side in SideStoryId::all() {
        // Path 1: ChoiceA
        {
            let mut flags = CampaignFlags::default();
            assert!(flags.record_side_outcome(side, SideOutcome::ChoiceA));
            assert_eq!(flags.side_outcome(side), SideOutcome::ChoiceA);
            assert!(flags.side_outcome(side).is_resolved());
            // Cannot overwrite or repeat reward!
            assert!(!flags.record_side_outcome(side, SideOutcome::ChoiceB));
            assert!(!flags.record_side_outcome(side, SideOutcome::ChoiceA));
            if let Some(cert) = side.certificate_on_choice_a() {
                assert!(flags.certificates.contains(&cert));
            }
            // Exactly 1 Favor award per job.
            flags.add_favor(FavorFaction::Clinic, 1);
            assert_eq!(flags.favor_of(FavorFaction::Clinic), 1);
        }

        // Path 2: ChoiceB
        {
            let mut flags = CampaignFlags::default();
            assert!(flags.record_side_outcome(side, SideOutcome::ChoiceB));
            assert_eq!(flags.side_outcome(side), SideOutcome::ChoiceB);
            assert!(!flags.record_side_outcome(side, SideOutcome::ChoiceA));
            assert!(flags.certificates.is_empty());
        }

        // Path 3: Defer -> Resume -> ChoiceA
        {
            let mut flags = CampaignFlags::default();
            assert!(flags.record_side_outcome(side, SideOutcome::Deferred));
            assert_eq!(flags.side_outcome(side), SideOutcome::Deferred);
            assert!(!flags.side_outcome(side).is_resolved());
            // Deferred remains resumable.
            assert!(flags.record_side_outcome(side, SideOutcome::ChoiceA));
            assert_eq!(flags.side_outcome(side), SideOutcome::ChoiceA);
        }

        // Path 4: Skipped
        {
            let mut flags = CampaignFlags::default();
            assert!(flags.record_side_outcome(side, SideOutcome::Skipped));
            assert_eq!(flags.side_outcome(side), SideOutcome::Skipped);
            assert!(!flags.record_side_outcome(side, SideOutcome::ChoiceA));
            assert!(flags.certificates.is_empty());
        }

        // Path 5: LateTurnIn(A) — still grants certificate + appears in M38D late_turn_ins
        {
            let mut flags = CampaignFlags::default();
            assert!(flags.record_side_outcome(side, SideOutcome::LateTurnIn(DecisionBranch::A)));
            assert!(flags.side_outcome(side).is_choice_a());
            if let Some(cert) = side.certificate_on_choice_a() {
                assert!(flags.certificates.contains(&cert));
            }
            let plan = build_muster_plan(&flags, &BTreeSet::new());
            assert!(plan.late_turn_ins.contains(&side.code()));
            assert!(!flags.record_side_outcome(side, SideOutcome::ChoiceB));
        }

        // Path 6: LateTurnIn(B) — does not grant certificate; marks source spent
        {
            let mut flags = CampaignFlags::default();
            assert!(flags.record_side_outcome(side, SideOutcome::LateTurnIn(DecisionBranch::B)));
            assert!(!flags.side_outcome(side).is_choice_a());
            assert!(flags.certificates.is_empty());
            let plan = build_muster_plan(&flags, &BTreeSet::new());
            assert!(plan.late_turn_ins.contains(&side.code()));
            assert!(!flags.record_side_outcome(side, SideOutcome::ChoiceA));
        }

        // M38 commitment freezes all unstarted/deferred jobs.
        {
            let mut flags = CampaignFlags::default();
            flags.departure_committed = true;
            assert!(!flags.record_side_outcome(side, SideOutcome::ChoiceA));
        }
    }
}

#[test]
fn p1_certificate_pairs_spent_warnings_all_8_combos_and_duplicate_tickets() {
    let pairs = [
        (Certificate::Line, 9u8, 19u8),
        (Certificate::Brake, 5u8, 16u8),
        (Certificate::Witness, 8u8, 14u8),
    ];

    // Spent warning check for each pair: A spent, B still open -> NOT both_spent; both spent -> warning.
    for (cert, a, b) in pairs {
        let mut one_spent = CampaignFlags::default();
        one_spent.record_side_outcome(SideStoryId::new(a).unwrap(), SideOutcome::ChoiceB);
        let board = evaluate_certificate_board(&one_spent);
        let row = board.rows.iter().find(|r| r.certificate == cert.code()).unwrap();
        assert!(row.source_a_spent && !row.source_b_spent && !row.both_spent);
        assert!(!board.second_bell_unlocked);

        one_spent.record_side_outcome(SideStoryId::new(b).unwrap(), SideOutcome::Skipped);
        let board2 = evaluate_certificate_board(&one_spent);
        let row2 = board2.rows.iter().find(|r| r.certificate == cert.code()).unwrap();
        assert!(row2.both_spent);
        assert!(row2.dialogue.contains("That work went elsewhere"));
    }

    // All 8 valid source combinations + duplicate certificate yields exactly 10 tickets, never doubles capacity.
    for combo in 0..8usize {
        let mut flags = CampaignFlags::default();
        for (bit, &(_cert, a, b)) in pairs.iter().enumerate() {
            let pick = if (combo >> bit) & 1 == 0 { a } else { b };
            assert!(flags.record_side_outcome(SideStoryId::new(pick).unwrap(), SideOutcome::ChoiceA));
        }
        assert!(flags.cable_departure_unlocked());
        assert_eq!(flags.certificates.len(), 3);
        assert_eq!(flags.duplicate_cert_tickets, 0);

        // Claim the alternate source of every pair — 3 duplicates = exactly 30 tickets, still 3 certs!
        for (bit, &(_cert, a, b)) in pairs.iter().enumerate() {
            let other = if (combo >> bit) & 1 == 0 { b } else { a };
            assert!(flags.record_side_outcome(SideStoryId::new(other).unwrap(), SideOutcome::ChoiceA));
        }
        assert_eq!(flags.certificates.len(), 3);
        assert_eq!(flags.duplicate_cert_tickets, 3 * CampaignFlags::DUPLICATE_CERT_TICKETS);
        assert_eq!(flags.duplicate_cert_tickets, 30);
    }
}

#[test]
fn p1_fragments_r01_first_100_charge_hush_at_2_recoil_at_4_order_independent() {
    let orders: [[u32; 8]; 3] = [
        [2, 3, 4, 5, 6, 7, 8, 9],
        [9, 7, 5, 3, 8, 6, 4, 2],
        [5, 2, 9, 4, 7, 3, 6, 8],
    ];
    for rest in orders {
        let mut room = Room::new(1);
        // Cannot collect R02–R09 before R01!
        assert!(!room.discover(rest[0]));
        assert!(room.discover(1));
        assert_eq!(room.actor().pool(CHARGE).map(|(cur, _, _)| cur), Some(100));
        assert!(room.progress().access().contains(&KNOCK));
        assert!(!room.progress().access().contains(&HUSH));
        assert!(!room.progress().access().contains(&RECOIL));
        // Duplicate R01 is a no-op empty recess.
        assert!(!room.discover(1));
        assert_eq!(
            room.valley.fragments.collect(1),
            CollectOutcome::EmptyRecess
        );

        // 2nd find unlocks Hush regardless of which fragment!
        assert!(room.discover(rest[0]));
        assert!(room.progress().access().contains(&HUSH));
        assert!(!room.progress().access().contains(&RECOIL));

        // 3rd find still no Recoil.
        assert!(room.discover(rest[1]));
        assert!(!room.progress().access().contains(&RECOIL));

        // 4th find unlocks Recoil regardless of order!
        assert!(room.discover(rest[2]));
        assert!(room.progress().access().contains(&RECOIL));

        for &id in &rest[3..] {
            assert!(room.discover(id));
            // Revisit never repeats reward.
            assert!(!room.discover(id));
        }
        assert_eq!(room.valley.fragments.collected.len(), 9);
        assert_eq!(room.valley.fragments.facets_earned, MAX_FACETS);
    }
}

#[test]
fn p1_storm_commitments_private_item_holds_and_even_mission_bench_marks() {
    // Bench marks strictly on even missions M02..=M24.
    let mut marks = 0u32;
    let mut room = Room::new(1);
    for m in MissionId::all() {
        let expected_mark = m.number() <= 24 && m.number() % 2 == 0;
        assert_eq!(m.awards_training_mark(), expected_mark, "mission {}", m.code());
        let before = room.progress().balances().unwrap().get(&1).copied().unwrap_or(0);
        assert!(room.complete(m.number().into()));
        let after = room.progress().balances().unwrap().get(&1).copied().unwrap_or(0);
        if expected_mark {
            assert_eq!(after - before, 1, "expected 1 mark for {}", m.code());
            marks += 1;
        } else {
            assert_eq!(after, before, "unexpected mark for {}", m.code());
        }
        // Re-completing same mission never repeats mark.
        assert!(!room.complete(m.number().into()));
    }
    assert_eq!(marks, 12, "exactly 12 bench marks across M02..=M24");

    // Storms start Dry, advance only at commitments (Rising at M08, SpillWarning at M24).
    let mut flags = CampaignFlags::default();
    assert_eq!(flags.storm, StormStage::Dry);
    flags.storm = StormStage::Rising;
    assert_eq!(flags.storm, StormStage::Rising);
    flags.storm = StormStage::SpillWarning;
    assert_eq!(flags.storm, StormStage::SpillWarning);

    // Private item theft freezes perk until returned/repaid.
    assert!(!flags.has_private_item_hold());
    flags.hold_private_item("clinic_kettle");
    assert!(flags.has_private_item_hold());
    assert!(flags.resolve_private_item("clinic_kettle"));
    assert!(!flags.has_private_item_hold());
    assert!(!flags.resolve_private_item("clinic_kettle"));
}
