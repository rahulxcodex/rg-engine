//! Real-time safe, zero-allocation DSP primitives for **RG Engine**.
//!
//! Includes:
//! - [`OnePoleSmoother`]: relative-snapping parameter smoother preventing zipper noise and clicks.
//! - [`BiquadLowPass`]: Audio EQ Cookbook Direct Form I low-pass filter with full `NaN`/denormal
//!   sanitization.
//! - [`EqualPowerPanner`]: energy-preserving stereo panner (`L² + R² == 1`).
//! - [`BinauralPanner`]: smoothed headphone spatializer with single-buffer Hermite ITD delay,
//!   contralateral ILD head-shadow, and rear-hemisphere pinna darkening.
//! - [`EarlyReflections`]: power-of-two masked tapped delay line for distinct early room echoes.
//! - [`DiffuseReverb`]: damped stereo Freeverb-style comb + true flat-magnitude Schroeder allpass
//!   reverb with unconditional stability clamping and full `NaN`/denormal flushing.
//! - [`PeakLimiter`]: lookahead stereo peak limiter preventing hard transient clipping.

use core::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

const SPEED_OF_SOUND_MPS: f32 = 343.0;
const HEAD_RADIUS_M: f32 = 0.09;
const DENORMAL_FLUSH_THRESHOLD: f32 = 1e-20;
const FREEVERB_INPUT_SCALE: f32 = 0.015;
const ALLPASS_GAIN: f32 = 0.5;
const MAX_ROOM_SIZE: f32 = 0.94;
const MAX_DAMPING: f32 = 0.95;

#[inline]
pub(crate) fn sanitize_sample(x: f32) -> f32 {
    if x.is_finite() && x.abs() >= DENORMAL_FLUSH_THRESHOLD {
        x
    } else {
        0.0
    }
}

#[inline]
fn clamp_finite(v: f32, lo: f32, hi: f32, fallback: f32) -> f32 {
    if v.is_finite() {
        v.clamp(lo, hi)
    } else {
        fallback.clamp(lo, hi)
    }
}

/// Exponential one-pole parameter smoother preventing zipper noise on gain/door/pan changes.
#[derive(Debug, Clone, Copy)]
pub struct OnePoleSmoother {
    current: f32,
    target: f32,
    coeff: f32,
}

impl OnePoleSmoother {
    /// Creates a smoother initialized at `initial` with time constant `tau_ms`.
    pub fn new(initial: f32, tau_ms: f32, sample_rate: u32) -> Self {
        let safe_init = if initial.is_finite() { initial } else { 0.0 };
        let mut s = Self {
            current: safe_init,
            target: safe_init,
            coeff: 1.0,
        };
        s.set_time_constant_ms(tau_ms, sample_rate);
        s
    }

    /// Updates time constant for the given sample rate.
    pub fn set_time_constant_ms(&mut self, tau_ms: f32, sample_rate: u32) {
        let sr = sample_rate.max(1) as f32;
        let safe_tau = clamp_finite(tau_ms, 0.1, 60_000.0, 10.0);
        let tau_samples = safe_tau * 0.001 * sr;
        self.coeff = (-1.0 / tau_samples).exp();
    }

    /// Sets the target value to glide smoothly toward (ignores non-finite inputs).
    #[inline]
    pub fn set_target(&mut self, target: f32) {
        if target.is_finite() {
            self.target = target;
        }
    }

    /// Immediately jumps to `value` (ignores non-finite inputs).
    #[inline]
    pub fn snap(&mut self, value: f32) {
        if value.is_finite() {
            self.current = value;
            self.target = value;
        }
    }

    /// Immediately snaps `current` to the current `target`.
    #[inline]
    pub fn snap_to_target(&mut self) {
        self.current = self.target;
    }

    /// Advances by one sample and returns the smoothed value.
    #[inline]
    pub fn next_sample(&mut self) -> f32 {
        if !self.current.is_finite() {
            self.current = self.target;
            return self.current;
        }
        self.current = self.target + self.coeff * (self.current - self.target);
        let tol = 1e-6_f32 * self.target.abs().max(1.0);
        if (self.current - self.target).abs() <= tol {
            self.current = self.target;
        }
        self.current
    }

    /// Current smoothed value.
    #[inline]
    pub const fn current(&self) -> f32 {
        self.current
    }

    /// Current target value.
    #[inline]
    pub const fn target(&self) -> f32 {
        self.target
    }
}

/// Second-order Direct Form I low-pass filter (Audio EQ Cookbook) for occlusion and head shadow.
#[derive(Debug, Clone, Copy)]
pub struct BiquadLowPass {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
    sample_rate: f32,
    last_cutoff_hz: f32,
}

