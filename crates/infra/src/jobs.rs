//! Deterministic DAG job scheduler using Kahn's topological algorithm, priority/aging,
//! memory-budget gating, single-thread slicing, and generation-checked immutable results
//! (`docs/logic/08.1`, `12.3`).

use crate::InfraError;
use crate::memory::{BudgetReservation, MemoryBudget, MemoryPoolKind};
use rg_core::EntityId;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Arc, Condvar, Mutex, mpsc};
#[cfg(not(target_arch = "wasm32"))]
use std::thread::JoinHandle;

/// Stable job identifier.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JobId(pub u64);

/// Execution priority class (lower discriminant executes first).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum JobPriority {
    /// Save completion, recovery, mandatory collision/rules.
    Critical = 0,
    /// Active gameplay/sensing/nav/audio decoding.
    High = 1,
    /// Standard background cooking/loading.
    Normal = 2,
    /// Optional detail or speculative prefetch (aged over time to avoid starvation).
    Optional = 3,
}

/// Declaration of one bounded unit of work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobSpec {
    /// Unique job identifier.
    pub id: JobId,
    /// Scheduling priority class.
    pub priority: JobPriority,
    /// Absolute deadline tick (smaller runs first within same priority).
    pub deadline_tick: u64,
    /// Upstream jobs that must complete before this job starts.
    pub dependencies: Vec<JobId>,
    /// Memory pool reserved before starting.
    pub memory_pool: MemoryPoolKind,
    /// Peak bytes reserved while running.
    pub memory_bytes: u64,
    /// Owning entity or system scope.
    pub owner: EntityId,
    /// Scene/world generation captured at submission time.
    pub world_gen: u64,
    /// Input revision captured at submission time.
    pub input_revision: u64,
    /// Total bounded work slices (for single-thread browser execution).
    pub total_slices: u32,
}

/// Immutable result returned by a worker, tagged for boundary verification (`12.3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobResult<T> {
    /// Job that produced this result.
    pub job_id: JobId,
    /// Owner captured at submission.
    pub owner: EntityId,
    /// World generation captured at submission.
    pub world_gen: u64,
    /// Input revision captured at submission.
    pub input_revision: u64,
    /// Produced immutable payload.
    pub payload: T,
}

/// Verifies a worker result against current `(owner, world_gen, input_revision)` at integration boundary.
pub fn validate_job_result<T>(
    result: &JobResult<T>,
    expected_owner: EntityId,
    current_world_gen: u64,
    current_input_revision: u64,
) -> Result<(), InfraError> {
    if result.owner != expected_owner {
        return Err(InfraError::StaleGeneration("job owner mismatch"));
    }
    if result.world_gen != current_world_gen {
        return Err(InfraError::StaleGeneration("job world generation mismatch"));
    }
    if result.input_revision != current_input_revision {
        return Err(InfraError::StaleGeneration("job input revision mismatch"));
    }
    Ok(())
}

/// Lifecycle state of a scheduled job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobState {
    /// Waiting on dependencies, memory reservation, or scheduling turn.
    Pending,
    /// Executing on a worker or bounded single-thread slice runner.
    Running {
        /// Completed slice count out of `total_slices`.
        slices_done: u32,
    },
    /// Completed and released all reservations.
    Completed,
    /// Canceled directly or transitively due to dependency cancellation.
    Canceled,
}

struct JobEntry {
    spec: JobSpec,
    state: JobState,
    remaining_deps: usize,
    wait_ticks: u64,
    reservation: Option<BudgetReservation>,
}

/// Deterministic DAG job scheduler enforcing cycle rejection, memory gating, and aging (`12.3`).
pub struct JobScheduler {
    jobs: BTreeMap<JobId, JobEntry>,
    dependents: BTreeMap<JobId, Vec<JobId>>,
    aging_ticks_per_boost: u64,
}

impl Default for JobScheduler {
    fn default() -> Self {
        Self::new(60)
    }
}

impl JobScheduler {
    /// Creates a scheduler; optional/lower jobs gain effective deadline aging every `aging_ticks_per_boost`.
    pub fn new(aging_ticks_per_boost: u64) -> Self {
        Self {
            jobs: BTreeMap::new(),
            dependents: BTreeMap::new(),
            aging_ticks_per_boost: aging_ticks_per_boost.max(1),
        }
    }

