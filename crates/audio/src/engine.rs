//! Unified high-level RG Audio Engine combining occurrence emission, authoritative portal
//! propagation, sound banks, deduplication, redacted priority-sorted captions, live streaming,
//! Watchdog revocation, and platform recovery.
//!
//! Supports both:
//! - [`AudioEngine::new_realtime`]: drives [`AudioRenderCallback`] strictly over lock-free SPSC
//!   command and garbage-return rings.
//! - [`AudioEngine::new_offline`]: synchronous headless/test mode owning [`AudioMixer`] directly.

use std::collections::BTreeMap;

use glam::Vec3;
use rg_core::{
    AcousticOccluder, AudiencePolicy, AudioStatusSnapshot, CaptionCategory, CaptionCue,
    CaptionDirection, CueKey, DisclosureLevel, DisclosureOracle, EntityId, GrantRevision, LocaleId,
    PlatformLifecycleEvent, PortalAcousticState, RegionId, RoomId, SeatId, SoundBankId,
    SubtitleKey, TeamId,
};

use crate::backend::{AudioRenderCallback, RealTimeBridgeHandle, RealTimePullBridge};
use crate::bank::{AudioClip, SoundBankRegistry, StreamingAudioSource};
use crate::dsp::ReverbPreset;
use crate::hearing::{
    HearingConfig, HearingStimulus, PortalGraph, PropagationResult, SoundPropagationEngine,
};
use crate::mixer::{
    AudioBus, AudioCommand, AudioMixer, AudioMixerConfig, AuthorizedPosition, CueLedger,
    ListenerTransform, SampleClockAnchor, VoiceClass, VoicePlayRequest,
};
use crate::occurrence::{
    MotionStepReport, SoundLayerKind, SoundOccurrenceKind, StepAccumulator, StepAccumulatorConfig,
    WorldSoundEvent,
};

/// Default maximum simultaneous active captions retained by [`CaptionQueue`].
pub const DEFAULT_MAX_CAPTIONS: usize = 16;
/// Maximum age in simulation ticks for slightly late events before discarding as stale.
pub const MAX_LATE_EVENT_TICKS: u64 = 2;

/// Traces direct-path occlusion loss across either a same-room ray or portal-path segments.
///
/// Cross-room rule: traces `(source -> entry_portal) + (exit_portal -> listener)` so solid
/// interior walls/pillars along the acoustic route are attenuated without double-counting the
/// inter-room barrier that the portal itself penetrates. Non-finite occluder results fail safe to
/// [`PortalAcousticState::FALLBACK_BLOCKED_LOSS_DB`].
pub fn trace_path_occlusion_db(
    occluder: &dyn AcousticOccluder,
    source_room: RoomId,
    source_pos: Vec3,
    listener_room: RoomId,
    listener_pos: Vec3,
    portal_res: &PropagationResult,
) -> f32 {
    let sanitize_loss = |loss: f32| {
        if loss.is_finite() {
            loss.max(0.0)
        } else {
            PortalAcousticState::FALLBACK_BLOCKED_LOSS_DB
        }
    };
    if source_room == listener_room {
        return sanitize_loss(
            occluder
                .trace_occlusion_loss_db(source_pos, listener_pos)
                .loss_db,
        );
    }
    if let (Some(entry), Some(exit)) = (portal_res.entry_portal_pos, portal_res.exit_portal_pos) {
        let seg_a = sanitize_loss(occluder.trace_occlusion_loss_db(source_pos, entry).loss_db);
        let seg_b = sanitize_loss(occluder.trace_occlusion_loss_db(exit, listener_pos).loss_db);
        seg_a + seg_b
    } else {
        sanitize_loss(
            occluder
                .trace_occlusion_loss_db(source_pos, listener_pos)
                .loss_db,
        )
    }
}

/// Playback styling hints passed when presenting a [`WorldSoundEvent`].
#[derive(Debug, Clone)]
pub struct SoundPlaySpec {
    /// Default sound bank (used for footsteps/landings and fallback).
    pub bank: SoundBankId,
    /// Distinct swish/miss bank for `Melee { confirmed_hit: false }`.
    pub miss_bank: Option<SoundBankId>,
    /// Optional per-layer sound bank overrides (e.g., mechanical bolt click, distant report, room tail).
    pub layer_banks: BTreeMap<SoundLayerKind, SoundBankId>,
    /// Target output bus.
    pub bus: AudioBus,
    /// Voice priority class.
    pub class: VoiceClass,
    /// Base linear gain (`0.0..=2.0`).
    pub gain: f32,
    /// Reverb send fraction `[0.0, 1.0]`.
    pub reverb_send: f32,
    /// Caption duration in ticks when a subtitle key is attached.
    pub caption_duration_ticks: u64,
    /// Routes reverb send into the isolated secret reverb bus.
    pub is_secret: bool,
}

