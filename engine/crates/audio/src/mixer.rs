//! Real-time zero-allocation audio mixer: pre-allocated voice pool, bounded virtual loop pool
//! with live resurrection, live stream slot pool, scheduled event queue, garbage-return SPSC
//! clip/stream recycling, Watchdog revocation + reverb-tail flushing, and strict total-order
//! voice stealing.

use core::cmp::Ordering;
use std::collections::{BTreeSet, VecDeque};

use glam::{Quat, Vec3};
use rg_core::{
    AudioListenerState, AudioStatusSnapshot, CueKey, EntityId, GrantRevision, RegionId, RoomId,
};

use crate::bank::AudioClip;
use crate::dsp::{
    BinauralPanner, BiquadLowPass, DiffuseReverb, EqualPowerPanner, OnePoleSmoother, PeakLimiter,
    ReverbPreset, sanitize_sample,
};
use crate::spsc::{CommandConsumer, CommandProducer, SampleRingConsumer};

/// Fixed capacity for active speech-ducking tokens (zero heap allocation on audio thread).
pub const MAX_DUCK_TOKENS: usize = 32;
/// Fixed capacity for revoked source tracking inside the real-time mixer.
pub const MAX_REVOKED_SOURCES: usize = 64;
/// Fixed capacity for recent reverb contributors (catches tails of already-finished voices).
pub const MAX_REVERB_CONTRIBUTORS: usize = 64;
/// Control-rate sub-block size in frames (~1.33 ms at 48 kHz).
pub const MAX_CONTROL_BLOCK_FRAMES: usize = 64;
/// Unified minimum distance attenuation reference radius (meters) shared with `hearing.rs`.
pub const MIN_REF_RADIUS_M: f32 = 0.1;

#[inline]
fn normalize_zero(v: f32) -> f32 {
    if v == 0.0 { 0.0 } else { v }
}

/// Output routing buses with independent user volume controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(usize)]
pub enum AudioBus {
    /// World sound effects (footsteps, impacts, gunfire, physics).
    World = 0,
    /// Player's own foreground actions (local shot, reload, melee).
    Local = 1,
    /// Dialogue / story voice lines (triggers music ducking).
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

/// Priority classes governing voice reservation and stealing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum VoiceClass {
    /// Ambient loops (lowest priority; eligible for virtualization and resurrection).
    Ambience = 0,
    /// Background music.
    Music = 1,
    /// Distant / ordinary world SFX.
    WorldSfx = 2,
    /// UI cues.
    Ui = 3,
    /// Local player actions.
    LocalAction = 4,
    /// Active speech/dialogue (protected by reserved slot budget).
    Speech = 5,
    /// Critical hazards: grenade fuse warnings, incoming threats (protected by reserved slot budget).
    Hazard = 6,
}

/// Authorized spatial presentation mode passed into the mixer after disclosure checks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AuthorizedPosition {
    /// Always non-spatialized listener-local stereo (UI, local foley, own voice).
    ListenerLocal,
    /// Nondirectional coarse region hint — never derives pan, ITD, or exact distance.
    CoarseRegion(RegionId),
    /// Exact authorized world coordinate.
    Exact(Vec3),
}

/// Listener position and orientation in right-handed world space (`-Z` forward, `+Y` up, `+X` right).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ListenerTransform {
    /// World-space ear/camera position in meters.
    pub position: Vec3,
    /// World-space unit orientation quaternion.
    pub rotation: Quat,
}

impl Default for ListenerTransform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
        }
    }
}

impl ListenerTransform {
    /// Builds a listener transform from a shared [`AudioListenerState`].
    pub fn from_listener_state(state: AudioListenerState) -> Self {
        Self {
            position: state.position,
            rotation: state.rotation,
        }
    }

    /// Converts into [`AudioListenerState`] tagged with `room`.
    pub fn to_listener_state(self, room: RoomId) -> AudioListenerState {
        AudioListenerState {
            position: self.position,
            rotation: self.rotation,
            room,
        }
    }

    /// Transforms a world-space offset `(source - listener)` into audio listener space
    /// `(+right, +up, +ahead)`.
    pub fn world_to_listener_audio(self, world_offset: Vec3) -> Vec3 {
        self.to_listener_state(RoomId(0))
            .world_to_listener_audio(world_offset)
    }
}

impl From<AudioListenerState> for ListenerTransform {
    fn from(value: AudioListenerState) -> Self {
        Self::from_listener_state(value)
    }
}

/// Converts simulation ticks + subtick fractions into exact sample timeline positions.
///
/// Tracks `fractional_sample_carry` across non-integer tick ratios (e.g., 44.1 kHz / 120 Hz = 367.5)
/// so cumulative drift stays strictly zero.
#[derive(Debug, Clone, Copy)]
pub struct SampleClockAnchor {
    /// Audio sample rate in Hz (`>= 4000`).
    pub sample_rate: u32,
    /// Simulation tick rate in Hz (`>= 1`).
    pub tick_hz: u64,
    /// Sample frame corresponding to `anchor_tick`.
    pub anchor_sample: u64,
    /// Tick corresponding to `anchor_sample`.
    pub anchor_tick: u64,
    /// Sub-sample fractional remainder carried across tick advances `[0.0, 1.0)`.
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

    /// Exact frames spanned by one simulation tick (`800.0` at 48 kHz / 60 Hz).
    #[inline]
    pub fn frames_per_tick(&self) -> f64 {
        f64::from(self.sample_rate) / self.tick_hz as f64
    }

    /// Advances the anchor by `ticks`, accumulating and carrying fractional samples cleanly.
    /// Returns the integer frames elapsed.
    pub fn advance_ticks(&mut self, ticks: u64) -> u64 {
        let total = ticks as f64 * self.frames_per_tick() + self.fractional_sample_carry;
        let whole = total.floor().max(0.0);
        self.fractional_sample_carry = (total - whole).clamp(0.0, 1.0 - f64::EPSILON);
        let frames = whole as u64;
        self.anchor_tick = self.anchor_tick.saturating_add(ticks);
        self.anchor_sample = self.anchor_sample.saturating_add(frames);
        frames
    }

    /// Computes the exact sample frame for `(tick, subtick_fraction)`.
    ///
    /// Returns `None` if `subtick_fraction` is non-finite or if the requested timestamp falls
    /// strictly before `anchor_tick` (negative `dt_ticks`).
    pub fn sample_for_tick(&self, tick: u64, subtick_fraction: f64) -> Option<u64> {
        if !subtick_fraction.is_finite() {
            return None;
        }
        let frac = subtick_fraction.clamp(0.0, 1.0);
        if tick < self.anchor_tick {
            return None;
        }
        let dt_ticks = (tick - self.anchor_tick) as f64 + frac;
        let total = dt_ticks * self.frames_per_tick() + self.fractional_sample_carry;
        if !total.is_finite() || total < 0.0 {
            return None;
        }
        Some(self.anchor_sample.saturating_add(total.round() as u64))
    }

    /// Resolves a frame offset inside `[block_start_sample, block_start_sample + block_frames)`.
    ///
    /// Slightly late events within `max_late_frames` snap to `Some(0)`; stale past events and
    /// future events outside this block return `None`.
    pub fn offset_in_block(
        &self,
        tick: u64,
        subtick_fraction: f64,
        block_start_sample: u64,
        block_frames: usize,
        max_late_frames: usize,
    ) -> Option<usize> {
        let target = self.sample_for_tick(tick, subtick_fraction)?;
        if target < block_start_sample {
            let late = block_start_sample - target;
            (late <= max_late_frames as u64).then_some(0)
        } else {
            let rel = target - block_start_sample;
            (rel < block_frames as u64).then_some(rel as usize)
        }
    }
}

/// O(1) bounded deduplication ledger tracking predicted, confirmed, and coarse-to-exact upgraded
/// `CueKey`s.
#[derive(Debug)]
pub struct CueLedger {
    played_predicted: BTreeSet<CueKey>,
    played_confirmed: BTreeSet<CueKey>,
    confirmed_coarse: BTreeSet<CueKey>,
    order: VecDeque<CueKey>,
    max_entries: usize,
}

impl Default for CueLedger {
    fn default() -> Self {
        Self::new(512)
    }
}

impl CueLedger {
    /// Creates a bounded deduplication ledger.
    pub fn new(max_entries: usize) -> Self {
        Self {
            played_predicted: BTreeSet::new(),
            played_confirmed: BTreeSet::new(),
            confirmed_coarse: BTreeSet::new(),
            order: VecDeque::new(),
            max_entries: max_entries.max(64),
        }
    }

    /// Registers a cue with default exact precision (`true` = should play, `false` = duplicate).
    pub fn register(&mut self, key: CueKey, is_predicted: bool) -> bool {
        self.register_with_precision(key, is_predicted, true)
    }

    /// Registers a cue while permitting a `CoarseRegion -> Exact` upgrade for the same `CueKey`.
    pub fn register_with_precision(
        &mut self,
        key: CueKey,
        is_predicted: bool,
        is_exact: bool,
    ) -> bool {
        if is_predicted {
            if self.played_predicted.contains(&key) || self.played_confirmed.contains(&key) {
                return false;
            }
            self.played_predicted.insert(key);
            self.record_order(key);
            return true;
        }

        if self.played_confirmed.contains(&key) {
            // Allow upgrading an earlier CoarseRegion cue to Exact once authorized.
            if is_exact && self.confirmed_coarse.remove(&key) {
                return true;
            }
            return false;
        }

        self.played_confirmed.insert(key);
        if !is_exact {
            self.confirmed_coarse.insert(key);
        }

        if self.played_predicted.remove(&key) {
            // Confirmation silently consumes an already-played prediction.
            self.record_order(key);
            return false;
        }
        self.record_order(key);
        true
    }

    /// Removes a pending prediction entry after rejection/completion so it cannot linger forever.
    pub fn finish_prediction(&mut self, key: CueKey) {
        self.played_predicted.remove(&key);
    }

    fn record_order(&mut self, key: CueKey) {
        self.order.push_back(key);
        // Prefer evicting confirmed non-pending keys first so pending predictions stay protected.
        let mut attempts = 0usize;
        while self.played_confirmed.len() + self.played_predicted.len() > self.max_entries
            && attempts < self.order.len()
        {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            attempts += 1;
            if self.played_predicted.contains(&oldest) && !self.played_confirmed.contains(&oldest) {
                self.order.push_back(oldest);
                continue;
            }
            self.played_confirmed.remove(&oldest);
            self.confirmed_coarse.remove(&oldest);
            self.played_predicted.remove(&oldest);
        }
    }

    /// Clears history (checkpoint restore / new playback generation).
    pub fn clear(&mut self) {
        self.played_predicted.clear();
        self.played_confirmed.clear();
        self.confirmed_coarse.clear();
        self.order.clear();
    }
}

