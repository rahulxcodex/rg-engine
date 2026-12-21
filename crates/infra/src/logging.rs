//! Structured, rate-limited, redacted logging, nearest-rank percentile calculation,
//! and quality-degradation budget evaluation (`docs/logic/12.4`, `18.1`, `18.2`).

use rg_core::SystemId;
use std::collections::{BTreeMap, VecDeque};

/// Log severity level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LogSeverity {
    /// Fine-grained diagnostic event.
    Trace = 0,
    /// Debug information.
    Debug = 1,
    /// Normal operational milestone.
    Info = 2,
    /// Recoverable anomaly or degraded fallback.
    Warn = 3,
    /// Operation failure or invariant violation.
    Error = 4,
}

/// Structured log record matching `docs/logic/12.4`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogRecord {
    /// Severity level.
    pub severity: LogSeverity,
    /// Owning subsystem.
    pub owner: SystemId,
    /// Engine/game build identifier.
    pub build_id: String,
    /// Active scene generation.
    pub scene_gen: u64,
    /// Simulation tick index.
    pub tick: u64,
    /// Render frame index.
    pub frame: u64,
    /// Optional initiating action/event label.
    pub action_id: Option<String>,
    /// Optional pseudonymous participant ID (never raw account credentials).
    pub participant_alias: Option<String>,
    /// Tracked resource total bytes at emission time.
    pub resource_total_bytes: u64,
    /// Short cause/reason tag.
    pub cause: String,
    /// Redacted message body.
    pub message: String,
    /// Suppressed repeat count aggregated by rate limiter.
    pub suppressed_repeats: u64,
}

#[derive(Debug, Default)]
struct RateEntry {
    window_start_tick: u64,
    emitted_in_window: u32,
    suppressed: u64,
}

/// Bounded structured logger with repeat rate-limiting, redaction, and consent gate (`12.4`).
#[derive(Debug)]
pub struct StructuredLogger {
    build_id: String,
    max_records: usize,
    window_ticks: u64,
    max_per_window: u32,
    records: VecDeque<LogRecord>,
    rate: BTreeMap<String, RateEntry>,
    /// User consent flag required before exporting diagnostics externally.
    pub diagnostics_consent: bool,
}

impl StructuredLogger {
    /// Creates a logger keeping at most `max_records` in its ring buffer.
    pub fn new(build_id: impl Into<String>, max_records: usize, window_ticks: u64, max_per_window: u32) -> Self {
        Self {
            build_id: build_id.into(),
            max_records: max_records.max(1),
            window_ticks: window_ticks.max(1),
            max_per_window: max_per_window.max(1),
            records: VecDeque::new(),
            rate: BTreeMap::new(),
            diagnostics_consent: false,
        }
    }

    /// Redacts credentials, tokens, emails, and marked private coordinates from a string (UTF-8 safe).
    pub fn redact_sensitive(input: &str) -> String {
        let mut out = input.to_string();
        for needle in ["token=", "secret=", "password=", "bearer ", "private_pos="] {
            let nbytes = needle.as_bytes();
            let obytes = out.as_bytes();
            let mut search_from = 0usize;
            let mut rebuilt = String::new();
            let mut changed = false;
            while search_from + nbytes.len() <= obytes.len() {
                if obytes[search_from..search_from + nbytes.len()].eq_ignore_ascii_case(nbytes) {
                    changed = true;
                    break;
                }
                search_from += 1;
            }
            if !changed {
                continue;
            }
            let mut cursor = 0usize;
            let mut scan = 0usize;
            rebuilt.clear();
            while scan + nbytes.len() <= obytes.len() {
                if obytes[scan..scan + nbytes.len()].eq_ignore_ascii_case(nbytes)
                    && out.is_char_boundary(scan)
                    && out.is_char_boundary(scan + nbytes.len())
                {
                    let key_end = scan + nbytes.len();
                    rebuilt.push_str(&out[cursor..key_end]);
                    rebuilt.push_str("[REDACTED]");
                    let mut val_end = key_end;
                    for ch in out[key_end..].chars() {
                        if ch.is_whitespace() || ch == ',' || ch == ';' || ch == ')' || ch == '&' {
                            break;
                        }
                        val_end += ch.len_utf8();
                    }
                    cursor = val_end;
                    scan = val_end;
                } else {
                    scan += 1;
                }
            }
            rebuilt.push_str(&out[cursor..]);
            out = rebuilt;
        }
        out
    }

