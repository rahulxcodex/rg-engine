//! Audio clips, overflow-safe RIFF/WAVE decoder & encoder (`smpl` loop points), anti-aliased
//! windowed-sinc resampler, unbiased cosmetic shuffle bags, deterministic sound bank registry,
//! and zero-alloc-pump streaming source.

use core::f64::consts::PI;
use std::collections::BTreeMap;
use std::sync::Arc;

use rg_core::{LocaleId, SoundBankId, SurfaceId};
use thiserror::Error;

use crate::spsc::{SampleRingConsumer, SampleRingProducer, sample_ring};

/// Hard decoded safety ceiling per clip (~10 min stereo @ 48 kHz).
pub const MAX_DECODED_SAMPLES_PER_CLIP: usize = 48_000 * 2 * 60 * 10;

/// Errors raised when decoding, encoding, resampling, or registering audio assets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum BankError {
    /// File or chunk is too short, truncated, or overflows offset arithmetic.
    #[error("audio buffer truncated or chunk length overflowed")]
    Truncated,
    /// Not a valid RIFF/WAVE header or missing required chunks.
    #[error("invalid RIFF/WAVE header or missing required chunk")]
    InvalidHeader,
    /// `fmt ` metadata (`block_align` / `byte_rate`) is inconsistent with channel/bit-depth fields.
    #[error("inconsistent WAV format metadata (block_align or byte_rate)")]
    InvalidFormatMetadata,
    /// `data` chunk byte length or interleaved sample vector is not frame-aligned.
    #[error("audio sample data is not aligned to channel frame boundary")]
    UnalignedData,
    /// Unsupported WAVE audio format tag (`0xFFFE` = `WAVE_FORMAT_EXTENSIBLE`).
    #[error("unsupported WAV format tag 0x{0:04X}")]
    UnsupportedFormat(u16),
    /// Unsupported bit depth for the chosen format tag.
    #[error("unsupported WAV bit depth: {0}")]
    UnsupportedBitDepth(u16),
    /// Unsupported `smpl` loop type (only forward loop type `0` is supported).
    #[error("unsupported WAV smpl loop type: {0}")]
    UnsupportedLoopType(u32),
    /// Channel count is zero or exceeds `8`.
    #[error("invalid channel count: {0}")]
    InvalidChannels(u16),
    /// Sample rate is outside `[4000, 192000]` Hz.
    #[error("invalid sample rate: {0} Hz")]
    InvalidSampleRate(u32),
    /// Decoded sample count exceeds safety limit or WAV 32-bit RIFF size limit.
    #[error("audio clip exceeds safety size limit")]
    ExceedsSizeLimit,
    /// Non-finite float sample detected in input.
    #[error("audio clip contains non-finite sample")]
    NonFiniteSample,
    /// Loop start/end out of bounds.
    #[error("audio loop range is out of bounds")]
    InvalidLoopRange,
}

/// Immutable decoded PCM buffer shared across voices without copying.
#[derive(Debug, Clone)]
pub struct AudioClip {
    /// Interleaved PCM samples.
    pub samples: Arc<[f32]>,
    /// Sample rate in Hz.
    pub sample_rate: u32,
    /// Number of interleaved channels (`1..=8`).
    pub channels: u16,
    /// Total frames (`samples.len() / channels`).
    pub frame_count: usize,
    /// Optional seamless forward loop range `[start_frame, end_frame)` (end exclusive).
    pub loop_range: Option<(usize, usize)>,
    /// Measured peak linear amplitude.
    pub peak_linear: f32,
    /// Decoded duration in seconds.
    pub duration_sec: f32,
}

