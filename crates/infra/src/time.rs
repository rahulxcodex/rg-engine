//! Drift-free fixed-step scheduling, server deadlines, rational cadence,
//! RTT clock synchronization, tick phases, and isolated deterministic RNG streams
//! (`docs/logic/00.3`, `00.4`, `03.3`, `09.4`, `12.2`, `14.2`, `17.2`).

use crate::InfraError;
use rg_core::{EntityId, TICK_HZ};
use std::collections::VecDeque;
use std::time::Duration;

const NANOS_PER_SEC: u128 = 1_000_000_000;

/// Monotonic time source abstraction for deterministic testing and platform hosts.
pub trait MonotonicClock {
    /// Returns monotonic elapsed time in nanoseconds since host start.
    fn now_ns(&self) -> u64;
}

/// Deterministic test clock driven explicitly by caller deltas.
#[derive(Debug, Default, Clone)]
pub struct ManualClock {
    now_ns: u64,
}

impl ManualClock {
    /// Creates a manual clock starting at `start_ns`.
    pub const fn new(start_ns: u64) -> Self {
        Self { now_ns: start_ns }
    }

    /// Advances the clock forward using saturating addition.
    pub fn advance(&mut self, delta: Duration) {
        let nanos = u64::try_from(delta.as_nanos()).unwrap_or(u64::MAX);
        self.now_ns = self.now_ns.saturating_add(nanos);
    }

    /// Forces a raw timestamp (for testing negative clock discontinuities).
    pub fn set_raw_ns(&mut self, ns: u64) {
        self.now_ns = ns;
    }
}

impl MonotonicClock for ManualClock {
    fn now_ns(&self) -> u64 {
        self.now_ns
    }
}

/// OS monotonic clock backed by [`std::time::Instant`].
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone)]
pub struct StdMonotonicClock {
    origin: std::time::Instant,
}

#[cfg(not(target_arch = "wasm32"))]
impl Default for StdMonotonicClock {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl StdMonotonicClock {
    /// Captures the current instant as monotonic origin (`0 ns`).
    pub fn new() -> Self {
        Self {
            origin: std::time::Instant::now(),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl MonotonicClock for StdMonotonicClock {
    fn now_ns(&self) -> u64 {
        u64::try_from(self.origin.elapsed().as_nanos()).unwrap_or(u64::MAX)
    }
}

/// Six canonical ordered phases within one authoritative 60 Hz tick (`docs/logic/00.3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum TickPhase {
    /// Phase 1: Connections, expirations, due timers, validated commands, bot intent.
    Intent = 1,
    /// Phase 2: Supports/blockers, voluntary motion, bodies, attachments, spatial indices.
    Motion = 2,
    /// Phase 3: Cancellations, action milestones, new requests, projectiles, proposals.
    Actions = 3,
    /// Phase 4: Protection, damage, interrupts, healing, terminal states.
    Effects = 4,
    /// Phase 5: Objective facts, timeout checks, choices, queued spawns, structural barrier.
    Rules = 5,
    /// Phase 6: History, replay, checkpoint requests, filtered views and deltas.
    Publish = 6,
}

/// Half-open tick duration `[start_tick, start_tick + duration_ticks)` (`docs/logic/00.3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TickDuration {
    /// First active tick (inclusive).
    pub start_tick: u64,
    /// Exclusive expiration tick (`start_tick + duration_ticks`).
    pub end_tick: u64,
}

impl TickDuration {
    /// Constructs a duration starting at `start_tick` lasting `ticks` active ticks.
    pub fn new(start_tick: u64, ticks: u64) -> Option<Self> {
        let end_tick = start_tick.checked_add(ticks)?;
        Some(Self {
            start_tick,
            end_tick,
        })
    }

    /// Returns `true` iff `tick` lies inside `[start_tick, end_tick)`.
    pub const fn is_active_at(self, tick: u64) -> bool {
        tick >= self.start_tick && tick < self.end_tick
    }

