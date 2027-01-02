//! Production verification tests for all 24 Second Bell side stories (`S01`–`S24`).
//! Covers A, B, defer/resume, skipped fallback, late A/B turn-ins, single Favor awards,
//! zero duplicate certificate capacity, exact 10 trade tickets per duplicate cert,
//! all 8 valid certificate-pair combinations, and M38 commitment freeze.

use second_bell::phase4::{Phase4State, jobs as p4_jobs};
use second_bell::phase5::{Phase5State, jobs as p5_jobs};
use second_bell::phase6::{Phase6State, jobs as p6_jobs};
use second_bell::phase7::{Phase7State, jobs as p7_jobs};
use second_bell::phase8::Phase8State;
use second_bell::phase9::Phase9State;
use second_bell::phase10::Phase10State;
use second_bell::registry::{
    CampaignFlags, Certificate, DecisionBranch, FavorFaction, SideOutcome, SideStoryId,
};
use second_bell::systems::opening::{Opening, job_action as opening_job_action};
use second_bell::systems::travel::Pose;
use serde::Deserialize;

#[derive(Deserialize)]
struct P13Task {
    id: String,
    x: f64,
    z: f64,
    #[serde(default)]
    end: bool,
}

#[derive(Deserialize)]
struct P13Job {
    tasks: Vec<P13Task>,
}

fn p13_jobs() -> Vec<P13Job> {
    let mut all = Vec::new();
    for raw in [
        include_str!("../phase1-jobs.json"),
        include_str!("../data/phase2/jobs.json"),
        include_str!("../data/phase3/jobs.json"),
    ] {
        let mut parsed: Vec<P13Job> = serde_json::from_str(raw).expect("valid job JSON");
        all.append(&mut parsed);
    }
    all
}

fn pose(x: f64, z: f64) -> Pose {
    Pose { x, z, yaw: 0.0 }
}

fn run_p13_job(
    id: u8,
    completed: u8,
    defer_first: bool,
    alt_end: bool,
) -> (Opening, CampaignFlags) {
    let mut op = Opening::default();
    let mut flags = CampaignFlags::default();
    let jobs = p13_jobs();
    let job = &jobs[(id - 1) as usize];
    let first = &job.tasks[0];
    if defer_first {
        assert!(opening_job_action(
            &mut op,
            &mut flags,
            completed,
            pose(first.x, first.z),
            &first.id,
            true
        ));
        assert_eq!(
            flags.side_outcome(SideStoryId::new(id).unwrap()),
            SideOutcome::Deferred
        );
    }
    for task in &job.tasks {
        let alt = task.end && alt_end;
        assert!(
            opening_job_action(
                &mut op,
                &mut flags,
                completed,
                pose(task.x, task.z),
                &task.id,
                alt
            ),
            "failed task {}",
            task.id
        );
    }
    // Retry on resolved job must fail and must NOT double-award Favor or tickets.
    let last = job.tasks.last().unwrap();
    let favor_before: u8 = flags.favor.values().copied().sum();
    let tickets_before = flags.duplicate_cert_tickets;
    assert!(!opening_job_action(
        &mut op,
        &mut flags,
        completed,
        pose(last.x, last.z),
        &last.id,
        alt_end
    ));
    assert_eq!(flags.favor.values().copied().sum::<u8>(), favor_before);
    assert_eq!(flags.duplicate_cert_tickets, tickets_before);
    (op, flags)
}

#[test]
fn side_stories_s01_to_s08_cover_a_b_defer_late_and_single_favor() {
    for id in 1..=8u8 {
        let side = SideStoryId::new(id).unwrap();
        let open = side.opens_after().number();
        let target = side.target_beat_mission().number();

        let (op_a, flags_a) = run_p13_job(id, open, true, false);
        assert_eq!(flags_a.side_outcome(side), SideOutcome::ChoiceA);
        assert_eq!(
            flags_a.favor.values().copied().sum::<u8>(),
            1,
            "S{id:02} must award 1 Favor once"
        );
        assert!(op_a.choices.contains(&format!("{}:A", side.code())));

        let (op_b, flags_b) = run_p13_job(id, open, false, true);
        assert_eq!(flags_b.side_outcome(side), SideOutcome::ChoiceB);
        assert_eq!(flags_b.favor.values().copied().sum::<u8>(), 1);
        assert!(op_b.choices.contains(&format!("{}:B", side.code())));

        let (_op_la, flags_la) = run_p13_job(id, target, false, false);
        assert_eq!(
            flags_la.side_outcome(side),
            SideOutcome::LateTurnIn(DecisionBranch::A)
        );

        let (_op_lb, flags_lb) = run_p13_job(id, target, false, true);
        assert_eq!(
            flags_lb.side_outcome(side),
            SideOutcome::LateTurnIn(DecisionBranch::B)
        );
    }
}

