//! Profile budget compliance (`18.2`), honest Gate A–G tracking (`18.3`), and canary
//! rollout / rollback drill controller (`18.4`).

use crate::ValidationError;
use rg_infra::logging::nearest_rank_percentile;
use rg_infra::memory::DeviceProfileBudgets;

/// Result of checking frame-duration and host simulation budgets (`docs/logic/18.2`).
#[derive(Debug, Clone, PartialEq)]
pub struct BudgetCheckResult {
    /// Profile checked.
    pub profile: &'static str,
    /// Measured p95 frame time (ms).
    pub p95_ms: f64,
    /// Measured p99 frame time (ms).
    pub p99_ms: f64,
    /// Whether `p95 <= target` and `p99 <= 1.5 * target`.
    pub passed: bool,
}

/// Evaluates frame duration samples against `profile` using exact nearest-rank percentiles (`18.2`).
pub fn evaluate_frame_budget(
    profile: DeviceProfileBudgets,
    samples_ms: &[f64],
) -> Result<BudgetCheckResult, ValidationError> {
    if profile.target_fps == 0 || samples_ms.iter().any(|v| !v.is_finite() || *v < 0.0) {
        return Err(ValidationError::Failed(
            "invalid frame budget or sample".into(),
        ));
    }
    let target_ms = 1000.0 / f64::from(profile.target_fps);
    let p95 = nearest_rank_percentile(samples_ms, 0.95)
        .ok_or_else(|| ValidationError::Failed("empty frame sample list".into()))?;
    let p99 = nearest_rank_percentile(samples_ms, 0.99).unwrap_or(p95);
    Ok(BudgetCheckResult {
        profile: profile.name,
        p95_ms: p95,
        p99_ms: p99,
        passed: p95 <= target_ms && p99 <= target_ms * 1.5,
    })
}

/// Checks Linux host simulation p99 against the `8.0 ms` budget (`18.2`).
pub fn evaluate_host_sim_budget(sim_tick_ms: &[f64]) -> Result<(f64, bool), ValidationError> {
    if sim_tick_ms.iter().any(|v| !v.is_finite() || *v < 0.0) {
        return Err(ValidationError::Failed(
            "invalid simulation duration sample".into(),
        ));
    }
    let p99 = nearest_rank_percentile(sim_tick_ms, 0.99)
        .ok_or_else(|| ValidationError::Failed("empty simulation sample list".into()))?;
    Ok((p99, p99 < 8.0))
}

/// Honest status of a delivery gate criterion (`docs/logic/18.3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    /// Verified by an executed check.
    Passed,
    /// Executed and failed.
    Failed,
    /// Not yet executed in this environment (e.g. physical phone thermal test).
    Unrun,
}

/// Delivery gate identifier (`docs/logic/18.3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DeliveryGate {
    /// A · Platform.
    APlatform,
    /// B · Foundation.
    BFoundation,
    /// C · First loops.
    CFirstLoops,
    /// D · Authoring.
    DAuthoring,
    /// E · Quality.
    EQuality,
    /// F · Resilience.
    FResilience,
    /// G · Pilot.
    GPilot,
}

/// Canary rollout telemetry snapshot (`docs/logic/18.4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanaryMetrics {
    /// Any secrecy, integrity, or save-loss defect triggers IMMEDIATE stop!
    pub secrecy_or_integrity_defect: bool,
    /// Whether sample size meets minimum confidence threshold.
    pub sufficient_sample_size: bool,
    /// Crash/join failure regression detected relative to baseline cohort.
    pub regression_detected: bool,
}

/// Rollout decision returned by [`decide_rollout`] (`docs/logic/18.4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RolloutDecision {
    /// Continue/expand rollout.
    Expand,
    /// Pause expansion awaiting conclusive data.
    PauseInconclusive,
    /// Stop immediately and roll back to previous compatible manifest & host pool.
    StopAndRollback,
}

/// Evaluates canary rollout telemetry per `docs/logic/18.4`.
pub const fn decide_rollout(m: CanaryMetrics) -> RolloutDecision {
    if m.secrecy_or_integrity_defect || m.regression_detected {
        RolloutDecision::StopAndRollback
    } else if !m.sufficient_sample_size {
        RolloutDecision::PauseInconclusive
    } else {
        RolloutDecision::Expand
    }
}

