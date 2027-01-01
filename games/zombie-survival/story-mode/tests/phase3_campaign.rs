//! Phase 3 campaign test file (M09–M12, S07–S08, R03, B02, B10).
//! Owned exclusively by the Phase 3 campaign agent.

use second_bell::fixtures::{FixtureOptions, fixture_after_phase};
use second_bell::phase3;

#[test]
fn phase3_loads_after_phase2_fixture() {
    let fx = fixture_after_phase(1, 2, FixtureOptions::default());
    assert_eq!(fx.next_mission().code(), "M09");
    let missions = phase3::missions();
    assert_eq!(missions.len(), 4);
    assert_eq!(missions[0].id, fx.next_mission());
    assert_eq!(
        missions
            .iter()
            .map(|m| m.target_minutes)
            .collect::<Vec<_>>(),
        [55, 60, 65, 60]
    );
    for mission in missions {
        use second_bell::{
            runner::{MissionRunner, RunnerInput},
            systems::opening::script,
        };
        assert!(mission.validate().is_ok());
        assert_eq!(mission.beats.len(), 4);
        assert_eq!(mission.checkpoints.len(), 4);
        assert_eq!(mission.prerequisites[0].number() + 1, mission.id.number());
        let mut run = MissionRunner::new(mission.clone(), script(&mission), Default::default());
        assert!(run.dialogue.active.is_some());
        for beat in &mission.beats {
            assert!(!beat.objectives.is_empty());
            run.step(RunnerInput {
                facts: beat.objectives.iter().map(|o| (o.fact_class, 1)).collect(),
                ..Default::default()
            });
            assert!(run.state.completed_beats.contains(&beat.id));
        }
        assert!(run.completed);
    }
}