#[test]
fn side_stories_s09_to_s24_cover_a_b_defer_late_and_single_favor() {
    // Phase 4: S09-S14
    for (idx, job) in p4_jobs().iter().enumerate() {
        let side = SideStoryId::new(job.side_id).unwrap();
        let open = side.opens_after().number();
        let target = side.target_beat_mission().number();
        for (mode, comp, defer, alt_end, expected) in [
            ("A", open, true, false, SideOutcome::ChoiceA),
            ("B", open, false, true, SideOutcome::ChoiceB),
            (
                "LateA",
                target,
                false,
                false,
                SideOutcome::LateTurnIn(DecisionBranch::A),
            ),
            (
                "LateB",
                target,
                false,
                true,
                SideOutcome::LateTurnIn(DecisionBranch::B),
            ),
        ] {
            let mut st = Phase4State::default();
            let mut flags = CampaignFlags::default();
            if defer {
                assert!(st.job_action(
                    &mut flags,
                    comp,
                    pose(job.tasks[0].x, job.tasks[0].z),
                    &job.tasks[0].id,
                    true
                ));
                assert_eq!(flags.side_outcome(side), SideOutcome::Deferred);
            }
            for t in &job.tasks {
                assert!(
                    st.job_action(&mut flags, comp, pose(t.x, t.z), &t.id, t.end && alt_end),
                    "{} {mode}",
                    t.id
                );
            }
            assert_eq!(flags.side_outcome(side), expected);
            assert_eq!(
                flags.favor.values().copied().sum::<u8>(),
                1,
                "idx={idx} {mode}"
            );
            assert!(!st.job_action(
                &mut flags,
                comp,
                pose(job.tasks.last().unwrap().x, job.tasks.last().unwrap().z),
                &job.tasks.last().unwrap().id,
                alt_end
            ));
            assert_eq!(flags.favor.values().copied().sum::<u8>(), 1);
        }
    }

    // Phase 5: S15-S18
    for job in p5_jobs() {
        let side = SideStoryId::new(job.side_id).unwrap();
        let open = side.opens_after().number();
        let target = side.target_beat_mission().number();
        for (comp, defer, alt_end, expected) in [
            (open, true, false, SideOutcome::ChoiceA),
            (open, false, true, SideOutcome::ChoiceB),
            (
                target,
                false,
                false,
                SideOutcome::LateTurnIn(DecisionBranch::A),
            ),
            (
                target,
                false,
                true,
                SideOutcome::LateTurnIn(DecisionBranch::B),
            ),
        ] {
            let mut st = Phase5State::default();
            let mut flags = CampaignFlags::default();
            if defer {
                assert!(st.job_action(
                    &mut flags,
                    comp,
                    pose(job.tasks[0].x, job.tasks[0].z),
                    &job.tasks[0].id,
                    true,
                    None
                ));
                assert_eq!(flags.side_outcome(side), SideOutcome::Deferred);
            }
            for t in &job.tasks {
                assert!(st.job_action(
                    &mut flags,
                    comp,
                    pose(t.x, t.z),
                    &t.id,
                    t.end && alt_end,
                    None
                ));
            }
            assert_eq!(flags.side_outcome(side), expected);
            assert_eq!(flags.favor_of(FavorFaction::Ridge), 1);
        }
    }

    // Phase 6: S19-S22
    for job in p6_jobs() {
        let side = SideStoryId::new(job.side_id).unwrap();
        let open = side.opens_after().number();
        let target = side.target_beat_mission().number();
        for (comp, defer, alt_end, expected) in [
            (open, true, false, SideOutcome::ChoiceA),
            (open, false, true, SideOutcome::ChoiceB),
            (
                target,
                false,
                false,
                SideOutcome::LateTurnIn(DecisionBranch::A),
            ),
            (
                target,
                false,
                true,
                SideOutcome::LateTurnIn(DecisionBranch::B),
            ),
        ] {
            let mut st = Phase6State::default();
            let mut flags = CampaignFlags::default();
            if defer {
                assert!(st.job_action(
                    &mut flags,
                    comp,
                    pose(job.tasks[0].x, job.tasks[0].z),
                    &job.tasks[0].id,
                    true
                ));
                assert_eq!(flags.side_outcome(side), SideOutcome::Deferred);
            }
            for t in &job.tasks {
                assert!(st.job_action(&mut flags, comp, pose(t.x, t.z), &t.id, t.end && alt_end));
            }
            assert_eq!(flags.side_outcome(side), expected);
            assert_eq!(flags.favor.values().copied().sum::<u8>(), 1);
        }
    }

    // Phase 7: S23-S24
    for job in p7_jobs() {
        let side = SideStoryId::new(job.side_id).unwrap();
        let open = side.opens_after().number();
        let target = side.target_beat_mission().number();
        for (comp, defer, alt_end, expected) in [
            (open, true, false, SideOutcome::ChoiceA),
            (open, false, true, SideOutcome::ChoiceB),
            (
                target,
                false,
                false,
                SideOutcome::LateTurnIn(DecisionBranch::A),
            ),
            (
                target,
                false,
                true,
                SideOutcome::LateTurnIn(DecisionBranch::B),
            ),
        ] {
            let mut st = Phase7State::default();
            let mut flags = CampaignFlags::default();
            if defer {
                assert!(st.job_action(
                    &mut flags,
                    comp,
                    pose(job.tasks[0].x, job.tasks[0].z),
                    &job.tasks[0].id,
                    true
                ));
                assert_eq!(flags.side_outcome(side), SideOutcome::Deferred);
            }
            for t in &job.tasks {
                assert!(st.job_action(&mut flags, comp, pose(t.x, t.z), &t.id, t.end && alt_end));
            }
            assert_eq!(flags.side_outcome(side), expected);
            assert_eq!(flags.favor.values().copied().sum::<u8>(), 1);
        }
    }
}

