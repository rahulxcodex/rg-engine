//! Acceptance tests for `rg-audio` covering `docs/logic/03-audio.md`, doorway trace, secrecy, DSP, WAV, and SPSC rings.

use rg_audio::bank::BankKey;
use rg_audio::spsc::{command_ring, sample_ring};
use rg_audio::synth;
use rg_audio::{
    decode_wav, encode_wav_pcm16, resample_sinc, AudioBus, AudioClip, AudioCommand, AudioEngine,
    AudioEngineConfig, AudioMixer, AudioMixerConfig, BankError, BinauralPanner, BiquadLowPass,
    DiffuseReverb, EqualPowerPanner, HearingConfig, ListenerTransform, PeakLimiter, PortalGraph,
    RealTimePullBridge, ReverbPreset, SampleClockAnchor, ShuffleBag, SoundOccurrenceKind,
    SoundPlaySpec, SoundPropagationEngine, StepAccumulator, StepAccumulatorConfig,
    StreamingAudioSource, VoiceClass, VoicePlayRequest, WorldSoundEvent,
};
use rg_contracts::{
    ActionInstanceId, ActorId, AllowAllDisclosure, AudiencePolicy, AuthorizedPosition,
    CaptionDirection, CueKey, EventId, Gait, GrantRevision, GroundSegment, LocaleId,
    MotionStepReport, NoOcclusion, PortalAcousticState, PortalId, RegionId, RoomId, SeatId,
    SoundBankId, Stance, SubtitleKey, SurfaceMaterialId, SystemId, TeamDisclosureRule, TeamId,
    Tick, Vec3,
};

const STONE: SurfaceMaterialId = SurfaceMaterialId(1);
const METAL: SurfaceMaterialId = SurfaceMaterialId(2);
const STEP_BANK: SoundBankId = SoundBankId(10);
const GUN_BANK: SoundBankId = SoundBankId(20);
const HAZARD_BANK: SoundBankId = SoundBankId(30);
const SPEECH_BANK: SoundBankId = SoundBankId(40);
const AMBIENCE_BANK: SoundBankId = SoundBankId(50);

#[test]
fn stride_boundary_matches_exact_stone_to_metal_spec_example() {
    // docs/logic/03-audio.md §03.1:
    // "With 0.90 of a 1 m step accumulated, the next 6 cm on stone and 7 cm on metal
    //  cross 4 cm into metal. Emit one metal step and retain 0.03."
    let mut acc = StepAccumulator::new(StepAccumulatorConfig::default());
    let actor = ActorId(1);
    acc.set_phase_fraction(actor, 1, 0.90);

    let report = MotionStepReport {
        actor,
        actor_gen: 1,
        tick: Tick(10),
        segments: vec![
            GroundSegment::grounded(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.06, 0.0, 0.0), STONE),
            GroundSegment::grounded(Vec3::new(0.06, 0.0, 0.0), Vec3::new(0.13, 0.0, 0.0), METAL),
        ],
        support_material: Some(METAL),
        grounded_before: true,
        grounded_after: true,
        landing_impact_speed: 0.0,
        stance: Stance::Standing,
        gait: Gait::Walk,
        teleported_or_respawned: false,
    };

    let events = acc.process_motion(&report, None, RoomId(1), None);
    assert_eq!(events.len(), 1);
    match events[0].kind {
        SoundOccurrenceKind::Footstep { surface, .. } => assert_eq!(surface, METAL),
        other => panic!("expected metal footstep, got {other:?}"),
    }
    assert!((events[0].world_position.x - 0.10).abs() < 1e-4);
    assert!((acc.phase_fraction(actor) - 0.03).abs() < 1e-5);
}