/// Unboxed request sent to the real-time mixer to start one voice.
#[derive(Debug, Clone)]
pub struct VoicePlayRequest {
    /// Unique cue key (deduplication, rejection fade, revocation).
    pub cue_key: CueKey,
    /// Shared immutable audio clip.
    pub clip: AudioClip,
    /// Routing bus.
    pub bus: AudioBus,
    /// Priority class.
    pub class: VoiceClass,
    /// Authorized spatial presentation mode.
    pub position: AuthorizedPosition,
    /// Base linear gain before distance, occlusion, bus, and master gains.
    pub gain: f32,
    /// Initial direct occlusion linear gain multiplier (`10^(-loss_db / 20)`).
    pub direct_gain_mult: f32,
    /// Pitch multiplier (default `1.0`).
    pub pitch: f32,
    /// Reference radius for distance attenuation (meters, clamped `>= 0.1`).
    pub ref_radius_m: f32,
    /// Maximum audible cutoff range (meters).
    pub max_range_m: f32,
    /// Low-pass occlusion cutoff Hz (`18000` = unobstructed).
    pub occlusion_cutoff_hz: f32,
    /// Reverb send fraction `[0.0, 1.0]`.
    pub reverb_send: f32,
    /// Whether this voice loops continuously (eligible for virtualization and resurrection).
    pub looping: bool,
    /// Relative start delay in frames (used when `start_sample` is `None`).
    pub start_delay_frames: usize,
    /// Absolute target start sample on the mixer timeline (`None` = start now + `start_delay_frames`).
    pub start_sample: Option<u64>,
    /// Starting frame inside the clip (for seek / loop resume).
    pub start_clip_frame: f64,
    /// Playback generation.
    pub playback_gen: u32,
    /// Source actor & generation (for immediate Watchdog revocation).
    pub source_actor: Option<(EntityId, u32)>,
    /// Authorization grant revision.
    pub grant_revision: GrantRevision,
    /// Routes reverb send into the isolated secret reverb bus when `true`.
    pub is_secret: bool,
    /// Optional speech-ducking token held while active or virtualized.
    pub duck_token: Option<u64>,
    /// Whether this voice represents a local client prediction awaiting confirmation.
    pub is_predicted: bool,
}

/// Lock-free commands dispatched from simulation/game thread to the real-time audio callback.
pub enum AudioCommand {
    /// Starts a voice without heap-boxing the request.
    Play(VoicePlayRequest),
    /// Attaches a live [`SampleRingConsumer`] from a [`StreamingAudioSource`](crate::bank::StreamingAudioSource).
    AttachStream {
        /// Unique cue key for stopping/revoking the stream.
        cue_key: CueKey,
        /// Lock-free sample consumer.
        consumer: SampleRingConsumer,
        /// Stream source sample rate in Hz.
        sample_rate: u32,
        /// Stream channel count (`1..=8`).
        channels: u16,
        /// Target routing bus.
        bus: AudioBus,
        /// Base linear gain.
        gain: f32,
        /// Reverb send fraction `[0.0, 1.0]`.
        reverb_send: f32,
        /// Playback generation.
        playback_gen: u32,
        /// Source actor & generation (for revocation).
        source_actor: Option<(EntityId, u32)>,
        /// Grant revision.
        grant_revision: GrantRevision,
        /// Isolated secret reverb flag.
        is_secret: bool,
        /// Optional speech-ducking token.
        duck_token: Option<u64>,
    },
    /// Updates listener transform.
    SetListener(ListenerTransform),
    /// Updates gain for one bus (`0.0..=2.0`).
    SetBusGain {
        /// Target bus.
        bus: AudioBus,
        /// Linear gain.
        gain: f32,
    },
    /// Smoothly mutes/unmutes master output without affecting AI hearing or captions.
    SetMasterMuted(bool),
    /// Sets master gain (`0.0..=2.0`).
    SetMasterGain(f32),
    /// Smoothly updates a live, virtualized, or scheduled voice's occlusion cutoff and direct gain.
    UpdateOcclusion {
        /// Cue key to update.
        cue_key: CueKey,
        /// Low-pass cutoff Hz.
        cutoff_hz: f32,
        /// Direct-path linear gain multiplier.
        gain_mult: f32,
    },
    /// Rejects a predicted cue (fades predicted voice quickly and releases any ducking token).
    RejectPrediction(CueKey),
    /// Stops a live, virtualized, scheduled, or streaming cue with linear fade completing in `fade_ms`.
    StopCue {
        /// Target cue key.
        cue_key: CueKey,
        /// Fade-out duration in milliseconds.
        fade_ms: f32,
    },
    /// Immediately cuts active voices, virtual loops, scheduled cues, streams, and reverb tails
    /// owned by `(actor, <= actor_gen)` and rejects any late events with stale generation.
    RevokeSource {
        /// Revoked actor ID.
        actor: EntityId,
        /// Maximum revoked actor generation.
        actor_gen: u32,
    },
    /// Same as [`Self::RevokeSource`], plus rejects late events whose `grant_revision` is below
    /// `min_allowed_revision`.
    RevokeSourceWithRevision {
        /// Revoked actor ID.
        actor: EntityId,
        /// Maximum revoked actor generation.
        actor_gen: u32,
        /// Minimum allowed grant revision for future events from this actor.
        min_allowed_revision: GrantRevision,
    },
    /// Transitions active room reverb preset smoothly.
    SetReverbPreset(ReverbPreset),
    /// Toggles headphone binaural spatialization vs equal-power stereo panning.
    SetHeadphoneSpatialization(bool),
    /// Releases a specific music-ducking token.
    ReleaseDuckToken(u64),
    /// Resets playback state for checkpoint restore or new playback generation.
    ResetGeneration {
        /// New playback generation ID.
        playback_gen: u32,
        /// Immediately clear reverb tails and limiter buffers.
        flush_reverb: bool,
    },
}

/// Configuration for [`AudioMixer`].
#[derive(Debug, Clone, Copy)]
pub struct AudioMixerConfig {
    /// Output sample rate in Hz (clamped `>= 4000` and stored).
    pub sample_rate: u32,
    /// Pre-allocated simultaneous rendered voice slot count.
    pub max_voices: usize,
    /// Pre-allocated virtualized loop pool capacity.
    pub max_virtual_loops: usize,
    /// Pre-allocated live streaming source slot count.
    pub max_streams: usize,
    /// Pre-allocated future scheduled event queue capacity.
    pub max_scheduled_events: usize,
    /// Reserved slots protected for [`VoiceClass::Hazard`] cues.
    pub reserved_hazard_voices: usize,
    /// Reserved slots protected for [`VoiceClass::Speech`] cues.
    pub reserved_speech_voices: usize,
    /// Enable headphone binaural spatialization (ITD/ILD/pinna) by default.
    pub headphone_spatialization: bool,
    /// Linear peak ceiling (`0.944` ≈ `-0.5 dBFS`).
    pub limiter_ceiling: f32,
    /// Music gain multiplier while at least one speech ducking token is held.
    pub speech_duck_music_gain: f32,
}

impl Default for AudioMixerConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48_000,
            max_voices: 32,
            max_virtual_loops: 64,
            max_streams: 4,
            max_scheduled_events: 64,
            reserved_hazard_voices: 4,
            reserved_speech_voices: 4,
            headphone_spatialization: false,
            limiter_ceiling: 0.944,
            speech_duck_music_gain: 0.35,
        }
    }
}

#[inline]
pub(crate) fn same_cue_group(a: CueKey, b: CueKey) -> bool {
    a.action == b.action
        && a.event == b.event
        && a.kind == b.kind
        && a.stage == b.stage
        && a.occurrence == b.occurrence
        && a.sub_index == b.sub_index
}

#[derive(Debug, Clone, Copy)]
struct RevokedEntry {
    actor: EntityId,
    max_revoked_gen: u32,
    min_allowed_revision: GrantRevision,
    full_gen_revoked: bool,
}

impl RevokedEntry {
    fn new(actor: EntityId, actor_gen: u32, min_allowed_revision: GrantRevision) -> Self {
        Self {
            actor,
            max_revoked_gen: actor_gen,
            min_allowed_revision,
            full_gen_revoked: min_allowed_revision.0 == 0,
        }
    }

    fn update(&mut self, actor_gen: u32, min_allowed_revision: GrantRevision) {
        let is_full = min_allowed_revision.0 == 0;
        if actor_gen > self.max_revoked_gen {
            self.max_revoked_gen = actor_gen;
            self.min_allowed_revision = min_allowed_revision;
            self.full_gen_revoked = is_full;
        } else if actor_gen == self.max_revoked_gen {
            if is_full {
                self.full_gen_revoked = true;
            } else {
                self.min_allowed_revision =
                    GrantRevision(self.min_allowed_revision.0.max(min_allowed_revision.0));
            }
        }
    }

    fn matches(self, actor: EntityId, actor_gen: u32, grant_revision: GrantRevision) -> bool {
        if self.actor != actor {
            return false;
        }
        if actor_gen < self.max_revoked_gen {
            return true;
        }
        if actor_gen == self.max_revoked_gen {
            return self.full_gen_revoked || grant_revision < self.min_allowed_revision;
        }
        false
    }
}

#[derive(Debug, Clone, Copy)]
struct ReverbContributor {
    actor: EntityId,
    actor_gen: u32,
    grant_revision: GrantRevision,
    is_secret: bool,
    expire_sample: u64,
}

struct ActiveMeta {
    cue_key: CueKey,
    clip: AudioClip,
    bus: AudioBus,
    class: VoiceClass,
    position: AuthorizedPosition,
    gain: f32,
    pitch: f32,
    ref_radius_m: f32,
    max_range_m: f32,
    reverb_send: f32,
    looping: bool,
    playback_gen: u32,
    source_actor: Option<(EntityId, u32)>,
    grant_revision: GrantRevision,
    is_secret: bool,
    duck_token: Option<u64>,
    is_predicted: bool,
}

impl ActiveMeta {
    fn from_req(req: VoicePlayRequest) -> Self {
        Self {
            cue_key: req.cue_key,
            clip: req.clip,
            bus: req.bus,
            class: req.class,
            position: req.position,
            gain: if req.gain.is_finite() {
                req.gain.max(0.0)
            } else {
                0.0
            },
            pitch: if req.pitch.is_finite() {
                req.pitch.max(0.1)
            } else {
                1.0
            },
            ref_radius_m: if req.ref_radius_m.is_finite() {
                req.ref_radius_m.max(MIN_REF_RADIUS_M)
            } else {
                1.0
            },
            max_range_m: if req.max_range_m.is_finite() {
                req.max_range_m.max(0.0)
            } else {
                0.0
            },
            reverb_send: if req.reverb_send.is_finite() {
                req.reverb_send.clamp(0.0, 1.0)
            } else {
                0.0
            },
            looping: req.looping,
            playback_gen: req.playback_gen,
            source_actor: req.source_actor,
            grant_revision: req.grant_revision,
            is_secret: req.is_secret,
            duck_token: req.duck_token,
            is_predicted: req.is_predicted,
        }
    }
}

/// Pre-allocated voice slot owning its DSP filters and binaural delay line for the mixer's life.
struct VoiceSlot {
    meta: Option<ActiveMeta>,
    playhead: f64,
    start_delay: usize,
    age_samples: u64,
    fade_level: f32,
    fade_target: f32,
    fade_step_per_sample: f32,
    cutoff_smoother: OnePoleSmoother,
    direct_gain_mult: OnePoleSmoother,
    range_gain: OnePoleSmoother,
    occlusion_lpf_l: BiquadLowPass,
    occlusion_lpf_r: BiquadLowPass,
    binaural: BinauralPanner,
    pan_x: f32,
    pan_gl: f32,
    pan_gr: f32,
    stopping: bool,
    last_out_l: f32,
    last_out_r: f32,
}

