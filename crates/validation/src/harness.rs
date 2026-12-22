//! Comparable-run recorder, owner-digest comparison, first-diverged-tick finder,
//! and client-report privacy scrubber (`docs/logic/18.1`).

use crate::ValidationError;
use rg_core::{EngineVersions, SystemId};
use rg_infra::logging::StructuredLogger;
use std::collections::{BTreeMap, BTreeSet};

/// Frozen metadata header capturing everything required to reproduce a run (`18.1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunMetadata {
    /// Build identifier.
    pub build_id: String,
    /// Target platform label.
    pub target: String,
    /// Driver/backend description.
    pub driver: String,
    /// Pinned engine/schema/protocol versions.
    pub versions: EngineVersions,
    /// Content manifest version.
    pub manifest_version: u64,
    /// Enabled module names.
    pub modules: Vec<String>,
    /// Scenario name.
    pub scenario: String,
    /// Random seed.
    pub seed: u64,
}

/// Per-tick snapshot of discrete owner digests and continuous tolerance metrics (`18.1`).
#[derive(Debug, Clone, PartialEq)]
pub struct TickDigestRecord {
    /// Simulation tick index.
    pub tick: u64,
    /// Per-owner deterministic digest.
    pub owner_digests: BTreeMap<SystemId, u64>,
    /// Combined world digest.
    pub world_digest: u64,
    /// Continuous measurement sample (e.g., player Z meters).
    pub continuous_sample: f32,
}

/// Complete comparable run trace (`18.1`).
#[derive(Debug, Clone, PartialEq)]
pub struct ComparableRun {
    /// Frozen run metadata.
    pub meta: RunMetadata,
    /// Ordered tick digests.
    pub ticks: Vec<TickDigestRecord>,
    /// Scrubbed textual notes.
    pub notes: Vec<String>,
}

impl ComparableRun {
    /// Scrubs private facts and sensitive tokens before emitting a client-facing report (`18.1`).
    pub fn scrubbed_notes(&self) -> Vec<String> {
        self.notes
            .iter()
            .map(|n| StructuredLogger::redact_sensitive(n))
            .collect()
    }
}

/// First divergence discovered between two comparable runs (`18.1`).
#[derive(Debug, Clone, PartialEq)]
pub struct RunDivergence {
    /// First mismatched tick.
    pub tick: u64,
    /// Differing owner subsystems (empty if only continuous error exceeded tolerance).
    pub mismatched_owners: Vec<SystemId>,
    /// Absolute continuous error at this tick.
    pub continuous_error: f32,
}

/// Checks whether two runs share identical deterministic simulation inputs (`seed`, `scenario`,
/// manifest, engine versions and enabled modules) before tick-by-tick comparison (`docs/logic/18.1`).
pub fn metadata_compatible(a: &RunMetadata, b: &RunMetadata) -> bool {
    a.seed == b.seed
        && a.scenario == b.scenario
        && a.manifest_version == b.manifest_version
        && a.versions == b.versions
        && a.modules.iter().collect::<BTreeSet<_>>() == b.modules.iter().collect()
}

/// Compares two runs (e.g. headless vs 30/60/120 fps), reporting discrete owner mismatches
/// first and checking continuous error against `continuous_tol` (`docs/logic/18.1`).
/// Returns an error when the recorded simulation inputs are incompatible.
pub fn compare_runs(
    reference: &ComparableRun,
    candidate: &ComparableRun,
    continuous_tol: f32,
) -> Result<Option<RunDivergence>, ValidationError> {
    if !metadata_compatible(&reference.meta, &candidate.meta) {
        return Err(ValidationError::Failed("incompatible replay metadata".into()));
    }
    let min_len = reference.ticks.len().min(candidate.ticks.len());
    for i in 0..min_len {
        let a = &reference.ticks[i];
        let b = &candidate.ticks[i];
        if a.tick != b.tick {
            return Ok(Some(RunDivergence {
                tick: a.tick,
                mismatched_owners: vec![],
                continuous_error: f32::INFINITY,
            }));
        }
        let mut mismatched = Vec::new();
        for (&sys, &da) in &a.owner_digests {
            if b.owner_digests.get(&sys) != Some(&da) {
                mismatched.push(sys);
            }
        }
        for &sys in b.owner_digests.keys() {
            if !a.owner_digests.contains_key(&sys) {
                mismatched.push(sys);
            }
        }
        let err = (a.continuous_sample - b.continuous_sample).abs();
        if !mismatched.is_empty() || a.world_digest != b.world_digest || !err.is_finite() || err > continuous_tol {
            return Ok(Some(RunDivergence {
                tick: a.tick,
                mismatched_owners: mismatched,
                continuous_error: err,
            }));
        }
    }
    if reference.ticks.len() != candidate.ticks.len() {
        let tick = reference
            .ticks
            .get(min_len)
            .or_else(|| candidate.ticks.get(min_len))
            .map_or(0, |r| r.tick);
        return Ok(Some(RunDivergence {
            tick,
            mismatched_owners: vec![],
            continuous_error: f32::INFINITY,
        }));
    }
    Ok(None)
}
