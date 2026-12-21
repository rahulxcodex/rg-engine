//! Audio clips, RIFF/WAVE decoder & encoder (`smpl` loop points), band-limited windowed-sinc
//! resampler, cosmetic non-repeating shuffle bags, localized bank registry, and streaming source
//! (`docs/logic/03-audio.md` §03.3, `docs/logic/10-assets.md` §10.2).

use core::f64::consts::PI;
use std::collections::HashMap;
use std::sync::Arc;

use rg_contracts::{LocaleId, SoundBankId, SurfaceMaterialId};

use crate::spsc::{sample_ring, SampleRingConsumer, SampleRingProducer};

/// Hard decoded safety ceiling per clip (prevents corrupt/malicious imports exhausting RAM).
pub const MAX_DECODED_SAMPLES_PER_CLIP: usize = 48_000 * 2 * 60 * 10; // ~10 min stereo @ 48 kHz

/// Errors raised when decoding or registering audio assets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankError {
    /// File is too short or truncated.
    Truncated,
    /// Not a valid RIFF/WAVE header.
    InvalidHeader,
    /// Unsupported WAVE audio format tag (supports PCM = 1 and IEEE Float = 3).
    UnsupportedFormat(u16),
    /// Unsupported bit depth for the chosen format.
    UnsupportedBitDepth(u16),
    /// Channel count is zero or unsupported (`> 8`).
    InvalidChannels(u16),
    /// Sample rate is zero or outside `[4000, 192000]`.
    InvalidSampleRate(u32),
    /// Decoded sample count exceeds safety limit.
    ExceedsSizeLimit,
    /// Non-finite float sample detected in input.
    NonFiniteSample,
    /// Loop start/end out of bounds.
    InvalidLoopRange,
}

/// Immutable decoded audio buffer shared across voices without copying.
#[derive(Debug, Clone)]
pub struct AudioClip {
    /// Interleaved PCM samples in `[-1.0, 1.0]` (may slightly exceed before normalization).
    pub samples: Arc<[f32]>,
    /// Sample rate in Hz.
    pub sample_rate: u32,
    /// Number of interleaved channels (1 = mono for 3D SFX, 2 = stereo).
    pub channels: u16,
    /// Total frames (`samples.len() / channels`).
    pub frame_count: usize,
    /// Optional seamless loop range `[start_frame, end_frame)` (end exclusive).
    pub loop_range: Option<(usize, usize)>,
    /// Measured peak linear amplitude.
    pub peak_linear: f32,
    /// Decoded duration in seconds.
    pub duration_sec: f32,
}

impl AudioClip {
    /// Builds an [`AudioClip`] from interleaved PCM samples, validating finiteness, loop range, and measuring peak.
    pub fn from_interleaved(
        samples: Vec<f32>,
        sample_rate: u32,
        channels: u16,
        loop_range: Option<(usize, usize)>,
    ) -> Result<Self, BankError> {
        if channels == 0 || channels > 8 {
            return Err(BankError::InvalidChannels(channels));
        }
        if !(4_000..=192_000).contains(&sample_rate) {
            return Err(BankError::InvalidSampleRate(sample_rate));
        }
        if samples.len() > MAX_DECODED_SAMPLES_PER_CLIP {
            return Err(BankError::ExceedsSizeLimit);
        }
        let ch = channels as usize;
        let frame_count = samples.len() / ch;
        let mut peak = 0.0_f32;
        for &s in &samples {
            if !s.is_finite() {
                return Err(BankError::NonFiniteSample);
            }
            let a = s.abs();
            if a > peak {
                peak = a;
            }
        }
        if let Some((ls, le)) = loop_range {
            if ls >= le || le > frame_count {
                return Err(BankError::InvalidLoopRange);
            }
        }
        let duration_sec = frame_count as f32 / sample_rate as f32;
        Ok(Self {
            samples: Arc::from(samples.into_boxed_slice()),
            sample_rate,
            channels,
            frame_count,
            loop_range,
            peak_linear: peak,
            duration_sec,
        })
    }

    /// Approximate resident memory footprint in bytes.
    #[inline]
    pub fn decoded_bytes(&self) -> usize {
        self.samples.len() * core::mem::size_of::<f32>()
    }

    /// Reads one sample at integer `(frame, channel)`, safely clamping channel.
    #[inline]
    pub fn sample(&self, frame: usize, channel: usize) -> f32 {
        let ch = self.channels as usize;
        let c = channel.min(ch.saturating_sub(1));
        self.samples
            .get(frame * ch + c)
            .copied()
            .unwrap_or(0.0)
    }

