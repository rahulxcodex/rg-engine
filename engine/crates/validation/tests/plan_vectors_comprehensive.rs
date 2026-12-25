//! Comprehensive plan-vector & bug-regression integration suite across docs/logic/00–18.

use glam::{Quat, Vec3};
use rg_animation::ik::{FootLockState, SharedActionClock, apply_morph_weights};
use rg_animation::pose::{AnimState, LocomotionStateSelector};
use rg_animation::rig::{LocalJointPose, retarget_joint_pose};
use rg_assets::graph::CookedOutput;
use rg_assets::id::{
    AssetId, AssetKind, AssetMeta, BuildKey, CompatibilityVersions, PlatformVariantTag,
    RevisionClass,
};
use rg_assets::loader::{AssetManager, ResourceKey};
use rg_assets::pack::{ContentPack, PackManifestEntry, PackPartition, ReleaseManifest};
use rg_audio::{PortalGraph, SoundPropagationEngine};
use rg_core::{
    ActionId, ConnectionGen, EngineVersions, EntityId, EventId, GrantRevision, LiveHandle,
    LocaleId, PortalId, RegionId, RoomId, SeatId, SystemId, TeamId, derive_stream_seed,
    first_digest_mismatch,
};
use rg_effects::abilities::{RoleId, RosterSelector};
use rg_effects::batch::{CombatantState, DamageProposal, resolve_effect_batch};
use rg_equipment::catalog::reference_catalog;
use rg_infra::hash::sha256;
use rg_infra::math::DefensePool;
use rg_infra::platform::TargetPlatform;
use rg_input::{BotIntentInput, GamepadAxis, RawInputEvent, WebGamepadSnapshot};
use rg_modes::spawn::{SpawnPoint, SpawnSelector};
use rg_net::session::{BaselineAssembler, BaselineChunk, SeatReservationTable};
use rg_story::campaign::{
    CampaignState, MissionRecord, MissionState, ObjectiveJoin, ObjectiveProgress,
};
use rg_story::coop::{SharedDecisionVote, SharedVotePolicy};
use rg_tools::editors::{DiagnosticSeverity, validate_project_editors};
use rg_tools::project::{ComponentKind, FieldValue, ObjectId, ProjectDocument, ProjectObject};
use rg_tools::validators::{ScriptNodeSpec, validate_script_graph, validate_watchdog_layout};
use rg_validation::gates::{
    CheckStatus, DeliveryGate, GateRegistry, estimate_match_hour_egress_bytes,
};
use rg_validation::harness::{RunMetadata, metadata_compatible};
use rg_watchdog::fixtures::{WatchdogFixtureKind, build_fixture};
use rg_watchdog::knowledge::{DisclosureSurface, ObjectiveKnowledge, ObjectiveKnowledgeTracker};
use rg_watchdog::round::PrivateSocketVote;
use rg_world::ai::{UtilityCandidate, decay_confidence, select_utility_goal};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn logic_00_handles_rng_streams_and_digest_diff() {
    let h = LiveHandle {
        world_gen: 2,
        slot: 7,
        slot_gen: 4,
    };
    assert!(h.matches(2, 7, 4));
    assert!(!h.matches(3, 7, 4));
    assert!(!h.matches(2, 7, 5));

    let s1 = derive_stream_seed(42, SystemId::Equipment, 10, 1);
    let s2 = derive_stream_seed(42, SystemId::Equipment, 10, 2);
    let s3 = derive_stream_seed(42, SystemId::Audio, 10, 1);
    assert_ne!(s1, s2);
    assert_ne!(s1, s3);

    let mut a = BTreeMap::new();
    let mut b = BTreeMap::new();
    a.insert(SystemId::Physics, 11);
    b.insert(SystemId::Physics, 11);
    b.insert(SystemId::Story, 99);
    assert_eq!(
        first_digest_mismatch(&a, &b),
        Some((SystemId::Story, None, Some(99)))
    );
}

#[test]
fn logic_03_2_exact_70db_10m_15db_door_falls_below_40db_threshold() {
    let level_10m = SoundPropagationEngine::free_field_level_db(70.0, 1.0, 10.0);
    assert!(
        (level_10m - 50.0).abs() < 1e-3,
        "expected 50 dB, got {level_10m}"
    );
    let after_door = level_10m - 15.0;
    assert!((after_door - 35.0).abs() < 1e-3);
    assert!(after_door < 40.0);
    let _ = PortalGraph::new(16);
    let _ = (PortalId(1), RoomId(1), RegionId(1));
}

