//! Integration validation harness, comparable-run recorder, nearest-rank budget checker,
//! Gate A–G readiness tracker, and rollout/rollback drill verifier (`docs/logic/18-validation.md`).

#![forbid(unsafe_code)]

pub mod gates;
pub mod harness;

/// Errors returned by validation checks or rollback drills.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    /// Budget exceeded or invalid validation threshold.
    #[error("validation failure: {0}")]
    Failed(String),
    /// Rollout/rollback state machine violation.
    #[error("rollout error: {0}")]
    Rollout(&'static str),
}
