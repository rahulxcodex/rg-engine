//! Integration acceptance tests for `rg-infra`.

use glam::{Mat4, Quat, Vec3};
use rg_core::{EntityId, PlatformLifecycleEvent, SystemId};
use rg_infra::events::{CoalescingQueue, EventBus, FactScope, RetryDeduplicator, SlotRegistry};
use rg_infra::hash::sha256;
use rg_infra::jobs::{
    GenerationBarrier, JobId, JobPriority, JobResult, JobScheduler, JobSpec, is_staggered_due,
    validate_job_result,
};
use rg_infra::logging::{DegradationController, DegradationLevel, LogSeverity, StructuredLogger};
use rg_infra::math::{
    CanonicalTransform, DefensePool, QuantizedCellPos, apply_fixed_damage, reparent_keep_world,
};
use rg_infra::memory::{DeviceProfileBudgets, MemoryBudget, MemoryPoolKind};
use rg_infra::platform::{
    HostLifecycleController, LaunchModule, PermissionKind, PermissionState, PlatformCapabilities,
    ProfileRequirements, StartupGuard, WindowSurfaceState, negotiate_capabilities,
    resolve_launch_profile,
};
use rg_infra::time::{
    ClockSyncEstimator, DeterministicRng, RationalCadence, RngStreamKind, ServerDeadlineScheduler,
    SimulationClock, TickDuration,
};
use rg_infra::vfs::{
    AtomicSlotStore, IdempotentOutbox, MatchResultKey, MemoryStorageBackend, MountKind, MountPath,
    RewardGrantKey, StorageBackend,
};

#[test]
fn logic_12_5_resize_cancel_deny_permission_and_resume_after_one_hour() {
    // 1. Deny optional gyro -> touch fallback.
    let mut caps = PlatformCapabilities::headless_linux(64 * 1024 * 1024, 64 * 1024 * 1024);
    caps.has_gpu = true;
    caps.has_window = true;
    caps.max_texture_dim = 2048;
    caps.supports_multithreading = false;
    caps.permissions
        .insert(PermissionKind::Gyroscope, PermissionState::Denied);
    let req = ProfileRequirements::client(1024, 32 * 1024 * 1024, 16 * 1024 * 1024);
    let report = negotiate_capabilities(&caps, &req).unwrap();
    assert!(!report.use_gyro);
    assert!(!report.use_worker_threads);

    // 2. Start scene upload job, resize to zero, cancel scene, resume after 1 hour.
    let mut budget = MemoryBudget::from_profile(DeviceProfileBudgets::DESKTOP_WEB);
    let mut sched = JobScheduler::default();
    let mut barrier = GenerationBarrier::default();
    let scene_gen = 7u64;
    let owner = EntityId::new(1, 100);
    barrier.acquire(scene_gen);

    sched
        .submit_batch(vec![JobSpec {
            id: JobId(1),
            priority: JobPriority::Normal,
            deadline_tick: 10,
            dependencies: vec![],
            memory_pool: MemoryPoolKind::GpuStaging,
            memory_bytes: 1024,
            owner,
            world_gen: scene_gen,
            input_revision: 3,
            total_slices: 4,
        }])
        .unwrap();
    assert_eq!(sched.start_next(&mut budget), Some(JobId(1)));
    assert_eq!(budget.outstanding_handles(), 1);

    let mut lifecycle =
        HostLifecycleController::new(false, WindowSurfaceState::new(1280, 720, 1.0, 0), true);
    lifecycle.handle_event(PlatformLifecycleEvent::Resize {
        width: 0,
        height: 720,
    });
    assert!(lifecycle.surface.suspended);
    assert!(lifecycle.take_cancel_inputs_flag());

    // Cancel scene generation -> frees memory immediately and rejects late result.
    assert_eq!(sched.cancel_generation(scene_gen, &mut budget), 1);
    assert_eq!(budget.outstanding_handles(), 0);
    barrier.release(scene_gen);
    assert!(barrier.can_free(scene_gen));

    let late = JobResult {
        job_id: JobId(1),
        owner,
        world_gen: scene_gen,
        input_revision: 3,
        payload: vec![1u8; 8],
    };
    assert!(validate_job_result(&late, owner, scene_gen + 1, 3).is_err());

    // Resume after 1 hour -> zero time burst, paused anchor reset cleanly.
    let mut clock = SimulationClock::offline_60hz();
    let _ = clock.advance_to(0);
    let step = clock.advance_to(3_600 * 1_000_000_000);
    assert!(step.paused);
    assert_eq!(step.ticks, 0);
    clock.reset_anchor(3_600 * 1_000_000_000);
    let next = clock.advance_to(3_600 * 1_000_000_000 + 16_666_667);
    assert_eq!(next.ticks, 1);
}

