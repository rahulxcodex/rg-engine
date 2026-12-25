//! Core platform infrastructure services for RG Engine.
//!
//! Implements the platform-neutral contracts from `docs/logic/12-infrastructure.md`,
//! `docs/systems/12-infrastructure.md`, and cross-cutting invariants from `00-world`,
//! `06-scenes`, `09-multiplayer`, `13-story`, and `14–18`:
//! - [`platform`]: Target capabilities, fallbacks, launch profile DAG resolution,
//!   startup unwind guard, window surface state, and lifecycle controller.
//! - [`time`]: Drift-free integer fixed-step clock, server deadlines, rational cadence,
//!   RTT/slew clock sync estimator, tick phases/durations, and isolated RNG streams.
//! - [`memory`]: Pool budgets with peak overlap accounting, device presets, leak tracking,
//!   and fence-gated rotating frame scratch arenas.
//! - [`jobs`]: Kahn DAG scheduler with priority/aging, memory gating, single-thread slicing,
//!   generation-checked immutable results, and staggered scheduling.
//! - [`vfs`]: Separated mounts, path traversal guard, quota-checked storage backend,
//!   exclusive co-op write lease, atomic generation-swap slot store, and idempotent outbox.
//! - [`events`]: Scoped snapshot-frozen event bus, coalescing queue, critical reserved queue,
//!   retry deduplicator, deferred barrier, and generational slot registry.
//! - [`math`]: Canonical TRS transforms, checked reparenting, cell-offset quantization,
//!   fixed-point damage batch math, and tolerance checks.
//! - [`logging`]: Structured rate-limited redacted logger, nearest-rank percentiles,
//!   and quality-degradation budget evaluator.
//! - [`hash`]: Pure-Rust FIPS-180-4 SHA-256 and IEEE CRC-32 integrity primitives.

#![forbid(unsafe_code)]

pub mod events;
pub mod hash;
pub mod jobs;
pub mod logging;
pub mod math;
pub mod memory;
pub mod platform;
pub mod time;
pub mod vfs;

/// Errors returned by RG Engine core infrastructure services.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InfraError {
    /// Invalid or non-finite input value.
    #[error("invalid input: {0}")]
    Invalid(&'static str),
    /// Missing required dependency or resource.
    #[error("missing dependency: {0}")]
    Missing(String),
    /// Dependency cycle detected during topological resolution.
    #[error("dependency cycle: {0}")]
    Cycle(String),
    /// Required capability is unavailable on the target platform.
    #[error("missing capability '{capability}' on {target}: {remedy}")]
    MissingCapability {
        /// Capability identifier.
        capability: String,
        /// Target platform label.
        target: String,
        /// Suggested remedy or fallback requirement.
        remedy: String,
    },
    /// Memory or storage budget exhausted.
    #[error(
        "budget exhausted in pool '{pool}': requested {requested} bytes, available {available} bytes"
    )]
    BudgetExhausted {
        /// Pool or mount name.
        pool: String,
        /// Requested bytes.
        requested: u64,
        /// Currently available bytes.
        available: u64,
    },
    /// Filesystem path violated mount confinement or archive bounds.
    #[error("path violation: {0}")]
    PathViolation(String),
    /// Write attempted against a read-only mount.
    #[error("mount '{0}' is read-only")]
    ReadOnlyMount(&'static str),
    /// Data failed integrity or checksum verification.
    #[error("integrity failure: {0}")]
    Integrity(String),
    /// Stale write lease or unexpected storage generation.
    #[error(
        "write lease conflict: expected ({expected_token}, {expected_gen}), got ({got_token}, {got_gen})"
    )]
    LeaseConflict {
        /// Expected lease owner token.
        expected_token: u64,
        /// Expected slot generation.
        expected_gen: u64,
        /// Provided lease owner token.
        got_token: u64,
        /// Provided slot generation.
        got_gen: u64,
    },
    /// Storage backend fault or I/O failure.
    #[error("storage error: {0}")]
    Storage(String),
    /// Critical queue has no reserved capacity remaining.
    #[error("critical queue capacity exhausted")]
    QueueFull,
    /// Stale generational handle or superseded revision.
    #[error("stale generation or revision: {0}")]
    StaleGeneration(&'static str),
    /// Singular or unsupported matrix/transform decomposition.
    #[error("singular or unsupported transform: {0}")]
    SingularTransform(&'static str),
}
