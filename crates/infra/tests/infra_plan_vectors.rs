//! Plan-vector tests covering docs/logic/12-infrastructure.md fixes and native adapters.

use rg_core::EntityId;
use rg_infra::events::{CriticalQueue, QueueReservation};
use rg_infra::jobs::{JobId, JobPriority, JobScheduler, JobSpec, JobState, validate_job_result};
use rg_infra::logging::StructuredLogger;
use rg_infra::memory::{MemoryBudget, MemoryPoolKind};
use rg_infra::time::{ManualClock, MonotonicClock, ServerDeadlineScheduler};
use rg_infra::vfs::{IdempotentOutbox, MountKind, StorageBackend};

fn job_spec(id: u64, deps: Vec<u64>, bytes: u64) -> JobSpec {
    JobSpec {
        id: JobId(id),
        priority: JobPriority::Normal,
        deadline_tick: 100,
        dependencies: deps.into_iter().map(JobId).collect(),
        memory_pool: MemoryPoolKind::StreamingDecoded,
        memory_bytes: bytes,
        owner: EntityId::new(1, id),
        world_gen: 1,
        input_revision: 1,
        total_slices: 1,
    }
}

#[test]
fn job_scheduler_cancel_propagates_to_dependents_and_rejects_canceled_dep() {
    let mut budget = MemoryBudget::new(1024, 0);
    let mut sched = JobScheduler::new(1);
    sched
        .submit_batch(vec![
            job_spec(1, vec![], 100),
            job_spec(2, vec![1], 100),
            job_spec(3, vec![2], 100),
            job_spec(4, vec![], 50),
        ])
        .unwrap();

    assert_eq!(sched.start_next(&mut budget), Some(JobId(1)));
    assert!(sched.cancel(JobId(1), &mut budget));
    assert_eq!(sched.state(JobId(1)), Some(JobState::Canceled));
    assert_eq!(sched.state(JobId(2)), Some(JobState::Canceled));
    assert_eq!(sched.state(JobId(3)), Some(JobState::Canceled));
    assert_eq!(sched.state(JobId(4)), Some(JobState::Pending));
    assert_eq!(budget.outstanding_handles(), 0);
    // Submitting a new job that depends on a canceled job is rejected.
    assert!(sched.submit_batch(vec![job_spec(5, vec![2], 10)]).is_err());
    // Independent job still runs cleanly.
    assert_eq!(sched.start_next(&mut budget), Some(JobId(4)));
    assert!(sched.complete(JobId(4), &mut budget));
}

#[test]
fn server_deadline_scheduler_handles_extreme_clock_jump_bounded() {
    let mut sched = ServerDeadlineScheduler::new(0, 60, 3).unwrap();
    // Simulate a 10-hour jump (2.16M ticks): must return instantly bounded to cap.
    let ten_hours_ns = 10 * 3600 * 1_000_000_000u64;
    let dec = sched.poll_bounded(ten_hours_ns, 8);
    assert_eq!(dec.ticks_due, 8);
    assert!(dec.shed_optional_work);
    assert!(dec.invoke_interruption_policy);
    assert!(sched.missed_deadlines > 2_000_000);
}

#[test]
fn deadlines_match_floor_rounding_and_capped_polls_count_misses_once() {
    let mut exact = ServerDeadlineScheduler::new(25, 60, 3).unwrap();
    for index in 0..120 {
        let deadline = exact.deadline_ns(index);
        assert_eq!(exact.poll(deadline - 1).ticks_due, 0);
        assert_eq!(exact.poll(deadline).ticks_due, 1);
    }
    assert_eq!(exact.missed_deadlines, 0);

    let mut capped = ServerDeadlineScheduler::new(25, 60, 3).unwrap();
    let now = capped.deadline_ns(6);
    for due in [2, 2, 2, 1, 0] {
        assert_eq!(capped.poll_bounded(now, 2).ticks_due, due);
        assert_eq!(capped.missed_deadlines, 6);
    }
}

#[test]
fn critical_queue_reservation_returns_capacity_on_drop() {
    let mut q: CriticalQueue<u32> = CriticalQueue::new(1);
    {
        let r: QueueReservation = q.reserve().unwrap();
        assert_eq!(q.reserved_count(), 1);
        assert!(q.reserve().is_err());
        drop(r);
    }
    assert_eq!(q.reserved_count(), 0);
    let r2 = q.reserve().unwrap();
    q.commit(r2, 42).unwrap();
    assert_eq!(q.pop(), Some(42));
}