impl AudioClip {
    /// Builds an [`AudioClip`] from interleaved PCM samples without intermediate boxed-slice copy.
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
        let ch = usize::from(channels);
        if !samples.len().is_multiple_of(ch) {
            return Err(BankError::UnalignedData);
        }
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
        if let Some((ls, le)) = loop_range
            && (ls >= le || le > frame_count)
        {
            return Err(BankError::InvalidLoopRange);
        }
        let duration_sec = frame_count as f32 / sample_rate as f32;
        Ok(Self {
            samples: Arc::from(samples),
            sample_rate,
            channels,
            frame_count,
            loop_range,
            peak_linear: peak,
            duration_sec,
        })
    }

    /// Resident PCM footprint in bytes.
    #[inline]
    pub fn decoded_bytes(&self) -> usize {
        self.samples
            .len()
            .saturating_mul(core::mem::size_of::<f32>())
    }

    /// Reads one sample at integer `(frame, channel)`, safely clamping channel index.
    #[inline]
    pub fn sample(&self, frame: usize, channel: usize) -> f32 {
        let ch = usize::from(self.channels);
        let c = channel.min(ch.saturating_sub(1));
        frame
            .checked_mul(ch)
            .and_then(|base| base.checked_add(c))
            .and_then(|idx| self.samples.get(idx))
            .copied()
            .unwrap_or(0.0)
    }

    /// Four-point Catmull-Rom / Hermite interpolated read at fractional `frame_pos`.
    ///
    /// When `looping == true`, neighbor taps wrap seamlessly across `self.loop_range`
    /// (or `[0, self.frame_count)` when `loop_range` is `None`).
    #[inline]
    pub fn sample_hermite(&self, frame_pos: f64, channel: usize, looping: bool) -> f32 {
        if self.frame_count == 0 || !frame_pos.is_finite() {
            return 0.0;
        }
        let base = frame_pos.floor() as isize;
        let t = (frame_pos - base as f64) as f32;
        let get = if looping {
            let (ls, le) = self.loop_range.unwrap_or((0, self.frame_count));
            let span = le.saturating_sub(ls).max(1) as isize;
            let ls_i = ls as isize;
            move |i: isize| {
                let wrapped = ls_i + (i - ls_i).rem_euclid(span);
                self.sample(wrapped as usize, channel)
            }
        } else {
            let max_i = (self.frame_count - 1) as isize;
            return Self::eval_hermite(
                t,
                |i| self.sample(i.clamp(0, max_i) as usize, channel),
                base,
            );
        };
        Self::eval_hermite(t, get, base)
    }

    #[inline]
    fn eval_hermite(t: f32, get: impl Fn(isize) -> f32, base: isize) -> f32 {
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
/// Supports PCM 8/16/24/32-bit int, IEEE Float 32-bit, and forward-only `smpl` loop points.
/// Uses checked offset arithmetic throughout for 32-bit/WASM safety and explicitly rejects
/// `WAVE_FORMAT_EXTENSIBLE` (`0xFFFE`).
pub fn decode_wav(bytes: &[u8]) -> Result<AudioClip, BankError> {
    if bytes.len() < 12 {
        return Err(BankError::Truncated);
    }
    if &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(BankError::InvalidHeader);
    }
    let riff_size = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
    if riff_size < 4 {
        return Err(BankError::InvalidHeader);
    }
    let parse_end = 8usize.checked_add(riff_size).ok_or(BankError::Truncated)?;
    if parse_end > bytes.len() {
        return Err(BankError::Truncated);
    }

    let mut pos = 12usize;
    let mut fmt_seen = false;
    let mut format_tag = 0u16;
    let mut channels = 0u16;
    let mut sample_rate = 0u32;
    let mut block_align = 0u16;
    let mut bits_per_sample = 0u16;
    let mut data_slice: Option<&[u8]> = None;
    let mut loop_range: Option<(usize, usize)> = None;

    while let Some(header_end) = pos.checked_add(8) {
        if header_end > parse_end {
            break;
        }
        let chunk_id = &bytes[pos..pos + 4];
        let chunk_size = u32::from_le_bytes([
            bytes[pos + 4],
            bytes[pos + 5],
            bytes[pos + 6],
            bytes[pos + 7],
        ]) as usize;
        let payload_end = header_end
            .checked_add(chunk_size)
            .ok_or(BankError::Truncated)?;
        if payload_end > parse_end {
            return Err(BankError::Truncated);
        }
        let payload = &bytes[header_end..payload_end];

        match chunk_id {
            b"fmt " => {
                if fmt_seen {
                    return Err(BankError::InvalidHeader);
                }
                if payload.len() < 16 {
                    return Err(BankError::Truncated);
                }
                format_tag = u16::from_le_bytes([payload[0], payload[1]]);
                if format_tag == 0xFFFE {
                    return Err(BankError::UnsupportedFormat(0xFFFE));
                }
                if format_tag != 1 && format_tag != 3 {
                    return Err(BankError::UnsupportedFormat(format_tag));
                }
                channels = u16::from_le_bytes([payload[2], payload[3]]);
                if channels == 0 || channels > 8 {
                    return Err(BankError::InvalidChannels(channels));
                }
                sample_rate = u32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]);
                if !(4_000..=192_000).contains(&sample_rate) {
                    return Err(BankError::InvalidSampleRate(sample_rate));
                }
                let byte_rate =
                    u32::from_le_bytes([payload[8], payload[9], payload[10], payload[11]]);
                block_align = u16::from_le_bytes([payload[12], payload[13]]);
                bits_per_sample = u16::from_le_bytes([payload[14], payload[15]]);

                let valid_depth = matches!(
                    (format_tag, bits_per_sample),
                    (1, 8 | 16 | 24 | 32) | (3, 32)
                );
                if !valid_depth {
                    return Err(BankError::UnsupportedBitDepth(bits_per_sample));
                }
                let bytes_per_sample = bits_per_sample / 8;
                let expected_block_align = channels
                    .checked_mul(bytes_per_sample)
                    .ok_or(BankError::InvalidFormatMetadata)?;
                let expected_byte_rate = sample_rate
                    .checked_mul(u32::from(expected_block_align))
                    .ok_or(BankError::InvalidFormatMetadata)?;
                if block_align != expected_block_align || byte_rate != expected_byte_rate {
                    return Err(BankError::InvalidFormatMetadata);
                }
                fmt_seen = true;
            }
            b"data" => {
                if data_slice.is_some() {
                    return Err(BankError::InvalidHeader);
                }
                data_slice = Some(payload);
            }
            b"smpl" => {
                if payload.len() < 36 {
                    return Err(BankError::Truncated);
                }
                let num_loops =
                    u32::from_le_bytes([payload[28], payload[29], payload[30], payload[31]]);
                if num_loops > 0 {
                    if payload.len() < 36 + 24 {
                        return Err(BankError::Truncated);
                    }
                    let loop_off = 36;
                    let loop_type = u32::from_le_bytes([
                        payload[loop_off + 4],
                        payload[loop_off + 5],
                        payload[loop_off + 6],
                        payload[loop_off + 7],
                    ]);
                    if loop_type != 0 {
                        return Err(BankError::UnsupportedLoopType(loop_type));
                    }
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
                    let end_exclusive = end_inclusive
                        .checked_add(1)
                        .ok_or(BankError::InvalidLoopRange)?;
                    loop_range = Some((start, end_exclusive));
                }
            }
            _ => {}
        }

        pos = if chunk_size & 1 == 1 && payload_end < parse_end {
            payload_end.checked_add(1).ok_or(BankError::Truncated)?
        } else {
            payload_end
        };
    }

    if !fmt_seen {
        return Err(BankError::InvalidHeader);
    }
    let raw = data_slice.ok_or(BankError::InvalidHeader)?;
    let align = usize::from(block_align);
    if align == 0 || !raw.len().is_multiple_of(align) {
        return Err(BankError::UnalignedData);
    }

    let bytes_per_sample = usize::from(bits_per_sample / 8);
    let sample_count = raw.len() / bytes_per_sample;
    if sample_count > MAX_DECODED_SAMPLES_PER_CLIP {
        return Err(BankError::ExceedsSizeLimit);
    }

    #[allow(clippy::chunks_exact_to_as_chunks)]
    let samples = match (format_tag, bits_per_sample) {
        (1, 8) => raw
            .iter()
            .map(|&b| (f32::from(b) - 128.0) / 128.0)
            .collect(),
        (1, 16) => raw
            .chunks_exact(2)
            .map(|c| f32::from(i16::from_le_bytes([c[0], c[1]])) / 32_768.0)
            .collect(),
        (1, 24) => raw
            .chunks_exact(3)
            .map(|c| {
                let v = i32::from(c[0]) | (i32::from(c[1]) << 8) | (i32::from(c[2]) << 16);
                let signed = (v << 8) >> 8;
                signed as f32 / 8_388_608.0
            })
            .collect(),
        (1, 32) => raw
            .chunks_exact(4)
            .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f32 / 2_147_483_648.0)
            .collect(),
        (3, 32) => raw
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect(),
        (1, b) | (3, b) => return Err(BankError::UnsupportedBitDepth(b)),
        (t, _) => return Err(BankError::UnsupportedFormat(t)),
    };

    AudioClip::from_interleaved(samples, sample_rate, channels, loop_range)
}

