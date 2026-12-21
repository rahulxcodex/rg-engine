//! Whole-engine end-to-end validation suite exercising ALL 18 `docs/logic/` chapters together!

use glam::{Quat, Vec2, Vec3};
use rg_animation::markers::{ClipMarker, MarkerTracker};
use rg_assets::graph::{AssetGraph, CookSettings, DependencyKind, IncrementalCooker};
use rg_assets::id::{AssetId, AssetKind, AssetMeta, CompatibilityVersions, PlatformVariantTag, RevisionClass};
use rg_assets::pack::{HmacStagingVerifier, PackPartition, pack_project};
use rg_assets::upgrade::UpgradeManager;
use rg_audio::{
    AudioEngine, AudioEngineConfig, MotionSegment, MotionStepReport, SoundOccurrenceKind,
    SoundPropagationEngine, StepAccumulator, StepAccumulatorConfig, WorldSoundEvent,
};
use rg_core::{
    ActionInstanceId, ActionOrigin, AllowAllDisclosure, AudiencePolicy, CueKey, EngineVersions,
    EntityId, EventId, GrantRevision, LocaleId, NoOcclusion, Obscurant, Pose, RegionId, RoomId,
    SeatId, SoundBankId, SystemId, TeamDisclosureRule, TeamId,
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
use rg_input::{BotIntentInput, InputMapper, InputMapperConfig};
use rg_modes::modes::{DeathmatchMode, MatchOutcome, ModeEliminationEvent, RelayRackMode, TiePolicy};
use rg_net::prediction::{HistoricalTargetState, PredictionBuffer, RewindHistory};
use rg_net::replication::{RecipientReplicator, ReplicatedSource, ReplicationOp, apply_op_with_tombstones};
use rg_physics::{Character, ColliderKey, ColliderShape, Mobility, MotionIntent, MotorSettings, QueryScene, SceneCollider, SurfaceId};
use rg_render::{Camera, Projection};
use rg_story::campaign::{CampaignState, MissionRecord, MissionState, ObjectiveJoin, ObjectiveProgress};
use rg_story::checkpoint::{StoryCheckpoint, convert_solo_to_shared};
use rg_story::coop::{SharedDecisionVote, SharedVotePolicy};
use rg_tools::export::PortableProjectArchive;
use rg_tools::project::{ComponentKind, FieldValue, ObjectId as ToolObjId, ProjectDocument, ProjectObject};
use rg_tools::transaction::{AutosaveJournal, EditOp, TransactionStack};
use rg_tools::validators::validate_watchdog_layout;
use rg_validation::gates::{CanaryMetrics, RolloutDecision, RollbackDrill, decide_rollout, evaluate_frame_budget, evaluate_host_sim_budget};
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
        projection: Projection::Perspective { vertical_fov: 90f32.to_radians(), magnification: 1.0 },
        near: 0.1,
        far: 100.0,
        aspect_cap: 2.0,
    };
    let (eye, dir) = cam.center_ray();
    for mag in [1.0, 2.0, 4.0, 8.0] {
        let f = Camera { projection: Projection::Perspective { vertical_fov: 90f32.to_radians(), magnification: mag }, ..cam }.frame(1280, 720).unwrap();
        let p = f.view_projection.project_point3(eye + dir * 10.0);
        assert!(Vec2::new(p.x, p.y).length() < 1e-4);
    }

    // Scene -> Physics -> Audio -> AI Guard -> Script -> Input round-trip.
    let scene = Scene::stage(
        1,
        [Object { id: ObjectId(1), parent: None, local_pose: Pose::IDENTITY, enabled: true }],
    )
    .unwrap();
    let entity = scene.resolve(ObjectId(1)).unwrap();

    let floor = SceneCollider::solid(
        ColliderShape::cuboid(Vec3::new(10.0, 0.5, 10.0)).unwrap(),
        Pose::at(Vec3::new(0.0, -0.5, 0.0)).unwrap(),
        SurfaceId(1),
    );
    let qscene = QueryScene::from_colliders([(ColliderKey::new(EntityId::new(1, 100), 0), floor)]).unwrap();
    let mut actor = Character::spawn(entity, Vec3::new(0.0, 0.005, 0.0), MotorSettings::default(), &qscene).unwrap();
    assert!(actor.support().is_some());
    let bot = BotIntentInput { desired_move: Vec2::Y, ..Default::default() };
    let cmd = bot.into_tick_command(1, SeatId(0), 1, 1);
    cmd.validate().unwrap();
    let report = actor
        .tick(&qscene, MotionIntent { movement: cmd.move_vec(), ..Default::default() })
        .unwrap();
    assert!(report.walking_distance() > 0.0, "got report={report:?}");

    // Muted audio engine still tracks stride and keeps captions without audio device.
    let mut acc = StepAccumulator::new(StepAccumulatorConfig::default());
    let step = MotionStepReport {
        tick: 1,
        actor: entity,
        actor_gen: 1,
        gait: rg_audio::Gait::Walk,
        stance: rg_audio::Stance::Standing,
        grounded_before: true,
        grounded_after: true,
        landing_impact_speed: 0.0,
        touchdown_point: None,
        landing_surface: None,
        teleported_or_respawned: false,
        segments: vec![MotionSegment {
            start: Vec3::ZERO,
            end: Vec3::new(0.0, 0.0, -1.1),
            length: 1.1,
            surface: SurfaceId(1),
            is_teleport: false,
            counts_toward_stride: true,
        }],
    };
    assert!(!acc.process_motion(&step, Some(TeamId(1)), RoomId(1), Some(RegionId(4))).is_empty());
    let _audio = AudioEngine::new_offline(AudioEngineConfig::default());
    let _mapper = InputMapper::new(
        InputMapperConfig::default(),
        rg_input::InputProfile::default(),
        rg_input::PlaylistInputPolicy::default(),
    );

    // Script dispatches checkpoint flag once on physics event.
    let script = Script::new(0, vec![Node::SetFlag { flag: FlagId(1), value: true, next: 1 }, Node::End]).unwrap();
    let mut runner = ScriptRunner::new(script);
    let ev = EventId { epoch: 1, tick: 1, system: SystemId::Physics, order: 0 };
    let d = runner.advance(1, &scene, &[Trigger { owner: entity, fact: ev }]).unwrap();
    assert_eq!(d.requests.len(), 1);

    // Guard consumes authorized region-only cue and selects patrol/investigate deterministically.
    let nav = Navigation::new(
        [(WaypointId(1), Vec3::ZERO), (WaypointId(2), Vec3::new(0.0, 0.0, -5.0))],
        [Link { from: WaypointId(1), to: WaypointId(2), cost: NonZeroU32::new(1).unwrap(), open: true }],
    )
    .unwrap();
    let mut guard = Guard::new(WaypointId(1), NonZeroU32::new(120).unwrap());
    let mut prop = SoundPropagationEngine::new(rg_audio::PortalGraph::new(4), rg_audio::HearingConfig::default());
    let sound = WorldSoundEvent {
        event_id: ev,
        cue_key: CueKey::for_event(ev, 1, 0),
        source_actor: None,
        source_gen: 0,
        source_team: Some(TeamId(2)),
        source_owner_seat: None,
        audience: AudiencePolicy::Public,
        world_position: Vec3::new(0.0, 0.5, -5.0),
        room: RoomId(1),
        coarse_region: Some(RegionId(4)),
        loudness_db_at_ref: 70.0,
        reference_radius_m: 1.0,
        max_range_m: 20.0,
        kind: SoundOccurrenceKind::Ambience { bank: SoundBankId(1) },
        subtitle_key: None,
        is_predicted: false,
        layers: vec![],
        tick: 1,
        priority: 0,
    };
    let rule = TeamDisclosureRule { owner_team: TeamId(2), exact_revealed_to_enemies: false, hint_region: Some(RegionId(4)), revision: GrantRevision(1) };
    let stim = prop.evaluate_hearing(&sound, SeatId(0), Some(TeamId(1)), Vec3::ZERO, RoomId(1), &rule, &NoOcclusion).unwrap();
    guard.observe_hearing(1, stim, &nav, |r| (r == RegionId(4)).then_some(WaypointId(2)));
    assert_eq!(guard.goal(1), Goal::Investigate(WaypointId(2)));

    // Animation marker skip 38->42 crosses 40 once.
    let mut mt = MarkerTracker::default();
    let act = ActionInstanceId { epoch: 1, actor: entity, actor_gen: 1, origin: ActionOrigin::System { seq: 1 }, ordinal: 1 };
    assert_eq!(mt.advance(act, 60, false, Some(38), 42, &[ClipMarker { tick_offset: 40, marker_id: 9, layer: 0 }], false).len(), 1);
    let _ = Mobility::Static;
}

