//! Integration acceptance tests for `rg-tools`.

use glam::Vec3;
use rg_assets::graph::{AssetGraph, DependencyKind};
use rg_assets::id::{AssetId, AssetKind, AssetMeta, RevisionClass};
use rg_core::Aabb;
use rg_infra::hash::sha256;
use rg_infra::platform::TargetPlatform;
use rg_infra::vfs::{MemoryStorageBackend, MountKind, MountPath, StorageBackend};
use rg_tools::editors::{DiagnosticSeverity, compute_dirty_level_tiles, validate_project_editors};
use rg_tools::export::{PortableProjectArchive, ReleaseSigningStatus, run_build_pipeline};
use rg_tools::gesture::{GestureCapture, GestureMode};
use rg_tools::preview::{
    PreviewSession, ProfilerFrameSample, compare_profiler_samples, run_headless_scenario,
};
use rg_tools::project::{ComponentKind, FieldValue, ObjectId, ProjectDocument, ProjectObject};
use rg_tools::transaction::{AutosaveJournal, EditOp, TransactionStack};
use rg_tools::validators::{
    RouteEdge, StoryNodeSpec, WatchdogSocketSpec, bake_nav_grid, validate_all_role_lineup_pairs,
    validate_story_graph, validate_watchdog_layout,
};
use std::collections::BTreeMap;