    /// Validates a batch DAG using Kahn's topological algorithm and returns a deterministic order.
    pub fn validate_dag_kahn(specs: &[JobSpec]) -> Result<Vec<JobId>, InfraError> {
        let mut present: BTreeSet<JobId> = BTreeSet::new();
        for s in specs {
            if !present.insert(s.id) {
                return Err(InfraError::Invalid("duplicate job ID"));
            }
        }
        let mut indegree: BTreeMap<JobId, usize> = BTreeMap::new();
        let mut adj: BTreeMap<JobId, Vec<JobId>> = BTreeMap::new();
        for s in specs {
            let mut deps = s.dependencies.clone();
            deps.sort_unstable();
            deps.dedup();
            indegree.insert(s.id, deps.len());
            for d in deps {
                if !present.contains(&d) {
                    return Err(InfraError::Missing(format!(
                        "job {:?} depends on missing {:?}",
                        s.id, d
                    )));
                }
                adj.entry(d).or_default().push(s.id);
            }
        }
        let mut ready: BTreeSet<JobId> = indegree
            .iter()
            .filter_map(|(&id, &deg)| (deg == 0).then_some(id))
            .collect();
        let mut order = Vec::with_capacity(specs.len());
        while let Some(id) = ready.pop_first() {
            order.push(id);
            if let Some(children) = adj.get(&id) {
                for &child in children {
                    let deg = indegree.get_mut(&child).unwrap();
                    *deg -= 1;
                    if *deg == 0 {
                        ready.insert(child);
                    }
                }
            }
        }
        if order.len() != specs.len() {
            let cycle_ids: Vec<u64> = indegree
                .iter()
                .filter_map(|(&id, &deg)| (deg > 0).then_some(id.0))
                .collect();
            return Err(InfraError::Cycle(format!(
                "job dependency DAG contains a cycle involving {cycle_ids:?}"
            )));
        }
        Ok(order)
    }

    /// Submits a validated batch of jobs (rejecting cycles, canceled deps, or missing dependencies atomically).
    pub fn submit_batch(&mut self, specs: Vec<JobSpec>) -> Result<(), InfraError> {
        for s in &specs {
            if self.jobs.contains_key(&s.id) {
                return Err(InfraError::Invalid("job ID already submitted"));
            }
        }
        // Normalize dependencies once per spec to avoid triple cloning/sorting.
        let mut normalized_deps: Vec<Vec<JobId>> = Vec::with_capacity(specs.len());
        let id_set: BTreeSet<JobId> = specs.iter().map(|s| s.id).collect();
        let mut indegree: BTreeMap<JobId, usize> = BTreeMap::new();
        let mut batch_in: BTreeMap<JobId, usize> = BTreeMap::new();
        let mut local_adj: BTreeMap<JobId, Vec<JobId>> = BTreeMap::new();

        for s in &specs {
            let mut deps = s.dependencies.clone();
            deps.sort_unstable();
            deps.dedup();
            let mut rem = 0usize;
            let mut local_rem = 0usize;
            for &d in &deps {
                if id_set.contains(&d) {
                    rem += 1;
                    local_rem += 1;
                    local_adj.entry(d).or_default().push(s.id);
                } else if let Some(existing) = self.jobs.get(&d) {
                    match existing.state {
                        JobState::Completed => {}
                        JobState::Canceled => {
                            return Err(InfraError::Invalid(
                                "job depends on a previously canceled job",
                            ));
                        }
                        JobState::Pending | JobState::Running { .. } => {
                            rem += 1;
                        }
                    }
                } else {
                    return Err(InfraError::Missing(format!(
                        "job {:?} missing dependency {:?}",
                        s.id, d
                    )));
                }
            }
            indegree.insert(s.id, rem);
            batch_in.insert(s.id, local_rem);
            normalized_deps.push(deps);
        }

        // Kahn check restricted to the new batch edges.
        let mut q: VecDeque<JobId> = batch_in
            .iter()
            .filter_map(|(&id, &deg)| (deg == 0).then_some(id))
            .collect();
        let mut visited = 0usize;
        while let Some(id) = q.pop_front() {
            visited += 1;
            if let Some(children) = local_adj.get(&id) {
                for &child in children {
                    let deg = batch_in.get_mut(&child).unwrap();
                    *deg -= 1;
                    if *deg == 0 {
                        q.push_back(child);
                    }
                }
            }
        }
        if visited != specs.len() {
            return Err(InfraError::Cycle(
                "submitted job batch contains a cycle".into(),
            ));
        }

        for (mut spec, deps) in specs.into_iter().zip(normalized_deps) {
            let rem = *indegree.get(&spec.id).unwrap();
            for d in deps {
                if self
                    .jobs
                    .get(&d)
                    .is_none_or(|e| e.state != JobState::Completed)
                {
                    self.dependents.entry(d).or_default().push(spec.id);
                }
            }
            spec.total_slices = spec.total_slices.max(1);
            self.jobs.insert(
                spec.id,
                JobEntry {
                    spec,
                    state: JobState::Pending,
                    remaining_deps: rem,
                    wait_ticks: 0,
                    reservation: None,
                },
            );
        }
        Ok(())
    }