    /// Returns `true` iff the interval has expired at or after `end_tick`.
    pub const fn is_expired_at(self, tick: u64) -> bool {
        tick >= self.end_tick
    }
}

/// Output of one client frame step from [`SimulationClock`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClockStep {
    /// Number of fixed simulation ticks to run this frame.
    pub ticks: u32,
    /// Visual interpolation fraction in `[0.0, 1.0]`.
    pub alpha: f32,
    /// Whether offline suspension/pause froze simulation time.
    pub paused: bool,
    /// Whether an online severe gap requires clearing edges and requesting a baseline.
    pub needs_baseline_reset: bool,
    /// Whether a negative monotonic clock delta was ignored.
    pub clock_discontinuity: bool,
    /// Live UI elapsed nanoseconds (continues even while simulation is paused).
    pub ui_time_ns: u64,
}

/// Drift-free integer simulation clock distinguishing offline pauses from online stalls (`12.2`).
#[derive(Debug, Clone)]
pub struct SimulationClock {
    tick_hz: u32,
    max_catchup_ticks: u32,
    pause_threshold_ns: u64,
    online: bool,
    paused: bool,
    last_raw_ns: Option<u64>,
    debt: u128,
    ui_time_ns: u64,
    /// Count of ignored negative monotonic clock jumps.
    pub discontinuity_count: u64,
}

impl SimulationClock {
    /// Creates a clock configured for `tick_hz` (defaults to `60 Hz`, catch-up cap `4`, stall `500 ms`).
    pub fn new(tick_hz: u32, max_catchup_ticks: u32, online: bool) -> Result<Self, InfraError> {
        if tick_hz == 0 || max_catchup_ticks == 0 {
            return Err(InfraError::Invalid(
                "tick_hz and max_catchup_ticks must be > 0",
            ));
        }
        Ok(Self {
            tick_hz,
            max_catchup_ticks,
            pause_threshold_ns: 500_000_000,
            online,
            paused: false,
            last_raw_ns: None,
            debt: 0,
            ui_time_ns: 0,
            discontinuity_count: 0,
        })
    }

    /// Creates a standard 60 Hz offline client clock.
    pub fn offline_60hz() -> Self {
        Self::new(TICK_HZ, 4, false).unwrap()
    }

    /// Creates a standard 60 Hz online client clock.
    pub fn online_60hz() -> Self {
        Self::new(TICK_HZ, 4, true).unwrap()
    }

    /// Sets offline pause state (ignored in online mode unless explicitly coordinated via session control).
    pub fn set_offline_paused(&mut self, paused: bool) {
        if !self.online {
            self.paused = paused;
            if paused {
                self.debt = 0;
            }
        }
    }

    /// Resets the wall-time anchor and simulation debt (e.g., on resume from suspension).
    pub fn reset_anchor(&mut self, now_ns: u64) {
        self.last_raw_ns = Some(now_ns);
        self.debt = 0;
        self.paused = false;
    }