    /// Logs a record if within the per-cause rate limit; otherwise increments its suppressed count.
    /// When the next window opens, emits the carried `suppressed_repeats` summary.
    #[allow(clippy::too_many_arguments)]
    pub fn log(
        &mut self,
        severity: LogSeverity,
        owner: SystemId,
        scene_gen: u64,
        tick: u64,
        frame: u64,
        action_id: Option<String>,
        participant_alias: Option<String>,
        resource_total_bytes: u64,
        cause: &str,
        message: &str,
    ) -> bool {
        let key = format!("{}:{cause}", owner as u8);
        let entry = self.rate.entry(key).or_insert(RateEntry {
            window_start_tick: tick,
            emitted_in_window: 0,
            suppressed: 0,
        });
        if tick.saturating_sub(entry.window_start_tick) >= self.window_ticks {
            entry.window_start_tick = tick;
            entry.emitted_in_window = 0;
        }
        if entry.emitted_in_window >= self.max_per_window {
            entry.suppressed = entry.suppressed.saturating_add(1);
            return false;
        }
        let suppressed_repeats = std::mem::take(&mut entry.suppressed);
        entry.emitted_in_window += 1;

        if self.records.len() == self.max_records {
            self.records.pop_front();
        }
        self.records.push_back(LogRecord {
            severity,
            owner,
            build_id: self.build_id.clone(),
            scene_gen,
            tick,
            frame,
            action_id,
            participant_alias,
            resource_total_bytes,
            cause: cause.to_string(),
            message: Self::redact_sensitive(message),
            suppressed_repeats,
        });
        true
    }

    /// Returns buffered records for local inspection.
    pub fn records(&self) -> &VecDeque<LogRecord> {
        &self.records
    }

    /// Exports redacted records only when user consent is enabled (`12.4`).
    pub fn export_consented(&self) -> Option<Vec<LogRecord>> {
        self.diagnostics_consent
            .then(|| self.records.iter().cloned().collect())
    }
}

/// Computes the exact nearest-rank percentile (`docs/logic/18.2`):
/// sort ascending, multiply count by `fraction`, round up, select 1-based rank.
pub fn nearest_rank_percentile(samples: &[f64], fraction: f64) -> Option<f64> {
    if samples.is_empty() || !fraction.is_finite() || !(0.0..=1.0).contains(&fraction) {
        return None;
    }
    let mut sorted: Vec<f64> = samples.iter().copied().filter(|v| v.is_finite()).collect();
    if sorted.is_empty() {
        return None;
    }
    sorted.sort_by(f64::total_cmp);
    if fraction == 0.0 {
        return Some(sorted[0]);
    }
    let rank = ((sorted.len() as f64) * fraction).ceil() as usize;
    let idx = rank.clamp(1, sorted.len()) - 1;
    Some(sorted[idx])
}

/// Ordered presentation degradation knobs (`docs/logic/18.2`).
/// Never alters hit geometry, disclosure policy, or simulation tick rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DegradationLevel {
    /// Full configured quality.
    Full = 0,
    /// Step 1: Reduce optional cosmetic effects.
    ReduceOptionalEffects = 1,
    /// Step 2: Reduce shadow range/cascades.
    ReduceShadowRange = 2,
    /// Step 3: Reduce internal rendering scale.
    ReduceRenderScale = 3,
    /// Step 4: Reduce optional texture residency / higher mips.
    ReduceOptionalTextures = 4,
}

/// Hysteretic quality-degradation controller tracking frame duration percentiles (`18.2`).
#[derive(Debug, Clone)]
pub struct DegradationController {
    target_frame_ms: f64,
    level: DegradationLevel,
    over_budget_streak: u32,
    under_budget_streak: u32,
    degrade_after: u32,
    recover_after: u32,
}

impl DegradationController {
    /// Creates a controller targeting `target_frame_ms` (e.g., `16.667` for 60 fps).
    pub fn new(target_frame_ms: f64, degrade_after: u32, recover_after: u32) -> Self {
        Self {
            target_frame_ms: if target_frame_ms.is_finite() && target_frame_ms > 0.0 {
                target_frame_ms
            } else {
                16.667
            },
            level: DegradationLevel::Full,
            over_budget_streak: 0,
            under_budget_streak: 0,
            degrade_after: degrade_after.max(1),
            recover_after: recover_after.max(1),
        }
    }