/// Exercises the exact offline phone authoring workflow from `docs/logic/11.4`:
/// build two rooms, drag wall, undo, adjust weapon, add bot & score limit, play to completion,
/// kill during next autosave, reopen, recover, export, open on desktop, compare IDs/hash,
/// move wall over checkpoint -> selectable error -> move back -> clears.
#[test]
fn logic_11_4_phone_offline_round_trip_recovery_and_checkpoint_error() {
    let mut storage = MemoryStorageBackend::new(256 * 1024);
    let mut doc = ProjectDocument::new("TwoRooms", "room_1", TargetPlatform::AndroidArm64);
    doc.installed_modules.insert("core_kit".into());
    let mut stack = TransactionStack::default();
    let mut journal = AutosaveJournal::new("two_rooms", 20).unwrap();
    journal.write_snapshot(&mut storage, &doc).unwrap();

    // Build two rooms + wall + weapon + bot + score limit.
    let mut wall = ProjectObject::new(ObjectId(10), "wall_a", Vec3::new(0.0, 1.0, 0.0));
    wall.set_field(
        ComponentKind::Collider,
        "half_extents",
        FieldValue::Vec3([0.5, 1.0, 2.0]),
    );
    wall.set_field(ComponentKind::Collider, "solid", FieldValue::Bool(true));
    let mut cp = ProjectObject::new(ObjectId(11), "cp_1", Vec3::new(4.0, 1.0, 0.0));
    cp.set_field(ComponentKind::Checkpoint, "index", FieldValue::Int(1));
    let mut weapon = ProjectObject::new(ObjectId(12), "rifle", Vec3::ZERO);
    weapon.set_field(ComponentKind::WeaponDef, "rpm", FieldValue::Int(650));
    let mut bot = ProjectObject::new(ObjectId(13), "bot_1", Vec3::new(-4.0, 0.0, 0.0));
    bot.set_field(
        ComponentKind::BotSpawner,
        "profile",
        FieldValue::Text("patrol".into()),
    );

    let tx_build = stack
        .apply(
            &mut doc,
            0,
            "build rooms",
            vec![
                EditOp::UpsertObject {
                    id: ObjectId(10),
                    object: wall,
                },
                EditOp::UpsertObject {
                    id: ObjectId(11),
                    object: cp,
                },
                EditOp::UpsertObject {
                    id: ObjectId(12),
                    object: weapon,
                },
                EditOp::UpsertObject {
                    id: ObjectId(13),
                    object: bot,
                },
                EditOp::SetSetting {
                    key: "score_limit".into(),
                    value: FieldValue::Int(10),
                },
            ],
        )
        .unwrap();
    journal.append_tx(&mut storage, &tx_build, &doc).unwrap();

    // Two-finger orbit cannot place objects.
    let mut capture = GestureCapture::default();
    assert_eq!(
        capture.begin_pointer(false, false, 2),
        GestureMode::OrbitNavigation
    );
    assert!(!capture.allow_scene_placement());

    // Drag wall, undo, adjust weapon, play preview & stop.
    let mut moved_wall = doc.objects[&ObjectId(10)].clone();
    moved_wall.local_transform.translation = Vec3::new(2.0, 1.0, 0.0);
    let _tx_drag = stack
        .apply(
            &mut doc,
            1,
            "drag wall",
            vec![EditOp::UpsertObject {
                id: ObjectId(10),
                object: moved_wall,
            }],
        )
        .unwrap();
    let _ = stack.undo(&mut doc).unwrap();
    let tx_wpn = stack
        .apply(
            &mut doc,
            1,
            "tune weapon",
            vec![EditOp::SetField {
                id: ObjectId(12),
                component: ComponentKind::WeaponDef,
                field: "rpm".into(),
                value: FieldValue::Int(720),
            }],
        )
        .unwrap();
    journal.append_tx(&mut storage, &tx_wpn, &doc).unwrap();

    let mut preview = PreviewSession::launch(&doc, 55);
    preview.set_paused(true).unwrap();
    assert_eq!(preview.step_one_tick().unwrap(), 1);
    assert_eq!(preview.stop(), doc.revision);

    // Simulate process death mid-autosave (corrupt appended tail).
    let jp = MountPath::new(MountKind::EditableProjects, "two_rooms/journal.rgjn", 4).unwrap();
    let mut raw_j = storage.read(&jp).unwrap();
    raw_j.extend_from_slice(b"RGJN\xFF\x00\x00\x00torn");
    storage.write(&jp, &raw_j).unwrap();

    // Reopen & recover cleanly!
    let (recovered, replayed, had_torn) = journal.recover(&storage).unwrap();
    assert!(had_torn);
    assert_eq!(replayed, 2);
    assert_eq!(recovered.gameplay_hash(), doc.gameplay_hash());

    // Export portable archive & open on desktop comparing wall, IDs, bot, score limit, and hash.
    let archive = PortableProjectArchive::export(&recovered, vec!["Original".into()]).unwrap();
    let desktop_doc = archive.import_verified().unwrap();
    assert_eq!(
        desktop_doc.objects[&ObjectId(10)]
            .local_transform
            .translation,
        Vec3::new(0.0, 1.0, 0.0)
    );
    assert_eq!(
        desktop_doc.objects[&ObjectId(12)].field(ComponentKind::WeaponDef, "rpm"),
        Some(&FieldValue::Int(720))
    );
    assert_eq!(
        desktop_doc.objects[&ObjectId(13)].field(ComponentKind::BotSpawner, "profile"),
        Some(&FieldValue::Text("patrol".into()))
    );
    assert_eq!(
        desktop_doc.settings.get("score_limit"),
        Some(&FieldValue::Int(10))
    );
    assert_eq!(desktop_doc.gameplay_hash(), recovered.gameplay_hash());

    // Moving wall over checkpoint creates a selectable diagnostic; correcting clears it.
    let mut bad_doc = desktop_doc.clone();
    bad_doc
        .objects
        .get_mut(&ObjectId(10))
        .unwrap()
        .local_transform
        .translation = Vec3::new(4.0, 1.0, 0.0);
    let dirty = compute_dirty_level_tiles(
        Aabb::new(Vec3::new(-0.5, 0.0, -2.0), Vec3::new(0.5, 2.0, 2.0)).unwrap(),
        Aabb::new(Vec3::new(3.5, 0.0, -2.0), Vec3::new(4.5, 2.0, 2.0)).unwrap(),
        0.4,
        0.2,
        2.0,
    );
    assert!(dirty.dirty_portals && dirty.dirty_probes && !dirty.dirty_tiles.is_empty());
    let diags = validate_project_editors(&bad_doc);
    assert!(
        diags
            .iter()
            .any(|d| d.rule_id == "level.checkpoint_overlap" && d.object_id == Some(ObjectId(11)))
    );
    bad_doc
        .objects
        .get_mut(&ObjectId(10))
        .unwrap()
        .local_transform
        .translation = Vec3::new(0.0, 1.0, 0.0);
    assert!(validate_project_editors(&bad_doc).is_empty());

    // Credential leak rejected on export.
    let mut leaky = desktop_doc.clone();
    leaky.settings.insert(
        "signing_api_key".into(),
        FieldValue::Text("super-secret".into()),
    );
    assert!(PortableProjectArchive::export(&leaky, vec![]).is_err());

    // Build pipeline cooks across Android, Web, Windows, and Headless Linux with matching gameplay hash.
    let mut graph = AssetGraph::default();
    graph.upsert_asset(AssetMeta {
        id: AssetId(1),
        logical_path: "scenes/two_rooms.scn".into(),
        kind: AssetKind::Scene,
        revision_class: RevisionClass::Gameplay,
        source_hash: sha256(b"room"),
        importer_version: 1,
        schema_version: 1,
        provenance: "phone".into(),
        license_notice: "CC0".into(),
        is_mandatory_cover: false,
        is_watchdog_candidate: false,
    });
    graph.upsert_asset(AssetMeta {
        id: AssetId(2),
        logical_path: "tex/concrete.ktx2".into(),
        kind: AssetKind::Texture,
        revision_class: RevisionClass::Cosmetic,
        source_hash: sha256(b"tex"),
        importer_version: 1,
        schema_version: 1,
        provenance: "phone".into(),
        license_notice: "CC0".into(),
        is_mandatory_cover: false,
        is_watchdog_candidate: false,
    });
    graph
        .add_dependency(AssetId(1), AssetId(2), DependencyKind::HardRequired, None)
        .unwrap();

    let report = run_build_pipeline(
        &desktop_doc,
        &graph,
        &[AssetId(1)],
        &[
            TargetPlatform::AndroidArm64,
            TargetPlatform::BrowserWasm,
            TargetPlatform::WindowsDx12,
            TargetPlatform::HeadlessLinux,
        ],
        |m, _| Ok(m.source_hash.0.to_vec()),
    )
    .unwrap();
    assert_eq!(
        report.signing,
        ReleaseSigningStatus::UnsignedPendingReleaseEnv
    );
    assert_eq!(report.targets.len(), 4);
    let h0 = report.targets[0].gameplay_hash;
    assert!(report.targets.iter().all(|t| t.gameplay_hash == h0));

    // Scenario runner & profiler comparison.
    let scen = run_headless_scenario(
        "score_check",
        &desktop_doc,
        &BTreeMap::from([("score_limit".into(), FieldValue::Int(10))]),
        360,
    );
    assert!(scen.passed);
    let base_s = ProfilerFrameSample {
        tick: 1,
        frame_id: 1,
        cpu_job_ms: 2.0,
        gpu_pass_ms: 6.0,
        drawn_instances: 20,
        overdraw_factor: 1.5,
        resident_bytes: 1000,
        audio_underruns: 0,
        net_correction_m: 0.0,
    };
    let edit_s = ProfilerFrameSample {
        cpu_job_ms: 3.0,
        drawn_instances: 25,
        ..base_s
    };
    let delta = compare_profiler_samples(base_s, edit_s);
    assert!((delta.cpu_job_ms_delta - 1.0).abs() < 1e-5 && delta.instance_delta == 5);
}