impl SoundPlaySpec {
    /// Convenience constructor for a standard single-bank event spec.
    pub fn simple(
        bank: SoundBankId,
        bus: AudioBus,
        class: VoiceClass,
        gain: f32,
        reverb_send: f32,
    ) -> Self {
        Self {
            bank,
            miss_bank: None,
            layer_banks: BTreeMap::new(),
            bus,
            class,
            gain,
            reverb_send,
            caption_duration_ticks: 60,
            is_secret: false,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct RevocationRecord {
    max_revoked_gen: u32,
    min_allowed_revision: GrantRevision,
    full_gen_revoked: bool,
}

impl RevocationRecord {
    fn new(actor_gen: u32, min_allowed_revision: GrantRevision) -> Self {
        Self {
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

    fn matches(self, actor_gen: u32, grant_revision: GrantRevision) -> bool {
        if actor_gen < self.max_revoked_gen {
            return true;
        }
        if actor_gen == self.max_revoked_gen {
            return self.full_gen_revoked || grant_revision < self.min_allowed_revision;
        }
        false
    }
}

/// Bounded, revocation-aware caption queue strictly kept sorted by descending priority.
#[derive(Debug)]
pub struct CaptionQueue {
    cues: Vec<CaptionCue>,
    localized_strings: BTreeMap<(SubtitleKey, LocaleId), String>,
    revoked_sources: BTreeMap<EntityId, RevocationRecord>,
    fallback_locale: LocaleId,
    max_cues: usize,
}

impl Default for CaptionQueue {
    fn default() -> Self {
        Self::new(LocaleId::EN)
    }
}

impl CaptionQueue {
    /// Creates an empty caption queue capped at [`DEFAULT_MAX_CAPTIONS`].
    pub fn new(fallback_locale: LocaleId) -> Self {
        Self {
            cues: Vec::new(),
            localized_strings: BTreeMap::new(),
            revoked_sources: BTreeMap::new(),
            fallback_locale,
            max_cues: DEFAULT_MAX_CAPTIONS,
        }
    }

    /// Configures maximum retained active captions.
    pub fn with_max_cues(mut self, max_cues: usize) -> Self {
        self.max_cues = max_cues.max(1);
        self.enforce_cap_and_sort();
        self
    }

    /// Registers localized text for a subtitle key.
    pub fn register_text(&mut self, key: SubtitleKey, locale: LocaleId, text: impl Into<String>) {
        self.localized_strings.insert((key, locale), text.into());
    }

    /// Resolves text using `locale` then `fallback_locale`.
    pub fn resolve_text(&self, key: SubtitleKey, locale: LocaleId) -> Option<String> {
        self.localized_strings
            .get(&(key, locale))
            .or_else(|| self.localized_strings.get(&(key, self.fallback_locale)))
            .cloned()
    }

    /// Redacts `cue` for `level` via [`CaptionCue::redacted_for`], checks revocation state,
    /// deduplicates by `cue_key`, maintains descending priority order, and enforces `max_cues`.
    pub fn push(&mut self, cue: CaptionCue, level: DisclosureLevel) -> bool {
        if let Some(speaker) = cue.speaker
            && let Some(rec) = self.revoked_sources.get(&speaker)
            && rec.matches(cue.source_gen, cue.grant_revision)
        {
            return false;
        }
        let Some(redacted) = cue.redacted_for(level) else {
            return false;
        };
        if let Some(existing) = self.cues.iter_mut().find(|c| c.cue_key == redacted.cue_key) {
            if redacted.grant_revision >= existing.grant_revision {
                *existing = redacted;
                self.enforce_cap_and_sort();
            }
            return true;
        }
        self.cues.push(redacted);
        self.enforce_cap_and_sort();
        true
    }

    fn enforce_cap_and_sort(&mut self) {
        self.cues.sort_by(|a, b| {
            b.priority
                .cmp(&a.priority)
                .then_with(|| b.expires_at_tick.cmp(&a.expires_at_tick))
                .then_with(|| a.cue_key.cmp(&b.cue_key))
        });
        if self.cues.len() > self.max_cues {
            self.cues.truncate(self.max_cues);
        }
    }

    /// Expires captions whose exclusive `expires_at_tick` has been reached (`tick >= expires_at_tick`).
    pub fn expire(&mut self, current_tick: u64) {
        self.cues.retain(|c| c.is_active_at(current_tick));
    }

    /// Immediately removes any caption belonging to a revoked actor/generation and blocks late arrivals.
    pub fn revoke_source(&mut self, actor: EntityId, actor_gen: u32) {
        self.revoke_source_with_revision(actor, actor_gen, GrantRevision(0));
    }

    /// Revokes `(actor, <= actor_gen)` and rejects future captions older than `min_allowed_revision`.
    pub fn revoke_source_with_revision(
        &mut self,
        actor: EntityId,
        actor_gen: u32,
        min_allowed_revision: GrantRevision,
    ) {
        let rule = RevocationRecord::new(actor_gen, min_allowed_revision);
        self.revoked_sources
            .entry(actor)
            .and_modify(|e| e.update(actor_gen, min_allowed_revision))
            .or_insert(rule);
        self.cues.retain(|c| {
            !(c.speaker == Some(actor) && rule.matches(c.source_gen, c.grant_revision))
        });
    }

    /// Immediately cancels captions for a skipped dialogue line or cue key.
    pub fn remove_cue(&mut self, cue_key: CueKey) {
        self.cues.retain(|c| c.cue_key != cue_key);
    }

    /// Clears all active captions and revocation entries (checkpoint restore / hard reset).
    pub fn clear(&mut self) {
        self.cues.clear();
        self.revoked_sources.clear();
    }

    /// Returns active captions strictly sorted by descending priority and bounded by `max_cues`.
    pub fn active(&self) -> &[CaptionCue] {
        &self.cues
    }
}

/// Configuration for [`AudioEngine`].
#[derive(Debug, Clone)]
pub struct AudioEngineConfig {
    /// Mixer configuration.
    pub mixer: AudioMixerConfig,
    /// Stride footstep configuration.
    pub steps: StepAccumulatorConfig,
    /// AI hearing configuration.
    pub hearing: HearingConfig,
    /// Local listener seat.
    pub listener_seat: SeatId,
    /// Local listener team.
    pub listener_team: Option<TeamId>,
    /// Requested locale for speech and subtitles.
    pub locale: LocaleId,
    /// Simulation tick rate in Hz (default `60`).
    pub tick_hz: u64,
}

impl Default for AudioEngineConfig {
    fn default() -> Self {
        Self {
            mixer: AudioMixerConfig::default(),
            steps: StepAccumulatorConfig::default(),
            hearing: HearingConfig::default(),
            listener_seat: SeatId(0),
            listener_team: None,
            locale: LocaleId::EN,
            tick_hz: 60,
        }
    }
}

#[derive(Clone)]
struct ActiveLoopSnapshot {
    req: VoicePlayRequest,
}

#[derive(Debug, Clone, Copy)]
struct SpeechTokenRecord {
    token: u64,
    actor: Option<(EntityId, u32)>,
}

enum MixerTransport {
    Offline(Box<AudioMixer>),
    Realtime {
        handle: RealTimeBridgeHandle,
        cached_stream_bytes: u64,
        cached_sample_cursor: u64,
    },
}

/// Unified RG Audio Engine driving either a synchronous offline mixer or a lock-free SPSC
/// [`AudioRenderCallback`] real-time bridge.
pub struct AudioEngine {
    config: AudioEngineConfig,
    /// Simulation stride/footstep emitter.
    pub steps: StepAccumulator,
    /// Authoritative room-portal propagation and AI hearing engine.
    pub propagation: SoundPropagationEngine,
    /// Sound bank registry with non-repeating shuffle bags.
    pub banks: SoundBankRegistry,
    transport: MixerTransport,
    /// Authorized subtitle/caption queue (independent of mute!).
    pub captions: CaptionQueue,
    /// Prediction/confirmation deduplication ledger.
    pub ledger: CueLedger,
    /// Tick-to-sample clock anchor.
    pub clock: SampleClockAnchor,
    /// Local listener seat.
    pub listener_seat: SeatId,
    /// Local listener team.
    pub listener_team: Option<TeamId>,
    /// Active listener transform.
    pub listener_transform: ListenerTransform,
    /// Current acoustic room containing the listener.
    pub listener_room: RoomId,
    /// Current locale.
    pub locale: LocaleId,
    /// Whether browser autoplay policy currently blocks audio output.
    pub awaiting_user_gesture: bool,
    /// Active playback generation (bumped on checkpoint restore).
    pub playback_gen: u32,
    next_duck_token: u64,
    active_speech_tokens: BTreeMap<CueKey, SpeechTokenRecord>,
    active_loops: BTreeMap<CueKey, ActiveLoopSnapshot>,
    revoked_sources: BTreeMap<EntityId, RevocationRecord>,
    attached_stream_bytes: BTreeMap<CueKey, u64>,
    /// Total expired one-shots discarded while awaiting browser unlock.
    pub discarded_unlocked_oneshots: u64,
    /// Total stale speech lines whose queued audio was discarded on autoplay block / unlock.
    pub discarded_stale_speech: u64,
    /// Total commands dropped because the real-time SPSC command ring was full.
    pub dropped_commands: u64,
    /// Latest room reverb preset (re-applied on sample-rate route changes).
    current_reverb: ReverbPreset,
    bus_gains: [f32; AudioBus::COUNT],
    master_gain: f32,
    headphone_spatialization: bool,
    output_latency_ms: f32,
    muted: bool,
}

impl AudioEngine {
    /// Creates an offline engine owning [`AudioMixer`] synchronously (ideal for headless tests).
    pub fn new_offline(mut config: AudioEngineConfig) -> Self {
        config.mixer.sample_rate = config.mixer.sample_rate.max(4_000);
        let sr = config.mixer.sample_rate;
        let tick_hz = config.tick_hz.max(1);
        let mixer = AudioMixer::new(config.mixer);
        let latency = mixer.output_latency_ms();
        Self::build(
            config,
            sr,
            tick_hz,
            MixerTransport::Offline(Box::new(mixer)),
            latency,
        )
    }

    /// Creates a real-time engine connected to an [`AudioRenderCallback`] solely over lock-free
    /// SPSC command and garbage-return rings.
    pub fn new_realtime(
        mut config: AudioEngineConfig,
        command_queue_capacity: usize,
    ) -> Option<(Self, AudioRenderCallback)> {
        config.mixer.sample_rate = config.mixer.sample_rate.max(4_000);
        let sr = config.mixer.sample_rate;
        let tick_hz = config.tick_hz.max(1);
        let (handle, callback) = RealTimePullBridge::create(config.mixer, command_queue_capacity)?;
        let latency = callback.output_latency_ms();
        let engine = Self::build(
            config,
            sr,
            tick_hz,
            MixerTransport::Realtime {
                handle,
                cached_stream_bytes: 0,
                cached_sample_cursor: 0,
            },
            latency,
        );
        Some((engine, callback))
    }

    fn build(
        config: AudioEngineConfig,
        sr: u32,
        tick_hz: u64,
        transport: MixerTransport,
        output_latency_ms: f32,
    ) -> Self {
        let headphone_spatialization = config.mixer.headphone_spatialization;
        Self {
            steps: StepAccumulator::new(config.steps),
            propagation: SoundPropagationEngine::new(PortalGraph::default(), config.hearing),
            banks: SoundBankRegistry::new(),
            transport,
            captions: CaptionQueue::new(LocaleId::EN),
            ledger: CueLedger::new(512),
            clock: SampleClockAnchor::new(sr, tick_hz, 0, 0),
            listener_seat: config.listener_seat,
            listener_team: config.listener_team,
            listener_transform: ListenerTransform::default(),
            listener_room: RoomId(0),
            locale: config.locale,
            awaiting_user_gesture: false,
            playback_gen: 1,
            next_duck_token: 1,
            active_speech_tokens: BTreeMap::new(),
            active_loops: BTreeMap::new(),
            revoked_sources: BTreeMap::new(),
            attached_stream_bytes: BTreeMap::new(),
            discarded_unlocked_oneshots: 0,
            discarded_stale_speech: 0,
            dropped_commands: 0,
            current_reverb: ReverbPreset::SMALL_ROOM,
            bus_gains: [1.0; AudioBus::COUNT],
            master_gain: 1.0,
            headphone_spatialization,
            output_latency_ms,
            muted: false,
            config,
        }
    }

    /// Sets linear gain for a routing bus (`0.0..=2.0`) and mirrors it across route rebuilds.
    pub fn set_bus_gain(&mut self, bus: AudioBus, gain: f32) {
        if gain.is_finite() {
            let clamped = gain.clamp(0.0, 2.0);
            self.bus_gains[bus as usize] = clamped;
            let _ = self.send_command(AudioCommand::SetBusGain { bus, gain: clamped });
        }
    }

    /// Sets linear master gain (`0.0..=2.0`) and mirrors it across route rebuilds.
    pub fn set_master_gain(&mut self, gain: f32) {
        if gain.is_finite() {
            let clamped = gain.clamp(0.0, 2.0);
            self.master_gain = clamped;
            let _ = self.send_command(AudioCommand::SetMasterGain(clamped));
        }
    }

    /// Toggles headphone binaural spatialization and mirrors it across route rebuilds.
    pub fn set_headphone_spatialization(&mut self, enabled: bool) {
        self.headphone_spatialization = enabled;
        self.config.mixer.headphone_spatialization = enabled;
        let _ = self.send_command(AudioCommand::SetHeadphoneSpatialization(enabled));
    }

    /// Borrows the underlying [`AudioMixer`] when running in offline mode.
    pub fn offline_mixer(&self) -> Option<&AudioMixer> {
        match &self.transport {
            MixerTransport::Offline(m) => Some(m),
            MixerTransport::Realtime { .. } => None,
        }
    }

    /// Mutably borrows the underlying [`AudioMixer`] when running in offline mode.
    pub fn offline_mixer_mut(&mut self) -> Option<&mut AudioMixer> {
        match &mut self.transport {
            MixerTransport::Offline(m) => Some(m),
            MixerTransport::Realtime { .. } => None,
        }
    }

    /// Updates reported output latency in milliseconds (propagated into [`AudioStatusSnapshot`]).
    pub fn set_output_latency_ms(&mut self, latency_ms: f32) {
        if latency_ms.is_finite() {
            self.output_latency_ms = latency_ms.max(0.0);
            if let MixerTransport::Offline(m) = &mut self.transport {
                m.set_output_latency_ms(latency_ms);
            }
        }
    }

    /// Reported output latency in milliseconds.
    #[inline]
    pub const fn output_latency_ms(&self) -> f32 {
        self.output_latency_ms
    }

    /// Current active speech token count tracked by the engine (should return to `0` once lines end).
    pub fn active_speech_token_count(&self) -> usize {
        self.active_speech_tokens.len()
    }

    fn send_command(&mut self, cmd: AudioCommand) -> bool {
        match &mut self.transport {
            MixerTransport::Offline(m) => {
                m.apply_command(cmd);
                true
            }
            MixerTransport::Realtime { handle, .. } => {
                if handle.commands.try_push(cmd).is_ok() {
                    true
                } else {
                    self.dropped_commands = self.dropped_commands.saturating_add(1);
                    false
                }
            }
        }
    }

    /// Drains retired clips/streams and completed speech-ducking tokens on the game thread.
    pub fn poll_gc_and_completions(&mut self) {
        match &mut self.transport {
            MixerTransport::Offline(m) => {
                self.active_speech_tokens
                    .retain(|_, rec| m.has_duck_token(rec.token));
            }
            MixerTransport::Realtime { handle, .. } => {
                let _ = handle.collect_retired();
                let mut released_tokens = Vec::new();
                while let Some(tok) = handle.completed_duck_tokens.try_pop() {
                    released_tokens.push(tok);
                }
                if !released_tokens.is_empty() {
                    self.active_speech_tokens
                        .retain(|_, rec| !released_tokens.contains(&rec.token));
                }
            }
        }
    }

    /// Attaches a [`StreamingAudioSource`] into the mixer's pre-allocated stream pool.
    pub fn attach_stream(
        &mut self,
        cue_key: CueKey,
        source: &mut StreamingAudioSource,
        bus: AudioBus,
        gain: f32,
        reverb_send: f32,
    ) -> bool {
        let bytes = source.buffer_bytes();
        let sr = source.sample_rate();
        let ch = source.channels();
        let Some(consumer) = source.take_consumer() else {
            return false;
        };
        let sent = self.send_command(AudioCommand::AttachStream {
            cue_key,
            consumer,
            sample_rate: sr,
            channels: ch,
            bus,
            gain,
            reverb_send,
            playback_gen: self.playback_gen,
            source_actor: None,
            grant_revision: GrantRevision(0),
            is_secret: false,
            duck_token: None,
        });
        if sent {
            self.attached_stream_bytes.insert(cue_key, bytes);
            if let MixerTransport::Realtime {
                cached_stream_bytes,
                ..
            } = &mut self.transport
            {
                *cached_stream_bytes = self.attached_stream_bytes.values().sum();
            }
        }
        sent
    }

    /// Updates local listener camera transform and room.
    pub fn set_listener(&mut self, transform: ListenerTransform, room: RoomId) {
        self.listener_transform = transform;
        self.listener_room = room;
        let _ = self.send_command(AudioCommand::SetListener(transform));
    }

    /// Sets local audio mute state (never changes AI hearing or captions).
    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        let _ = self.send_command(AudioCommand::SetMasterMuted(muted));
    }

    /// Current local mute flag.
    #[inline]
    pub const fn is_muted(&self) -> bool {
        self.muted
    }

    /// Convenience passthrough emitting footstep & landing occurrences from a physics report.
    pub fn process_motion(
        &mut self,
        report: &MotionStepReport,
        source_team: Option<TeamId>,
        room: RoomId,
        coarse_region: Option<RegionId>,
    ) -> Vec<WorldSoundEvent> {
        self.steps
            .process_motion(report, source_team, room, coarse_region)
    }

    /// Headless AI hearing query — completely independent of mute, volume, voice caps, or device.
    #[allow(clippy::too_many_arguments)]
    pub fn evaluate_ai_hearing(
        &mut self,
        event: &WorldSoundEvent,
        agent_seat: SeatId,
        agent_team: Option<TeamId>,
        agent_pos: Vec3,
        agent_room: RoomId,
        disclosure: &dyn DisclosureOracle,
        occluder: &dyn AcousticOccluder,
    ) -> Option<HearingStimulus> {
        self.propagation.evaluate_hearing(
            event, agent_seat, agent_team, agent_pos, agent_room, disclosure, occluder,
        )
    }

    fn is_source_revoked(
        &self,
        actor: Option<EntityId>,
        actor_gen: u32,
        grant_revision: GrantRevision,
    ) -> bool {
        let Some(a) = actor else {
            return false;
        };
        self.revoked_sources
            .get(&a)
            .is_some_and(|rec| rec.matches(actor_gen, grant_revision))
    }

    fn select_clip_for_event(
        &mut self,
        event: &WorldSoundEvent,
        spec: &SoundPlaySpec,
    ) -> Option<AudioClip> {
        match event.kind {
            SoundOccurrenceKind::Footstep { surface, .. }
            | SoundOccurrenceKind::Landing { surface, .. } => {
                self.banks.select_sfx(spec.bank, Some(surface))
            }
            SoundOccurrenceKind::Melee {
                bank,
                swish_bank,
                surface,
                confirmed_hit,
            } => {
                if confirmed_hit {
                    self.banks.select_sfx(bank, surface)
                } else {
                    // Miss plays distinct swish bank only; never falls back to hit bank.
                    swish_bank
                        .or(spec.miss_bank)
                        .and_then(|b| self.banks.select_sfx_exact(b, None))
                }
            }
            SoundOccurrenceKind::WeaponShot { bank, .. }
            | SoundOccurrenceKind::WeaponReload { bank, .. }
            | SoundOccurrenceKind::ThrowableOrAbility { bank, .. }
            | SoundOccurrenceKind::Ambience { bank } => self.banks.select_sfx(bank, None),
            SoundOccurrenceKind::Speech { bank, .. } => self.banks.select_speech(bank, self.locale),
        }
    }

    fn layer_params(
        layer: SoundLayerKind,
        spec: &SoundPlaySpec,
        base_clip: &AudioClip,
        banks: &mut SoundBankRegistry,
    ) -> (AudioClip, f32, f32, f32) {
        if let Some(&layer_bank) = spec.layer_banks.get(&layer)
            && let Some(c) = banks.select_sfx(layer_bank, None)
        {
            return (c, spec.gain, 1.0, spec.reverb_send);
        }
        match layer {
            SoundLayerKind::Primary => (base_clip.clone(), spec.gain, 1.0, spec.reverb_send),
            SoundLayerKind::Mechanical => (
                base_clip.clone(),
                spec.gain * 0.25,
                1.05,
                spec.reverb_send * 0.5,
            ),
            SoundLayerKind::DistantReport => (
                base_clip.clone(),
                spec.gain * 0.35,
                0.92,
                spec.reverb_send * 0.85,
            ),
            SoundLayerKind::RoomTail => (
                base_clip.clone(),
                spec.gain * 0.15,
                0.98,
                spec.reverb_send.max(0.65),
            ),
        }
    }

    /// Submits a simulation sound event to local presentation.
    ///
    /// Disclosure and revocation are checked before spatial reachability. Exact captions
    /// require a reachable acoustic path within the authored range. Eligible captions
    /// remain available while muted, awaiting a gesture, or missing a clip.
    ///
    /// Clip selection and the autoplay gate run before ledger registration so the
    /// same cue can retry when an asset becomes available. Exact playback applies
    /// the path's attenuation and low-pass cutoff to each scheduled layer.
    pub fn submit_event(
        &mut self,
        event: &WorldSoundEvent,
        spec: SoundPlaySpec,
        disclosure: &dyn DisclosureOracle,
        occluder: &dyn AcousticOccluder,
    ) -> bool {
        // Resolve the listener's permitted precision.
        let decision = disclosure.authorize(
            event.source_team,
            event.source_owner_seat,
            event.audience,
            event.world_position,
            event.coarse_region,
            self.listener_seat,
            self.listener_team,
        );
        if matches!(decision.level, DisclosureLevel::Hidden) {
            return false;
        }

        // Reject revoked sources and stale grant revisions.
        if self.is_source_revoked(
            event.source_actor,
            event.source_gen,
            decision.grant_revision,
        ) {
            return false;
        }

        // Resolve spatial reachability before publishing any directional caption.
        let (auth_pos, cutoff_hz, direct_gain_mult, is_exact, caption_in_range) =
            match decision.level {
                DisclosureLevel::Exact { position } => {
                    if !position.is_finite() {
                        return false;
                    }
                    let portal = self.propagation.portals.shortest_loss_path(
                        event.room,
                        position,
                        self.listener_room,
                        self.listener_transform.position,
                    );
                    if portal.unreachable {
                        return false;
                    }
                    let direct_loss = trace_path_occlusion_db(
                        occluder,
                        event.room,
                        position,
                        self.listener_room,
                        self.listener_transform.position,
                        &portal,
                    );
                    let total_loss_db = (portal.portal_loss_db + direct_loss).max(0.0);
                    let gain_mult = 10.0_f32.powf(-total_loss_db / 20.0).clamp(0.0, 1.0);
                    let norm = (total_loss_db / 30.0).clamp(0.0, 1.0);
                    let cutoff = 18_000.0 * (650.0_f32 / 18_000.0).powf(norm);
                    let caption_in_range =
                        event.max_range_m.is_finite() && portal.path_distance_m < event.max_range_m;
                    (
                        AuthorizedPosition::Exact(position),
                        cutoff,
                        gain_mult,
                        true,
                        caption_in_range,
                    )
                }
                DisclosureLevel::CoarseRegion { region } => (
                    AuthorizedPosition::CoarseRegion(region),
                    18_000.0,
                    1.0,
                    false,
                    true,
                ),
                DisclosureLevel::ListenerLocal => {
                    (AuthorizedPosition::ListenerLocal, 18_000.0, 1.0, true, true)
                }
                DisclosureLevel::Hidden => return false,
            };

        // Device availability and missing clips do not affect authorized captions.
        if caption_in_range && let Some(sub_key) = event.subtitle_key {
            let dir = match decision.level {
                DisclosureLevel::Exact { position } => {
                    let local = self
                        .listener_transform
                        .world_to_listener_audio(position - self.listener_transform.position);
                    CaptionDirection::HorizontalAngleRad(local.x.atan2(local.z))
                }
                DisclosureLevel::CoarseRegion { region } => CaptionDirection::RegionOnly(region),
                DisclosureLevel::ListenerLocal | DisclosureLevel::Hidden => CaptionDirection::None,
            };
            let category = match event.kind {
                SoundOccurrenceKind::Speech { .. } => CaptionCategory::Dialogue,
                SoundOccurrenceKind::ThrowableOrAbility {
                    is_hazard: true, ..
                } => CaptionCategory::Hazard,
                _ => CaptionCategory::Sfx,
            };
            let _ = self.captions.push(
                CaptionCue {
                    event_id: event.event_id,
                    cue_key: event.cue_key,
                    subtitle_key: sub_key,
                    text: self.captions.resolve_text(sub_key, self.locale),
                    speaker: event.source_actor,
                    category,
                    is_prediction: event.is_predicted,
                    locale: self.locale,
                    priority: event.priority,
                    direction: dir,
                    expires_at_tick: event.tick.saturating_add(spec.caption_duration_ticks),
                    source_gen: event.source_gen,
                    grant_revision: decision.grant_revision,
                },
                decision.level,
            );
        }

        // Reject past events outside tolerance and compute the timeline start sample.
        let sample_cursor = self.current_sample_cursor();
        let start_sample = if event.tick < self.clock.anchor_tick {
            if self.clock.anchor_tick - event.tick > MAX_LATE_EVENT_TICKS {
                return false;
            }
            Some(sample_cursor)
        } else {
            self.clock.sample_for_tick(event.tick, 0.0)
        };
        let Some(start_sample) = start_sample else {
            return false;
        };

        let is_loop = matches!(
            event.kind,
            SoundOccurrenceKind::Ambience { .. }
                | SoundOccurrenceKind::ThrowableOrAbility { looping: true, .. }
        );
        let is_speech = matches!(event.kind, SoundOccurrenceKind::Speech { .. });

        // Keep missing clips eligible for retry.
        let Some(primary_clip) = self.select_clip_for_event(event, &spec) else {
            return false;
        };

        let is_secret = spec.is_secret || !matches!(event.audience, AudiencePolicy::Public);

        // Preserve loops across the browser autoplay gate.
        if self.awaiting_user_gesture {
            if is_loop {
                self.active_loops.insert(
                    event.cue_key,
                    ActiveLoopSnapshot {
                        req: VoicePlayRequest {
                            cue_key: event.cue_key,
                            clip: primary_clip,
                            bus: spec.bus,
                            class: spec.class,
                            position: auth_pos,
                            gain: spec.gain,
                            direct_gain_mult,
                            pitch: 1.0,
                            ref_radius_m: event.reference_radius_m,
                            max_range_m: event.max_range_m,
                            occlusion_cutoff_hz: cutoff_hz,
                            reverb_send: spec.reverb_send,
                            looping: true,
                            start_delay_frames: 0,
                            start_sample: None,
                            start_clip_frame: 0.0,
                            playback_gen: self.playback_gen,
                            source_actor: event.source_actor.map(|a| (a, event.source_gen)),
                            grant_revision: decision.grant_revision,
                            is_secret,
                            duck_token: None,
                            is_predicted: event.is_predicted,
                        },
                    },
                );
            } else if is_speech {
                self.discarded_stale_speech = self.discarded_stale_speech.saturating_add(1);
            } else {
                self.discarded_unlocked_oneshots =
                    self.discarded_unlocked_oneshots.saturating_add(1);
            }
            return false;
        }

        // Register only after the cue has passed admission.
        if !self
            .ledger
            .register_with_precision(event.cue_key, event.is_predicted, is_exact)
        {
            return false;
        }

        let duck_token = if is_speech {
            let tok = self.next_duck_token;
            self.next_duck_token = self.next_duck_token.wrapping_add(1).max(1);
            self.active_speech_tokens.insert(
                event.cue_key,
                SpeechTokenRecord {
                    token: tok,
                    actor: event.source_actor.map(|a| (a, event.source_gen)),
                },
            );
            Some(tok)
        } else {
            None
        };

        let layers_to_emit: Vec<SoundLayerKind> = if event.layers.is_empty() {
            vec![SoundLayerKind::Primary]
        } else {
            let mut dedup = Vec::with_capacity(event.layers.len());
            for &l in &event.layers {
                if !dedup.contains(&l) {
                    dedup.push(l);
                }
            }
            dedup
        };

        let mut any_sent = false;
        for (i, layer) in layers_to_emit.into_iter().enumerate() {
            let (clip, gain, pitch, reverb_send) =
                Self::layer_params(layer, &spec, &primary_clip, &mut self.banks);
            let layer_key = if i == 0 && layer == SoundLayerKind::Primary {
                event.cue_key
            } else {
                CueKey {
                    layer: layer as u16,
                    ..event.cue_key
                }
            };
            let req = VoicePlayRequest {
                cue_key: layer_key,
                clip,
                bus: spec.bus,
                class: spec.class,
                position: auth_pos,
                gain,
                direct_gain_mult,
                pitch,
                ref_radius_m: event.reference_radius_m,
                max_range_m: event.max_range_m,
                occlusion_cutoff_hz: cutoff_hz,
                reverb_send,
                looping: is_loop,
                start_delay_frames: 0,
                start_sample: Some(start_sample),
                start_clip_frame: 0.0,
                playback_gen: self.playback_gen,
                source_actor: event.source_actor.map(|a| (a, event.source_gen)),
                grant_revision: decision.grant_revision,
                is_secret,
                duck_token: if i == 0 { duck_token } else { None },
                is_predicted: event.is_predicted,
            };
            if is_loop && i == 0 {
                self.active_loops
                    .insert(layer_key, ActiveLoopSnapshot { req: req.clone() });
            }
            if self.send_command(AudioCommand::Play(req)) {
                any_sent = true;
            }
        }
        any_sent
    }

    /// Rejects a predicted cue and all of its secondary layers cleanly.
    pub fn reject_prediction(&mut self, cue_key: CueKey) {
        self.ledger.finish_prediction(cue_key);
        self.captions.remove_cue(cue_key);
        let mut tokens_to_release = Vec::new();
        self.active_speech_tokens.retain(|&k, rec| {
            let matched = crate::mixer::same_cue_group(k, cue_key);
            if matched {
                tokens_to_release.push(rec.token);
            }
            !matched
        });
        for tok in tokens_to_release {
            let _ = self.send_command(AudioCommand::ReleaseDuckToken(tok));
        }
        self.active_loops
            .retain(|&k, _| !crate::mixer::same_cue_group(k, cue_key));
        let _ = self.send_command(AudioCommand::RejectPrediction(cue_key));
    }

    /// Cancels a skipped dialogue line and all of its secondary layers cleanly.
    pub fn skip_dialogue_line(&mut self, cue_key: CueKey) {
        self.captions.remove_cue(cue_key);
        let mut tokens_to_release = Vec::new();
        self.active_speech_tokens.retain(|&k, rec| {
            let matched = crate::mixer::same_cue_group(k, cue_key);
            if matched {
                tokens_to_release.push(rec.token);
            }
            !matched
        });
        for tok in tokens_to_release {
            let _ = self.send_command(AudioCommand::ReleaseDuckToken(tok));
        }
        self.active_loops
            .retain(|&k, _| !crate::mixer::same_cue_group(k, cue_key));
        let _ = self.send_command(AudioCommand::StopCue {
            cue_key,
            fade_ms: 10.0,
        });
    }

    /// Immediately revokes audio, captions, speech tokens, loops, and reverb tails for `(actor, <= actor_gen)`.
    pub fn revoke_source(&mut self, actor: EntityId, actor_gen: u32) {
        self.revoke_source_with_revision(actor, actor_gen, GrantRevision(0));
    }

    /// Revokes `(actor, <= actor_gen)` on full revocation (`GrantRevision(0)`), or revokes only
    /// stale revisions `< min_allowed_revision` at `actor_gen` (allowing same-gen re-reveal!).
    pub fn revoke_source_with_revision(
        &mut self,
        actor: EntityId,
        actor_gen: u32,
        min_allowed_revision: GrantRevision,
    ) {
        let rule = RevocationRecord::new(actor_gen, min_allowed_revision);
        self.revoked_sources
            .entry(actor)
            .and_modify(|e| e.update(actor_gen, min_allowed_revision))
            .or_insert(rule);

        self.captions
            .revoke_source_with_revision(actor, actor_gen, min_allowed_revision);

        let mut tokens_to_release = Vec::new();
        self.active_speech_tokens.retain(|_, rec| {
            let revoked = matches!(rec.actor, Some((a, g)) if a == actor && (g < actor_gen || (g == actor_gen && rule.full_gen_revoked)));
            if revoked {
                tokens_to_release.push(rec.token);
            }
            !revoked
        });
        self.active_loops.retain(|_, snap| {
            !matches!(snap.req.source_actor, Some((a, g)) if a == actor && rule.matches(g, snap.req.grant_revision))
        });
        for tok in tokens_to_release {
            let _ = self.send_command(AudioCommand::ReleaseDuckToken(tok));
        }
        let _ = self.send_command(AudioCommand::RevokeSourceWithRevision {
            actor,
            actor_gen,
            min_allowed_revision,
        });
    }

    /// Marks browser autoplay blocked pending a user gesture.
    pub fn mark_autoplay_blocked(&mut self) {
        self.awaiting_user_gesture = true;
    }

    /// Unlocks audio after a browser user gesture: discards stale speech tokens, rebuilds clock,
    /// and restarts active ambience/ability loops cleanly.
    pub fn unlock_after_gesture(&mut self, current_tick: u64) {
        self.awaiting_user_gesture = false;
        let sample_cursor = self.current_sample_cursor();
        self.clock = SampleClockAnchor::new(
            self.config.mixer.sample_rate,
            self.clock.tick_hz,
            current_tick,
            sample_cursor,
        );
        // Discard any stale speech tokens queued prior to unlock.
        let stale_tokens: Vec<u64> = self
            .active_speech_tokens
            .values()
            .map(|r| r.token)
            .collect();
        self.discarded_stale_speech = self
            .discarded_stale_speech
            .saturating_add(stale_tokens.len() as u64);
        self.active_speech_tokens.clear();
        for tok in stale_tokens {
            let _ = self.send_command(AudioCommand::ReleaseDuckToken(tok));
        }
        let loops: Vec<VoicePlayRequest> =
            self.active_loops.values().map(|s| s.req.clone()).collect();
        for mut req in loops {
            req.playback_gen = self.playback_gen;
            req.start_sample = None;
            req.start_delay_frames = 0;
            let _ = self.send_command(AudioCommand::Play(req));
        }
    }

    /// Rebuilds timing and offline mixer DSP cleanly for an audio route or sample-rate change.
    ///
    /// For real-time SPSC engines, call [`Self::rebuild_realtime_callback`] afterwards to install
    /// the fresh callback at `new_sample_rate` on the new OS output stream.
    pub fn handle_route_change(&mut self, new_sample_rate: u32, current_tick: u64) {
        let sr = new_sample_rate.max(4_000);
        self.config.mixer.sample_rate = sr;
        self.config.mixer.headphone_spatialization = self.headphone_spatialization;
        let sample_cursor = self.current_sample_cursor();
        self.clock = SampleClockAnchor::new(sr, self.clock.tick_hz, current_tick, sample_cursor);

        if let MixerTransport::Offline(old_mixer) = &mut self.transport {
            let mut rebuilt = AudioMixer::new(self.config.mixer);
            rebuilt.inherit_state_from(old_mixer);
            rebuilt.apply_command(AudioCommand::SetReverbPreset(self.current_reverb));
            self.output_latency_ms = rebuilt.output_latency_ms();
            **old_mixer = rebuilt;
            self.replay_active_loops();
        }
    }

    /// Recreates the real-time SPSC bridge and callback at `new_sample_rate` (used after a device
    /// route change replaces the OS audio stream), mirroring listener, mute, master/bus gains,
    /// spatialization toggle, reverb preset, and active loops.
    pub fn rebuild_realtime_callback(
        &mut self,
        new_sample_rate: u32,
        cmd_cap: usize,
        current_tick: u64,
    ) -> Option<AudioRenderCallback> {
        let sr = new_sample_rate.max(4_000);
        self.config.mixer.sample_rate = sr;
        self.config.mixer.headphone_spatialization = self.headphone_spatialization;
        let (handle, callback) = RealTimePullBridge::create(self.config.mixer, cmd_cap)?;
        let sample_cursor = self.current_sample_cursor();
        self.clock = SampleClockAnchor::new(sr, self.clock.tick_hz, current_tick, sample_cursor);
        self.output_latency_ms = callback.output_latency_ms();
        self.transport = MixerTransport::Realtime {
            handle,
            cached_stream_bytes: self.attached_stream_bytes.values().sum(),
            cached_sample_cursor: sample_cursor,
        };
        let _ = self.send_command(AudioCommand::SetListener(self.listener_transform));
        let _ = self.send_command(AudioCommand::SetMasterMuted(self.muted));
        let _ = self.send_command(AudioCommand::SetMasterGain(self.master_gain));
        let bus_gains = self.bus_gains;
        for (i, &gain) in bus_gains.iter().enumerate() {
            let bus = match i {
                0 => AudioBus::World,
                1 => AudioBus::Local,
                2 => AudioBus::Speech,
                3 => AudioBus::Communication,
                4 => AudioBus::Ambience,
                5 => AudioBus::Music,
                _ => AudioBus::Ui,
            };
            let _ = self.send_command(AudioCommand::SetBusGain { bus, gain });
        }
        let _ = self.send_command(AudioCommand::SetHeadphoneSpatialization(
            self.headphone_spatialization,
        ));
        let _ = self.send_command(AudioCommand::SetReverbPreset(self.current_reverb));
        self.replay_active_loops();
        Some(callback)
    }

    fn replay_active_loops(&mut self) {
        let loops: Vec<VoicePlayRequest> =
            self.active_loops.values().map(|s| s.req.clone()).collect();
        for mut req in loops {
            req.playback_gen = self.playback_gen;
            req.start_sample = None;
            req.start_delay_frames = 0;
            let _ = self.send_command(AudioCommand::Play(req));
        }
    }

    /// Convenience handler routing [`PlatformLifecycleEvent`] into recovery hooks.
    pub fn handle_lifecycle_event(&mut self, event: PlatformLifecycleEvent, current_tick: u64) {
        match event {
            PlatformLifecycleEvent::Suspend | PlatformLifecycleEvent::AudioOutputLost => {
                self.mark_autoplay_blocked();
            }
            PlatformLifecycleEvent::UserGestureUnlocked
            | PlatformLifecycleEvent::AudioOutputRestored
            | PlatformLifecycleEvent::Resume => {
                self.unlock_after_gesture(current_tick);
            }
            _ => {}
        }
    }

    /// Restores to a fresh playback generation: clears ledger, captions, speech tokens, loops,
    /// stride state, revocations, and flushes reverb/limiter tails.
    pub fn restore_checkpoint(&mut self, current_tick: u64) {
        self.playback_gen = self.playback_gen.wrapping_add(1).max(1);
        self.ledger.clear();
        self.captions.clear();
        self.active_speech_tokens.clear();
        self.active_loops.clear();
        self.revoked_sources.clear();
        self.attached_stream_bytes.clear();
        self.steps.clear();
        let sample_cursor = self.current_sample_cursor();
        self.clock = SampleClockAnchor::new(
            self.config.mixer.sample_rate,
            self.clock.tick_hz,
            current_tick,
            sample_cursor,
        );
        let _ = self.send_command(AudioCommand::ResetGeneration {
            playback_gen: self.playback_gen,
            flush_reverb: true,
        });
    }

    /// Switches the active room reverb preset smoothly.
    pub fn set_room_reverb(&mut self, preset: ReverbPreset) {
        self.current_reverb = preset;
        let _ = self.send_command(AudioCommand::SetReverbPreset(preset));
    }

    /// Advances caption expiry and renders one interleaved stereo block in offline mode.
    ///
    /// In real-time mode, audio rendering runs on [`AudioRenderCallback`]; this method only expires
    /// captions and polls GC/completion rings.
    pub fn render_block(&mut self, current_tick: u64, out_stereo: &mut [f32]) {
        self.captions.expire(current_tick);
        match &mut self.transport {
            MixerTransport::Offline(m) => {
                m.render_block(out_stereo);
            }
            MixerTransport::Realtime {
                cached_sample_cursor,
                ..
            } => {
                out_stereo.fill(0.0);
                *cached_sample_cursor =
                    cached_sample_cursor.saturating_add((out_stereo.len() / 2) as u64);
                self.poll_gc_and_completions();
            }
        }
    }

    /// Syncs cached sample cursor when running in real-time mode (optional telemetry helper).
    pub fn sync_realtime_cursor(&mut self, callback: &AudioRenderCallback) {
        if let MixerTransport::Realtime {
            cached_sample_cursor,
            cached_stream_bytes,
            ..
        } = &mut self.transport
        {
            *cached_sample_cursor = callback.sample_cursor();
            *cached_stream_bytes = callback.stream_buffer_bytes();
        }
    }

    fn current_sample_cursor(&self) -> u64 {
        match &self.transport {
            MixerTransport::Offline(m) => m.sample_cursor(),
            MixerTransport::Realtime {
                cached_sample_cursor,
                ..
            } => *cached_sample_cursor,
        }
    }

    /// Returns a diagnostic snapshot for tools, profilers, and HUD.
    pub fn status(&self) -> AudioStatusSnapshot {
        let bank_bytes = self.banks.total_decoded_bytes();
        match &self.transport {
            MixerTransport::Offline(m) => m.status(self.awaiting_user_gesture, bank_bytes),
            MixerTransport::Realtime {
                cached_stream_bytes,
                ..
            } => AudioStatusSnapshot {
                active_voices: 0,
                virtualized_voices: 0,
                dropped_voices: self.dropped_commands,
                underruns: 0,
                decoded_bank_bytes: bank_bytes,
                stream_buffer_bytes: *cached_stream_bytes,
                peak_linear: 0.0,
                output_latency_ms: self.output_latency_ms,
                awaiting_user_gesture: self.awaiting_user_gesture,
                sample_rate: self.config.mixer.sample_rate,
                playback_gen: self.playback_gen,
            },
        }
    }

    /// Advances the audio engine's sample-clock anchor forward to `tick` so late-event expiry
    /// (`MAX_LATE_EVENT_TICKS`) tracks normal simulation progression (`logic/03.3`).
    pub fn advance_tick(&mut self, tick: u64) {
        if tick > self.clock.anchor_tick {
            let delta = tick - self.clock.anchor_tick;
            self.clock.advance_ticks(delta);
        }
        self.captions.expire(tick);
    }

    /// Helper returning the default grant revision.
    pub const fn default_revision() -> GrantRevision {
        GrantRevision(0)
    }
}