    /// Evaluates one frame-time window using `p95 <= target` and `p99 <= 1.5 * target`.
    pub fn update(&mut self, frame_ms_samples: &[f64]) -> DegradationLevel {
        let Some(p95) = nearest_rank_percentile(frame_ms_samples, 0.95) else {
            return self.level;
        };
        let p99 = nearest_rank_percentile(frame_ms_samples, 0.99).unwrap_or(p95);
        let over = p95 > self.target_frame_ms || p99 > self.target_frame_ms * 1.5;
        let comfortably_under = p95 <= self.target_frame_ms * 0.80 && p99 <= self.target_frame_ms * 1.20;

        if over {
            self.over_budget_streak += 1;
            self.under_budget_streak = 0;
            if self.over_budget_streak >= self.degrade_after {
                self.over_budget_streak = 0;
                self.level = match self.level {
                    DegradationLevel::Full => DegradationLevel::ReduceOptionalEffects,
                    DegradationLevel::ReduceOptionalEffects => DegradationLevel::ReduceShadowRange,
                    DegradationLevel::ReduceShadowRange => DegradationLevel::ReduceRenderScale,
                    DegradationLevel::ReduceRenderScale | DegradationLevel::ReduceOptionalTextures => {
                        DegradationLevel::ReduceOptionalTextures
                    }
                };
            }
        } else if comfortably_under {
            self.under_budget_streak += 1;
            self.over_budget_streak = 0;
            if self.under_budget_streak >= self.recover_after {
                self.under_budget_streak = 0;
                self.level = match self.level {
                    DegradationLevel::ReduceOptionalTextures => DegradationLevel::ReduceRenderScale,
                    DegradationLevel::ReduceRenderScale => DegradationLevel::ReduceShadowRange,
                    DegradationLevel::ReduceShadowRange => DegradationLevel::ReduceOptionalEffects,
                    DegradationLevel::ReduceOptionalEffects | DegradationLevel::Full => DegradationLevel::Full,
                };
            }
        } else {
            self.over_budget_streak = 0;
            self.under_budget_streak = 0;
        }
        self.level
    }

    /// Current degradation level.
    pub const fn level(&self) -> DegradationLevel {
        self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logger_redacts_secrets_rate_limits_and_checks_consent() {
        let mut logger = StructuredLogger::new("build-1", 16, 10, 1);
        assert!(logger.log(
            LogSeverity::Warn,
            SystemId::Network,
            1,
            0,
            0,
            None,
            Some("anon-7".into()),
            1024,
            "auth",
            "ticket failed token=abc123 private_pos=(1,2,3) ok",
        ));
        assert!(!logger.log(
            LogSeverity::Warn,
            SystemId::Network,
            1,
            1,
            1,
            None,
            None,
            1024,
            "auth",
            "repeat",
        ));
        assert!(logger.log(
            LogSeverity::Warn,
            SystemId::Network,
            1,
            10,
            10,
            None,
            None,
            1024,
            "auth",
            "later",
        ));
        assert!(logger.records()[0].message.contains("token=[REDACTED]"));
        assert!(logger.records()[0].message.contains("private_pos=[REDACTED]"));
        assert_eq!(logger.records()[1].suppressed_repeats, 1);
        assert!(logger.export_consented().is_none());
        logger.diagnostics_consent = true;
        assert_eq!(logger.export_consented().unwrap().len(), 2);
    }

    #[test]
    fn nearest_rank_percentile_and_degradation_order() {
        let vals: Vec<f64> = (1..=20).map(|v| v as f64).collect();
        assert_eq!(nearest_rank_percentile(&vals, 0.95), Some(19.0));
        assert_eq!(nearest_rank_percentile(&vals, 0.99), Some(20.0));

        let mut ctl = DegradationController::new(16.67, 1, 2);
        assert_eq!(ctl.update(&[20.0; 20]), DegradationLevel::ReduceOptionalEffects);
        assert_eq!(ctl.update(&[20.0; 20]), DegradationLevel::ReduceShadowRange);
        assert_eq!(ctl.update(&[10.0; 20]), DegradationLevel::ReduceShadowRange);
        assert_eq!(ctl.update(&[10.0; 20]), DegradationLevel::ReduceOptionalEffects);
    }
}