    /// Advances using a raw monotonic timestamp in nanoseconds.
    pub fn advance_to(&mut self, now_ns: u64) -> ClockStep {
        let Some(prev) = self.last_raw_ns else {
            self.last_raw_ns = Some(now_ns);
            return ClockStep {
                ticks: 0,
                alpha: 0.0,
                paused: self.paused,
                needs_baseline_reset: false,
                clock_discontinuity: false,
                ui_time_ns: self.ui_time_ns,
            };
        };
        if now_ns < prev {
            // Preserve `last_raw_ns` so returning to the monotonic clock does not emit a fake spike.
            self.discontinuity_count = self.discontinuity_count.saturating_add(1);
            return ClockStep {
                ticks: 0,
                alpha: (self.debt as f64 / NANOS_PER_SEC as f64).min(1.0) as f32,
                paused: self.paused,
                needs_baseline_reset: false,
                clock_discontinuity: true,
                ui_time_ns: self.ui_time_ns,
            };
        }
        let delta_ns = now_ns - prev;
        self.last_raw_ns = Some(now_ns);
        self.ui_time_ns = self.ui_time_ns.saturating_add(delta_ns);

        if self.paused {
            return ClockStep {
                ticks: 0,
                alpha: 1.0,
                paused: true,
                needs_baseline_reset: false,
                clock_discontinuity: false,
                ui_time_ns: self.ui_time_ns,
            };
        }

        if delta_ns >= self.pause_threshold_ns {
            self.debt = 0;
            if self.online {
                return ClockStep {
                    ticks: 0,
                    alpha: 0.0,
                    paused: false,
                    needs_baseline_reset: true,
                    clock_discontinuity: false,
                    ui_time_ns: self.ui_time_ns,
                };
            }
            self.paused = true;
            return ClockStep {
                ticks: 0,
                alpha: 1.0,
                paused: true,
                needs_baseline_reset: false,
                clock_discontinuity: false,
                ui_time_ns: self.ui_time_ns,
            };
        }

        self.debt = self
            .debt
            .saturating_add(u128::from(delta_ns).saturating_mul(u128::from(self.tick_hz)));
        let ticks = (self.debt / NANOS_PER_SEC).min(u128::from(self.max_catchup_ticks));
        self.debt -= ticks * NANOS_PER_SEC;
        ClockStep {
            ticks: ticks as u32,
            alpha: (self.debt as f64 / NANOS_PER_SEC as f64).min(1.0) as f32,
            paused: false,
            needs_baseline_reset: false,
            clock_discontinuity: false,
            ui_time_ns: self.ui_time_ns,
        }
    }
}

/// Authoritative server deadline tracker (`docs/logic/12.2`).
/// Uses absolute deadlines from the initial epoch and never skips gameplay ticks.
#[derive(Debug, Clone)]
pub struct ServerDeadlineScheduler {
    epoch_start_ns: u64,
    tick_hz: u32,
    next_tick: u64,
    counted_misses_until: u64,
    /// Total deadlines missed so far.
    pub missed_deadlines: u64,
    /// Consecutive missed deadlines for overload shedding.
    pub consecutive_misses: u32,
    /// Maximum allowed consecutive misses before flagging match interruption policy.
    pub interrupt_threshold: u32,
}

/// Decision returned by [`ServerDeadlineScheduler::poll`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerTickDecision {
    /// Ticks due now (caller executes them in full, never skipping gameplay ticks).
    pub ticks_due: u32,
    /// Whether optional work should be shed due to deadline pressure.
    pub shed_optional_work: bool,
    /// Whether sustained overload requires invoking the interruption policy.
    pub invoke_interruption_policy: bool,
    /// Next authoritative tick index to execute.
    pub next_tick: u64,
}

impl ServerDeadlineScheduler {
    /// Initializes deadlines anchored at `epoch_start_ns`.
    pub fn new(
        epoch_start_ns: u64,
        tick_hz: u32,
        interrupt_threshold: u32,
    ) -> Result<Self, InfraError> {
        if tick_hz == 0 || interrupt_threshold == 0 {
            return Err(InfraError::Invalid(
                "tick_hz and interrupt_threshold must be > 0",
            ));
        }
        Ok(Self {
            epoch_start_ns,
            tick_hz,
            next_tick: 0,
            counted_misses_until: 0,
            missed_deadlines: 0,
            consecutive_misses: 0,
            interrupt_threshold,
        })
    }

    /// Returns the absolute monotonic deadline in nanoseconds for `tick`.
    pub fn deadline_ns(&self, tick: u64) -> u64 {
        let offset = (u128::from(tick) * NANOS_PER_SEC) / u128::from(self.tick_hz);
        self.epoch_start_ns
            .saturating_add(u64::try_from(offset).unwrap_or(u64::MAX))
    }

    /// Polls at `now_ns` with an explicit upper bound on returned ticks per call.
    pub fn poll_bounded(&mut self, now_ns: u64, max_steps: u32) -> ServerTickDecision {
        let cap = max_steps.max(1);
        let latest_due = if now_ns < self.epoch_start_ns {
            None
        } else {
            let elapsed_ns = u128::from(now_ns.saturating_sub(self.epoch_start_ns));
            // deadline_ns rounds down. Invert floor(tick * N / hz) <= elapsed_ns.
            let tick = elapsed_ns
                .saturating_add(1)
                .saturating_mul(u128::from(self.tick_hz))
                .saturating_sub(1)
                / NANOS_PER_SEC;
            Some(u64::try_from(tick).unwrap_or(u64::MAX))
        };
        let due_total = latest_due
            .filter(|&tick| tick >= self.next_tick)
            .map_or(0, |tick| (tick - self.next_tick).saturating_add(1));
        let due = due_total.min(u64::from(cap)) as u32;
        if let Some(tick) = latest_due.filter(|_| due_total > 1) {
            let newly_missed = tick.saturating_sub(self.next_tick.max(self.counted_misses_until));
            self.counted_misses_until = self.counted_misses_until.max(tick);
            self.missed_deadlines = self.missed_deadlines.saturating_add(newly_missed);
            self.consecutive_misses = self
                .consecutive_misses
                .saturating_add(u32::try_from(newly_missed).unwrap_or(u32::MAX));
        } else if due_total == 1 {
            self.consecutive_misses = 0;
        }
        let next_tick = self.next_tick;
        self.next_tick = self.next_tick.saturating_add(u64::from(due));
        ServerTickDecision {
            ticks_due: due,
            shed_optional_work: self.consecutive_misses > 0,
            invoke_interruption_policy: self.consecutive_misses >= self.interrupt_threshold,
            next_tick,
        }
    }

