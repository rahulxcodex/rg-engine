//! Real-time zero-allocation audio mixer: buses, voice allocator, loop virtualization,
//! prediction/confirmation cue deduplication, speech ducking tokens, sample clock anchoring,
//! and lock-free command handling (`docs/logic/03-audio.md` §03.3).

use std::collections::{HashMap, HashSet};

use rg_contracts::{
    ActorId, AudioStatusSnapshot, AuthorizedPosition, Basis, CueKey, GrantRevision, Vec3,
};

use crate::bank::AudioClip;
use crate::dsp::{
    BinauralPanner, BiquadLowPass, DiffuseReverb, EqualPowerPanner, OnePoleSmoother, PeakLimiter,
    ReverbPreset,
};
use crate::spsc::CommandConsumer;

/// Output routing buses with independent user volume controls (`docs/systems/03-audio.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum AudioBus {
    /// World sound effects (footsteps, impacts, distant gunfire, physics).
    World = 0,
    /// Player's own foreground actions (local shot, reload, melee).
    Local = 1,
    /// Dialogue / story voice lines (triggers music ducking!).
    Speech = 2,
    /// Team pings / communication cues.
    Communication = 3,
    /// Room ambience loops.
    Ambience = 4,
    /// Musical score (attenuated by active speech ducking tokens).
    Music = 5,
    /// Interface clicks, prompts, menu cues (always listener-space).
    Ui = 6,
}

impl AudioBus {
    /// Total number of buses.
    pub const COUNT: usize = 7;
}

/// Priority classes governing voice reservation and stealing (`docs/logic/03-audio.md` §03.3 step 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum VoiceClass {
    /// Ambient loops (lowest priority, virtualized when evicted).
    Ambience = 0,
    /// Background music.
    Music = 1,
    /// Distant/ordinary world SFX.
    WorldSfx = 2,
    /// UI cues.
    Ui = 3,
    /// Local player actions.
    LocalAction = 4,
    /// Active speech/dialogue (reserved capacity!).
    Speech = 5,
    /// Critical hazards: grenade fuse warnings, incoming threats (highest priority, reserved capacity!).
    Hazard = 6,
}

/// Listener position and canonical orthonormal basis (`+X` right, `+Y` up, `-Z` forward).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ListenerTransform {
    /// Eye/ear position in world meters.
    pub position: Vec3,
    /// Canonical right-handed basis (`forward = -Z`).
    pub basis: Basis,
}

impl Default for ListenerTransform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            basis: Basis::default(),
        }
    }
}

/// Converts simulation ticks + subtick fractions into exact sample offsets within the audio timeline
/// (`docs/logic/03-audio.md` §03.3 step 4).
///
/// At 48 kHz and 60 Hz tick rate, one tick spans **exactly 800 frames**!
#[derive(Debug, Clone, Copy)]
pub struct SampleClockAnchor {
    /// Audio sample rate in Hz.
    pub sample_rate: u32,
    /// Simulation tick rate in Hz.
    pub tick_hz: u64,
    /// Sample frame corresponding to `anchor_tick`.
    pub anchor_sample: u64,
    /// Tick corresponding to `anchor_sample`.
    pub anchor_tick: u64,
    /// Fractional sample remainder accumulated across non-integer tick ratios.
    pub fractional_sample_carry: f64,
}

impl SampleClockAnchor {
    /// Initializes an anchor mapping `anchor_tick` to `anchor_sample`.
    pub fn new(sample_rate: u32, tick_hz: u64, anchor_tick: u64, anchor_sample: u64) -> Self {
        Self {
            sample_rate: sample_rate.max(4_000),
            tick_hz: tick_hz.max(1),
            anchor_sample,
            anchor_tick,
            fractional_sample_carry: 0.0,
        }
    }

    /// Frames spanned by one simulation tick (exact `800.0` at 48 kHz / 60 Hz).
    #[inline]
    pub fn frames_per_tick(&self) -> f64 {
        self.sample_rate as f64 / self.tick_hz as f64
    }