/// Rollback drill state machine enforcing `18.4` sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RollbackDrill {
    /// Currently admitted manifest version.
    pub active_manifest: u64,
    /// Previous known-good manifest version.
    pub previous_manifest: u64,
    /// Whether new admissions are stopped.
    pub admissions_halted: bool,
    /// Active pinned sessions still draining.
    pub pinned_sessions: usize,
    /// Verification flags before resuming rollout.
    pub verified_fresh_join: bool,
    /// Old save compatibility verified.
    pub verified_old_save: bool,
    /// Previous project revision verified.
    pub verified_prev_project: bool,
}

impl RollbackDrill {
    /// Executes rollback transition once initiated; refuses resuming rollout until all 3
    /// verification steps pass (`18.4`).
    pub fn execute_rollback(&mut self) -> Result<(), ValidationError> {
        if !self.admissions_halted || self.active_manifest != self.previous_manifest {
            self.verified_fresh_join = false;
            self.verified_old_save = false;
            self.verified_prev_project = false;
        }
        self.admissions_halted = true;
        self.active_manifest = self.previous_manifest;
        Ok(())
    }

    /// Resumes new admissions only when drained and fresh join / old save / previous project pass.
    pub fn try_resume_rollout(&mut self) -> Result<(), ValidationError> {
        if !self.admissions_halted || self.active_manifest != self.previous_manifest {
            return Err(ValidationError::Rollout("rollback has not been activated"));
        }
        if self.pinned_sessions > 0 {
            return Err(ValidationError::Rollout(
                "old pinned sessions still draining",
            ));
        }
        if !(self.verified_fresh_join && self.verified_old_save && self.verified_prev_project) {
            return Err(ValidationError::Rollout(
                "rollback verification checks incomplete",
            ));
        }
        self.admissions_halted = false;
        Ok(())
    }
}

/// Honest evidence record for one delivery gate criterion (`docs/logic/18.3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateCheck {
    /// Owning delivery gate (A–G).
    pub gate: DeliveryGate,
    /// Short identifier for the check.
    pub id: String,
    /// Measured execution status (`Passed`, `Failed`, or `Unrun`).
    pub status: CheckStatus,
    /// Human-readable evidence summary or blocker reason.
    pub evidence: String,
}

/// Tracks delivery gates A–G, distinguishing `Passed`, `Failed`, and `Unrun` checks (`logic/18.3`).
#[derive(Debug, Default, Clone)]
pub struct GateRegistry {
    checks: Vec<GateCheck>,
}

impl GateRegistry {
    /// Records a gate check result.
    pub fn record(&mut self, gate: DeliveryGate, id: impl Into<String>, status: CheckStatus, evidence: impl Into<String>) {
        self.checks.push(GateCheck {
            gate,
            id: id.into(),
            status,
            evidence: evidence.into(),
        });
    }

    /// Computes the overall gate status: `Failed` if any check failed, `Unrun` if none recorded or
    /// any remain unrun, and `Passed` only when all recorded checks passed.
    pub fn gate_status(&self, gate: DeliveryGate) -> CheckStatus {
        let relevant: Vec<_> = self.checks.iter().filter(|c| c.gate == gate).collect();
        if relevant.is_empty() {
            return CheckStatus::Unrun;
        }
        if relevant.iter().any(|c| c.status == CheckStatus::Failed) {
            return CheckStatus::Failed;
        }
        if relevant.iter().any(|c| c.status == CheckStatus::Unrun) {
            return CheckStatus::Unrun;
        }
        CheckStatus::Passed
    }

    /// Returns all recorded checks.
    pub fn checks(&self) -> &[GateCheck] {
        &self.checks
    }
}

/// Estimates server payload egress in bytes per match-hour (`docs/logic/18.4`).
///
/// Eight clients at `25 KiB/s` down each produce `8 * 25 * 1024 * 3600 = 737_280_000` bytes
/// (~703.125 MiB) per match-hour before transport overhead.
pub const fn estimate_match_hour_egress_bytes(clients: u64, bytes_per_sec_per_client: u64) -> u64 {
    clients
        .saturating_mul(bytes_per_sec_per_client)
        .saturating_mul(3600)
}