    /// Polls at `now_ns` to determine due ticks and overload state (bounded to 64 ticks per call).
    pub fn poll(&mut self, now_ns: u64) -> ServerTickDecision {
        self.poll_bounded(now_ns, 64)
    }
}

/// Exact rational cadence scheduler for fire rates (`3600 / RPM` at 60 Hz, `docs/logic/14.2`).
///
/// Tracks the exact next-fire numerator in units of `rpm` so `800 RPM` at `60 Hz` produces
/// exactly `14` shots in ticks `0..60` (`0,5,9,14,18,23,27,32,36,41,45,50,54,59`) without
/// rounding resets or banking missed shots during idle time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RationalCadence {
    ticks_per_minute: u64,
    rpm: u64,
    next_num: u64,
    armed: bool,
}

impl RationalCadence {
    /// Creates a cadence scheduler for `rpm` rounds per minute at `tick_hz`.
    pub fn new(tick_hz: u32, rpm: u32) -> Result<Self, InfraError> {
        if tick_hz == 0 || rpm == 0 {
            return Err(InfraError::Invalid("tick_hz and rpm must be > 0"));
        }
        Ok(Self {
            ticks_per_minute: u64::from(tick_hz) * 60,
            rpm: u64::from(rpm),
            next_num: 0,
            armed: false,
        })
    }

    /// Attempts to fire at `tick`. Returns `true` if allowed and advances the exact rational phase.
    /// When idle past the due tick, re-anchors without banking missed shots.
    pub fn try_fire(&mut self, tick: u64) -> bool {
        let tick_num = match tick.checked_mul(self.rpm) {
            Some(v) => v,
            None => return false,
        };
        if !self.armed {
            self.armed = true;
            self.next_num = tick_num.saturating_add(self.ticks_per_minute);
            return true;
        }
        if tick_num < self.next_num {
            return false;
        }
        // Only carry sub-tick remainder if continuously firing; if more than 1 full tick passed
        // beyond the earliest integer tick satisfying next_num, re-anchor to prevent shot banking.
        let earliest_due_tick = self.next_num.div_ceil(self.rpm);
        if tick > earliest_due_tick {
            self.next_num = tick_num.saturating_add(self.ticks_per_minute);
        } else {
            self.next_num = self.next_num.saturating_add(self.ticks_per_minute);
        }
        true
    }

    /// Resets cadence readiness (e.g., on weapon swap or reload).
    pub fn reset(&mut self) {
        self.armed = false;
        self.next_num = 0;
    }
}

#[derive(Debug, Clone, Copy)]
struct ClockSample {
    rtt_ns: u64,
    offset_ns: i128,
}

/// RTT & midpoint clock-offset estimator with median low-delay filtering, spike rejection,
/// bounded slew rate, and prolonged-sleep reset (`docs/logic/09.4`).
#[derive(Debug, Clone)]
pub struct ClockSyncEstimator {
    samples: VecDeque<ClockSample>,
    max_samples: usize,
    spike_factor: u64,
    max_slew_ns: i128,
    sleep_reset_ns: u64,
    last_receive_ns: Option<u64>,
    current_offset_ns: i128,
    initialized: bool,
}

impl Default for ClockSyncEstimator {
    fn default() -> Self {
        Self::new(8, 3, 2_000_000, 2_000_000_000)
    }
}

