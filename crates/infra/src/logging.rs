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

/// Default cap on distinct `(owner, cause)` rate-limit entries retained by [`StructuredLogger`].
pub const DEFAULT_MAX_RATE_ENTRIES: usize = 256;

#[derive(Debug, Default)]
struct RateEntry {
    window_start_tick: u64,
    emitted_in_window: u32,
    suppressed: u64,
    last_used_seq: u64,
}

/// Bounded structured logger with repeat rate-limiting, redaction, and consent gate (`12.4`).
#[derive(Debug)]
pub struct StructuredLogger {
    build_id: String,
    max_records: usize,
    window_ticks: u64,
    max_per_window: u32,
    max_rate_entries: usize,
    records: VecDeque<LogRecord>,
    rate: BTreeMap<String, RateEntry>,
    lru_index: BTreeMap<u64, String>,
    seq: u64,
    rate_evictions: u64,
    pending_overflow_evictions: u64,
    pending_overflow_suppressed: u64,
    last_overflow_summary_tick: u64,
    /// User consent flag required before exporting diagnostics externally.
    pub diagnostics_consent: bool,
}

impl StructuredLogger {
    /// Creates a logger keeping at most `max_records` in its ring buffer.
    pub fn new(
        build_id: impl Into<String>,
        max_records: usize,
        window_ticks: u64,
        max_per_window: u32,
    ) -> Self {
        Self {
            build_id: build_id.into(),
            max_records: max_records.max(1),
            window_ticks: window_ticks.max(1),
            max_per_window: max_per_window.max(1),
            max_rate_entries: DEFAULT_MAX_RATE_ENTRIES,
            records: VecDeque::new(),
            rate: BTreeMap::new(),
            lru_index: BTreeMap::new(),
            seq: 0,
            rate_evictions: 0,
            pending_overflow_evictions: 0,
            pending_overflow_suppressed: 0,
            last_overflow_summary_tick: 0,
            diagnostics_consent: false,
        }
    }

    /// Sets the maximum number of distinct `(owner, cause)` entries tracked by the rate limiter.
    pub fn with_max_rate_entries(mut self, max_entries: usize) -> Self {
        self.max_rate_entries = max_entries.max(1);
        self.evict_excess_rate_entries();
        self
    }

    /// Returns the number of currently tracked `(owner, cause)` rate-limit entries.
    pub fn rate_entry_count(&self) -> usize {
        self.rate.len()
    }

    /// Returns the total number of rate-limit entries evicted due to capacity bounds.
    pub const fn rate_evictions(&self) -> u64 {
        self.rate_evictions
    }

    /// Redacts credentials, tokens, API/private/signing keys, authorization headers,
    /// JSON secrets, emails, and marked private coordinates (UTF-8 safe).
    pub fn redact_sensitive(input: &str) -> String {
        let step1 = redact_json_secret_fields(
            input,
            &[
                "token",
                "secret",
                "password",
                "api_key",
                "api-key",
                "private_key",
                "signing_key",
                "authorization",
            ],
        );
        let step2 = redact_authorization_headers(&step1);
        let step3 = redact_kv_prefixes(
            &step2,
            &[
                "token=",
                "secret=",
                "password=",
                "api_key=",
                "api-key=",
                "private_key=",
                "signing_key=",
                "bearer ",
                "private_pos=",
            ],
        );
        redact_emails(&step3)
    }

    fn evict_excess_rate_entries(&mut self) {
        while self.rate.len() > self.max_rate_entries {
            let Some((_, oldest_key)) = self.lru_index.pop_first() else {
                break;
            };
            if let Some(evicted) = self.rate.remove(&oldest_key) {
                self.rate_evictions = self.rate_evictions.saturating_add(1);
                self.pending_overflow_evictions = self.pending_overflow_evictions.saturating_add(1);
                self.pending_overflow_suppressed = self
                    .pending_overflow_suppressed
                    .saturating_add(evicted.suppressed);
            }
        }
    }

    fn push_record(&mut self, record: LogRecord) {
        if self.records.len() == self.max_records {
            self.records.pop_front();
        }
        self.records.push_back(record);
    }