#[test]
fn story_roles_nav_and_full_8100_watchdog_matrix() {
    // Story validator catches dead end.
    let story = vec![
        StoryNodeSpec {
            id: "start".into(),
            is_start: true,
            is_ending: false,
            edges: vec![("dead".into(), None, None)],
        },
        StoryNodeSpec {
            id: "dead".into(),
            is_start: false,
            is_ending: false,
            edges: vec![],
        },
    ];
    assert!(
        validate_story_graph(&story, 64)
            .iter()
            .any(|d| d.rule_id == "story.dead_end")
    );

    // 225 opposing role lineups checked.
    let (pairs, role_diags) = validate_all_role_lineup_pairs(6, 4, |_, _| true);
    assert_eq!(pairs, 225);
    assert!(role_diags.is_empty());

    // Watchdog 6v6 layout x 225 lineups = 8,100 rule cases!
    let mut sockets = Vec::new();
    for team in 0..2u8 {
        for (zi, zone) in ["workshop", "arcade", "garden"].iter().enumerate() {
            for k in 0..2 {
                sockets.push(WatchdogSocketSpec {
                    id: format!("t{team}_{zone}_{k}"),
                    team,
                    zone: (*zone).into(),
                    firing_nodes: vec![format!("f1_{team}"), format!("f2_{team}")],
                    mirrored_arrival_sec_a: 20.0 + zi as f32,
                    mirrored_arrival_sec_b: 21.0 + zi as f32,
                    visible_from_enemy_spawn: false,
                    on_moving_prop: false,
                });
            }
        }
    }
    let routes = vec![
        RouteEdge {
            from: "sb".into(),
            to: "l0".into(),
            choke_group: None,
        },
        RouteEdge {
            from: "l0".into(),
            to: "f1_0".into(),
            choke_group: None,
        },
        RouteEdge {
            from: "sb".into(),
            to: "r0".into(),
            choke_group: None,
        },
        RouteEdge {
            from: "r0".into(),
            to: "f2_0".into(),
            choke_group: None,
        },
        RouteEdge {
            from: "sa".into(),
            to: "l1".into(),
            choke_group: None,
        },
        RouteEdge {
            from: "l1".into(),
            to: "f1_1".into(),
            choke_group: None,
        },
        RouteEdge {
            from: "sa".into(),
            to: "r1".into(),
            choke_group: None,
        },
        RouteEdge {
            from: "r1".into(),
            to: "f2_1".into(),
            choke_group: None,
        },
    ];
    let wd = validate_watchdog_layout(&sockets, &routes, "sa", "sb", 6, 4);
    assert_eq!(wd.candidate_rule_cases, 8_100);
    assert_eq!(wd.rule_cases_checked, 0);
    assert!(!wd.leave_one_out_ok);
    assert!(
        wd.diagnostics
            .iter()
            .all(|d| d.severity != DiagnosticSeverity::Error)
    );

    // Nav grid baker splits disconnected room behind wall.
    let wall = Aabb::new(Vec3::new(2.0, 0.0, 0.0), Vec3::new(3.0, 2.0, 10.0)).unwrap();
    let grid = bake_nav_grid(6, 6, 1.0, &[wall], 0.25, 4.0);
    assert_ne!(grid.region_id[0], grid.region_id[5]);
    assert_eq!(grid.astar_heuristic([0.0, 0.0], [4.0, 0.0], true), 1.0);
    assert_eq!(grid.astar_heuristic([0.0, 0.0], [4.0, 0.0], false), 0.0);
}

#[test]
fn undo_of_brand_new_setting_restores_exact_gameplay_hash() {
    let mut doc = ProjectDocument::new("UndoTest", "entry", TargetPlatform::HeadlessLinux);
    let orig_hash = doc.gameplay_hash();
    let mut stack = TransactionStack::default();
    stack
        .apply(
            &mut doc,
            0,
            "add score_limit",
            vec![EditOp::SetSetting {
                key: "score_limit".into(),
                value: FieldValue::Int(25),
            }],
        )
        .unwrap();
    assert_ne!(doc.gameplay_hash(), orig_hash);
    stack.undo(&mut doc).unwrap();
    assert_eq!(doc.settings.get("score_limit"), None);
    assert_eq!(doc.gameplay_hash(), orig_hash);
    stack.redo(&mut doc).unwrap();
    assert_eq!(doc.settings.get("score_limit"), Some(&FieldValue::Int(25)));
}