impl BiquadLowPass {
    /// Creates a Butterworth (`Q = 0.7071`) low-pass filter initialized at `cutoff_hz`.
    pub fn new(sample_rate: u32, cutoff_hz: f32) -> Self {
        let mut f = Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
            sample_rate: sample_rate.max(4_000) as f32,
            last_cutoff_hz: -1.0,
        };
        f.set_cutoff(cutoff_hz);
        f
    }

    /// Recomputes coefficients when cutoff changes meaningfully; ignores non-finite values safely.
    pub fn set_cutoff(&mut self, cutoff_hz: f32) {
        let nyquist = (self.sample_rate * 0.48).max(80.0);
        let fc = clamp_finite(cutoff_hz, 80.0, nyquist, nyquist);
        if (fc - self.last_cutoff_hz).abs() < 1.0 {
            return;
        }
        self.last_cutoff_hz = fc;
        let w0 = 2.0 * PI * fc / self.sample_rate;
        let (sin_w0, cos_w0) = w0.sin_cos();
        let alpha = sin_w0 / (2.0 * FRAC_1_SQRT_2);
        let inv_a0 = 1.0 / (1.0 + alpha);

        self.b0 = ((1.0 - cos_w0) * 0.5) * inv_a0;
        self.b1 = (1.0 - cos_w0) * inv_a0;
        self.b2 = self.b0;
        self.a1 = (-2.0 * cos_w0) * inv_a0;
        self.a2 = (1.0 - alpha) * inv_a0;
    }

    /// Filters one sample (Direct Form I, sanitized against `NaN`/`Inf` and denormals).
    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let x = sanitize_sample(x);
        let y = sanitize_sample(
            self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
                - self.a1 * self.y1
                - self.a2 * self.y2,
        );
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }

    /// Clears filter delay memory.
    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.x2 = 0.0;
        self.y1 = 0.0;
        self.y2 = 0.0;
    }
}

/// Equal-power stereo panner (`g_l² + g_r² == 1.0`).
#[derive(Debug, Clone, Copy)]
pub struct EqualPowerPanner;

impl EqualPowerPanner {
    /// Converts horizontal pan in `[-1.0, 1.0]` (`-1` = left, `0` = center, `+1` = right)
    /// into equal-power `(left_gain, right_gain)`. Non-finite inputs center safely.
    #[inline]
    pub fn gains(pan: f32) -> (f32, f32) {
        if !pan.is_finite() {
            return (FRAC_1_SQRT_2, FRAC_1_SQRT_2);
        }
        let u = (pan.clamp(-1.0, 1.0) + 1.0) * 0.5;
        let angle = u * FRAC_PI_2;
        (angle.cos(), angle.sin())
    }
}

/// Headphone binaural spatializer combining smoothed ITD fractional delay, contralateral ILD
/// head-shadow attenuation (retaining darkened far-ear signal so ITD remains audible at hard pan),
/// and rear-hemisphere pinna darkening.
#[derive(Debug, Clone)]
pub struct BinauralPanner {
    delay: Vec<f32>,
    mask: usize,
    write_idx: usize,
    sample_rate: f32,
    pan_smoother: OnePoleSmoother,
    itd_smoother: OnePoleSmoother,
    shadow_l_smoother: OnePoleSmoother,
    shadow_r_smoother: OnePoleSmoother,
    rear_smoother: OnePoleSmoother,
    rear_lpf_l: BiquadLowPass,
    rear_lpf_r: BiquadLowPass,
    head_shadow_l: BiquadLowPass,
    head_shadow_r: BiquadLowPass,
}

