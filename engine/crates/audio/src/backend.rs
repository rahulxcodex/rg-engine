//! Audio output backends and drop-in real-time bridges for `cpal` (native) and Web Audio
//! `AudioWorklet` (browser WASM), plus headless server and offline WAV rendering backends.
//!
//! Note: Concrete OS audio bindings (`cpal`, Web Audio `AudioWorklet`/`wasm-bindgen`) and
//! compressed codecs (Opus/Vorbis/AAC) are host-side integration layers not linked in this
//! offline core crate.

use crate::bank::{AudioClip, BankError, encode_wav_pcm16};
use crate::mixer::{AudioCommand, AudioMixer, AudioMixerConfig, MixerReturnQueues};
use crate::spsc::{CommandConsumer, CommandProducer, SampleRingConsumer, command_ring};

/// Default pre-allocated quantum size in frames for planar scratch buffers.
pub const DEFAULT_MAX_QUANTUM_FRAMES: usize = 512;

/// Platform-neutral audio device backend trait.
pub trait AudioOutputBackend {
    /// Device output sample rate in Hz.
    fn sample_rate(&self) -> u32;
    /// Output channel count (`2` for stereo).
    fn channels(&self) -> u16;
    /// `true` while audio output is actively running.
    fn is_running(&self) -> bool;
    /// Estimated output device latency in milliseconds.
    fn output_latency_ms(&self) -> f32;
    /// Requests resume (browser gesture unlock or focus regain).
    fn resume(&mut self);
    /// Requests pause/silence (focus loss).
    fn pause(&mut self);
}