    /// Emits a summary record for any rate-limit map evictions accumulated since the last summary.
    pub fn flush_overflow_summary(&mut self, owner: SystemId, tick: u64) -> Option<LogRecord> {
        if self.pending_overflow_evictions == 0 {
            return None;
        }
        let evicted = std::mem::take(&mut self.pending_overflow_evictions);
        let suppressed = std::mem::take(&mut self.pending_overflow_suppressed);
        self.last_overflow_summary_tick = tick;
        let rec = LogRecord {
            severity: LogSeverity::Warn,
            owner,
            build_id: self.build_id.clone(),
            scene_gen: 0,
            tick,
            frame: 0,
            action_id: None,
            participant_alias: None,
            resource_total_bytes: 0,
            cause: "rate_limit_overflow".to_string(),
            message: format!(
                "rate-limit map evicted {evicted} entries ({suppressed} suppressed repeats)"
            ),
            suppressed_repeats: suppressed,
        };
        self.push_record(rec.clone());
        Some(rec)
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
        let next_seq = self.seq.wrapping_add(1);
        self.seq = next_seq;

        let is_new = !self.rate.contains_key(&key);
        if is_new {
            while self.rate.len() >= self.max_rate_entries {
                let Some((_, oldest_key)) = self.lru_index.pop_first() else {
                    break;
                };
                if let Some(evicted) = self.rate.remove(&oldest_key) {
                    self.rate_evictions = self.rate_evictions.saturating_add(1);
                    self.pending_overflow_evictions =
                        self.pending_overflow_evictions.saturating_add(1);
                    self.pending_overflow_suppressed = self
                        .pending_overflow_suppressed
                        .saturating_add(evicted.suppressed);
                }
            }
            self.rate.insert(
                key.clone(),
                RateEntry {
                    window_start_tick: tick,
                    emitted_in_window: 0,
                    suppressed: 0,
                    last_used_seq: next_seq,
                },
            );
            self.lru_index.insert(next_seq, key.clone());
        } else if let Some(entry) = self.rate.get_mut(&key) {
            self.lru_index.remove(&entry.last_used_seq);
            entry.last_used_seq = next_seq;
            self.lru_index.insert(next_seq, key.clone());
        }

        if self.pending_overflow_evictions > 0
            && (self.pending_overflow_evictions >= self.max_rate_entries as u64
                || tick.saturating_sub(self.last_overflow_summary_tick) >= self.window_ticks)
        {
            let _ = self.flush_overflow_summary(owner, tick);
        }

        let entry = self.rate.get_mut(&key).unwrap();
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

        self.push_record(LogRecord {
            severity,
            owner,
            build_id: self.build_id.clone(),
            scene_gen,
            tick,
            frame,
            action_id: action_id.map(|s| Self::redact_sensitive(&s)),
            participant_alias: participant_alias.map(|s| Self::redact_sensitive(&s)),
            resource_total_bytes,
            cause: Self::redact_sensitive(cause),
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

fn is_auth_value_delim(ch: char) -> bool {
    ch.is_whitespace() || matches!(ch, ',' | ';' | ')' | '&' | '"' | '\'' | '}')
}

fn redact_authorization_headers(input: &str) -> String {
    const NEEDLE: &[u8] = b"authorization:";
    let bytes = input.as_bytes();
    let mut out = String::new();
    let mut changed = false;
    let mut cursor = 0usize;
    let mut i = 0usize;

    while i + NEEDLE.len() <= bytes.len() {
        if input.is_char_boundary(i)
            && input.is_char_boundary(i + NEEDLE.len())
            && bytes[i..i + NEEDLE.len()].eq_ignore_ascii_case(NEEDLE)
        {
            let mut val_start = i + NEEDLE.len();
            while val_start < bytes.len() && (bytes[val_start] == b' ' || bytes[val_start] == b'\t')
            {
                val_start += 1;
            }
            let mut tok1_end = val_start;
            for ch in input[val_start..].chars() {
                if is_auth_value_delim(ch) {
                    break;
                }
                tok1_end += ch.len_utf8();
            }
            if tok1_end == val_start {
                i = val_start.max(i + 1);
                continue;
            }
            let tok1 = &input[val_start..tok1_end];
            let mut val_end = tok1_end;
            let tok1_lower = tok1.to_ascii_lowercase();
            if matches!(tok1_lower.as_str(), "digest" | "aws4-hmac-sha256") {
                for ch in input[tok1_end..].chars() {
                    if matches!(ch, '\r' | '\n' | ';' | '}') {
                        break;
                    }
                    val_end += ch.len_utf8();
                }
            } else {
                let mut sp = tok1_end;
                while sp < bytes.len() && (bytes[sp] == b' ' || bytes[sp] == b'\t') {
                    sp += 1;
                }
                if sp > tok1_end && sp < bytes.len() {
                    let mut tok2_end = sp;
                    for ch in input[sp..].chars() {
                        if is_auth_value_delim(ch) {
                            break;
                        }
                        tok2_end += ch.len_utf8();
                    }
                    let tok2 = &input[sp..tok2_end];
                    let known_scheme = matches!(
                        tok1_lower.as_str(),
                        "bearer"
                            | "basic"
                            | "token"
                            | "apikey"
                            | "api-key"
                            | "negotiate"
                            | "ntlm"
                            | "vapid"
                            | "hoba"
                            | "oauth"
                    );
                    let tok2_is_kv = tok2.trim_end_matches('=').contains('=');
                    if !tok2.is_empty() && (known_scheme || (!tok1.contains('=') && !tok2_is_kv)) {
                        val_end = tok2_end;
                    }
                }
            }
            if !changed {
                changed = true;
                out.reserve(input.len());
            }
            out.push_str(&input[cursor..val_start]);
            out.push_str("[REDACTED]");
            cursor = val_end;
            i = val_end;
            continue;
        }
        let ch_len = input[i..].chars().next().map_or(1, char::len_utf8);
        i += ch_len;
    }

    if changed {
        out.push_str(&input[cursor..]);
        out
    } else {
        input.to_string()
    }
}

fn redact_kv_prefixes(input: &str, needles: &[&str]) -> String {
    let mut out = input.to_string();
    for needle in needles {
        let nbytes = needle.as_bytes();
        let obytes = out.as_bytes();
        let mut cursor = 0usize;
        let mut scan = 0usize;
        let mut changed = false;
        let mut rebuilt = String::new();
        while scan + nbytes.len() <= obytes.len() {
            if obytes[scan..scan + nbytes.len()].eq_ignore_ascii_case(nbytes)
                && out.is_char_boundary(scan)
                && out.is_char_boundary(scan + nbytes.len())
            {
                if !changed {
                    changed = true;
                    rebuilt.reserve(out.len());
                }
                let key_end = scan + nbytes.len();
                rebuilt.push_str(&out[cursor..key_end]);
                rebuilt.push_str("[REDACTED]");
                let mut val_end = key_end;
                if needle.eq_ignore_ascii_case("private_pos=") && out[key_end..].starts_with('(') {
                    let mut depth = 0i32;
                    for ch in out[key_end..].chars() {
                        val_end += ch.len_utf8();
                        if ch == '(' {
                            depth += 1;
                        } else if ch == ')' {
                            depth -= 1;
                            if depth <= 0 {
                                break;
                            }
                        }
                    }
                } else {
                    for ch in out[key_end..].chars() {
                        if ch.is_whitespace()
                            || matches!(ch, ',' | ';' | ')' | '&' | '"' | '\'' | '}')
                        {
                            break;
                        }
                        val_end += ch.len_utf8();
                    }
                }
                cursor = val_end;
                scan = val_end;
            } else {
                // Advance strictly by whole UTF-8 character.
                let ch_len = out[scan..].chars().next().map_or(1, char::len_utf8);
                scan += ch_len;
            }
        }
        if changed {
            rebuilt.push_str(&out[cursor..]);
            out = rebuilt;
        }
    }
    out
}

fn redact_json_secret_fields(input: &str, keys: &[&str]) -> String {
    let bytes = input.as_bytes();
    let mut out = String::new();
    let mut changed = false;
    let mut cursor = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'"' {
            let mut matched_val_start = None;
            for key in keys {
                let kbytes = key.as_bytes();
                let key_start = i + 1;
                let key_end = key_start + kbytes.len();
                if key_end < bytes.len()
                    && bytes[key_start..key_end].eq_ignore_ascii_case(kbytes)
                    && bytes[key_end] == b'"'
                {
                    let mut p = key_end + 1;
                    while p < bytes.len() && bytes[p].is_ascii_whitespace() {
                        p += 1;
                    }
                    if p < bytes.len() && bytes[p] == b':' {
                        p += 1;
                        while p < bytes.len() && bytes[p].is_ascii_whitespace() {
                            p += 1;
                        }
                        if p < bytes.len() && bytes[p] == b'"' {
                            matched_val_start = Some(p + 1);
                            break;
                        }
                    }
                }
            }
            if let Some(val_start) = matched_val_start {
                if !changed {
                    changed = true;
                    out.reserve(input.len());
                }
                out.push_str(&input[cursor..val_start]);
                out.push_str("[REDACTED]");
                let mut val_end = val_start;
                let mut escaped = false;
                while val_end < bytes.len() {
                    let b = bytes[val_end];
                    if escaped {
                        escaped = false;
                        let ch_len = input[val_end..].chars().next().map_or(1, char::len_utf8);
                        val_end += ch_len;
                        continue;
                    }
                    if b == b'\\' {
                        escaped = true;
                        val_end += 1;
                    } else if b == b'"' {
                        break;
                    } else {
                        let ch_len = input[val_end..].chars().next().map_or(1, char::len_utf8);
                        val_end += ch_len;
                    }
                }
                cursor = val_end;
                i = val_end;
                if i < bytes.len() && bytes[i] == b'"' {
                    i += 1;
                }
                continue;
            }
        }
        let ch_len = input[i..].chars().next().map_or(1, char::len_utf8);
        i += ch_len;
    }

    if changed {
        out.push_str(&input[cursor..]);
        out
    } else {
        input.to_string()
    }
}

fn is_email_local_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'%' | b'+' | b'-')
}

fn is_email_domain_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-')
}

