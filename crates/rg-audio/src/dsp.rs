//! Real-time safe, zero-allocation DSP primitives for **RG Engine** (`docs/logic/03-audio.md` §03.3).
//!
//! Includes:
//! - [`OnePoleSmoother`]: eliminates clicks and zipper noise on gain/cutoff/door transitions.
//! - [`BiquadLowPass`]: Audio EQ Cookbook Direct Form I low-pass filter with denormal protection.
//! - [`EqualPowerPanner`]: energy-preserving stereo panner (`L² + R² == 1`).
//! - [`BinauralPanner`]: headphone spatializer with ITD fractional delay, ILD head-shadow, and
//!   front-back pinna darkening cue.
//! - [`EarlyReflections`]: short tapped delay line for distinct room echoes.
//! - [`DiffuseReverb`]: Schroeder/Freeverb-inspired damped stereo comb + allpass reverb with
//!   unconditional feedback stability clamping and denormal guard.
//! - [`PeakLimiter`]: fast-attack, smooth-release peak limiter protecting the master bus.

use core::f32::consts::FRAC_PI_2;

const DENORMAL_GUARD: f32 = 1e-24;
const SPEED_OF_SOUND_MPS: f32 = 343.0;
const HEAD_RADIUS_M: f32 = 0.09; // ~0.26 ms to 0.7 ms max ITD depending on Woodworth formula

/// Exponential one-pole parameter smoother preventing zipper noise on gain/door changes.
#[derive(Debug, Clone, Copy)]
pub struct OnePoleSmoother {
    current: f32,
    target: f32,
    coeff: f32,
}

impl OnePoleSmoother {
    /// Creates a smoother initialized at `initial` with time constant `tau_ms` (e.g., `15.0` ms).
    pub fn new(initial: f32, tau_ms: f32, sample_rate: u32) -> Self {
        let mut s = Self {
            current: initial,
            target: initial,
            coeff: 1.0,
        };
        s.set_time_constant_ms(tau_ms, sample_rate);
        s
    }

    /// Updates time constant for the given sample rate.
    pub fn set_time_constant_ms(&mut self, tau_ms: f32, sample_rate: u32) {
        let sr = sample_rate.max(1) as f32;
        let tau_samples = (tau_ms.max(0.1) * 0.001) * sr;
        self.coeff = (-1.0 / tau_samples).exp();
    }

    /// Sets the target value to glide smoothly toward.
    #[inline]
    pub fn set_target(&mut self, target: f32) {
        if target.is_finite() {
            self.target = target;
        }
    }

    /// Immediately jumps to `value` (used on hard reset / initialization).
    #[inline]
    pub fn snap(&mut self, value: f32) {
        if value.is_finite() {
            self.current = value;
            self.target = value;
        }
    }

    /// Advances by one sample and returns the smoothed value.
    #[inline]
    pub fn next_sample(&mut self) -> f32 {
        self.current = self.target + self.coeff * (self.current - self.target);
        if (self.current - self.target).abs() < 1e-6 {
            self.current = self.target;
        }
        self.current
    }

    /// Current smoothed value.
    #[inline]
    pub const fn current(&self) -> f32 {
        self.current
    }
}