#[test]
fn worked_doorway_trace_lift_exclusion_and_landing() {
    // docs/logic/00-world.md §00.5:
    // Tick 200: 0.98 accumulated, 2 cm open travel -> 1 step, 0.00 remainder.
    // Tick 201: blocked 0 cm -> 0 steps.
    let mut acc = StepAccumulator::new(StepAccumulatorConfig::default());
    let actor = ActorId(7);
    acc.set_phase_fraction(actor, 1, 0.98);

    let t200 = MotionStepReport {
        actor,
        actor_gen: 1,
        tick: Tick(200),
        segments: vec![GroundSegment::grounded(
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, -0.02),
            STONE,
        )],
        support_material: Some(STONE),
        grounded_before: true,
        grounded_after: true,
        landing_impact_speed: 0.0,
        stance: Stance::Standing,
        gait: Gait::Walk,
        teleported_or_respawned: false,
    };
    let ev200 = acc.process_motion(&t200, None, RoomId(1), None);
    assert_eq!(ev200.len(), 1);
    assert!(acc.phase_fraction(actor) < 1e-5);

    // Tick 201 blocked + 2 m passive lift carry -> ZERO steps!
    let t201 = MotionStepReport {
        actor,
        actor_gen: 1,
        tick: Tick(201),
        segments: vec![GroundSegment::support_carry(
            Vec3::ZERO,
            Vec3::new(0.0, 2.0, 0.0),
            METAL,
        )],
        support_material: Some(METAL),
        grounded_before: true,
        grounded_after: true,
        landing_impact_speed: 0.0,
        stance: Stance::Standing,
        gait: Gait::Walk,
        teleported_or_respawned: false,
    };
    assert!(acc.process_motion(&t201, None, RoomId(1), None).is_empty());

    // Landing emits separate Landing event.
    let land = MotionStepReport {
        actor,
        actor_gen: 1,
        tick: Tick(202),
        segments: Vec::new(),
        support_material: Some(METAL),
        grounded_before: false,
        grounded_after: true,
        landing_impact_speed: 5.5,
        stance: Stance::Standing,
        gait: Gait::Walk,
        teleported_or_respawned: false,
    };
    let land_ev = acc.process_motion(&land, None, RoomId(1), None);
    assert_eq!(land_ev.len(), 1);
    assert!(matches!(
        land_ev[0].kind,
        SoundOccurrenceKind::Landing { surface, .. } if surface == METAL
    ));
}

#[test]
fn portal_dijkstra_attenuation_matches_exact_70db_door_spec() {
    // docs/logic/03-audio.md §03.2:
    // "With a source at 70 dB at 1 m, 10 m of free travel leaves 50 dB before masking.
    //  A door costing 15 dB brings it below a 40 dB threshold."
    assert!((SoundPropagationEngine::free_field_level_db(70.0, 1.0, 10.0) - 50.0).abs() < 1e-4);

    let mut portals = PortalGraph::new(32);
    portals.upsert_portal(PortalAcousticState {
        portal: PortalId(1),
        room_a: RoomId(1),
        room_b: RoomId(2),
        position: Vec3::new(5.0, 0.0, 0.0),
        open_fraction: 0.0, // closed!
        closed_loss_db: 15.0,
        open_loss_db: 0.0,
        portal_revision: 1,
    });

    let mut prop = SoundPropagationEngine::new(
        portals,
        HearingConfig {
            ambient_masking_db: 0.0,
            agent_threshold_db: 40.0,
            ..Default::default()
        },
    );

    let event = WorldSoundEvent {
        event_id: EventId {
            epoch: 0,
            tick: Tick(1),
            system: SystemId::Audio,
            order: 0,
        },
        cue_key: CueKey::default(),
        source_actor: Some(ActorId(1)),
        source_gen: 1,
        source_team: Some(TeamId(1)),
        source_owner_seat: None,
        audience: AudiencePolicy::Public,
        world_position: Vec3::ZERO,
        room: RoomId(1),
        coarse_region: Some(RegionId(9)),
        loudness_db_at_ref: 70.0,
        reference_radius_m: 1.0,
        max_range_m: 25.0,
        kind: SoundOccurrenceKind::Footstep {
            foot: rg_audio::Foot::Left,
            surface: METAL,
            gait: Gait::Walk,
            stance: Stance::Standing,
        },
        subtitle_key: None,
        is_predicted: false,
        layers: vec![],
        tick: Tick(1),
        priority: 45,
    };

    // Closed door: 50 - 15 = 35 dB < 40 dB => NOT heard.
    let heard_closed = prop.evaluate_hearing(
        &event,
        SeatId(2),
        Some(TeamId(2)),
        Vec3::new(10.0, 0.0, 0.0),
        RoomId(2),
        &AllowAllDisclosure::default(),
        &NoOcclusion,
    );
    assert!(heard_closed.is_none());

    // Open door: invalidates cache automatically, 50 - 0 = 50 dB >= 40 dB => HEARD!
    prop.portals.set_portal_open_fraction(PortalId(1), 1.0);
    let heard_open = prop.evaluate_hearing(
        &event,
        SeatId(2),
        Some(TeamId(2)),
        Vec3::new(10.0, 0.0, 0.0),
        RoomId(2),
        &AllowAllDisclosure::default(),
        &NoOcclusion,
    );
    let stim = heard_open.expect("guard should hear open door");
    assert_eq!(stim.margin_db_quantized, 10);
    assert!(!stim.region_only);
}

