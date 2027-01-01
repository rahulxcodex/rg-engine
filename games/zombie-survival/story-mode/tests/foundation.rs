//! Foundation verification suite covering registry, mission/dialogue validation,
//! subtitle stripping, v1->v2 save migration, shared contracts, prior-phase fixtures
//! (0..=9), and the headless 60 Hz mission runner.

use second_bell::contracts::{
    BossContractState, BossPhaseCheckpoint, BossResolution, CompanionCommand, CompanionState,
    EnemyKind,
};
use second_bell::dialogue::{
    DeliveryChannel, DialogueLine, DialogueState, DialogueTrigger, parse_speaker_label,
    strip_stage_notes,
};
use second_bell::fixtures::{FixtureOptions, fixture_after_phase};
use second_bell::mission::{BeatDef, MissionDef, ObjectiveDef};
use second_bell::registry::{
    BossId, CampaignFlags, Certificate, DecisionBranch, DecisionFlag, FavorFaction, FragmentId,
    MissionId, SideOutcome, SideStoryId, StormStage,
};
use second_bell::runner::{MissionRunner, RunnerEvent, RunnerInput};
use second_bell::save::{CampaignSaveData, SAVE_SCHEMA_V1, SAVE_SCHEMA_V2, decode_and_migrate};
use second_bell::valley::{AnchorId, DistrictId};
use second_bell::{Room, phase1, phase2, phase3};

#[test]
fn registry_ids_certificates_and_duplicate_tickets() {
    assert_eq!(MissionId::all().count(), 40);
    assert_eq!(SideStoryId::all().count(), 24);
    assert_eq!(FragmentId::all().count(), 9);
    assert_eq!(BossId::all().count(), 10);

    assert_eq!(MissionId::parse("M01").unwrap().phase(), 1);
    assert_eq!(MissionId::parse("M05").unwrap().phase(), 2);
    assert_eq!(MissionId::parse("M09").unwrap().phase(), 3);
    assert_eq!(MissionId::parse("M40").unwrap().phase(), 10);
    assert_eq!(MissionId::parse("M41"), None);

    assert_eq!(
        BossId::parse("B01").unwrap().main_mission(),
        MissionId::new(8)
    );
    assert_eq!(
        BossId::parse("B10").unwrap().side_story(),
        SideStoryId::new(8)
    );

    let mut flags = CampaignFlags::default();
    assert!(!flags.cable_departure_unlocked());
    assert_eq!(flags.missing_certificates().len(), 3);

    assert!(flags.record_side_outcome(SideStoryId::new(5).unwrap(), SideOutcome::ChoiceA));
    assert!(flags.certificates.contains(&Certificate::Brake));
    // Duplicate BRAKE via S16 earns 10 trade tickets, never double capacity.
    assert!(flags.record_side_outcome(SideStoryId::new(16).unwrap(), SideOutcome::ChoiceA));
    assert_eq!(flags.duplicate_cert_tickets, 10);
    // Already-resolved side story cannot be overwritten.
    assert!(!flags.record_side_outcome(SideStoryId::new(5).unwrap(), SideOutcome::ChoiceB));

    assert!(flags.record_side_outcome(SideStoryId::new(8).unwrap(), SideOutcome::ChoiceA));
    assert!(flags.record_side_outcome(SideStoryId::new(9).unwrap(), SideOutcome::ChoiceA));
    assert!(flags.cable_departure_unlocked());

    flags.add_favor(FavorFaction::Clinic, 2);
    assert_eq!(flags.favor_of(FavorFaction::Clinic), 2);
    flags.hold_private_item("clinic_lamp");
    assert!(flags.has_private_item_hold());
    assert!(flags.resolve_private_item("clinic_lamp"));
    assert!(!flags.has_private_item_hold());
}