#[test]
fn logic_04_web_gamepad_digital_triggers_and_bot_truncation() {
    let snap = WebGamepadSnapshot {
        axes: [0.0; 4],
        buttons_pressed: {
            let mut b = [false; 16];
            b[6] = true;
            b[7] = true;
            b
        },
        left_trigger: 0.0,
        right_trigger: 0.0,
    };
    let mut events = Vec::new();
    snap.diff_raw_events(None, &mut events);
    assert!(events.iter().any(|e| matches!(
        e,
        RawInputEvent::GamepadAxis {
            axis: GamepadAxis::LeftTrigger,
            value
        } if (*value - 1.0).abs() < 1e-5
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        RawInputEvent::GamepadAxis {
            axis: GamepadAxis::RightTrigger,
            value
        } if (*value - 1.0).abs() < 1e-5
    )));

    let mut bot = BotIntentInput::default();
    bot.pressed.push(ActionId::Custom(40));
    let cmd = bot.into_tick_command(1, SeatId(1), 1, 10);
    assert!(cmd.edges_truncated);
}

#[test]
fn logic_05_retarget_hysteresis_foot_lock_clock_and_morph_validation() {
    let src_rest = LocalJointPose {
        translation: Vec3::ZERO,
        rotation: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
        scale: Vec3::ONE,
    };
    let src_sample = LocalJointPose {
        translation: Vec3::new(0.0, 1.0, 0.0),
        rotation: src_rest.rotation * Quat::from_rotation_x(0.5),
        scale: Vec3::ONE,
    };
    let dst_rest = LocalJointPose {
        translation: Vec3::new(1.0, 0.0, 0.0),
        rotation: Quat::IDENTITY,
        scale: Vec3::ONE,
    };
    let ret = retarget_joint_pose(src_rest, src_sample, dst_rest, 2.0).unwrap();
    assert!((ret.translation - Vec3::new(1.0, 2.0, 0.0)).length() < 1e-4);
    assert!(ret.rotation.angle_between(Quat::from_rotation_x(0.5)) < 1e-4);

    let mut sel = LocomotionStateSelector::new(0.5, 0.2, 3);
    let _ = sel.select(false, true, false, false, 5.0);
    let _ = sel.select(false, false, false, false, 0.0);
    assert_eq!(
        sel.select(false, true, false, false, 0.0),
        (AnimState::Grounded, false)
    );

    let mut lock = FootLockState::default();
    let lift = EntityId::new(1, 5);
    lock.update(
        true,
        Some(lift),
        Vec3::ZERO,
        Vec3::new(0.2, 0.0, 0.0),
        false,
    );
    assert_eq!(
        lock.world_target(Vec3::new(0.0, 3.0, 0.0)),
        Some(Vec3::new(0.2, 3.0, 0.0))
    );
    lock.update(
        true,
        Some(lift),
        Vec3::new(0.0, 3.0, 0.0),
        Vec3::new(0.2, 3.0, 0.0),
        true,
    );
    assert!(!lock.is_planted());

    let clock = SharedActionClock {
        action_id: 7,
        start_tick: 100,
        duration_ticks: 40,
    };
    assert!((clock.fraction_at(120) - 0.5).abs() < 1e-5);

    let nan_delta = [Vec3::new(f32::NAN, 0.0, 0.0)];
    assert!(apply_morph_weights(&[Vec3::ZERO], &[(&nan_delta, 1.0)]).is_err());
}

#[test]
fn logic_08_half_life_decay_and_utility_switch_margin() {
    let conf = decay_confidence(1.0, 120, 60.0);
    assert!((conf - 0.25).abs() < 1e-5);

    let candidates = [
        UtilityCandidate {
            goal_id: 1,
            target_id: 1,
            score: 0.65,
            immediate_danger: false,
        },
        UtilityCandidate {
            goal_id: 2,
            target_id: 1,
            score: 0.68,
            immediate_danger: false,
        },
    ];
    assert_eq!(
        select_utility_goal(&candidates, Some((1, 1)), 0.05),
        Some((1, 1))
    );
    assert_eq!(
        select_utility_goal(&candidates, Some((1, 1)), 0.02),
        Some((2, 1))
    );
}

