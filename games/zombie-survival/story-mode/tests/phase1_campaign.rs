//! Phase 1 campaign and side-story persistence.
use second_bell::{
    phase1,
    registry::{CampaignFlags, DecisionBranch, DecisionFlag, SideOutcome, SideStoryId},
    systems::{
        opening::{Opening, job_action},
        travel::Pose,
    },
};

#[test]
fn phase1_routes_and_power() {
    let missions = phase1::missions();
    assert_eq!(
        missions
            .iter()
            .map(|m| m.target_minutes)
            .collect::<Vec<_>>(),
        [45, 55, 60, 65]
    );
    assert_eq!(missions[3].route, ["J3", "J4", "I3"]);
    assert_eq!(missions[3].choices[0].flag, Some(DecisionFlag::Power));
    for pair in missions.windows(2) {
        assert_eq!(pair[1].prerequisites, [pair[0].id]);
    }
}

#[test]
fn jobs_require_handoff_and_survive_deferral_and_late_return() {
    let jobs: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../phase1-jobs.json")).unwrap();
    assert_eq!(jobs.len(), 4);
    for (i, job) in jobs.iter().enumerate() {
        let mut opening = Opening::default();
        let mut flags = CampaignFlags::default();
        let side = SideStoryId::new(i as u8 + 1).unwrap();
        for (j, q) in job["tasks"].as_array().unwrap().iter().enumerate() {
            let p = Pose {
                x: q["x"].as_f64().unwrap(),
                z: q["z"].as_f64().unwrap(),
                yaw: 0.,
            };
            let id = q["id"].as_str().unwrap();
            assert!(!job_action(
                &mut opening,
                &mut flags,
                40,
                Pose { x: p.x + 2., ..p },
                id,
                false
            ));
            if j == 0 {
                assert!(!job_action(&mut opening, &mut flags, i as u8, p, id, false));
                assert!(job_action(
                    &mut opening,
                    &mut flags,
                    i as u8 + 1,
                    p,
                    id,
                    true
                ));
                assert_eq!(flags.side_outcome(side), SideOutcome::Deferred);
            }
            assert!(job_action(
                &mut opening,
                &mut flags,
                40,
                p,
                id,
                q["end"] == true
            ));
            assert!(!job_action(&mut opening, &mut flags, 40, p, id, false));
            opening = serde_json::from_slice(&serde_json::to_vec(&opening).unwrap()).unwrap();
        }
        assert_eq!(
            flags.side_outcome(side),
            SideOutcome::LateTurnIn(DecisionBranch::B)
        );
        assert_eq!(flags.favor.values().sum::<u8>(), 1);
    }
}