#[test]
fn mission_validation_and_rg_story_conversion() {
    let valid_json = r#"{
        "id": 1,
        "title": "Take a number",
        "route": ["I1", "I2"],
        "target_minutes": 45,
        "beats": [{
            "id": "M01A",
            "target_minutes": 10,
            "summary": "Play the opening on West Road.",
            "objectives": [{
                "id": "step_out",
                "fact_class": 1,
                "threshold": 1,
                "label": "Step out on West Road"
            }]
        }],
        "checkpoints": [{
            "id": "M01_CP1",
            "beat_id": "M01A",
            "anchor": "I1",
            "preserve_props": true
        }]
    }"#;
    let def = MissionDef::from_json(valid_json).unwrap();
    let rec = def.to_rg_story_record(rg_story::campaign::MissionState::Available);
    assert_eq!(rec.id, "M01");
    assert_eq!(rec.objectives.len(), 1);

    // Invalid JSON or missing beats must return Err, never panic.
    assert!(MissionDef::from_json("not json").is_err());
    let mut bad = def;
    bad.checkpoints[0].beat_id = "MISSING".into();
    assert!(bad.validate().is_err());
}

#[test]
fn dialogue_once_only_interrupt_resume_and_no_acting_notes_in_subtitles() {
    assert_eq!(
        parse_speaker_label("Lev, shadowing, low"),
        (
            "Lev".into(),
            DeliveryChannel::InPerson,
            Some("shadowing, low".into())
        )
    );
    assert_eq!(
        parse_speaker_label("Nara, radio"),
        ("Nara".into(), DeliveryChannel::Radio, None)
    );
    assert_eq!(
        parse_speaker_label("PA, Lev"),
        ("Lev".into(), DeliveryChannel::Pa, None)
    );
    assert_eq!(
        strip_stage_notes("Clear the square. [distant horn] (softly)"),
        "Clear the square."
    );

    let line = DialogueLine {
        id: "M07C_SHADOW".into(),
        speaker: "Lev, shadowing, low".into(),
        text: "He’s cutting across the points.".into(),
        subtitle: None,
        trigger: DialogueTrigger::OnBeatStart("M07C".into()),
        once_only: true,
        channel: DeliveryChannel::InPerson,
        location: Some("Switchyard".into()),
        acting_note: Some("keep voice down".into()),
    };

    let mut state = DialogueState::default();
    let cue = state.enqueue(line.clone(), false).unwrap();
    assert_eq!(cue.speaker, "Lev");
    assert_eq!(cue.text, "He’s cutting across the points.");
    assert!(!cue.speaker.contains("shadowing"));
    assert!(!cue.text.contains("keep voice down"));

    // Danger interrupts active line and resumes when safe.
    assert!(state.interrupt_for_danger());
    assert!(state.active.is_none());
    assert!(state.resume_if_safe(true).is_none());
    let resumed = state.resume_if_safe(false).unwrap();
    assert_eq!(resumed.line_id, "M07C_SHADOW");

    // Once-only suppresses repeat playback.
    assert!(state.finish_active(false).is_none());
    assert!(state.enqueue(line, false).is_none());
}

#[test]
fn save_v1_migrates_to_v2_on_copy_and_preserves_progress() {
    let mut room = Room::new(5);
    assert!(room.complete(1));
    assert!(room.complete(8));
    let v1_bytes = room.checkpoint(false).unwrap();
    let v1_copy = v1_bytes.clone();

    let (v2, original_schema) = decode_and_migrate(&v1_bytes).unwrap();
    assert_eq!(original_schema, SAVE_SCHEMA_V1);
    assert_eq!(v2.schema, SAVE_SCHEMA_V2);
    assert_eq!(v2.campaign.flags.storm, StormStage::Rising);
    assert_eq!(v1_bytes, v1_copy); // Input bytes untouched.

    // Room::restore accepts both v1 and v2 seamlessly.
    let _restored_v1 = Room::restore(5, &v1_bytes).unwrap();
    let v2_bytes = room
        .checkpoint_v2(
            false,
            CampaignSaveData {
                flags: v2.campaign.flags,
                ..CampaignSaveData::default()
            },
            None,
        )
        .unwrap();
    let (_, camp, _, src_schema) = Room::restore_v2(5, &v2_bytes).unwrap();
    assert_eq!(src_schema, SAVE_SCHEMA_V2);
    assert_eq!(camp.flags.storm, StormStage::Rising);

    // Corrupt payloads return Err, never panic.
    assert!(decode_and_migrate(b"{bad").is_err());
}

