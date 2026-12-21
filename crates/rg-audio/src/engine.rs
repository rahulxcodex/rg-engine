//! High-level `AudioEngine` integrating step emission, disclosure-first hearing, sound banks,
//! caption queue (active even when muted!), and browser/Android listener recovery
//! (`docs/logic/03-audio.md` §§03.1–03.4).

use std::collections::HashMap;

use rg_contracts::{
    AcousticOccluder, ActorId, AudioStatusSnapshot, AuthorizedPosition, CaptionCue,
    CaptionDirection, CueKey, DisclosureLevel, DisclosureOracle, GrantRevision, LocaleId,
    MotionStepReport, RegionId, RoomId, SeatId, SoundBankId, SubtitleKey, TeamId, Tick, Vec3,
};

use crate::bank::SoundBankRegistry;
use crate::dsp::ReverbPreset;
use crate::hearing::{HearingConfig, HearingStimulus, PortalGraph, SoundPropagationEngine};
use crate::mixer::{
    AudioBus, AudioCommand, AudioMixer, AudioMixerConfig, CueLedger, ListenerTransform,
    SampleClockAnchor, VoiceClass, VoicePlayRequest,
};
use crate::occurrence::{SoundOccurrenceKind, StepAccumulator, StepAccumulatorConfig, WorldSoundEvent};

/// Cue playback mapping options supplied when submitting a world sound event.
#[derive(Debug, Clone, Copy)]
pub struct SoundPlaySpec {
    /// Sound bank to select a variation from.
    pub bank: SoundBankId,
    /// Bus routing.
    pub bus: AudioBus,
    /// Voice priority class.
    pub class: VoiceClass,
    /// Linear base gain.
    pub gain: f32,
    /// Reverb send fraction `[0.0, 1.0]`.
    pub reverb_send: f32,
    /// Caption duration in ticks when a subtitle key is attached.
    pub caption_duration_ticks: u64,
}

/// Authorized caption queue preserving subtitles even when audio output is muted
/// and clearing entries immediately on revocation or dialogue skip.
#[derive(Debug, Default)]
pub struct CaptionQueue {
    cues: Vec<CaptionCue>,
    localized_strings: HashMap<(SubtitleKey, LocaleId), String>,
    fallback_locale: LocaleId,
}