impl BinauralPanner {
    /// Pre-allocates a single mono delay line supporting up to ~2 ms ITD at `sample_rate`.
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(4_000);
        let len = ((sr as f32 * 0.002).ceil() as usize)
            .max(16)
            .next_power_of_two();
        let nyquist = (sr as f32 * 0.48).min(18_000.0);
        Self {
            delay: vec![0.0; len],
            mask: len - 1,
            write_idx: 0,
            sample_rate: sr as f32,
            pan_smoother: OnePoleSmoother::new(0.0, 6.0, sr),
            itd_smoother: OnePoleSmoother::new(0.0, 6.0, sr),
            shadow_l_smoother: OnePoleSmoother::new(nyquist, 8.0, sr),
            shadow_r_smoother: OnePoleSmoother::new(nyquist, 8.0, sr),
            rear_smoother: OnePoleSmoother::new(nyquist, 8.0, sr),
            rear_lpf_l: BiquadLowPass::new(sr, nyquist),
            rear_lpf_r: BiquadLowPass::new(sr, nyquist),
            head_shadow_l: BiquadLowPass::new(sr, nyquist),
            head_shadow_r: BiquadLowPass::new(sr, nyquist),
        }
    }

    fn compute_targets(
        &self,
        right_component: f32,
        forward_component: f32,
    ) -> (f32, f32, f32, f32, f32) {
        let pan = clamp_finite(right_component, -1.0, 1.0, 0.0);
        let fwd = clamp_finite(forward_component, -1.0, 1.0, 1.0);
        // Woodworth spherical-head ITD signed: >0 delays left ear (sound on right).
        let theta = pan.asin();
        let max_delay = (self.delay.len().saturating_sub(4)) as f32;
        let itd_sec = (HEAD_RADIUS_M / SPEED_OF_SOUND_MPS) * (theta.abs() + pan.abs());
        let itd_mag = (itd_sec * self.sample_rate).min(max_delay);
        let signed_itd = if pan >= 0.0 { itd_mag } else { -itd_mag };

        let max_fc = (self.sample_rate * 0.48).min(18_000.0);
        let far_l = (max_fc - pan.max(0.0) * (max_fc - 3_500.0).max(0.0)).max(80.0);
        let far_r = (max_fc - (-pan).max(0.0) * (max_fc - 3_500.0).max(0.0)).max(80.0);
        let rear_amt = (-fwd).clamp(0.0, 1.0);
        let rear_fc = (max_fc - rear_amt * (max_fc - 7_000.0).max(0.0)).max(80.0);
        (pan, signed_itd, far_l, far_r, rear_fc)
    }

    /// Sets smoothed direction targets in listener audio space (`+X` right, `+Z` ahead).
    pub fn set_direction(&mut self, right_component: f32, forward_component: f32) {
        let (pan, signed_itd, far_l, far_r, rear_fc) =
            self.compute_targets(right_component, forward_component);
        self.pan_smoother.set_target(pan);
        self.itd_smoother.set_target(signed_itd);
        self.shadow_l_smoother.set_target(far_l);
        self.shadow_r_smoother.set_target(far_r);
        self.rear_smoother.set_target(rear_fc);
        self.refresh_filters();
    }

    /// Immediately jumps direction and filter cutoffs (used when starting a voice so initial
    /// transients appear at the correct ear without sweeping from center).
    pub fn snap_direction(&mut self, right_component: f32, forward_component: f32) {
        let (pan, signed_itd, far_l, far_r, rear_fc) =
            self.compute_targets(right_component, forward_component);
        self.pan_smoother.snap(pan);
        self.itd_smoother.snap(signed_itd);
        self.shadow_l_smoother.snap(far_l);
        self.shadow_r_smoother.snap(far_r);
        self.rear_smoother.snap(rear_fc);
        self.head_shadow_l.set_cutoff(far_l);
        self.head_shadow_r.set_cutoff(far_r);
        self.rear_lpf_l.set_cutoff(rear_fc);
        self.rear_lpf_r.set_cutoff(rear_fc);
    }

    /// Updates direction targets and processes one mono sample into binaural stereo `(left, right)`.
    pub fn process(
        &mut self,
        mono: f32,
        right_component: f32,
        forward_component: f32,
    ) -> (f32, f32) {
        self.set_direction(right_component, forward_component);
        self.process_smoothed(mono)
    }

    /// Processes one mono sample using the smoothed direction state set by [`Self::set_direction`]
    /// or [`Self::snap_direction`]. Zero allocations; safe per sample.
    #[inline]
    pub fn process_smoothed(&mut self, mono: f32) -> (f32, f32) {
        let x = sanitize_sample(mono);
        let pan = self.pan_smoother.next_sample().clamp(-1.0, 1.0);
        let signed_itd = self.itd_smoother.next_sample();
        let fc_l = self.shadow_l_smoother.next_sample();
        let fc_r = self.shadow_r_smoother.next_sample();
        let fc_rear = self.rear_smoother.next_sample();
        self.head_shadow_l.set_cutoff(fc_l);
        self.head_shadow_r.set_cutoff(fc_r);
        self.rear_lpf_l.set_cutoff(fc_rear);
        self.rear_lpf_r.set_cutoff(fc_rear);

        // Preserve contralateral energy so ITD remains audible even at hard pan ±1.0.
        let (gl, gr) = EqualPowerPanner::gains(pan * 0.78);
        let max_delay = (self.delay.len().saturating_sub(5)) as f32;
        let (dl, dr) = if signed_itd >= 0.0 {
            (signed_itd.min(max_delay), 0.0)
        } else {
            (0.0, (-signed_itd).min(max_delay))
        };

        let w = self.write_idx;
        self.delay[w] = x;
        let read_l = Self::read_hermite(&self.delay, self.mask, w, dl);
        let read_r = Self::read_hermite(&self.delay, self.mask, w, dr);
        self.write_idx = (w + 1) & self.mask;

        let out_l = self.rear_lpf_l.process(self.head_shadow_l.process(read_l)) * gl;
        let out_r = self.rear_lpf_r.process(self.head_shadow_r.process(read_r)) * gr;
        (sanitize_sample(out_l), sanitize_sample(out_r))
    }

    /// Updates biquad filter coefficients from the smoothed cutoff targets.
    pub fn refresh_filters(&mut self) {
        self.head_shadow_l
            .set_cutoff(self.shadow_l_smoother.current());
        self.head_shadow_r
            .set_cutoff(self.shadow_r_smoother.current());
        let rc = self.rear_smoother.current();
        self.rear_lpf_l.set_cutoff(rc);
        self.rear_lpf_r.set_cutoff(rc);
    }

    #[inline]
    fn read_hermite(buf: &[f32], mask: usize, write_idx: usize, delay_samples: f32) -> f32 {
        // Add a 1-sample causal base delay so all 4 Hermite taps (`i0..=i3`) stay within
        // `[write_idx - base_d - 2, write_idx]` and never wrap into the oldest pre-overwrite slot.
        let delayed = delay_samples.max(0.0) + 1.0;
        let base_d = delayed.floor() as usize;
        let t = delayed - base_d as f32;
        let i1 = write_idx.wrapping_sub(base_d) & mask;
        let i0 = i1.wrapping_add(1) & mask;
        let i2 = i1.wrapping_sub(1) & mask;
        let i3 = i1.wrapping_sub(2) & mask;
        let y0 = buf[i0];
        let y1 = buf[i1];
        let y2 = buf[i2];
        let y3 = buf[i3];
        let c0 = y1;
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * t + c2) * t + c1) * t + c0
    }

    /// Clears delay line, resets `write_idx`, filters, and snaps smoothers to front center.
    pub fn reset(&mut self) {
        self.delay.fill(0.0);
        self.write_idx = 0;
        self.rear_lpf_l.reset();
        self.rear_lpf_r.reset();
        self.head_shadow_l.reset();
        self.head_shadow_r.reset();
        self.snap_direction(0.0, 1.0);
    }
}