#[test]
fn single_worker_vs_reversed_multi_worker_produce_identical_committed_facts() {
    let items: Vec<(u64, &[u8])> = vec![(10, b"mesh-a"), (20, b"mesh-b"), (30, b"mesh-c")];
    let mut single_order = Vec::new();
    for &(id, bytes) in &items {
        single_order.push((id, sha256(bytes)));
    }
    // Simulate multi-worker finishing in reverse order, committing sorted by stable ID.
    let mut worker_out = Vec::new();
    for &(id, bytes) in items.iter().rev() {
        worker_out.push((id, sha256(bytes)));
    }
    worker_out.sort_by_key(|(id, _)| *id);
    assert_eq!(single_order, worker_out);
}

#[test]
fn startup_unwind_reverses_only_initialized_services() {
    let mut guard = StartupGuard::default();
    guard.mark_initialized("logger");
    guard.mark_initialized("clock");
    guard.mark_initialized("vfs");
    let mut stopped = Vec::new();
    guard.unwind_reverse(|s| stopped.push(s.to_string()));
    assert_eq!(stopped, vec!["vfs", "clock", "logger"]);
}

#[test]
fn profile_subtraction_check_for_offline_room_has_no_network_or_story() {
    let mods = vec![
        LaunchModule {
            id: "entry_room".into(),
            version: 1,
            enabled: true,
            required_deps: vec!["world".into(), "physics".into(), "render".into()],
            optional_deps: vec![],
        },
        LaunchModule {
            id: "world".into(),
            version: 1,
            enabled: true,
            required_deps: vec!["infra".into()],
            optional_deps: vec![],
        },
        LaunchModule {
            id: "physics".into(),
            version: 1,
            enabled: true,
            required_deps: vec!["world".into()],
            optional_deps: vec![],
        },
        LaunchModule {
            id: "render".into(),
            version: 1,
            enabled: true,
            required_deps: vec!["world".into()],
            optional_deps: vec![],
        },
        LaunchModule {
            id: "infra".into(),
            version: 1,
            enabled: true,
            required_deps: vec![],
            optional_deps: vec![],
        },
        LaunchModule {
            id: "network".into(),
            version: 1,
            enabled: false,
            required_deps: vec![],
            optional_deps: vec![],
        },
    ];
    let resolved = resolve_launch_profile(&["entry_room"], &mods).unwrap();
    assert!(!resolved.startup_order.iter().any(|m| m == "network"));
    assert_eq!(resolved.startup_order[0], "infra");
}

#[test]
fn deadlines_cadence_rng_events_math_storage_and_logging_cooperate() {
    // Exclusive end tick convention.
    let dur = TickDuration::new(100, 60).unwrap();
    assert!(dur.is_active_at(100));
    assert!(dur.is_active_at(159));
    assert!(dur.is_expired_at(160));

    // Server deadline misses never skip ticks.
    let mut srv = ServerDeadlineScheduler::new(0, 60, 5).unwrap();
    let d = srv.poll(50_000_000); // ticks 0,1,2,3 due
    assert_eq!(d.ticks_due, 4);
    assert!(d.shed_optional_work);
    assert!(srv.missed_deadlines >= 3);

    // 800 RPM exact cadence.
    let mut rpm = RationalCadence::new(60, 800).unwrap();
    assert_eq!((0..60).filter(|&t| rpm.try_fire(t)).count(), 14);

    // Clock sync rejects invalid negative delta and sleeps cleanly.
    let mut sync = ClockSyncEstimator::default();
    assert!(sync.record_exchange(100, 110, 112, 90).is_none());
    assert!(sync.record_exchange(100, 110, 112, 120).is_some());

    // Isolated RNG streams.
    let e = EntityId::new(1, 2);
    let mut rng_a = DeterministicRng::derive(9, RngStreamKind::Spread, e, 4);
    let mut rng_b = DeterministicRng::derive(9, RngStreamKind::Spread, e, 4);
    assert_eq!(rng_a.next_range(100), rng_b.next_range(100));

    // Staggered sensing.
    assert!(is_staggered_due(5, 11, 6));
    assert!(!is_staggered_due(5, 12, 6));

    // Coalescing, dedup, slots, events.
    let mut coal = CoalescingQueue::default();
    coal.push("preview", 1);
    coal.push("preview", 2);
    assert_eq!(coal.coalesced_count, 1);
    assert_eq!(coal.drain(), vec![("preview", 2)]);

    let mut dedup = RetryDeduplicator::new(2);
    assert!(dedup.accept(1));
    assert!(!dedup.accept(1));
    assert!(dedup.accept(2));
    assert!(dedup.accept(3));
    assert!(dedup.accept(1));

    let mut slots = SlotRegistry::new(1);
    let h = slots.insert(10u32);
    let _ = slots.remove(h);
    assert!(slots.get(h).is_none());

    let mut bus = EventBus::new(8);
    let sub = bus.subscribe(1, FactScope::World);
    assert_eq!(bus.dispatch(1, FactScope::World, 99u32), 1);
    assert_eq!(bus.drain_for(sub), vec![99]);

    // Transform, quantization, fixed damage.
    let p = CanonicalTransform::new(Vec3::new(10.0, 0.0, 0.0), Quat::IDENTITY, Vec3::splat(2.0))
        .unwrap();
    let c = Mat4::from_translation(Vec3::new(14.0, 0.0, 0.0));
    let local = reparent_keep_world(
        c,
        Mat4::from_translation(Vec3::new(5.0, 0.0, 0.0)),
        1e-4,
        1e-4,
    )
    .unwrap();
    assert!((local.translation.x - 9.0).abs() < 1e-4);
    assert!(p.normal_matrix().is_ok());
    let qp = QuantizedCellPos::from_meters(Vec3::new(15.999, 0.0, 0.0), 16_000).unwrap();
    assert_eq!(qp.apply_delta_mm([1, 0, 0]).unwrap().cell[0], 1);
    let mut hp = DefensePool {
        shield: 10,
        armor: 8,
        health: 20,
        armor_absorption_pct: 50,
    };
    apply_fixed_damage(&mut hp, 18);
    assert_eq!((hp.shield, hp.armor, hp.health), (0, 4, 16));

    // Storage isolation: read-only packs cannot be written; atomic saves & outbox work.
    let mut storage = MemoryStorageBackend::new(4096);
    let pack_path = MountPath::new(MountKind::ReadOnlyPacks, "base.rgpk", 4).unwrap();
    assert!(storage.write(&pack_path, b"nope").is_err());
    let mut slot = AtomicSlotStore::new("solo_0").unwrap();
    let lease = slot.acquire_lease();
    slot.commit(&mut storage, lease, b"state-1").unwrap();
    let mut outbox = IdempotentOutbox::default();
    assert!(
        outbox
            .record_match_result(
                MatchResultKey {
                    match_id: "m".into(),
                    outcome_revision: 1
                },
                b"ok"
            )
            .unwrap()
    );
    assert!(outbox.claim_reward(RewardGrantKey {
        slot_id: "solo_0".into(),
        mission_id: "m1".into(),
        reward_id: "key".into(),
        beneficiary: "p1".into(),
        iteration: 0,
    }));
    assert!(!outbox.claim_reward(RewardGrantKey {
        slot_id: "solo_0".into(),
        mission_id: "m1".into(),
        reward_id: "key".into(),
        beneficiary: "p1".into(),
        iteration: 0,
    }));

    // Logger & degradation controller.
    let mut log = StructuredLogger::new("v0.1", 8, 60, 2);
    assert!(log.log(
        LogSeverity::Info,
        SystemId::Scenes,
        1,
        1,
        1,
        None,
        None,
        0,
        "ok",
        "secret=xyz"
    ));
    assert!(log.records()[0].message.contains("[REDACTED]"));
    let mut deg = DegradationController::new(16.67, 1, 1);
    assert_eq!(
        deg.update(&[25.0; 10]),
        DegradationLevel::ReduceOptionalEffects
    );
}

