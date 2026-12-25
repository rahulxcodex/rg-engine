//! Authoritative sessions, intact-party matchmaking, chunked baselines, pre-filtered
//! replication with tombstones, bandwidth budgeting, prediction/reconciliation, and
//! 150 ms hitscan lag compensation for RG Engine (`docs/logic/09-multiplayer.md`).

#![forbid(unsafe_code)]

pub mod prediction;
pub mod replication;
pub mod session;

/// Errors returned by matchmaking, admission, replication, and prediction services.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NetError {
    /// Invalid packet, ticket, or configuration.
    #[error("invalid network input: {0}")]
    Invalid(&'static str),
    /// Admission rejected due to compatibility, expiry, or hash mismatch.
    #[error("admission rejected: {0}")]
    AdmissionRejected(String),
    /// Bandwidth or message-size budget exceeded.
    #[error("bandwidth or message budget exceeded")]
    BudgetExceeded,
    /// Out-of-order or stale connection generation / sequence.
    #[error("stale connection or sequence: {0}")]
    Stale(&'static str),
    /// Missing baseline requires full reliable resend.
    #[error("baseline missing or superseded")]
    BaselineRequired,
    /// Infrastructure error bubbled from `rg-infra`.
    #[error(transparent)]
    Infra(#[from] rg_infra::InfraError),
}