fn redact_emails(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = String::new();
    let mut changed = false;
    let mut cursor = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'@' {
            let mut local_start = i;
            while local_start > cursor && is_email_local_byte(bytes[local_start - 1]) {
                local_start -= 1;
            }
            while local_start < i && bytes[local_start] == b'.' {
                local_start += 1;
            }
            let local_valid = local_start < i && bytes[i - 1] != b'.';

            let mut domain_end = i + 1;
            while domain_end < bytes.len() && is_email_domain_byte(bytes[domain_end]) {
                domain_end += 1;
            }
            while domain_end > i + 1 && bytes[domain_end - 1] == b'.' {
                domain_end -= 1;
            }
            let domain = &bytes[i + 1..domain_end];
            let domain_valid = if let Some(last_dot) = domain.iter().rposition(|&b| b == b'.') {
                let before_dot = &domain[..last_dot];
                let tld = &domain[last_dot + 1..];
                !before_dot.is_empty()
                    && before_dot[0] != b'.'
                    && before_dot[0] != b'-'
                    && tld.len() >= 2
                    && tld.iter().all(|b| b.is_ascii_alphabetic())
            } else {
                false
            };

            if local_valid && domain_valid {
                if !changed {
                    changed = true;
                    out.reserve(input.len());
                }
                out.push_str(&input[cursor..local_start]);
                out.push_str("[REDACTED]");
                cursor = domain_end;
                i = domain_end;
                continue;
            }
        }
        let ch_len = input[i..].chars().next().map_or(1, char::len_utf8);
        i += ch_len;
    }

    if changed {
        out.push_str(&input[cursor..]);
        out
    } else {
        input.to_string()
    }
}