#[test]
fn contracts_enemies_companions_and_common_boss_rules() {
    let w = EnemyKind::Walker.spec();
    assert_eq!((w.hp, w.damage, w.telegraph_ticks), (82, 12, 48));
    let s = EnemyKind::Shadow.spec();
    assert_eq!((s.hp, s.damage, s.telegraph_ticks), (138, 21, 60));

    let mut comp = CompanionState {
        id: "CAST_Inez_Tal".into(),
        command: CompanionCommand::Wait,
        rally_anchor: None,
        route_blocked: false,
        injured: false,
        recovering: false,
    };
    comp.issue(
        CompanionCommand::CoverDoor,
        Some(AnchorId::new(DistrictId::I, 1)),
    );
    assert_eq!(comp.command.lev_line(), "Watch that door.");
    assert_eq!(comp.command.reply_line(), "I've got the door.");

    let mut boss = BossContractState::new(BossId::new(1).unwrap(), false);
    boss.checkpoint_phase(BossPhaseCheckpoint {
        boss: BossId::new(1).unwrap(),
        phase: 1,
        objective_state: "lever_0".into(),
        kit_stock: 4,
        remaining_cache: 2,
        tick: 120,
    });
    assert!(!boss.show_tell_diagram());
    boss.record_failure();
    assert!(!boss.show_tell_diagram());
    boss.record_failure();
    assert!(boss.show_tell_diagram());
    assert!(!boss.offer_slower_telegraphs());
    boss.record_failure();
    assert!(boss.offer_slower_telegraphs());
    assert!(boss.resolve(BossResolution::Contained));

    let mut practice = BossContractState::new(BossId::new(1).unwrap(), true);
    assert!(!practice.resolve(BossResolution::Defeated));
}

#[test]
fn fixtures_support_all_prior_phases_zero_through_nine() {
    for prior in 0..=9 {
        let mut fx = fixture_after_phase(
            1,
            prior,
            FixtureOptions {
                include_side_stories: true,
                include_fragments: true,
                default_branch: DecisionBranch::A,
            },
        );
        assert_eq!(fx.after_phase, prior);
        assert_eq!(fx.next_mission().number(), prior * 4 + 1);
        let bytes = fx.to_save_v2_bytes().unwrap();
        let (_, _, _, schema) = Room::restore_v2(1, &bytes).unwrap();
        assert_eq!(schema, SAVE_SCHEMA_V2);
        if prior >= 1 {
            assert_eq!(
                fx.flags.decision(DecisionFlag::Power),
                Some(DecisionBranch::A)
            );
        }
        if prior >= 4 {
            assert!(fx.flags.cable_departure_unlocked());
        }
    }
}

#[test]
fn headless_mission_runner_is_deterministic_and_registers_three_phases() {
    assert_eq!(
        phase1::missions()
            .iter()
            .map(|m| m.id.number())
            .collect::<Vec<_>>(),
        [1, 2, 3, 4]
    );
    assert_eq!(
        phase2::missions()
            .iter()
            .map(|m| m.id.number())
            .collect::<Vec<_>>(),
        [5, 6, 7, 8]
    );
    assert_eq!(
        phase3::missions()
            .iter()
            .map(|m| m.id.number())
            .collect::<Vec<_>>(),
        [9, 10, 11, 12]
    );

    let mission = MissionDef {
        id: MissionId::new(1).unwrap(),
        title: "Synthetic smoke test".into(),
        route: vec!["I1".into()],
        target_minutes: 1,
        beats: vec![BeatDef {
            id: "B1".into(),
            target_minutes: 1,
            summary: "Test beat".into(),
            objectives: vec![ObjectiveDef {
                id: "o1".into(),
                fact_class: 7,
                threshold: 2,
                label: "Emit fact 7 twice".into(),
            }],
            join: Default::default(),
        }],
        choices: vec![],
        checkpoints: vec![],
        failure_recovery: vec![],
        prerequisites: vec![],
        reward_id: None,
    };

    let mut runner = MissionRunner::new(mission, vec![], CampaignFlags::default());
    assert!(
        runner
            .step(RunnerInput {
                paused: true,
                facts: vec![(7, 2)],
                ..RunnerInput::default()
            })
            .is_empty()
    );
    assert_eq!(runner.tick, 0);

    assert!(
        runner
            .step(RunnerInput {
                facts: vec![(7, 1)],
                ..RunnerInput::default()
            })
            .is_empty()
    );
    let ev = runner.step(RunnerInput {
        facts: vec![(7, 1)],
        ..RunnerInput::default()
    });
    assert!(ev.contains(&RunnerEvent::MissionCompleted(MissionId::new(1).unwrap())));
    assert!(runner.completed);
}
