//! Monotonic time and drift-free fixed-step tick accumulator (`docs/logic/12-infrastructure.md` §12.2).

/// Simulation tick index (0-based within an epoch).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Tick(pub u64);

impl Tick {
    /// Returns the tick advanced by `delta` ticks (saturating).
    #[inline]
    pub const fn advance(self, delta: u64) -> Self {
        Self(self.0.saturating_add(delta))
    }
}

/// Duration expressed in simulation ticks (gameplay durations are always ticks, never floats).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct TickDuration(pub u64);

/// Monotonic timestamp in nanoseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct MonotonicNanos(pub u64);

impl MonotonicNanos {
    /// Converts seconds (finite, non-negative) into nanoseconds.
    pub fn from_secs_f64(secs: f64) -> Self {
        if !secs.is_finite() || secs <= 0.0 {
            return Self(0);
        }
        Self((secs * 1_000_000_000.0).round() as u64)
    }

    /// Saturating subtraction returning elapsed nanoseconds.
    #[inline]
    pub const fn saturating_sub(self, earlier: Self) -> u64 {
        self.0.saturating_sub(earlier.0)
    }
}

/// Outcome of advancing a [`FixedStepClock`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClockAdvance {
    /// Number of full simulation ticks to step this frame (clamped by `max_catch_up_ticks`).
    pub ticks_to_run: u32,
    /// Remainder interpolation fraction in `[0.0, 1.0)` for rendering/audio interpolation.
    pub alpha: f32,
    /// `true` if a negative or backward clock delta was detected and ignored.
    pub negative_delta_ignored: bool,
    /// `true` if elapsed time exceeded `suspension_threshold_ns` (caller should pause or resync).
    pub suspended_gap_detected: bool,
    /// Number of excess ticks dropped when catch-up clamping triggered.
    pub dropped_ticks: u64,
}

/// Drift-free fixed-step scheduler using integer scaled nanoseconds.
///
/// Multiplies monotonic elapsed nanoseconds by `tick_hz` and consumes `1_000_000_000`
/// units per tick, avoiding floating-point rounding drift of `1 / 60` s (`docs/logic/12-infrastructure.md` §12.2).
#[derive(Debug, Clone)]
pub struct FixedStepClock {
    tick_hz: u64,
    accum_scaled: u128,
    last_ns: Option<u64>,
    current_tick: Tick,
    max_catch_up_ticks: u32,
    suspension_threshold_ns: u64,
}

const NANOS_PER_SEC: u128 = 1_000_000_000;

impl FixedStepClock {
    /// Creates a new fixed-step clock (default RG Engine rate is 60 Hz, max catch-up 4 ticks).
    pub fn new(tick_hz: u64, max_catch_up_ticks: u32, suspension_threshold_ns: u64) -> Self {
        assert!(tick_hz > 0, "tick_hz must be positive");
        Self {
            tick_hz,
            accum_scaled: 0,
            last_ns: None,
            current_tick: Tick(0),
            max_catch_up_ticks: max_catch_up_ticks.max(1),
            suspension_threshold_ns,
        }
    }

    /// Standard RG Engine client clock: 60 Hz, max 4 catch-up ticks, 500 ms suspension threshold.
    pub fn default_client_60hz() -> Self {
        Self::new(60, 4, 500_000_000)
    }

    /// Configured simulation tick frequency in Hz.
    #[inline]
    pub const fn tick_hz(&self) -> u64 {
        self.tick_hz
    }

    /// Exact duration of one tick in nanoseconds (rounded down; accumulator uses exact scaled units).
    #[inline]
    pub const fn tick_interval_ns(&self) -> u64 {
        (NANOS_PER_SEC / self.tick_hz as u128) as u64
    }

    /// Current committed tick index.
    #[inline]
    pub const fn current_tick(&self) -> Tick {
        self.current_tick
    }

    /// Resets the monotonic wall-time anchor without advancing gameplay ticks (e.g., on resume from suspension).
    pub fn reset_anchor(&mut self, now: MonotonicNanos) {
        self.last_ns = Some(now.0);
        self.accum_scaled = 0;
    }

    /// Advances the clock to `now` and returns how many fixed ticks to execute.
    pub fn advance_to(&mut self, now: MonotonicNanos) -> ClockAdvance {
        let Some(prev) = self.last_ns else {
            self.last_ns = Some(now.0);
            return ClockAdvance {
                ticks_to_run: 0,
                alpha: 0.0,
                negative_delta_ignored: false,
                suspended_gap_detected: false,
                dropped_ticks: 0,
            };
        };

        if now.0 < prev {
            // Re-anchor safely without going backward.
            self.last_ns = Some(now.0);
            return ClockAdvance {
                ticks_to_run: 0,
                alpha: self.alpha(),
                negative_delta_ignored: true,
                suspended_gap_detected: false,
                dropped_ticks: 0,
            };
        }

        let delta_ns = now.0 - prev;
        self.last_ns = Some(now.0);

        if delta_ns >= self.suspension_threshold_ns {
            self.accum_scaled = 0;
            return ClockAdvance {
                ticks_to_run: 0,
                alpha: 0.0,
                negative_delta_ignored: false,
                suspended_gap_detected: true,
                dropped_ticks: 0,
            };
        }

        self.accum_scaled = self
            .accum_scaled
            .saturating_add(delta_ns as u128 * self.tick_hz as u128);

        let available_ticks = self.accum_scaled / NANOS_PER_SEC;
        let max_u128 = self.max_catch_up_ticks as u128;
        let (ticks_to_run, dropped_ticks) = if available_ticks > max_u128 {
            // Clamp catch-up and drop excess full ticks so simulation never runs an hour on resume.
            let dropped = (available_ticks - max_u128) as u64;
            self.accum_scaled %= NANOS_PER_SEC;
            (self.max_catch_up_ticks, dropped)
        } else {
            self.accum_scaled -= available_ticks * NANOS_PER_SEC;
            (available_ticks as u32, 0)
        };

        self.current_tick = self.current_tick.advance(ticks_to_run as u64);

        ClockAdvance {
            ticks_to_run,
            alpha: self.alpha(),
            negative_delta_ignored: false,
            suspended_gap_detected: false,
            dropped_ticks,
        }
    }

    /// Current interpolation fraction `[0.0, 1.0)`.
    #[inline]
    pub fn alpha(&self) -> f32 {
        (self.accum_scaled as f64 / NANOS_PER_SEC as f64) as f32
    }
}