/// Second-order Direct Form I low-pass filter (Audio EQ Cookbook) for occlusion & head shadow.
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

    /// Recomputes coefficients only when cutoff changes meaningfully (safe to call per control block).
    pub fn set_cutoff(&mut self, cutoff_hz: f32) {
        let nyquist = self.sample_rate * 0.48;
        let fc = cutoff_hz.clamp(80.0, nyquist);
        if (fc - self.last_cutoff_hz).abs() < 1.0 {
            return;
        }
        self.last_cutoff_hz = fc;
        let w0 = 2.0 * core::f32::consts::PI * fc / self.sample_rate;
        let (sin_w0, cos_w0) = w0.sin_cos();
        let q = core::f32::consts::FRAC_1_SQRT_2;
        let alpha = sin_w0 / (2.0 * q);
        let inv_a0 = 1.0 / (1.0 + alpha);

        self.b0 = ((1.0 - cos_w0) * 0.5) * inv_a0;
        self.b1 = (1.0 - cos_w0) * inv_a0;
        self.b2 = self.b0;
        self.a1 = (-2.0 * cos_w0) * inv_a0;
        self.a2 = (1.0 - alpha) * inv_a0;
    }

    /// Filters one sample (Direct Form I, denormal-safe).
    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2
            + DENORMAL_GUARD;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = if y.is_finite() { y } else { 0.0 };
        self.y1
    }

    /// Resets filter delay memory.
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
    /// Converts horizontal pan in `[-1.0, 1.0]` (`-1` = hard left, `0` = center, `+1` = hard right)
    /// into equal-power `(left_gain, right_gain)`.
    #[inline]
    pub fn gains(pan: f32) -> (f32, f32) {
        let u = (pan.clamp(-1.0, 1.0) + 1.0) * 0.5;
        let angle = u * FRAC_PI_2;
        (angle.cos(), angle.sin())
    }
}

/// Headphone binaural spatializer combining ITD delay, ILD head-shadow attenuation,
/// and subtle rear-hemisphere darkening (`docs/systems/03-audio.md` step 3).
#[derive(Debug, Clone)]
pub struct BinauralPanner {
    delay_l: Vec<f32>,
    delay_r: Vec<f32>,
    write_idx: usize,
    sample_rate: f32,
    rear_lpf_l: BiquadLowPass,
    rear_lpf_r: BiquadLowPass,
    head_shadow_l: BiquadLowPass,
    head_shadow_r: BiquadLowPass,
}

impl BinauralPanner {
    /// Creates a binaural spatializer pre-allocated for up to 1.5 ms ITD at `sample_rate`.
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(4_000);
        let len = ((sr as f32 * 0.002).ceil() as usize).max(16).next_power_of_two();
        Self {
            delay_l: vec![0.0; len],
            delay_r: vec![0.0; len],
            write_idx: 0,
            sample_rate: sr as f32,
            rear_lpf_l: BiquadLowPass::new(sr, 18_000.0),
            rear_lpf_r: BiquadLowPass::new(sr, 18_000.0),
            head_shadow_l: BiquadLowPass::new(sr, 18_000.0),
            head_shadow_r: BiquadLowPass::new(sr, 18_000.0),
        }
    }

    /// Processes one mono sample given unit direction in listener space `(x=right, z=forward)`.
    /// Returns stereo `(left, right)` without allocating.
    pub fn process(&mut self, mono: f32, right_component: f32, forward_component: f32) -> (f32, f32) {
        let pan = right_component.clamp(-1.0, 1.0);
        let (gl, gr) = EqualPowerPanner::gains(pan);

        // Woodworth spherical-head ITD approximation: `(r / c) * (|sin(theta)| + |theta|)`.
        let theta = pan.asin();
        let itd_sec = (HEAD_RADIUS_M / SPEED_OF_SOUND_MPS) * (theta.abs() + pan.abs());
        let itd_samples = (itd_sec * self.sample_rate).min((self.delay_l.len() - 4) as f32);

        let (dl, dr) = if pan >= 0.0 {
            (itd_samples, 0.0) // Sound on right reaches left ear later
        } else {
            (0.0, itd_samples)
        };

        let mask = self.delay_l.len() - 1;
        let w = self.write_idx;
        self.delay_l[w] = mono;
        self.delay_r[w] = mono;

        let read_l = Self::read_frac(&self.delay_l, mask, w, dl);
        let read_r = Self::read_frac(&self.delay_r, mask, w, dr);
        self.write_idx = (w + 1) & mask;

        // Head-shadow LPF attenuates highs on the shadowed contralateral ear.
        let far_l_cutoff = 18_000.0 - pan.max(0.0) * 14_500.0;
        let far_r_cutoff = 18_000.0 - (-pan).max(0.0) * 14_500.0;
        self.head_shadow_l.set_cutoff(far_l_cutoff);
        self.head_shadow_r.set_cutoff(far_r_cutoff);

        // Front-back pinna darkening for sounds behind listener (`forward_component < 0`).
        let rear_amount = (-forward_component).clamp(0.0, 1.0);
        let rear_cutoff = 18_000.0 - rear_amount * 11_000.0;
        self.rear_lpf_l.set_cutoff(rear_cutoff);
        self.rear_lpf_r.set_cutoff(rear_cutoff);

        let out_l = self.rear_lpf_l.process(self.head_shadow_l.process(read_l)) * gl;
        let out_r = self.rear_lpf_r.process(self.head_shadow_r.process(read_r)) * gr;
        (out_l, out_r)
    }

    #[inline]
    fn read_frac(buf: &[f32], mask: usize, write_idx: usize, delay_samples: f32) -> f32 {
        let base_d = delay_samples.floor() as usize;
        let frac = delay_samples - base_d as f32;
        let i0 = write_idx.wrapping_sub(base_d) & mask;
        let i1 = i0.wrapping_sub(1) & mask;
        buf[i0] + (buf[i1] - buf[i0]) * frac
    }

    /// Resets delay lines and filter states.
    pub fn reset(&mut self) {
        self.delay_l.fill(0.0);
        self.delay_r.fill(0.0);
        self.rear_lpf_l.reset();
        self.rear_lpf_r.reset();
        self.head_shadow_l.reset();
        self.head_shadow_r.reset();
    }
}

