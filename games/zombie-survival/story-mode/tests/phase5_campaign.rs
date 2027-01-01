//! Phase 5 campaign tests (M17–M20, S15–S18, R05, B04, B09, Sleeper, Clinger, BRAKE).

use second_bell::contracts::{BossResolution, EnemyKind};
use second_bell::fixtures::{FixtureOptions, fixture_after_phase};
use second_bell::phase5::{self, B04_TELL_DIAGRAM, B09_TELL_DIAGRAM, Phase5State};
use second_bell::registry::{CampaignFlags, Certificate, DecisionBranch, SideOutcome, SideStoryId};
use second_bell::runner::{MissionRunner, RunnerEvent, RunnerInput};
use second_bell::save::{CampaignSaveData, SAVE_SCHEMA_V2};
use second_bell::systems::travel::Pose;

#[test]
fn phase5_missions_validate_and_match_plan_timings() {
    let missions = phase5::missions();
    assert_eq!(missions.len(), 4);
    assert_eq!(
        missions
            .iter()
            .map(|m| m.target_minutes)
            .collect::<Vec<_>>(),
        [50, 65, 60, 65]
    );
    assert_eq!(missions[0].route, ["F4", "E1", "E2"]);
    assert_eq!(missions[1].route, ["E2", "E3", "E4"]);
    assert_eq!(missions[2].route, ["E4", "A1", "A2"]);
    assert_eq!(missions[3].route, ["A2", "A3"]);
    for m in &missions {
        m.validate().expect("valid phase 5 mission");
        assert!(!m.failure_recovery.is_empty());
        let rec = m.to_rg_story_record(rg_story::campaign::MissionState::Available);
        assert_eq!(rec.id, m.id.code());
    }
    for pair in missions.windows(2) {
        assert_eq!(pair[1].prerequisites, [pair[0].id]);
    }
    assert_eq!(
        phase5::PHASE5_ENEMY_DEBUTS,
        [EnemyKind::Sleeper, EnemyKind::Clinger]
    );
    assert_eq!(EnemyKind::Sleeper.spec().hp, 52);
    assert_eq!(EnemyKind::Clinger.spec().hp, 68);
}

#[test]
fn phase5_runner_dialogue_and_boss_triggers() {
    let fx = fixture_after_phase(1, 4, FixtureOptions::default());
    assert_eq!(fx.next_mission().code(), "M17");
    let script = phase5::dialogue_script();
    for line in &script {
        let cue = line.to_subtitle();
        assert!(!cue.speaker.contains(','));
        assert!(!cue.text.contains('['));
        assert!(!cue.text.contains('('));
        if let Some(note) = &line.acting_note {
            assert!(!cue.text.contains(note));
            assert!(!cue.speaker.contains(note));
        }
    }

    let m19 = phase5::missions().remove(2);
    let mut runner = MissionRunner::new(m19.clone(), script, fx.flags);
    for beat in &m19.beats {
        let facts = beat.objectives.iter().map(|o| (o.fact_class, 1)).collect();
        let events = runner.step(RunnerInput {
            facts,
            ..Default::default()
        });
        assert!(
            events
                .iter()
                .any(|e| matches!(e, RunnerEvent::BeatCompleted(_)))
        );
    }
    assert!(runner.completed);
}