#[test]
fn watchdog_secrecy_blocks_hidden_audio_captions_and_exact_hearing_and_muted_parity() {
    let cfg = AudioEngineConfig {
        listener_seat: SeatId(2),
        listener_team: Some(TeamId(2)),
        ..Default::default()
    };
    let mut engine = AudioEngine::new(cfg);
    engine.banks.register_bag(
        BankKey {
            bank: SPEECH_BANK,
            surface: None,
            locale: Some(LocaleId::EN),
        },
        vec![synth::sine_clip(440.0, 0.1, 48_000, 0.5)],
        123,
    );
    engine
        .captions
        .register_text(SubtitleKey(77), LocaleId::EN, "Robot ping");

    let puppy_event = WorldSoundEvent {
        event_id: EventId {
            epoch: 0,
            tick: Tick(10),
            system: SystemId::Audio,
            order: 0,
        },
        cue_key: CueKey {
            action: ActionInstanceId {
                world_epoch: 0,
                actor_gen: 1,
                initiating_seq: 1,
                action_ordinal: 1,
            },
            stage: 0,
            occurrence: 1,
            layer: 0,
        },
        source_actor: Some(ActorId(99)),
        source_gen: 1,
        source_team: Some(TeamId(1)),
        source_owner_seat: None,
        audience: AudiencePolicy::Public,
        world_position: Vec3::new(8.0, 0.0, 0.0),
        room: RoomId(0),
        coarse_region: None,
        loudness_db_at_ref: 80.0,
        reference_radius_m: 1.0,
        max_range_m: 40.0,
        kind: SoundOccurrenceKind::Speech {
            bank: SPEECH_BANK,
            subtitle: SubtitleKey(77),
        },
        subtitle_key: Some(SubtitleKey(77)),
        is_predicted: false,
        layers: vec![],
        tick: Tick(10),
        priority: 80,
    };

    let spec = SoundPlaySpec {
        bank: SPEECH_BANK,
        bus: AudioBus::Speech,
        class: VoiceClass::Speech,
        gain: 1.0,
        reverb_send: 0.0,
        caption_duration_ticks: 60,
    };

    // Before reveal: completely hidden!
    let hidden_rule = TeamDisclosureRule {
        owner_team: TeamId(1),
        exact_revealed_to_enemies: false,
        hint_region: None,
        revision: GrantRevision(1),
    };
    assert!(!engine.submit_event(&puppy_event, spec, &hidden_rule, &NoOcclusion));
    assert!(engine.captions.active().is_empty());
    assert!(engine
        .evaluate_ai_hearing(
            &puppy_event,
            SeatId(2),
            Some(TeamId(2)),
            Vec3::ZERO,
            RoomId(0),
            &hidden_rule,
            &NoOcclusion
        )
        .is_none());

    // Coarse region hint: NO exact position, NO angle!
    let coarse_rule = TeamDisclosureRule {
        owner_team: TeamId(1),
        exact_revealed_to_enemies: false,
        hint_region: Some(RegionId(5)),
        revision: GrantRevision(2),
    };
    let stim_coarse = engine
        .evaluate_ai_hearing(
            &puppy_event,
            SeatId(2),
            Some(TeamId(2)),
            Vec3::ZERO,
            RoomId(0),
            &coarse_rule,
            &NoOcclusion,
        )
        .unwrap();
    assert!(stim_coarse.region_only);
    assert!(stim_coarse.approx_position.is_none());
    assert!(engine.submit_event(&puppy_event, spec, &coarse_rule, &NoOcclusion));
    assert_eq!(
        engine.captions.active()[0].direction,
        CaptionDirection::RegionOnly(RegionId(5))
    );

    // Revocation cuts voice and caption immediately!
    engine.revoke_source(ActorId(99), 1);
    assert!(engine.captions.active().is_empty());
    assert_eq!(engine.mixer.active_voice_count(), 0);

    // Muted parity: muting local output leaves AI hearing identical and captions active!
    engine.set_muted(true);
    let exact_rule = AllowAllDisclosure {
        revision: GrantRevision(3),
    };
    let mut puppy2 = puppy_event.clone();
    puppy2.cue_key.occurrence = 2;
    let stim_muted = engine.evaluate_ai_hearing(
        &puppy2,
        SeatId(2),
        Some(TeamId(2)),
        Vec3::ZERO,
        RoomId(0),
        &exact_rule,
        &NoOcclusion,
    );
    engine.set_muted(false);
    let stim_unmuted = engine.evaluate_ai_hearing(
        &puppy2,
        SeatId(2),
        Some(TeamId(2)),
        Vec3::ZERO,
        RoomId(0),
        &exact_rule,
        &NoOcclusion,
    );
    assert_eq!(stim_muted, stim_unmuted);

    engine.set_muted(true);
    engine.submit_event(&puppy2, spec, &exact_rule, &NoOcclusion);
    assert_eq!(engine.captions.active().len(), 1);
}