    /// Advances waiting age counters for all pending jobs by one tick.
    pub fn tick_aging(&mut self) {
        for entry in self.jobs.values_mut() {
            if entry.state == JobState::Pending && entry.remaining_deps == 0 {
                entry.wait_ticks = entry.wait_ticks.saturating_add(1);
            }
        }
    }

    /// Picks the next ready job ordered by `(priority, aged_deadline, job_id)` whose memory
    /// reservation succeeds, transitioning it to `Running`.
    pub fn start_next(&mut self, budget: &mut MemoryBudget) -> Option<JobId> {
        let mut candidates: Vec<(JobPriority, u64, JobId)> = self
            .jobs
            .values()
            .filter(|e| e.state == JobState::Pending && e.remaining_deps == 0)
            .map(|e| {
                let age_boost = e.wait_ticks / self.aging_ticks_per_boost;
                let aged_deadline = e.spec.deadline_tick.saturating_sub(age_boost);
                (e.spec.priority, aged_deadline, e.spec.id)
            })
            .collect();
        candidates.sort_unstable();

        for (_, _, id) in candidates {
            let entry = self.jobs.get_mut(&id).unwrap();
            match budget.reserve(
                entry.spec.memory_pool,
                entry.spec.memory_bytes,
                entry.spec.world_gen,
            ) {
                Ok(res) => {
                    entry.reservation = Some(res);
                    entry.state = JobState::Running { slices_done: 0 };
                    return Some(id);
                }
                Err(_) => continue, // Memory not available yet; try a smaller/eligible job.
            }
        }
        None
    }

    /// Executes up to `max_slices` of a running job (bounded single-thread browser path).
    /// Returns `true` when the job reached all slices and is ready to complete.
    pub fn run_slice(&mut self, id: JobId, max_slices: u32) -> bool {
        let Some(entry) = self.jobs.get_mut(&id) else {
            return false;
        };
        if let JobState::Running { slices_done } = &mut entry.state {
            *slices_done = slices_done
                .saturating_add(max_slices.max(1))
                .min(entry.spec.total_slices);
            return *slices_done >= entry.spec.total_slices;
        }
        false
    }

    /// Marks `id` complete, releases its memory reservation, and unlocks downstream dependents.
    /// Refuses to complete a `Pending` job that still has unsatisfied dependencies.
    pub fn complete(&mut self, id: JobId, budget: &mut MemoryBudget) -> bool {
        let Some(entry) = self.jobs.get_mut(&id) else {
            return false;
        };
        if matches!(entry.state, JobState::Completed | JobState::Canceled) {
            return false;
        }
        if entry.state == JobState::Pending && entry.remaining_deps > 0 {
            return false;
        }
        if let Some(res) = entry.reservation.take() {
            budget.release(res);
        }
        entry.state = JobState::Completed;
        if let Some(children) = self.dependents.remove(&id) {
            for child in children {
                if let Some(c) = self.jobs.get_mut(&child)
                    && c.state == JobState::Pending
                {
                    c.remaining_deps = c.remaining_deps.saturating_sub(1);
                }
            }
        }
        true
    }