#[test]
fn phase5_field_both_routes_radio_token_b04_contract_and_save() {
    for alt in [false, true] {
        let mut p5 = Phase5State::default();
        p5.start_rigger(false);
        p5.checkpoint_rigger(1, "counterweight_set", 10, 1, 200);
        assert!(B04_TELL_DIAGRAM.contains("scattering grit"));
        assert!(B09_TELL_DIAGRAM.contains("white handprints"));
        {
            let boss = p5.rigger.as_mut().unwrap();
            boss.record_failure();
            assert!(!boss.show_tell_diagram());
            boss.record_failure();
            assert!(boss.show_tell_diagram());
            boss.record_failure();
            assert!(boss.offer_slower_telegraphs());
        }

        for s in phase5::stops() {
            let (x, z) = if alt {
                s.other.as_ref().map_or((s.x, s.z), |o| (o.x, o.z))
            } else {
                (s.x, s.z)
            };
            let pose = Pose { x, z, yaw: 0.0 };
            let use_alt = alt && s.alt.is_some();
            assert!(
                p5.interact(
                    Pose {
                        x: x + 4.0,
                        z,
                        yaw: 0.0
                    },
                    &s.id,
                    use_alt,
                    None
                )
                .is_none()
            );
            let res = if s.boss.as_deref() == Some("B04") {
                Some(if alt {
                    BossResolution::Defeated
                } else {
                    BossResolution::Contained
                })
            } else {
                None
            };
            assert!(p5.interact(pose, &s.id, use_alt, res).is_some(), "{}", s.id);
            if s.id == "drop_radio" {
                assert!(p5.radio_with_kim);
            }
            if s.id == "gallery_grille" {
                assert!(p5.token_matched);
                assert_eq!(p5.dinner_count, 24);
            }
            p5 = serde_json::from_slice(&serde_json::to_vec(&p5).unwrap()).unwrap();
        }
        assert_eq!(p5.step, phase5::stops().len());
        assert!(!p5.radio_with_kim); // Restored at M20D.
        assert_eq!(p5.pump_pulses, 3);
        assert!(p5.inventory.contains(&"R05".into()));
        assert!(p5.inventory.contains(&"Survey lens".into()));
        assert!(p5.inventory.contains(&"Freight lift cleared".into()));
    }

    // Practice B04 never awards campaign supplies.
    let mut practice = Phase5State::default();
    practice.start_rigger(true);
    let rigger = phase5::stops()
        .iter()
        .find(|s| s.id == "rigger_boss")
        .unwrap();
    practice.step = phase5::stops()
        .iter()
        .position(|s| s.id == "rigger_boss")
        .unwrap();
    assert!(
        practice
            .interact(
                Pose {
                    x: rigger.x,
                    z: rigger.z,
                    yaw: 0.0
                },
                "rigger_boss",
                false,
                Some(BossResolution::Defeated),
            )
            .is_some()
    );
    assert!(!practice.inventory.contains(&"Freight lift cleared".into()));

    // Verify v2 save roundtrip with Phase5State.
    let mut fx = fixture_after_phase(3, 4, FixtureOptions::default());
    let p5 = Phase5State {
        dinner_count: 24,
        ..Default::default()
    };
    let bytes = fx
        .room
        .checkpoint_v2(
            false,
            CampaignSaveData {
                flags: fx.flags.clone(),
                phase5: Some(p5.clone()),
                ..Default::default()
            },
            None,
        )
        .unwrap();
    let (_, loaded, _, schema) = second_bell::Room::restore_v2(3, &bytes).unwrap();
    assert_eq!(schema, SAVE_SCHEMA_V2);
    assert_eq!(loaded.phase5.unwrap().dinner_count, 24);
}

#[test]
fn phase5_side_stories_b09_brake_and_duplicate_ticket() {
    let mut p5 = Phase5State::default();
    let mut flags = CampaignFlags::default();
    // Simulate prior S05 granting BRAKE so S16 A awards 10 duplicate trade tickets.
    assert!(flags.record_side_outcome(SideStoryId::new(5).unwrap(), SideOutcome::ChoiceA));
    assert!(flags.certificates.contains(&Certificate::Brake));

    for job in phase5::jobs() {
        let side = SideStoryId::new(job.side_id).unwrap();
        for (i, task) in job.tasks.iter().enumerate() {
            let p = Pose {
                x: task.x,
                z: task.z,
                yaw: 0.0,
            };
            if i == 0 {
                assert!(!p5.job_action(&mut flags, job.opens_after - 1, p, &task.id, false, None));
                assert!(p5.job_action(&mut flags, job.opens_after, p, &task.id, true, None));
                assert_eq!(flags.side_outcome(side), SideOutcome::Deferred);
            }
            let res = if task.boss.as_deref() == Some("B09") {
                Some(BossResolution::Contained)
            } else {
                None
            };
            assert!(p5.job_action(&mut flags, job.opens_after, p, &task.id, false, res));
            assert!(!p5.job_action(&mut flags, job.opens_after, p, &task.id, false, None));
        }
        assert_eq!(flags.side_outcome(side), SideOutcome::ChoiceA);
    }
    assert!(p5.inventory.contains(&"Rescue harness".into()));
    assert_eq!(
        flags.duplicate_cert_tickets,
        CampaignFlags::DUPLICATE_CERT_TICKETS
    );
    assert_eq!(flags.favor.values().sum::<u8>(), 4);

    // Verify S15 late turn-in.
    let mut late_p5 = Phase5State::default();
    let mut late_flags = CampaignFlags::default();
    let s15 = phase5::jobs().iter().find(|j| j.id == "S15").unwrap();
    for task in &s15.tasks {
        let p = Pose {
            x: task.x,
            z: task.z,
            yaw: 0.0,
        };
        let res = if task.boss.as_deref() == Some("B09") {
            Some(BossResolution::Evaded)
        } else {
            None
        };
        assert!(late_p5.job_action(&mut late_flags, 25, p, &task.id, task.end, res));
    }
    assert_eq!(
        late_flags.side_outcome(SideStoryId::new(15).unwrap()),
        SideOutcome::LateTurnIn(DecisionBranch::B)
    );
}