#[test]
fn predicted_shot_plays_once_on_confirmation_and_rejection_fades() {
    let mut engine = AudioEngine::new(AudioEngineConfig::default());
    engine.banks.register_bag(
        BankKey {
            bank: GUN_BANK,
            surface: None,
            locale: None,
        },
        vec![synth::dry_gunshot_transient(48_000)],
        7,
    );
    let action = ActionInstanceId {
        world_epoch: 0,
        actor_gen: 1,
        initiating_seq: 42,
        action_ordinal: 1,
    };
    let pred = engine
        .steps
        .emit_weapon_shot(Tick(5), action, 0, ActorId(1), 1, None, Vec3::ZERO, RoomId(0), GUN_BANK, 110.0, 80.0, true);
    let mut conf = pred.clone();
    conf.is_predicted = false;

    let spec = SoundPlaySpec {
        bank: GUN_BANK,
        bus: AudioBus::Local,
        class: VoiceClass::LocalAction,
        gain: 0.9,
        reverb_send: 0.1,
        caption_duration_ticks: 30,
    };
    let oracle = AllowAllDisclosure::default();
    assert!(engine.submit_event(&pred, spec, &oracle, &NoOcclusion));
    assert!(!engine.submit_event(&conf, spec, &oracle, &NoOcclusion));
    assert!(!engine.submit_event(&conf, spec, &oracle, &NoOcclusion));
    assert_eq!(engine.mixer.active_voice_count(), 1);
}