    /// Cancels `id` and transitively cancels its downstream dependents so none deadlock with
    /// unsatisfied dependencies, freeing all held memory reservations immediately.
    pub fn cancel(&mut self, id: JobId, budget: &mut MemoryBudget) -> bool {
        let Some(root_state) = self.jobs.get(&id).map(|e| e.state) else {
            return false;
        };
        if matches!(root_state, JobState::Completed | JobState::Canceled) {
            return false;
        }
        let mut queue = VecDeque::from([id]);
        while let Some(cur) = queue.pop_front() {
            let Some(entry) = self.jobs.get_mut(&cur) else {
                continue;
            };
            if matches!(entry.state, JobState::Completed | JobState::Canceled) {
                continue;
            }
            if let Some(res) = entry.reservation.take() {
                budget.release(res);
            }
            entry.state = JobState::Canceled;
            if let Some(children) = self.dependents.remove(&cur) {
                for child in children {
                    queue.push_back(child);
                }
            }
        }
        true
    }

    /// Removes finished (`Completed` or `Canceled`) jobs with no live dependents to bound memory.
    pub fn reap_finished(&mut self) -> usize {
        let finished: Vec<JobId> = self
            .jobs
            .iter()
            .filter_map(|(&id, e)| {
                (matches!(e.state, JobState::Completed | JobState::Canceled)
                    && !self.dependents.contains_key(&id))
                .then_some(id)
            })
            .collect();
        for id in &finished {
            self.jobs.remove(id);
        }
        finished.len()
    }

    /// Returns the current lifecycle state of `id`, if known.
    pub fn state(&self, id: JobId) -> Option<JobState> {
        self.jobs.get(&id).map(|e| e.state)
    }

    /// Cancels all non-completed jobs belonging to `world_gen`, releasing all their reservations.
    pub fn cancel_generation(&mut self, world_gen: u64, budget: &mut MemoryBudget) -> usize {
        let ids: Vec<JobId> = self
            .jobs
            .iter()
            .filter_map(|(&id, e)| {
                (e.spec.world_gen == world_gen
                    && !matches!(e.state, JobState::Completed | JobState::Canceled))
                .then_some(id)
            })
            .collect();
        for &id in &ids {
            self.cancel(id, budget);
        }
        ids.len()
    }
}

/// Bounded worker-thread executor running captured closures and returning tagged immutable results.
#[cfg(not(target_arch = "wasm32"))]
pub struct ThreadJobExecutor<T: Send + 'static> {
    shared: Arc<(Mutex<WorkerQueue<T>>, Condvar)>,
    result_rx: mpsc::Receiver<Option<JobResult<T>>>,
    capacity: usize,
    workers: Vec<JoinHandle<()>>,
}

#[cfg(not(target_arch = "wasm32"))]
struct WorkerQueue<T> {
    tasks: VecDeque<WorkerTask<T>>,
    outstanding: usize,
    stop: bool,
}

#[cfg(not(target_arch = "wasm32"))]
struct WorkerTask<T> {
    job_id: JobId,
    owner: EntityId,
    world_gen: u64,
    input_revision: u64,
    work: Box<dyn FnOnce() -> T + Send + 'static>,
}