    /// Computes the exact target sample cursor for `(tick, subtick_fraction)`.
    pub fn sample_for_tick(&self, tick: u64, subtick_fraction: f64) -> u64 {
        let dt_ticks = (tick as f64 - self.anchor_tick as f64) + subtick_fraction.clamp(0.0, 1.0);
        let offset = (dt_ticks * self.frames_per_tick()).round();
        if offset >= 0.0 {
            self.anchor_sample.saturating_add(offset as u64)
        } else {
            self.anchor_sample.saturating_sub((-offset) as u64)
        }
    }

    /// Computes the relative frame offset inside a render block starting at `block_start_sample`.
    /// Returns `0` for slightly late events and `None` if far past the end of this block.
    pub fn offset_in_block(
        &self,
        tick: u64,
        subtick_fraction: f64,
        block_start_sample: u64,
        block_frames: usize,
    ) -> Option<usize> {
        let target = self.sample_for_tick(tick, subtick_fraction);
        if target < block_start_sample {
            Some(0)
        } else {
            let rel = target - block_start_sample;
            if rel < block_frames as u64 {
                Some(rel as usize)
            } else {
                None
            }
        }
    }
}

/// Deduplication ledger tracking predicted & confirmed `CueKey`s so network confirmation
/// never double-plays a local sound (`docs/logic/03-audio.md` §03.3 step 1).
#[derive(Debug, Default)]
pub struct CueLedger {
    played_predicted: HashSet<CueKey>,
    played_confirmed: HashSet<CueKey>,
    insertion_order: Vec<CueKey>,
    max_entries: usize,
}

impl CueLedger {
    /// Creates a bounded deduplication ledger.
    pub fn new(max_entries: usize) -> Self {
        Self {
            played_predicted: HashSet::new(),
            played_confirmed: HashSet::new(),
            insertion_order: Vec::new(),
            max_entries: max_entries.max(64),
        }
    }

    /// Returns `true` if this cue should actually trigger a new voice, or `false` if duplicate.
    pub fn register(&mut self, key: CueKey, is_predicted: bool) -> bool {
        if is_predicted {
            if self.played_predicted.contains(&key) || self.played_confirmed.contains(&key) {
                return false;
            }
            self.played_predicted.insert(key);
        } else {
            if self.played_confirmed.contains(&key) {
                return false;
            }
            self.played_confirmed.insert(key);
            // If prediction already played this exact key, consume confirmation silently!
            if self.played_predicted.contains(&key) {
                return false;
            }
        }
        self.insertion_order.push(key);
        if self.insertion_order.len() > self.max_entries {
            let oldest = self.insertion_order.remove(0);
            self.played_predicted.remove(&oldest);
            self.played_confirmed.remove(&oldest);
        }
        true
    }

    /// Clears history (e.g., on checkpoint restore / new playback generation).
    pub fn clear(&mut self) {
        self.played_predicted.clear();
        self.played_confirmed.clear();
        self.insertion_order.clear();
    }
}

/// Request sent to the real-time mixer to start one voice.
#[derive(Debug, Clone)]
pub struct VoicePlayRequest {
    /// Unique cue key (for deduplication, rejection fade, and revocation).
    pub cue_key: CueKey,
    /// Shared immutable audio clip.
    pub clip: AudioClip,
    /// Routing bus.
    pub bus: AudioBus,
    /// Priority class.
    pub class: VoiceClass,
    /// Authorized position (listener-local, coarse-region nondirectional, or exact world point).
    pub position: AuthorizedPosition,
    /// Base linear gain (before distance/occlusion/bus/master).
    pub gain: f32,
    /// Pitch multiplier (default `1.0`).
    pub pitch: f32,
    /// Reference radius for distance attenuation (meters).
    pub ref_radius_m: f32,
    /// Maximum audible cutoff range (meters).
    pub max_range_m: f32,
    /// Low-pass occlusion cutoff Hz (`18000` = unobstructed, e.g., `900` = closed door).
    pub occlusion_cutoff_hz: f32,
    /// Reverb send fraction `[0.0, 1.0]`.
    pub reverb_send: f32,
    /// Whether this voice loops continuously (eligible for silent virtualization).
    pub looping: bool,
    /// Optional start offset in frames inside this block (for sample-accurate tick scheduling).
    pub start_delay_frames: usize,
    /// Optional starting frame inside the clip (for seeking / loop resume).
    pub start_clip_frame: f64,
    /// Playback generation.
    pub playback_gen: u32,
    /// Source actor & generation (for immediate revocation).
    pub source_actor: Option<(ActorId, u32)>,
    /// Grant revision.
    pub grant_revision: GrantRevision,
    /// If `Some(token)`, holds a speech-ducking token until voice ends or is skipped.
    pub duck_token: Option<u64>,
    /// Optional tag identifying a predicted cue awaiting confirmation.
    pub is_predicted: bool,
}

