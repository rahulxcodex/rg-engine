//! Phase 7 (M25–M28, S23–S24, R07, B06) campaign, CREW, enemy debut, and persistence tests.
use second_bell::{
    contracts::{BossResolution, EnemyKind},
    phase7,
    registry::{
        CampaignFlags, DecisionBranch, DecisionFlag, FavorFaction, SideOutcome, SideStoryId,
    },
    systems::travel::Pose,
};

fn walk_all(alt: bool, boss_res: BossResolution, flags: &mut CampaignFlags) -> phase7::Phase7State {
    let mut state = phase7::Phase7State::default();
    for stop in phase7::stops() {
        let use_alt = alt && stop.alt.is_some();
        let (x, z) = if use_alt {
            stop.other.as_ref().map_or((stop.x, stop.z), |o| (o.x, o.z))
        } else {
            (stop.x, stop.z)
        };
        let pose = Pose { x, z, yaw: 0. };
        assert!(
            state
                .interact(pose, &stop.id, use_alt, flags, Some(boss_res))
                .is_some(),
            "failed stop {} (alt={use_alt})",
            stop.id
        );
        state = serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
    }
    state
}

#[test]
fn phase7_mission_metadata_and_enemy_debuts() {
    let missions = phase7::missions();
    assert_eq!(
        missions.iter().map(|m| m.id.number()).collect::<Vec<_>>(),
        [25, 26, 27, 28]
    );
    assert_eq!(
        missions
            .iter()
            .map(|m| m.target_minutes)
            .collect::<Vec<_>>(),
        [60, 55, 65, 60]
    );
    assert_eq!(missions[0].route, ["C4", "D1", "D2"]);
    assert_eq!(missions[2].choices[0].flag, Some(DecisionFlag::Crew));
    assert_eq!(missions[3].route, ["H3", "H1"]);
    assert_eq!(
        phase7::PHASE7_ENEMY_DEBUTS,
        [EnemyKind::BellCarrier, EnemyKind::Shadow]
    );
    for pair in missions.windows(2) {
        assert_eq!(pair[1].prerequisites, [pair[0].id]);
    }
    assert!(
        phase7::dialogue_script()
            .iter()
            .all(|l| !l.speaker.contains(','))
    );
}

#[test]
fn phase7_crew_branches_s09_s10_checks_and_coil_carbine() {
    let mut flags_a = CampaignFlags::default();
    flags_a.record_side_outcome(SideStoryId::new(9).unwrap(), SideOutcome::ChoiceA);
    flags_a.record_side_outcome(SideStoryId::new(10).unwrap(), SideOutcome::ChoiceB);
    let a = walk_all(false, BossResolution::Contained, &mut flags_a);
    assert_eq!(
        flags_a.decision(DecisionFlag::Crew),
        Some(DecisionBranch::A)
    );
    assert_eq!(a.hand_brake_crew, Some(true));
    assert!(a.s09_crane_checked && a.s10_coats_checked);
    assert!(a.coil_carbine_unlocked && a.saye_phone_revealed);
    assert_eq!(
        a.apron.as_ref().and_then(|b| b.resolution),
        Some(BossResolution::Contained)
    );

    let mut flags_b = CampaignFlags::default();
    let b = walk_all(true, BossResolution::Defeated, &mut flags_b);
    assert_eq!(
        flags_b.decision(DecisionFlag::Crew),
        Some(DecisionBranch::B)
    );
    assert_eq!(b.hand_brake_crew, Some(false));
    assert!(b.bypass_quiet && b.basket_used && b.bell_strap_cut && b.cold_conveyor_used);
    assert!(b.catch_rail_used && !b.s09_crane_checked && !b.s10_coats_checked);
    assert!(b.coil_carbine_unlocked && b.saye_phone_revealed);
}

#[test]
fn phase7_b06_common_boss_contract_and_side_stories() {
    let mut practice = phase7::Phase7State::new_b06_practice().unwrap();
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

    let jobs = phase7::jobs();
    assert_eq!(jobs.len(), 2);
    let mut flags = CampaignFlags::default();
    let mut state = phase7::Phase7State::default();
    for job in jobs {
        let side = SideStoryId::new(job.side_id).unwrap();
        for (j, task) in job.tasks.iter().enumerate() {
            let p = Pose {
                x: task.x,
                z: task.z,
                yaw: 0.,
            };
            if j == 0 {
                assert!(!state.job_action(&mut flags, job.opens_after - 1, p, &task.id, false));
                assert!(state.job_action(&mut flags, job.opens_after, p, &task.id, true));
                assert_eq!(flags.side_outcome(side), SideOutcome::Deferred);
            }
            assert!(state.job_action(&mut flags, job.opens_after, p, &task.id, false));
        }
        assert_eq!(flags.side_outcome(side), SideOutcome::ChoiceA);
    }
    assert_eq!(flags.favor_of(FavorFaction::Ridge), 1);
    assert_eq!(flags.favor_of(FavorFaction::Clinic), 1);
}