impl VoiceSlot {
    fn new(sample_rate: u32) -> Self {
        let nyquist = (sample_rate as f32 * 0.48).clamp(80.0, 18_000.0);
        Self {
            meta: None,
            playhead: 0.0,
            start_delay: 0,
            age_samples: 0,
            fade_level: 1.0,
            fade_target: 1.0,
            fade_step_per_sample: 0.0,
            cutoff_smoother: OnePoleSmoother::new(nyquist, 25.0, sample_rate),
            direct_gain_mult: OnePoleSmoother::new(1.0, 20.0, sample_rate),
            range_gain: OnePoleSmoother::new(1.0, 10.0, sample_rate),
            occlusion_lpf_l: BiquadLowPass::new(sample_rate, nyquist),
            occlusion_lpf_r: BiquadLowPass::new(sample_rate, nyquist),
            binaural: BinauralPanner::new(sample_rate),
            pan_x: 0.0,
            pan_gl: core::f32::consts::FRAC_1_SQRT_2,
            pan_gr: core::f32::consts::FRAC_1_SQRT_2,
            stopping: false,
            last_out_l: 0.0,
            last_out_r: 0.0,
        }
    }

    #[inline]
    fn is_active(&self) -> bool {
        self.meta.is_some()
    }

    #[allow(clippy::too_many_arguments)]
    fn activate(
        &mut self,
        meta: ActiveMeta,
        playhead: f64,
        start_delay: usize,
        age_samples: u64,
        cutoff_hz: f32,
        direct_gain_mult: f32,
        sample_rate: u32,
        listener: ListenerTransform,
        fade_in_ms: f32,
    ) {
        let nyquist = (sample_rate as f32 * 0.48).max(80.0);
        let safe_cutoff = if cutoff_hz.is_finite() {
            cutoff_hz.clamp(80.0, nyquist)
        } else {
            nyquist
        };
        let safe_dg = if direct_gain_mult.is_finite() {
            direct_gain_mult.clamp(0.0, 2.0)
        } else {
            1.0
        };
        let initial_range = match meta.position {
            AuthorizedPosition::Exact(pos) => {
                let d = listener.position.distance(pos);
                if !d.is_finite() || d >= meta.max_range_m {
                    0.0
                } else {
                    (meta.ref_radius_m / d.max(meta.ref_radius_m)).clamp(0.0, 1.0)
                }
            }
            AuthorizedPosition::CoarseRegion(_) | AuthorizedPosition::ListenerLocal => 1.0,
        };

        self.playhead = if playhead.is_finite() {
            playhead.max(0.0)
        } else {
            0.0
        };
        self.start_delay = start_delay;
        self.age_samples = age_samples;
        self.cutoff_smoother.snap(safe_cutoff);
        self.direct_gain_mult.snap(safe_dg);
        self.range_gain.snap(initial_range);
        self.occlusion_lpf_l.reset();
        self.occlusion_lpf_r.reset();
        self.occlusion_lpf_l.set_cutoff(safe_cutoff);
        self.occlusion_lpf_r.set_cutoff(safe_cutoff);
        self.binaural.reset();

        if let AuthorizedPosition::Exact(pos) = meta.position {
            let offset = pos - listener.position;
            let dist = offset.length();
            let dir = if dist > 1e-4 && dist.is_finite() {
                listener.world_to_listener_audio(offset) / dist
            } else {
                Vec3::new(0.0, 0.0, 1.0)
            };
            self.pan_x = dir.x.clamp(-1.0, 1.0);
            let (gl, gr) = EqualPowerPanner::gains(self.pan_x);
            self.pan_gl = gl;
            self.pan_gr = gr;
            self.binaural.snap_direction(dir.x, dir.z);
        } else {
            self.pan_x = 0.0;
            self.pan_gl = core::f32::consts::FRAC_1_SQRT_2;
            self.pan_gr = core::f32::consts::FRAC_1_SQRT_2;
        }

        if fade_in_ms > 0.0 {
            self.fade_level = 0.0;
            self.fade_target = 1.0;
            let samples = (fade_in_ms * 0.001 * sample_rate as f32).max(1.0);
            self.fade_step_per_sample = 1.0 / samples;
        } else {
            self.fade_level = 1.0;
            self.fade_target = 1.0;
            self.fade_step_per_sample = 0.0;
        }
        self.stopping = false;
        self.last_out_l = 0.0;
        self.last_out_r = 0.0;
        self.meta = Some(meta);
    }

    fn begin_linear_fade_out(&mut self, fade_ms: f32, sample_rate: u32) {
        self.stopping = true;
        self.fade_target = 0.0;
        if fade_ms <= 0.0 {
            self.fade_level = 0.0;
            self.fade_step_per_sample = 0.0;
        } else {
            let samples = (fade_ms * 0.001 * sample_rate as f32).max(1.0);
            self.fade_step_per_sample = (self.fade_level / samples).max(1e-6);
        }
    }

    #[inline]
    fn step_fade(&mut self) -> f32 {
        if self.fade_step_per_sample <= 0.0 {
            return self.fade_level;
        }
        if self.fade_target > self.fade_level {
            self.fade_level = (self.fade_level + self.fade_step_per_sample).min(self.fade_target);
        } else if self.fade_target < self.fade_level {
            self.fade_level = (self.fade_level - self.fade_step_per_sample).max(self.fade_target);
        }
        if (self.fade_level - self.fade_target).abs() <= 1e-6 {
            self.fade_level = self.fade_target;
            self.fade_step_per_sample = 0.0;
        }
        self.fade_level
    }

    fn take_meta(&mut self) -> Option<ActiveMeta> {
        self.stopping = false;
        self.last_out_l = 0.0;
        self.last_out_r = 0.0;
        self.meta.take()
    }
}

struct VirtualSlot {
    meta: ActiveMeta,
    playhead: f64,
    age_samples: u64,
    cutoff_hz: f32,
    direct_gain_mult: f32,
}

struct ScheduledVoice {
    start_sample: u64,
    meta: ActiveMeta,
    playhead: f64,
    cutoff_hz: f32,
    direct_gain_mult: f32,
}

struct StreamSlot {
    active: bool,
    cue_key: CueKey,
    consumer: Option<SampleRingConsumer>,
    sample_rate: u32,
    channels: u16,
    bus: AudioBus,
    gain: f32,
    reverb_send: f32,
    playback_gen: u32,
    source_actor: Option<(EntityId, u32)>,
    grant_revision: GrantRevision,
    is_secret: bool,
    duck_token: Option<u64>,
    fade_level: f32,
    fade_step: f32,
    stopping: bool,
    buf: Vec<f32>,
    buf_pos_frame: f64,
    buf_frames: usize,
    last_frame: [f32; 8],
    has_last_frame: bool,
    starved: bool,
}

impl StreamSlot {
    fn new(scratch_len: usize) -> Self {
        let zero_key = CueKey::for_event(
            rg_core::EventId {
                epoch: 0,
                tick: 0,
                system: rg_core::SystemId::Audio,
                order: 0,
            },
            0,
            0,
        );
        Self {
            active: false,
            cue_key: zero_key,
            consumer: None,
            sample_rate: 48_000,
            channels: 2,
            bus: AudioBus::Music,
            gain: 0.0,
            reverb_send: 0.0,
            playback_gen: 0,
            source_actor: None,
            grant_revision: GrantRevision(0),
            is_secret: false,
            duck_token: None,
            fade_level: 0.0,
            fade_step: 0.0,
            stopping: false,
            buf: vec![0.0_f32; scratch_len],
            buf_pos_frame: 0.0,
            buf_frames: 0,
            last_frame: [0.0; 8],
            has_last_frame: false,
            starved: false,
        }
    }

    fn clear_take(&mut self) -> (Option<SampleRingConsumer>, Option<u64>, bool, f32) {
        self.active = false;
        self.stopping = false;
        self.fade_level = 0.0;
        self.fade_step = 0.0;
        self.buf_pos_frame = 0.0;
        self.buf_frames = 0;
        self.has_last_frame = false;
        self.starved = false;
        self.last_frame = [0.0; 8];
        let consumer = self.consumer.take();
        let tok = self.duck_token.take();
        let is_secret = self.is_secret;
        let reverb_send = self.reverb_send;
        (consumer, tok, is_secret, reverb_send)
    }
}

fn advance_playhead(
    playhead: &mut f64,
    age: &mut u64,
    meta: &ActiveMeta,
    frames: usize,
    step: f64,
) -> bool {
    *playhead += step * frames as f64;
    *age = age.saturating_add(frames as u64);
    let fc = meta.clip.frame_count;
    if fc == 0 || !playhead.is_finite() {
        return true;
    }
    if meta.looping {
        let (ls, le) = meta.clip.loop_range.unwrap_or((0, fc));
        let len = le.saturating_sub(ls).max(1) as f64;
        if *playhead >= le as f64 {
            *playhead = ls as f64 + ((*playhead - ls as f64) % len);
        }
        false
    } else {
        *playhead >= fc as f64
    }
}

/// Pure audibility predictor (zero allocations, zero throwaway `ActiveVoice` construction).
#[inline]
fn compute_predicted_audible_gain(
    position: AuthorizedPosition,
    base_gain: f32,
    direct_gain_mult: f32,
    ref_radius_m: f32,
    max_range_m: f32,
    listener_pos: Vec3,
) -> f32 {
    let dist_gain = match position {
        AuthorizedPosition::Exact(pos) => {
            let d = listener_pos.distance(pos);
            if !d.is_finite() || d >= max_range_m {
                0.0
            } else {
                let r = ref_radius_m.max(MIN_REF_RADIUS_M);
                (r / d.max(r)) * direct_gain_mult.max(0.0)
            }
        }
        AuthorizedPosition::CoarseRegion(_) | AuthorizedPosition::ListenerLocal => {
            direct_gain_mult.max(0.0)
        }
    };
    let g = base_gain.max(0.0) * dist_gain;
    if g.is_finite() {
        normalize_zero(g)
    } else {
        0.0
    }
}

#[allow(clippy::too_many_arguments)]
fn is_better_victim(
    cand_class: VoiceClass,
    cand_gain: f32,
    cand_age: u64,
    cand_key: CueKey,
    best_class: VoiceClass,
    best_gain: f32,
    best_age: u64,
    best_key: CueKey,
) -> bool {
    cand_class
        .cmp(&best_class)
        .then_with(|| normalize_zero(cand_gain).total_cmp(&normalize_zero(best_gain)))
        // Steal OLDEST on tie (larger age_samples is worse).
        .then_with(|| best_age.cmp(&cand_age))
        .then_with(|| cand_key.cmp(&best_key))
        == Ordering::Less
}

/// Optional GC / completion return channels connecting the real-time mixer back to the game thread.
pub struct MixerReturnQueues {
    /// Retired `AudioClip` handles sent off the audio thread for deallocation.
    pub retired_clips: CommandProducer<AudioClip>,
    /// Retired `SampleRingConsumer` handles sent off the audio thread for deallocation.
    pub retired_streams: CommandProducer<SampleRingConsumer>,
    /// Ducking tokens released by natural completion, drop, stop, or revocation.
    pub completed_duck_tokens: CommandProducer<u64>,
}