#[test]
fn hazard_reserved_slots_survive_busy_mix_and_virtual_loops_keep_clock() {
    let mut mixer = AudioMixer::new(AudioMixerConfig {
        sample_rate: 48_000,
        max_voices: 6,
        reserved_hazard_voices: 2,
        reserved_speech_voices: 1,
        ..Default::default()
    });
    let loop_clip = synth::looping_tone(220.0, 4800, 48_000, 0.2);
    let burst_clip = synth::sine_clip(300.0, 0.5, 48_000, 0.2);
    let hazard_clip = synth::fuse_warning_beep(48_000);

    let loop_key = CueKey {
        occurrence: 100,
        ..Default::default()
    };
    mixer.apply_command(AudioCommand::Play(Box::new(VoicePlayRequest {
        cue_key: loop_key,
        clip: loop_clip,
        bus: AudioBus::Ambience,
        class: VoiceClass::Ambience,
        position: AuthorizedPosition::ListenerLocal,
        gain: 0.5,
        pitch: 1.0,
        ref_radius_m: 1.0,
        max_range_m: 50.0,
        occlusion_cutoff_hz: 18_000.0,
        reverb_send: 0.0,
        looping: true,
        start_delay_frames: 0,
        start_clip_frame: 0.0,
        playback_gen: 1,
        source_actor: None,
        grant_revision: GrantRevision(0),
        duck_token: None,
        is_predicted: false,
    })));

    // Fill remaining capacity with WorldSfx bursts.
    for i in 0..8u32 {
        mixer.apply_command(AudioCommand::Play(Box::new(VoicePlayRequest {
            cue_key: CueKey {
                occurrence: 200 + i,
                ..Default::default()
            },
            clip: burst_clip.clone(),
            bus: AudioBus::World,
            class: VoiceClass::WorldSfx,
            position: AuthorizedPosition::Exact(Vec3::new(15.0, 0.0, 0.0)),
            gain: 0.4,
            pitch: 1.0,
            ref_radius_m: 1.0,
            max_range_m: 40.0,
            occlusion_cutoff_hz: 18_000.0,
            reverb_send: 0.0,
            looping: false,
            start_delay_frames: 0,
            start_clip_frame: 0.0,
            playback_gen: 1,
            source_actor: None,
            grant_revision: GrantRevision(0),
            duck_token: None,
            is_predicted: false,
        })));
    }
    // Loop should be virtualized (not dropped!)
    assert_eq!(mixer.virtualized_loop_count(), 1);

    // Critical fuse warning MUST preempt and survive!
    let haz_key = CueKey {
        occurrence: 999,
        layer: HAZARD_BANK.0 as u16,
        ..Default::default()
    };
    mixer.apply_command(AudioCommand::Play(Box::new(VoicePlayRequest {
        cue_key: haz_key,
        clip: hazard_clip,
        bus: AudioBus::World,
        class: VoiceClass::Hazard,
        position: AuthorizedPosition::Exact(Vec3::new(2.0, 0.0, 0.0)),
        gain: 1.0,
        pitch: 1.0,
        ref_radius_m: 1.0,
        max_range_m: 40.0,
        occlusion_cutoff_hz: 18_000.0,
        reverb_send: 0.0,
        looping: false,
        start_delay_frames: 0,
        start_clip_frame: 0.0,
        playback_gen: 1,
        source_actor: None,
        grant_revision: GrantRevision(0),
        duck_token: None,
        is_predicted: false,
    })));
    assert!(mixer.is_cue_playing(haz_key));

    let mut out = vec![0.0_f32; 480 * 2];
    mixer.render_block(&mut out);
    // Virtualized loop playhead advanced silently by 480 frames!
    let vh = mixer.virtual_loop_playhead(loop_key).unwrap();
    assert!((vh - 480.0).abs() < 1.0, "expected ~480, got {vh}");
}

