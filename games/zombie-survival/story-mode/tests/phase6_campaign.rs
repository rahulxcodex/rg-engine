//! Phase 6 (M21–M24, S19–S22, R06, B05) campaign, VOICE, SpillWarning, and persistence tests.
use second_bell::{
    contracts::BossResolution,
    phase6,
    registry::{
        CampaignFlags, Certificate, DecisionBranch, DecisionFlag, SideOutcome, SideStoryId,
        StormStage,
    },
    systems::travel::Pose,
};

fn walk_all(alt: bool, boss_res: BossResolution) -> (phase6::Phase6State, CampaignFlags) {
    let mut state = phase6::Phase6State::default();
    let mut flags = CampaignFlags {
        storm: StormStage::Rising,
        ..Default::default()
    };
    for stop in phase6::stops() {
        let use_alt = alt && stop.alt.is_some();
        let (x, z) = if use_alt {
            stop.other.as_ref().map_or((stop.x, stop.z), |o| (o.x, o.z))
        } else {
            (stop.x, stop.z)
        };
        let pose = Pose { x, z, yaw: 0. };
        assert!(
            state
                .interact(pose, &stop.id, use_alt, &mut flags, Some(boss_res))
                .is_some(),
            "failed stop {} (alt={use_alt})",
            stop.id
        );
        // Round-trip save persistence after every step.
        state = serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
    }
    (state, flags)
}

#[test]
fn phase6_mission_metadata_and_prerequisites() {
    let missions = phase6::missions();
    assert_eq!(
        missions.iter().map(|m| m.id.number()).collect::<Vec<_>>(),
        [21, 22, 23, 24]
    );
    assert_eq!(
        missions
            .iter()
            .map(|m| m.target_minutes)
            .collect::<Vec<_>>(),
        [50, 70, 55, 65]
    );
    assert_eq!(missions[0].route, ["A3", "A4", "B1"]);
    assert_eq!(missions[1].choices[0].flag, Some(DecisionFlag::Voice));
    assert_eq!(missions[3].route, ["C2", "C3", "C4"]);
    for pair in missions.windows(2) {
        assert_eq!(pair[1].prerequisites, [pair[0].id]);
    }
    assert!(
        phase6::dialogue_script()
            .iter()
            .all(|l| !l.speaker.contains(','))
    );
}

#[test]
fn phase6_voice_branches_restore_same_instruction_and_trigger_spill_warning() {
    let (pub_state, pub_flags) = walk_all(false, BossResolution::Contained);
    assert_eq!(
        pub_flags.decision(DecisionFlag::Voice),
        Some(DecisionBranch::A)
    );
    assert_eq!(pub_state.voice_public, Some(true));
    assert_eq!(
        pub_state.route_instruction.as_deref(),
        Some(phase6::PRE_CUT_DIRECTIVE)
    );
    assert_eq!(pub_flags.storm, StormStage::SpillWarning);
    assert!(pub_state.dam_cable_revealed && pub_state.descent_gear_issued);
    assert_eq!(
        pub_state.bathers.as_ref().and_then(|b| b.resolution),
        Some(BossResolution::Contained)
    );

    let (priv_state, priv_flags) = walk_all(true, BossResolution::Defeated);
    assert_eq!(
        priv_flags.decision(DecisionFlag::Voice),
        Some(DecisionBranch::B)
    );
    assert_eq!(priv_state.voice_public, Some(false));
    assert_eq!(
        priv_state.route_instruction.as_deref(),
        Some(phase6::PRE_CUT_DIRECTIVE)
    );
    assert!(priv_state.sandbag_used && priv_state.remote_booth_used && priv_state.dumbwaiter_used);
    assert_eq!(priv_flags.storm, StormStage::SpillWarning);
    assert_eq!(
        priv_state.bathers.as_ref().and_then(|b| b.resolution),
        Some(BossResolution::Defeated)
    );
}

#[test]
fn phase6_b05_common_boss_contract_and_practice_copy() {
    let mut practice = phase6::Phase6State::new_b05_practice().unwrap();
    assert!(practice.is_practice);
    practice.record_failure();
    assert_eq!(practice.failed_attempts, 1);
    assert!(!practice.show_tell_diagram());
    practice.record_failure();
    assert!(practice.show_tell_diagram());
    practice.record_failure();
    assert!(practice.offer_slower_telegraphs());
    // Practice copy returns false (never awards campaign supplies).
    assert!(!practice.resolve(BossResolution::Evaded));
    assert_eq!(practice.resolution, Some(BossResolution::Evaded));
}

#[test]
fn phase6_side_stories_and_duplicate_line_certificate() {
    let jobs = phase6::jobs();
    assert_eq!(jobs.len(), 4);

    // Pre-grant LINE via S09 so S19A yields 10 duplicate tickets instead of double capacity.
    let mut flags = CampaignFlags::default();
    let s09 = SideStoryId::new(9).unwrap();
    assert!(flags.record_side_outcome(s09, SideOutcome::ChoiceA));
    assert!(flags.certificates.contains(&Certificate::Line));
    assert_eq!(flags.duplicate_cert_tickets, 0);

    let mut state = phase6::Phase6State::default();
    for job in jobs {
        let side = SideStoryId::new(job.side_id).unwrap();
        for (j, task) in job.tasks.iter().enumerate() {
            let p = Pose {
                x: task.x,
                z: task.z,
                yaw: 0.,
            };
            // Out of reach rejected.
            assert!(!state.job_action(&mut flags, 40, Pose { x: p.x + 3., ..p }, &task.id, false));
            if j == 0 {
                // Before opensAfter rejected.
                assert!(!state.job_action(&mut flags, job.opens_after - 1, p, &task.id, false));
                // Deferral persists.
                assert!(state.job_action(&mut flags, job.opens_after, p, &task.id, true));
                assert_eq!(flags.side_outcome(side), SideOutcome::Deferred);
            }
            assert!(state.job_action(&mut flags, job.opens_after, p, &task.id, false));
            assert!(!state.job_action(&mut flags, job.opens_after, p, &task.id, false));
        }
        assert_eq!(flags.side_outcome(side), SideOutcome::ChoiceA);
    }
    assert_eq!(
        flags.duplicate_cert_tickets,
        CampaignFlags::DUPLICATE_CERT_TICKETS
    );
    assert_eq!(
        flags.favor_of(second_bell::registry::FavorFaction::Ridge),
        2
    );
    assert_eq!(flags.favor_of(second_bell::registry::FavorFaction::Dock), 2);
}
