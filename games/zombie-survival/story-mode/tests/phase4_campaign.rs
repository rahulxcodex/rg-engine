//! Phase 4 campaign tests (M13–M16, S09–S14, R04, B03, Listener, W01–W24, NAMES).

use second_bell::contracts::{BossResolution, EnemyKind};
use second_bell::fixtures::{FixtureOptions, fixture_after_phase};
use second_bell::phase4::{self, B03_TELL_DIAGRAM, Phase4State, WORKER_ROLL};
use second_bell::registry::{
    CampaignFlags, Certificate, DecisionBranch, DecisionFlag, SideOutcome, SideStoryId,
};
use second_bell::runner::{MissionRunner, RunnerEvent, RunnerInput};
use second_bell::save::{CampaignSaveData, SAVE_SCHEMA_V2};
use second_bell::systems::travel::Pose;

#[test]
fn phase4_missions_validate_and_match_plan_timings() {
    let missions = phase4::missions();
    assert_eq!(missions.len(), 4);
    assert_eq!(
        missions
            .iter()
            .map(|m| m.target_minutes)
            .collect::<Vec<_>>(),
        [50, 65, 55, 70]
    );
    assert_eq!(missions[0].route, ["H1", "H2"]);
    assert_eq!(missions[1].route, ["H3", "G1", "G2"]);
    assert_eq!(missions[2].route, ["G2", "F1", "F2"]);
    assert_eq!(missions[3].route, ["F2", "F4"]);
    assert_eq!(missions[3].choices[1].flag, Some(DecisionFlag::Names));
    for m in &missions {
        m.validate().expect("valid phase 4 mission");
        assert!(!m.failure_recovery.is_empty());
        let rec = m.to_rg_story_record(rg_story::campaign::MissionState::Available);
        assert_eq!(rec.id, m.id.code());
    }
    for pair in missions.windows(2) {
        assert_eq!(pair[1].prerequisites, [pair[0].id]);
    }
    assert_eq!(phase4::PHASE4_ENEMY_DEBUT, EnemyKind::Listener);
    assert_eq!(EnemyKind::Listener.spec().hp, 74);
    assert_eq!(WORKER_ROLL.len(), 24);
    assert_eq!(WORKER_ROLL[10], "Ivo Kelm");
    assert_eq!(WORKER_ROLL[23], "Ana Orra");
}