/// Lock-free commands dispatched from simulation/game thread to the real-time audio callback.
#[derive(Debug, Clone)]
pub enum AudioCommand {
    /// Starts a voice.
    Play(Box<VoicePlayRequest>),
    /// Updates listener transform.
    SetListener(ListenerTransform),
    /// Updates gain for one bus (`0.0..=2.0`).
    SetBusGain {
        /// Target bus.
        bus: AudioBus,
        /// Linear gain.
        gain: f32,
    },
    /// Mutes/unmutes a single bus or master output without affecting AI hearing!
    SetMasterMuted(bool),
    /// Sets master gain.
    SetMasterGain(f32),
    /// Smoothly updates a live voice's occlusion cutoff (e.g., door opening/closing).
    UpdateOcclusion {
        /// Cue key to update.
        cue_key: CueKey,
        /// Target low-pass cutoff (Hz).
        cutoff_hz: f32,
        /// Target direct gain multiplier.
        gain_mult: f32,
    },
    /// Rejects a predicted cue (fades sustained loops immediately).
    RejectPrediction(CueKey),
    /// Stops a voice cleanly (used when skipping dialogue lines; releases ducking token!).
    StopCue {
        /// Target cue key.
        cue_key: CueKey,
        /// Fade-out duration in milliseconds.
        fade_ms: f32,
    },
    /// Immediately cuts active voices & localized tails owned by a revoked actor/generation.
    RevokeSource {
        /// Actor whose visibility/disclosure was revoked.
        actor: ActorId,
        /// Minimum revoked generation (or matching).
        actor_gen: u32,
    },
    /// Transitions active room reverb preset smoothly.
    SetReverbPreset(ReverbPreset),
    /// Toggles headphone binaural spatialization (ITD/ILD/pinna) vs equal-power stereo.
    SetHeadphoneSpatialization(bool),
    /// Releases a specific music ducking token (safe on dialogue skip).
    ReleaseDuckToken(u64),
    /// Resets playback state for checkpoint restore or new playback generation.
    ResetGeneration {
        /// New playback generation ID.
        playback_gen: u32,
        /// Flush reverb tails immediately.
        flush_reverb: bool,
    },
}

/// Configuration for [`AudioMixer`].
#[derive(Debug, Clone, Copy)]
pub struct AudioMixerConfig {
    /// Output sample rate (Hz, e.g., `48_000`).
    pub sample_rate: u32,
    /// Maximum simultaneous rendered voices (e.g., `32` Android baseline, `64` PC).
    pub max_voices: usize,
    /// Reserved slots protected for [`VoiceClass::Hazard`] cues (fuse warnings!).
    pub reserved_hazard_voices: usize,
    /// Reserved slots protected for [`VoiceClass::Speech`] cues.
    pub reserved_speech_voices: usize,
    /// Enable headphone binaural spatialization by default.
    pub headphone_spatialization: bool,
    /// Linear peak ceiling (`0.944` ≈ `-0.5 dBFS`).
    pub limiter_ceiling: f32,
    /// Music gain multiplier while at least one speech ducking token is held (e.g., `0.35`).
    pub speech_duck_music_gain: f32,
}