/// Encodes an [`AudioClip`] as a standard 16-bit PCM RIFF/WAVE file (embedding `smpl` forward loop
/// points when present). Returns [`BankError::ExceedsSizeLimit`] if payload exceeds 32-bit RIFF size.
pub fn encode_wav_pcm16(clip: &AudioClip) -> Result<Vec<u8>, BankError> {
    let ch = u32::from(clip.channels);
    let block_align = clip
        .channels
        .checked_mul(2)
        .ok_or(BankError::ExceedsSizeLimit)?;
    let byte_rate = clip
        .sample_rate
        .checked_mul(u32::from(block_align))
        .ok_or(BankError::ExceedsSizeLimit)?;
    let data_bytes = clip
        .samples
        .len()
        .checked_mul(2)
        .ok_or(BankError::ExceedsSizeLimit)?;
    if data_bytes > u32::MAX as usize {
        return Err(BankError::ExceedsSizeLimit);
    }
    let smpl_chunk_bytes = if clip.loop_range.is_some() { 60 + 8 } else { 0 };
    let riff_size = 4usize
        .checked_add(8 + 16)
        .and_then(|v| v.checked_add(8 + data_bytes))
        .and_then(|v| v.checked_add(smpl_chunk_bytes))
        .ok_or(BankError::ExceedsSizeLimit)?;
    if riff_size > u32::MAX as usize {
        return Err(BankError::ExceedsSizeLimit);
    }
    let _ = ch;

    let mut out = Vec::with_capacity(8 + riff_size);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(riff_size as u32).to_le_bytes());
    out.extend_from_slice(b"WAVE");

    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&clip.channels.to_le_bytes());
    out.extend_from_slice(&clip.sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());

    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data_bytes as u32).to_le_bytes());
    for &s in clip.samples.iter() {
        let clamped = if s.is_finite() {
            s.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let q = (clamped * 32_767.0).round() as i16;
        out.extend_from_slice(&q.to_le_bytes());
    }

    if let Some((ls, le)) = clip.loop_range {
        out.extend_from_slice(b"smpl");
        out.extend_from_slice(&60u32.to_le_bytes());
        out.extend_from_slice(&[0u8; 28]);
        out.extend_from_slice(&1u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes()); // forward loop type = 0
        out.extend_from_slice(&(ls as u32).to_le_bytes());
        out.extend_from_slice(&(le.saturating_sub(1) as u32).to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
    }
    Ok(out)
}

/// Anti-aliased Blackman-windowed sinc resampler converting `clip` to `target_rate` Hz.
///
/// Scales kernel half-width by `ratio.max(1.0)` when downsampling so the sinc main lobe spans
/// properly below the target Nyquist frequency, and wraps reads circularly across `loop_range`.
pub fn resample_sinc(clip: &AudioClip, target_rate: u32) -> Result<AudioClip, BankError> {
    if clip.sample_rate == target_rate {
        return Ok(clip.clone());
    }
    if !(4_000..=192_000).contains(&target_rate) {
        return Err(BankError::InvalidSampleRate(target_rate));
    }
    if clip.frame_count == 0 {
        return AudioClip::from_interleaved(Vec::new(), target_rate, clip.channels, None);
    }

    let ratio = f64::from(clip.sample_rate) / f64::from(target_rate);
    let out_frames = ((clip.frame_count as f64) / ratio).round().max(1.0) as usize;
    let ch = usize::from(clip.channels);
    if out_frames.saturating_mul(ch) > MAX_DECODED_SAMPLES_PER_CLIP {
        return Err(BankError::ExceedsSizeLimit);
    }

    let scale = ratio.max(1.0);
    let half_taps_f = (8.0 * scale).ceil().clamp(8.0, 512.0);
    let half_taps = half_taps_f as isize;
    let cutoff = (1.0 / ratio).min(1.0) * 0.92;
    let mut out = Vec::with_capacity(out_frames * ch);
    let fc_i = clip.frame_count as isize;

    for i in 0..out_frames {
        let src_pos = i as f64 * ratio;
        let center = src_pos.floor() as isize;
        for c in 0..ch {
            let mut sum = 0.0_f64;
            let mut weight_sum = 0.0_f64;
            for k in -half_taps..=half_taps {
                let raw_idx = center + k;
                let sample_idx = if let Some((ls, le)) = clip.loop_range {
                    let span = le.saturating_sub(ls) as isize;
                    if span > 0 && center >= ls as isize && center < le as isize {
                        (ls as isize + (raw_idx - ls as isize).rem_euclid(span)) as usize
                    } else if raw_idx < 0 || raw_idx >= fc_i {
                        continue;
                    } else {
                        raw_idx as usize
                    }
                } else if raw_idx < 0 || raw_idx >= fc_i {
                    continue;
                } else {
                    raw_idx as usize
                };

                let x = src_pos - raw_idx as f64;
                let sinc_arg = x * cutoff;
                let sinc = if sinc_arg.abs() < 1e-8 {
                    1.0
                } else {
                    (PI * sinc_arg).sin() / (PI * sinc_arg)
                };
                let win_u = (x + half_taps_f) / (2.0 * half_taps_f);
                let window = if (0.0..=1.0).contains(&win_u) {
                    0.42 - 0.5 * (2.0 * PI * win_u).cos() + 0.08 * (4.0 * PI * win_u).cos()
                } else {
                    0.0
                };
                let w = sinc * window * cutoff;
                sum += f64::from(clip.sample(sample_idx, c)) * w;
                weight_sum += w;
            }
            let sample = if weight_sum.abs() > 1e-9 {
                (sum / weight_sum) as f32
            } else {
                0.0
            };
            out.push(if sample.is_finite() { sample } else { 0.0 });
        }
    }

    let scaled_loop = clip.loop_range.map(|(s, e)| {
        let ns = ((s as f64) / ratio).round() as usize;
        let ns = ns.min(out_frames.saturating_sub(1));
        let ne = ((e as f64) / ratio).round() as usize;
        let ne = ne.clamp(ns.saturating_add(1), out_frames);
        (ns, ne)
    });

    AudioClip::from_interleaved(out, target_rate, clip.channels, scaled_loop)
}

/// Cosmetic PRNG (SplitMix64) strictly isolated from gameplay randomness.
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

    /// Unbiased uniform index in `0..upper` using rejection sampling.
    #[inline]
    pub fn gen_range(&mut self, upper: usize) -> usize {
        if upper <= 1 {
            return 0;
        }
        let u = upper as u64;
        let threshold = u.wrapping_neg() % u;
        loop {
            let r = self.next_u64();
            if r >= threshold {
                return (r % u) as usize;
            }
        }
    }
}