/// Room acoustic preset controlling early reflection gains, feedback, and damping.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReverbPreset {
    /// Comb filter feedback (`0.0..=0.94`).
    pub room_size: f32,
    /// High-frequency damping inside comb feedback (`0.0..=0.95`).
    pub damping: f32,
    /// Wet diffuse mix level (`0.0..=1.0`).
    pub wet: f32,
    /// Early reflection send gain (`0.0..=1.0`).
    pub early_gain: f32,
}

impl ReverbPreset {
    /// Open outdoor courtyard (short subtle slapback, minimal diffuse tail).
    pub const OUTDOOR: Self = Self {
        room_size: 0.35,
        damping: 0.65,
        wet: 0.08,
        early_gain: 0.12,
    };
    /// Small concrete room (tight echo, crisp reflections).
    pub const SMALL_ROOM: Self = Self {
        room_size: 0.62,
        damping: 0.42,
        wet: 0.22,
        early_gain: 0.25,
    };
    /// Industrial workshop (medium metallic decay).
    pub const WORKSHOP: Self = Self {
        room_size: 0.76,
        damping: 0.28,
        wet: 0.30,
        early_gain: 0.32,
    };
    /// Large concrete hall / transit bay.
    pub const HALL: Self = Self {
        room_size: 0.88,
        damping: 0.22,
        wet: 0.38,
        early_gain: 0.35,
    };
}

/// Short tapped delay line simulating distinct early room echoes using bitmask wrap.
#[derive(Debug, Clone)]
pub struct EarlyReflections {
    buffer: Vec<f32>,
    mask: usize,
    write_idx: usize,
    taps_l: [usize; 4],
    taps_r: [usize; 4],
    gains: [f32; 4],
}

impl EarlyReflections {
    /// Allocates a power-of-two early-reflection line scaled to `sample_rate`.
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(4_000) as f32;
        let len = ((sr * 0.12).ceil() as usize).max(64).next_power_of_two();
        let ms = |t: f32| ((sr * t * 0.001) as usize).min(len - 1);
        Self {
            buffer: vec![0.0; len],
            mask: len - 1,
            write_idx: 0,
            taps_l: [ms(11.3), ms(23.7), ms(37.1), ms(53.9)],
            taps_r: [ms(14.1), ms(27.9), ms(41.3), ms(61.7)],
            gains: [0.42, 0.31, 0.22, 0.14],
        }
    }

    /// Processes one mono send sample into stereo early reflections (sanitized, mask-wrapped).
    #[inline]
    pub fn process(&mut self, input: f32) -> (f32, f32) {
        let x = sanitize_sample(input);
        let w = self.write_idx;
        let mask = self.mask;
        self.buffer[w] = x;
        let mut l = 0.0_f32;
        let mut r = 0.0_f32;
        for i in 0..4 {
            let il = w.wrapping_sub(self.taps_l[i]) & mask;
            let ir = w.wrapping_sub(self.taps_r[i]) & mask;
            l += self.buffer[il] * self.gains[i];
            r += self.buffer[ir] * self.gains[i];
        }
        self.write_idx = (w + 1) & mask;
        (sanitize_sample(l), sanitize_sample(r))
    }

    /// Clears delay memory and resets the write pointer.
    pub fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.write_idx = 0;
    }
}

#[derive(Debug, Clone)]
struct CombFilter {
    buf: Vec<f32>,
    idx: usize,
    filter_store: f32,
}

impl CombFilter {
    fn new(len: usize) -> Self {
        Self {
            buf: vec![0.0; len.max(8)],
            idx: 0,
            filter_store: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, input: f32, feedback: f32, damp: f32) -> f32 {
        let x = sanitize_sample(input);
        let out = sanitize_sample(self.buf[self.idx]);
        self.filter_store = sanitize_sample(out * (1.0 - damp) + self.filter_store * damp);
        self.buf[self.idx] = sanitize_sample(x + self.filter_store * feedback);
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }

    fn reset(&mut self) {
        self.buf.fill(0.0);
        self.idx = 0;
        self.filter_store = 0.0;
    }
}

/// True flat-magnitude Schroeder allpass filter (`|H(e^{jw})| == 1.0` for all frequencies).
#[derive(Debug, Clone)]
pub(crate) struct AllPassFilter {
    buf: Vec<f32>,
    idx: usize,
}

impl AllPassFilter {
    pub(crate) fn new(len: usize) -> Self {
        Self {
            buf: vec![0.0; len.max(8)],
            idx: 0,
        }
    }