impl Default for AudioMixerConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48_000,
            max_voices: 32,
            reserved_hazard_voices: 4,
            reserved_speech_voices: 4,
            headphone_spatialization: false,
            limiter_ceiling: 0.944,
            speech_duck_music_gain: 0.35,
        }
    }
}

struct ActiveVoice {
    req: VoicePlayRequest,
    playhead: f64,
    start_delay: usize,
    age_samples: u64,
    fade_gain: OnePoleSmoother,
    cutoff_smoother: OnePoleSmoother,
    direct_gain_mult: OnePoleSmoother,
    occlusion_lpf_l: BiquadLowPass,
    occlusion_lpf_r: BiquadLowPass,
    binaural: BinauralPanner,
    stopping: bool,
    virtualized: bool,
}

impl ActiveVoice {
    fn new(req: VoicePlayRequest, sample_rate: u32) -> Self {
        let cutoff = req.occlusion_cutoff_hz.clamp(80.0, sample_rate as f32 * 0.48);
        let delay = req.start_delay_frames;
        let playhead = req.start_clip_frame;
        Self {
            req,
            playhead,
            start_delay: delay,
            age_samples: 0,
            fade_gain: OnePoleSmoother::new(1.0, 12.0, sample_rate),
            cutoff_smoother: OnePoleSmoother::new(cutoff, 25.0, sample_rate),
            direct_gain_mult: OnePoleSmoother::new(1.0, 20.0, sample_rate),
            occlusion_lpf_l: BiquadLowPass::new(sample_rate, cutoff),
            occlusion_lpf_r: BiquadLowPass::new(sample_rate, cutoff),
            binaural: BinauralPanner::new(sample_rate),
            stopping: false,
            virtualized: false,
        }
    }

    fn predicted_audible_gain(&self, listener_pos: Vec3) -> f32 {
        let dist_gain = match self.req.position {
            AuthorizedPosition::Exact(pos) => {
                let d = listener_pos.distance(pos);
                if d >= self.req.max_range_m {
                    0.0
                } else {
                    let r = self.req.ref_radius_m.max(0.1);
                    let atten = r / d.max(r);
                    atten * self.direct_gain_mult.current()
                }
            }
            AuthorizedPosition::CoarseRegion(_) | AuthorizedPosition::ListenerLocal => 1.0,
        };
        (self.req.gain * dist_gain).max(0.0)
    }

    fn advance_loop_or_finish(&mut self, step: f64) -> bool {
        self.playhead += step;
        self.age_samples = self.age_samples.saturating_add(1);
        let fc = self.req.clip.frame_count;
        if fc == 0 {
            return true;
        }
        if self.req.looping {
            let (ls, le) = self.req.clip.loop_range.unwrap_or((0, fc));
            let len = (le.saturating_sub(ls)).max(1) as f64;
            if self.playhead >= le as f64 {
                self.playhead = ls as f64 + ((self.playhead - ls as f64) % len);
            }
            false
        } else {
            self.playhead >= fc as f64
        }
    }
}

/// Real-time stereo mixer safe to run inside a CPAL callback or Web Audio `AudioWorklet`.
///
/// After initialization, [`AudioMixer::render_block`] performs **no locks, no file I/O,
/// and no unbounded allocations**.
pub struct AudioMixer {
    config: AudioMixerConfig,
    listener: ListenerTransform,
    bus_gains: [OnePoleSmoother; AudioBus::COUNT],
    master_gain: OnePoleSmoother,
    master_muted: bool,
    music_duck_smoother: OnePoleSmoother,
    duck_tokens: HashSet<u64>,
    voices: Vec<ActiveVoice>,
    virtual_loops: HashMap<CueKey, ActiveVoice>,
    reverb: DiffuseReverb,
    limiter: PeakLimiter,
    playback_gen: u32,
    sample_cursor: u64,
    dropped_voices: u64,
    underruns: u64,
    recent_peak: f32,
}