#[test]
fn logic_09_baseline_epoch_guard_and_seat_expiry() {
    let mut asm = BaselineAssembler::default();
    let hash = sha256(b"data");
    asm.push(BaselineChunk {
        baseline_id: 1,
        epoch: 2,
        tick: 10,
        index: 0,
        total: 2,
        full_sha256: hash,
        bytes: b"da".to_vec(),
    })
    .unwrap();
    assert!(
        asm.push(BaselineChunk {
            baseline_id: 5,
            epoch: 1,
            tick: 10,
            index: 0,
            total: 1,
            full_sha256: hash,
            bytes: b"x".to_vec(),
        })
        .is_err()
    );

    let mut seats = SeatReservationTable::new(100);
    seats.assign(SeatId(1), ConnectionGen(1));
    seats.mark_disconnected(SeatId(1), ConnectionGen(1), 50);
    assert!(seats.release_expired(149).is_empty());
    assert_eq!(seats.release_expired(150), vec![SeatId(1)]);
}

#[test]
fn logic_10_pack_dup_reject_manifest_notice_digest_and_manifest_cancel() {
    let meta = AssetMeta {
        id: AssetId(1),
        logical_path: "wall.glb".into(),
        kind: AssetKind::Model,
        revision_class: RevisionClass::Gameplay,
        source_hash: sha256(b"src"),
        importer_version: 1,
        schema_version: 1,
        provenance: "original".into(),
        license_notice: "MIT".into(),
        is_mandatory_cover: false,
        is_watchdog_candidate: false,
    };
    let cooked = CookedOutput {
        id: AssetId(1),
        revision_class: RevisionClass::Gameplay,
        build_key: BuildKey(sha256(b"k")),
        bytes: b"mesh".to_vec(),
        content_hash: sha256(b"mesh"),
    };
    assert!(
        ContentPack::build(
            PackPartition::SharedGameplay,
            &[(meta.clone(), cooked.clone()), (meta, cooked)]
        )
        .is_err()
    );

    let make_manifest = |notice: &str| ReleaseManifest {
        versions: CompatibilityVersions::initial(),
        gameplay_hash: sha256(b"g"),
        cosmetic_hash: sha256(b"c"),
        packs: vec![PackManifestEntry {
            filename: "shared.rgpk".into(),
            partition: PackPartition::SharedGameplay,
            pack_sha256: sha256(b"p"),
            stored_bytes: 10,
            decoded_bytes: 10,
            asset_ids: vec![AssetId(1)],
        }],
        notices: vec![notice.into()],
        signature: vec![],
    };
    assert_ne!(
        make_manifest("MIT").canonical_digest(),
        make_manifest("MODIFIED").canonical_digest()
    );

    let mut mgr = AssetManager::new(1, 1);
    let key = ResourceKey {
        asset_id: AssetId(1),
        revision_hash: sha256(b"r"),
        locale: LocaleId::EN,
        variant: PlatformVariantTag::DesktopBc,
        device_gen: 1,
    };
    let (_claim, _need_load, _ok) = mgr.request_claim(key, 1);
    mgr.set_manifest_version(2);
    assert_eq!(mgr.canceled_loads, 1);
}