/// Computes the exact nearest-rank percentile (`docs/logic/18.2`):
/// sort ascending, multiply count by `fraction`, round up, select 1-based rank.
pub fn nearest_rank_percentile(samples: &[f64], fraction: f64) -> Option<f64> {
    if samples.is_empty() || !fraction.is_finite() || !(0.0..=1.0).contains(&fraction) {
        return None;
    }
    let mut vals: Vec<f64> = samples.iter().copied().filter(|v| v.is_finite()).collect();
    if vals.is_empty() {
        return None;
    }
    let idx = if fraction == 0.0 {
        0
    } else {
        (((vals.len() as f64) * fraction).ceil() as usize).clamp(1, vals.len()) - 1
    };
    let (_, nth, _) = vals.select_nth_unstable_by(idx, f64::total_cmp);
    Some(*nth)
}

/// Computes multiple exact nearest-rank percentiles in a single pass with one buffer copy.
pub fn nearest_rank_percentiles(samples: &[f64], fractions: &[f64]) -> Option<Vec<f64>> {
    if samples.is_empty()
        || fractions.is_empty()
        || fractions
            .iter()
            .any(|f| !f.is_finite() || !(0.0..=1.0).contains(f))
    {
        return None;
    }
    let mut vals: Vec<f64> = samples.iter().copied().filter(|v| v.is_finite()).collect();
    if vals.is_empty() {
        return None;
    }
    let mut order: Vec<(usize, usize)> = fractions
        .iter()
        .enumerate()
        .map(|(i, &f)| {
            let idx = if f == 0.0 {
                0
            } else {
                (((vals.len() as f64) * f).ceil() as usize).clamp(1, vals.len()) - 1
            };
            (idx, i)
        })
        .collect();
    order.sort_unstable_by_key(|&(idx, _)| idx);
    let mut out = vec![0.0; fractions.len()];
    let mut start = 0usize;
    for (idx, orig_i) in order {
        let local = idx - start;
        let (_, nth, _) = vals[start..].select_nth_unstable_by(local, f64::total_cmp);
        out[orig_i] = *nth;
        start = idx;
    }
    Some(out)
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
        let comfortably_under =
            p95 <= self.target_frame_ms * 0.80 && p99 <= self.target_frame_ms * 1.20;

        if over {
            self.over_budget_streak += 1;
            self.under_budget_streak = 0;
            if self.over_budget_streak >= self.degrade_after {
                self.over_budget_streak = 0;
                self.level = match self.level {
                    DegradationLevel::Full => DegradationLevel::ReduceOptionalEffects,
                    DegradationLevel::ReduceOptionalEffects => DegradationLevel::ReduceShadowRange,
                    DegradationLevel::ReduceShadowRange => DegradationLevel::ReduceRenderScale,
                    DegradationLevel::ReduceRenderScale
                    | DegradationLevel::ReduceOptionalTextures => {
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
                    DegradationLevel::ReduceOptionalEffects | DegradationLevel::Full => {
                        DegradationLevel::Full
                    }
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
        assert!(
            logger.records()[0]
                .message
                .contains("private_pos=[REDACTED]")
        );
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
        assert_eq!(
            ctl.update(&[20.0; 20]),
            DegradationLevel::ReduceOptionalEffects
        );
        assert_eq!(ctl.update(&[20.0; 20]), DegradationLevel::ReduceShadowRange);
        assert_eq!(ctl.update(&[10.0; 20]), DegradationLevel::ReduceShadowRange);
        assert_eq!(
            ctl.update(&[10.0; 20]),
            DegradationLevel::ReduceOptionalEffects
        );
    }

    #[test]
    fn redact_authorization_and_coordinates() {
        let out =
            StructuredLogger::redact_sensitive("Authorization: Bearer live-secret-token user=ok");
        assert_eq!(out, "Authorization: [REDACTED] user=ok");
        assert!(!out.contains("live-secret-token"));

        let basic =
            StructuredLogger::redact_sensitive("Authorization: Basic dXNlcjpwYXNz==, status=401");
        assert_eq!(basic, "Authorization: [REDACTED], status=401");

        let digest = StructuredLogger::redact_sensitive(
            "Authorization: Digest username=\"alice\", response=\"deadbeef\"; ok",
        );
        assert!(!digest.contains("deadbeef"));
        assert!(!digest.contains("alice"));

        let json = StructuredLogger::redact_sensitive(
            "{\"authorization\": \"Bearer json-secret\", \"private_key\": \"abc\"}",
        );
        assert!(!json.contains("json-secret"));
        assert!(!json.contains("abc"));

        let pos = StructuredLogger::redact_sensitive("private_pos=(1.0, 2.0, 3.0) safe");
        assert_eq!(pos, "private_pos=[REDACTED] safe");
    }
}
