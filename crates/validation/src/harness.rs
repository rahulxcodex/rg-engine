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
    /// Sorted unique differing owner subsystems (empty if only world/continuous differed).
    pub mismatched_owners: Vec<SystemId>,
    /// Absolute continuous error at this tick.
    pub continuous_error: f32,
}

/// Detailed digest mismatch for one subsystem owner (`18.1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnerDigestDiff {
    /// Subsystem owner that diverged.
    pub owner: SystemId,
    /// Digest from reference run (`None` if missing in reference).
    pub reference: Option<u64>,
    /// Digest from candidate run (`None` if missing in candidate).
    pub candidate: Option<u64>,
}

/// Extended diagnostic result returned by [`compare_runs_detailed`].
#[derive(Debug, Clone, PartialEq)]
pub struct DetailedDivergence {
    /// Base divergence summary.
    pub base: RunDivergence,
    /// Whether `RunMetadata` fields incompatible across runs differed.
    pub metadata_mismatch: bool,
    /// Whether `world_digest` disagreed.
    pub world_digest_mismatch: bool,
    /// Per-owner digest mismatches in sorted `SystemId` order.
    pub owner_diffs: Vec<OwnerDigestDiff>,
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
/// Rejects `NaN` or negative `continuous_tol` as an immediate divergence.
pub fn compare_runs(
    reference: &ComparableRun,
    candidate: &ComparableRun,
    continuous_tol: f32,
) -> Result<Option<RunDivergence>, ValidationError> {
    if !metadata_compatible(&reference.meta, &candidate.meta) {
        return Err(ValidationError::Failed(
            "incompatible replay metadata".into(),
        ));
    }
    Ok(compare_runs_detailed(reference, candidate, continuous_tol).map(|d| d.base))
}

/// Detailed comparable-run check validating metadata compatibility (`seed`, `manifest_version`,
/// `scenario`, `versions`, `modules`), owner digests, world digest, and continuous tolerance.
pub fn compare_runs_detailed(
    reference: &ComparableRun,
    candidate: &ComparableRun,
    continuous_tol: f32,
) -> Option<DetailedDivergence> {
    if !metadata_compatible(&reference.meta, &candidate.meta) {
        return Some(DetailedDivergence {
            base: RunDivergence {
                tick: 0,
                mismatched_owners: vec![],
                continuous_error: f32::INFINITY,
            },
            metadata_mismatch: true,
            world_digest_mismatch: false,
            owner_diffs: vec![],
        });
    }
    if !continuous_tol.is_finite()
        || continuous_tol < 0.0
        || (reference.ticks.is_empty() && candidate.ticks.is_empty())
    {
        return Some(DetailedDivergence {
            base: RunDivergence {
                tick: 0,
                mismatched_owners: vec![],
                continuous_error: f32::INFINITY,
            },
            metadata_mismatch: false,
            world_digest_mismatch: false,
            owner_diffs: vec![],
        });
    }

    let min_len = reference.ticks.len().min(candidate.ticks.len());
    for i in 0..min_len {
        let a = &reference.ticks[i];
        let b = &candidate.ticks[i];
        if a.tick != b.tick || (i > 0 && a.tick <= reference.ticks[i - 1].tick) {
            return Some(DetailedDivergence {
                base: RunDivergence {
                    tick: a.tick.min(b.tick),
                    mismatched_owners: vec![],
                    continuous_error: f32::INFINITY,
                },
                metadata_mismatch: false,
                world_digest_mismatch: true,
                owner_diffs: vec![],
            });
        }
        let mut owner_diffs = Vec::new();
        for (&sys, &da) in &a.owner_digests {
            let db = b.owner_digests.get(&sys).copied();
            if db != Some(da) {
                owner_diffs.push(OwnerDigestDiff {
                    owner: sys,
                    reference: Some(da),
                    candidate: db,
                });
            }
        }
        for (&sys, &db) in &b.owner_digests {
            if !a.owner_digests.contains_key(&sys) {
                owner_diffs.push(OwnerDigestDiff {
                    owner: sys,
                    reference: None,
                    candidate: Some(db),
                });
            }
        }
        owner_diffs.sort_by_key(|d| d.owner);
        let mismatched: Vec<SystemId> = owner_diffs.iter().map(|d| d.owner).collect();
        let err = (a.continuous_sample - b.continuous_sample).abs();
        let world_mismatch = a.world_digest != b.world_digest;
        if !mismatched.is_empty() || world_mismatch || !err.is_finite() || err > continuous_tol {
            return Some(DetailedDivergence {
                base: RunDivergence {
                    tick: a.tick,
                    mismatched_owners: mismatched,
                    continuous_error: err,
                },
                metadata_mismatch: false,
                world_digest_mismatch: world_mismatch,
                owner_diffs,
            });
        }
    }
    if reference.ticks.len() != candidate.ticks.len() {
        let tick = reference
            .ticks
            .get(min_len)
            .or_else(|| candidate.ticks.get(min_len))
            .map_or(0, |r| r.tick);
        return Some(DetailedDivergence {
            base: RunDivergence {
                tick,
                mismatched_owners: vec![],
                continuous_error: f32::INFINITY,
            },
            metadata_mismatch: false,
            world_digest_mismatch: true,
            owner_diffs: vec![],
        });
    }
    None
}

/// Network impairment trial point (`docs/logic/18.1`: 20/80/150 ms RTT, loss, jitter, reordering).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NetworkImpairmentProfile {
    /// Round-trip time in milliseconds.
    pub rtt_ms: u32,
    /// Packet drop probability in `[0.0, 1.0]`.
    pub loss_rate: f32,
    /// Jitter standard deviation/bound in milliseconds.
    pub jitter_ms: u32,
    /// Whether packets may be reordered.
    pub reorder: bool,
    /// Whether packets may be duplicated.
    pub duplicate: bool,
}

