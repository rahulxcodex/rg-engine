//! Whole-engine end-to-end validation suite for handoffs across the headless engine crates.

use glam::{Quat, Vec2, Vec3};
use rg_animation::markers::{ClipMarker, MarkerTracker};
use rg_assets::graph::{AssetGraph, CookSettings, DependencyKind, IncrementalCooker};
use rg_assets::id::{
    AssetId, AssetKind, AssetMeta, CompatibilityVersions, PlatformVariantTag, RevisionClass,
};
use rg_assets::pack::{HmacStagingVerifier, PackPartition, pack_project};
use rg_assets::upgrade::UpgradeManager;
use rg_audio::{
    AudioBus, AudioEngine, AudioEngineConfig, MotionSegment, MotionStepReport, SoundOccurrenceKind,
    SoundPlaySpec, StepAccumulatorConfig, VoiceClass,
};
use rg_core::{
    ActionEdge, ActionEdgeKind, ActionId, ActionInstanceId, ActionOrigin, AllowAllDisclosure,
    AudiencePolicy, ConnectionGen, EngineVersions, EntityId, EventId, GrantRevision, InputCategory,
    LocaleId, NoOcclusion, Obscurant, Pose, RegionId, RoomId, SeatId, SoundBankId, SubtitleKey,
    SystemId, TeamDisclosureRule, TeamId, TickCommand,
};
use rg_effects::abilities::{RoleId, RosterSelector, sight_visible_through_obscurants};
use rg_effects::batch::{CombatantState, DamageProposal, HealProposal, resolve_effect_batch};
use rg_equipment::catalog::{reference_catalog, validate_catalog};
use rg_equipment::state::EquippedInstance;
use rg_infra::hash::sha256;
use rg_infra::math::DefensePool;
use rg_infra::memory::DeviceProfileBudgets;
use rg_infra::platform::{LaunchModule, resolve_launch_profile};
use rg_infra::vfs::{AtomicSlotStore, MemoryStorageBackend};
use rg_input::{
    BotIntentInput, DeviceId, InputBundle, InputMapper, InputMapperConfig, KeyCode, RawInputEvent,
    ReceiverConfig, ServerCommandReceiver, encode_input_bundle,
};
use rg_modes::modes::{
    DeathmatchMode, MatchOutcome, ModeEliminationEvent, RelayRackMode, TiePolicy,
};
use rg_net::prediction::{HistoricalTargetState, PredictionBuffer, RewindHistory};
use rg_net::replication::{
    RecipientReplicator, ReplicatedSource, ReplicationOp, apply_op_with_tombstones,
};
use rg_physics::{
    Character, ColliderKey, ColliderShape, Layers, MotionIntent, MotorSettings, QueryFilter,
    QueryScene, SceneCollider, SurfaceId,
};
use rg_render::{Camera, Projection};
use rg_story::campaign::{
    CampaignState, MissionRecord, MissionState, ObjectiveJoin, ObjectiveProgress,
};
use rg_story::checkpoint::{StoryCheckpoint, convert_solo_to_shared};
use rg_story::coop::{SharedDecisionVote, SharedVotePolicy};
use rg_tools::export::PortableProjectArchive;
use rg_tools::project::{
    ComponentKind, FieldValue, ObjectId as ToolObjId, ProjectDocument, ProjectObject,
};
use rg_tools::transaction::{AutosaveJournal, EditOp, TransactionStack};
use rg_tools::validators::validate_watchdog_layout;
use rg_validation::gates::{
    CanaryMetrics, RollbackDrill, RolloutDecision, decide_rollout, evaluate_frame_budget,
    evaluate_host_sim_budget,
};
use rg_validation::harness::{ComparableRun, RunMetadata, TickDigestRecord, compare_runs};
use rg_watchdog::fixtures::{WatchdogFixtureKind, build_fixture};
use rg_watchdog::knowledge::{DisclosureSurface, ObjectiveKnowledge, ObjectiveKnowledgeTracker};
use rg_watchdog::round::{WatchdogRoundOutcome, assert_paired_secrecy, evaluate_round_outcome};
use rg_world::ai::{Goal, Guard, Link, Navigation, WaypointId};
use rg_world::scene::{Object, ObjectId, Scene};
use rg_world::script::{FlagId, Node, Script, ScriptRunner, Trigger};
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

