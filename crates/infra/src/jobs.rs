//! Deterministic DAG job scheduler using Kahn's topological algorithm, priority/aging,
//! memory-budget gating, single-thread slicing, and generation-checked immutable results
//! (`docs/logic/08.1`, `12.3`).

use crate::InfraError;
use crate::memory::{BudgetReservation, MemoryBudget, MemoryPoolKind};
use rg_core::EntityId;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JobState {
    Pending,
    Running { slices_done: u32 },
    Completed,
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
                    return Err(InfraError::Missing(format!("job {:?} depends on missing {:?}", s.id, d)));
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
            return Err(InfraError::Cycle("job dependency DAG contains a cycle".into()));
        }
        Ok(order)
    }

    /// Submits a validated batch of jobs (rejecting cycles or missing dependencies atomically).
    pub fn submit_batch(&mut self, specs: Vec<JobSpec>) -> Result<(), InfraError> {
        for s in &specs {
            if self.jobs.contains_key(&s.id) {
                return Err(InfraError::Invalid("job ID already submitted"));
            }
        }
        // Check combined DAG including existing active jobs (completed deps satisfy immediately).
        let mut id_set: BTreeSet<JobId> = specs.iter().map(|s| s.id).collect();
        let mut indegree: BTreeMap<JobId, usize> = BTreeMap::new();
        let mut local_adj: BTreeMap<JobId, Vec<JobId>> = BTreeMap::new();

        for s in &specs {
            let mut deps = s.dependencies.clone();
            deps.sort_unstable();
            deps.dedup();
            let mut rem = 0usize;
            for d in deps {
                if id_set.contains(&d) {
                    rem += 1;
                    local_adj.entry(d).or_default().push(s.id);
                } else if let Some(existing) = self.jobs.get(&d) {
                    if existing.state != JobState::Completed {
                        rem += 1;
                    }
                } else {
                    return Err(InfraError::Missing(format!("job {:?} missing dependency {:?}", s.id, d)));
                }
            }
            indegree.insert(s.id, rem);
        }

        // Kahn check restricted to the new batch edges.
        let mut batch_in: BTreeMap<JobId, usize> = specs
            .iter()
            .map(|s| {
                let mut deps = s.dependencies.clone();
                deps.sort_unstable();
                deps.dedup();
                let count = deps.into_iter().filter(|d| id_set.contains(d)).count();
                (s.id, count)
            })
            .collect();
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
            return Err(InfraError::Cycle("submitted job batch contains a cycle".into()));
        }
        id_set.clear();

        for s in specs {
            let mut deps = s.dependencies.clone();
            deps.sort_unstable();
            deps.dedup();
            let rem = *indegree.get(&s.id).unwrap();
            for d in deps {
                if self.jobs.get(&d).is_none_or(|e| e.state != JobState::Completed) {
                    self.dependents.entry(d).or_default().push(s.id);
                }
            }
            let mut spec = s;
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
            match budget.reserve(entry.spec.memory_pool, entry.spec.memory_bytes, entry.spec.world_gen) {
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
            *slices_done = slices_done.saturating_add(max_slices.max(1)).min(entry.spec.total_slices);
            return *slices_done >= entry.spec.total_slices;
        }
        false
    }

    /// Marks `id` complete, releases its memory reservation, and unlocks downstream dependents.
    pub fn complete(&mut self, id: JobId, budget: &mut MemoryBudget) -> bool {
        let Some(entry) = self.jobs.get_mut(&id) else {
            return false;
        };
        if matches!(entry.state, JobState::Completed | JobState::Canceled) {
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

    /// Cancels `id` and frees any held memory reservation immediately.
    pub fn cancel(&mut self, id: JobId, budget: &mut MemoryBudget) -> bool {
        let Some(entry) = self.jobs.get_mut(&id) else {
            return false;
        };
        if entry.state == JobState::Completed || entry.state == JobState::Canceled {
            return false;
        }
        if let Some(res) = entry.reservation.take() {
            budget.release(res);
        }
        entry.state = JobState::Canceled;
        true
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
        let cyclic = vec![spec(1, JobPriority::Normal, 10, vec![2], 10), spec(2, JobPriority::Normal, 10, vec![1], 10)];
        assert!(matches!(JobScheduler::validate_dag_kahn(&cyclic), Err(InfraError::Cycle(_))));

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