    /// Fast 4-point Catmull-Rom / Hermite interpolated read at fractional `frame_pos`.
    #[inline]
    pub fn sample_hermite(&self, frame_pos: f64, channel: usize) -> f32 {
        if self.frame_count == 0 {
            return 0.0;
        }
        let base = frame_pos.floor() as isize;
        let t = (frame_pos - base as f64) as f32;
        let max_i = (self.frame_count - 1) as isize;
        let get = |i: isize| self.sample(i.clamp(0, max_i) as usize, channel);
        let y0 = get(base - 1);
        let y1 = get(base);
        let y2 = get(base + 1);
        let y3 = get(base + 2);
        let c0 = y1;
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * t + c2) * t + c1) * t + c0
    }
}

/// Decodes a RIFF/WAVE byte slice into an [`AudioClip`].
///
/// Supports PCM 8/16/24/32-bit int, IEEE Float 32-bit, and optional `smpl` loop-point chunk.
pub fn decode_wav(bytes: &[u8]) -> Result<AudioClip, BankError> {
    if bytes.len() < 44 {
        return Err(BankError::Truncated);
    }
    if &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(BankError::InvalidHeader);
    }

    let mut pos = 12usize;
    let mut format_tag = 0u16;
    let mut channels = 0u16;
    let mut sample_rate = 0u32;
    let mut bits_per_sample = 0u16;
    let mut data_slice: Option<&[u8]> = None;
    let mut loop_range: Option<(usize, usize)> = None;

    while pos + 8 <= bytes.len() {
        let chunk_id = &bytes[pos..pos + 4];
        let chunk_size = u32::from_le_bytes([
            bytes[pos + 4],
            bytes[pos + 5],
            bytes[pos + 6],
            bytes[pos + 7],
        ]) as usize;
        pos += 8;
        if pos + chunk_size > bytes.len() {
            return Err(BankError::Truncated);
        }
        let payload = &bytes[pos..pos + chunk_size];

        match chunk_id {
            b"fmt " => {
                if payload.len() < 16 {
                    return Err(BankError::Truncated);
                }
                format_tag = u16::from_le_bytes([payload[0], payload[1]]);
                channels = u16::from_le_bytes([payload[2], payload[3]]);
                sample_rate =
                    u32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]);
                bits_per_sample = u16::from_le_bytes([payload[14], payload[15]]);
            }
            b"data" => {
                data_slice = Some(payload);
            }
            b"smpl" => {
                // Parse first sampler loop point if present (`docs/logic/10-assets.md` loop validation).
                if payload.len() >= 36 + 24 {
                    let num_loops =
                        u32::from_le_bytes([payload[28], payload[29], payload[30], payload[31]]);
                    if num_loops > 0 {
                        let loop_off = 36;
                        let start = u32::from_le_bytes([
                            payload[loop_off + 8],
                            payload[loop_off + 9],
                            payload[loop_off + 10],
                            payload[loop_off + 11],
                        ]) as usize;
                        let end_inclusive = u32::from_le_bytes([
                            payload[loop_off + 12],
                            payload[loop_off + 13],
                            payload[loop_off + 14],
                            payload[loop_off + 15],
                        ]) as usize;
                        loop_range = Some((start, end_inclusive.saturating_add(1)));
                    }
                }
            }
            _ => {}
        }

        pos += chunk_size;
        if chunk_size & 1 == 1 && pos < bytes.len() {
            pos += 1; // RIFF word alignment padding
        }
    }

    let raw = data_slice.ok_or(BankError::InvalidHeader)?;
    if channels == 0 || channels > 8 {
        return Err(BankError::InvalidChannels(channels));
    }

    #[allow(clippy::chunks_exact_to_as_chunks)]
    let samples = match (format_tag, bits_per_sample) {
        (1, 8) => {
            if raw.len() > MAX_DECODED_SAMPLES_PER_CLIP {
                return Err(BankError::ExceedsSizeLimit);
            }
            raw.iter().map(|&b| (b as f32 - 128.0) / 128.0).collect()
        }
        (1, 16) => {
            let count = raw.len() / 2;
            if count > MAX_DECODED_SAMPLES_PER_CLIP {
                return Err(BankError::ExceedsSizeLimit);
            }
            raw.chunks_exact(2)
                .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32_768.0)
                .collect()
        }
        (1, 24) => {
            let count = raw.len() / 3;
            if count > MAX_DECODED_SAMPLES_PER_CLIP {
                return Err(BankError::ExceedsSizeLimit);
            }
            raw.chunks_exact(3)
                .map(|c| {
                    let v = (c[0] as i32) | ((c[1] as i32) << 8) | ((c[2] as i32) << 16);
                    let signed = (v << 8) >> 8;
                    signed as f32 / 8_388_608.0
                })
                .collect()
        }
        (1, 32) => {
            let count = raw.len() / 4;
            if count > MAX_DECODED_SAMPLES_PER_CLIP {
                return Err(BankError::ExceedsSizeLimit);
            }
            raw.chunks_exact(4)
                .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f32 / 2_147_483_648.0)
                .collect()
        }
        (3, 32) => {
            let count = raw.len() / 4;
            if count > MAX_DECODED_SAMPLES_PER_CLIP {
                return Err(BankError::ExceedsSizeLimit);
            }
            raw.chunks_exact(4)
                .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                .collect()
        }
        (1, b) | (3, b) => return Err(BankError::UnsupportedBitDepth(b)),
        (t, _) => return Err(BankError::UnsupportedFormat(t)),
    };

    AudioClip::from_interleaved(samples, sample_rate, channels, loop_range)
}

