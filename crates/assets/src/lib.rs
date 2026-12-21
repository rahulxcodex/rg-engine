//! Asset import, incremental cooking, content-addressed packing, streaming residency,
//! and versioned content upgrades for RG Engine.
//!
//! Implements `docs/logic/10-assets.md` and `docs/systems/10-assets.md` directly on
//! `rg-core` and `rg-infra` with zero GPU or platform-specific dependencies:
//! - [`id`]: Stable asset IDs surviving rename, revision classification (`Gameplay` vs `Cosmetic`),
//!   four independent compatibility versions, and platform variant tags.
//! - [`graph`]: Reachable dependency closure, hard-cycle chain diagnostics, soft-link rules,
//!   reverse dependency index, server presentation stripping, and incremental build keys.
//! - [`importers`]: GLB/glTF geometry conversion, tangent basis, seam-preserving LOD decimation,
//!   KTX2 header validation, linear mip chains, normal renormalization, cutout coverage, WAV decoding,
//!   sinc resampling, rig/clip validation, grapheme-safe font checks, material/WGSL checks,
//!   and nav/Watchdog catalog checks.
//! - [`pack`]: Content-addressed `RGPK` pack writer/reader with deduplication, RLE compression,
//!   expansion bounds, release manifest, and signature verification hook.
//! - [`loader`]: Coalesced runtime `AssetManager`, cancelable claimant refs, pool overlap
//!   serialization, corrupt-cache retry, uniform Watchdog preloading, fences, and LRU eviction.
//! - [`upgrade`]: 4-version compatibility checks, staged upgrades, partial-staging resume/discard,
//!   rollback pinning, browser session isolation, offline chapter readiness, and save isolation.

#![forbid(unsafe_code)]

pub mod graph;
pub mod id;
pub mod importers;
pub mod loader;
pub mod pack;
pub mod upgrade;

/// Errors returned by asset discovery, cooking, packing, streaming, and upgrades.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AssetError {
    /// Invalid source data, header, or parameters.
    #[error("invalid asset data: {0}")]
    Invalid(String),
    /// Required asset or dependency is missing.
    #[error("missing asset or dependency: {0}")]
    Missing(String),
    /// Hard dependency cycle detected.
    #[error("hard dependency cycle: {0}")]
    Cycle(String),
    /// Asset failed integrity, hash, or signature verification.
    #[error("verification failed: {0}")]
    Verification(String),
    /// Incompatible version between runtime, schema, protocol, or manifest.
    #[error("version incompatibility: {0}")]
    IncompatibleVersion(String),
    /// Memory or storage budget exhausted.
    #[error("budget exhausted: {0}")]
    Budget(String),
    /// Infrastructure error bubbled from `rg-infra`.
    #[error(transparent)]
    Infra(#[from] rg_infra::InfraError),
}