/// Real-time stereo mixer safe to run inside a `cpal` callback or Web Audio `AudioWorklet`.
///
/// All voice slots, binaural delay lines, virtual loop slots, stream slots, scheduled queue,
/// ducking token table, revocation table, and reverb contributor table are pre-allocated once
/// inside [`AudioMixer::new`]. When paired with [`MixerReturnQueues`], finished/stolen/revoked
/// `AudioClip` and `SampleRingConsumer` handles are pushed back to the game thread so the audio
/// callback performs zero heap allocations and zero frees.
pub struct AudioMixer {
    config: AudioMixerConfig,
    listener: ListenerTransform,
    bus_gains: [OnePoleSmoother; AudioBus::COUNT],
    master_gain: OnePoleSmoother,
    master_muted: bool,
    master_mute_smoother: OnePoleSmoother,
    music_duck_smoother: OnePoleSmoother,
    duck_tokens: [Option<u64>; MAX_DUCK_TOKENS],
    revoked_sources: [Option<RevokedEntry>; MAX_REVOKED_SOURCES],
    revoked_cursor: usize,
    reverb_contributors: [Option<ReverbContributor>; MAX_REVERB_CONTRIBUTORS],
    reverb_contrib_cursor: usize,
    voice_pool: Vec<VoiceSlot>,
    virtual_pool: Vec<Option<VirtualSlot>>,
    scheduled_queue: Vec<Option<ScheduledVoice>>,
    stream_pool: Vec<StreamSlot>,
    reverb: DiffuseReverb,
    secret_reverb: DiffuseReverb,
    limiter: PeakLimiter,
    steal_click_l: f32,
    steal_click_r: f32,
    playback_gen: u32,
    sample_cursor: u64,
    dropped_voices: u64,
    dropped_retired_gc: u64,
    underruns: u64,
    recent_peak: f32,
    output_latency_ms: f32,
    return_queues: Option<MixerReturnQueues>,
}

impl AudioMixer {
    /// Pre-allocates the mixer state, clamping and storing `config.sample_rate >= 4_000` and
    /// ensuring `reserved_hazard_voices + reserved_speech_voices <= max_voices`.
    pub fn new(mut config: AudioMixerConfig) -> Self {
        config.sample_rate = config.sample_rate.max(4_000);
        config.max_voices = config.max_voices.max(1);
        config.max_virtual_loops = config.max_virtual_loops.max(1);
        config.max_scheduled_events = config.max_scheduled_events.max(1);
        config.reserved_hazard_voices = config.reserved_hazard_voices.min(config.max_voices);
        config.reserved_speech_voices = config
            .reserved_speech_voices
            .min(config.max_voices - config.reserved_hazard_voices);
        let sr = config.sample_rate;

        let mut voice_pool = Vec::with_capacity(config.max_voices);
        for _ in 0..config.max_voices {
            voice_pool.push(VoiceSlot::new(sr));
        }
        let mut virtual_pool = Vec::with_capacity(config.max_virtual_loops);
        virtual_pool.resize_with(config.max_virtual_loops, || None);
        let mut scheduled_queue = Vec::with_capacity(config.max_scheduled_events);
        scheduled_queue.resize_with(config.max_scheduled_events, || None);
        let stream_scratch_len = MAX_CONTROL_BLOCK_FRAMES * 8;
        let mut stream_pool = Vec::with_capacity(config.max_streams);
        for _ in 0..config.max_streams {
            stream_pool.push(StreamSlot::new(stream_scratch_len));
        }

        let limiter = PeakLimiter::new(sr, config.limiter_ceiling, 75.0);
        let output_latency_ms = limiter.lookahead_frames() as f32 * 1_000.0 / sr as f32;

        Self {
            config,
            listener: ListenerTransform::default(),
            bus_gains: [OnePoleSmoother::new(1.0, 15.0, sr); AudioBus::COUNT],
            master_gain: OnePoleSmoother::new(1.0, 15.0, sr),
            master_muted: false,
            master_mute_smoother: OnePoleSmoother::new(1.0, 5.0, sr),
            music_duck_smoother: OnePoleSmoother::new(1.0, 120.0, sr),
            duck_tokens: [None; MAX_DUCK_TOKENS],
            revoked_sources: [None; MAX_REVOKED_SOURCES],
            revoked_cursor: 0,
            reverb_contributors: [None; MAX_REVERB_CONTRIBUTORS],
            reverb_contrib_cursor: 0,
            voice_pool,
            virtual_pool,
            scheduled_queue,
            stream_pool,
            reverb: DiffuseReverb::new(sr, ReverbPreset::SMALL_ROOM),
            secret_reverb: DiffuseReverb::new(sr, ReverbPreset::SMALL_ROOM),
            limiter,
            steal_click_l: 0.0,
            steal_click_r: 0.0,
            playback_gen: 1,
            sample_cursor: 0,
            dropped_voices: 0,
            dropped_retired_gc: 0,
            underruns: 0,
            recent_peak: 0.0,
            output_latency_ms,
            return_queues: None,
        }
    }

    /// Attaches lock-free return queues for zero-free retirement of clips/streams and token cleanup.
    pub fn set_return_queues(&mut self, queues: MixerReturnQueues) {
        self.return_queues = Some(queues);
    }

    /// Effective clamped output sample rate (Hz).
    #[inline]
    pub const fn sample_rate(&self) -> u32 {
        self.config.sample_rate
    }

    /// Effective mixer configuration (with clamped sample rate and reservations).
    #[inline]
    pub const fn config(&self) -> AudioMixerConfig {
        self.config
    }

    /// Monotonic rendered frame cursor.
    #[inline]
    pub const fn sample_cursor(&self) -> u64 {
        self.sample_cursor
    }

    /// Sets externally reported output latency (in ms) for telemetry snapshots.
    pub fn set_output_latency_ms(&mut self, latency_ms: f32) {
        if latency_ms.is_finite() {
            self.output_latency_ms = latency_ms.max(0.0);
        }
    }

    /// Current reported output latency in ms.
    #[inline]
    pub const fn output_latency_ms(&self) -> f32 {
        self.output_latency_ms
    }

    /// Current playback generation.
    #[inline]
    pub const fn playback_gen(&self) -> u32 {
        self.playback_gen
    }

    /// Current listener transform.
    #[inline]
    pub const fn listener(&self) -> ListenerTransform {
        self.listener
    }

    /// Current master mute flag.
    #[inline]
    pub const fn is_master_muted(&self) -> bool {
        self.master_muted
    }

    /// Current target gain for a routing bus.
    #[inline]
    pub fn bus_gain_target(&self, bus: AudioBus) -> f32 {
        self.bus_gains[bus as usize].target()
    }

    /// Current target master gain.
    #[inline]
    pub fn master_gain_target(&self) -> f32 {
        self.master_gain.target()
    }

    /// Copies bus/master/listener/gen settings when rebuilding the mixer on sample-rate change.
    pub fn inherit_state_from(&mut self, old: &AudioMixer) {
        self.listener = old.listener;
        self.master_muted = old.master_muted;
        self.master_mute_smoother
            .snap(if old.master_muted { 0.0 } else { 1.0 });
        self.master_gain.snap(old.master_gain.target());
        for i in 0..AudioBus::COUNT {
            self.bus_gains[i].snap(old.bus_gains[i].target());
        }
        self.playback_gen = old.playback_gen;
        self.sample_cursor = old.sample_cursor;
        self.revoked_sources = old.revoked_sources;
        self.revoked_cursor = old.revoked_cursor;
        self.dropped_voices = old.dropped_voices;
        self.underruns = old.underruns;
    }

    fn retire_clip(&mut self, clip: AudioClip) {
        if let Some(q) = &mut self.return_queues
            && q.retired_clips.try_push(clip).is_err()
        {
            self.dropped_retired_gc = self.dropped_retired_gc.saturating_add(1);
        }
    }

    fn retire_stream(&mut self, consumer: SampleRingConsumer) {
        if let Some(q) = &mut self.return_queues
            && q.retired_streams.try_push(consumer).is_err()
        {
            self.dropped_retired_gc = self.dropped_retired_gc.saturating_add(1);
        }
    }

    fn notify_duck_token_released(&mut self, token: u64) {
        if let Some(q) = &mut self.return_queues {
            let _ = q.completed_duck_tokens.try_push(token);
        }
    }

    fn add_duck_token(&mut self, token: u64) {
        if self.duck_tokens.contains(&Some(token)) {
            return;
        }
        if let Some(slot) = self.duck_tokens.iter_mut().find(|s| s.is_none()) {
            *slot = Some(token);
            self.update_duck_target();
        }
    }

    fn remove_duck_token(&mut self, token: u64) {
        let mut removed = false;
        for slot in &mut self.duck_tokens {
            if *slot == Some(token) {
                *slot = None;
                removed = true;
            }
        }
        if removed {
            self.update_duck_target();
            self.notify_duck_token_released(token);
        }
    }

    fn clear_duck_tokens(&mut self) {
        let mut to_notify = [None; MAX_DUCK_TOKENS];
        for (i, slot) in self.duck_tokens.iter_mut().enumerate() {
            to_notify[i] = slot.take();
        }
        for tok in to_notify.into_iter().flatten() {
            self.notify_duck_token_released(tok);
        }
        self.update_duck_target();
    }