impl AudioMixer {
    /// Allocates mixer state with pre-reserved voice slots.
    pub fn new(config: AudioMixerConfig) -> Self {
        let sr = config.sample_rate.max(4_000);
        let bus_gains = [OnePoleSmoother::new(1.0, 15.0, sr); AudioBus::COUNT];
        Self {
            config,
            listener: ListenerTransform::default(),
            bus_gains,
            master_gain: OnePoleSmoother::new(1.0, 15.0, sr),
            master_muted: false,
            music_duck_smoother: OnePoleSmoother::new(1.0, 120.0, sr),
            duck_tokens: HashSet::new(),
            voices: Vec::with_capacity(config.max_voices.max(4)),
            virtual_loops: HashMap::new(),
            reverb: DiffuseReverb::new(sr, ReverbPreset::SMALL_ROOM),
            limiter: PeakLimiter::new(sr, config.limiter_ceiling, 75.0),
            playback_gen: 1,
            sample_cursor: 0,
            dropped_voices: 0,
            underruns: 0,
            recent_peak: 0.0,
        }
    }

    /// Current output sample rate (Hz).
    #[inline]
    pub const fn sample_rate(&self) -> u32 {
        self.config.sample_rate
    }

    /// Current monotonic rendered sample frame cursor.
    #[inline]
    pub const fn sample_cursor(&self) -> u64 {
        self.sample_cursor
    }

    /// Applies one control command immediately (also drained lock-free by `drain_commands`).
    pub fn apply_command(&mut self, cmd: AudioCommand) {
        match cmd {
            AudioCommand::Play(req) => self.start_voice(*req),
            AudioCommand::SetListener(t) => self.listener = t,
            AudioCommand::SetBusGain { bus, gain } => {
                self.bus_gains[bus as usize].set_target(gain.clamp(0.0, 2.0));
            }
            AudioCommand::SetMasterMuted(muted) => self.master_muted = muted,
            AudioCommand::SetMasterGain(gain) => self.master_gain.set_target(gain.clamp(0.0, 2.0)),
            AudioCommand::UpdateOcclusion {
                cue_key,
                cutoff_hz,
                gain_mult,
            } => {
                for v in &mut self.voices {
                    if v.req.cue_key == cue_key {
                        v.cutoff_smoother
                            .set_target(cutoff_hz.clamp(80.0, self.config.sample_rate as f32 * 0.48));
                        v.direct_gain_mult.set_target(gain_mult.clamp(0.0, 2.0));
                    }
                }
            }
            AudioCommand::RejectPrediction(key) => {
                for v in &mut self.voices {
                    if v.req.cue_key == key && v.req.is_predicted {
                        v.stopping = true;
                        v.fade_gain.set_time_constant_ms(20.0, self.config.sample_rate);
                        v.fade_gain.set_target(0.0);
                    }
                }
                self.virtual_loops.remove(&key);
            }
            AudioCommand::StopCue { cue_key, fade_ms } => {
                for v in &mut self.voices {
                    if v.req.cue_key == cue_key {
                        v.stopping = true;
                        v.fade_gain
                            .set_time_constant_ms(fade_ms.max(1.0), self.config.sample_rate);
                        v.fade_gain.set_target(0.0);
                        if let Some(tok) = v.req.duck_token {
                            self.duck_tokens.remove(&tok);
                        }
                    }
                }
                if let Some(vl) = self.virtual_loops.remove(&cue_key) {
                    if let Some(tok) = vl.req.duck_token {
                        self.duck_tokens.remove(&tok);
                    }
                }
                self.update_duck_target();
            }
            AudioCommand::RevokeSource { actor, actor_gen } => {
                // Immediate cut — zero lingering fade, tail, or direction cue after revocation!
                self.voices.retain(|v| {
                    let keep = !matches!(v.req.source_actor, Some((a, g)) if a == actor && g <= actor_gen);
                    if !keep {
                        if let Some(tok) = v.req.duck_token {
                            self.duck_tokens.remove(&tok);
                        }
                    }
                    keep
                });
                self.virtual_loops.retain(|_, v| {
                    !matches!(v.req.source_actor, Some((a, g)) if a == actor && g <= actor_gen)
                });
                self.update_duck_target();
            }
            AudioCommand::SetReverbPreset(preset) => self.reverb.set_preset(preset),
            AudioCommand::SetHeadphoneSpatialization(on) => {
                self.config.headphone_spatialization = on;
            }
            AudioCommand::ReleaseDuckToken(tok) => {
                self.duck_tokens.remove(&tok);
                self.update_duck_target();
            }
            AudioCommand::ResetGeneration {
                playback_gen,
                flush_reverb,
            } => {
                self.playback_gen = playback_gen;
                self.voices.clear();
                self.virtual_loops.clear();
                self.duck_tokens.clear();
                self.update_duck_target();
                if flush_reverb {
                    self.reverb.reset();
                    self.limiter.reset();
                }
            }
        }
    }

