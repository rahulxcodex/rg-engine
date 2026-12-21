//! Watchdog hidden-objective mode: 6v6 fixtures (`Courtyard`, `SplitLevel`, `Loop`),
//! 25 s private vote/lock, 150 s active search/defend, 30-tick / 18 m team-mark streak,
//! unified 14-surface disclosure filter, and paired secrecy verification (`docs/logic/17-watchdog.md`).

#![forbid(unsafe_code)]

pub mod fixtures;
pub mod knowledge;
pub mod round;

/// Errors returned by Watchdog setup, lock, knowledge, and round resolution.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WatchdogError {
    /// Invalid layout or missing valid socket fallback.
    #[error("invalid Watchdog setup: {0}")]
    Invalid(&'static str),
    /// Secrecy invariant violated during paired check.
    #[error("secrecy violation: {0}")]
    SecrecyViolation(String),
}