#[test]
fn exercise_01_doorway_physics_audio_animation_input_scene_script_ai_render() {
    // Render camera zoom preserves center ray at 1x/2x/4x/8x.
    let cam = Camera {
        id: EntityId::new(1, 1),
        revision: 0,
        pose: Pose::IDENTITY,
        projection: Projection::Perspective {
            vertical_fov: 90f32.to_radians(),
            magnification: 1.0,
        },
        near: 0.1,
        far: 100.0,
        aspect_cap: 2.0,
    };
    let (eye, dir) = cam.center_ray();
    for mag in [1.0, 2.0, 4.0, 8.0] {
        let f = Camera {
            projection: Projection::Perspective {
                vertical_fov: 90f32.to_radians(),
                magnification: mag,
            },
            ..cam
        }
        .frame(1280, 720)
        .unwrap();
        let p = f.view_projection.project_point3(eye + dir * 10.0);
        assert!(Vec2::new(p.x, p.y).length() < 1e-4);
    }

    // A mapped keyboard command traverses the wire codec and the server's tick queue.
    let scene = Scene::stage(
        1,
        [Object {
            id: ObjectId(1),
            parent: None,
            local_pose: Pose::IDENTITY,
            enabled: true,
        }],
    )
    .unwrap();
    let entity = scene.resolve(ObjectId(1)).unwrap();
    let player_seat = SeatId(1);
    let listener = SeatId(2);
    let room = RoomId(1);
    let region = RegionId(4);
    let mut mapper = InputMapper::new(
        InputMapperConfig {
            session_epoch: 1,
            connection_gen: ConnectionGen(1),
            seat: player_seat,
            ..Default::default()
        },
        rg_input::InputProfile::default(),
        rg_input::PlaylistInputPolicy::default(),
    );
    mapper.push_event(
        1,
        DeviceId(1),
        RawInputEvent::Key {
            key: KeyCode::KeyW,
            pressed: true,
        },
    );
    let mut receiver = ServerCommandReceiver::new(ReceiverConfig {
        session_epoch: 1,
        ..Default::default()
    });
    receiver
        .register_seat(player_seat, ConnectionGen(1))
        .unwrap();

    // Feed actual collision-resolved ground segments into stride and hearing.
    let floor = SceneCollider::solid(
        ColliderShape::cuboid(Vec3::new(10.0, 0.5, 10.0)).unwrap(),
        Pose::at(Vec3::new(0.0, -0.5, 0.0)).unwrap(),
        SurfaceId(1),
    );
    let qscene =
        QueryScene::from_colliders([(ColliderKey::new(EntityId::new(1, 100), 0), floor)]).unwrap();
    let mut actor =
        Character::spawn(entity, Vec3::ZERO, MotorSettings::default(), &qscene).unwrap();
    assert!(actor.support().is_some());
    let mut audio = AudioEngine::new_offline(AudioEngineConfig {
        listener_seat: listener,
        listener_team: Some(TeamId(1)),
        steps: StepAccumulatorConfig {
            world_epoch: 1,
            ..Default::default()
        },
        ..Default::default()
    });
    audio.set_listener(Default::default(), room);
    audio.set_muted(true);
    let mut footsteps = Vec::new();
    for tick in 0..60 {
        let mapped = mapper.build_next_tick_command(None);
        assert_eq!(mapped.intended_tick, tick);
        let bundle = InputBundle {
            session_epoch: 1,
            connection_gen: ConnectionGen(1),
            seat: player_seat,
            commands: vec![mapped],
        };
        let encoded = encode_input_bundle(&bundle).unwrap();
        assert_eq!(receiver.ingest_bundle(tick, &encoded), [Ok(tick)]);
        let cmd = receiver.finalize_tick_for_seat(player_seat, tick).unwrap();
        assert!(cmd.move_vec().y > 0.0);
        let grounded_before = actor.support().is_some();
        let report = actor
            .tick(
                &qscene,
                MotionIntent {
                    movement: cmd.move_vec(),
                    ..Default::default()
                },
            )
            .unwrap();
        let step = MotionStepReport {
            tick,
            actor: entity,
            actor_gen: 1,
            gait: rg_audio::Gait::Walk,
            stance: rg_audio::Stance::Standing,
            grounded_before,
            grounded_after: actor.support().is_some(),
            landing_impact_speed: report.landing_speed.unwrap_or_default(),
            touchdown_point: None,
            landing_surface: None,
            teleported_or_respawned: false,
            segments: report
                .ground_segments
                .into_iter()
                .map(|segment| MotionSegment {
                    start: segment.from,
                    end: segment.to,
                    length: segment.distance(),
                    surface: segment.surface,
                    is_teleport: false,
                    counts_toward_stride: true,
                })
                .collect(),
        };
        footsteps.extend(audio.process_motion(&step, Some(TeamId(2)), room, Some(region)));
    }
    let mut sound = footsteps.into_iter().next().unwrap_or_else(|| {
        panic!(
            "expected footstep at feet {:?} and stride phase {}",
            actor.feet(),
            audio.steps.phase_fraction(entity)
        )
    });
    assert!(matches!(
        sound.kind,
        SoundOccurrenceKind::Footstep {
            surface: SurfaceId(1),
            ..
        }
    ));
    assert!(actor.feet().z < sound.world_position.z);
    sound.subtitle_key = Some(SubtitleKey(1));
    let visible = AllowAllDisclosure::default();
    audio.submit_event(
        &sound,
        SoundPlaySpec::simple(
            SoundBankId(1),
            AudioBus::World,
            VoiceClass::WorldSfx,
            1.0,
            0.0,
        ),
        &visible,
        &NoOcclusion,
    );
    assert_eq!(audio.captions.active().len(), 1);
    let mut samples = [1.0; 32];
    audio.render_block(sound.tick, &mut samples);
    assert_eq!(samples, [0.0; 32]);

    // Script dispatches checkpoint flag once on physics event.
    let script = Script::new(
        0,
        vec![
            Node::SetFlag {
                flag: FlagId(1),
                value: true,
                next: 1,
            },
            Node::End,
        ],
    )
    .unwrap();
    let mut runner = ScriptRunner::new(script);
    let ev = EventId {
        epoch: 1,
        tick: 1,
        system: SystemId::Physics,
        order: 0,
    };
    let d = runner
        .advance(
            1,
            &scene,
            &[Trigger {
                owner: entity,
                fact: ev,
            }],
        )
        .unwrap();
    assert_eq!(d.requests.len(), 1);

    // Guard consumes authorized region-only cue and selects patrol/investigate deterministically.
    let nav = Navigation::new(
        [
            (WaypointId(1), Vec3::ZERO),
            (WaypointId(2), Vec3::new(0.0, 0.0, -5.0)),
        ],
        [Link {
            from: WaypointId(1),
            to: WaypointId(2),
            cost: NonZeroU32::new(1).unwrap(),
            open: true,
        }],
    )
    .unwrap();
    let mut guard = Guard::new(WaypointId(1), NonZeroU32::new(120).unwrap());
    let rule = TeamDisclosureRule {
        owner_team: TeamId(2),
        exact_revealed_to_enemies: false,
        hint_region: Some(region),
        revision: GrantRevision(1),
    };
    let stim = audio
        .evaluate_ai_hearing(
            &sound,
            listener,
            Some(TeamId(1)),
            Vec3::ZERO,
            room,
            &rule,
            &NoOcclusion,
        )
        .unwrap();
    guard.observe_hearing(sound.tick, stim, &nav, |r| {
        (r == region).then_some(WaypointId(2))
    });
    assert_eq!(guard.goal(sound.tick), Goal::Investigate(WaypointId(2)));

    // Animation marker skip 38->42 crosses 40 once.
    let mut mt = MarkerTracker::default();
    let act = ActionInstanceId {
        epoch: 1,
        actor: entity,
        actor_gen: 1,
        origin: ActionOrigin::System { seq: 1 },
        ordinal: 1,
    };
    assert_eq!(
        mt.advance(
            act,
            60,
            false,
            Some(38),
            42,
            &[ClipMarker {
                tick_offset: 40,
                marker_id: 9,
                layer: 0
            }],
            false
        )
        .len(),
        1
    );
}