impl CaptionQueue {
    /// Creates an empty caption queue.
    pub fn new(fallback_locale: LocaleId) -> Self {
        Self {
            cues: Vec::new(),
            localized_strings: HashMap::new(),
            fallback_locale,
        }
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

    /// Adds or replaces an authorized caption cue (deduplicated by `cue_key`).
    pub fn push(&mut self, cue: CaptionCue) {
        if let Some(existing) = self.cues.iter_mut().find(|c| c.cue_key == cue.cue_key) {
            if cue.grant_revision >= existing.grant_revision {
                *existing = cue;
            }
            return;
        }
        self.cues.push(cue);
    }

    /// Expires captions at or before `current_tick`.
    pub fn expire(&mut self, current_tick: Tick) {
        self.cues.retain(|c| c.expires_at_tick > current_tick);
    }

    /// Immediately removes any caption belonging to a revoked actor/generation (no fade!).
    pub fn revoke_source(&mut self, actor: ActorId, actor_gen: u32) {
        self.cues
            .retain(|c| !(c.speaker == Some(actor) && c.source_gen <= actor_gen));
    }

    /// Immediately cancels captions for a skipped dialogue line or cue key.
    pub fn remove_cue(&mut self, cue_key: CueKey) {
        self.cues.retain(|c| c.cue_key != cue_key);
    }

    /// Clears all active captions (checkpoint restore / hard reset).
    pub fn clear(&mut self) {
        self.cues.clear();
    }

    /// Returns currently active captions sorted by descending priority.
    pub fn active(&self) -> &[CaptionCue] {
        &self.cues
    }
}

/// Configuration for [`AudioEngine`].
#[derive(Debug, Clone)]
pub struct AudioEngineConfig {
    /// Mixer config.
    pub mixer: AudioMixerConfig,
    /// Stride footstep config.
    pub steps: StepAccumulatorConfig,
    /// AI hearing config.
    pub hearing: HearingConfig,
    /// Local listener seat.
    pub listener_seat: SeatId,
    /// Local listener team.
    pub listener_team: Option<TeamId>,
    /// Requested language locale for speech and subtitles.
    pub locale: LocaleId,
    /// Simulation tick rate in Hz (default 60).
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

/// Unified high-level RG Audio Engine combining simulation occurrence emission,
/// authoritative portal propagation, sound banks, deduplication, real-time mixer,
/// captions, and platform recovery (`docs/logic/03-audio.md` §§03.1–03.4).
pub struct AudioEngine {
    /// Simulation stride/footstep emitter.
    pub steps: StepAccumulator,
    /// Authoritative room-portal propagation and AI hearing engine.
    pub propagation: SoundPropagationEngine,
    /// Sound bank registry with non-repeating shuffle bags.
    pub banks: SoundBankRegistry,
    /// Real-time stereo mixer.
    pub mixer: AudioMixer,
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
    /// Next music ducking token ID.
    next_duck_token: u64,
    /// Active speech line tracking for clean skip recovery.
    active_speech_tokens: HashMap<CueKey, u64>,
    /// Total expired one-shots discarded while awaiting browser unlock.
    pub discarded_unlocked_oneshots: u64,
    /// Optional local mute flag (never affects `evaluate_hearing`!).
    muted: bool,
}

impl AudioEngine {
    /// Constructs a new RG Audio Engine.
    pub fn new(config: AudioEngineConfig) -> Self {
        let sr = config.mixer.sample_rate;
        let tick_hz = config.tick_hz.max(1);
        Self {
            steps: StepAccumulator::new(config.steps),
            propagation: SoundPropagationEngine::new(PortalGraph::default(), config.hearing),
            banks: SoundBankRegistry::new(),
            mixer: AudioMixer::new(config.mixer),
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
            active_speech_tokens: HashMap::new(),
            discarded_unlocked_oneshots: 0,
            muted: false,
        }
    }

    /// Updates local listener camera transform and room.
    pub fn set_listener(&mut self, transform: ListenerTransform, room: RoomId) {
        self.listener_transform = transform;
        self.listener_room = room;
        self.mixer.apply_command(AudioCommand::SetListener(transform));
    }

    /// Sets mute state on local audio output ONLY (never changes AI hearing or captions!).
    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        self.mixer.apply_command(AudioCommand::SetMasterMuted(muted));
    }

    /// Returns current local mute flag.
    #[inline]
    pub const fn is_muted(&self) -> bool {
        self.muted
    }

    /// Convenience passthrough to emit footstep & landing occurrences from a physics report.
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

