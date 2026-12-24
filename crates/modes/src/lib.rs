//! Replaceable match phase graphs, spawn selection, Deathmatch, Relay Rack, and
//! leak-free round reset for RG Engine (`docs/logic/16-modes.md`).

#![forbid(unsafe_code)]

pub mod modes;
pub mod spawn;
pub mod survival;

/// Errors returned by mode graph validation, scoring, or phase transitions.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ModeError {
    /// Undefined tie rule, cyclic instantaneous phases, or invalid mode definition.
    #[error("invalid mode definition: {0}")]
    Invalid(&'static str),
    /// No safe spawn point currently available (caller should retry or fall back).
    #[error("no safe spawn point available")]
    NoSafeSpawn,
}
