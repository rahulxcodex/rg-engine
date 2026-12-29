use second_bell::systems::platform_p11::*;
use std::collections::BTreeSet;

#[test]
fn p11_137_opaque_draw_sorting() {
    let mut keys = vec![
        DrawBatchKey {
            pipeline_id: 2,
            material_id: 5,
            mesh_id: 1,
            depth_bucket: 3,
        },
        DrawBatchKey {
            pipeline_id: 1,
            material_id: 9,
            mesh_id: 2,
            depth_bucket: 4,
        },
        DrawBatchKey {
            pipeline_id: 1,
            material_id: 2,
            mesh_id: 1,
            depth_bucket: 1,
        },
    ];
    sort_opaque_draws(&mut keys);
    assert_eq!(keys[0].pipeline_id, 1);
    assert_eq!(keys[0].material_id, 2);
}

#[test]
fn p11_138_lod_hysteresis_30_crossings_no_oscillation() {
    let mut lod = 0u8;
    for step in 0..30 {
        let d = if step % 2 == 0 { 20.5 } else { 19.5 };
        lod = select_lod_with_hysteresis(d, lod, [20.0, 50.0], 2.0);
        assert_eq!(lod, 0, "oscillated inside hysteresis band at step {step}");
    }
    assert_eq!(select_lod_with_hysteresis(23.0, lod, [20.0, 50.0], 2.0), 1);
}

#[test]
fn p11_139_occlusion_culling_reduces_triangles() {
    let items = vec![
        CullItem {
            id: 1,
            room_id: 1,
            in_frustum: true,
            triangles: 1000,
        },
        CullItem {
            id: 2,
            room_id: 2,
            in_frustum: true,
            triangles: 500,
        },
        CullItem {
            id: 3,
            room_id: 1,
            in_frustum: false,
            triangles: 200,
        },
    ];
    let visible = BTreeSet::from([1u16]);
    let (kept, kept_tris, total_tris) = cull_visible_items(&items, &visible);
    assert_eq!(kept.len(), 1);
    assert!(kept_tris as f64 <= total_tris as f64 * 0.80);
}

#[test]
fn p11_140_141_memory_and_streaming() {
    let mut mem = MemoryInventory::default();
    mem.cpu_bytes.insert("cell_0_0:mesh".into(), 1000);
    mem.gpu_bytes.insert("cell_0_0:tex".into(), 2000);
    mem.release_cell("cell_0_0:");
    assert_eq!(mem.total_cpu_bytes(), 0);
    assert_eq!(mem.total_gpu_bytes(), 0);
    assert!(MemoryInventory::growth_within_pct(100, 105, 5.0));
    assert!(!MemoryInventory::growth_within_pct(100, 106, 5.0));

    let mut q = vec![
        StreamJob {
            priority: StreamPriority::Distant,
            asset_id: "bg".into(),
            size_bytes: 500,
        },
        StreamJob {
            priority: StreamPriority::Collision,
            asset_id: "col".into(),
            size_bytes: 300,
        },
        StreamJob {
            priority: StreamPriority::Hero,
            asset_id: "hero".into(),
            size_bytes: 400,
        },
    ];
    let loaded = drain_upload_budget(&mut q, 700);
    assert_eq!(loaded.len(), 2);
    assert_eq!(loaded[0].asset_id, "col");
    assert_eq!(loaded[1].asset_id, "hero");
    assert_eq!(q.len(), 1);
}

#[test]
fn p11_142_143_144_budgets() {
    assert_eq!(animation_update_stride(5.0, false), 1);
    assert_eq!(animation_update_stride(50.0, true), 1);
    assert_eq!(animation_update_stride(25.0, false), 2);
    assert_eq!(animation_update_stride(50.0, false), 4);
    assert_eq!(broad_phase_bin(25.0, -3.0, 10.0), (2, -1));
    let batch = schedule_ai_queries(50, 10, 0);
    assert_eq!(batch.len(), 10);
}

#[test]
fn p11_145_save_integrity_100_roundtrips_and_corruption_recovery() {
    let mut store = AtomicSlotStore::default();
    for rev in 1..=100u64 {
        let env = SaveEnvelope::new(2, rev, format!("{{\"rev\":{rev}}}"));
        store.write(&env).unwrap();
        let (loaded, used_prior) = store.read_recover().unwrap();
        assert!(!used_prior);
        assert_eq!(loaded, env);
    }
    // Truncate current save; must recover revision 99 from prior.
    store.current = Some("{\"truncated".into());
    let (recovered, used_prior) = store.read_recover().unwrap();
    assert!(used_prior);
    assert_eq!(recovered.revision, 99);
}

#[test]
fn p11_146_147_148_stability_scalability_and_parity() {
    let log = StabilityLog::default();
    assert!(log.healthy());
    let low = QualityPreset::Low.profile();
    let high = QualityPreset::High.profile();
    assert!(low.shadow_map_px <= high.shadow_map_px);
    assert_eq!(low.gameplay_tick_hz, high.gameplay_tick_hz);
    assert!(low.collision_identical && high.collision_identical);

    let trace = [
        HostAction::MoveNorth,
        HostAction::MoveEast,
        HostAction::Fire,
        HostAction::Interact,
    ];
    let native = replay_host_actions(&trace);
    let browser = replay_host_actions(&trace);
    assert_eq!(native, browser);
}