/// Encodes an [`AudioClip`] as a standard 16-bit PCM RIFF/WAVE file (optionally embedding `smpl` loop points).
pub fn encode_wav_pcm16(clip: &AudioClip) -> Vec<u8> {
    let ch = clip.channels as u32;
    let byte_rate = clip.sample_rate * ch * 2;
    let block_align = clip.channels * 2;
    let data_bytes = clip.samples.len() * 2;
    let smpl_chunk_size = if clip.loop_range.is_some() { 60 + 8 } else { 0 };
    let riff_size = 4 + (8 + 16) + (8 + data_bytes) + smpl_chunk_size;

    let mut out = Vec::with_capacity(8 + riff_size);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(riff_size as u32).to_le_bytes());
    out.extend_from_slice(b"WAVE");

    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&clip.channels.to_le_bytes());
    out.extend_from_slice(&clip.sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());

    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_bytes as u32).to_le_bytes());
    for &s in clip.samples.iter() {
        let clamped = s.clamp(-1.0, 1.0);
        let q = (clamped * 32_767.0).round() as i16;
        out.extend_from_slice(&q.to_le_bytes());
    }

    if let Some((ls, le)) = clip.loop_range {
        out.extend_from_slice(b"smpl");
        out.extend_from_slice(&60u32.to_le_bytes());
        out.extend_from_slice(&[0u8; 28]); // manufacturer..pitchFraction..SMPTE
        out.extend_from_slice(&1u32.to_le_bytes()); // num_sample_loops
        out.extend_from_slice(&0u32.to_le_bytes()); // sampler_data
        out.extend_from_slice(&0u32.to_le_bytes()); // cue_point_id
        out.extend_from_slice(&0u32.to_le_bytes()); // forward loop
        out.extend_from_slice(&(ls as u32).to_le_bytes());
        out.extend_from_slice(&(le.saturating_sub(1) as u32).to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes()); // fraction
        out.extend_from_slice(&0u32.to_le_bytes()); // play_count (0 = infinite)
    }
    out
}

/// Band-limited windowed-sinc resampler converting `clip` to `target_rate` Hz (`docs/logic/10-assets.md` §10.2).
pub fn resample_sinc(clip: &AudioClip, target_rate: u32) -> Result<AudioClip, BankError> {
    if clip.sample_rate == target_rate {
        return Ok(clip.clone());
    }
    if !(4_000..=192_000).contains(&target_rate) {
        return Err(BankError::InvalidSampleRate(target_rate));
    }
    let ratio = clip.sample_rate as f64 / target_rate as f64;
    let out_frames = ((clip.frame_count as f64) / ratio).round().max(1.0) as usize;
    let ch = clip.channels as usize;
    if out_frames.saturating_mul(ch) > MAX_DECODED_SAMPLES_PER_CLIP {
        return Err(BankError::ExceedsSizeLimit);
    }

    // Half-kernel taps (8 each side = 16-tap Blackman-windowed sinc).
    let half_taps = 8isize;
    let cutoff = (1.0 / ratio).min(1.0) * 0.92;
    let mut out = Vec::with_capacity(out_frames * ch);

    for i in 0..out_frames {
        let src_pos = i as f64 * ratio;
        let center = src_pos.floor() as isize;
        for c in 0..ch {
            let mut sum = 0.0_f64;
            let mut weight_sum = 0.0_f64;
            for k in -half_taps..=half_taps {
                let idx = center + k;
                if idx < 0 || idx >= clip.frame_count as isize {
                    continue;
                }
                let x = src_pos - idx as f64;
                let sinc_arg = x * cutoff;
                let sinc = if sinc_arg.abs() < 1e-8 {
                    1.0
                } else {
                    (PI * sinc_arg).sin() / (PI * sinc_arg)
                };
                // Blackman window over [-half_taps, +half_taps].
                let win_u = (x + half_taps as f64) / (2.0 * half_taps as f64);
                let window = if (0.0..=1.0).contains(&win_u) {
                    0.42 - 0.5 * (2.0 * PI * win_u).cos() + 0.08 * (4.0 * PI * win_u).cos()
                } else {
                    0.0
                };
                let w = sinc * window * cutoff;
                sum += clip.sample(idx as usize, c) as f64 * w;
                weight_sum += w;
            }
            let sample = if weight_sum.abs() > 1e-9 {
                (sum / weight_sum) as f32
            } else {
                0.0
            };
            out.push(sample);
        }
    }

    let scaled_loop = clip.loop_range.map(|(s, e)| {
        let ns = ((s as f64) / ratio).round() as usize;
        let ne = (((e as f64) / ratio).round() as usize)
            .min(out_frames)
            .max(ns + 1);
        (ns.min(out_frames.saturating_sub(1)), ne)
    });

    AudioClip::from_interleaved(out, target_rate, clip.channels, scaled_loop)
}