#[test]
fn logger_redacts_api_keys_emails_json_secrets_and_unicode_safely() {
    let text = "İ api_key=sk-12345 user=alice@example.com {\"token\":\"abc\",\"password\":\"pw\",\"secret\":\"s\"}";
    let redacted = StructuredLogger::redact_sensitive(text);
    assert!(!redacted.contains("sk-12345"));
    assert!(!redacted.contains("alice@example.com"));
    assert!(!redacted.contains("\"abc\""));
    assert!(!redacted.contains("\"pw\""));
    assert!(!redacted.contains("\"s\""));
    assert!(redacted.contains("[REDACTED]"));

    let mut logger = StructuredLogger::new("test-build", 64, 10, 4).with_max_rate_entries(16);
    let clock = ManualClock::new(0);
    let _ = clock.now_ns();
    for i in 0..200u64 {
        let cause = format!("unique_cause_{i}");
        logger.log(
            rg_infra::logging::LogSeverity::Warn,
            rg_core::SystemId::Scenes,
            1,
            i,
            i,
            None,
            None,
            0,
            &cause,
            "msg",
        );
    }
    assert!(logger.rate_entry_count() <= 16);
    assert!(logger.rate_evictions() > 0);
}

#[test]
fn outbox_deduplicates_and_rejects_conflicting_payload() {
    use rg_infra::vfs::MatchResultKey;

    let mut outbox = IdempotentOutbox::default();
    let k1 = MatchResultKey {
        match_id: "7".to_string(),
        outcome_revision: 1,
    };
    let k2 = MatchResultKey {
        match_id: "7".to_string(),
        outcome_revision: 2,
    };
    assert!(outbox.record_match_result(k1.clone(), b"win").unwrap());
    assert!(!outbox.record_match_result(k1.clone(), b"win").unwrap());
    assert!(outbox.record_match_result(k1, b"loss").is_err());
    assert!(outbox.record_match_result(k2, b"win_v2").unwrap());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn thread_job_executor_single_vs_multi_worker_deterministic_results() {
    use rg_infra::jobs::ThreadJobExecutor;

    let run = |workers: usize| -> Vec<(u64, u64)> {
        let exec = ThreadJobExecutor::<u64>::new(workers);
        let owner = EntityId::new(1, 1);
        for id in 0..6u64 {
            let sleep_ms = if workers > 1 { (6 - id) * 3 } else { 0 };
            exec.submit(JobId(id), owner, 1, 10, move || {
                if sleep_ms > 0 {
                    std::thread::sleep(std::time::Duration::from_millis(sleep_ms));
                }
                id * 11 + 3
            })
            .unwrap();
        }
        let mut results = Vec::new();
        for _ in 0..6 {
            let res = exec.recv_result().unwrap();
            validate_job_result(&res, owner, 1, 10).unwrap();
            results.push((res.job_id.0, res.payload));
        }
        // Stale world_gen result rejected.
        exec.submit(JobId(99), owner, 0, 10, || 999).unwrap();
        let stale = exec.recv_result().unwrap();
        assert!(validate_job_result(&stale, owner, 1, 10).is_err());
        results.sort_unstable();
        results
    };

    assert_eq!(run(1), run(4));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn thread_executor_bounds_work_until_the_result_is_collected() {
    use rg_infra::{InfraError, jobs::ThreadJobExecutor};

    let executor = ThreadJobExecutor::with_capacity(1, 1);
    let owner = EntityId::new(1, 1);
    executor.submit(JobId(1), owner, 1, 1, || 10).unwrap();
    assert!(matches!(
        executor.submit(JobId(2), owner, 1, 1, || 20),
        Err(InfraError::QueueFull)
    ));
    assert_eq!(executor.recv_result().unwrap().payload, 10);
    executor.submit(JobId(2), owner, 1, 1, || 20).unwrap();
    assert_eq!(executor.recv_result().unwrap().payload, 20);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn fs_storage_backend_enforces_confinement_and_atomic_overwrite() {
    use rg_infra::vfs::{FsStorageBackend, MountPath};

    let dir = std::env::temp_dir().join(format!(
        "rg_infra_fs_test_{}_{}",
        std::process::id(),
        rg_infra::time::StdMonotonicClock::new().now_ns()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    let mut fs = FsStorageBackend::new(&dir, 4096).unwrap();

    let p = MountPath::new(MountKind::Saves, "slot_a.bin", 8).unwrap();
    fs.write(&p, b"v1").unwrap();
    assert_eq!(fs.read(&p).unwrap(), b"v1");
    fs.write(&p, b"version2").unwrap();
    assert_eq!(fs.read(&p).unwrap(), b"version2");
    assert!(MountPath::new(MountKind::Saves, "../escape.bin", 8).is_err());
    let big = MountPath::new(MountKind::Saves, "too_big.bin", 8).unwrap();
    assert!(fs.write(&big, &vec![0u8; 5000]).is_err());

    let _ = std::fs::remove_dir_all(&dir);
}