#[test]
fn exercise_02_offline_story_and_shared_coop_without_fps_dependency() {
    // Profile subtraction: offline story contains zero network/FPS modules.
    let mods = [
        LaunchModule { id: "story_entry".into(), version: 1, enabled: true, required_deps: vec!["world".into(), "story".into()], optional_deps: vec![] },
        LaunchModule { id: "story".into(), version: 1, enabled: true, required_deps: vec!["world".into()], optional_deps: vec![] },
        LaunchModule { id: "world".into(), version: 1, enabled: true, required_deps: vec![], optional_deps: vec![] },
        LaunchModule { id: "fps".into(), version: 1, enabled: false, required_deps: vec![], optional_deps: vec![] },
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
            objectives: vec![ObjectiveProgress { id: "o".into(), fact_class: 1, count: 0, threshold: 1 }],
            join: ObjectiveJoin::All,
            cancel_branches_on_complete: vec![],
            reward_id: Some("key".into()),
            reward_repeatable: false,
        },
    );
    camp.start_mission("m1");
    let ev = EventId { epoch: 1, tick: 3, system: SystemId::Story, order: 0 };
    assert_eq!(camp.advance_phase5(&[(ev, 1)], "hero"), vec!["m1"]);

    let mut vote = SharedDecisionVote::open(
        1,
        BTreeSet::from([SeatId(1), SeatId(2), SeatId(3), SeatId(4)]),
        vec!["A".into(), "B".into()],
        "Safe",
        SharedVotePolicy::Majority { leader: SeatId(1) },
        50,
    );
    vote.cast_ballot(SeatId(1), 1, "B");
    vote.cast_ballot(SeatId(2), 1, "A");
    assert_eq!(vote.evaluate(50), Some("B".into()));

    let mut storage = MemoryStorageBackend::new(8192);
    let mut shared = AtomicSlotStore::new("shared_0").unwrap();
    let cp = StoryCheckpoint { schema_version: 1, epoch: 1, chapter_id: "ch1".into(), completed_missions: vec!["m1".into()], granted_rewards: vec!["key".into()], rng_state: 9, facts: BTreeMap::new() };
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
    assert_eq!((0..60).filter(|&t| inst.tick(a4, t, false, true, false).is_some()).count(), 14);

    // Worked 15.1 batch + 15.4 obscuration + 6 roles / 4v4 roster.
    let v = EntityId::new(1, 5);
    let res = resolve_effect_batch(
        &[CombatantState { id: v, life_gen: 1, team: Some(TeamId(2)), alive: true, immune: false, pool: DefensePool { shield: 10, armor: 8, health: 20, armor_absorption_pct: 50 }, max_health: 20, is_objective: false }],
        &[
            DamageProposal { contact_id: 1, action_order: 1, contact_index: 0, source: EntityId::new(1, 1), source_team: Some(TeamId(1)), cause_action_id: 1, target: v, target_gen: 1, amount: 18, is_objective: false },
            DamageProposal { contact_id: 2, action_order: 2, contact_index: 0, source: EntityId::new(1, 2), source_team: Some(TeamId(1)), cause_action_id: 2, target: v, target_gen: 1, amount: 22, is_objective: false },
        ],
        &[HealProposal { target: v, target_gen: 1, amount: 5, from_channel_caster: None }],
        false,
    );
    assert_eq!(res.eliminations[0].killer, EntityId::new(1, 2));
    let (vis, _) = sight_visible_through_obscurants(&[Obscurant::sphere(Vec3::ZERO, 1.0, 0.2).unwrap(), Obscurant::sphere(Vec3::ZERO, 1.0, 0.3).unwrap()], Vec3::new(-2.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 0.0), 0.5);
    assert!(!vis);
    let mut roster = RosterSelector::new(true);
    roster.pick(TeamId(1), SeatId(0), RoleId::Scout).unwrap();
    roster.lock_with_autofill(&[(TeamId(1), SeatId(0)), (TeamId(1), SeatId(1))]).unwrap();

    // Modes: Deathmatch & Relay Rack.
    let mut dm = DeathmatchMode::new(10, 100, TiePolicy::Draw, false).unwrap();
    assert_eq!(dm.process_phase5(100, &[]), Some(MatchOutcome::Draw));
    let mut rr = RelayRackMode::new(2, &[SeatId(1)]).unwrap();
    let e = EventId { epoch: 1, tick: 1, system: SystemId::Effects, order: 1 };
    assert!(rr.process_phase5(&[ModeEliminationEvent { event_id: e, killer_seat: SeatId(1), killer_team: TeamId(1), victim_team: TeamId(2), cause_action_id: 1, stage_at_attack: 0, is_knife_action: false, excluded: false }]).is_none());

    // Multiplayer rewind + tombstone + pre-filtered replication.
    let mut hist = RewindHistory::default();
    hist.record(594, vec![HistoricalTargetState { id: v, life_gen: 2, position: Vec3::ZERO, continuous: false }]);
    assert!(hist.query_target(600, 597, 6, v, 2).unwrap().is_none());
    let mut pred = PredictionBuffer::default();
    pred.push(BotIntentInput::default().into_tick_command(1, SeatId(0), 54, 54));
    assert_eq!(pred.acknowledge_and_replay(53).len(), 1);
    let mut rep = RecipientReplicator::new(1, SeatId(2), Some(TeamId(2)));
    let hidden = TeamDisclosureRule { owner_team: TeamId(1), exact_revealed_to_enemies: false, hint_region: None, revision: GrantRevision(1) };
    assert!(rep.build_delta(1, &[ReplicatedSource { id: v, team: Some(TeamId(1)), owner_seat: None, audience: AudiencePolicy::Public, position: Vec3::ZERO, spawn_gen: 1 }], &hidden).unwrap().is_none());
    let mut state = BTreeMap::new();
    let mut tombs = BTreeMap::new();
    assert!(apply_op_with_tombstones(&mut state, &mut tombs, ReplicationOp::Tombstone { id: v, grant_revision: GrantRevision(5) }));
    assert!(!apply_op_with_tombstones(&mut state, &mut tombs, ReplicationOp::Upsert(rg_net::replication::AuthorizedEntityState { id: v, spawn_gen: 1, pos: rg_infra::math::QuantizedCellPos::from_meters(Vec3::ZERO, 16_000).unwrap(), grant_revision: GrantRevision(4) })));
    let _ = AllowAllDisclosure::default();

    // Watchdog: 8,100 matrix + 14-surface paired secrecy + simultaneous 8,999 draw.
    let (socks, routes) = build_fixture(WatchdogFixtureKind::Courtyard, false);
    assert_eq!(validate_watchdog_layout(&socks, &routes, "sa", "sb", 6, 4).rule_cases_checked, 8_100);
    let kt1 = ObjectiveKnowledgeTracker::new(TeamId(1), RegionId(1));
    let kt2 = ObjectiveKnowledgeTracker::new(TeamId(1), RegionId(1));
    let view1: Vec<ObjectiveKnowledge> = DisclosureSurface::ALL.into_iter().map(|s| kt1.authorize(SeatId(9), TeamId(2), s)).collect();
    let view2: Vec<ObjectiveKnowledge> = DisclosureSurface::ALL.into_iter().map(|s| kt2.authorize(SeatId(9), TeamId(2), s)).collect();
    assert_paired_secrecy(&view1, &view2, "pre-reveal").unwrap();
    assert_eq!(evaluate_round_outcome(8_999, true, true), Some(WatchdogRoundOutcome::Draw));
}