/// Cosmetic PRNG (SplitMix64) strictly isolated from gameplay randomness (`docs/logic/03-audio.md` §03.3).
#[derive(Debug, Clone)]
pub struct CosmeticRng(u64);

impl CosmeticRng {
    /// Seeds the cosmetic stream.
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// Generates next `u64`.
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform index in `0..upper`.
    #[inline]
    pub fn gen_range(&mut self, upper: usize) -> usize {
        if upper <= 1 {
            return 0;
        }
        (self.next_u64() % upper as u64) as usize
    }
}

/// Non-repeating shuffled sample bag preventing immediate repeats even across bag boundaries
/// (`docs/systems/03-audio.md` step 2, `docs/logic/03-audio.md` §03.3).
#[derive(Debug, Clone)]
pub struct ShuffleBag {
    clips: Vec<AudioClip>,
    order: Vec<usize>,
    cursor: usize,
    last_played: Option<usize>,
    rng: CosmeticRng,
}

impl ShuffleBag {
    /// Creates a new shuffle bag seeded with `cosmetic_seed`.
    pub fn new(clips: Vec<AudioClip>, cosmetic_seed: u64) -> Self {
        let len = clips.len();
        let mut bag = Self {
            clips,
            order: (0..len).collect(),
            cursor: len,
            last_played: None,
            rng: CosmeticRng::new(cosmetic_seed),
        };
        bag.refill();
        bag
    }

    fn refill(&mut self) {
        let n = self.clips.len();
        self.order.clear();
        self.order.extend(0..n);
        if n >= 2 {
            // Fisher-Yates shuffle.
            for i in (1..n).rev() {
                let j = self.rng.gen_range(i + 1);
                self.order.swap(i, j);
            }
            // Avoid repeating the last played clip across the bag boundary!
            if Some(self.order[0]) == self.last_played {
                let swap_idx = 1 + self.rng.gen_range(n - 1);
                self.order.swap(0, swap_idx);
            }
        }
        self.cursor = 0;
    }

    /// Draws the next non-repeating clip variation.
    pub fn next_clip(&mut self) -> Option<AudioClip> {
        if self.clips.is_empty() {
            return None;
        }
        if self.cursor >= self.order.len() {
            self.refill();
        }
        let idx = self.order[self.cursor];
        self.cursor += 1;
        self.last_played = Some(idx);
        Some(self.clips[idx].clone())
    }

    /// Total decoded bytes across all clips in this bag.
    pub fn decoded_bytes(&self) -> usize {
        self.clips.iter().map(AudioClip::decoded_bytes).sum()
    }
}

/// Key lookup for surface/intensity/locale sound variations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BankKey {
    /// Sound bank identifier.
    pub bank: SoundBankId,
    /// Optional contact surface material (e.g., concrete vs metal footsteps).
    pub surface: Option<SurfaceMaterialId>,
    /// Optional locale tag for speech lines.
    pub locale: Option<LocaleId>,
}

/// Registry holding short decoded variation bags, localization fallbacks, and memory accounting.
#[derive(Debug, Default)]
pub struct SoundBankRegistry {
    bags: HashMap<BankKey, ShuffleBag>,
    fallback_locales: Vec<LocaleId>,
}

impl SoundBankRegistry {
    /// Creates an empty registry defaulting fallback locale chain to `["en"]`.
    pub fn new() -> Self {
        Self {
            bags: HashMap::new(),
            fallback_locales: vec![LocaleId::EN],
        }
    }