#[test]
fn logic_11_world_space_aabb_target_reject_deep_tarjan_and_24300_watchdog_matrix() {
    let mut doc = ProjectDocument::new("demo", "main", TargetPlatform::HeadlessLinux);
    let parent_id = ObjectId(1);
    let wall_id = ObjectId(2);
    let cp_id = ObjectId(3);
    doc.objects.insert(
        parent_id,
        ProjectObject::new(parent_id, "Parent", Vec3::new(10.0, 0.0, 0.0)),
    );
    let mut wall = ProjectObject::new(wall_id, "ChildWall", Vec3::ZERO);
    wall.parent = Some(parent_id);
    let mut wf = BTreeMap::new();
    wf.insert("solid".into(), FieldValue::Bool(true));
    wall.components.insert(ComponentKind::Collider, wf);
    doc.objects.insert(wall_id, wall);

    let mut cp = ProjectObject::new(cp_id, "WorldCheckpoint", Vec3::new(10.0, 0.0, 0.0));
    cp.components
        .insert(ComponentKind::Checkpoint, BTreeMap::new());
    doc.objects.insert(cp_id, cp);

    let diags = validate_project_editors(&doc);
    assert!(
        diags
            .iter()
            .any(|d| d.severity == DiagnosticSeverity::Error)
    );

    let mut encoded = doc.encode();
    let body_len = encoded.len() - 4;
    // Target byte offset: magic(4) + ver(2) + rev(8) + schema(4) + manifest_ver(8) = 26.
    encoded[26] = 250;
    let crc = rg_infra::hash::crc32(&encoded[..body_len]);
    encoded[body_len..].copy_from_slice(&crc.to_le_bytes());
    assert!(ProjectDocument::decode(&encoded).is_err());

    // Deep chain (400 nodes) exercises true iterative tarjan_scc without stack recursion.
    let nodes: Vec<ScriptNodeSpec> = (0..400usize)
        .map(|i| ScriptNodeSpec {
            id: format!("n{i}"),
            is_entry: i == 0,
            output_unit: "tick".into(),
            required_permission: None,
            grants_state: false,
            client_scope: false,
            reads_secret_writes_public: false,
            cost: 1,
            is_positive_wait_or_yield: false,
            outgoing: if i + 1 < 400 {
                vec![(format!("n{}", i + 1), "tick".into(), false)]
            } else {
                vec![]
            },
            can_fail: false,
        })
        .collect();
    let _ = validate_script_graph(&nodes, &BTreeSet::new(), 1000, 1000);

    // Enumerate the required matrix without recording static checks as runtime coverage.
    let mut total_candidates = 0usize;
    for kind in [
        WatchdogFixtureKind::Courtyard,
        WatchdogFixtureKind::SplitLevel,
        WatchdogFixtureKind::Loop,
    ] {
        let (sockets, routes) = build_fixture(kind, false);
        let rep = validate_watchdog_layout(&sockets, &routes, "sa", "sb", 6, 4);
        assert_eq!(rep.candidate_rule_cases, 8_100);
        assert_eq!(rep.rule_cases_checked, 0);
        assert!(!rep.leave_one_out_ok);
        total_candidates += rep.candidate_rule_cases;
    }
    assert_eq!(total_candidates, 24_300);
}