impl ClockSyncEstimator {
    /// Creates an estimator with window size, RTT spike factor, per-update max slew (ns),
    /// and prolonged sleep reset threshold (ns).
    pub fn new(
        max_samples: usize,
        spike_factor: u64,
        max_slew_ns: i128,
        sleep_reset_ns: u64,
    ) -> Self {
        Self {
            samples: VecDeque::new(),
            max_samples: max_samples.max(3),
            spike_factor: spike_factor.max(2),
            max_slew_ns: max_slew_ns.max(1),
            sleep_reset_ns,
            last_receive_ns: None,
            current_offset_ns: 0,
            initialized: false,
        }
    }

    /// Ingests one timestamp exchange: client send, server recv, server send, client recv (all ns).
    /// Returns the updated smoothed offset `server - client` in nanoseconds.
    pub fn record_exchange(
        &mut self,
        client_send_ns: u64,
        server_recv_ns: u64,
        server_send_ns: u64,
        client_recv_ns: u64,
    ) -> Option<i128> {
        if client_recv_ns < client_send_ns || server_send_ns < server_recv_ns {
            return None;
        }
        if let Some(prev) = self.last_receive_ns
            && client_recv_ns.saturating_sub(prev) >= self.sleep_reset_ns
        {
            self.reset();
        }
        self.last_receive_ns = Some(client_recv_ns);

        let total = client_recv_ns - client_send_ns;
        let server_proc = server_send_ns - server_recv_ns;
        if server_proc > total {
            return None;
        }
        let rtt_ns = total - server_proc;
        let offset_ns = ((i128::from(server_recv_ns) - i128::from(client_send_ns))
            + (i128::from(server_send_ns) - i128::from(client_recv_ns)))
            / 2;

        // Reject RTT spikes once we have enough samples.
        if self.samples.len() >= 3 {
            let mut rtts: Vec<u64> = self.samples.iter().map(|s| s.rtt_ns).collect();
            rtts.sort_unstable();
            let median_rtt = rtts[rtts.len() / 2].max(1);
            if rtt_ns > median_rtt.saturating_mul(self.spike_factor) {
                return Some(self.current_offset_ns);
            }
        }

        if self.samples.len() == self.max_samples {
            self.samples.pop_front();
        }
        self.samples.push_back(ClockSample { rtt_ns, offset_ns });

        // Median of the lowest-delay half of recent samples.
        let mut by_rtt: Vec<ClockSample> = self.samples.iter().copied().collect();
        by_rtt.sort_by_key(|s| s.rtt_ns);
        let keep = (by_rtt.len() / 2).max(1);
        let mut offsets: Vec<i128> = by_rtt[..keep].iter().map(|s| s.offset_ns).collect();
        offsets.sort_unstable();
        let target = offsets[offsets.len() / 2];

        if !self.initialized {
            self.current_offset_ns = target;
            self.initialized = true;
        } else {
            let delta =
                (target - self.current_offset_ns).clamp(-self.max_slew_ns, self.max_slew_ns);
            self.current_offset_ns += delta;
        }
        Some(self.current_offset_ns)
    }

    /// Returns the estimated `server - client` clock offset in nanoseconds.
    pub fn offset_ns(&self) -> Option<i128> {
        self.initialized.then_some(self.current_offset_ns)
    }

    /// Clears history (used after sleep or reconnect).
    pub fn reset(&mut self) {
        self.samples.clear();
        self.last_receive_ns = None;
        self.current_offset_ns = 0;
        self.initialized = false;
    }
}

/// Isolated deterministic RNG domain so cosmetic draws never perturb gameplay randomness (`00.4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum RngStreamKind {
    /// Authoritative gameplay stream (saved in checkpoints).
    Gameplay = 1,
    /// Per `(action occurrence, pellet index)` weapon spread stream.
    Spread = 2,
    /// AI difficulty/perception noise stream.
    AiDifficulty = 3,
    /// Server-private tie-breaking stream (e.g., Watchdog vote ties).
    PrivateServer = 4,
    /// Cosmetic audio/particle variation stream (must never feed simulation).
    CosmeticAudio = 5,
}