#[test]
fn ducking_skip_dialogue_sample_anchor_and_checkpoint_restore() {
    let anchor = SampleClockAnchor::new(48_000, 60, 0, 0);
    assert_eq!(anchor.frames_per_tick(), 800.0);
    assert_eq!(anchor.sample_for_tick(1, 0.0), 800);
    assert_eq!(anchor.sample_for_tick(2, 0.5), 2000);

    let mut engine = AudioEngine::new(AudioEngineConfig::default());
    engine.banks.register_bag(
        BankKey {
            bank: SPEECH_BANK,
            surface: None,
            locale: Some(LocaleId::EN),
        },
        vec![synth::sine_clip(300.0, 2.0, 48_000, 0.5)],
        1,
    );
    let speech_ev = WorldSoundEvent {
        event_id: EventId {
            epoch: 0,
            tick: Tick(0),
            system: SystemId::Audio,
            order: 0,
        },
        cue_key: CueKey {
            occurrence: 55,
            ..Default::default()
        },
        source_actor: Some(ActorId(3)),
        source_gen: 1,
        source_team: None,
        source_owner_seat: None,
        audience: AudiencePolicy::Public,
        world_position: Vec3::ZERO,
        room: RoomId(0),
        coarse_region: None,
        loudness_db_at_ref: 70.0,
        reference_radius_m: 1.0,
        max_range_m: 30.0,
        kind: SoundOccurrenceKind::Speech {
            bank: SPEECH_BANK,
            subtitle: SubtitleKey(1),
        },
        subtitle_key: Some(SubtitleKey(1)),
        is_predicted: false,
        layers: vec![],
        tick: Tick(0),
        priority: 80,
    };
    engine.submit_event(
        &speech_ev,
        SoundPlaySpec {
            bank: SPEECH_BANK,
            bus: AudioBus::Speech,
            class: VoiceClass::Speech,
            gain: 1.0,
            reverb_send: 0.0,
            caption_duration_ticks: 120,
        },
        &AllowAllDisclosure::default(),
        &NoOcclusion,
    );

    let mut buf = vec![0.0_f32; 8000 * 2];
    engine.render_block(Tick(1), &mut buf);
    assert!(engine.mixer.current_duck_gain() < 0.7);

    // Skip dialogue releases ducking token and removes caption immediately!
    engine.skip_dialogue_line(speech_ev.cue_key);
    assert!(engine.captions.active().is_empty());
    engine.render_block(Tick(2), &mut buf);
    assert!(engine.mixer.current_duck_gain() > 0.7);

    // Browser autoplay blocks one-shots until gesture unlock.
    engine.mark_autoplay_blocked();
    let mut one_shot = speech_ev.clone();
    one_shot.kind = SoundOccurrenceKind::Footstep {
        foot: rg_audio::Foot::Left,
        surface: STONE,
        gait: Gait::Walk,
        stance: Stance::Standing,
    };
    one_shot.cue_key.occurrence = 77;
    assert!(!engine.submit_event(
        &one_shot,
        SoundPlaySpec {
            bank: STEP_BANK,
            bus: AudioBus::World,
            class: VoiceClass::WorldSfx,
            gain: 1.0,
            reverb_send: 0.0,
            caption_duration_ticks: 30,
        },
        &AllowAllDisclosure::default(),
        &NoOcclusion
    ));
    assert_eq!(engine.discarded_unlocked_oneshots, 1);
    engine.unlock_after_gesture(Tick(3));
    assert!(!engine.awaiting_user_gesture);

    // Checkpoint restore bumps playback gen and clears captions/voices.
    let old_gen = engine.playback_gen;
    engine.restore_checkpoint(Tick(4));
    assert!(engine.playback_gen > old_gen);
    assert_eq!(engine.mixer.active_voice_count(), 0);
}

#[test]
fn wav_roundtrip_smpl_loop_resampler_and_shuffle_bag_no_repeats() {
    let orig = synth::looping_tone(440.0, 4410, 44_100, 0.75);
    let wav = encode_wav_pcm16(&orig);
    let decoded = decode_wav(&wav).unwrap();
    assert_eq!(decoded.sample_rate, 44_100);
    assert_eq!(decoded.frame_count, 4410);
    assert_eq!(decoded.loop_range, Some((0, 4410)));
    assert!((decoded.peak_linear - 0.75).abs() < 0.01);

    // Reject corrupt header & non-finite sample.
    assert_eq!(decode_wav(&[0u8; 44]).unwrap_err(), BankError::InvalidHeader);
    assert_eq!(
        AudioClip::from_interleaved(vec![f32::NAN], 48_000, 1, None).unwrap_err(),
        BankError::NonFiniteSample
    );

    // Windowed-sinc resample 44.1 kHz -> 48 kHz.
    let resampled = resample_sinc(&decoded, 48_000).unwrap();
    assert_eq!(resampled.sample_rate, 48_000);
    assert!((resampled.frame_count as i64 - 4800).abs() <= 2);

    // Shuffle bag never repeats same variation back-to-back across 100 draws.
    let clips = vec![
        synth::sine_clip(200.0, 0.05, 48_000, 0.1),
        synth::sine_clip(300.0, 0.05, 48_000, 0.2),
        synth::sine_clip(400.0, 0.05, 48_000, 0.3),
        synth::sine_clip(500.0, 0.05, 48_000, 0.4),
    ];
    let mut bag = ShuffleBag::new(clips, 0xCAFE_BABE);
    let mut prev_peak = -1.0_f32;
    for _ in 0..100 {
        let peak = bag.next_clip().unwrap().peak_linear;
        assert!((peak - prev_peak).abs() > 0.05, "consecutive repeat detected!");
        prev_peak = peak;
    }
}