#[test]
fn audit_regressions_unicode_redaction_and_restart_slot_recovery() {
    // Non-ASCII uppercase dotted I expands byte length under Unicode to_lowercase().
    let msg = "İ user TOKEN=secret999 ok";
    let redacted = StructuredLogger::redact_sensitive(msg);
    assert_eq!(redacted, "İ user TOKEN=[REDACTED] ok");

    // Reopening a fresh AtomicSlotStore discovers surviving gen_1.bin when gen_2.bin is corrupt.
    let mut storage = MemoryStorageBackend::new(4096);
    let mut s1 = AtomicSlotStore::new("slot_restart").unwrap();
    let l1 = s1.acquire_lease();
    s1.commit(&mut storage, l1, b"v1").unwrap();
    let l2 = s1.acquire_lease();
    s1.commit(&mut storage, l2, b"v2").unwrap();
    let p2 = MountPath::new(MountKind::Saves, "slot_restart/gen_2.bin", 4).unwrap();
    assert!(storage.corrupt_byte(&p2, 64));

    let fresh = AtomicSlotStore::new("slot_restart").unwrap();
    let (info, data, fell_back) = fresh.load_verified(&storage).unwrap();
    assert!(fell_back);
    assert_eq!(info.generation, 1);
    assert_eq!(data, b"v1");
}

#[test]
fn damaged_pointer_reports_recovery_without_losing_the_latest_commit() {
    let mut storage = MemoryStorageBackend::new(4096);
    let mut store = AtomicSlotStore::new("clinic").unwrap();
    for payload in [b"v1", b"v2"] {
        let lease = store.acquire_lease();
        store.commit(&mut storage, lease, payload).unwrap();
    }
    assert!(!store.load_verified(&storage).unwrap().2);
    let path = MountPath::new(MountKind::Saves, "clinic/active.ptr", 4).unwrap();
    storage.remove(&path).unwrap();
    for truncated in [false, true] {
        if truncated {
            storage.write(&path, &[1]).unwrap();
        }
        let fresh = AtomicSlotStore::open("clinic", &storage).unwrap();
        for reader in [&store, &fresh] {
            let (info, data, recovered) = reader.load_verified(&storage).unwrap();
            assert!(recovered);
            assert_eq!(info.generation, 2);
            assert_eq!(data, b"v2");
        }
    }
}