/// Dedicated Linux match-host backend: zero audio device, zero PCM rendering.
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
    fn output_latency_ms(&self) -> f32 {
        0.0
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

    /// Renders `frame_count` interleaved stereo frames (`len = frame_count * 2`).
    ///
    /// When paused via [`Self::pause`], returns silence without advancing the mixer.
    pub fn render_frames(&mut self, frame_count: usize) -> Vec<f32> {
        let mut out = vec![0.0_f32; frame_count * 2];
        if self.running {
            self.mixer.render_block(&mut out);
        }
        out
    }

    /// Renders `frame_count` stereo frames and encodes as 16-bit PCM WAV bytes.
    pub fn render_to_wav_pcm16(&mut self, frame_count: usize) -> Result<Vec<u8>, BankError> {
        let pcm = self.render_frames(frame_count);
        let clip = AudioClip::from_interleaved(pcm, self.mixer.sample_rate(), 2, None)?;
        encode_wav_pcm16(&clip)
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
    fn output_latency_ms(&self) -> f32 {
        self.mixer.output_latency_ms()
    }
    fn resume(&mut self) {
        self.running = true;
    }
    fn pause(&mut self) {
        self.running = false;
    }
}

/// Game-thread endpoints paired with an [`AudioRenderCallback`].
pub struct RealTimeBridgeHandle {
    /// Lock-free producer sending control commands to the audio thread.
    pub commands: CommandProducer<AudioCommand>,
    /// Lock-free consumer receiving retired `AudioClip` handles for off-RT deallocation.
    pub retired_clips: CommandConsumer<AudioClip>,
    /// Lock-free consumer receiving retired `SampleRingConsumer` handles for off-RT deallocation.
    pub retired_streams: CommandConsumer<SampleRingConsumer>,
    /// Lock-free consumer receiving released speech-ducking tokens.
    pub completed_duck_tokens: CommandConsumer<u64>,
}

impl RealTimeBridgeHandle {
    /// Drops any retired clips/streams queued from the audio thread and returns the count dropped.
    pub fn collect_retired(&mut self) -> usize {
        let mut count = 0usize;
        while self.retired_clips.try_pop().is_some() {
            count += 1;
        }
        while self.retired_streams.try_pop().is_some() {
            count += 1;
        }
        count
    }
}

/// Lock-free SPSC control/render bridge factory for real-time audio callbacks.
pub struct RealTimePullBridge;

impl RealTimePullBridge {
    /// Splits into `(handle, callback)` using pre-allocated SPSC command and GC return rings
    /// with default [`DEFAULT_MAX_QUANTUM_FRAMES`] planar scratch buffer.
    pub fn create(
        config: AudioMixerConfig,
        command_queue_capacity: usize,
    ) -> Option<(RealTimeBridgeHandle, AudioRenderCallback)> {
        Self::create_with_quantum(config, command_queue_capacity, DEFAULT_MAX_QUANTUM_FRAMES)
    }

    /// Same as [`Self::create`], specifying exact pre-allocated `max_quantum_frames` for
    /// [`AudioRenderCallback::render_planar_f32`].
    pub fn create_with_quantum(
        config: AudioMixerConfig,
        command_queue_capacity: usize,
        max_quantum_frames: usize,
    ) -> Option<(RealTimeBridgeHandle, AudioRenderCallback)> {
        let (cmd_tx, cmd_rx) = command_ring(command_queue_capacity)?;
        let gc_cap = config
            .max_voices
            .saturating_mul(8)
            .max(command_queue_capacity)
            .max(64);
        let (clip_tx, clip_rx) = command_ring(gc_cap)?;
        let (stream_tx, stream_rx) = command_ring(config.max_streams.saturating_mul(8).max(16))?;
        let (tok_tx, tok_rx) = command_ring(64)?;

        let mut mixer = AudioMixer::new(config);
        mixer.set_return_queues(MixerReturnQueues {
            retired_clips: clip_tx,
            retired_streams: stream_tx,
            completed_duck_tokens: tok_tx,
        });
        let quantum = max_quantum_frames.max(1);
        let samples = quantum.checked_mul(2)?;
        let mut planar_scratch = Vec::new();
        planar_scratch.try_reserve_exact(samples).ok()?;
        planar_scratch.resize(samples, 0.0);
        let callback = AudioRenderCallback {
            mixer,
            commands: cmd_rx,
            planar_scratch,
            max_quantum_frames: quantum,
        };
        let handle = RealTimeBridgeHandle {
            commands: cmd_tx,
            retired_clips: clip_rx,
            retired_streams: stream_rx,
            completed_duck_tokens: tok_rx,
        };
        Some((handle, callback))
    }
}

/// Consumer-side callback object owned exclusively by the real-time audio thread.
pub struct AudioRenderCallback {
    mixer: AudioMixer,
    commands: CommandConsumer<AudioCommand>,
    planar_scratch: Vec<f32>,
    max_quantum_frames: usize,
}

impl AudioRenderCallback {
    /// Renders interleaved stereo PCM (`[L0, R0, L1, R1, ...]`) without heap allocation.
    pub fn render_interleaved_f32(&mut self, out_interleaved: &mut [f32]) {
        self.mixer.drain_commands(&mut self.commands);
        self.mixer.render_block(out_interleaved);
    }

    /// Renders non-interleaved planar stereo PCM (`left`, `right`) for Web Audio `AudioWorklet`.
    ///
    /// Chunk-loops through the exact pre-allocated `planar_scratch` buffer so even callers passing
    /// buffers larger than `max_quantum_frames` trigger zero reallocations. Any mismatched tail
    /// between `left` and `right` is zero-filled cleanly.
    pub fn render_planar_f32(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.mixer.drain_commands(&mut self.commands);
        let frames = left.len().min(right.len());
        if left.len() > frames {
            left[frames..].fill(0.0);
        }
        if right.len() > frames {
            right[frames..].fill(0.0);
        }
        let mut offset = 0usize;
        while offset < frames {
            let chunk = (frames - offset).min(self.max_quantum_frames);
            let needed = chunk * 2;
            self.mixer.render_block(&mut self.planar_scratch[..needed]);
            for i in 0..chunk {
                left[offset + i] = self.planar_scratch[i * 2];
                right[offset + i] = self.planar_scratch[i * 2 + 1];
            }
            offset += chunk;
        }
    }

    /// Output sample rate in Hz.
    #[inline]
    pub const fn sample_rate(&self) -> u32 {
        self.mixer.sample_rate()
    }

    /// Fixed chunk size pre-allocated inside `planar_scratch`.
    #[inline]
    pub const fn max_quantum_frames(&self) -> usize {
        self.max_quantum_frames
    }

    /// Mixer lookahead / configured output latency in milliseconds.
    #[inline]
    pub const fn output_latency_ms(&self) -> f32 {
        self.mixer.output_latency_ms()
    }

    /// Snapshot of mixer telemetry for diagnostics (call from a safe inspection point).
    pub fn status(
        &self,
        awaiting_user_gesture: bool,
        decoded_bank_bytes: u64,
    ) -> rg_core::AudioStatusSnapshot {
        self.mixer.status(awaiting_user_gesture, decoded_bank_bytes)
    }

    /// Current active rendered voice count.
    pub fn active_voice_count(&self) -> usize {
        self.mixer.active_voice_count()
    }

    /// Current attached live stream buffer bytes.
    pub fn stream_buffer_bytes(&self) -> u64 {
        self.mixer.stream_buffer_bytes()
    }

    /// Current monotonic rendered frame cursor.
    #[inline]
    pub const fn sample_cursor(&self) -> u64 {
        self.mixer.sample_cursor()
    }

    /// Reads current target gain of a bus (for verifying route-change transfers).
    pub fn bus_gain_target(&self, bus: crate::mixer::AudioBus) -> f32 {
        self.mixer.bus_gain_target(bus)
    }
}