/// Deterministic SplitMix64 PRNG stream derived from `(run_seed, kind, owner, occurrence)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeterministicRng {
    state: u64,
}

impl DeterministicRng {
    /// Derives an independent stream from seed, subsystem kind, stable owner, and occurrence.
    pub fn derive(run_seed: u64, kind: RngStreamKind, owner: EntityId, occurrence: u64) -> Self {
        let mut s = run_seed ^ ((kind as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15));
        s = splitmix64(s ^ owner.epoch);
        s = splitmix64(s ^ owner.serial);
        s = splitmix64(s ^ occurrence);
        Self { state: s }
    }

    /// Restores a stream directly from checkpointed raw state.
    pub const fn from_state(state: u64) -> Self {
        Self { state }
    }

    /// Returns the raw stream state for deterministic digesting and checkpoints.
    pub const fn state(self) -> u64 {
        self.state
    }

    /// Generates the next uniform `u64`.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        splitmix64(self.state)
    }

    /// Generates a uniform `f32` in `[0.0, 1.0)`.
    pub fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) * (1.0 / (1u64 << 24) as f32)
    }

    /// Generates a uniform index in `0..bound` without modulo bias. Returns `0` if `bound == 0`.
    pub fn next_range(&mut self, bound: u64) -> u64 {
        if bound <= 1 {
            return 0;
        }
        let zone = u64::MAX - (u64::MAX % bound);
        loop {
            let v = self.next_u64();
            if v < zone {
                return v % bound;
            }
        }
    }
}

const fn splitmix64(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rational_cadence_800_rpm_fires_exact_14_shots_in_60_ticks() {
        let mut cadence = RationalCadence::new(60, 800).unwrap();
        let fired: Vec<u64> = (0..60).filter(|&t| cadence.try_fire(t)).collect();
        assert_eq!(
            fired,
            vec![0, 5, 9, 14, 18, 23, 27, 32, 36, 41, 45, 50, 54, 59]
        );
        assert_eq!(fired.len(), 14);
    }

    #[test]
    fn simulation_clock_pauses_offline_and_requests_baseline_online() {
        let mut offline = SimulationClock::offline_60hz();
        let _ = offline.advance_to(0);
        let pause_step = offline.advance_to(3_600_000_000_000);
        assert!(pause_step.paused);
        assert_eq!(pause_step.ticks, 0);
        assert_eq!(pause_step.ui_time_ns, 3_600_000_000_000);

        let mut online = SimulationClock::online_60hz();
        let _ = online.advance_to(0);
        let stall = online.advance_to(1_000_000_000);
        assert!(stall.needs_baseline_reset);
        assert_eq!(stall.ticks, 0);

        // Negative clock jump ignored.
        let neg = online.advance_to(500_000_000);
        assert!(neg.clock_discontinuity);
        assert_eq!(online.discontinuity_count, 1);
    }

    #[test]
    fn isolated_rng_streams_never_interfere() {
        let e = EntityId::new(1, 5);
        let mut g1 = DeterministicRng::derive(42, RngStreamKind::Gameplay, e, 1);
        let mut g2 = DeterministicRng::derive(42, RngStreamKind::Gameplay, e, 1);
        let mut c = DeterministicRng::derive(42, RngStreamKind::CosmeticAudio, e, 1);
        for _ in 0..10 {
            let _ = c.next_u64();
        }
        assert_eq!(g1.next_u64(), g2.next_u64());
        assert_ne!(g1.next_u64(), c.next_u64());
    }

    #[test]
    fn clock_sync_rejects_spikes_and_slews_gradually() {
        let mut sync = ClockSyncEstimator::new(8, 3, 2_000_000, 5_000_000_000);
        for i in 0..4u64 {
            let cs = i * 100_000_000;
            let sr = cs + 50_000_000 + 20_000_000;
            let ss = sr + 2_000_000;
            let cr = cs + 42_000_000;
            let _ = sync.record_exchange(cs, sr, ss, cr);
        }
        let baseline = sync.offset_ns().unwrap();
        // Inject massive RTT spike with wildly wrong offset.
        let spiked = sync
            .record_exchange(500_000_000, 999_000_000, 1_000_000_000, 1_500_000_000)
            .unwrap();
        assert_eq!(spiked, baseline);
    }
}