/// Non-repeating shuffled sample bag preventing immediate repeats even across bag refills.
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
            for i in (1..n).rev() {
                let j = self.rng.gen_range(i + 1);
                self.order.swap(i, j);
            }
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
    pub fn decoded_bytes(&self) -> u64 {
        self.clips
            .iter()
            .fold(0u64, |acc, c| acc.saturating_add(c.decoded_bytes() as u64))
    }
}

/// Deterministic lookup key for surface, locale, and sound-bank variations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BankKey {
    /// Sound bank identifier.
    pub bank: SoundBankId,
    /// Optional contact surface material (e.g., concrete vs metal footsteps).
    pub surface: Option<SurfaceId>,
    /// Optional locale tag for speech lines.
    pub locale: Option<LocaleId>,
}

/// Deterministic registry holding short decoded variation bags and localization fallbacks.
#[derive(Debug, Default)]
pub struct SoundBankRegistry {
    bags: BTreeMap<BankKey, ShuffleBag>,
    fallback_locales: Vec<LocaleId>,
}

impl SoundBankRegistry {
    /// Creates an empty registry defaulting fallback locale chain to `["en"]`.
    pub fn new() -> Self {
        Self {
            bags: BTreeMap::new(),
            fallback_locales: vec![LocaleId::EN],
        }
    }