#[cfg(not(target_arch = "wasm32"))]
impl<T: Send + 'static> ThreadJobExecutor<T> {
    /// Spawns at least one worker with room for eight outstanding jobs per worker.
    pub fn new(worker_count: usize) -> Self {
        Self::with_capacity(worker_count, worker_count.max(1).saturating_mul(8))
    }

    /// Bounds queued, executing, and completed jobs together until results are collected.
    pub fn with_capacity(worker_count: usize, capacity: usize) -> Self {
        let count = worker_count.max(1);
        let shared = Arc::new((
            Mutex::new(WorkerQueue {
                tasks: VecDeque::new(),
                outstanding: 0,
                stop: false,
            }),
            Condvar::new(),
        ));
        let (result_tx, result_rx) = mpsc::channel();
        let mut workers = Vec::with_capacity(count);
        for _ in 0..count {
            let shared_w = Arc::clone(&shared);
            let tx = result_tx.clone();
            workers.push(std::thread::spawn(move || {
                loop {
                    let task = {
                        let (lock, cv) = &*shared_w;
                        let mut guard = match lock.lock() {
                            Ok(g) => g,
                            Err(e) => e.into_inner(),
                        };
                        while guard.tasks.is_empty() && !guard.stop {
                            guard = match cv.wait(guard) {
                                Ok(g) => g,
                                Err(e) => e.into_inner(),
                            };
                        }
                        if let Some(t) = guard.tasks.pop_front() {
                            t
                        } else if guard.stop {
                            break;
                        } else {
                            continue;
                        }
                    };
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(task.work))
                        .ok()
                        .map(|payload| JobResult {
                            job_id: task.job_id,
                            owner: task.owner,
                            world_gen: task.world_gen,
                            input_revision: task.input_revision,
                            payload,
                        });
                    let _ = tx.send(result);
                }
            }));
        }
        Self {
            shared,
            result_rx,
            capacity: capacity.max(1),
            workers,
        }
    }

    /// Enqueues a tagged closure, or returns [`InfraError::QueueFull`] when at capacity.
    pub fn submit<F>(
        &self,
        job_id: JobId,
        owner: EntityId,
        world_gen: u64,
        input_revision: u64,
        work: F,
    ) -> Result<(), InfraError>
    where
        F: FnOnce() -> T + Send + 'static,
    {
        let (lock, cv) = &*self.shared;
        let mut guard = match lock.lock() {
            Ok(g) => g,
            Err(e) => e.into_inner(),
        };
        if guard.outstanding >= self.capacity {
            return Err(InfraError::QueueFull);
        }
        guard.outstanding += 1;
        guard.tasks.push_back(WorkerTask {
            job_id,
            owner,
            world_gen,
            input_revision,
            work: Box::new(work),
        });
        cv.notify_one();
        Ok(())
    }

    fn collect(&self, result: Option<JobResult<T>>) -> Option<JobResult<T>> {
        let (lock, _) = &*self.shared;
        let mut guard = lock.lock().unwrap_or_else(|err| err.into_inner());
        guard.outstanding -= 1;
        result
    }

    /// Drains all currently completed results without blocking.
    pub fn poll_results(&self) -> Vec<JobResult<T>> {
        let mut out = Vec::new();
        while let Ok(item) = self.result_rx.try_recv() {
            out.extend(self.collect(item));
        }
        out
    }

    /// Waits for the next job. Returns `None` if it panicked or the result channel closed.
    pub fn recv_result(&self) -> Option<JobResult<T>> {
        self.result_rx
            .recv()
            .ok()
            .and_then(|result| self.collect(result))
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl<T: Send + 'static> Drop for ThreadJobExecutor<T> {
    fn drop(&mut self) {
        let (lock, cv) = &*self.shared;
        {
            let mut guard = match lock.lock() {
                Ok(g) => g,
                Err(e) => e.into_inner(),
            };
            guard.stop = true;
            cv.notify_all();
        }
        for handle in self.workers.drain(..) {
            let _ = handle.join();
        }
    }
}

/// Tracks active captured jobs and views per scene generation so scene data is freed only
/// when the reference count drops to zero (`docs/logic/12.3`).
#[derive(Debug, Default)]
pub struct GenerationBarrier {
    counts: BTreeMap<u64, usize>,
}

impl GenerationBarrier {
    /// Increments the active reader/job count for `generation`.
    pub fn acquire(&mut self, generation: u64) {
        *self.counts.entry(generation).or_insert(0) += 1;
    }

    /// Decrements the active reader/job count for `generation`.
    pub fn release(&mut self, generation: u64) {
        if let Some(count) = self.counts.get_mut(&generation) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                self.counts.remove(&generation);
            }
        }
    }

    /// Returns `true` iff `generation` has zero active captured jobs or views.
    pub fn can_free(&self, generation: u64) -> bool {
        !self.counts.contains_key(&generation)
    }
}

/// Staggers periodic AI/sensing work deterministically by `(agent_id mod period == tick mod period)` (`08.1`).
pub const fn is_staggered_due(agent_serial: u64, tick: u64, period: u64) -> bool {
    if period == 0 {
        return false;
    }
    (agent_serial % period) == (tick % period)
}