    #[inline]
    pub(crate) fn process(&mut self, input: f32) -> f32 {
        let x = sanitize_sample(input);
        let buf_out = sanitize_sample(self.buf[self.idx]);
        // Exact unit-magnitude Schroeder topology:
        // w[n] = x[n] + g * w[n - D], y[n] = -g * w[n] + w[n - D]
        let w = sanitize_sample(x + ALLPASS_GAIN * buf_out);
        let out = sanitize_sample(-ALLPASS_GAIN * w + buf_out);
        self.buf[self.idx] = w;
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }

    fn reset(&mut self) {
        self.buf.fill(0.0);
        self.idx = 0;
    }
}

/// Stereo Freeverb-style damped comb + flat-magnitude Schroeder allpass reverb with smoothed
/// room transitions and complete `NaN`/denormal sanitization.
#[derive(Debug, Clone)]
pub struct DiffuseReverb {
    early: EarlyReflections,
    combs_l: [CombFilter; 4],
    combs_r: [CombFilter; 4],
    allpass_l: [AllPassFilter; 2],
    allpass_r: [AllPassFilter; 2],
    room_size: OnePoleSmoother,
    damping: OnePoleSmoother,
    wet: OnePoleSmoother,
    early_gain: OnePoleSmoother,
}

impl DiffuseReverb {
    /// Allocates a stereo diffuse reverb tuned for `sample_rate` (Freeverb primes scaled from 44.1 kHz).
    pub fn new(sample_rate: u32, initial: ReverbPreset) -> Self {
        let sr = sample_rate.max(4_000);
        let scale = sr as f32 / 44_100.0;
        let sc = |n: usize| ((n as f32 * scale).round() as usize).max(16);
        let spread = 23usize;
        Self {
            early: EarlyReflections::new(sr),
            combs_l: [
                CombFilter::new(sc(1116)),
                CombFilter::new(sc(1188)),
                CombFilter::new(sc(1277)),
                CombFilter::new(sc(1356)),
            ],
            combs_r: [
                CombFilter::new(sc(1116 + spread)),
                CombFilter::new(sc(1188 + spread)),
                CombFilter::new(sc(1277 + spread)),
                CombFilter::new(sc(1356 + spread)),
            ],
            allpass_l: [AllPassFilter::new(sc(556)), AllPassFilter::new(sc(441))],
            allpass_r: [
                AllPassFilter::new(sc(556 + spread)),
                AllPassFilter::new(sc(441 + spread)),
            ],
            room_size: OnePoleSmoother::new(
                clamp_finite(initial.room_size, 0.0, MAX_ROOM_SIZE, 0.62),
                80.0,
                sr,
            ),
            damping: OnePoleSmoother::new(
                clamp_finite(initial.damping, 0.0, MAX_DAMPING, 0.42),
                80.0,
                sr,
            ),
            wet: OnePoleSmoother::new(clamp_finite(initial.wet, 0.0, 1.0, 0.22), 80.0, sr),
            early_gain: OnePoleSmoother::new(
                clamp_finite(initial.early_gain, 0.0, 1.0, 0.25),
                80.0,
                sr,
            ),
        }
    }

    /// Smoothly blends toward a new room preset across boundaries without clicks.
    pub fn set_preset(&mut self, preset: ReverbPreset) {
        self.room_size
            .set_target(clamp_finite(preset.room_size, 0.0, MAX_ROOM_SIZE, 0.62));
        self.damping
            .set_target(clamp_finite(preset.damping, 0.0, MAX_DAMPING, 0.42));
        self.wet
            .set_target(clamp_finite(preset.wet, 0.0, 1.0, 0.22));
        self.early_gain
            .set_target(clamp_finite(preset.early_gain, 0.0, 1.0, 0.25));
    }

    /// Processes a mono reverb send sample into stereo `(wet_l, wet_r)`.
    #[inline]
    pub fn process_mono(&mut self, send: f32) -> (f32, f32) {
        let send = sanitize_sample(send);
        let fb = self.room_size.next_sample().clamp(0.0, MAX_ROOM_SIZE);
        let damp = self.damping.next_sample().clamp(0.0, MAX_DAMPING);
        let wet = self.wet.next_sample().clamp(0.0, 1.0);
        let eg = self.early_gain.next_sample().clamp(0.0, 1.0);

        let (el, er) = self.early.process(send);
        // Matches Jezar's Freeverb fixed input scaling to prevent sustained-tone overdrive.
        let scaled = send * FREEVERB_INPUT_SCALE;
        let mut sum_l = 0.0_f32;
        let mut sum_r = 0.0_f32;
        for i in 0..4 {
            sum_l += self.combs_l[i].process(scaled, fb, damp);
            sum_r += self.combs_r[i].process(scaled, fb, damp);
        }
        let mut diff_l = sum_l;
        let mut diff_r = sum_r;
        for i in 0..2 {
            diff_l = self.allpass_l[i].process(diff_l);
            diff_r = self.allpass_r[i].process(diff_r);
        }
        (
            sanitize_sample(el * eg + diff_l * wet),
            sanitize_sample(er * eg + diff_r * wet),
        )
    }

