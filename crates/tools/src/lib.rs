//! Creator tools, unified versioned project model, transactions, crash-safe autosave journal,
//! multi-editor dispatch, static validators, isolated preview, profiler, and export pipeline
//! for RG Engine.
//!
//! Implements `docs/logic/11-tools.md`, `docs/systems/11-tools.md`, and cross-cutting
//! authoring validators from `06-scenes`, `07-scripting`, `08-ai`, `13-story`, `14-equipment`,
//! `15-effects`, `16-modes`, and `17-watchdog`:
//! - [`project`]: Unified versioned project document, prefab override upgrades, checked
//!   reparenting, deterministic binary serialization, and 3-way field merge.
//! - [`gesture`]: Density/safe-area/rotation ray conversion, navigation-vs-manipulation capture,
//!   BVH picking, gizmo axis/plane dragging without drift, and deterministic grid snapping.
//! - [`transaction`]: Undo/redo transaction stack and crash-safe `RGJN` autosave journal.
//! - [`editors`]: Multi-editor dispatch (`Level`, `SceneInspector`, `Material`, `Shader`,
//!   `Animation`, `Terrain`, `Particles`, `Ui`, `GameplayStory`, `AiNav`), reverse-dep
//!   invalidation, and stale bake-job rejection.
//! - [`validators`]: 5-pass script validator (with Tarjan SCC), story reachability/flag explorer,
//!   equipment catalog (24+1+100), mode/role lineup checks (225 pairs), Watchdog layout validator
//!   (Edmonds-Karp max-flow = 2, 10% asymmetry, 8,100 matrix), and nav-grid baker.
//! - [`preview`]: Isolated play preview with validated apply-back, redacted debug trace buffer,
//!   baseline-vs-edited profiler correlation, and headless scenario runner.
//! - [`export`]: Credential-free portable project archive and full multi-target build pipeline.

#![forbid(unsafe_code)]

pub mod editors;
pub mod export;
pub mod gesture;
pub mod preview;
pub mod project;
pub mod transaction;
pub mod validators;

/// Errors returned by RG Engine creator tools and build pipelines.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ToolError {
    /// Invalid editor parameter, document schema, or operation.
    #[error("invalid tool operation: {0}")]
    Invalid(String),
    /// Referenced project object or setting does not exist.
    #[error("missing project item: {0}")]
    Missing(String),
    /// Base revision mismatch during transaction, redo, or apply-back.
    #[error("revision conflict: expected {expected}, got {actual}")]
    RevisionConflict {
        /// Expected project revision.
        expected: u64,
        /// Actual project revision.
        actual: u64,
    },
    /// Export or packaging blocked by validation errors.
    #[error("export blocked by {0} validation error(s)")]
    ValidationBlocked(usize),
    /// Credential or secret detected inside an archive export.
    #[error("credential leak blocked: {0}")]
    CredentialBlocked(String),
    /// Infrastructure error bubbled from `rg-infra`.
    #[error(transparent)]
    Infra(#[from] rg_infra::InfraError),
    /// Asset pipeline error bubbled from `rg-assets`.
    #[error(transparent)]
    Asset(#[from] rg_assets::AssetError),
}
