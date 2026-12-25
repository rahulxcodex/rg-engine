//! Batch effect resolution, protection order, attributes/statuses, six reference role
//! abilities, shared obscuration volumes, and roster reservation (`docs/logic/15-effects.md`).

#![forbid(unsafe_code)]

pub mod abilities;
pub mod batch;
pub mod status;

/// Errors returned by effects, status stacking, abilities, and role reservations.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EffectsError {
    /// Invalid proposal, negative damage, or invalid role config.
    #[error("invalid effect input: {0}")]
    Invalid(&'static str),
    /// Role already taken or roster locked.
    #[error("role reservation rejected: {0}")]
    RoleRejected(&'static str),
    /// Ability precondition or stock transfer failed.
    #[error("ability rejected: {0}")]
    AbilityRejected(&'static str),
}