/// Complete trace span formatted for Chrome Trace Event JSON (`chrome://tracing`, Perfetto).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceEvent {
    /// Span or counter label.
    pub name: String,
    /// Category tag (e.g. `"sim"`, `"render"`, `"cook"`).
    pub category: String,
    /// Event phase (`'X'` complete span, `'C'` counter, `'B'` begin, `'E'` end).
    pub phase: char,
    /// Start timestamp in microseconds.
    pub ts_us: u64,
    /// Duration in microseconds (for `'X'` spans).
    pub dur_us: u64,
    /// Logical worker/thread ID.
    pub tid: u32,
}

/// Bounded ring-buffer profiler exporting Chrome Trace Event JSON.
#[derive(Debug, Clone)]
pub struct TraceProfiler {
    events: VecDeque<TraceEvent>,
    max_events: usize,
}

impl TraceProfiler {
    /// Creates a bounded profiler storing up to `max_events` entries.
    pub fn new(max_events: usize) -> Self {
        Self {
            events: VecDeque::new(),
            max_events: max_events.max(1),
        }
    }

    /// Records a complete duration span (`'X'`).
    pub fn record_span(
        &mut self,
        name: impl Into<String>,
        category: impl Into<String>,
        ts_us: u64,
        dur_us: u64,
        tid: u32,
    ) {
        if self.events.len() == self.max_events {
            self.events.pop_front();
        }
        self.events.push_back(TraceEvent {
            name: name.into(),
            category: category.into(),
            phase: 'X',
            ts_us,
            dur_us,
            tid,
        });
    }

    /// Returns recorded events in insertion order.
    pub fn events(&self) -> &VecDeque<TraceEvent> {
        &self.events
    }

    /// Serializes recorded events into Chrome Trace Event JSON array format.
    pub fn to_chrome_trace_json(&self) -> String {
        let mut out = String::from("{\"traceEvents\":[");
        for (idx, ev) in self.events.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            let name = ev.name.replace('\\', "\\\\").replace('"', "\\\"");
            let cat = ev.category.replace('\\', "\\\\").replace('"', "\\\"");
            out.push_str(&format!(
                "{{\"name\":\"{name}\",\"cat\":\"{cat}\",\"ph\":\"{}\",\"ts\":{},\"dur\":{},\"pid\":1,\"tid\":{}}}",
                ev.phase, ev.ts_us, ev.dur_us, ev.tid
            ));
        }
        out.push_str("]}");
        out
    }
}

/// Safe `std::thread` parallel job executor with per-worker deques and work stealing
/// (zero `unsafe` code; suitable for parallel culling, decompression, and asset cooking).
pub struct ThreadPoolExecutor {
    workers: Vec<std::thread::JoinHandle<()>>,
    shared: std::sync::Arc<PoolShared>,
}

type JobFn = Box<dyn FnOnce() + Send + 'static>;

struct PoolShared {
    queues: Vec<std::sync::Mutex<VecDeque<JobFn>>>,
    notify: std::sync::Condvar,
    shutdown: std::sync::atomic::AtomicBool,
    next_queue: std::sync::atomic::AtomicUsize,
}

impl ThreadPoolExecutor {
    /// Spawns `worker_count` threads (clamped to `>= 1`).
    pub fn new(worker_count: usize) -> Self {
        let count = worker_count.max(1);
        let queues = (0..count)
            .map(|_| std::sync::Mutex::new(VecDeque::new()))
            .collect();
        let shared = std::sync::Arc::new(PoolShared {
            queues,
            notify: std::sync::Condvar::new(),
            shutdown: std::sync::atomic::AtomicBool::new(false),
            next_queue: std::sync::atomic::AtomicUsize::new(0),
        });
        let mut workers = Vec::with_capacity(count);
        for worker_id in 0..count {
            let shared_clone = std::sync::Arc::clone(&shared);
            workers.push(std::thread::spawn(move || {
                loop {
                    // 1. Try local queue first (LIFO for cache warmth).
                    let local = shared_clone.queues[worker_id]
                        .lock()
                        .ok()
                        .and_then(|mut q| q.pop_back());
                    if let Some(task) = local {
                        task();
                        continue;
                    }
                    // 2. Steal oldest task (FIFO) from another worker queue.
                    let mut stolen = None;
                    for offset in 1..shared_clone.queues.len() {
                        let victim = (worker_id + offset) % shared_clone.queues.len();
                        if let Ok(mut q) = shared_clone.queues[victim].lock()
                            && let Some(task) = q.pop_front()
                        {
                            stolen = Some(task);
                            break;
                        }
                    }
                    if let Some(task) = stolen {
                        task();
                        continue;
                    }
                    // 3. Park until new work arrives or shutdown is requested.
                    if shared_clone
                        .shutdown
                        .load(std::sync::atomic::Ordering::Acquire)
                    {
                        break;
                    }
                    if let Ok(guard) = shared_clone.queues[worker_id].lock()
                        && guard.is_empty()
                        && !shared_clone
                            .shutdown
                            .load(std::sync::atomic::Ordering::Acquire)
                    {
                        let _ = shared_clone
                            .notify
                            .wait_timeout(guard, std::time::Duration::from_millis(2));
                    }
                }
            }));
        }
        Self { workers, shared }
    }

