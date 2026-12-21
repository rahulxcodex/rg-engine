//! Procedural dry placeholder clip synthesis for Gate A smoke tests, CI tests, and offline verification.
//!
//! Zero external audio files required in the repository (`docs/RG-Engine.md` §24).

use core::f32::consts::TAU;

use crate::bank::AudioClip;

/// Generates a mono sine wave clip (useful for DSP, panning, resampler, and limiter tests).
pub fn sine_clip(freq_hz: f32, duration_sec: f32, sample_rate: u32, amplitude: f32) -> AudioClip {
    let frames = (duration_sec * sample_rate as f32).round().max(1.0) as usize;
    let mut samples = Vec::with_capacity(frames);
    for i in 0..frames {
        let t = i as f32 / sample_rate as f32;
        samples.push((TAU * freq_hz * t).sin() * amplitude);
    }
    AudioClip::from_interleaved(samples, sample_rate, 1, None).expect("valid synthetic sine")
}

/// Generates a dry looping mono tone with exact seamless loop boundaries.
pub fn looping_tone(freq_hz: f32, frames: usize, sample_rate: u32, amplitude: f32) -> AudioClip {
    let mut samples = Vec::with_capacity(frames);
    for i in 0..frames {
        let t = i as f32 / sample_rate as f32;
        samples.push((TAU * freq_hz * t).sin() * amplitude);
    }
    AudioClip::from_interleaved(samples, sample_rate, 1, Some((0, frames)))
        .expect("valid synthetic loop")
}

/// Generates a dry concrete-like footstep thump (~90 ms).
pub fn concrete_footstep(sample_rate: u32) -> AudioClip {
    let frames = (0.09 * sample_rate as f32) as usize;
    let mut samples = Vec::with_capacity(frames);
    let mut rng = 0x1234_5678u32;
    for i in 0..frames {
        let t = i as f32 / sample_rate as f32;
        rng = rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let noise = (rng as f32 / u32::MAX as f32) * 2.0 - 1.0;
        let env = (-t * 48.0).exp();
        let body = (TAU * 135.0 * t).sin() * (-t * 55.0).exp();
        samples.push((body * 0.6 + noise * 0.25) * env * 0.8);
    }
    AudioClip::from_interleaved(samples, sample_rate, 1, None).expect("valid step")
}

/// Generates a dry metallic footstep clang (~140 ms).
pub fn metal_footstep(sample_rate: u32) -> AudioClip {
    let frames = (0.14 * sample_rate as f32) as usize;
    let mut samples = Vec::with_capacity(frames);
    for i in 0..frames {
        let t = i as f32 / sample_rate as f32;
        let env = (-t * 28.0).exp();
        let ping = (TAU * 920.0 * t).sin() * 0.45
            + (TAU * 1_640.0 * t).sin() * 0.30
            + (TAU * 2_410.0 * t).sin() * 0.15;
        samples.push(ping * env * 0.75);
    }
    AudioClip::from_interleaved(samples, sample_rate, 1, None).expect("valid metal step")
}

/// Generates a punchy dry single-shot transient (~120 ms, no reverb tail).
pub fn dry_gunshot_transient(sample_rate: u32) -> AudioClip {
    let frames = (0.12 * sample_rate as f32) as usize;
    let mut samples = Vec::with_capacity(frames);
    let mut rng = 0xdead_beefu32;
    for i in 0..frames {
        let t = i as f32 / sample_rate as f32;
        rng = rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let noise = (rng as f32 / u32::MAX as f32) * 2.0 - 1.0;
        let crack = noise * (-t * 90.0).exp();
        let punch = (TAU * (180.0 - 110.0 * (t * 8.0).min(1.0)) * t).sin() * (-t * 32.0).exp();
        samples.push((crack * 0.7 + punch * 0.5).clamp(-0.95, 0.95));
    }
    AudioClip::from_interleaved(samples, sample_rate, 1, None).expect("valid gunshot")
}

/// Generates a crisp hazard fuse warning beep (~60 ms).
pub fn fuse_warning_beep(sample_rate: u32) -> AudioClip {
    sine_clip(2_200.0, 0.06, sample_rate, 0.65)
}