    /// Configures locale fallback order (e.g., `["en-in", "en"]`).
    pub fn set_fallback_locales(&mut self, locales: Vec<LocaleId>) {
        self.fallback_locales = locales;
    }

    /// Registers a variation bag under `key`.
    pub fn register_bag(&mut self, key: BankKey, clips: Vec<AudioClip>, seed: u64) {
        self.bags.insert(key, ShuffleBag::new(clips, seed));
    }

    /// Draws the next variation matching `(bank, surface)` or falls back to `(bank, None)`.
    pub fn select_sfx(
        &mut self,
        bank: SoundBankId,
        surface: Option<SurfaceId>,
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

    /// Draws a variation matching exact `(bank, surface)` without falling back to `(bank, None)`.
    pub fn select_sfx_exact(
        &mut self,
        bank: SoundBankId,
        surface: Option<SurfaceId>,
    ) -> Option<AudioClip> {
        let exact = BankKey {
            bank,
            surface,
            locale: None,
        };
        self.bags.get_mut(&exact).and_then(ShuffleBag::next_clip)
    }

    /// Resolves localized speech using `requested` then configured fallback locales.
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
    pub fn total_decoded_bytes(&self) -> u64 {
        self.bags
            .values()
            .fold(0u64, |acc, b| acc.saturating_add(b.decoded_bytes()))
    }
}

/// Pre-allocated lock-free streaming source fed by a non-RT worker thread and consumed by
/// [`AudioMixer`](crate::mixer::AudioMixer)'s pre-allocated stream slot pool.
///
/// `pump()` allocates zero heap memory because its scratch buffer is pre-allocated once at setup,
/// and `seek_to_frame()` marks pre-seek ring samples stale via the SPSC flush epoch.
pub struct StreamingAudioSource {
    source_clip: AudioClip,
    read_frame: usize,
    looping: bool,
    scratch: Vec<f32>,
    producer: SampleRingProducer,
    consumer: Option<SampleRingConsumer>,
}

impl StreamingAudioSource {
    /// Creates a streaming source with a power-of-two ring buffer holding at least `buffer_frames`.
    /// Returns `None` if `buffer_frames * channels` overflows or exceeds ring capacity limits.
    pub fn new(source_clip: AudioClip, buffer_frames: usize, looping: bool) -> Option<Self> {
        let ch = usize::from(source_clip.channels).max(1);
        let min_samples = buffer_frames.max(256).checked_mul(ch)?;
        let (producer, consumer) = sample_ring(min_samples)?;
        let cap = producer.capacity();
        Some(Self {
            source_clip,
            read_frame: 0,
            looping,
            scratch: vec![0.0_f32; cap],
            producer,
            consumer: Some(consumer),
        })
    }