    /// Clears all delay memories and snaps smoothers to their current target preset.
    pub fn reset(&mut self) {
        self.early.reset();
        for c in &mut self.combs_l {
            c.reset();
        }
        for c in &mut self.combs_r {
            c.reset();
        }
        for a in &mut self.allpass_l {
            a.reset();
        }
        for a in &mut self.allpass_r {
            a.reset();
        }
        self.room_size.snap_to_target();
        self.damping.snap_to_target();
        self.wet.snap_to_target();
        self.early_gain.snap_to_target();
    }
}

/// Short-lookahead stereo peak limiter with soft-knee safety guard preventing hard transient steps.
#[derive(Debug, Clone)]
pub struct PeakLimiter {
    delay_l: Vec<f32>,
    delay_r: Vec<f32>,
    idx: usize,
    ceiling: f32,
    envelope: f32,
    attack_coeff: f32,
    release_coeff: f32,
}

impl PeakLimiter {
    /// Creates a limiter with linear ceiling (e.g., `0.944` ≈ `-0.5 dBFS`) and pre-allocated
    /// `1.0 ms` lookahead delay buffer.
    pub fn new(sample_rate: u32, ceiling_linear: f32, release_ms: f32) -> Self {
        let sr = sample_rate.max(4_000) as f32;
        let lookahead = ((sr * 0.001).round() as usize).max(8);
        let safe_release = clamp_finite(release_ms, 5.0, 2_000.0, 75.0);
        // Attack time constant is 1/4 of lookahead so transients reach ~98% attenuation on arrival.
        let attack_samples = (lookahead as f32 * 0.25).max(1.0);
        Self {
            delay_l: vec![0.0; lookahead],
            delay_r: vec![0.0; lookahead],
            idx: 0,
            ceiling: clamp_finite(ceiling_linear, 0.1, 1.0, 0.944),
            envelope: 0.0,
            attack_coeff: (-1.0 / attack_samples).exp(),
            release_coeff: (-1.0 / (safe_release * 0.001 * sr)).exp(),
        }
    }

    /// Limits one stereo sample pair `(l, r)` without allocating.
    #[inline]
    pub fn process_stereo(&mut self, l: f32, r: f32) -> (f32, f32) {
        let sl = sanitize_sample(l);
        let sr = sanitize_sample(r);

        let dl = self.delay_l[self.idx];
        let dr = self.delay_r[self.idx];
        self.delay_l[self.idx] = sl;
        self.delay_r[self.idx] = sr;
        self.idx += 1;
        if self.idx >= self.delay_l.len() {
            self.idx = 0;
        }

        let mut window_peak = sl.abs().max(sr.abs());
        for (&bl, &br) in self.delay_l.iter().zip(self.delay_r.iter()) {
            window_peak = window_peak.max(bl.abs().max(br.abs()));
        }
        let peak = window_peak;
        if !self.envelope.is_finite() {
            self.envelope = 0.0;
        }
        let coeff = if peak > self.envelope {
            self.attack_coeff
        } else {
            self.release_coeff
        };
        self.envelope = peak + coeff * (self.envelope - peak);
        if self.envelope < DENORMAL_FLUSH_THRESHOLD {
            self.envelope = 0.0;
        }

        let gain = if self.envelope > self.ceiling {
            self.ceiling / self.envelope
        } else {
            1.0
        };
        let ol = sanitize_sample(Self::soft_clamp(dl * gain, self.ceiling));
        let or = sanitize_sample(Self::soft_clamp(dr * gain, self.ceiling));
        (ol, or)
    }

    #[inline]
    fn soft_clamp(x: f32, ceiling: f32) -> f32 {
        let knee = ceiling * 0.95;
        let mag = x.abs();
        if mag <= knee {
            return x;
        }
        let headroom = (ceiling - knee).max(1e-6);
        let excess = (mag - knee) / headroom;
        let shaped = knee + headroom * excess.tanh();
        shaped.min(ceiling).copysign(x)
    }

    /// Lookahead latency in frames.
    #[inline]
    pub fn lookahead_frames(&self) -> usize {
        self.delay_l.len()
    }

    /// Clears lookahead memory and envelope state.
    pub fn reset(&mut self) {
        self.delay_l.fill(0.0);
        self.delay_r.fill(0.0);
        self.idx = 0;
        self.envelope = 0.0;
    }
}

/// Parametric distance attenuation curve with smooth cosine fade-to-zero taper near `max_range_m`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AttenuationCurve {
    /// Physically inspired `r_ref / max(d, r_ref)` rolloff.
    InverseSquare,
    /// Linear rolloff from `r_ref` to `max_range_m`.
    Linear,
    /// Logarithmic curve.
    Logarithmic,
    /// Smooth cubic Hermite S-curve.
    SCurve,
}