#[test]
fn exercise_02_offline_story_and_shared_coop_without_fps_dependency() {
    // Profile subtraction: offline story contains zero network/FPS modules.
    let mods = [
        LaunchModule {
            id: "story_entry".into(),
            version: 1,
            enabled: true,
            required_deps: vec!["world".into(), "story".into()],
            optional_deps: vec![],
        },
        LaunchModule {
            id: "story".into(),
            version: 1,
            enabled: true,
            required_deps: vec!["world".into()],
            optional_deps: vec![],
        },
        LaunchModule {
            id: "world".into(),
            version: 1,
            enabled: true,
            required_deps: vec![],
            optional_deps: vec![],
        },
        LaunchModule {
            id: "fps".into(),
            version: 1,
            enabled: false,
            required_deps: vec![],
            optional_deps: vec![],
        },
    ];
    let prof = resolve_launch_profile(&["story_entry"], &mods).unwrap();
    assert!(!prof.startup_order.iter().any(|m| m == "fps"));

    let mut camp = CampaignState::new("solo_0", "ch1");
    camp.missions.insert(
        "m1".into(),
        MissionRecord {
            id: "m1".into(),
            state: MissionState::Available,
            prerequisites: vec![],
            objectives: vec![ObjectiveProgress {
                id: "o".into(),
                fact_class: 1,
                count: 0,
                threshold: 1,
            }],
            join: ObjectiveJoin::All,
            cancel_branches_on_complete: vec![],
            reward_id: Some("key".into()),
            reward_repeatable: false,
        },
    );
    camp.start_mission("m1");
    let ev = EventId {
        epoch: 1,
        tick: 3,
        system: SystemId::Story,
        order: 0,
    };
    assert_eq!(camp.advance_phase5(&[(ev, 1)], "hero"), vec!["m1"]);

    let mut vote = SharedDecisionVote::open(
        1,
        BTreeSet::from([SeatId(1), SeatId(2), SeatId(3), SeatId(4)]),
        vec!["A".into(), "B".into()],
        "Safe",
        SharedVotePolicy::Majority { leader: SeatId(1) },
        50,
    );
    vote.cast_ballot(49, SeatId(1), 1, "B");
    vote.cast_ballot(49, SeatId(2), 1, "A");
    assert_eq!(vote.evaluate(50), Some("B".into()));

    let mut storage = MemoryStorageBackend::new(8192);
    let mut shared = AtomicSlotStore::new("shared_0").unwrap();
    let cp = StoryCheckpoint {
        schema_version: 1,
        epoch: 1,
        chapter_id: "ch1".into(),
        completed_missions: vec!["m1".into()],
        granted_rewards: vec!["key".into()],
        rng_state: 9,
        facts: BTreeMap::new(),
    };
    let (_lease, g) = convert_solo_to_shared(&cp, &mut shared, &mut storage).unwrap();
    assert_eq!(g, 1);
}

