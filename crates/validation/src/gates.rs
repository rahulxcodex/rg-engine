//! Profile budget compliance (`18.2`), honest Gate A–G tracking (`18.3`), and canary
//! rollout / rollback drill controller (`18.4`).

use crate::ValidationError;
use rg_infra::logging::{nearest_rank_percentile, nearest_rank_percentiles};
use rg_infra::memory::DeviceProfileBudgets;
use std::collections::BTreeMap;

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

/// Evaluates frame duration samples against `profile` using exact single-pass nearest-rank percentiles (`18.2`).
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
    let pcts = nearest_rank_percentiles(samples_ms, &[0.95, 0.99])
        .ok_or_else(|| ValidationError::Failed("empty frame sample list".into()))?;
    let p95 = pcts[0];
    let p99 = pcts[1];
    Ok(BudgetCheckResult {
        profile: profile.name,
        p95_ms: p95,
        p99_ms: p99,
        passed: p95 <= target_ms && p99 <= target_ms * 1.5,
    })
}

/// Comprehensive hardware profile budget measurement (`docs/logic/18.2`).
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileBudgetSample {
    /// Active frame duration samples (ms).
    pub frame_ms: Vec<f64>,
    /// Overlapping CPU frame time p95 (ms; target `<= 6.0` at 60 fps).
    pub cpu_p95_ms: f64,
    /// Overlapping GPU frame time p95 (ms; target `<= 13.0` at 60 fps).
    pub gpu_p95_ms: f64,
    /// Peak tracked engine working set (bytes).
    pub working_set_bytes: u64,
    /// Peak resident GPU texture pool (bytes).
    pub texture_pool_bytes: u64,
    /// Audio buffer underrun count observed during capture.
    pub audio_underruns: u64,
    /// Optional compressed web entry bundle size (bytes; target `<= 8 MiB`).
    pub web_entry_bytes: Option<u64>,
    /// Optional total first playable room size (bytes; target `<= 25 MiB`).
    pub first_room_bytes: Option<u64>,
}

