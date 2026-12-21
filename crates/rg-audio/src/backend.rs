//! Audio output backends and drop-in real-time bridges for `cpal` (Android/Windows/Linux)
//! and Web Audio `AudioWorklet` (browser WASM), plus headless server & offline WAV rendering.

use crate::bank::{encode_wav_pcm16, AudioClip, BankError};
use crate::mixer::{AudioCommand, AudioMixer, AudioMixerConfig};
use crate::spsc::{command_ring, CommandConsumer, CommandProducer};

/// Platform-neutral audio device backend trait.
pub trait AudioOutputBackend {
    /// Device output sample rate in Hz.
    fn sample_rate(&self) -> u32;
    /// Output channel count (typically 2 for stereo).
    fn channels(&self) -> u16;
    /// `true` while audio output is actively running.
    fn is_running(&self) -> bool;
    /// Requests resume (e.g., after browser gesture or Android focus regain).
    fn resume(&mut self);
    /// Requests pause/fade (e.g., Android focus loss).
    fn pause(&mut self);
}

/// Dedicated Linux match-host backend: zero audio device, zero PCM rendering.
///
/// The server runs only `rg_audio::occurrence` and `rg_audio::hearing`.
#[derive(Debug, Default, Clone, Copy)]
pub struct HeadlessAudioBackend;

impl AudioOutputBackend for HeadlessAudioBackend {
    fn sample_rate(&self) -> u32 {
        0
    }
    fn channels(&self) -> u16 {
        0
    }
    fn is_running(&self) -> bool {
        false
    }
    fn resume(&mut self) {}
    fn pause(&mut self) {}
}

/// Offline stereo render backend for deterministic tests, CI golden checks, and WAV capture.
pub struct OfflineRenderBackend {
    /// Underlying mixer instance.
    pub mixer: AudioMixer,
    running: bool,
}

impl OfflineRenderBackend {
    /// Creates an offline renderer at `config.sample_rate`.
    pub fn new(config: AudioMixerConfig) -> Self {
        Self {
            mixer: AudioMixer::new(config),
            running: true,
        }
    }

    /// Renders `frame_count` stereo frames into an interleaved buffer (`len = frame_count * 2`).
    pub fn render_frames(&mut self, frame_count: usize) -> Vec<f32> {
        let mut out = vec![0.0_f32; frame_count * 2];
        self.mixer.render_block(&mut out);
        out
    }

    /// Renders `frame_count` stereo frames and encodes as 16-bit PCM WAV bytes.
    pub fn render_to_wav_pcm16(&mut self, frame_count: usize) -> Result<Vec<u8>, BankError> {
        let pcm = self.render_frames(frame_count);
        let clip = AudioClip::from_interleaved(pcm, self.mixer.sample_rate(), 2, None)?;
        Ok(encode_wav_pcm16(&clip))
    }
}

impl AudioOutputBackend for OfflineRenderBackend {
    fn sample_rate(&self) -> u32 {
        self.mixer.sample_rate()
    }
    fn channels(&self) -> u16 {
        2
    }
    fn is_running(&self) -> bool {
        self.running
    }
    fn resume(&mut self) {
        self.running = true;
    }
    fn pause(&mut self) {
        self.running = false;
    }
}

/// Thread-safe lock-free control/render pair ready to drop straight into:
/// - **Native (`cpal`)**: pass [`AudioRenderCallback`] into `device.build_output_stream(...)`
///   and call `render_interleaved_f32(data)`.
/// - **Browser (Web Audio `AudioWorklet`)**: call `render_planar_f32(left, right)`.
pub struct RealTimePullBridge;

impl RealTimePullBridge {
    /// Splits into `(producer, callback)` communicating solely through a pre-allocated
    /// lock-free SPSC [`CommandRingBuffer`](crate::spsc::CommandProducer).
    pub fn create(
        config: AudioMixerConfig,
        command_queue_capacity: usize,
    ) -> (CommandProducer<AudioCommand>, AudioRenderCallback) {
        let (producer, consumer) = command_ring(command_queue_capacity);
        let callback = AudioRenderCallback {
            mixer: AudioMixer::new(config),
            commands: consumer,
            planar_scratch: Vec::with_capacity(512 * 2),
        };
        (producer, callback)
    }
}

/// Consumer-side callback object owned exclusively by the real-time audio thread.
pub struct AudioRenderCallback {
    mixer: AudioMixer,
    commands: CommandConsumer<AudioCommand>,
    planar_scratch: Vec<f32>,
}

impl AudioRenderCallback {
    /// Renders interleaved stereo PCM (`[L0, R0, L1, R1, ...]`) directly into a `cpal` slice.
    /// Zero allocations and zero locks!
    pub fn render_interleaved_f32(&mut self, out_interleaved: &mut [f32]) {
        self.mixer.drain_commands(&mut self.commands);
        self.mixer.render_block(out_interleaved);
    }

    /// Renders non-interleaved planar stereo PCM (`left`, `right`) directly for Web Audio `AudioWorklet`.
    pub fn render_planar_f32(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.mixer.drain_commands(&mut self.commands);
        let frames = left.len().min(right.len());
        let needed = frames * 2;
        if self.planar_scratch.len() < needed {
            // Only grows once during setup if caller ever sends a larger quantum than 512 frames.
            self.planar_scratch.resize(needed, 0.0);
        }
        self.mixer.render_block(&mut self.planar_scratch[..needed]);
        for i in 0..frames {
            left[i] = self.planar_scratch[i * 2];
            right[i] = self.planar_scratch[i * 2 + 1];
        }
    }

    /// Output sample rate in Hz.
    #[inline]
    pub const fn sample_rate(&self) -> u32 {
        self.mixer.sample_rate()
    }
}