#[test]
fn exercise_03_online_combat_equipment_effects_modes_and_watchdog_secrecy() {
    // 24 firearms + melee + throwables validated.
    let cat = reference_catalog();
    validate_catalog(&cat, 4, 60).unwrap();
    let a4 = cat.iter().find(|d| d.id == "A4").unwrap();
    let mut inst = EquippedInstance::new(a4, 1, 60);
    assert_eq!(
        (0..60)
            .filter(|&t| inst.tick(a4, t, false, true, false).is_some())
            .count(),
        14
    );

    // Worked 15.1 batch + 15.4 obscuration + 6 roles / 4v4 roster.
    let v = EntityId::new(1, 5);
    let res = resolve_effect_batch(
        &[CombatantState {
            id: v,
            life_gen: 1,
            team: Some(TeamId(2)),
            alive: true,
            immune: false,
            pool: DefensePool {
                shield: 10,
                armor: 8,
                health: 20,
                armor_absorption_pct: 50,
            },
            max_health: 20,
            is_objective: false,
        }],
        &[
            DamageProposal {
                contact_id: 1,
                action_order: 1,
                contact_index: 0,
                source: EntityId::new(1, 1),
                source_team: Some(TeamId(1)),
                cause_action_id: 1,
                target: v,
                target_gen: 1,
                amount: 18,
                is_objective: false,
            },
            DamageProposal {
                contact_id: 2,
                action_order: 2,
                contact_index: 0,
                source: EntityId::new(1, 2),
                source_team: Some(TeamId(1)),
                cause_action_id: 2,
                target: v,
                target_gen: 1,
                amount: 22,
                is_objective: false,
            },
        ],
        &[HealProposal {
            target: v,
            target_gen: 1,
            amount: 5,
            from_channel_caster: None,
        }],
        false,
    );
    assert_eq!(res.eliminations[0].killer, EntityId::new(1, 2));
    // Crediting only the remaining health would choose the first contact for these hits.
    let weak = CombatantState {
        id: v,
        life_gen: 1,
        team: Some(TeamId(2)),
        alive: true,
        immune: false,
        pool: DefensePool {
            health: 5,
            ..Default::default()
        },
        max_health: 5,
        is_objective: false,
    };
    let first = DamageProposal {
        contact_id: 4,
        action_order: 1,
        contact_index: 0,
        source: EntityId::new(1, 1),
        source_team: Some(TeamId(1)),
        cause_action_id: 35,
        target: v,
        target_gen: 1,
        amount: 6,
        is_objective: false,
    };
    let last = DamageProposal {
        contact_id: 5,
        action_order: 2,
        source: EntityId::new(1, 2),
        amount: 20,
        ..first
    };
    let lethal = resolve_effect_batch(&[weak], &[first, last], &[], false);
    assert_eq!(
        lethal,
        resolve_effect_batch(&[weak], &[last, first], &[], false)
    );
    assert_eq!(lethal.eliminations[0].killer, last.source);
    let (vis, _) = sight_visible_through_obscurants(
        &[
            Obscurant::sphere(Vec3::ZERO, 1.0, 0.2).unwrap(),
            Obscurant::sphere(Vec3::ZERO, 1.0, 0.3).unwrap(),
        ],
        Vec3::new(-2.0, 0.0, 0.0),
        Vec3::new(2.0, 0.0, 0.0),
        0.5,
    );
    assert!(!vis);
    let mut roster = RosterSelector::new(true);
    roster.pick(TeamId(1), SeatId(0), RoleId::Scout).unwrap();
    roster
        .lock_with_autofill(&[(TeamId(1), SeatId(0)), (TeamId(1), SeatId(1))])
        .unwrap();

    // Modes: Deathmatch & Relay Rack.
    let mut dm = DeathmatchMode::new(10, 100, TiePolicy::Draw, false).unwrap();
    assert_eq!(dm.process_phase5(100, &[]), Some(MatchOutcome::Draw));
    let mut rr = RelayRackMode::new(2, &[SeatId(1)]).unwrap();
    let e = EventId {
        epoch: 1,
        tick: 1,
        system: SystemId::Effects,
        order: 1,
    };
    assert!(
        rr.process_phase5(&[ModeEliminationEvent {
            event_id: e,
            killer_seat: SeatId(1),
            killer_team: TeamId(1),
            victim_team: TeamId(2),
            cause_action_id: 1,
            stage_at_attack: 0,
            is_knife_action: false,
            excluded: false
        }])
        .is_none()
    );

    // Authoritative input -> weapon occurrence -> cover-aware query -> effects -> score.
    let attacker = EntityId::new(1, 1);
    let seat = SeatId(4);
    let mut receiver = ServerCommandReceiver::new(ReceiverConfig {
        session_epoch: 1,
        ..Default::default()
    });
    receiver.register_seat(seat, ConnectionGen(1)).unwrap();
    let mut fire = TickCommand::neutral(1, ConnectionGen(1), 1, seat, 1, 7);
    fire.category = InputCategory::KeyboardMouse;
    fire.held_mask = 1 << ActionId::Fire.bit_index().unwrap();
    fire.edges = vec![ActionEdge {
        action: ActionId::Fire,
        kind: ActionEdgeKind::Pressed,
        subtick_offset_ns: 0,
        order: 0,
    }];
    let packet = encode_input_bundle(&InputBundle {
        session_epoch: 1,
        connection_gen: ConnectionGen(1),
        seat,
        commands: vec![fire],
    })
    .unwrap();
    assert_eq!(receiver.ingest_bundle(7, &packet), [Ok(7)]);
    let cmd = receiver.finalize_tick_for_seat(seat, 7).unwrap();
    let mut weapon = EquippedInstance::new(a4, 1, 60);
    let occurrence = weapon
        .tick(
            a4,
            7,
            cmd.was_pressed(ActionId::Fire),
            cmd.is_held(ActionId::Fire),
            cmd.was_canceled(ActionId::Fire),
        )
        .unwrap();
    let direction =
        rg_equipment::attack::sample_pellet_direction(Vec3::NEG_Z, 0.0, 1, attacker, occurrence, 0);
    let cover = ColliderKey::new(EntityId::new(1, 99), 0);
    let target = ColliderKey::new(v, 0);
    let collider = |z: f32| {
        SceneCollider::solid(
            ColliderShape::cuboid(Vec3::new(1.0, 1.0, 0.2)).unwrap(),
            Pose::at(Vec3::new(0.0, 0.0, z)).unwrap(),
            SurfaceId(1),
        )
    };
    let mut scene =
        QueryScene::from_colliders([(cover, collider(-2.0)), (target, collider(-4.0))]).unwrap();
    let filter = QueryFilter::new(Layers::ALL).excluding(attacker);
    assert_eq!(
        scene
            .raycast(Vec3::ZERO, direction, 10.0, filter)
            .unwrap()
            .unwrap()
            .collider,
        cover
    );
    let missing = receiver.finalize_tick_for_seat(seat, 8).unwrap();
    assert!(missing.was_canceled(ActionId::Fire));
    assert!(
        weapon
            .tick(
                a4,
                8,
                missing.was_pressed(ActionId::Fire),
                missing.is_held(ActionId::Fire),
                missing.was_canceled(ActionId::Fire)
            )
            .is_none()
    );
    assert_eq!(weapon.magazine, a4.mag_capacity - 1);

    scene.remove(cover).unwrap();
    let mut second = cmd;
    second.sequence += 1;
    second.intended_tick = 12;
    let packet = encode_input_bundle(&InputBundle {
        session_epoch: 1,
        connection_gen: ConnectionGen(1),
        seat,
        commands: vec![second],
    })
    .unwrap();
    assert_eq!(receiver.ingest_bundle(12, &packet), [Ok(12)]);
    let shot = receiver.finalize_tick_for_seat(seat, 12).unwrap();
    let second_occurrence = weapon
        .tick(
            a4,
            12,
            shot.was_pressed(ActionId::Fire),
            shot.is_held(ActionId::Fire),
            shot.was_canceled(ActionId::Fire),
        )
        .unwrap();
    assert_ne!(occurrence, second_occurrence);
    let hit = scene
        .raycast(Vec3::ZERO, direction, 10.0, filter)
        .unwrap()
        .unwrap();
    let victim = CombatantState {
        id: v,
        life_gen: 1,
        team: Some(TeamId(2)),
        alive: true,
        immune: false,
        pool: DefensePool {
            health: 10,
            ..Default::default()
        },
        max_health: 10,
        is_objective: false,
    };
    let proposal = DamageProposal {
        contact_id: second_occurrence,
        action_order: 0,
        contact_index: 0,
        source: attacker,
        source_team: Some(TeamId(1)),
        cause_action_id: second_occurrence,
        target: hit.collider.owner,
        target_gen: 1,
        amount: a4.damage_at_distance(hit.distance).round() as i64,
        is_objective: false,
    };
    let batch = resolve_effect_batch(&[victim], &[proposal, proposal], &[], false);
    assert_eq!(batch.duplicate_contacts, 1);
    let [elimination] = batch.eliminations.as_slice() else {
        panic!("expected one confirmed elimination")
    };
    assert_eq!(elimination.killer, attacker);
    let confirmed = ModeEliminationEvent {
        event_id: EventId {
            epoch: 1,
            tick: 12,
            system: SystemId::Effects,
            order: 0,
        },
        killer_seat: seat,
        killer_team: TeamId(1),
        victim_team: TeamId(2),
        cause_action_id: elimination.cause_action_id,
        stage_at_attack: 0,
        is_knife_action: false,
        excluded: false,
    };
    let mut score = DeathmatchMode::new(1, 12, TiePolicy::Draw, false).unwrap();
    assert_eq!(
        score.process_phase5(12, &[confirmed, confirmed]),
        Some(MatchOutcome::TeamWin(TeamId(1)))
    );
    assert_eq!(score.team_scores[&TeamId(1)], 1);

    // Multiplayer rewind + tombstone + pre-filtered replication.
    let mut hist = RewindHistory::default();
    hist.record(
        594,
        vec![HistoricalTargetState {
            id: v,
            life_gen: 2,
            position: Vec3::ZERO,
            continuous: false,
        }],
    );
    assert!(hist.query_target(600, 597, 6, v, 2).unwrap().is_none());
    let mut pred = PredictionBuffer::default();
    pred.push(BotIntentInput::default().into_tick_command(1, SeatId(0), 54, 54));
    assert_eq!(pred.acknowledge_and_replay(53).len(), 1);
    let mut rep = RecipientReplicator::new(1, SeatId(2), Some(TeamId(2)));
    let hidden = TeamDisclosureRule {
        owner_team: TeamId(1),
        exact_revealed_to_enemies: false,
        hint_region: None,
        revision: GrantRevision(1),
    };
    assert!(
        rep.build_delta(
            1,
            &[ReplicatedSource {
                id: v,
                team: Some(TeamId(1)),
                owner_seat: None,
                audience: AudiencePolicy::Public,
                position: Vec3::ZERO,
                spawn_gen: 1
            }],
            &hidden
        )
        .unwrap()
        .is_none()
    );
    let mut state = BTreeMap::new();
    let mut tombs = BTreeMap::new();
    assert!(apply_op_with_tombstones(
        &mut state,
        &mut tombs,
        ReplicationOp::Tombstone {
            id: v,
            grant_revision: GrantRevision(5)
        }
    ));
    assert!(!apply_op_with_tombstones(
        &mut state,
        &mut tombs,
        ReplicationOp::Upsert(rg_net::replication::AuthorizedEntityState {
            id: v,
            spawn_gen: 1,
            pos: rg_infra::math::QuantizedCellPos::from_meters(Vec3::ZERO, 16_000).unwrap(),
            grant_revision: GrantRevision(4)
        })
    ));
    let _ = AllowAllDisclosure::default();

    // Watchdog: 8,100 matrix + 14-surface paired secrecy + simultaneous 8,999 draw.
    let (socks, routes) = build_fixture(WatchdogFixtureKind::Courtyard, false);
    assert_eq!(
        validate_watchdog_layout(&socks, &routes, "sa", "sb", 6, 4).candidate_rule_cases,
        8_100
    );
    let opponent = TeamId(2);
    let viewer = SeatId(9);
    let paired = |position| {
        let mut tracker = ObjectiveKnowledgeTracker::new(TeamId(1), RegionId(1));
        let mut recipient = RecipientReplicator::new(1, viewer, Some(opponent));
        let source = ReplicatedSource {
            id: v,
            team: Some(TeamId(1)),
            owner_seat: None,
            audience: AudiencePolicy::Public,
            position,
            spawn_gen: 1,
        };
        [4499, 4500, 7199, 7200].map(|tick| {
            tracker.update_timers(tick);
            let view =
                DisclosureSurface::ALL.map(|surface| tracker.authorize(viewer, opponent, surface));
            let rule = TeamDisclosureRule {
                owner_team: tracker.owner_team,
                exact_revealed_to_enemies: tracker.exact_revealed,
                hint_region: tracker.hint_active.then_some(tracker.hint_region),
                revision: tracker.grant_revision,
            };
            let delta = recipient
                .build_delta(tick, std::slice::from_ref(&source), &rule)
                .unwrap();
            (view, delta)
        })
    };
    let first = paired(Vec3::X);
    let second = paired(Vec3::Z);
    assert_paired_secrecy(&first[..3], &second[..3], "through coarse zone hint").unwrap();
    assert_eq!(first[0].0, [ObjectiveKnowledge::Hidden; 14]);
    assert_eq!(
        first[1].0,
        [ObjectiveKnowledge::CoarseZone(RegionId(1)); 14]
    );
    assert_eq!(first[3].0, [ObjectiveKnowledge::Exact; 14]);
    assert_ne!(first[3].1, second[3].1);
    assert_eq!(first[3].1.as_ref().unwrap().public_occurrence, 1);
    assert_eq!(
        evaluate_round_outcome(8_999, true, true),
        Some(WatchdogRoundOutcome::Draw)
    );
}