/// Room acoustic preset controlling early reflection delays, feedback, and damping.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReverbPreset {
    /// Comb filter feedback (`0.0..=0.95`).
    pub room_size: f32,
    /// High-frequency damping inside comb feedback (`0.0..=0.95`).
    pub damping: f32,
    /// Wet mix level (`0.0..=1.0`).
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

/// Short tapped delay line simulating distinct early room echoes (`docs/logic/03-audio.md` §03.3).
#[derive(Debug, Clone)]
pub struct EarlyReflections {
    buffer: Vec<f32>,
    write_idx: usize,
    taps_l: [usize; 4],
    taps_r: [usize; 4],
    gains: [f32; 4],
}

impl EarlyReflections {
    /// Allocates an early-reflection line scaled to `sample_rate`.
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(4_000) as f32;
        let len = ((sr * 0.12).ceil() as usize).max(64);
        let ms = |t: f32| ((sr * t * 0.001) as usize).min(len - 1);
        Self {
            buffer: vec![0.0; len],
            write_idx: 0,
            taps_l: [ms(11.3), ms(23.7), ms(37.1), ms(53.9)],
            taps_r: [ms(14.1), ms(27.9), ms(41.3), ms(61.7)],
            gains: [0.42, 0.31, 0.22, 0.14],
        }
    }

    /// Processes one mono send sample into stereo early reflections.
    pub fn process(&mut self, input: f32) -> (f32, f32) {
        let len = self.buffer.len();
        self.buffer[self.write_idx] = input;
        let mut l = 0.0_f32;
        let mut r = 0.0_f32;
        for i in 0..4 {
            let il = (self.write_idx + len - self.taps_l[i]) % len;
            let ir = (self.write_idx + len - self.taps_r[i]) % len;
            l += self.buffer[il] * self.gains[i];
            r += self.buffer[ir] * self.gains[i];
        }
        self.write_idx = (self.write_idx + 1) % len;
        (l, r)
    }

    /// Clears delay memory.
    pub fn reset(&mut self) {
        self.buffer.fill(0.0);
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
        let out = self.buf[self.idx];
        self.filter_store =
            (out * (1.0 - damp) + self.filter_store * damp) + DENORMAL_GUARD;
        if !self.filter_store.is_finite() {
            self.filter_store = 0.0;
        }
        self.buf[self.idx] = input + self.filter_store * feedback;
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }

    fn reset(&mut self) {
        self.buf.fill(0.0);
        self.filter_store = 0.0;
    }
}

#[derive(Debug, Clone)]
struct AllPassFilter {
    buf: Vec<f32>,
    idx: usize,
}

impl AllPassFilter {
    fn new(len: usize) -> Self {
        Self {
            buf: vec![0.0; len.max(8)],
            idx: 0,
        }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let buf_out = self.buf[self.idx];
        let out = -input + buf_out;
        self.buf[self.idx] = input + buf_out * 0.5 + DENORMAL_GUARD;
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }

    fn reset(&mut self) {
        self.buf.fill(0.0);
    }
}

/// Stereo Schroeder/Freeverb diffuse tail + early reflections with smoothed room transitions.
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
    /// Allocates a stereo diffuse reverb tuned for `sample_rate` (base Freeverb primes scaled from 44.1 kHz).
    pub fn new(sample_rate: u32, initial: ReverbPreset) -> Self {
        let scale = sample_rate.max(4_000) as f32 / 44_100.0;
        let sc = |n: usize| ((n as f32 * scale).round() as usize).max(16);
        let spread = 23usize;
        Self {
            early: EarlyReflections::new(sample_rate),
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
            room_size: OnePoleSmoother::new(initial.room_size.clamp(0.0, 0.94), 80.0, sample_rate),
            damping: OnePoleSmoother::new(initial.damping.clamp(0.0, 0.95), 80.0, sample_rate),
            wet: OnePoleSmoother::new(initial.wet.clamp(0.0, 1.0), 80.0, sample_rate),
            early_gain: OnePoleSmoother::new(initial.early_gain.clamp(0.0, 1.0), 80.0, sample_rate),
        }
    }

    /// Smoothly blends toward a new room preset across boundaries (no clicks!).
    pub fn set_preset(&mut self, preset: ReverbPreset) {
        self.room_size.set_target(preset.room_size.clamp(0.0, 0.94));
        self.damping.set_target(preset.damping.clamp(0.0, 0.95));
        self.wet.set_target(preset.wet.clamp(0.0, 1.0));
        self.early_gain.set_target(preset.early_gain.clamp(0.0, 1.0));
    }

    /// Processes a mono reverb send sample into stereo `(wet_l, wet_r)`.
    #[inline]
    pub fn process_mono(&mut self, send: f32) -> (f32, f32) {
        let fb = self.room_size.next_sample().clamp(0.0, 0.94);
        let damp = self.damping.next_sample().clamp(0.0, 0.95);
        let wet = self.wet.next_sample();
        let eg = self.early_gain.next_sample();

        let (el, er) = self.early.process(send);
        let scaled = send * 0.12;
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
        (el * eg + diff_l * wet, er * eg + diff_r * wet)
    }

    /// Clears all delay memories (called on checkpoint restore / hard reset).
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
    }
}

/// Fast-attack, smooth-release stereo peak limiter protecting output headroom.
#[derive(Debug, Clone, Copy)]
pub struct PeakLimiter {
    ceiling: f32,
    envelope: f32,
    release_coeff: f32,
}

impl PeakLimiter {
    /// Creates a limiter with linear ceiling (e.g., `0.944` ≈ `-0.5 dBFS`).
    pub fn new(sample_rate: u32, ceiling_linear: f32, release_ms: f32) -> Self {
        let sr = sample_rate.max(1) as f32;
        let release_samples = (release_ms.max(5.0) * 0.001) * sr;
        Self {
            ceiling: ceiling_linear.clamp(0.1, 1.0),
            envelope: 0.0,
            release_coeff: (-1.0 / release_samples).exp(),
        }
    }

    /// Limits one stereo sample pair `(l, r)` without allocating.
    #[inline]
    pub fn process_stereo(&mut self, l: f32, r: f32) -> (f32, f32) {
        let peak = l.abs().max(r.abs());
        if peak > self.envelope {
            self.envelope = peak; // instant attack catches transients immediately
        } else {
            self.envelope = peak + self.release_coeff * (self.envelope - peak);
        }
        let gain = if self.envelope > self.ceiling {
            self.ceiling / self.envelope
        } else {
            1.0
        };
        let ol = (l * gain).clamp(-self.ceiling, self.ceiling);
        let or = (r * gain).clamp(-self.ceiling, self.ceiling);
        (
            if ol.is_finite() { ol } else { 0.0 },
            if or.is_finite() { or } else { 0.0 },
        )
    }

    /// Resets envelope state.
    pub fn reset(&mut self) {
        self.envelope = 0.0;
    }
}