/// Evaluates all `18.2` memory, overlap, bundle, and frame-time budgets together.
pub fn evaluate_profile_budget(
    profile: DeviceProfileBudgets,
    sample: &ProfileBudgetSample,
) -> Result<(BudgetCheckResult, Vec<&'static str>), ValidationError> {
    if [sample.cpu_p95_ms, sample.gpu_p95_ms]
        .iter()
        .any(|ms| !ms.is_finite() || *ms < 0.0)
    {
        return Err(ValidationError::Failed("invalid CPU or GPU timing".into()));
    }
    let frame = evaluate_frame_budget(profile, &sample.frame_ms)?;
    let mut failures = Vec::new();
    if !frame.passed {
        failures.push("frame_time_percentiles");
    }
    if sample.working_set_bytes > profile.working_set_bytes {
        failures.push("working_set_bytes");
    }
    if sample.texture_pool_bytes > profile.texture_pool_bytes {
        failures.push("texture_pool_bytes");
    }
    if profile.target_fps >= 60 {
        if sample.cpu_p95_ms > 6.0 {
            failures.push("cpu_overlap_budget");
        }
        if sample.gpu_p95_ms > 13.0 {
            failures.push("gpu_overlap_budget");
        }
    }
    if sample.audio_underruns > 0 {
        failures.push("audio_underruns");
    }
    if let Some(entry) = sample.web_entry_bytes
        && entry > 8 * 1024 * 1024
    {
        failures.push("web_entry_size");
    }
    if let Some(room) = sample.first_room_bytes
        && room > 25 * 1024 * 1024
    {
        failures.push("first_room_size");
    }
    Ok((frame, failures))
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

/// Tracks archived verification evidence per gate (`docs/logic/18.3`), distinguishing
/// `Passed`, `Failed`, and `Unrun` checks.
#[derive(Debug, Default, Clone)]
pub struct GateEvidenceMatrix {
    entries: BTreeMap<(DeliveryGate, String), CheckStatus>,
}

impl GateEvidenceMatrix {
    /// Records the status of one named check under `gate`.
    pub fn record(&mut self, gate: DeliveryGate, check: impl Into<String>, status: CheckStatus) {
        self.entries.insert((gate, check.into()), status);
    }

    /// Summarizes `(passed, failed, unrun)` counts for `gate`.
    pub fn gate_summary(&self, gate: DeliveryGate) -> (usize, usize, usize) {
        let mut passed = 0usize;
        let mut failed = 0usize;
        let mut unrun = 0usize;
        for (&(g, _), &st) in &self.entries {
            if g == gate {
                match st {
                    CheckStatus::Passed => passed += 1,
                    CheckStatus::Failed => failed += 1,
                    CheckStatus::Unrun => unrun += 1,
                }
            }
        }
        (passed, failed, unrun)
    }

    /// Returns `true` only when `gate` has at least one recorded check and every check passed.
    pub fn gate_cleared(&self, gate: DeliveryGate) -> bool {
        let (p, f, u) = self.gate_summary(gate);
        p > 0 && f == 0 && u == 0
    }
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

/// Statistical two-proportion z-test evaluator for canary failure-rate regression (`18.4`).
pub fn evaluate_canary_stats(
    base_failures: u64,
    base_total: u64,
    canary_failures: u64,
    canary_total: u64,
    min_samples_per_cohort: u64,
    secrecy_or_integrity_defect: bool,
    z_threshold: f64,
) -> RolloutDecision {
    if secrecy_or_integrity_defect {
        return RolloutDecision::StopAndRollback;
    }
    if !z_threshold.is_finite()
        || z_threshold <= 0.0
        || base_total.min(canary_total) < min_samples_per_cohort.max(1)
    {
        return RolloutDecision::PauseInconclusive;
    }
    if base_failures > base_total || canary_failures > canary_total {
        return RolloutDecision::StopAndRollback;
    }
    let p1 = base_failures as f64 / base_total as f64;
    let p2 = canary_failures as f64 / canary_total as f64;
    let pooled =
        (base_failures as f64 + canary_failures as f64) / (base_total as f64 + canary_total as f64);
    let se =
        (pooled * (1.0 - pooled) * (1.0 / base_total as f64 + 1.0 / canary_total as f64)).sqrt();
    let regression = if se <= 1e-12 {
        p2 > p1
    } else {
        (p2 - p1) / se > z_threshold
    };
    decide_rollout(CanaryMetrics {
        secrecy_or_integrity_defect,
        sufficient_sample_size: true,
        regression_detected: regression,
    })
}

/// Regional capacity and payload egress estimator (`docs/logic/18.4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapacityPlan {
    /// Required live match hosts including spare headroom.
    pub total_hosts: u64,
    /// Estimated server downstream payload egress per hour (bytes).
    pub payload_bytes_per_hour: u64,
}

/// Computes host count (`ceil(matches / per_host) + spare`) and downstream payload egress
/// (`8 seats × 25 KiB/s ≈ 703 MiB/match-hour` baseline in `docs/logic/18.4`).
pub fn plan_regional_capacity(
    occupied_sessions: u64,
    seats_per_match: u64,
    matches_per_host: u64,
    spare_hosts: u64,
    down_bytes_per_sec_per_seat: u64,
) -> Option<CapacityPlan> {
    if seats_per_match == 0 || matches_per_host == 0 {
        return None;
    }
    let active_matches = occupied_sessions.div_ceil(seats_per_match);
    let required_hosts = active_matches.div_ceil(matches_per_host);
    let payload_bytes_per_hour = occupied_sessions
        .checked_mul(down_bytes_per_sec_per_seat)?
        .checked_mul(3_600)?;
    Some(CapacityPlan {
        total_hosts: required_hosts.checked_add(spare_hosts)?,
        payload_bytes_per_hour,
    })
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
    pub fn record(
        &mut self,
        gate: DeliveryGate,
        id: impl Into<String>,
        status: CheckStatus,
        evidence: impl Into<String>,
    ) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_measurements_cannot_approve_release() {
        for (total, threshold) in [(0, 1.96), (100, f64::NAN), (100, f64::INFINITY), (100, 0.0)] {
            assert_eq!(
                evaluate_canary_stats(0, total, 0, total, 0, false, threshold),
                RolloutDecision::PauseInconclusive
            );
        }
        assert_eq!(
            evaluate_canary_stats(0, u64::MAX, u64::MAX, u64::MAX, 1, false, 1.96),
            RolloutDecision::StopAndRollback
        );
        let mut sample = ProfileBudgetSample {
            frame_ms: vec![16.0; 100],
            cpu_p95_ms: 6.0,
            gpu_p95_ms: 13.0,
            working_set_bytes: 1,
            texture_pool_bytes: 1,
            audio_underruns: 0,
            web_entry_bytes: Some(1),
            first_room_bytes: Some(1),
        };
        let profile = DeviceProfileBudgets::DESKTOP_WEB;
        assert!(
            evaluate_profile_budget(profile, &sample)
                .unwrap()
                .1
                .is_empty()
        );
        for bad in [f64::NAN, -1.0, f64::INFINITY] {
            sample.cpu_p95_ms = bad;
            assert!(evaluate_profile_budget(profile, &sample).is_err());
            sample.cpu_p95_ms = 1.0;
            sample.gpu_p95_ms = bad;
            assert!(evaluate_profile_budget(profile, &sample).is_err());
            sample.gpu_p95_ms = 1.0;
        }
    }

    #[test]
    fn statistical_canary_capacity_and_evidence_matrix() {
        assert_eq!(
            evaluate_canary_stats(5, 1000, 5, 1000, 500, false, 1.96),
            RolloutDecision::Expand
        );
        assert_eq!(
            evaluate_canary_stats(5, 1000, 40, 1000, 500, false, 1.96),
            RolloutDecision::StopAndRollback
        );
        assert_eq!(
            evaluate_canary_stats(0, 100, 0, 100, 500, false, 1.96),
            RolloutDecision::PauseInconclusive
        );
        assert_eq!(
            evaluate_canary_stats(0, 1000, 0, 1000, 500, true, 1.96),
            RolloutDecision::StopAndRollback
        );
        let plan = plan_regional_capacity(8, 8, 4, 2, 25 * 1024).unwrap();
        assert_eq!(plan.total_hosts, 3);
        assert_eq!(plan.payload_bytes_per_hour, 8 * 25 * 1024 * 3600);

        let mut matrix = GateEvidenceMatrix::default();
        matrix.record(
            DeliveryGate::BFoundation,
            "door_replay",
            CheckStatus::Passed,
        );
        assert!(matrix.gate_cleared(DeliveryGate::BFoundation));
        matrix.record(DeliveryGate::EQuality, "phone_thermal", CheckStatus::Unrun);
        assert!(!matrix.gate_cleared(DeliveryGate::EQuality));
    }
}