#[test]
fn dsp_panner_filter_reverb_limiter_and_streaming_work() {
    // Equal-power invariant: L^2 + R^2 == 1.0 across full pan range.
    for i in -10..=10 {
        let pan = i as f32 / 10.0;
        let (l, r) = EqualPowerPanner::gains(pan);
        assert!((l * l + r * r - 1.0).abs() < 1e-5);
    }

    // Biquad LPF attenuates 8 kHz far more than 200 Hz when cutoff is 600 Hz.
    let mut lpf_lo = BiquadLowPass::new(48_000, 600.0);
    let mut lpf_hi = BiquadLowPass::new(48_000, 600.0);
    let mut max_lo = 0.0_f32;
    let mut max_hi = 0.0_f32;
    for n in 0..1000 {
        let t = n as f32 / 48_000.0;
        let lo = lpf_lo.process((core::f32::consts::TAU * 200.0 * t).sin());
        let hi = lpf_hi.process((core::f32::consts::TAU * 8_000.0 * t).sin());
        if n > 200 {
            max_lo = max_lo.max(lo.abs());
            max_hi = max_hi.max(hi.abs());
        }
    }
    assert!(max_lo > 0.8 && max_hi < 0.05);

    // Binaural panner shifts energy to right ear for right-side sound.
    let mut bin = BinauralPanner::new(48_000);
    let (mut e_l, mut e_r) = (0.0_f32, 0.0_f32);
    for n in 0..512 {
        let x = (core::f32::consts::TAU * 1000.0 * (n as f32 / 48_000.0)).sin();
        let (l, r) = bin.process(x, 0.9, 0.2);
        e_l += l * l;
        e_r += r * r;
    }
    assert!(e_r > e_l * 4.0);

    // Diffuse reverb remains bounded and finite.
    let mut rev = DiffuseReverb::new(48_000, ReverbPreset::HALL);
    for n in 0..20_000 {
        let inp = if n == 0 { 1.0 } else { 0.0 };
        let (l, r) = rev.process_mono(inp);
        assert!(l.is_finite() && r.is_finite() && l.abs() < 4.0 && r.abs() < 4.0);
    }

    // Peak limiter clamps extreme sum to ceiling.
    let mut lim = PeakLimiter::new(48_000, 0.944, 50.0);
    let (ol, or) = lim.process_stereo(5.0, -3.0);
    assert!(ol.abs() <= 0.945 && or.abs() <= 0.945);

    // Streaming audio source + RealTimePullBridge (both interleaved CPAL and planar AudioWorklet paths).
    let clip = synth::looping_tone(330.0, 2048, 48_000, 0.3);
    let mut stream = StreamingAudioSource::new(clip.clone(), 1024, true);
    assert_eq!(stream.pump(512), 512);
    let mut tmp = vec![0.0_f32; 512];
    assert_eq!(stream.consumer.pop_slice(&mut tmp), 512);

    let (mut tx, mut cb) = RealTimePullBridge::create(AudioMixerConfig::default(), 32);
    tx.try_push(AudioCommand::SetListener(ListenerTransform::default()))
        .unwrap();
    tx.try_push(AudioCommand::Play(Box::new(VoicePlayRequest {
        cue_key: CueKey {
            occurrence: 1,
            layer: AMBIENCE_BANK.0 as u16,
            ..Default::default()
        },
        clip,
        bus: AudioBus::Ambience,
        class: VoiceClass::Ambience,
        position: AuthorizedPosition::ListenerLocal,
        gain: 0.5,
        pitch: 1.0,
        ref_radius_m: 1.0,
        max_range_m: 50.0,
        occlusion_cutoff_hz: 18_000.0,
        reverb_send: 0.1,
        looping: false,
        start_delay_frames: 0,
        start_clip_frame: 0.0,
        playback_gen: 1,
        source_actor: None,
        grant_revision: GrantRevision(0),
        duck_token: None,
        is_predicted: false,
    })))
    .unwrap();

    let mut interleaved = vec![0.0_f32; 256 * 2];
    cb.render_interleaved_f32(&mut interleaved);
    assert!(interleaved.iter().any(|&s| s.abs() > 0.01));

    let mut left = vec![0.0_f32; 128];
    let mut right = vec![0.0_f32; 128];
    cb.render_planar_f32(&mut left, &mut right);
    assert!(left.iter().any(|&s| s.abs() > 0.01));
    assert!(right.iter().any(|&s| s.abs() > 0.01));
}