    /// Extracts the real-time consumer endpoint to hand into [`AudioMixer`](crate::mixer::AudioMixer).
    pub fn take_consumer(&mut self) -> Option<SampleRingConsumer> {
        self.consumer.take()
    }

    /// Borrows the consumer endpoint while still owned (useful for direct offline tests).
    pub fn consumer_mut(&mut self) -> Option<&mut SampleRingConsumer> {
        self.consumer.as_mut()
    }

    /// Source clip sample rate in Hz.
    #[inline]
    pub const fn sample_rate(&self) -> u32 {
        self.source_clip.sample_rate
    }

    /// Source clip channel count.
    #[inline]
    pub const fn channels(&self) -> u16 {
        self.source_clip.channels
    }

    /// Pumps up to `max_frames` into the lock-free ring without allocating.
    pub fn pump(&mut self, max_frames: usize) -> usize {
        let ch = usize::from(self.source_clip.channels);
        if ch == 0 || max_frames == 0 {
            return 0;
        }
        let free_frames = self.producer.free_len() / ch;
        let max_scratch_frames = self.scratch.len() / ch;
        let target = max_frames.min(free_frames).min(max_scratch_frames);
        if target == 0 {
            return 0;
        }

        let mut written_frames = 0usize;
        while written_frames < target {
            if self.read_frame >= self.source_clip.frame_count {
                if self.looping && self.source_clip.frame_count > 0 {
                    self.read_frame = self.source_clip.loop_range.map_or(0, |(s, _)| s);
                } else {
                    break;
                }
            }
            for c in 0..ch {
                self.scratch[written_frames * ch + c] = self.source_clip.sample(self.read_frame, c);
            }
            self.read_frame += 1;
            if let Some((ls, le)) = self.source_clip.loop_range
                && self.looping
                && self.read_frame >= le
            {
                self.read_frame = ls;
            }
            written_frames += 1;
        }
        if written_frames > 0 {
            let _ = self
                .producer
                .push_slice(&self.scratch[..written_frames * ch]);
        }
        written_frames
    }

    /// Seeks the stream cursor and signals the consumer to discard stale pre-seek samples.
    pub fn seek_to_frame(&mut self, frame: usize) {
        self.read_frame = frame.min(self.source_clip.frame_count);
        self.producer.request_flush();
    }

    /// Current read cursor inside the source clip.
    #[inline]
    pub const fn read_frame(&self) -> usize {
        self.read_frame
    }

    /// Actual allocated power-of-two ring buffer size in bytes.
    #[inline]
    pub fn buffer_bytes(&self) -> u64 {
        (self.producer.capacity() as u64).saturating_mul(core::mem::size_of::<f32>() as u64)
    }
}