impl AttenuationCurve {
    /// Evaluates smooth attenuation gain in `[0.0, 1.0]` with no hard pop at `max_range_m`.
    pub fn gain(self, distance_m: f32, ref_dist_m: f32, max_range_m: f32) -> f32 {
        if !distance_m.is_finite() || !ref_dist_m.is_finite() || !max_range_m.is_finite() {
            return 0.0;
        }
        let r_ref = ref_dist_m.max(0.01);
        let r_max = max_range_m.max(r_ref + 0.01);
        if distance_m >= r_max {
            return 0.0;
        }
        let d = distance_m.max(r_ref);
        let u = ((d - r_ref) / (r_max - r_ref)).clamp(0.0, 1.0);
        let raw = match self {
            Self::InverseSquare => r_ref / d,
            Self::Linear => 1.0 - u,
            Self::Logarithmic => (1.0 - (1.0 + 9.0 * u).ln() / 10.0_f32.ln()).max(0.0),
            Self::SCurve => 1.0 - (3.0 * u * u - 2.0 * u * u * u),
        };
        let fade_start = 0.85;
        let taper = if u <= fade_start {
            1.0
        } else {
            let t = (u - fade_start) / (1.0 - fade_start);
            0.5 * (1.0 + (core::f32::consts::PI * t).cos())
        };
        (raw * taper).clamp(0.0, 1.0)
    }
}

/// Computes a clamped Doppler pitch multiplier from radial relative velocity.
pub fn doppler_ratio(
    source_vel: [f32; 3],
    listener_vel: [f32; 3],
    dir_source_to_listener: [f32; 3],
    max_ratio: f32,
) -> f32 {
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let len_sq = dot(dir_source_to_listener, dir_source_to_listener);
    if !len_sq.is_finite() || len_sq <= 1e-8 {
        return 1.0;
    }
    let inv = len_sq.sqrt().recip();
    let d = [
        dir_source_to_listener[0] * inv,
        dir_source_to_listener[1] * inv,
        dir_source_to_listener[2] * inv,
    ];
    let v_s = dot(source_vel, d).clamp(-SPEED_OF_SOUND_MPS * 0.5, SPEED_OF_SOUND_MPS * 0.5);
    let v_l = dot(listener_vel, d).clamp(-SPEED_OF_SOUND_MPS * 0.5, SPEED_OF_SOUND_MPS * 0.5);
    let limit = max_ratio.clamp(1.0, 4.0);
    ((SPEED_OF_SOUND_MPS - v_l) / (SPEED_OF_SOUND_MPS - v_s)).clamp(1.0 / limit, limit)
}

/// Soft-knee stereo bus compressor with makeup gain and gain-reduction metering.
#[derive(Debug, Clone)]
pub struct BusCompressor {
    threshold_db: f32,
    ratio: f32,
    knee_db: f32,
    makeup_linear: f32,
    attack_coeff: f32,
    release_coeff: f32,
    envelope_db: f32,
    last_gr_db: f32,
}

impl BusCompressor {
    /// Creates a bus compressor configured for `sample_rate`.
    pub fn new(
        sample_rate: u32,
        threshold_db: f32,
        ratio: f32,
        knee_db: f32,
        attack_ms: f32,
        release_ms: f32,
        makeup_db: f32,
    ) -> Self {
        let sr = sample_rate.max(4_000) as f32;
        Self {
            threshold_db: clamp_finite(threshold_db, -60.0, 0.0, -18.0),
            ratio: clamp_finite(ratio, 1.0, 20.0, 4.0),
            knee_db: clamp_finite(knee_db, 0.0, 24.0, 6.0),
            makeup_linear: 10.0_f32.powf(clamp_finite(makeup_db, -12.0, 24.0, 0.0) / 20.0),
            attack_coeff: (-1.0 / (clamp_finite(attack_ms, 0.5, 500.0, 10.0) * 0.001 * sr)).exp(),
            release_coeff: (-1.0 / (clamp_finite(release_ms, 5.0, 2_000.0, 120.0) * 0.001 * sr))
                .exp(),
            envelope_db: -96.0,
            last_gr_db: 0.0,
        }
    }

    /// Compresses one stereo pair `(l, r)` in-place without allocating.
    pub fn process_stereo(&mut self, l: f32, r: f32) -> (f32, f32) {
        let peak = sanitize_sample(l)
            .abs()
            .max(sanitize_sample(r).abs())
            .max(1e-5);
        let in_db = 20.0 * peak.log10();
        let over = in_db - self.threshold_db;
        let half_knee = self.knee_db * 0.5;
        let target_gr = if over <= -half_knee {
            0.0
        } else if over >= half_knee {
            over * (1.0 / self.ratio - 1.0)
        } else {
            let x = over + half_knee;
            ((1.0 / self.ratio - 1.0) * x * x) / (2.0 * self.knee_db.max(1e-4))
        };
        let coeff = if target_gr < self.last_gr_db {
            self.attack_coeff
        } else {
            self.release_coeff
        };
        self.last_gr_db = target_gr + coeff * (self.last_gr_db - target_gr);
        self.envelope_db = in_db;
        let gain = 10.0_f32.powf(self.last_gr_db / 20.0) * self.makeup_linear;
        (sanitize_sample(l * gain), sanitize_sample(r * gain))
    }