    fn update_duck_target(&mut self) {
        let has_token = self.duck_tokens.iter().any(Option::is_some);
        let target = if has_token {
            self.config.speech_duck_music_gain.clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.music_duck_smoother.set_target(target);
    }

    fn record_revocation(
        &mut self,
        actor: EntityId,
        actor_gen: u32,
        min_allowed_revision: GrantRevision,
    ) {
        if let Some(entry) = self
            .revoked_sources
            .iter_mut()
            .flatten()
            .find(|e| e.actor == actor)
        {
            entry.update(actor_gen, min_allowed_revision);
            return;
        }
        let slot = if let Some(empty) = self.revoked_sources.iter_mut().find(|s| s.is_none()) {
            empty
        } else {
            let idx = self.revoked_cursor % MAX_REVOKED_SOURCES;
            self.revoked_cursor = self.revoked_cursor.wrapping_add(1);
            &mut self.revoked_sources[idx]
        };
        *slot = Some(RevokedEntry::new(actor, actor_gen, min_allowed_revision));
    }

    fn is_source_revoked(
        &self,
        source_actor: Option<(EntityId, u32)>,
        grant_revision: GrantRevision,
    ) -> bool {
        let Some((actor, actor_gen)) = source_actor else {
            return false;
        };
        self.revoked_sources
            .iter()
            .flatten()
            .any(|entry| entry.matches(actor, actor_gen, grant_revision))
    }

    fn record_reverb_contributor(&mut self, meta: &ActiveMeta) {
        if meta.reverb_send <= 0.0 {
            return;
        }
        let Some((actor, actor_gen)) = meta.source_actor else {
            return;
        };
        // Track up to 4 seconds of tail ring-out so late RevokeSource still flushes reverb.
        let expire_sample = self
            .sample_cursor
            .saturating_add(u64::from(self.config.sample_rate) * 4);
        let idx = self.reverb_contrib_cursor % MAX_REVERB_CONTRIBUTORS;
        self.reverb_contrib_cursor = self.reverb_contrib_cursor.wrapping_add(1);
        self.reverb_contributors[idx] = Some(ReverbContributor {
            actor,
            actor_gen,
            grant_revision: meta.grant_revision,
            is_secret: meta.is_secret,
            expire_sample,
        });
    }

    /// Applies one control command immediately (also drained lock-free by `drain_commands`).
    pub fn apply_command(&mut self, cmd: AudioCommand) {
        match cmd {
            AudioCommand::Play(req) => self.handle_play(req),
            AudioCommand::AttachStream {
                cue_key,
                consumer,
                sample_rate,
                channels,
                bus,
                gain,
                reverb_send,
                playback_gen,
                source_actor,
                grant_revision,
                is_secret,
                duck_token,
            } => {
                self.attach_stream_slot(
                    cue_key,
                    consumer,
                    sample_rate,
                    channels,
                    bus,
                    gain,
                    reverb_send,
                    playback_gen,
                    source_actor,
                    grant_revision,
                    is_secret,
                    duck_token,
                );
            }
            AudioCommand::SetListener(t) => self.listener = t,
            AudioCommand::SetBusGain { bus, gain } => {
                if gain.is_finite() {
                    self.bus_gains[bus as usize].set_target(gain.clamp(0.0, 2.0));
                }
            }
            AudioCommand::SetMasterMuted(muted) => {
                self.master_muted = muted;
                self.master_mute_smoother
                    .set_target(if muted { 0.0 } else { 1.0 });
            }
            AudioCommand::SetMasterGain(gain) => {
                if gain.is_finite() {
                    self.master_gain.set_target(gain.clamp(0.0, 2.0));
                }
            }
            AudioCommand::UpdateOcclusion {
                cue_key,
                cutoff_hz,
                gain_mult,
            } => {
                let nyquist = (self.config.sample_rate as f32 * 0.48).max(80.0);
                let fc = if cutoff_hz.is_finite() {
                    cutoff_hz.clamp(80.0, nyquist)
                } else {
                    nyquist
                };
                let gm = if gain_mult.is_finite() {
                    gain_mult.clamp(0.0, 2.0)
                } else {
                    1.0
                };
                for slot in &mut self.voice_pool {
                    if slot
                        .meta
                        .as_ref()
                        .is_some_and(|m| same_cue_group(m.cue_key, cue_key))
                    {
                        slot.cutoff_smoother.set_target(fc);
                        slot.direct_gain_mult.set_target(gm);
                    }
                }
                for vl in self.virtual_pool.iter_mut().flatten() {
                    if same_cue_group(vl.meta.cue_key, cue_key) {
                        vl.cutoff_hz = fc;
                        vl.direct_gain_mult = gm;
                    }
                }
                for sv in self.scheduled_queue.iter_mut().flatten() {
                    if same_cue_group(sv.meta.cue_key, cue_key) {
                        sv.cutoff_hz = fc;
                        sv.direct_gain_mult = gm;
                    }
                }
            }
            AudioCommand::RejectPrediction(key) => {
                let mut tokens_to_release = [None; MAX_DUCK_TOKENS];
                let mut tok_idx = 0usize;
                let mut push_tok = |tok: u64| {
                    if tok_idx < MAX_DUCK_TOKENS {
                        tokens_to_release[tok_idx] = Some(tok);
                        tok_idx += 1;
                    }
                };
                for slot in &mut self.voice_pool {
                    if let Some(m) = &slot.meta
                        && same_cue_group(m.cue_key, key)
                        && m.is_predicted
                    {
                        if let Some(tok) = m.duck_token {
                            push_tok(tok);
                        }
                        slot.begin_linear_fade_out(20.0, self.config.sample_rate);
                    }
                }
                for i in 0..self.virtual_pool.len() {
                    if self.virtual_pool[i]
                        .as_ref()
                        .is_some_and(|v| same_cue_group(v.meta.cue_key, key) && v.meta.is_predicted)
                        && let Some(v) = self.virtual_pool[i].take()
                    {
                        if let Some(tok) = v.meta.duck_token {
                            push_tok(tok);
                        }
                        self.retire_clip(v.meta.clip);
                    }
                }
                for i in 0..self.scheduled_queue.len() {
                    if self.scheduled_queue[i]
                        .as_ref()
                        .is_some_and(|v| same_cue_group(v.meta.cue_key, key) && v.meta.is_predicted)
                        && let Some(v) = self.scheduled_queue[i].take()
                    {
                        if let Some(tok) = v.meta.duck_token {
                            push_tok(tok);
                        }
                        self.retire_clip(v.meta.clip);
                    }
                }
                for tok in tokens_to_release.into_iter().flatten() {
                    self.remove_duck_token(tok);
                }
            }
            AudioCommand::StopCue { cue_key, fade_ms } => {
                let safe_fade = if fade_ms.is_finite() {
                    fade_ms.max(0.0)
                } else {
                    10.0
                };
                let mut tokens_to_release = [None; MAX_DUCK_TOKENS];
                let mut tok_count = 0usize;
                let mut push_tok = |tok: u64| {
                    if tok_count < tokens_to_release.len() {
                        tokens_to_release[tok_count] = Some(tok);
                        tok_count += 1;
                    }
                };
                for i in 0..self.voice_pool.len() {
                    let matches = self.voice_pool[i]
                        .meta
                        .as_ref()
                        .is_some_and(|m| same_cue_group(m.cue_key, cue_key));
                    if !matches {
                        continue;
                    }
                    if let Some(tok) = self.voice_pool[i].meta.as_ref().and_then(|m| m.duck_token) {
                        push_tok(tok);
                    }
                    if safe_fade == 0.0 {
                        if let Some(meta) = self.voice_pool[i].take_meta() {
                            self.retire_clip(meta.clip);
                        }
                    } else {
                        self.voice_pool[i]
                            .begin_linear_fade_out(safe_fade, self.config.sample_rate);
                    }
                }
                for i in 0..self.virtual_pool.len() {
                    if self.virtual_pool[i]
                        .as_ref()
                        .is_some_and(|v| same_cue_group(v.meta.cue_key, cue_key))
                        && let Some(v) = self.virtual_pool[i].take()
                    {
                        if let Some(tok) = v.meta.duck_token {
                            push_tok(tok);
                        }
                        self.retire_clip(v.meta.clip);
                    }
                }
                for i in 0..self.scheduled_queue.len() {
                    if self.scheduled_queue[i]
                        .as_ref()
                        .is_some_and(|v| same_cue_group(v.meta.cue_key, cue_key))
                        && let Some(v) = self.scheduled_queue[i].take()
                    {
                        if let Some(tok) = v.meta.duck_token {
                            push_tok(tok);
                        }
                        self.retire_clip(v.meta.clip);
                    }
                }
                for i in 0..self.stream_pool.len() {
                    if self.stream_pool[i].active
                        && same_cue_group(self.stream_pool[i].cue_key, cue_key)
                    {
                        if safe_fade == 0.0 {
                            let (consumer, tok, _, _) = self.stream_pool[i].clear_take();
                            if let Some(t) = tok {
                                push_tok(t);
                            }
                            if let Some(c) = consumer {
                                self.retire_stream(c);
                            }
                        } else {
                            let st = &mut self.stream_pool[i];
                            if let Some(t) = st.duck_token.take() {
                                push_tok(t);
                            }
                            st.stopping = true;
                            let samples =
                                (safe_fade * 0.001 * self.config.sample_rate as f32).max(1.0);
                            st.fade_step = (st.fade_level / samples).max(1e-6);
                        }
                    }
                }
                for tok in tokens_to_release.into_iter().flatten() {
                    self.remove_duck_token(tok);
                }
            }
            AudioCommand::RevokeSource { actor, actor_gen } => {
                self.revoke_source_inner(actor, actor_gen, GrantRevision(0));
            }
            AudioCommand::RevokeSourceWithRevision {
                actor,
                actor_gen,
                min_allowed_revision,
            } => {
                self.revoke_source_inner(actor, actor_gen, min_allowed_revision);
            }
            AudioCommand::SetReverbPreset(preset) => {
                self.reverb.set_preset(preset);
                self.secret_reverb.set_preset(preset);
            }
            AudioCommand::SetHeadphoneSpatialization(on) => {
                self.config.headphone_spatialization = on;
            }
            AudioCommand::ReleaseDuckToken(tok) => self.remove_duck_token(tok),
            AudioCommand::ResetGeneration {
                playback_gen,
                flush_reverb,
            } => {
                self.playback_gen = playback_gen;
                for i in 0..self.voice_pool.len() {
                    if let Some(m) = self.voice_pool[i].take_meta() {
                        self.retire_clip(m.clip);
                    }
                }
                for i in 0..self.virtual_pool.len() {
                    if let Some(v) = self.virtual_pool[i].take() {
                        self.retire_clip(v.meta.clip);
                    }
                }
                for i in 0..self.scheduled_queue.len() {
                    if let Some(s) = self.scheduled_queue[i].take() {
                        self.retire_clip(s.meta.clip);
                    }
                }
                for i in 0..self.stream_pool.len() {
                    if self.stream_pool[i].active {
                        let (consumer, _, _, _) = self.stream_pool[i].clear_take();
                        if let Some(c) = consumer {
                            self.retire_stream(c);
                        }
                    }
                }
                self.revoked_sources = [None; MAX_REVOKED_SOURCES];
                self.revoked_cursor = 0;
                self.reverb_contributors = [None; MAX_REVERB_CONTRIBUTORS];
                self.steal_click_l = 0.0;
                self.steal_click_r = 0.0;
                self.clear_duck_tokens();
                if flush_reverb {
                    self.reverb.reset();
                    self.secret_reverb.reset();
                    self.limiter.reset();
                }
            }
        }
    }

    fn revoke_source_inner(
        &mut self,
        actor: EntityId,
        actor_gen: u32,
        min_allowed_revision: GrantRevision,
    ) {
        self.record_revocation(actor, actor_gen, min_allowed_revision);
        let mut any_revoked_active = false;
        let mut flush_shared = false;
        let mut flush_secret = false;
        let mut tokens_to_release = [None; MAX_DUCK_TOKENS];
        let mut tok_idx = 0usize;
        let mut record_tok = |tok: u64| {
            if tok_idx < MAX_DUCK_TOKENS {
                tokens_to_release[tok_idx] = Some(tok);
                tok_idx += 1;
            }
        };

        let rule = RevokedEntry::new(actor, actor_gen, min_allowed_revision);
        for i in 0..self.voice_pool.len() {
            let matches = self.voice_pool[i].meta.as_ref().is_some_and(
                |m| matches!(m.source_actor, Some((a, g)) if rule.matches(a, g, m.grant_revision)),
            );
            if matches && let Some(m) = self.voice_pool[i].take_meta() {
                any_revoked_active = true;
                if m.reverb_send > 0.0 {
                    if m.is_secret {
                        flush_secret = true;
                    } else {
                        flush_shared = true;
                    }
                }
                if let Some(tok) = m.duck_token {
                    record_tok(tok);
                }
                self.steal_click_l = 0.0;
                self.steal_click_r = 0.0;
                self.retire_clip(m.clip);
            }
        }

        for i in 0..self.virtual_pool.len() {
            let matches = self.virtual_pool[i].as_ref().is_some_and(|v| {
                matches!(v.meta.source_actor, Some((a, g)) if rule.matches(a, g, v.meta.grant_revision))
            });
            if matches && let Some(v) = self.virtual_pool[i].take() {
                if let Some(tok) = v.meta.duck_token {
                    record_tok(tok);
                }
                self.retire_clip(v.meta.clip);
            }
        }

        for i in 0..self.scheduled_queue.len() {
            let matches = self.scheduled_queue[i].as_ref().is_some_and(|s| {
                matches!(s.meta.source_actor, Some((a, g)) if rule.matches(a, g, s.meta.grant_revision))
            });
            if matches && let Some(s) = self.scheduled_queue[i].take() {
                if let Some(tok) = s.meta.duck_token {
                    record_tok(tok);
                }
                self.retire_clip(s.meta.clip);
            }
        }

        for i in 0..self.stream_pool.len() {
            let matches = self.stream_pool[i].active
                && matches!(self.stream_pool[i].source_actor, Some((a, g)) if rule.matches(a, g, self.stream_pool[i].grant_revision));
            if matches {
                any_revoked_active = true;
                let (consumer, tok, is_secret, reverb_send) = self.stream_pool[i].clear_take();
                if reverb_send > 0.0 {
                    if is_secret {
                        flush_secret = true;
                    } else {
                        flush_shared = true;
                    }
                }
                if let Some(t) = tok {
                    record_tok(t);
                }
                if let Some(c) = consumer {
                    self.retire_stream(c);
                }
            }
        }

        for entry in &mut self.reverb_contributors {
            if let Some(c) = *entry
                && rule.matches(c.actor, c.actor_gen, c.grant_revision)
                && self.sample_cursor < c.expire_sample
            {
                if c.is_secret {
                    flush_secret = true;
                } else {
                    flush_shared = true;
                }
                *entry = None;
            }
        }

        if flush_shared {
            self.reverb.reset();
        }
        if flush_secret {
            self.secret_reverb.reset();
        }
        if any_revoked_active || flush_shared || flush_secret {
            // Flush the 1 ms lookahead limiter delay so zero pre-revocation samples emerge.
            self.limiter.reset();
        }
        for tok in tokens_to_release.into_iter().flatten() {
            self.remove_duck_token(tok);
        }
    }

    fn handle_play(&mut self, req: VoicePlayRequest) {
        if req.playback_gen < self.playback_gen
            || self.is_source_revoked(req.source_actor, req.grant_revision)
        {
            if let Some(tok) = req.duck_token {
                self.notify_duck_token_released(tok);
            }
            self.retire_clip(req.clip);
            return;
        }

        let start_clip_frame = req.start_clip_frame;
        let cutoff_hz = req.occlusion_cutoff_hz;
        let direct_gain_mult = req.direct_gain_mult;
        let start_delay = req.start_delay_frames;
        let start_sample = req.start_sample;
        let meta = ActiveMeta::from_req(req);

        // Schedule future events whose start frame lies past the current control block.
        let scheduled_target = match start_sample {
            Some(s) if s > self.sample_cursor => Some(s),
            Some(_) => None,
            None if start_delay >= MAX_CONTROL_BLOCK_FRAMES => {
                Some(self.sample_cursor.saturating_add(start_delay as u64))
            }
            None => None,
        };
        if let Some(target) = scheduled_target {
            if let Some(empty_idx) = self.scheduled_queue.iter().position(Option::is_none) {
                if let Some(tok) = meta.duck_token {
                    self.add_duck_token(tok);
                }
                self.scheduled_queue[empty_idx] = Some(ScheduledVoice {
                    start_sample: target,
                    meta,
                    playhead: start_clip_frame,
                    cutoff_hz,
                    direct_gain_mult,
                });
            } else {
                self.dropped_voices = self.dropped_voices.saturating_add(1);
                if let Some(tok) = meta.duck_token {
                    self.notify_duck_token_released(tok);
                }
                self.retire_clip(meta.clip);
            }
            return;
        }

        let rel_delay = match start_sample {
            Some(_) => 0,
            None => start_delay,
        };
        self.start_voice_meta(
            meta,
            start_clip_frame,
            rel_delay,
            0,
            cutoff_hz,
            direct_gain_mult,
            0.0,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn attach_stream_slot(
        &mut self,
        cue_key: CueKey,
        consumer: SampleRingConsumer,
        sample_rate: u32,
        channels: u16,
        bus: AudioBus,
        gain: f32,
        reverb_send: f32,
        playback_gen: u32,
        source_actor: Option<(EntityId, u32)>,
        grant_revision: GrantRevision,
        is_secret: bool,
        duck_token: Option<u64>,
    ) {
        if playback_gen < self.playback_gen
            || self.is_source_revoked(source_actor, grant_revision)
            || channels == 0
            || channels > 8
        {
            if let Some(tok) = duck_token {
                self.notify_duck_token_released(tok);
            }
            self.retire_stream(consumer);
            return;
        }
        // Replace existing stream with same cue_key cleanly.
        if let Some(idx) = self
            .stream_pool
            .iter()
            .position(|s| s.active && s.cue_key == cue_key)
        {
            let (old_consumer, old_tok, _, _) = self.stream_pool[idx].clear_take();
            if let Some(tok) = old_tok {
                self.remove_duck_token(tok);
            }
            if let Some(c) = old_consumer {
                self.retire_stream(c);
            }
        }
        let Some(slot_idx) = self.stream_pool.iter().position(|s| !s.active) else {
            self.dropped_voices = self.dropped_voices.saturating_add(1);
            if let Some(tok) = duck_token {
                self.notify_duck_token_released(tok);
            }
            self.retire_stream(consumer);
            return;
        };
        if let Some(tok) = duck_token {
            self.add_duck_token(tok);
        }
        let slot = &mut self.stream_pool[slot_idx];
        slot.active = true;
        slot.cue_key = cue_key;
        slot.consumer = Some(consumer);
        slot.sample_rate = sample_rate.max(4_000);
        slot.channels = channels;
        slot.bus = bus;
        slot.gain = if gain.is_finite() { gain.max(0.0) } else { 0.0 };
        slot.reverb_send = if reverb_send.is_finite() {
            reverb_send.clamp(0.0, 1.0)
        } else {
            0.0
        };
        slot.playback_gen = playback_gen;
        slot.source_actor = source_actor;
        slot.grant_revision = grant_revision;
        slot.is_secret = is_secret;
        slot.duck_token = duck_token;
        slot.fade_level = 1.0;
        slot.fade_step = 0.0;
        slot.stopping = false;
        slot.buf_pos_frame = 0.0;
        slot.buf_frames = 0;
        slot.last_frame = [0.0; 8];
        slot.has_last_frame = false;
        slot.starved = false;
    }

    #[allow(clippy::too_many_arguments)]
    fn start_voice_meta(
        &mut self,
        meta: ActiveMeta,
        playhead: f64,
        start_delay: usize,
        age_samples: u64,
        cutoff_hz: f32,
        direct_gain_mult: f32,
        fade_in_ms: f32,
    ) {
        if let Some(free_idx) = self.voice_pool.iter().position(|s| !s.is_active()) {
            if let Some(tok) = meta.duck_token {
                self.add_duck_token(tok);
            }
            self.record_reverb_contributor(&meta);
            self.voice_pool[free_idx].activate(
                meta,
                playhead,
                start_delay,
                age_samples,
                cutoff_hz,
                direct_gain_mult,
                self.config.sample_rate,
                self.listener,
                fade_in_ms,
            );
            return;
        }

        let cand_gain = compute_predicted_audible_gain(
            meta.position,
            meta.gain,
            direct_gain_mult,
            meta.ref_radius_m,
            meta.max_range_m,
            self.listener.position,
        );
        if let Some(victim_idx) = self.find_steal_candidate(meta.class, cand_gain) {
            let victim_slot = &mut self.voice_pool[victim_idx];
            self.steal_click_l += victim_slot.last_out_l;
            self.steal_click_r += victim_slot.last_out_r;
            let v_playhead = victim_slot.playhead;
            let v_age = victim_slot.age_samples;
            let v_cutoff = victim_slot.cutoff_smoother.target();
            let v_dg = victim_slot.direct_gain_mult.target();
            if let Some(victim_meta) = victim_slot.take_meta() {
                if victim_meta.looping {
                    // Virtualize loop: preserve playhead and duck_token silently.
                    self.insert_virtual_loop(VirtualSlot {
                        meta: victim_meta,
                        playhead: v_playhead,
                        age_samples: v_age,
                        cutoff_hz: v_cutoff,
                        direct_gain_mult: v_dg,
                    });
                } else {
                    self.dropped_voices = self.dropped_voices.saturating_add(1);
                    if let Some(tok) = victim_meta.duck_token {
                        self.remove_duck_token(tok);
                    }
                    self.retire_clip(victim_meta.clip);
                }
            }
            if let Some(tok) = meta.duck_token {
                self.add_duck_token(tok);
            }
            self.record_reverb_contributor(&meta);
            self.voice_pool[victim_idx].activate(
                meta,
                playhead,
                start_delay,
                age_samples,
                cutoff_hz,
                direct_gain_mult,
                self.config.sample_rate,
                self.listener,
                fade_in_ms,
            );
        } else if meta.looping {
            if let Some(tok) = meta.duck_token {
                self.add_duck_token(tok);
            }
            self.insert_virtual_loop(VirtualSlot {
                meta,
                playhead,
                age_samples,
                cutoff_hz,
                direct_gain_mult,
            });
        } else {
            self.dropped_voices = self.dropped_voices.saturating_add(1);
            if let Some(tok) = meta.duck_token {
                self.notify_duck_token_released(tok);
            }
            self.retire_clip(meta.clip);
        }
    }

    fn insert_virtual_loop(&mut self, incoming: VirtualSlot) {
        // Overwrite existing entry for the same CueKey without leaking old clip or duck_token.
        if let Some(idx) = self.virtual_pool.iter().position(|e| {
            e.as_ref()
                .is_some_and(|v| v.meta.cue_key == incoming.meta.cue_key)
        }) {
            if let Some(old) = self.virtual_pool[idx].replace(incoming) {
                if let Some(tok) = old.meta.duck_token
                    && self.virtual_pool[idx]
                        .as_ref()
                        .and_then(|v| v.meta.duck_token)
                        != Some(tok)
                {
                    self.remove_duck_token(tok);
                }
                self.retire_clip(old.meta.clip);
            }
            return;
        }
        if let Some(empty) = self.virtual_pool.iter_mut().find(|e| e.is_none()) {
            *empty = Some(incoming);
            return;
        }
        // Pool full: evict worst virtual loop cleanly (release its duck_token & retire clip).
        let mut worst: Option<(usize, VoiceClass, f32, u64, CueKey)> = None;
        for (i, entry) in self.virtual_pool.iter().enumerate() {
            let Some(v) = entry else {
                continue;
            };
            let g = compute_predicted_audible_gain(
                v.meta.position,
                v.meta.gain,
                v.direct_gain_mult,
                v.meta.ref_radius_m,
                v.meta.max_range_m,
                self.listener.position,
            );
            let replace = match worst {
                None => true,
                Some((_, bc, bg, ba, bk)) => is_better_victim(
                    v.meta.class,
                    g,
                    v.age_samples,
                    v.meta.cue_key,
                    bc,
                    bg,
                    ba,
                    bk,
                ),
            };
            if replace {
                worst = Some((i, v.meta.class, g, v.age_samples, v.meta.cue_key));
            }
        }
        if let Some((idx, _, _, _, _)) = worst {
            if let Some(evicted) = self.virtual_pool[idx].replace(incoming) {
                self.dropped_voices = self.dropped_voices.saturating_add(1);
                if let Some(tok) = evicted.meta.duck_token {
                    self.remove_duck_token(tok);
                }
                self.retire_clip(evicted.meta.clip);
            }
        } else {
            self.dropped_voices = self.dropped_voices.saturating_add(1);
            if let Some(tok) = incoming.meta.duck_token {
                self.remove_duck_token(tok);
            }
            self.retire_clip(incoming.meta.clip);
        }
    }

    fn find_steal_candidate(
        &self,
        incoming_class: VoiceClass,
        incoming_gain: f32,
    ) -> Option<usize> {
        let mut best: Option<(usize, VoiceClass, f32, u64, CueKey)> = None;
        let hazard_count = self
            .voice_pool
            .iter()
            .filter(|v| {
                v.meta
                    .as_ref()
                    .is_some_and(|m| m.class == VoiceClass::Hazard)
            })
            .count();
        let speech_count = self
            .voice_pool
            .iter()
            .filter(|v| {
                v.meta
                    .as_ref()
                    .is_some_and(|m| m.class == VoiceClass::Speech)
            })
            .count();

        let norm_in = normalize_zero(incoming_gain);
        for (i, slot) in self.voice_pool.iter().enumerate() {
            let Some(m) = &slot.meta else {
                continue;
            };
            if m.class == VoiceClass::Hazard
                && hazard_count <= self.config.reserved_hazard_voices
                && incoming_class < VoiceClass::Hazard
            {
                continue;
            }
            if m.class == VoiceClass::Speech
                && speech_count <= self.config.reserved_speech_voices
                && incoming_class < VoiceClass::Speech
            {
                continue;
            }
            let gain = compute_predicted_audible_gain(
                m.position,
                m.gain,
                slot.direct_gain_mult.current(),
                m.ref_radius_m,
                m.max_range_m,
                self.listener.position,
            );
            let eligible = incoming_class > m.class
                || (incoming_class == m.class && norm_in.total_cmp(&gain) != Ordering::Less);
            if !eligible {
                continue;
            }
            let replace = match best {
                None => true,
                Some((_, bc, bg, ba, bk)) => {
                    is_better_victim(m.class, gain, slot.age_samples, m.cue_key, bc, bg, ba, bk)
                }
            };
            if replace {
                best = Some((i, m.class, gain, slot.age_samples, m.cue_key));
            }
        }
        best.map(|(idx, _, _, _, _)| idx)
    }

    fn promote_due_scheduled(&mut self, block_end_sample: u64) {
        for i in 0..self.scheduled_queue.len() {
            let due = self.scheduled_queue[i]
                .as_ref()
                .is_some_and(|s| s.start_sample < block_end_sample);
            if due && let Some(sv) = self.scheduled_queue[i].take() {
                if sv.meta.playback_gen < self.playback_gen {
                    if let Some(tok) = sv.meta.duck_token {
                        self.remove_duck_token(tok);
                    }
                    self.retire_clip(sv.meta.clip);
                    continue;
                }
                let delay = sv.start_sample.saturating_sub(self.sample_cursor) as usize;
                self.start_voice_meta(
                    sv.meta,
                    sv.playhead,
                    delay,
                    0,
                    sv.cutoff_hz,
                    sv.direct_gain_mult,
                    0.0,
                );
            }
        }
    }

    fn resurrect_virtual_loops(&mut self) {
        // Fill any free active slots with highest-priority / loudest virtualized loops.
        while self.voice_pool.iter().any(|s| !s.is_active()) {
            let mut best_idx: Option<(usize, VoiceClass, f32, u64, CueKey)> = None;
            for (i, entry) in self.virtual_pool.iter().enumerate() {
                let Some(v) = entry else {
                    continue;
                };
                let g = compute_predicted_audible_gain(
                    v.meta.position,
                    v.meta.gain,
                    v.direct_gain_mult,
                    v.meta.ref_radius_m,
                    v.meta.max_range_m,
                    self.listener.position,
                );
                let better = match best_idx {
                    None => true,
                    Some((_, bc, bg, ba, bk)) => {
                        v.meta
                            .class
                            .cmp(&bc)
                            .then_with(|| g.total_cmp(&bg))
                            .then_with(|| v.age_samples.cmp(&ba))
                            .then_with(|| bk.cmp(&v.meta.cue_key))
                            == Ordering::Greater
                    }
                };
                if better {
                    best_idx = Some((i, v.meta.class, g, v.age_samples, v.meta.cue_key));
                }
            }
            let Some((idx, _, _, _, _)) = best_idx else {
                break;
            };
            if let Some(vl) = self.virtual_pool[idx].take() {
                self.start_voice_meta(
                    vl.meta,
                    vl.playhead,
                    0,
                    vl.age_samples,
                    vl.cutoff_hz,
                    vl.direct_gain_mult,
                    4.0,
                );
            }
        }
    }

    fn update_control_block(&mut self, chunk_frames: usize) {
        let sr = self.config.sample_rate as f32;
        let listener_pos = self.listener.position;
        let listener = self.listener;

        // 1. Advance virtualized loops ONCE per control block (never per sample!).
        for i in 0..self.virtual_pool.len() {
            let finished = if let Some(vl) = &mut self.virtual_pool[i] {
                let step =
                    (vl.meta.clip.sample_rate as f64 / f64::from(sr)) * f64::from(vl.meta.pitch);
                advance_playhead(
                    &mut vl.playhead,
                    &mut vl.age_samples,
                    &vl.meta,
                    chunk_frames,
                    step,
                )
            } else {
                false
            };
            if finished && let Some(vl) = self.virtual_pool[i].take() {
                if let Some(tok) = vl.meta.duck_token {
                    self.remove_duck_token(tok);
                }
                self.retire_clip(vl.meta.clip);
            }
        }

        // 2. Promote any due scheduled future voices and resurrect virtual loops into open slots.
        self.promote_due_scheduled(self.sample_cursor.saturating_add(chunk_frames as u64));
        self.resurrect_virtual_loops();

        // 3. Precompute spatial targets & biquad cutoffs ONCE per control block per active voice.
        let use_binaural = self.config.headphone_spatialization;
        for slot in &mut self.voice_pool {
            let Some(m) = &slot.meta else {
                continue;
            };
            let fc = slot.cutoff_smoother.current();
            slot.occlusion_lpf_l.set_cutoff(fc);
            if !matches!(m.position, AuthorizedPosition::Exact(_)) {
                slot.occlusion_lpf_r.set_cutoff(fc);
            }
            match m.position {
                AuthorizedPosition::Exact(pos) => {
                    let offset = pos - listener_pos;
                    let dist = offset.length();
                    let range_target = if !dist.is_finite() || dist >= m.max_range_m {
                        0.0
                    } else {
                        (m.ref_radius_m / dist.max(m.ref_radius_m)).clamp(0.0, 1.0)
                    };
                    slot.range_gain.set_target(range_target);
                    let dir = if dist > 1e-4 && dist.is_finite() {
                        listener.world_to_listener_audio(offset) / dist
                    } else {
                        Vec3::new(0.0, 0.0, 1.0)
                    };
                    if use_binaural {
                        slot.binaural.set_direction(dir.x, dir.z);
                    } else {
                        slot.pan_x = dir.x.clamp(-1.0, 1.0);
                        let (gl, gr) = EqualPowerPanner::gains(slot.pan_x);
                        slot.pan_gl = gl;
                        slot.pan_gr = gr;
                    }
                }
                AuthorizedPosition::CoarseRegion(_) | AuthorizedPosition::ListenerLocal => {
                    slot.range_gain.set_target(1.0);
                }
            }
        }
    }

    fn mix_stream_sample(
        slot: &mut StreamSlot,
        out_sr: f32,
        underruns: &mut u64,
    ) -> (f32, f32, bool) {
        let ch = usize::from(slot.channels).max(1);
        let step = f64::from(slot.sample_rate) / f64::from(out_sr);
        let mut s_l = 0.0_f32;
        let mut s_r = 0.0_f32;

        // Refill small per-slot pre-allocated buffer from the lock-free ring without allocating.
        let need_frame = slot.buf_pos_frame.floor() as usize;
        if need_frame >= slot.buf_frames {
            let cap_frames = (slot.buf.len() / ch).max(1);
            let read_len = cap_frames * ch;
            let popped = if let Some(consumer) = slot.consumer.as_mut() {
                consumer.poll_flush();
                consumer.pop_slice(&mut slot.buf[..read_len])
            } else {
                0
            };
            slot.buf_frames = popped / ch;
            slot.buf_pos_frame = 0.0;
            if slot.buf_frames == 0 && !slot.stopping {
                if !slot.starved {
                    *underruns = underruns.saturating_add(1);
                    slot.starved = true;
                }
            } else if slot.buf_frames > 0 {
                slot.starved = false;
            }
        }

        if slot.buf_frames > 0 {
            let idx = (slot.buf_pos_frame.floor() as usize).min(slot.buf_frames - 1);
            let next_idx = (idx + 1).min(slot.buf_frames - 1);
            let frac = (slot.buf_pos_frame - slot.buf_pos_frame.floor()).clamp(0.0, 1.0) as f32;
            let base = idx * ch;
            let next_base = next_idx * ch;
            let l0 = sanitize_sample(slot.buf[base]);
            let l1 = sanitize_sample(slot.buf[next_base]);
            let r0 = if ch >= 2 {
                sanitize_sample(slot.buf[base + 1])
            } else {
                l0
            };
            let r1 = if ch >= 2 {
                sanitize_sample(slot.buf[next_base + 1])
            } else {
                l1
            };
            let l = l0 + (l1 - l0) * frac;
            let r = r0 + (r1 - r0) * frac;
            for c in 0..ch.min(8) {
                let s0 = sanitize_sample(slot.buf[base + c]);
                let s1 = sanitize_sample(slot.buf[next_base + c]);
                slot.last_frame[c] = s0 + (s1 - s0) * frac;
            }
            slot.has_last_frame = true;
            s_l = l;
            s_r = r;
            slot.buf_pos_frame += step;
        } else if slot.has_last_frame {
            // Smooth decay toward zero on brief underrun instead of popping.
            for sample in slot.last_frame.iter_mut().take(ch.min(8)) {
                *sample *= 0.99;
            }
            s_l = slot.last_frame[0];
            s_r = if ch >= 2 { slot.last_frame[1] } else { s_l };
        }

        if slot.stopping && slot.fade_step > 0.0 {
            slot.fade_level = (slot.fade_level - slot.fade_step).max(0.0);
        }
        let finished = slot.stopping && slot.fade_level <= 1e-5;
        (s_l * slot.fade_level, s_r * slot.fade_level, finished)
    }

    /// Drains all pending lock-free commands from the simulation thread.
    pub fn drain_commands(&mut self, consumer: &mut CommandConsumer<AudioCommand>) {
        while let Some(cmd) = consumer.try_pop() {
            self.apply_command(cmd);
        }
    }

    /// Records a stream underrun.
    pub fn record_underrun(&mut self) {
        self.underruns = self.underruns.saturating_add(1);
    }

    /// Renders `out_stereo.len() / 2` interleaved stereo frames (`[L0, R0, L1, R1, ...]`).
    ///
    /// Zero-fills any trailing odd element when `out_stereo.len()` is odd.
    pub fn render_block(&mut self, out_stereo: &mut [f32]) {
        let total_frames = out_stereo.len() / 2;
        if out_stereo.len() % 2 == 1 {
            out_stereo[total_frames * 2] = 0.0;
        }
        if total_frames == 0 {
            return;
        }

        let sr = self.config.sample_rate as f32;
        let use_binaural = self.config.headphone_spatialization;
        let mut block_peak = 0.0_f32;
        let mut frame_offset = 0usize;

        while frame_offset < total_frames {
            let chunk = (total_frames - frame_offset).min(MAX_CONTROL_BLOCK_FRAMES);
            self.update_control_block(chunk);

            for local_f in 0..chunk {
                let mut dry_l = 0.0_f32;
                let mut dry_r = 0.0_f32;
                let mut shared_rev_send = 0.0_f32;
                let mut secret_rev_send = 0.0_f32;

                let master = self.master_gain.next_sample();
                let mute_gain = self.master_mute_smoother.next_sample();
                let duck = self.music_duck_smoother.next_sample();

                let mut bus_g = [1.0_f32; AudioBus::COUNT];
                for (i, bg) in self.bus_gains.iter_mut().enumerate() {
                    bus_g[i] = bg.next_sample();
                }

                // Active voices from pre-allocated pool.
                for i in 0..self.voice_pool.len() {
                    let finish_meta = {
                        let slot = &mut self.voice_pool[i];
                        if !slot.is_active() {
                            continue;
                        }
                        if slot.start_delay > 0 {
                            slot.start_delay -= 1;
                            continue;
                        }

                        let _ = slot.cutoff_smoother.next_sample();
                        let fade = slot.step_fade();
                        let occ_gain = slot.direct_gain_mult.next_sample();
                        let range_g = slot.range_gain.next_sample();
                        let Some(m) = &slot.meta else {
                            continue;
                        };

                        let mut g_bus = bus_g[m.bus as usize];
                        if m.bus == AudioBus::Music {
                            g_bus *= duck;
                        }
                        let total_gain = m.gain * fade * occ_gain * g_bus;

                        let (vl, vr, rev_mono) = match m.position {
                            AuthorizedPosition::ListenerLocal
                            | AuthorizedPosition::CoarseRegion(_) => {
                                let s_l = m.clip.sample_hermite(slot.playhead, 0, m.looping);
                                let s_r = if m.clip.channels >= 2 {
                                    m.clip.sample_hermite(slot.playhead, 1, m.looping)
                                } else {
                                    s_l
                                };
                                let ol = slot.occlusion_lpf_l.process(s_l) * total_gain;
                                let or = slot.occlusion_lpf_r.process(s_r) * total_gain;
                                (ol, or, (ol + or) * 0.5)
                            }
                            AuthorizedPosition::Exact(_) => {
                                let mono = if m.clip.channels >= 2 {
                                    (m.clip.sample_hermite(slot.playhead, 0, m.looping)
                                        + m.clip.sample_hermite(slot.playhead, 1, m.looping))
                                        * 0.5
                                } else {
                                    m.clip.sample_hermite(slot.playhead, 0, m.looping)
                                };
                                let filtered =
                                    slot.occlusion_lpf_l.process(mono) * total_gain * range_g;
                                let (pl, pr) = if use_binaural {
                                    slot.binaural.process_smoothed(filtered)
                                } else {
                                    (filtered * slot.pan_gl, filtered * slot.pan_gr)
                                };
                                // Pan-independent pre-pan mono send (avoids +3 dB center bump).
                                (pl, pr, filtered)
                            }
                        };

                        slot.last_out_l = vl;
                        slot.last_out_r = vr;
                        dry_l += vl;
                        dry_r += vr;
                        if !matches!(m.bus, AudioBus::Ui | AudioBus::Music) && m.reverb_send > 0.0 {
                            let send = rev_mono * m.reverb_send;
                            if m.is_secret {
                                secret_rev_send += send;
                            } else {
                                shared_rev_send += send;
                            }
                        }

                        let step = (m.clip.sample_rate as f64 / f64::from(sr)) * f64::from(m.pitch);
                        let ended =
                            advance_playhead(&mut slot.playhead, &mut slot.age_samples, m, 1, step);
                        let faded_out = slot.stopping && fade <= 1e-5;
                        ended || faded_out
                    };

                    if finish_meta && let Some(done) = self.voice_pool[i].take_meta() {
                        if let Some(tok) = done.duck_token {
                            self.remove_duck_token(tok);
                        }
                        self.retire_clip(done.clip);
                    }
                }

                // Live streaming sources from pre-allocated stream slot pool.
                for i in 0..self.stream_pool.len() {
                    let finished = if self.stream_pool[i].active {
                        let st = &mut self.stream_pool[i];
                        let (raw_l, raw_r, done) =
                            Self::mix_stream_sample(st, sr, &mut self.underruns);
                        let mut g_bus = bus_g[st.bus as usize];
                        if st.bus == AudioBus::Music {
                            g_bus *= duck;
                        }
                        let sl = raw_l * st.gain * g_bus;
                        let sr_out = raw_r * st.gain * g_bus;
                        dry_l += sl;
                        dry_r += sr_out;
                        if !matches!(st.bus, AudioBus::Ui | AudioBus::Music) && st.reverb_send > 0.0
                        {
                            let send = (sl + sr_out) * 0.5 * st.reverb_send;
                            if st.is_secret {
                                secret_rev_send += send;
                            } else {
                                shared_rev_send += send;
                            }
                        }
                        done
                    } else {
                        false
                    };
                    if finished {
                        let (consumer, tok, _, _) = self.stream_pool[i].clear_take();
                        if let Some(t) = tok {
                            self.remove_duck_token(t);
                        }
                        if let Some(c) = consumer {
                            self.retire_stream(c);
                        }
                    }
                }

                // Decay short steal de-click offset (~2 ms).
                dry_l += self.steal_click_l;
                dry_r += self.steal_click_r;
                self.steal_click_l = sanitize_sample(self.steal_click_l * 0.96);
                self.steal_click_r = sanitize_sample(self.steal_click_r * 0.96);

                let (rev_l, rev_r) = self.reverb.process_mono(shared_rev_send);
                let (srev_l, srev_r) = self.secret_reverb.process_mono(secret_rev_send);
                let sum_l = (dry_l + rev_l + srev_l) * master * mute_gain;
                let sum_r = (dry_r + rev_r + srev_r) * master * mute_gain;

                let (lim_l, lim_r) = self.limiter.process_stereo(sum_l, sum_r);
                let out_idx = (frame_offset + local_f) * 2;
                out_stereo[out_idx] = lim_l;
                out_stereo[out_idx + 1] = lim_r;
                block_peak = block_peak.max(lim_l.abs().max(lim_r.abs()));
                self.sample_cursor = self.sample_cursor.saturating_add(1);
            }

            frame_offset += chunk;
        }

        self.recent_peak = block_peak;
    }

    /// Reads current telemetry snapshot using fixed-width `u64` byte counters.
    pub fn status(
        &self,
        awaiting_user_gesture: bool,
        decoded_bank_bytes: u64,
    ) -> AudioStatusSnapshot {
        AudioStatusSnapshot {
            active_voices: self.active_voice_count() as u32,
            virtualized_voices: self.virtualized_loop_count() as u32,
            dropped_voices: self.dropped_voices,
            underruns: self.underruns,
            decoded_bank_bytes,
            stream_buffer_bytes: self.stream_buffer_bytes(),
            peak_linear: self.recent_peak,
            output_latency_ms: self.output_latency_ms,
            awaiting_user_gesture,
            sample_rate: self.config.sample_rate,
            playback_gen: self.playback_gen,
        }
    }

    /// Total ring buffer bytes currently attached across live streams.
    pub fn stream_buffer_bytes(&self) -> u64 {
        self.stream_pool
            .iter()
            .filter(|st| st.active)
            .filter_map(|st| st.consumer.as_ref())
            .fold(0u64, |acc, c| {
                acc.saturating_add(
                    (c.capacity() as u64).saturating_mul(core::mem::size_of::<f32>() as u64),
                )
            })
    }

    /// Number of active rendered voices.
    pub fn active_voice_count(&self) -> usize {
        self.voice_pool.iter().filter(|s| s.is_active()).count()
    }

    /// Number of virtualized loops silently tracking sample time.
    pub fn virtualized_loop_count(&self) -> usize {
        self.virtual_pool.iter().filter(|e| e.is_some()).count()
    }

    /// Number of future voices awaiting their scheduled frame.
    pub fn scheduled_voice_count(&self) -> usize {
        self.scheduled_queue.iter().filter(|e| e.is_some()).count()
    }

    /// Number of live attached streaming sources.
    pub fn attached_stream_count(&self) -> usize {
        self.stream_pool.iter().filter(|e| e.active).count()
    }

    /// Total voices dropped due to capacity limits.
    #[inline]
    pub const fn dropped_voices(&self) -> u64 {
        self.dropped_voices
    }

    /// Total retired GC items dropped because the return ring overflowed.
    #[inline]
    pub const fn dropped_retired_gc(&self) -> u64 {
        self.dropped_retired_gc
    }

    /// Total recorded stream underruns.
    #[inline]
    pub const fn underruns(&self) -> u64 {
        self.underruns
    }

    /// Whether `key` is currently active in the rendered voice pool.
    pub fn is_cue_playing(&self, key: CueKey) -> bool {
        self.voice_pool
            .iter()
            .any(|s| s.meta.as_ref().is_some_and(|m| m.cue_key == key))
    }

    /// Reads current playhead of an active rendered cue.
    pub fn active_voice_playhead(&self, key: CueKey) -> Option<f64> {
        self.voice_pool
            .iter()
            .find(|s| s.meta.as_ref().is_some_and(|m| m.cue_key == key))
            .map(|s| s.playhead)
    }

    /// Reads current playhead of a virtualized loop.
    pub fn virtual_loop_playhead(&self, key: CueKey) -> Option<f64> {
        self.virtual_pool
            .iter()
            .flatten()
            .find(|v| v.meta.cue_key == key)
            .map(|v| v.playhead)
    }

    /// Current music ducking gain (`1.0` = unducked, `< 1.0` = ducked during speech).
    #[inline]
    pub const fn current_duck_gain(&self) -> f32 {
        self.music_duck_smoother.current()
    }

    /// Returns whether `token` is currently held in the ducking table.
    pub fn has_duck_token(&self, token: u64) -> bool {
        self.duck_tokens.contains(&Some(token))
    }

    /// Number of currently held ducking tokens.
    pub fn held_duck_token_count(&self) -> usize {
        self.duck_tokens.iter().filter(|s| s.is_some()).count()
    }

    /// Direct reference to the limiter (useful for inspecting lookahead frames).
    #[inline]
    pub const fn limiter(&self) -> &PeakLimiter {
        &self.limiter
    }
}