    /// Submits a task round-robin across worker queues.
    pub fn spawn(&self, task: impl FnOnce() + Send + 'static) {
        let idx = self
            .shared
            .next_queue
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            % self.shared.queues.len();
        if let Ok(mut q) = self.shared.queues[idx].lock() {
            q.push_back(Box::new(task));
        }
        self.shared.notify.notify_one();
    }

    /// Returns the number of worker threads.
    pub fn worker_count(&self) -> usize {
        self.workers.len()
    }
}

impl Drop for ThreadPoolExecutor {
    fn drop(&mut self) {
        self.shared
            .shutdown
            .store(true, std::sync::atomic::Ordering::Release);
        self.shared.notify.notify_all();
        for handle in self.workers.drain(..) {
            let _ = handle.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(id: u64, prio: JobPriority, deadline: u64, deps: Vec<u64>, bytes: u64) -> JobSpec {
        JobSpec {
            id: JobId(id),
            priority: prio,
            deadline_tick: deadline,
            dependencies: deps.into_iter().map(JobId).collect(),
            memory_pool: MemoryPoolKind::StreamingDecoded,
            memory_bytes: bytes,
            owner: EntityId::new(1, id),
            world_gen: 1,
            input_revision: 1,
            total_slices: 2,
        }
    }

    #[test]
    fn kahn_rejects_cycles_and_scheduler_respects_memory_and_cancel() {
        let cyclic = vec![
            spec(1, JobPriority::Normal, 10, vec![2], 10),
            spec(2, JobPriority::Normal, 10, vec![1], 10),
        ];
        assert!(matches!(
            JobScheduler::validate_dag_kahn(&cyclic),
            Err(InfraError::Cycle(_))
        ));

        let mut budget = MemoryBudget::new(100, 0);
        let mut sched = JobScheduler::new(1);
        sched
            .submit_batch(vec![
                spec(1, JobPriority::High, 5, vec![], 80),
                spec(2, JobPriority::Normal, 10, vec![1], 40),
                spec(3, JobPriority::Optional, 100, vec![], 30),
            ])
            .unwrap();
        assert_eq!(sched.start_next(&mut budget), Some(JobId(1)));
        // Only 20 bytes left, so job 3 waits.
        assert_eq!(sched.start_next(&mut budget), None);
        assert!(!sched.run_slice(JobId(1), 1));
        assert!(sched.run_slice(JobId(1), 1));
        assert!(sched.complete(JobId(1), &mut budget));
        assert_eq!(budget.outstanding_handles(), 0);
        // Job 2 is now unlocked and outranks optional job 3.
        assert_eq!(sched.start_next(&mut budget), Some(JobId(2)));
        sched.cancel_generation(1, &mut budget);
        assert_eq!(budget.outstanding_handles(), 0);
    }

    #[test]
    fn stale_worker_result_is_rejected_at_boundary() {
        let owner = EntityId::new(1, 7);
        let res = JobResult {
            job_id: JobId(9),
            owner,
            world_gen: 2,
            input_revision: 4,
            payload: 123u32,
        };
        assert!(validate_job_result(&res, owner, 2, 4).is_ok());
        assert!(validate_job_result(&res, owner, 3, 4).is_err());
        assert!(validate_job_result(&res, owner, 2, 5).is_err());
    }
}