    /// Returns the most recent applied gain reduction in dB (`<= 0.0`).
    pub const fn gain_reduction_db(&self) -> f32 {
        self.last_gr_db
    }
}

/// 8×8 Householder Feedback Delay Network (FDN) reverb parameterized by room volume and RT60.
#[derive(Debug, Clone)]
pub struct FdnReverb {
    lines: [Vec<f32>; 8],
    cursors: [usize; 8],
    lp_state: [f32; 8],
    gains: [f32; 8],
    damp: f32,
}

impl FdnReverb {
    const BASE_PRIMES_48K: [usize; 8] = [673, 761, 887, 1019, 1181, 1361, 1559, 1787];

    /// Builds an 8-line Householder FDN tuned to `sample_rate`, `rt60_sec`, and room scale.
    pub fn new(sample_rate: u32, room_scale: f32, rt60_sec: f32, damping: f32) -> Self {
        let sr_ratio = sample_rate.max(8_000) as f32 / 48_000.0;
        let scale = clamp_finite(room_scale, 0.35, 3.0, 1.0);
        let lines = core::array::from_fn(|i| {
            let len =
                ((Self::BASE_PRIMES_48K[i] as f32 * sr_ratio * scale).round() as usize).max(16);
            vec![0.0; len]
        });
        let mut reverb = Self {
            lines,
            cursors: [0; 8],
            lp_state: [0.0; 8],
            gains: [0.5; 8],
            damp: clamp_finite(damping, 0.0, 0.92, 0.35),
        };
        reverb.set_rt60(sample_rate, rt60_sec, damping);
        reverb
    }

    /// Recomputes per-line feedback gains `10^(-3 * delay_sec / rt60)` for target decay time.
    pub fn set_rt60(&mut self, sample_rate: u32, rt60_sec: f32, damping: f32) {
        let sr = sample_rate.max(8_000) as f32;
        let rt60 = clamp_finite(rt60_sec, 0.15, 12.0, 1.2);
        self.damp = clamp_finite(damping, 0.0, 0.92, 0.35);
        for (i, line) in self.lines.iter().enumerate() {
            let delay_sec = line.len() as f32 / sr;
            self.gains[i] = 10.0_f32.powf(-3.0 * delay_sec / rt60).clamp(0.0, 0.97);
        }
    }

    /// Processes a stereo input sample pair into decorrelated diffuse stereo reverb output.
    pub fn process_stereo(&mut self, l: f32, r: f32) -> (f32, f32) {
        let mono = 0.5 * (sanitize_sample(l) + sanitize_sample(r));
        let mut y = [0.0_f32; 8];
        let mut sum = 0.0_f32;
        for i in 0..8 {
            let raw = self.lines[i][self.cursors[i]];
            let filt = raw * (1.0 - self.damp) + self.lp_state[i] * self.damp;
            self.lp_state[i] = if filt.abs() < DENORMAL_FLUSH_THRESHOLD {
                0.0
            } else {
                filt
            };
            let scaled = self.lp_state[i] * self.gains[i];
            y[i] = scaled;
            sum += scaled;
        }
        // Energy-preserving Householder matrix: H = I - (2/N) * 1 * 1^T.
        let coeff = sum * (2.0 / 8.0);
        for i in 0..8 {
            let sign = if i & 1 == 0 { 1.0 } else { -1.0 };
            let next_in = sanitize_sample(y[i] - coeff + mono * 0.25 * sign);
            self.lines[i][self.cursors[i]] = next_in;
            self.cursors[i] += 1;
            if self.cursors[i] >= self.lines[i].len() {
                self.cursors[i] = 0;
            }
        }
        let out_l = (y[0] + y[2] + y[4] + y[6]) * 0.35;
        let out_r = (y[1] + y[3] + y[5] + y[7]) * 0.35;
        (sanitize_sample(out_l), sanitize_sample(out_r))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allpass_has_flat_magnitude_response() {
        for freq in [120.0_f32, 440.0, 1_000.0, 6_000.0] {
            let mut ap = AllPassFilter::new(241);
            let sr = 48_000.0_f32;
            let mut in_pow = 0.0_f64;
            let mut out_pow = 0.0_f64;
            for n in 0..8_000 {
                let x = (2.0 * PI * freq * n as f32 / sr).sin();
                let y = ap.process(x);
                if n >= 2_000 {
                    in_pow += (x * x) as f64;
                    out_pow += (y * y) as f64;
                }
            }
            let ratio = (out_pow / in_pow).sqrt();
            assert!((ratio - 1.0).abs() < 0.02, "freq={freq} ratio={ratio}");
        }
    }
}