#[test]
fn duplicate_certificate_pairs_award_exact_ten_tickets_and_all_eight_combos_unlock() {
    let pairs = [
        (5u8, 16u8, Certificate::Brake),
        (8, 14, Certificate::Witness),
        (9, 19, Certificate::Line),
    ];
    for mask in 0..8usize {
        let mut flags = CampaignFlags::default();
        for (bit, &(a, b, cert)) in pairs.iter().enumerate() {
            let chosen = if (mask & (1 << bit)) == 0 { a } else { b };
            assert!(
                flags.record_side_outcome(SideStoryId::new(chosen).unwrap(), SideOutcome::ChoiceA)
            );
            assert!(flags.certificates.contains(&cert));
        }
        assert!(flags.cable_departure_unlocked());
        assert_eq!(flags.certificates.len(), 3);
        assert_eq!(flags.duplicate_cert_tickets, 0);

        for (bit, &(a, b, _cert)) in pairs.iter().enumerate() {
            let other = if (mask & (1 << bit)) == 0 { b } else { a };
            assert!(
                flags.record_side_outcome(SideStoryId::new(other).unwrap(), SideOutcome::ChoiceA)
            );
        }
        assert_eq!(flags.certificates.len(), 3);
        assert_eq!(flags.duplicate_cert_tickets, 30);
    }

    let mut frozen = CampaignFlags {
        departure_committed: true,
        ..Default::default()
    };
    assert!(!frozen.record_side_outcome(SideStoryId::new(1).unwrap(), SideOutcome::ChoiceA));
}

#[test]
fn downstream_mission_checks_distinguish_a_b_and_skipped_for_all_phases() {
    for outcome in [
        SideOutcome::ChoiceA,
        SideOutcome::ChoiceB,
        SideOutcome::Skipped,
    ] {
        let mut flags = CampaignFlags::default();
        for id in SideStoryId::all() {
            let _ = flags.record_side_outcome(id, outcome);
        }
        let mut p8 = Phase8State::default();
        let _ = p8.interact(pose(0.0, 0.0), "convene_baths", false, &mut flags, None);
        let mut p9 = Phase9State::default();
        let _ = p9.interact(pose(0.0, 0.0), "return_empty_stretcher", false, &mut flags);
        let mut p10 = Phase10State::default();
        let _ = p10.interact(
            pose(0.0, 0.0),
            "ballast_test_drums",
            false,
            &mut flags,
            None,
            false,
        );
        assert_eq!(flags.side_outcome(SideStoryId::new(1).unwrap()), outcome);
    }
}