    /// Drains all pending lock-free commands from the simulation thread.
    pub fn drain_commands(&mut self, consumer: &mut CommandConsumer<AudioCommand>) {
        while let Some(cmd) = consumer.try_pop() {
            self.apply_command(cmd);
        }
    }

    /// Records a stream underrun (called when an outer streaming buffer starves).
    pub fn record_underrun(&mut self) {
        self.underruns = self.underruns.saturating_add(1);
    }

    fn update_duck_target(&mut self) {
        let target = if self.duck_tokens.is_empty() {
            1.0
        } else {
            self.config.speech_duck_music_gain.clamp(0.0, 1.0)
        };
        self.music_duck_smoother.set_target(target);
    }

    fn start_voice(&mut self, req: VoicePlayRequest) {
        if req.playback_gen < self.playback_gen {
            return; // Ignore stale commands from prior checkpoint generation.
        }
        if let Some(tok) = req.duck_token {
            self.duck_tokens.insert(tok);
            self.update_duck_target();
        }

        // Enforce voice capacity while protecting reserved Hazard and Speech slots.
        if self.voices.len() >= self.config.max_voices {
            let candidate_gain = {
                let tmp = ActiveVoice::new(req.clone(), self.config.sample_rate);
                tmp.predicted_audible_gain(self.listener.position)
            };
            if let Some(victim_idx) = self.find_steal_candidate(req.class, candidate_gain) {
                let mut victim = self.voices.swap_remove(victim_idx);
                if victim.req.looping {
                    // Virtualize loop: preserve sample clock silently!
                    victim.virtualized = true;
                    self.virtual_loops.insert(victim.req.cue_key, victim);
                } else {
                    self.dropped_voices = self.dropped_voices.saturating_add(1);
                    if let Some(tok) = victim.req.duck_token {
                        self.duck_tokens.remove(&tok);
                        self.update_duck_target();
                    }
                }
            } else {
                // No eligible victim (e.g., mix full of hazards/speech) — virtualize loop or drop.
                if req.looping {
                    let mut vl = ActiveVoice::new(req, self.config.sample_rate);
                    vl.virtualized = true;
                    self.virtual_loops.insert(vl.req.cue_key, vl);
                } else {
                    self.dropped_voices = self.dropped_voices.saturating_add(1);
                }
                return;
            }
        }

        self.voices.push(ActiveVoice::new(req, self.config.sample_rate));
    }