#[test]
fn phase4_runner_dialogue_subtitles_and_names_decision() {
    let fx = fixture_after_phase(1, 3, FixtureOptions::default());
    assert_eq!(fx.next_mission().code(), "M13");
    let m16 = phase4::missions().remove(3);
    let script = phase4::dialogue_script();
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

    let mut runner = MissionRunner::new(m16.clone(), script, fx.flags);
    // Interrupt active dialogue in danger and verify resume when safe.
    assert!(
        runner
            .step(RunnerInput {
                in_danger: true,
                ..Default::default()
            })
            .iter()
            .any(|e| matches!(e, RunnerEvent::DialogueInterrupted))
    );
    assert!(
        runner
            .step(RunnerInput {
                in_danger: false,
                ..Default::default()
            })
            .iter()
            .any(|e| matches!(e, RunnerEvent::Subtitle(_)))
    );

    // Complete all beats of M16 and record NAMES = B (Seal).
    for beat in &m16.beats {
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
    let events = runner.step(RunnerInput {
        commit_choice: Some(("NAMES".into(), "B".into())),
        ..Default::default()
    });
    assert!(events.iter().any(|e| matches!(
        e,
        RunnerEvent::DecisionRecorded {
            flag: DecisionFlag::Names,
            branch: DecisionBranch::B
        }
    )));
}

#[test]
fn phase4_field_both_routes_b03_contract_and_save_roundtrip() {
    for alt in [false, true] {
        let mut p4 = Phase4State::default();
        let mut flags = CampaignFlags::default();
        p4.start_usher(false);
        p4.checkpoint_usher(1, "rail_ready", 12, 2, 100);
        assert!(B03_TELL_DIAGRAM.contains("cane strike"));
        {
            let boss = p4.usher.as_mut().unwrap();
            boss.record_failure();
            assert!(!boss.show_tell_diagram());
            boss.record_failure();
            assert!(boss.show_tell_diagram());
            assert!(!boss.offer_slower_telegraphs());
            boss.record_failure();
            assert!(boss.offer_slower_telegraphs());
        }

        for s in phase4::stops() {
            let (x, z) = if alt || p4.uses_alternate(&s.id) {
                s.other.as_ref().map_or((s.x, s.z), |o| (o.x, o.z))
            } else {
                (s.x, s.z)
            };
            let pose = Pose { x, z, yaw: 0.0 };
            let use_alt = alt && s.alt.is_some();
            // Reject out-of-reach attempt.
            assert!(
                p4.interact(
                    Pose {
                        x: x + 4.0,
                        z,
                        yaw: 0.0
                    },
                    &s.id,
                    use_alt,
                    &mut flags,
                    None
                )
                .is_none()
            );
            let res = if s.boss.as_deref() == Some("B03") {
                Some(if alt {
                    BossResolution::Evaded
                } else {
                    BossResolution::Contained
                })
            } else {
                None
            };
            assert!(
                p4.interact(pose, &s.id, use_alt, &mut flags, res).is_some(),
                "{}",
                s.id
            );
            // Roundtrip JSON persistence on every stop.
            p4 = serde_json::from_slice(&serde_json::to_vec(&p4).unwrap()).unwrap();
        }
        assert_eq!(p4.step, phase4::stops().len());
        assert!(p4.roll_call_heard);
        assert_eq!(p4.tray_shown, !alt);
        assert_eq!(p4.confiscation_receipt, alt);
        assert_eq!(
            flags.decision(DecisionFlag::Names),
            Some(if alt {
                DecisionBranch::B
            } else {
                DecisionBranch::A
            })
        );
        assert!(p4.inventory.contains(&"R04".into()));
        assert!(
            p4.inventory
                .contains(&"Usher cane on memorial chair".into())
        );
    }

    // Practice B03 never awards campaign supplies.
    let mut practice = Phase4State::default();
    let mut pflags = CampaignFlags::default();
    practice.start_usher(true);
    let usher = phase4::stops()
        .iter()
        .find(|s| s.id == "usher_boss")
        .unwrap();
    practice.step = phase4::stops()
        .iter()
        .position(|s| s.id == "usher_boss")
        .unwrap();
    assert!(
        practice
            .interact(
                Pose {
                    x: usher.x,
                    z: usher.z,
                    yaw: 0.0
                },
                "usher_boss",
                false,
                &mut pflags,
                Some(BossResolution::Defeated),
            )
            .is_some()
    );
    assert!(
        !practice
            .inventory
            .contains(&"Usher cane on memorial chair".into())
    );

    // Verify v2 save schema roundtrip with Phase4State.
    let mut fx = fixture_after_phase(2, 3, FixtureOptions::default());
    let p4 = Phase4State {
        press_stopped: true,
        ..Default::default()
    };
    let bytes = fx
        .room
        .checkpoint_v2(
            false,
            CampaignSaveData {
                flags: fx.flags.clone(),
                phase4: Some(p4.clone()),
                ..Default::default()
            },
            None,
        )
        .unwrap();
    let (_, loaded, _, schema) = second_bell::Room::restore_v2(2, &bytes).unwrap();
    assert_eq!(schema, SAVE_SCHEMA_V2);
    assert_eq!(loaded.phase4.unwrap().press_stopped, p4.press_stopped);
}

#[test]
fn phase4_side_stories_certificates_and_late_turn_in() {
    let mut p4 = Phase4State::default();
    let mut flags = CampaignFlags::default();
    for job in phase4::jobs() {
        let side = SideStoryId::new(job.side_id).unwrap();
        for (i, task) in job.tasks.iter().enumerate() {
            let p = Pose {
                x: task.x,
                z: task.z,
                yaw: 0.0,
            };
            if i == 0 {
                // Locked before opens_after.
                assert!(!p4.job_action(&mut flags, job.opens_after - 1, p, &task.id, false));
                // Defer works and stays resumable.
                assert!(p4.job_action(&mut flags, job.opens_after, p, &task.id, true));
                assert_eq!(flags.side_outcome(side), SideOutcome::Deferred);
            }
            assert!(p4.job_action(&mut flags, job.opens_after, p, &task.id, false));
            assert!(!p4.job_action(&mut flags, job.opens_after, p, &task.id, false));
        }
        assert_eq!(flags.side_outcome(side), SideOutcome::ChoiceA);
    }
    assert!(flags.certificates.contains(&Certificate::Line));
    assert!(flags.certificates.contains(&Certificate::Witness));
    assert_eq!(flags.favor.values().sum::<u8>(), 6);

    // Late turn-in for S13 still grants Choice A/B outcome cleanly.
    let mut late_p4 = Phase4State::default();
    let mut late_flags = CampaignFlags::default();
    let s13 = phase4::jobs().iter().find(|j| j.id == "S13").unwrap();
    for task in &s13.tasks {
        let p = Pose {
            x: task.x,
            z: task.z,
            yaw: 0.0,
        };
        assert!(late_p4.job_action(&mut late_flags, 20, p, &task.id, task.end));
    }
    assert_eq!(
        late_flags.side_outcome(SideStoryId::new(13).unwrap()),
        SideOutcome::LateTurnIn(DecisionBranch::B)
    );
}