#[test]
fn spsc_rings_preserve_order_under_multithreaded_stress() {
    let (mut sp, mut sc) = sample_ring(256);
    let t_prod = std::thread::spawn(move || {
        let mut sent = 0usize;
        while sent < 40_000 {
            let chunk: Vec<f32> = (sent..sent + 64).map(|i| i as f32).collect();
            let n = sp.push_slice(&chunk);
            sent += n;
            if n == 0 {
                std::thread::yield_now();
            }
        }
    });
    let mut received = 0usize;
    let mut buf = [0.0_f32; 50];
    while received < 40_000 {
        let n = sc.pop_slice(&mut buf);
        for &val in &buf[..n] {
            assert_eq!(val, received as f32);
            received += 1;
        }
        if n == 0 {
            std::thread::yield_now();
        }
    }
    t_prod.join().unwrap();

    let (mut cp, mut cc) = command_ring::<u64>(64);
    let c_prod = std::thread::spawn(move || {
        let mut i = 0u64;
        while i < 10_000 {
            if cp.try_push(i).is_ok() {
                i += 1;
            } else {
                std::thread::yield_now();
            }
        }
    });
    let mut got = 0u64;
    while got < 10_000 {
        if let Some(v) = cc.try_pop() {
            assert_eq!(v, got);
            got += 1;
        } else {
            std::thread::yield_now();
        }
    }
    c_prod.join().unwrap();
}

#[test]
fn portal_budget_exhaustion_and_prediction_rejection_fade() {
    let mut g = PortalGraph::new(1);
    g.upsert_portal(PortalAcousticState {
        portal: PortalId(1),
        room_a: RoomId(1),
        room_b: RoomId(2),
        position: Vec3::ZERO,
        open_fraction: 1.0,
        closed_loss_db: 15.0,
        open_loss_db: 0.0,
        portal_revision: 1,
    });
    g.upsert_portal(PortalAcousticState {
        portal: PortalId(2),
        room_a: RoomId(2),
        room_b: RoomId(3),
        position: Vec3::new(2.0, 0.0, 0.0),
        open_fraction: 1.0,
        closed_loss_db: 15.0,
        open_loss_db: 0.0,
        portal_revision: 1,
    });
    let res = g.shortest_loss_path(RoomId(1), Vec3::ZERO, RoomId(3), Vec3::new(4.0, 0.0, 0.0));
    assert!(res.budget_exhausted);
    assert!((res.portal_loss_db - g.conservative_blocked_loss_db).abs() < 1e-4);

    // Rejecting a predicted looping voice fades it out cleanly.
    let mut mixer = AudioMixer::new(AudioMixerConfig::default());
    let key = CueKey {
        occurrence: 777,
        ..Default::default()
    };
    mixer.apply_command(AudioCommand::Play(Box::new(VoicePlayRequest {
        cue_key: key,
        clip: synth::looping_tone(440.0, 4800, 48_000, 0.5),
        bus: AudioBus::Local,
        class: VoiceClass::LocalAction,
        position: AuthorizedPosition::ListenerLocal,
        gain: 1.0,
        pitch: 1.0,
        ref_radius_m: 1.0,
        max_range_m: 20.0,
        occlusion_cutoff_hz: 18_000.0,
        reverb_send: 0.0,
        looping: true,
        start_delay_frames: 0,
        start_clip_frame: 0.0,
        playback_gen: 1,
        source_actor: None,
        grant_revision: GrantRevision(0),
        duck_token: None,
        is_predicted: true,
    })));
    assert!(mixer.is_cue_playing(key));
    mixer.apply_command(AudioCommand::RejectPrediction(key));
    let mut buf = vec![0.0_f32; 12_000 * 2]; // 250 ms (> 20 ms fade tau)
    mixer.render_block(&mut buf);
    assert!(!mixer.is_cue_playing(key));
}