    fn find_steal_candidate(&self, incoming_class: VoiceClass, incoming_gain: f32) -> Option<usize> {
        let mut best: Option<(usize, VoiceClass, f32, u64, CueKey)> = None;
        let hazard_count = self
            .voices
            .iter()
            .filter(|v| v.req.class == VoiceClass::Hazard)
            .count();
        let speech_count = self
            .voices
            .iter()
            .filter(|v| v.req.class == VoiceClass::Speech)
            .count();

        for (i, v) in self.voices.iter().enumerate() {
            // Protect reserved hazard & speech slots unless incoming is same/higher priority.
            if v.req.class == VoiceClass::Hazard
                && hazard_count <= self.config.reserved_hazard_voices
                && incoming_class < VoiceClass::Hazard
            {
                continue;
            }
            if v.req.class == VoiceClass::Speech
                && speech_count <= self.config.reserved_speech_voices
                && incoming_class < VoiceClass::Speech
            {
                continue;
            }
            let gain = v.predicted_audible_gain(self.listener.position);
            // Only steal if incoming outranks class OR same class with meaningfully higher audibility.
            let eligible = incoming_class > v.req.class
                || (incoming_class == v.req.class && incoming_gain >= gain * 0.99);
            if !eligible {
                continue;
            }

            let rank = (v.req.class, gain, u64::MAX - v.age_samples, v.req.cue_key);
            let is_worse = match &best {
                None => true,
                Some((_, bc, bg, ba, bk)) => {
                    rank.0 < *bc
                        || (rank.0 == *bc && rank.1 < *bg)
                        || (rank.0 == *bc && (rank.1 - *bg).abs() < 1e-4 && rank.2 > *ba)
                        || (rank.0 == *bc
                            && (rank.1 - *bg).abs() < 1e-4
                            && rank.2 == *ba
                            && rank.3 < *bk)
                }
            };
            if is_worse {
                best = Some((i, rank.0, rank.1, rank.2, rank.3));
            }
        }
        best.map(|(idx, _, _, _, _)| idx)
    }

    /// Renders `out_stereo.len() / 2` interleaved stereo frames (`[L0, R0, L1, R1, ...]`).
    ///
    /// Real-time safe: zero locks, zero file I/O, zero allocations during ordinary playback.
    pub fn render_block(&mut self, out_stereo: &mut [f32]) {
        let frames = out_stereo.len() / 2;
        if frames == 0 {
            return;
        }
        let sr = self.config.sample_rate as f32;
        let use_binaural = self.config.headphone_spatialization;
        let listener_pos = self.listener.position;
        let listener_basis = self.listener.basis;
        let mut block_peak = 0.0_f32;

        // Precompute spatial terms once per voice per block (reduces trig cost on phones!).
        for f in 0..frames {
            let mut dry_l = 0.0_f32;
            let mut dry_r = 0.0_f32;
            let mut reverb_send_mono = 0.0_f32;
            let master = self.master_gain.next_sample();
            let duck = self.music_duck_smoother.next_sample();

            let mut bus_g = [1.0_f32; AudioBus::COUNT];
            for (i, bg) in self.bus_gains.iter_mut().enumerate() {
                bus_g[i] = bg.next_sample();
            }

            let mut i = 0;
            while i < self.voices.len() {
                let v = &mut self.voices[i];
                if v.start_delay > 0 {
                    v.start_delay -= 1;
                    i += 1;
                    continue;
                }

                let raw_cutoff = v.cutoff_smoother.next_sample();
                v.occlusion_lpf_l.set_cutoff(raw_cutoff);
                v.occlusion_lpf_r.set_cutoff(raw_cutoff);
                let fade = v.fade_gain.next_sample();
                let occ_gain = v.direct_gain_mult.next_sample();

                let mut g_bus = bus_g[v.req.bus as usize];
                if v.req.bus == AudioBus::Music {
                    g_bus *= duck;
                }
                let total_gain = v.req.gain * fade * occ_gain * g_bus;

                let (vl, vr) = match v.req.position {
                    AuthorizedPosition::ListenerLocal | AuthorizedPosition::CoarseRegion(_) => {
                        // Nondirectional! Never infer pan or exact distance for coarse regions.
                        let s_l = v.req.clip.sample_hermite(v.playhead, 0);
                        let s_r = if v.req.clip.channels >= 2 {
                            v.req.clip.sample_hermite(v.playhead, 1)
                        } else {
                            s_l
                        };
                        (
                            v.occlusion_lpf_l.process(s_l) * total_gain,
                            v.occlusion_lpf_r.process(s_r) * total_gain,
                        )
                    }
                    AuthorizedPosition::Exact(pos) => {
                        let offset = pos - listener_pos;
                        let dist = offset.length();
                        let atten = if dist >= v.req.max_range_m {
                            0.0
                        } else {
                            let r = v.req.ref_radius_m.max(0.1);
                            (r / dist.max(r)).clamp(0.0, 1.0)
                        };
                        let local = listener_basis.world_to_listener(offset);
                        let dir = if dist > 1e-4 {
                            local / dist
                        } else {
                            Vec3::new(0.0, 0.0, 1.0)
                        };
                        let mono = v.req.clip.sample_hermite(v.playhead, 0);
                        let filtered = v.occlusion_lpf_l.process(mono) * total_gain * atten;
                        if use_binaural {
                            v.binaural.process(filtered, dir.x, dir.z)
                        } else {
                            let (pl, pr) = EqualPowerPanner::gains(dir.x);
                            (filtered * pl, filtered * pr)
                        }
                    }
                };

                dry_l += vl;
                dry_r += vr;
                // Only localized / non-UI voices feed room reverb send.
                if !matches!(v.req.bus, AudioBus::Ui | AudioBus::Music) {
                    reverb_send_mono += (vl + vr) * 0.5 * v.req.reverb_send;
                }

                let step = (v.req.clip.sample_rate as f64 / sr as f64) * v.req.pitch.max(0.1) as f64;
                let ended = v.advance_loop_or_finish(step);
                let faded_out = v.stopping && fade <= 1e-4;

                if ended || faded_out {
                    let finished = self.voices.swap_remove(i);
                    if let Some(tok) = finished.req.duck_token {
                        self.duck_tokens.remove(&tok);
                        self.update_duck_target();
                    }
                } else {
                    i += 1;
                }
            }

            // Advance virtualized loop clocks silently (zero allocations on audio callback).
            self.virtual_loops.retain(|_, v| {
                let step = (v.req.clip.sample_rate as f64 / sr as f64) * v.req.pitch.max(0.1) as f64;
                !v.advance_loop_or_finish(step)
            });

            let (rev_l, rev_r) = self.reverb.process_mono(reverb_send_mono);
            let mut sum_l = (dry_l + rev_l) * master;
            let mut sum_r = (dry_r + rev_r) * master;

            if self.master_muted {
                sum_l = 0.0;
                sum_r = 0.0;
            }

            let (lim_l, lim_r) = self.limiter.process_stereo(sum_l, sum_r);
            out_stereo[f * 2] = lim_l;
            out_stereo[f * 2 + 1] = lim_r;
            block_peak = block_peak.max(lim_l.abs().max(lim_r.abs()));
            self.sample_cursor = self.sample_cursor.saturating_add(1);
        }

        self.recent_peak = block_peak;
    }