#[test]
fn logic_13_to_18_bug_regressions_and_gates() {
    // 13.2 preserves successful branches and cancels only unfinished ones.
    let mut camp = CampaignState::new("slot1", "ch1");
    camp.missions.insert(
        "a".into(),
        MissionRecord {
            id: "a".into(),
            state: MissionState::Active { iteration: 1 },
            prerequisites: vec![],
            objectives: vec![ObjectiveProgress {
                id: "oa".into(),
                fact_class: 1,
                count: 0,
                threshold: 1,
            }],
            join: ObjectiveJoin::All,
            cancel_branches_on_complete: vec!["b".into(), "c".into()],
            reward_id: None,
            reward_repeatable: false,
        },
    );
    camp.missions.insert(
        "b".into(),
        MissionRecord {
            id: "b".into(),
            state: MissionState::Active { iteration: 1 },
            prerequisites: vec![],
            objectives: vec![ObjectiveProgress {
                id: "ob".into(),
                fact_class: 1,
                count: 0,
                threshold: 1,
            }],
            join: ObjectiveJoin::All,
            cancel_branches_on_complete: vec![],
            reward_id: Some("r_b".into()),
            reward_repeatable: false,
        },
    );
    let mut unfinished = camp.missions["b"].clone();
    unfinished.id = "c".into();
    unfinished.objectives[0].threshold = 2;
    camp.missions.insert("c".into(), unfinished);
    let done = camp.advance_phase5(
        &[(
            EventId {
                epoch: 1,
                tick: 1,
                system: SystemId::Scripting,
                order: 1,
            },
            1,
        )],
        "party",
    );
    assert_eq!(done, vec!["a".to_string(), "b".to_string()]);
    assert!(camp.completed.contains("b"));
    assert_eq!(
        camp.missions["c"].state,
        MissionState::Terminal {
            iteration: 1,
            succeeded: false
        }
    );

    // 13.4 Consensus with invalid option must NOT pass.
    let mut vote = SharedDecisionVote::open(
        1,
        BTreeSet::from([SeatId(1), SeatId(2)]),
        vec!["north".into()],
        "safe",
        SharedVotePolicy::Consensus,
        100,
    );
    vote.cast_ballot(1, SeatId(1), 1, "north");
    vote.cast_ballot(1, SeatId(2), 1, "INVALID");
    assert_eq!(vote.evaluate(50), None);

    // 14.3 NaN distance returns 0.0 damage.
    let cat = reference_catalog();
    assert_eq!(cat[0].damage_at_distance(f32::NAN), 0.0);

    // 15.1 objective is not interrupted; self-damage excluded from killer credit.
    let obj = EntityId::new(1, 50);
    let actor = EntityId::new(1, 1);
    let batch = resolve_effect_batch(
        &[
            CombatantState {
                id: obj,
                life_gen: 1,
                team: Some(TeamId(1)),
                alive: true,
                immune: false,
                pool: DefensePool {
                    shield: 0,
                    armor: 0,
                    health: 10,
                    armor_absorption_pct: 0,
                },
                max_health: 10,
                is_objective: true,
            },
            CombatantState {
                id: actor,
                life_gen: 1,
                team: Some(TeamId(0)),
                alive: true,
                immune: false,
                pool: DefensePool {
                    shield: 0,
                    armor: 0,
                    health: 10,
                    armor_absorption_pct: 0,
                },
                max_health: 10,
                is_objective: false,
            },
        ],
        &[
            DamageProposal {
                contact_id: 1,
                action_order: 1,
                contact_index: 0,
                source: actor,
                source_team: Some(TeamId(0)),
                cause_action_id: 1,
                target: obj,
                target_gen: 1,
                amount: 10,
                is_objective: true,
            },
            DamageProposal {
                contact_id: 2,
                action_order: 2,
                contact_index: 0,
                source: actor,
                source_team: Some(TeamId(0)),
                cause_action_id: 2,
                target: actor,
                target_gen: 1,
                amount: 10,
                is_objective: false,
            },
        ],
        &[],
        true,
    );
    assert!(!batch.interrupted_casters.contains(&obj));
    assert!(!batch.eliminations.iter().any(|e| e.victim == actor));

    // 15.5 double-lock rejected.
    let mut roster = RosterSelector::new(true);
    let seats = [(TeamId(0), SeatId(1))];
    roster.lock_with_autofill(&seats).unwrap();
    assert!(roster.lock_with_autofill(&seats).is_err());
    let _ = RoleId::Guardian;

    // 16.2 SpawnSelector clamps NaN safely.
    let mut sel = SpawnSelector::default();
    sel.begin_tick();
    let mut pts = vec![
        SpawnPoint {
            id: 1,
            team: Some(TeamId(0)),
            position: Vec3::ZERO,
            is_fallback: false,
            last_used_tick: 0,
            clear: true,
            enemy_sightline: false,
            enemy_safety: f32::NAN,
            teammate_proximity: 0.0,
            death_exposure: 0.0,
        },
        SpawnPoint {
            id: 2,
            team: Some(TeamId(0)),
            position: Vec3::X,
            is_fallback: false,
            last_used_tick: 0,
            clear: true,
            enemy_sightline: false,
            enemy_safety: 0.8,
            teammate_proximity: 0.2,
            death_exposure: 0.0,
        },
    ];
    assert_eq!(
        sel.select(&mut pts, Some(TeamId(0)), false, 10, SeatId(1))
            .unwrap(),
        2
    );

    // 17.2-17.3 PrivateSocketVote + conflicting sight sample dedup.
    let mut pvote = PrivateSocketVote::new(BTreeSet::from([SeatId(1)]), vec!["s1".into()]);
    assert!(pvote.vote(SeatId(1), "s1"));
    let mut tracker = ObjectiveKnowledgeTracker::new(TeamId(0), RegionId(1));
    tracker.record_sight_tick(0, &[(SeatId(2), true, 5.0), (SeatId(2), false, 5.0)]);
    assert_ne!(
        tracker.authorize(SeatId(2), TeamId(1), DisclosureSurface::Transform),
        ObjectiveKnowledge::Exact
    );

    // 18.1-18.4 GateRegistry + metadata_compatible + egress formula.
    let mut gates = GateRegistry::default();
    gates.record(
        DeliveryGate::APlatform,
        "rust_build",
        CheckStatus::Passed,
        "compiled",
    );
    gates.record(
        DeliveryGate::APlatform,
        "android_device",
        CheckStatus::Unrun,
        "no physical phone",
    );
    assert_eq!(
        gates.gate_status(DeliveryGate::APlatform),
        CheckStatus::Unrun
    );
    assert_eq!(estimate_match_hour_egress_bytes(8, 25 * 1024), 737_280_000);

    let m1 = RunMetadata {
        build_id: "b1".into(),
        target: "linux".into(),
        driver: "headless".into(),
        versions: EngineVersions::default(),
        manifest_version: 1,
        modules: vec![],
        scenario: "door".into(),
        seed: 9,
    };
    let mut m2 = m1.clone();
    assert!(metadata_compatible(&m1, &m2));
    m2.seed = 10;
    assert!(!metadata_compatible(&m1, &m2));
    let _ = GrantRevision(1);
}