#[test]
fn exercise_04_phone_authoring_packages_budgets_and_rollback_drill() {
    // Author -> journal -> export -> desktop reopen.
    let mut storage = MemoryStorageBackend::new(64 * 1024);
    let mut doc = ProjectDocument::new("FinalCheck", "entry", rg_infra::platform::TargetPlatform::AndroidArm64);
    let mut stack = TransactionStack::default();
    let mut journal = AutosaveJournal::new("final", 10).unwrap();
    journal.write_snapshot(&mut storage, &doc).unwrap();
    let mut wall = ProjectObject::new(ToolObjId(1), "wall", Vec3::new(0.0, 1.0, 0.0));
    wall.set_field(ComponentKind::Collider, "solid", FieldValue::Bool(true));
    let tx = stack.apply(&mut doc, 0, "wall", vec![EditOp::UpsertObject { id: ToolObjId(1), object: wall }]).unwrap();
    journal.append_tx(&mut storage, &tx, &doc).unwrap();
    let arch = PortableProjectArchive::export(&doc, vec![]).unwrap();
    assert_eq!(arch.import_verified().unwrap().gameplay_hash(), doc.gameplay_hash());

    // Cook -> Pack -> Sign -> Upgrade -> Rollback.
    let mut g = AssetGraph::default();
    g.upsert_asset(AssetMeta { id: AssetId(1), logical_path: "scene".into(), kind: AssetKind::Scene, revision_class: RevisionClass::Gameplay, source_hash: sha256(b"s"), importer_version: 1, schema_version: 1, provenance: "t".into(), license_notice: "CC0".into(), is_mandatory_cover: false, is_watchdog_candidate: false });
    g.upsert_asset(AssetMeta { id: AssetId(2), logical_path: "tex".into(), kind: AssetKind::Texture, revision_class: RevisionClass::Cosmetic, source_hash: sha256(b"t"), importer_version: 1, schema_version: 1, provenance: "t".into(), license_notice: "CC0".into(), is_mandatory_cover: false, is_watchdog_candidate: false });
    g.add_dependency(AssetId(1), AssetId(2), DependencyKind::HardRequired, None).unwrap();
    let mut cooker = IncrementalCooker::default();
    let (outs, rep) = cooker.cook_reachable(&g, &[AssetId(1)], &CookSettings { variant: PlatformVariantTag::DesktopBc, params: BTreeMap::new() }, false, |m, _| Ok(m.source_hash.0.to_vec())).unwrap();
    let items: Vec<_> = outs.into_iter().map(|o| (g.get(o.id).unwrap().clone(), o)).collect();
    let (_packs, mut manifest) = pack_project(&items, |_| PackPartition::SharedGameplay, CompatibilityVersions::initial(), rep.gameplay_hash, rep.cosmetic_hash).unwrap();
    let verifier = HmacStagingVerifier::new(b"k");
    verifier.sign(&mut manifest);
    let mut upg = UpgradeManager::new(EngineVersions::default(), 0, None);
    upg.stage_manifest(manifest, &verifier, 1024 * 1024).unwrap();
    assert_eq!(upg.activate_between_sessions().unwrap(), 1);

    // Comparable runs, budgets, canary & rollback drill (`18.1`, `18.2`, `18.4`).
    let meta = RunMetadata { build_id: "b1".into(), target: "headless".into(), driver: "cpu".into(), versions: EngineVersions::default(), manifest_version: 1, modules: vec!["all".into()], scenario: "door".into(), seed: 42 };
    let r1 = ComparableRun {
        meta: meta.clone(),
        ticks: vec![TickDigestRecord { tick: 1, owner_digests: BTreeMap::from([(SystemId::Physics, 123)]), world_digest: 456, continuous_sample: 3.0 }],
        notes: vec!["token=secret123".into()],
    };
    let r2 = r1.clone();
    assert_eq!(r1.scrubbed_notes(), vec!["token=[REDACTED]"]);
    assert!(compare_runs(&r1, &r2, 1e-4).is_none());
    let mut r3 = r2.clone();
    r3.ticks[0].owner_digests.insert(SystemId::Physics, 999);
    assert_eq!(compare_runs(&r1, &r3, 1e-4).unwrap().mismatched_owners, vec![SystemId::Physics]);
    let mut r4 = r2;
    r4.ticks[0].owner_digests.insert(SystemId::Audio, 777);
    assert_eq!(compare_runs(&r1, &r4, 1e-4).unwrap().mismatched_owners, vec![SystemId::Audio]);

    assert!(evaluate_frame_budget(DeviceProfileBudgets::PC_HIGH, &[12.0; 20]).unwrap().passed);
    assert!(evaluate_host_sim_budget(&[3.0; 20]).unwrap().1);
    assert_eq!(decide_rollout(CanaryMetrics { secrecy_or_integrity_defect: true, sufficient_sample_size: true, regression_detected: false }), RolloutDecision::StopAndRollback);
    let mut drill = RollbackDrill { active_manifest: 2, previous_manifest: 1, admissions_halted: false, pinned_sessions: 1, verified_fresh_join: false, verified_old_save: false, verified_prev_project: false };
    drill.execute_rollback().unwrap();
    assert!(drill.try_resume_rollout().is_err());
    drill.pinned_sessions = 0;
    drill.verified_fresh_join = true;
    drill.verified_old_save = true;
    drill.verified_prev_project = true;
    assert!(drill.try_resume_rollout().is_ok());

    let _ = (LocaleId::EN, Quat::IDENTITY);
}