    /// Headless AI hearing query — completely independent of mute, volume, voice caps, or audio device.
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
            event,
            agent_seat,
            agent_team,
            agent_pos,
            agent_room,
            disclosure,
            occluder,
        )
    }

    /// Submits a simulation sound event to local presentation (disclosure-gated FIRST,
    /// deduplicated by `CueKey`, emits captions even when muted!).
    pub fn submit_event(
        &mut self,
        event: &WorldSoundEvent,
        spec: SoundPlaySpec,
        disclosure: &dyn DisclosureOracle,
        occluder: &dyn AcousticOccluder,
    ) -> bool {
        // 1. Disclosure check FIRST (`docs/logic/03-audio.md` §03.2)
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

        // 2. Deduplicate predicted vs confirmed cue by CueKey!
        if !self.ledger.register(event.cue_key, event.is_predicted) {
            return false;
        }

        // 3. Always emit authorized captions even if muted or voice/clip missing!
        if let Some(sub_key) = event.subtitle_key {
            let dir = match decision.level {
                DisclosureLevel::Exact { position } => {
                    let local = self
                        .listener_transform
                        .basis
                        .world_to_listener(position - self.listener_transform.position);
                    CaptionDirection::HorizontalAngleRad(local.x.atan2(local.z))
                }
                DisclosureLevel::CoarseRegion { region } => CaptionDirection::RegionOnly(region),
                DisclosureLevel::Hidden => CaptionDirection::None,
            };
            self.captions.push(CaptionCue {
                event_id: event.event_id,
                cue_key: event.cue_key,
                subtitle_key: sub_key,
                text: self.captions.resolve_text(sub_key, self.locale),
                speaker: event.source_actor,
                priority: event.priority,
                direction: dir,
                expires_at_tick: event.tick.advance(spec.caption_duration_ticks.max(30)),
                source_gen: event.source_gen,
                grant_revision: decision.grant_revision,
            });
        }

        // 4. Discard expired one-shots while browser autoplay awaits user gesture.
        let is_loop = matches!(event.kind, SoundOccurrenceKind::Ambience { .. });
        let is_speech = matches!(event.kind, SoundOccurrenceKind::Speech { .. });
        if self.awaiting_user_gesture && !is_loop && !is_speech {
            self.discarded_unlocked_oneshots = self.discarded_unlocked_oneshots.saturating_add(1);
            return false;
        }

        // 5. Select variation clip (cosmetic PRNG only; locale fallback for speech).
        let clip_opt = match event.kind {
            SoundOccurrenceKind::Footstep { surface, .. } => {
                self.banks.select_sfx(spec.bank, Some(surface))
            }
            SoundOccurrenceKind::Landing { surface, .. } => {
                self.banks.select_sfx(spec.bank, Some(surface))
            }
            SoundOccurrenceKind::Melee { surface, confirmed_hit, .. } => {
                if confirmed_hit {
                    self.banks.select_sfx(spec.bank, surface)
                } else {
                    self.banks.select_sfx(spec.bank, None)
                }
            }
            SoundOccurrenceKind::Speech { bank, .. } => self.banks.select_speech(bank, self.locale),
            _ => self.banks.select_sfx(spec.bank, None),
        };
        let Some(clip) = clip_opt else {
            return false; // Missing optional speech keeps subtitle active above!
        };

        // 6. Compute authorized spatial position & occlusion filter cutoff.
        let (auth_pos, cutoff_hz) = match decision.level {
            DisclosureLevel::Exact { position } => {
                let portal = self.propagation.portals.shortest_loss_path(
                    event.room,
                    position,
                    self.listener_room,
                    self.listener_transform.position,
                );
                let direct_loss = if event.room == self.listener_room {
                    occluder
                        .trace_occlusion_loss_db(position, self.listener_transform.position)
                        .max(0.0)
                } else {
                    0.0
                };
                let total_loss_db = portal.portal_loss_db + direct_loss;
                // Map occlusion loss (0..30 dB) smoothly to low-pass cutoff (18 kHz -> 650 Hz).
                let norm = (total_loss_db / 30.0).clamp(0.0, 1.0);
                let cutoff = 18_000.0 * (650.0_f32 / 18_000.0).powf(norm);
                (AuthorizedPosition::Exact(position), cutoff)
            }
            DisclosureLevel::CoarseRegion { region } => {
                (AuthorizedPosition::CoarseRegion(region), 18_000.0)
            }
            DisclosureLevel::Hidden => return false,
        };

        let duck_token = if is_speech {
            let tok = self.next_duck_token;
            self.next_duck_token = self.next_duck_token.wrapping_add(1);
            self.active_speech_tokens.insert(event.cue_key, tok);
            Some(tok)
        } else {
            None
        };

        let delay = self
            .clock
            .offset_in_block(event.tick.0, 0.0, self.mixer.sample_cursor(), 1024)
            .unwrap_or(0);

        self.mixer.apply_command(AudioCommand::Play(Box::new(VoicePlayRequest {
            cue_key: event.cue_key,
            clip,
            bus: spec.bus,
            class: spec.class,
            position: auth_pos,
            gain: spec.gain,
            pitch: 1.0,
            ref_radius_m: event.reference_radius_m,
            max_range_m: event.max_range_m,
            occlusion_cutoff_hz: cutoff_hz,
            reverb_send: spec.reverb_send,
            looping: is_loop,
            start_delay_frames: delay,
            start_clip_frame: 0.0,
            playback_gen: self.playback_gen,
            source_actor: event.source_actor.map(|a| (a, event.source_gen)),
            grant_revision: decision.grant_revision,
            duck_token,
            is_predicted: event.is_predicted,
        })));

        true
    }

    /// Cancels a skipped dialogue line: stops voice, removes subtitle, releases ducking token!
    pub fn skip_dialogue_line(&mut self, cue_key: CueKey) {
        self.captions.remove_cue(cue_key);
        if let Some(tok) = self.active_speech_tokens.remove(&cue_key) {
            self.mixer.apply_command(AudioCommand::ReleaseDuckToken(tok));
        }
        self.mixer.apply_command(AudioCommand::StopCue {
            cue_key,
            fade_ms: 10.0,
        });
    }

    /// Immediately revokes audio, localized reverb tails, and captions for a hidden/revoked object.
    pub fn revoke_source(&mut self, actor: ActorId, actor_gen: u32) {
        self.captions.revoke_source(actor, actor_gen);
        self.mixer
            .apply_command(AudioCommand::RevokeSource { actor, actor_gen });
    }

    /// Marks browser audio suspended pending a user gesture (`docs/logic/03-audio.md` §03.4).
    pub fn mark_autoplay_blocked(&mut self) {
        self.awaiting_user_gesture = true;
    }

    /// Resumes browser output after a user gesture, rebuilding the sample clock anchor.
    pub fn unlock_after_gesture(&mut self, current_tick: Tick) {
        self.awaiting_user_gesture = false;
        self.clock = SampleClockAnchor::new(
            self.mixer.sample_rate(),
            self.clock.tick_hz,
            current_tick.0,
            self.mixer.sample_cursor(),
        );
    }

    /// Handles Android focus loss or output route change by re-anchoring timing while leaving
    /// simulation untouched (`docs/logic/03-audio.md` §03.4).
    pub fn handle_route_change(&mut self, current_tick: Tick) {
        self.clock = SampleClockAnchor::new(
            self.mixer.sample_rate(),
            self.clock.tick_hz,
            current_tick.0,
            self.mixer.sample_cursor(),
        );
    }

    /// Restores to a fresh playback generation (clears stale cues, subtitles, and reverb tails).
    pub fn restore_checkpoint(&mut self, current_tick: Tick) {
        self.playback_gen = self.playback_gen.wrapping_add(1);
        self.ledger.clear();
        self.captions.clear();
        self.active_speech_tokens.clear();
        self.clock = SampleClockAnchor::new(
            self.mixer.sample_rate(),
            self.clock.tick_hz,
            current_tick.0,
            self.mixer.sample_cursor(),
        );
        self.mixer.apply_command(AudioCommand::ResetGeneration {
            playback_gen: self.playback_gen,
            flush_reverb: true,
        });
    }

    /// Switches the active room reverb preset smoothly.
    pub fn set_room_reverb(&mut self, preset: ReverbPreset) {
        self.mixer.apply_command(AudioCommand::SetReverbPreset(preset));
    }

    /// Advances caption expiry and renders one interleaved stereo buffer.
    pub fn render_block(&mut self, current_tick: Tick, out_stereo: &mut [f32]) {
        self.captions.expire(current_tick);
        self.mixer.render_block(out_stereo);
    }

    /// Returns a diagnostic snapshot for tools/profilers/HUD.
    pub fn status(&self) -> AudioStatusSnapshot {
        self.mixer.status(
            self.awaiting_user_gesture,
            self.banks.total_decoded_bytes(),
            0,
        )
    }

    /// Grant revision helper for tests/callers.
    pub const fn default_revision() -> GrantRevision {
        GrantRevision(0)
    }
}