/// Returns the standard 6-point clean/impaired RTT matrix from `docs/logic/18.1`.
pub fn standard_impairment_matrix() -> [NetworkImpairmentProfile; 6] {
    [
        NetworkImpairmentProfile {
            rtt_ms: 20,
            loss_rate: 0.0,
            jitter_ms: 0,
            reorder: false,
            duplicate: false,
        },
        NetworkImpairmentProfile {
            rtt_ms: 20,
            loss_rate: 0.02,
            jitter_ms: 20,
            reorder: true,
            duplicate: true,
        },
        NetworkImpairmentProfile {
            rtt_ms: 80,
            loss_rate: 0.0,
            jitter_ms: 0,
            reorder: false,
            duplicate: false,
        },
        NetworkImpairmentProfile {
            rtt_ms: 80,
            loss_rate: 0.02,
            jitter_ms: 20,
            reorder: true,
            duplicate: true,
        },
        NetworkImpairmentProfile {
            rtt_ms: 150,
            loss_rate: 0.0,
            jitter_ms: 0,
            reorder: false,
            duplicate: false,
        },
        NetworkImpairmentProfile {
            rtt_ms: 150,
            loss_rate: 0.02,
            jitter_ms: 20,
            reorder: true,
            duplicate: true,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(seed: u64) -> RunMetadata {
        RunMetadata {
            build_id: "b1".into(),
            target: "linux".into(),
            driver: "headless".into(),
            versions: EngineVersions::default(),
            manifest_version: 1,
            modules: vec!["core".into()],
            scenario: "door".into(),
            seed,
        }
    }

    #[test]
    fn compare_runs_rejects_nan_tol_and_metadata_mismatch_and_sorts_owners() {
        let mut r1 = ComparableRun {
            meta: meta(42),
            ticks: vec![TickDigestRecord {
                tick: 1,
                owner_digests: BTreeMap::from([(SystemId::Physics, 1), (SystemId::Audio, 2)]),
                world_digest: 10,
                continuous_sample: 0.0,
            }],
            notes: vec!["user@example.com api_key=XYZ".into()],
        };
        let mut malformed = r1.clone();
        malformed.ticks.push(malformed.ticks[0].clone());
        assert!(compare_runs(&malformed, &malformed, 0.0).unwrap().is_some());
        malformed.ticks.clear();
        assert!(compare_runs(&malformed, &malformed, 0.0).unwrap().is_some());
        let mut r2 = r1.clone();
        r2.meta.seed = 99;
        assert!(
            compare_runs_detailed(&r1, &r2, 0.01)
                .unwrap()
                .metadata_mismatch
        );

        r2.meta.seed = 42;
        assert!(compare_runs(&r1, &r2, f32::NAN).unwrap().is_some());
        assert!(compare_runs(&r1, &r2, -1.0).unwrap().is_some());

        r2.ticks[0].owner_digests.insert(SystemId::Physics, 999);
        r2.ticks[0].owner_digests.insert(SystemId::Input, 7);
        let div = compare_runs_detailed(&r1, &r2, 0.01).unwrap();
        let mut sorted = div.base.mismatched_owners.clone();
        sorted.sort();
        assert_eq!(div.base.mismatched_owners, sorted);
        assert_eq!(div.owner_diffs.len(), 2);

        r1.notes.push("private_pos=(1.0, 2.0, 3.0)".into());
        let scrubbed = r1.scrubbed_notes();
        assert!(!scrubbed[0].contains("user@example.com"));
        assert!(!scrubbed[0].contains("XYZ"));
        assert!(!scrubbed[1].contains("2.0"));
        assert_eq!(standard_impairment_matrix().len(), 6);
    }
}