#[test]
fn exercise_04_phone_authoring_packages_budgets_and_rollback_drill() {
    // Author -> journal -> export -> desktop reopen.
    let mut storage = MemoryStorageBackend::new(64 * 1024);
    let mut doc = ProjectDocument::new(
        "FinalCheck",
        "entry",
        rg_infra::platform::TargetPlatform::AndroidArm64,
    );
    let mut stack = TransactionStack::default();
    let mut journal = AutosaveJournal::new("final", 10).unwrap();
    journal.write_snapshot(&mut storage, &doc).unwrap();
    let mut wall = ProjectObject::new(ToolObjId(1), "wall", Vec3::new(0.0, 1.0, 0.0));
    wall.set_field(ComponentKind::Collider, "solid", FieldValue::Bool(true));
    let tx = stack
        .apply(
            &mut doc,
            0,
            "wall",
            vec![EditOp::UpsertObject {
                id: ToolObjId(1),
                object: wall,
            }],
        )
        .unwrap();
    journal.append_tx(&mut storage, &tx, &doc).unwrap();
    let arch = PortableProjectArchive::export(&doc, vec![]).unwrap();
    assert_eq!(
        arch.import_verified().unwrap().gameplay_hash(),
        doc.gameplay_hash()
    );

    // Cook -> Pack -> Sign -> Upgrade -> Rollback.
    let mut g = AssetGraph::default();
    g.upsert_asset(AssetMeta {
        id: AssetId(1),
        logical_path: "scene".into(),
        kind: AssetKind::Scene,
        revision_class: RevisionClass::Gameplay,
        source_hash: sha256(b"s"),
        importer_version: 1,
        schema_version: 1,
        provenance: "t".into(),
        license_notice: "CC0".into(),
        is_mandatory_cover: false,
        is_watchdog_candidate: false,
    });
    g.upsert_asset(AssetMeta {
        id: AssetId(2),
        logical_path: "tex".into(),
        kind: AssetKind::Texture,
        revision_class: RevisionClass::Cosmetic,
        source_hash: sha256(b"t"),
        importer_version: 1,
        schema_version: 1,
        provenance: "t".into(),
        license_notice: "CC0".into(),
        is_mandatory_cover: false,
        is_watchdog_candidate: false,
    });
    g.add_dependency(AssetId(1), AssetId(2), DependencyKind::HardRequired, None)
        .unwrap();
    let mut cooker = IncrementalCooker::default();
    let (outs, rep) = cooker
        .cook_reachable(
            &g,
            &[AssetId(1)],
            &CookSettings {
                variant: PlatformVariantTag::DesktopBc,
                params: BTreeMap::new(),
            },
            false,
            |m, _| Ok(m.source_hash.0.to_vec()),
        )
        .unwrap();
    let items: Vec<_> = outs
        .into_iter()
        .map(|o| (g.get(o.id).unwrap().clone(), o))
        .collect();
    let (_packs, mut manifest) = pack_project(
        &items,
        |_| PackPartition::SharedGameplay,
        CompatibilityVersions::initial(),
        rep.gameplay_hash,
        rep.cosmetic_hash,
    )
    .unwrap();
    let verifier = HmacStagingVerifier::new(b"k");
    verifier.sign(&mut manifest);
    let mut upg = UpgradeManager::new(EngineVersions::default(), 0, None);
    upg.stage_manifest(manifest, &verifier, 1024 * 1024)
        .unwrap();
    assert_eq!(upg.activate_between_sessions().unwrap(), 1);

    // Comparable runs, budgets, canary & rollback drill (`18.1`, `18.2`, `18.4`).
    let meta = RunMetadata {
        build_id: "b1".into(),
        target: "headless".into(),
        driver: "cpu".into(),
        versions: EngineVersions::default(),
        manifest_version: 1,
        modules: vec!["all".into()],
        scenario: "door".into(),
        seed: 42,
    };
    let r1 = ComparableRun {
        meta: meta.clone(),
        ticks: vec![TickDigestRecord {
            tick: 1,
            owner_digests: BTreeMap::from([(SystemId::Physics, 123)]),
            world_digest: 456,
            continuous_sample: 3.0,
        }],
        notes: vec!["token=secret123".into()],
    };
    let r2 = r1.clone();
    assert_eq!(r1.scrubbed_notes(), vec!["token=[REDACTED]"]);
    assert!(compare_runs(&r1, &r2, 1e-4).unwrap().is_none());
    let mut incompatible = r2.clone();
    incompatible.meta.seed += 1;
    assert!(compare_runs(&r1, &incompatible, 1e-4).is_err());
    let mut r3 = r2.clone();
    r3.ticks[0].owner_digests.insert(SystemId::Physics, 999);
    assert_eq!(
        compare_runs(&r1, &r3, 1e-4)
            .unwrap()
            .unwrap()
            .mismatched_owners,
        vec![SystemId::Physics]
    );
    let mut r4 = r2;
    r4.ticks[0].owner_digests.insert(SystemId::Audio, 777);
    assert_eq!(
        compare_runs(&r1, &r4, 1e-4)
            .unwrap()
            .unwrap()
            .mismatched_owners,
        vec![SystemId::Audio]
    );

    assert!(
        evaluate_frame_budget(DeviceProfileBudgets::PC_HIGH, &[12.0; 20])
            .unwrap()
            .passed
    );
    assert!(evaluate_frame_budget(DeviceProfileBudgets::PC_HIGH, &[12.0, f64::INFINITY]).is_err());
    assert!(evaluate_host_sim_budget(&[3.0; 20]).unwrap().1);
    assert!(evaluate_host_sim_budget(&[-0.5, 3.0]).is_err());
    assert_eq!(
        decide_rollout(CanaryMetrics {
            secrecy_or_integrity_defect: true,
            sufficient_sample_size: true,
            regression_detected: false
        }),
        RolloutDecision::StopAndRollback
    );
    let mut drill = RollbackDrill {
        active_manifest: 2,
        previous_manifest: 1,
        admissions_halted: false,
        pinned_sessions: 1,
        verified_fresh_join: false,
        verified_old_save: false,
        verified_prev_project: false,
    };
    drill.execute_rollback().unwrap();
    assert!(drill.try_resume_rollout().is_err());
    drill.pinned_sessions = 0;
    drill.verified_fresh_join = true;
    drill.verified_old_save = true;
    drill.verified_prev_project = true;
    assert!(drill.try_resume_rollout().is_ok());

    let _ = (LocaleId::EN, Quat::IDENTITY);
}
