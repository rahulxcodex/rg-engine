//! Campaigns, branching objectives, dialogue/sequences, co-op majority voting, atomic
//! checkpoints, schema migrations, and pause-independent control channels (`docs/logic/13-story.md`).

#![forbid(unsafe_code)]

pub mod campaign;
pub mod checkpoint;
pub mod coop;

/// Errors returned by campaign progression, voting, checkpointing, and migrations.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StoryError {
    /// Invalid mission, choice, or checkpoint data.
    #[error("invalid story data: {0}")]
    Invalid(&'static str),
    /// Required migration mapping missing for renamed node, item, or grant.
    #[error("missing migration mapping for '{0}'")]
    MissingMigration(String),
    /// Exclusive write lease rejected or storage failure.
    #[error(transparent)]
    Infra(#[from] rg_infra::InfraError),
}