    /// Configures locale fallback order (e.g., `["en-in", "en"]`).
    pub fn set_fallback_locales(&mut self, locales: Vec<LocaleId>) {
        self.fallback_locales = locales;
    }

    /// Registers a variation bag.
    pub fn register_bag(&mut self, key: BankKey, clips: Vec<AudioClip>, seed: u64) {
        self.bags.insert(key, ShuffleBag::new(clips, seed));
    }

    /// Draws the next variation matching `(bank, surface)` or falls back to `(bank, None)`.
    pub fn select_sfx(
        &mut self,
        bank: SoundBankId,
        surface: Option<SurfaceMaterialId>,
    ) -> Option<AudioClip> {
        let exact = BankKey {
            bank,
            surface,
            locale: None,
        };
        if let Some(bag) = self.bags.get_mut(&exact) {
            return bag.next_clip();
        }
        let fallback = BankKey {
            bank,
            surface: None,
            locale: None,
        };
        self.bags.get_mut(&fallback).and_then(ShuffleBag::next_clip)
    }

    /// Resolves localized speech with fallback chain (`requested` → `fallback_locales` → `None`).
    /// When `None`, callers keep subtitles active (`docs/logic/10-assets.md` §10.2).
    pub fn select_speech(&mut self, bank: SoundBankId, requested: LocaleId) -> Option<AudioClip> {
        let req_key = BankKey {
            bank,
            surface: None,
            locale: Some(requested),
        };
        if let Some(bag) = self.bags.get_mut(&req_key) {
            return bag.next_clip();
        }
        for &fb in &self.fallback_locales {
            let k = BankKey {
                bank,
                surface: None,
                locale: Some(fb),
            };
            if let Some(bag) = self.bags.get_mut(&k) {
                return bag.next_clip();
            }
        }
        None
    }

    /// Total decoded PCM bytes currently resident across all registered bags.
    pub fn total_decoded_bytes(&self) -> usize {
        self.bags.values().map(ShuffleBag::decoded_bytes).sum()
    }
}

/// Pre-allocated lock-free streaming source fed by background worker threads
/// (for music, ambience, and long dialogue — never blocks the audio callback!).
pub struct StreamingAudioSource {
    source_clip: AudioClip,
    read_frame: usize,
    looping: bool,
    buffer_frames: usize,
    producer: SampleRingProducer,
    /// Consumer side handed to the real-time audio mixer.
    pub consumer: SampleRingConsumer,
}

impl StreamingAudioSource {
    /// Creates a stereo/mono streaming feeder with a pre-allocated ring of `buffer_frames`.
    pub fn new(source_clip: AudioClip, buffer_frames: usize, looping: bool) -> Self {
        let ch = source_clip.channels as usize;
        let cap = buffer_frames.max(256) * ch;
        let (producer, consumer) = sample_ring(cap);
        Self {
            source_clip,
            read_frame: 0,
            looping,
            buffer_frames: buffer_frames.max(256),
            producer,
            consumer,
        }
    }

    /// Pumps available samples from background clip memory into the lock-free ring.
    /// Call from a worker thread (never inside the real-time audio callback).
    pub fn pump(&mut self, max_frames: usize) -> usize {
        let ch = self.source_clip.channels as usize;
        let mut scratch = vec![0.0_f32; max_frames * ch];
        let free = self.producer.free_len() / ch;
        let target = max_frames.min(free);
        if target == 0 {
            return 0;
        }
        let mut written_frames = 0usize;
        while written_frames < target {
            if self.read_frame >= self.source_clip.frame_count {
                if self.looping && self.source_clip.frame_count > 0 {
                    self.read_frame = self.source_clip.loop_range.map(|(s, _)| s).unwrap_or(0);
                } else {
                    break;
                }
            }
            for c in 0..ch {
                scratch[written_frames * ch + c] = self.source_clip.sample(self.read_frame, c);
            }
            self.read_frame += 1;
            if let Some((ls, le)) = self.source_clip.loop_range {
                if self.looping && self.read_frame >= le {
                    self.read_frame = ls;
                }
            }
            written_frames += 1;
        }
        if written_frames > 0 {
            self.producer
                .push_slice(&scratch[..written_frames * ch]);
        }
        written_frames
    }

    /// Seeks the stream cursor (e.g., on browser audio unlock or Android route recovery).
    pub fn seek_to_frame(&mut self, frame: usize) {
        self.read_frame = frame.min(self.source_clip.frame_count);
    }

    /// Allocated ring buffer bytes.
    pub fn buffer_bytes(&self) -> usize {
        self.buffer_frames * self.source_clip.channels as usize * core::mem::size_of::<f32>()
    }
}