    /// Reads current telemetry snapshot without mutating mix state.
    pub fn status(&self, awaiting_user_gesture: bool, decoded_bank_bytes: usize, stream_buffer_bytes: usize) -> AudioStatusSnapshot {
        AudioStatusSnapshot {
            active_voices: self.voices.len() as u32,
            virtualized_voices: self.virtual_loops.len() as u32,
            dropped_voices: self.dropped_voices,
            underruns: self.underruns,
            decoded_bank_bytes,
            stream_buffer_bytes,
            peak_linear: self.recent_peak,
            awaiting_user_gesture,
            sample_rate: self.config.sample_rate,
            playback_gen: self.playback_gen,
        }
    }

    /// Returns number of active rendered voices.
    #[inline]
    pub fn active_voice_count(&self) -> usize {
        self.voices.len()
    }

    /// Returns number of virtualized loops currently tracking sample time silently.
    #[inline]
    pub fn virtualized_loop_count(&self) -> usize {
        self.virtual_loops.len()
    }

    /// Returns whether a given cue key is currently playing.
    pub fn is_cue_playing(&self, key: CueKey) -> bool {
        self.voices.iter().any(|v| v.req.cue_key == key)
    }

    /// Returns current music ducking gain (1.0 = unducked, < 1.0 = ducked during speech).
    pub fn current_duck_gain(&self) -> f32 {
        self.music_duck_smoother.current()
    }

    /// Reads the current virtual loop playhead frame if present.
    pub fn virtual_loop_playhead(&self, key: CueKey) -> Option<f64> {
        self.virtual_loops.get(&key).map(|v| v.playhead)
    }
}
