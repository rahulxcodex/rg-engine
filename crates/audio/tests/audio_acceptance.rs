//! Comprehensive acceptance tests for `rg-audio` covering real-time safety, SPSC `Drop`
//! tracking, Watchdog secrecy + reverb tail flush, portal routing, bass occlusion attenuation,
//! virtual loop resurrection, duck-token leak freedom, WAV security/codecs, anti-aliased sinc
//! downsampling, live streaming + seek flush, DSP `NaN` resilience, route changes, and layering.

use core::f32::consts::TAU;
use core::sync::atomic::{AtomicUsize, Ordering};
use std::collections::BTreeMap;
use std::sync::Arc;

use glam::Vec3;
use rg_audio::backend::{AudioOutputBackend, OfflineRenderBackend, RealTimePullBridge};
use rg_audio::bank::{
    AudioClip, BankError, BankKey, CosmeticRng, StreamingAudioSource, decode_wav, encode_wav_pcm16,
    resample_sinc,
};
use rg_audio::dsp::{
    BinauralPanner, BiquadLowPass, DiffuseReverb, EarlyReflections, EqualPowerPanner,
    OnePoleSmoother, PeakLimiter, ReverbPreset,
};
use rg_audio::engine::{AudioEngine, AudioEngineConfig, CaptionQueue, SoundPlaySpec};
use rg_audio::hearing::{HearingConfig, PortalGraph, SoundPropagationEngine};
use rg_audio::mixer::{
    AudioBus, AudioCommand, AudioMixer, AudioMixerConfig, AuthorizedPosition, CueLedger,
    ListenerTransform, SampleClockAnchor, VoiceClass, VoicePlayRequest,
};
use rg_audio::occurrence::{
    Gait, MotionSegment, MotionStepReport, SoundLayerKind, SoundOccurrenceKind, Stance,
    StepAccumulator, StepAccumulatorConfig, WorldSoundEvent, motion_step_from_ground_segments,
};
use rg_audio::spsc::{command_ring, sample_ring};
use rg_audio::synth;
use rg_core::{
    AcousticOccluder, ActionInstanceId, ActionOrigin, AllowAllDisclosure, AudiencePolicy,
    CaptionCategory, CaptionCue, CaptionDirection, CueKey, DisclosureLevel, EntityId, EventId,
    GrantRevision, LocaleId, NoOcclusion, OcclusionResult, PortalAcousticState, PortalId, RegionId,
    RoomId, SeatId, SoundBankId, SubtitleKey, SurfaceId, SystemId, TeamDisclosureRule, TeamId,
};

fn test_action(actor_serial: u64, actor_gen: u32, ordinal: u32) -> ActionInstanceId {
    ActionInstanceId {
        epoch: 1,
        actor: EntityId::new(1, actor_serial),
        actor_gen,
        origin: ActionOrigin::System { seq: 0 },
        ordinal,
    }
}

fn test_cue(actor_serial: u64, actor_gen: u32, occurrence: u32) -> CueKey {
    CueKey::for_action(
        test_action(actor_serial, actor_gen, 1),
        1,
        0,
        occurrence,
        0,
        0,
    )
}

fn test_event(
    tick: u64,
    actor_serial: u64,
    actor_gen: u32,
    pos: Vec3,
    room: RoomId,
    kind: SoundOccurrenceKind,
) -> WorldSoundEvent {
    let ev = EventId {
        epoch: 1,
        tick,
        system: SystemId::Audio,
        order: actor_serial as u32,
    };
    WorldSoundEvent {
        event_id: ev,
        cue_key: CueKey::for_action(
            test_action(actor_serial, actor_gen, 1),
            kind.kind_tag(),
            0,
            tick as u32,
            0,
            0,
        ),
        source_actor: Some(EntityId::new(1, actor_serial)),
        source_gen: actor_gen,
        source_team: Some(TeamId(1)),
        source_owner_seat: Some(SeatId(1)),
        audience: AudiencePolicy::Public,
        world_position: pos,
        room,
        coarse_region: Some(RegionId(7)),
        loudness_db_at_ref: 90.0,
        reference_radius_m: 1.0,
        max_range_m: 50.0,
        kind,
        subtitle_key: None,
        is_predicted: false,
        layers: vec![SoundLayerKind::Primary],
        tick,
        priority: 50,
    }
}

fn basic_req(cue_key: CueKey, clip: AudioClip, class: VoiceClass) -> VoicePlayRequest {
    VoicePlayRequest {
        cue_key,
        clip,
        bus: match class {
            VoiceClass::Ambience => AudioBus::Ambience,
            VoiceClass::Music => AudioBus::Music,
            VoiceClass::Speech => AudioBus::Speech,
            VoiceClass::Ui => AudioBus::Ui,
            _ => AudioBus::World,
        },
        class,
        position: AuthorizedPosition::ListenerLocal,
        gain: 0.5,
        direct_gain_mult: 1.0,
        pitch: 1.0,
        ref_radius_m: 1.0,
        max_range_m: 50.0,
        occlusion_cutoff_hz: 18_000.0,
        reverb_send: 0.0,
        looping: false,
        start_delay_frames: 0,
        start_sample: None,
        start_clip_frame: 0.0,
        playback_gen: 1,
        source_actor: None,
        grant_revision: GrantRevision(1),
        is_secret: false,
        duck_token: None,
        is_predicted: false,
    }
}

fn rms(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f64 = samples.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
    (sum / samples.len() as f64).sqrt() as f32
}

struct DropTracker {
    _id: usize,
    drops: Arc<AtomicUsize>,
}

impl Drop for DropTracker {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::Relaxed);
    }
}

struct SegmentOccluder {
    blocked_calls: std::cell::Cell<usize>,
    loss_db: f32,
}

impl AcousticOccluder for SegmentOccluder {
    fn trace_occlusion_loss_db(&self, _from: Vec3, _to: Vec3) -> OcclusionResult {
        self.blocked_calls.set(self.blocked_calls.get() + 1);
        OcclusionResult {
            loss_db: self.loss_db,
            budget_exhausted: false,
        }
    }
}

#[test]
fn spsc_non_copy_drop_tracking_overflow_bounds_and_flush_epoch() {
    assert!(sample_ring(usize::MAX).is_none());
    assert!(command_ring::<u64>(usize::MAX).is_none());

    let drops = Arc::new(AtomicUsize::new(0));
    let mut created = 0usize;
    {
        let (mut tx, mut rx) = command_ring::<DropTracker>(4).expect("ring");
        for round in 0..8 {
            for i in 0..3 {
                created += 1;
                assert!(
                    tx.try_push(DropTracker {
                        _id: round * 10 + i,
                        drops: Arc::clone(&drops),
                    })
                    .is_ok()
                );
            }
            if round < 7 {
                for _ in 0..3 {
                    let item = rx.try_pop().expect("item");
                    drop(item);
                }
            }
        }
        // Leave 3 items in the ring and drop both endpoints to verify Drop::drop cleans up.
    }
    assert_eq!(drops.load(Ordering::Relaxed), created);

    // SampleRing zero-length safety & race-free flush epoch.
    let (mut sp, mut sc) = sample_ring(8).expect("sample ring");
    assert_eq!(sp.push_slice(&[]), 0);
    assert_eq!(sc.pop_slice(&mut []), 0);
    assert_eq!(sp.push_slice(&[1.0, 2.0, 3.0, 4.0]), 4);
    sp.request_flush();
    assert_eq!(sp.push_slice(&[9.0, 10.0]), 2);
    assert_eq!(sc.available_len(), 2);
    let mut out = [0.0_f32; 4];
    let n = sc.pop_slice(&mut out);
    assert_eq!(n, 2);
    assert_eq!(&out[..2], &[9.0, 10.0]);
}

#[test]
fn step_accumulator_boundary_zero_length_landing_stance_and_cap() {
    let mut acc = StepAccumulator::new(StepAccumulatorConfig::default());
    let actor = EntityId::new(1, 7);
    let stone = SurfaceId(1);
    let metal = SurfaceId(2);

    // Stone -> metal crossing at phase 0.90: 0.06m stone + 0.07m metal => 1 metal step, phase 0.03.
    acc.set_phase_fraction(actor, 1, 0.90);
    let r = MotionStepReport {
        tick: 1,
        actor,
        actor_gen: 1,
        gait: Gait::Walk,
        stance: Stance::Standing,
        grounded_before: true,
        grounded_after: true,
        landing_impact_speed: 0.0,
        touchdown_point: None,
        landing_surface: None,
        teleported_or_respawned: false,
        segments: vec![
            MotionSegment {
                start: Vec3::ZERO,
                end: Vec3::new(0.06, 0.0, 0.0),
                length: 0.06,
                surface: stone,
                is_teleport: false,
                counts_toward_stride: true,
            },
            MotionSegment {
                start: Vec3::new(0.06, 0.0, 0.0),
                end: Vec3::new(0.13, 0.0, 0.0),
                length: 0.07,
                surface: metal,
                is_teleport: false,
                counts_toward_stride: true,
            },
        ],
    };
    let evs = acc.process_motion(&r, None, RoomId(0), None);
    assert_eq!(evs.len(), 1);
    assert!(matches!(
        evs[0].kind,
        SoundOccurrenceKind::Footstep { surface, .. } if surface == metal
    ));
    assert!((acc.phase_fraction(actor) - 0.03).abs() < 1e-4);

    // Exact boundary with zero-length arriving metal segment attributes to metal.
    acc.set_phase_fraction(actor, 1, 0.90);
    let exact_boundary = MotionStepReport {
        tick: 2,
        segments: vec![
            MotionSegment {
                start: Vec3::ZERO,
                end: Vec3::new(0.10, 0.0, 0.0),
                length: 0.10,
                surface: stone,
                is_teleport: false,
                counts_toward_stride: true,
            },
            MotionSegment {
                start: Vec3::new(0.10, 0.0, 0.0),
                end: Vec3::new(0.10, 0.0, 0.0),
                length: 0.0,
                surface: metal,
                is_teleport: false,
                counts_toward_stride: true,
            },
        ],
        ..r.clone()
    };
    let evs2 = acc.process_motion(&exact_boundary, None, RoomId(0), None);
    assert_eq!(evs2.len(), 1);
    assert!(matches!(
        evs2[0].kind,
        SoundOccurrenceKind::Footstep { surface, .. } if surface == metal
    ));

    // Walk + Crouching reduces max_range_m to 10.0m.
    acc.set_phase_fraction(actor, 1, 0.95);
    let crouch = MotionStepReport {
        tick: 3,
        gait: Gait::Walk,
        stance: Stance::Crouching,
        segments: vec![MotionSegment {
            start: Vec3::ZERO,
            end: Vec3::new(0.5, 0.0, 0.0),
            length: 0.5,
            surface: stone,
            is_teleport: false,
            counts_toward_stride: true,
        }],
        ..r.clone()
    };
    let evs3 = acc.process_motion(&crouch, None, RoomId(0), None);
    assert_eq!(evs3.len(), 1);
    assert_eq!(evs3[0].max_range_m, 10.0);

    // Landing uses explicit touchdown point (and skips when no point and no segments).
    let no_pt_landing = MotionStepReport {
        tick: 4,
        grounded_before: false,
        grounded_after: true,
        landing_impact_speed: 6.0,
        touchdown_point: None,
        landing_surface: Some(metal),
        segments: vec![],
        ..r.clone()
    };
    assert!(
        acc.process_motion(&no_pt_landing, None, RoomId(0), None)
            .is_empty()
    );

    let td = Vec3::new(3.0, 1.0, -4.0);
    let with_pt_landing = MotionStepReport {
        touchdown_point: Some(td),
        ..no_pt_landing
    };
    let land_evs = acc.process_motion(&with_pt_landing, None, RoomId(0), None);
    assert_eq!(land_evs.len(), 1);
    assert_eq!(land_evs[0].world_position, td);

    // Huge corrupt segment length capped at 16 crossings.
    let huge = MotionStepReport {
        tick: 5,
        segments: vec![MotionSegment {
            start: Vec3::ZERO,
            end: Vec3::new(10_000.0, 0.0, 0.0),
            length: 10_000.0,
            surface: stone,
            is_teleport: false,
            counts_toward_stride: true,
        }],
        ..r
    };
    assert_eq!(
        acc.process_motion(&huge, None, RoomId(0), None).len(),
        rg_audio::occurrence::MAX_CROSSINGS_PER_SEGMENT
    );

    // Adapter helper matches GroundSegment tuple layout.
    let adapted = motion_step_from_ground_segments(
        6,
        actor,
        1,
        Gait::Walk,
        Stance::Standing,
        false,
        true,
        Some(4.0),
        &[(Vec3::new(1.0, 0.0, 2.0), Vec3::new(2.0, 0.0, 2.0), metal)],
    );
    assert_eq!(adapted.touchdown_point, Some(Vec3::new(1.0, 0.0, 2.0)));
    assert_eq!(adapted.landing_surface, Some(metal));
}

#[test]
fn portal_dijkstra_non_collinear_cache_sealed_and_cross_room_occlusion() {
    let mut graph = PortalGraph::new(32);
    // Non-collinear L-shaped route:
    // Room 0 -> P1(0,0,10) -> Room 1 -> P2(10,0,10) -> Room 2 (inter-portal hop = 10.0m, NOT 1.0m!)
    graph.upsert_portal(PortalAcousticState {
        portal: PortalId(1),
        room_a: RoomId(0),
        room_b: RoomId(1),
        position: Vec3::new(0.0, 0.0, 10.0),
        open_fraction: 1.0,
        closed_loss_db: 30.0,
        open_loss_db: 1.0,
        portal_revision: 1,
    });
    graph.upsert_portal(PortalAcousticState {
        portal: PortalId(2),
        room_a: RoomId(1),
        room_b: RoomId(2),
        position: Vec3::new(10.0, 0.0, 10.0),
        open_fraction: 1.0,
        closed_loss_db: 30.0,
        open_loss_db: 2.0,
        portal_revision: 1,
    });

    let listener = Vec3::new(10.0, 0.0, 0.0);
    // Source A near P1: dist = 10 (to P1) + 10 (P1->P2) + 10 (P2->listener) = 30.0m
    let r_a = graph.shortest_loss_path(RoomId(0), Vec3::ZERO, RoomId(2), listener);
    assert!(!r_a.unreachable);
    assert!((r_a.portal_loss_db - 3.0).abs() < 1e-4);
    assert!((r_a.path_distance_m - 30.0).abs() < 1e-4);

    // Source B hits same (Room 0, Room 2, rev) cache entry but gets its OWN distance: 5 + 10 + 10 = 25.0m!
    let r_b = graph.shortest_loss_path(RoomId(0), Vec3::new(0.0, 0.0, 5.0), RoomId(2), listener);
    assert!((r_b.path_distance_m - 25.0).abs() < 1e-4);

    //evaluate_hearing uses portal path_distance_m (30m > max_range 20m even though Euclidean is 10m!).
    let mut prop = SoundPropagationEngine::new(graph, HearingConfig::default());
    let mut ev = test_event(
        1,
        10,
        1,
        Vec3::ZERO,
        RoomId(0),
        SoundOccurrenceKind::WeaponShot {
            bank: SoundBankId(1),
            hearing_range_m: 20.0,
        },
    );
    ev.max_range_m = 20.0;
    ev.loudness_db_at_ref = 110.0;
    let allow = AllowAllDisclosure::default();
    assert!(
        prop.evaluate_hearing(
            &ev,
            SeatId(2),
            Some(TeamId(2)),
            listener,
            RoomId(2),
            &allow,
            &NoOcclusion
        )
        .is_none()
    );

    // Extending max_range makes it audible, AND cross-room occluder IS invoked on both segments.
    ev.max_range_m = 40.0;
    let occ = SegmentOccluder {
        blocked_calls: std::cell::Cell::new(0),
        loss_db: 5.0,
    };
    let stim = prop
        .evaluate_hearing(
            &ev,
            SeatId(2),
            Some(TeamId(2)),
            listener,
            RoomId(2),
            &allow,
            &occ,
        )
        .expect("audible via portal");
    assert_eq!(occ.blocked_calls.get(), 2);
    // Low/medium margin => approx_position is deterministically noised, never raw Vec3::ZERO.
    assert_ne!(stim.approx_position, Some(Vec3::ZERO));

    // Completely sealed disconnected room (Room 99) is strictly inaudible even at 120 dB.
    ev.loudness_db_at_ref = 120.0;
    ev.max_range_m = 100.0;
    assert!(
        prop.evaluate_hearing(
            &ev,
            SeatId(2),
            Some(TeamId(2)),
            listener,
            RoomId(99),
            &allow,
            &NoOcclusion
        )
        .is_none()
    );

    // CoarseRegion returns nondirectional hint without world position.
    let rule = TeamDisclosureRule {
        owner_team: TeamId(1),
        exact_revealed_to_enemies: false,
        hint_region: Some(RegionId(42)),
        revision: GrantRevision(2),
    };
    let coarse = prop
        .evaluate_hearing(
            &ev,
            SeatId(2),
            Some(TeamId(2)),
            listener,
            RoomId(2),
            &rule,
            &NoOcclusion,
        )
        .expect("coarse hint");
    assert!(coarse.region_only);
    assert_eq!(coarse.region, Some(RegionId(42)));
    assert_eq!(coarse.approx_position, None);
}

#[test]
fn direct_gain_mult_attenuates_bass_through_closed_door() {
    let bass_bank = SoundBankId(9);
    let bass = synth::looping_tone(100.0, 4_800, 48_000, 0.7);
    let allow = AllowAllDisclosure::default();

    let run = |open_fraction: f32| -> f32 {
        let mut engine = AudioEngine::new_offline(AudioEngineConfig::default());
        engine.banks.register_bag(
            BankKey {
                bank: bass_bank,
                surface: None,
                locale: None,
            },
            vec![bass.clone()],
            1,
        );
        engine
            .propagation
            .portals
            .upsert_portal(PortalAcousticState {
                portal: PortalId(1),
                room_a: RoomId(0),
                room_b: RoomId(1),
                position: Vec3::new(0.0, 0.0, -2.0),
                open_fraction,
                closed_loss_db: 24.0,
                open_loss_db: 0.0,
                portal_revision: 1,
            });
        engine.set_listener(ListenerTransform::default(), RoomId(1));
        let ev = test_event(
            0,
            1,
            1,
            Vec3::new(0.0, 0.0, -4.0),
            RoomId(0),
            SoundOccurrenceKind::Ambience { bank: bass_bank },
        );
        assert!(engine.submit_event(
            &ev,
            SoundPlaySpec::simple(
                bass_bank,
                AudioBus::Ambience,
                VoiceClass::Ambience,
                0.8,
                0.0
            ),
            &allow,
            &NoOcclusion,
        ));
        let mut buf = vec![0.0_f32; 4_800 * 2];
        engine.render_block(1, &mut buf);
        rms(&buf)
    };

    let open_rms = run(1.0);
    let closed_rms = run(0.0);
    assert!(open_rms > 0.05, "open_rms={open_rms}");
    let atten_db = 20.0 * (closed_rms / open_rms).max(1e-6).log10();
    assert!(
        atten_db < -20.0,
        "expected >=20 dB bass attenuation, got {atten_db} dB"
    );
}

#[test]
fn watchdog_secrecy_flushes_reverb_tail_and_rejects_late_events() {
    let mut engine = AudioEngine::new_offline(AudioEngineConfig::default());
    let bank = SoundBankId(5);
    engine.banks.register_bag(
        BankKey {
            bank,
            surface: None,
            locale: None,
        },
        vec![synth::sine_clip(660.0, 0.5, 48_000, 0.8)],
        2,
    );
    engine.set_room_reverb(ReverbPreset::HALL);
    let actor = EntityId::new(1, 55);
    let ev = test_event(
        0,
        55,
        1,
        Vec3::new(2.0, 0.0, -2.0),
        RoomId(0),
        SoundOccurrenceKind::Ambience { bank },
    );
    let mut spec = SoundPlaySpec::simple(bank, AudioBus::World, VoiceClass::WorldSfx, 0.8, 1.0);
    spec.is_secret = true;
    assert!(engine.submit_event(
        &ev,
        spec.clone(),
        &AllowAllDisclosure::default(),
        &NoOcclusion
    ));

    let mut active_buf = vec![0.0_f32; 4_000 * 2];
    engine.render_block(1, &mut active_buf);
    assert!(rms(&active_buf) > 0.05);

    // Revoke secret actor: both active voice AND ringing HALL reverb tail cut to exact zero!
    engine.revoke_source_with_revision(actor, 1, GrantRevision(5));
    let mut after_buf = vec![0.0_f32; 4_000 * 2];
    engine.render_block(2, &mut after_buf);
    let max_abs = after_buf.iter().fold(0.0_f32, |m, &s| m.max(s.abs()));
    assert_eq!(max_abs, 0.0, "reverb tail leaked after RevokeSource!");

    // Late event with same generation OR older grant_revision is rejected completely.
    let mut late = test_event(
        2,
        55,
        1,
        Vec3::new(2.0, 0.0, -2.0),
        RoomId(0),
        SoundOccurrenceKind::Ambience { bank },
    );
    late.subtitle_key = Some(SubtitleKey(99));
    let stale_oracle = AllowAllDisclosure {
        revision: GrantRevision(3),
    };
    assert!(!engine.submit_event(&late, spec, &stale_oracle, &NoOcclusion));
    assert!(engine.captions.active().is_empty());

    // Caption redaction strips speaker and non-finite angle.
    let mut q = CaptionQueue::new(LocaleId::EN);
    let c = CaptionCue {
        event_id: ev.event_id,
        cue_key: ev.cue_key,
        subtitle_key: SubtitleKey(1),
        text: Some("hi".to_string()),
        speaker: Some(actor),
        category: CaptionCategory::Sfx,
        is_prediction: false,
        locale: LocaleId::EN,
        priority: 10,
        direction: CaptionDirection::HorizontalAngleRad(f32::NAN),
        expires_at_tick: 100,
        source_gen: 2,
        grant_revision: GrantRevision(6),
    };
    assert!(q.push(
        c.clone(),
        DisclosureLevel::CoarseRegion {
            region: RegionId(4)
        }
    ));
    assert_eq!(q.active()[0].speaker, None);
    assert_eq!(
        q.active()[0].direction,
        CaptionDirection::RegionOnly(RegionId(4))
    );
    let mut c2 = c;
    c2.cue_key = test_cue(99, 1, 1);
    assert!(q.push(
        c2,
        DisclosureLevel::Exact {
            position: Vec3::ZERO
        }
    ));
    assert!(
        q.active()
            .iter()
            .any(|x| x.cue_key == test_cue(99, 1, 1) && x.direction == CaptionDirection::None)
    );
}

#[test]
fn mixer_resurrection_steal_order_duck_token_leaks_and_zero_sr_clamp() {
    // sample_rate=0 clamps cleanly to 4000 without panic or NaN.
    let mut zero_sr = AudioMixer::new(AudioMixerConfig {
        sample_rate: 0,
        ..Default::default()
    });
    assert_eq!(zero_sr.sample_rate(), 4_000);
    zero_sr.apply_command(AudioCommand::Play(basic_req(
        test_cue(1, 1, 0),
        synth::sine_clip(440.0, 0.05, 4_000, 0.5),
        VoiceClass::WorldSfx,
    )));
    let mut odd_buf = vec![1.0_f32; 65];
    zero_sr.render_block(&mut odd_buf);
    assert_eq!(odd_buf[64], 0.0);
    assert!(odd_buf.iter().all(|s| s.is_finite()));

    // Virtual loop resurrection + oldest-steal order + reservation clamping.
    let cfg = AudioMixerConfig {
        sample_rate: 48_000,
        max_voices: 2,
        max_virtual_loops: 4,
        reserved_hazard_voices: 10, // clamped to <= max_voices
        reserved_speech_voices: 10, // clamped to 0
        ..Default::default()
    };
    let mut mixer = AudioMixer::new(cfg);
    assert_eq!(
        mixer.config().reserved_hazard_voices + mixer.config().reserved_speech_voices,
        2
    );

    let loop_key = test_cue(1, 1, 1);
    let mut loop_req = basic_req(
        loop_key,
        synth::looping_tone(220.0, 2_400, 48_000, 0.4),
        VoiceClass::Ambience,
    );
    loop_req.looping = true;
    loop_req.duck_token = Some(101);
    mixer.apply_command(AudioCommand::Play(loop_req));

    let sfx_key = test_cue(2, 1, 1);
    mixer.apply_command(AudioCommand::Play(basic_req(
        sfx_key,
        synth::sine_clip(440.0, 0.02, 48_000, 0.3),
        VoiceClass::WorldSfx,
    )));
    let mut buf = vec![0.0_f32; 512 * 2];
    mixer.render_block(&mut buf);

    // Hazard evicts ambience loop into virtual_pool (duck_token remains held while virtualized).
    let haz_key = test_cue(3, 1, 1);
    mixer.apply_command(AudioCommand::Play(basic_req(
        haz_key,
        synth::sine_clip(880.0, 0.02, 48_000, 0.5),
        VoiceClass::Hazard,
    )));
    assert_eq!(mixer.virtualized_loop_count(), 1);
    assert_eq!(mixer.held_duck_token_count(), 1);

    // Render until WorldSfx & Hazard finish: virtual loop MUST resurrect into active voice_pool!
    let mut long_buf = vec![0.0_f32; 2_000 * 2];
    mixer.render_block(&mut long_buf);
    assert_eq!(mixer.virtualized_loop_count(), 0);
    assert!(mixer.is_cue_playing(loop_key));
    assert!(mixer.active_voice_playhead(loop_key).unwrap() > 100.0);

    // RevokeSource on a virtualized loop releases its duck_token!
    let mut rev_loop = basic_req(
        test_cue(8, 1, 1),
        synth::looping_tone(300.0, 2_400, 48_000, 0.3),
        VoiceClass::Ambience,
    );
    rev_loop.looping = true;
    rev_loop.source_actor = Some((EntityId::new(1, 8), 1));
    rev_loop.duck_token = Some(202);
    mixer.apply_command(AudioCommand::Play(rev_loop));
    mixer.apply_command(AudioCommand::Play(basic_req(
        test_cue(9, 1, 1),
        synth::sine_clip(500.0, 0.1, 48_000, 0.5),
        VoiceClass::Hazard,
    )));
    // Now loop_key or rev_loop is virtualized; revoke actor 8 releases token 202.
    mixer.apply_command(AudioCommand::RevokeSource {
        actor: EntityId::new(1, 8),
        actor_gen: 1,
    });
    assert!(!mixer.has_duck_token(202));

    // RejectPrediction on a virtualized loop releases its duck_token!
    let mut pred_mixer = AudioMixer::new(AudioMixerConfig {
        max_voices: 1,
        reserved_hazard_voices: 1,
        reserved_speech_voices: 0,
        ..Default::default()
    });
    pred_mixer.apply_command(AudioCommand::Play(basic_req(
        test_cue(10, 1, 1),
        synth::sine_clip(500.0, 0.5, 48_000, 0.5),
        VoiceClass::Hazard,
    )));
    let pred_key = test_cue(11, 1, 1);
    let mut pred_loop = basic_req(
        pred_key,
        synth::looping_tone(200.0, 2_400, 48_000, 0.4),
        VoiceClass::Ambience,
    );
    pred_loop.looping = true;
    pred_loop.is_predicted = true;
    pred_loop.duck_token = Some(303);
    pred_mixer.apply_command(AudioCommand::Play(pred_loop));
    assert_eq!(pred_mixer.virtualized_loop_count(), 1);
    assert!(pred_mixer.has_duck_token(303));
    pred_mixer.apply_command(AudioCommand::RejectPrediction(pred_key));
    assert!(!pred_mixer.has_duck_token(303));
    assert_eq!(pred_mixer.virtualized_loop_count(), 0);

    // Dropping a non-looping speech voice when full of hazards must NOT leak duck_token.
    let mut dropped_speech = basic_req(
        test_cue(12, 1, 1),
        synth::sine_clip(300.0, 0.5, 48_000, 0.5),
        VoiceClass::Speech,
    );
    dropped_speech.duck_token = Some(404);
    pred_mixer.apply_command(AudioCommand::Play(dropped_speech));
    assert!(!pred_mixer.has_duck_token(404));
    assert_eq!(pred_mixer.dropped_voices(), 1);

    // Stealing comparator steals OLDEST on tied class/gain.
    let mut steal_mixer = AudioMixer::new(AudioMixerConfig {
        max_voices: 2,
        reserved_hazard_voices: 0,
        reserved_speech_voices: 0,
        ..Default::default()
    });
    let older = test_cue(20, 1, 1);
    let newer = test_cue(21, 1, 1);
    steal_mixer.apply_command(AudioCommand::Play(basic_req(
        older,
        synth::sine_clip(400.0, 1.0, 48_000, 0.4),
        VoiceClass::WorldSfx,
    )));
    let mut step = vec![0.0_f32; 256 * 2];
    steal_mixer.render_block(&mut step);
    steal_mixer.apply_command(AudioCommand::Play(basic_req(
        newer,
        synth::sine_clip(400.0, 1.0, 48_000, 0.4),
        VoiceClass::WorldSfx,
    )));
    let third = test_cue(22, 1, 1);
    steal_mixer.apply_command(AudioCommand::Play(basic_req(
        third,
        synth::sine_clip(400.0, 1.0, 48_000, 0.4),
        VoiceClass::WorldSfx,
    )));
    assert!(
        !steal_mixer.is_cue_playing(older),
        "oldest voice should be stolen"
    );
    assert!(steal_mixer.is_cue_playing(newer));
    assert!(steal_mixer.is_cue_playing(third));

    // StopCue fade_ms completes cleanly in ~fade_ms (not 9.2 * fade_ms).
    let mut fade_mixer = AudioMixer::new(AudioMixerConfig::default());
    let fk = test_cue(30, 1, 1);
    let mut freq = basic_req(
        fk,
        synth::looping_tone(440.0, 4_800, 48_000, 0.5),
        VoiceClass::WorldSfx,
    );
    freq.looping = true;
    fade_mixer.apply_command(AudioCommand::Play(freq));
    let mut warm = vec![0.0_f32; 128 * 2];
    fade_mixer.render_block(&mut warm);
    fade_mixer.apply_command(AudioCommand::StopCue {
        cue_key: fk,
        fade_ms: 20.0,
    });
    let mut fade_buf = vec![0.0_f32; 1_200 * 2]; // 25 ms @ 48 kHz
    fade_mixer.render_block(&mut fade_buf);
    assert!(!fade_mixer.is_cue_playing(fk));
}

#[test]
fn render_planar_large_quantum_and_realtime_spsc_end_to_end() {
    let (mut handle, mut cb) =
        RealTimePullBridge::create_with_quantum(AudioMixerConfig::default(), 64, 128)
            .expect("bridge");
    assert!(
        RealTimePullBridge::create_with_quantum(AudioMixerConfig::default(), 64, usize::MAX)
            .is_none()
    );
    assert!(
        handle
            .commands
            .try_push(AudioCommand::Play(basic_req(
                test_cue(1, 1, 1),
                synth::sine_clip(440.0, 0.01, 48_000, 0.6),
                VoiceClass::WorldSfx,
            )))
            .is_ok()
    );

    // Request > max_quantum_frames with mismatched slice lengths.
    let mut left = vec![1.0_f32; 1_024];
    let mut right = vec![1.0_f32; 900];
    cb.render_planar_f32(&mut left, &mut right);
    assert!(left[900..].iter().all(|&s| s == 0.0));
    assert!(rms(&left[..900]) > 0.01);
    assert!(
        handle.collect_retired() >= 1,
        "finished clip should retire via GC ring"
    );

    // OfflineRenderBackend pause silences output.
    let mut off = OfflineRenderBackend::new(AudioMixerConfig::default());
    off.mixer.apply_command(AudioCommand::Play(basic_req(
        test_cue(2, 1, 1),
        synth::sine_clip(440.0, 0.5, 48_000, 0.5),
        VoiceClass::WorldSfx,
    )));
    off.pause();
    let paused = off.render_frames(256);
    assert!(paused.iter().all(|&s| s == 0.0));
    assert_eq!(off.mixer.sample_cursor(), 0);
    off.resume();
    assert!(rms(&off.render_frames(256)) > 0.05);

    // AudioEngine::new_realtime end-to-end.
    let (mut eng, mut ecb) = AudioEngine::new_realtime(AudioEngineConfig::default(), 64).unwrap();
    let bank = SoundBankId(3);
    eng.banks.register_bag(
        BankKey {
            bank,
            surface: None,
            locale: None,
        },
        vec![synth::sine_clip(520.0, 0.01, 48_000, 0.7)],
        1,
    );
    let ev = test_event(
        0,
        1,
        1,
        Vec3::new(0.0, 0.0, -2.0),
        RoomId(0),
        SoundOccurrenceKind::Ambience { bank },
    );
    assert!(eng.submit_event(
        &ev,
        SoundPlaySpec::simple(bank, AudioBus::Ambience, VoiceClass::Ambience, 0.8, 0.0),
        &AllowAllDisclosure::default(),
        &NoOcclusion,
    ));
    let mut pcm = vec![0.0_f32; 1_024 * 2];
    ecb.render_interleaved_f32(&mut pcm);
    assert!(rms(&pcm) > 0.05);
    eng.sync_realtime_cursor(&ecb);
    eng.poll_gc_and_completions();
}

#[test]
fn dsp_nan_resilience_binaural_itd_reverb_stability_and_looping_tone() {
    let mut sm = OnePoleSmoother::new(18_000.0, 1.0, 48_000);
    sm.set_target(18_000.0);
    assert_eq!(sm.next_sample(), 18_000.0);
    sm.set_target(f32::NAN);
    assert!(sm.next_sample().is_finite());

    let mut lpf = BiquadLowPass::new(48_000, f32::NAN);
    assert!(lpf.process(f32::NAN).is_finite());
    assert!(lpf.process(0.5).is_finite());

    assert!(EqualPowerPanner::gains(f32::NAN).0.is_finite());

    let mut bp = BinauralPanner::new(48_000);
    bp.snap_direction(1.0, 0.0); // hard right
    let (l0, r0) = bp.process_smoothed(1.0); // sample 0 enters causal 1-sample delay
    let (l1, r1) = bp.process_smoothed(0.0); // sample 1: right ear arrives first
    assert!(
        r1 > l1.abs(),
        "expected right ear impulse first: l1={l1} r1={r1}"
    );
    let mut left_energy = l0.abs() + l1.abs();
    let _ = r0;
    for _ in 0..64 {
        let (l, _) = bp.process_smoothed(0.0);
        left_energy += l.abs();
    }
    assert!(
        left_energy > 0.05,
        "contralateral ear should stay audible for ITD"
    );
    let _ = bp.process(f32::INFINITY, f32::NAN, f32::NAN);
    let (rl, rr) = bp.process_smoothed(0.25);
    assert!(rl.is_finite() && rr.is_finite());

    let mut er = EarlyReflections::new(48_000);
    assert!(er.process(f32::NAN).0.is_finite());
    assert!(er.process(0.5).0.is_finite());

    let mut rev = DiffuseReverb::new(48_000, ReverbPreset::HALL);
    assert!(rev.process_mono(f32::NAN).0.is_finite());
    let mut max_rev = 0.0_f32;
    for n in 0..48_000 {
        let s = (TAU * 220.0 * n as f32 / 48_000.0).sin();
        let (l, r) = rev.process_mono(s);
        assert!(l.is_finite() && r.is_finite());
        max_rev = max_rev.max(l.abs().max(r.abs()));
    }
    assert!(
        max_rev < 2.5,
        "HALL reverb overdrove on sustained tone: {max_rev}"
    );

    let mut lim = PeakLimiter::new(48_000, f32::NAN, 50.0);
    assert!(lim.process_stereo(f32::NAN, 10.0).0.is_finite());
    let mut max_lim = 0.0_f32;
    for n in 0..200 {
        let inp = if n == 50 { 10.0 } else { 0.0 };
        let (l, r) = lim.process_stereo(inp, inp);
        assert!(l.is_finite() && r.is_finite());
        max_lim = max_lim.max(l.abs().max(r.abs()));
    }
    assert!(max_lim <= 0.945, "limiter exceeded ceiling: {max_lim}");

    // looping_tone snaps to integer cycles for seamless wrap.
    let loop_clip = synth::looping_tone(440.0, 1_000, 48_000, 0.5);
    assert!(loop_clip.sample(0, 0).abs() < 1e-6);
    let diff = loop_clip.sample(1, 0) - loop_clip.sample(0, 0);
    let wrap_diff = loop_clip.sample(0, 0) - loop_clip.sample(999, 0);
    assert!(
        (diff - wrap_diff).abs() < 1e-3,
        "seam discontinuity: diff={diff} wrap={wrap_diff}"
    );
    assert_eq!(synth::looping_tone(440.0, 0, 0, 0.5).frame_count, 1);
}

fn make_wav(format_tag: u16, bits: u16, channels: u16, sr: u32, payload: &[u8]) -> Vec<u8> {
    let block_align = channels * (bits / 8);
    let byte_rate = sr * u32::from(block_align);
    let riff_size = 4 + (8 + 16) + (8 + payload.len());
    let mut b = Vec::with_capacity(8 + riff_size);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(riff_size as u32).to_le_bytes());
    b.extend_from_slice(b"WAVE");
    b.extend_from_slice(b"fmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&format_tag.to_le_bytes());
    b.extend_from_slice(&channels.to_le_bytes());
    b.extend_from_slice(&sr.to_le_bytes());
    b.extend_from_slice(&byte_rate.to_le_bytes());
    b.extend_from_slice(&block_align.to_le_bytes());
    b.extend_from_slice(&bits.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    b.extend_from_slice(payload);
    b
}

#[test]
fn wav_codecs_overflow_extensible_smpl_and_sinc_downsample() {
    // 8/16/24/32 PCM + 32-bit float decode.
    assert!(decode_wav(&make_wav(1, 8, 1, 8_000, &[128, 255, 0, 128])).is_ok());
    let clip16 = synth::looping_tone(440.0, 441, 44_100, 0.5);
    let wav16 = encode_wav_pcm16(&clip16).expect("encode");
    let dec16 = decode_wav(&wav16).expect("decode16");
    assert_eq!(dec16.loop_range, Some((0, 441)));
    assert!(decode_wav(&make_wav(1, 24, 1, 8_000, &[0, 0, 0, 0xFF, 0xFF, 0x7F])).is_ok());
    assert!(decode_wav(&make_wav(1, 32, 1, 8_000, &0i32.to_le_bytes())).is_ok());
    assert!(decode_wav(&make_wav(3, 32, 1, 8_000, &0.5f32.to_le_bytes())).is_ok());

    // Overflow chunk size near u32::MAX returns Err(Truncated).
    let mut evil = make_wav(1, 16, 1, 8_000, &[0, 0]);
    evil[40..44].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(decode_wav(&evil).unwrap_err(), BankError::Truncated);

    // WAVE_FORMAT_EXTENSIBLE rejected explicitly.
    assert_eq!(
        decode_wav(&make_wav(0xFFFE, 16, 1, 8_000, &[0, 0])).unwrap_err(),
        BankError::UnsupportedFormat(0xFFFE)
    );

    // Non-forward smpl loop type rejected.
    let mut bad_smpl = wav16.clone();
    let smpl_pos = bad_smpl.windows(4).position(|w| w == b"smpl").unwrap();
    bad_smpl[smpl_pos + 8 + 36 + 4..smpl_pos + 8 + 36 + 8].copy_from_slice(&1u32.to_le_bytes());
    assert_eq!(
        decode_wav(&bad_smpl).unwrap_err(),
        BankError::UnsupportedLoopType(1)
    );

    // Unaligned interleaved sample vector rejected.
    assert_eq!(
        AudioClip::from_interleaved(vec![0.0; 3], 48_000, 2, None).unwrap_err(),
        BankError::UnalignedData
    );

    // Hermite looping wraps across loop seam.
    let looped =
        AudioClip::from_interleaved(vec![0.0, 1.0, 2.0, 3.0], 48_000, 1, Some((0, 4))).unwrap();
    let mid = looped.sample_hermite(3.5, 0, true);
    assert!(mid.is_finite());
    assert!(
        mid < 3.0 && mid > 0.0,
        "expected wrapped interpolation between 3 and 0, got {mid}"
    );

    // Downsampling sinc anti-aliases 12 kHz @ 48 kHz -> 16 kHz (target Nyquist 8 kHz).
    let hi = synth::sine_clip(12_000.0, 0.05, 48_000, 0.8);
    let down = resample_sinc(&hi, 16_000).expect("downsample");
    let mid_slice = &down.samples[100..down.samples.len() - 100];
    assert!(
        rms(mid_slice) < 0.08,
        "expected strong anti-aliasing, got rms={}",
        rms(mid_slice)
    );

    // Edge loop range (440, 441) resamples cleanly with zero InvalidLoopRange crash.
    let edge = AudioClip::from_interleaved(vec![0.0; 441], 44_100, 1, Some((440, 441))).unwrap();
    assert!(resample_sinc(&edge, 48_000).is_ok());

    // CosmeticRng bounds check.
    let mut rng = CosmeticRng::new(123);
    for _ in 0..100 {
        assert!(rng.gen_range(7) < 7);
    }
}

#[test]
fn streaming_audio_source_live_mixer_seek_flush_and_underrun() {
    let mut samples = Vec::with_capacity(2_048 * 2);
    for i in 0..2_048 {
        let v = if i < 1_024 { 0.25 } else { -0.75 };
        samples.push(v);
        samples.push(v);
    }
    let clip = AudioClip::from_interleaved(samples, 48_000, 2, None).unwrap();
    let mut src = StreamingAudioSource::new(clip, 512, false).expect("stream");
    let expected_bytes = src.buffer_bytes();
    assert_eq!(src.pump(256), 256);

    let mut engine = AudioEngine::new_offline(AudioEngineConfig::default());
    let sk = test_cue(77, 1, 1);
    assert!(engine.attach_stream(sk, &mut src, AudioBus::Music, 1.0, 0.0));
    assert_eq!(engine.status().stream_buffer_bytes, expected_bytes);

    let mut buf1 = vec![0.0_f32; 128 * 2];
    engine.render_block(1, &mut buf1);
    assert!(
        buf1[200] > 0.1,
        "expected pre-seek +0.25 region, got {}",
        buf1[200]
    );

    // Seek to 1500 (-0.75 region) and flush stale pre-seek samples!
    src.seek_to_frame(1_500);
    assert_eq!(src.pump(256), 256);
    let mut buf2 = vec![0.0_f32; 256 * 2];
    engine.render_block(2, &mut buf2);
    assert!(
        buf2[400] < -0.2,
        "expected post-seek -0.75 region, got {}",
        buf2[400]
    );

    // Starving the ring increments underruns.
    let mut buf3 = vec![0.0_f32; 1_024 * 2];
    engine.render_block(3, &mut buf3);
    assert!(engine.status().underruns > 0);
}

#[test]
fn engine_route_change_unlock_layers_melee_captions_ledger_and_clock() {
    // Clock anchor fractional carry (44.1 kHz / 120 Hz = 367.5 frames/tick).
    let mut clock = SampleClockAnchor::new(44_100, 120, 10, 0);
    assert_eq!(clock.advance_ticks(1), 367);
    assert_eq!(clock.advance_ticks(1), 368);
    assert_eq!(clock.sample_for_tick(5, 0.0), None); // negative dt_ticks rejected
    assert_eq!(clock.sample_for_tick(12, f64::NAN), None);

    // Future event stays in scheduled_queue until its target frame.
    let mut sched = AudioEngine::new_offline(AudioEngineConfig::default());
    let bank = SoundBankId(1);
    sched.banks.register_bag(
        BankKey {
            bank,
            surface: None,
            locale: None,
        },
        vec![synth::sine_clip(440.0, 0.05, 48_000, 0.6)],
        1,
    );
    let future_ev = test_event(
        10,
        1,
        1,
        Vec3::ZERO,
        RoomId(0),
        SoundOccurrenceKind::Ambience { bank },
    );
    assert!(sched.submit_event(
        &future_ev,
        SoundPlaySpec::simple(bank, AudioBus::Ambience, VoiceClass::Ambience, 0.8, 0.0),
        &AllowAllDisclosure::default(),
        &NoOcclusion,
    ));
    assert_eq!(sched.offline_mixer().unwrap().scheduled_voice_count(), 1);
    assert_eq!(sched.offline_mixer().unwrap().active_voice_count(), 0);

    // WeaponShot emits 4 layers cleanly & route change rebuilds sample rate to 44_100 Hz.
    let mut shot_ev = test_event(
        0,
        2,
        1,
        Vec3::new(1.0, 0.0, -1.0),
        RoomId(0),
        SoundOccurrenceKind::WeaponShot {
            bank,
            hearing_range_m: 60.0,
        },
    );
    shot_ev.layers = vec![
        SoundLayerKind::Primary,
        SoundLayerKind::Mechanical,
        SoundLayerKind::DistantReport,
        SoundLayerKind::RoomTail,
    ];
    assert!(sched.submit_event(
        &shot_ev,
        SoundPlaySpec::simple(
            SoundBankId(999),
            AudioBus::World,
            VoiceClass::WorldSfx,
            0.6,
            0.2
        ),
        &AllowAllDisclosure::default(),
        &NoOcclusion,
    ));
    assert_eq!(sched.offline_mixer().unwrap().active_voice_count(), 4);

    sched.handle_route_change(44_100, 12);
    assert_eq!(sched.status().sample_rate, 44_100);
    let rt_cb = sched.rebuild_realtime_callback(44_100, 32, 12).expect("rt");
    assert_eq!(rt_cb.sample_rate(), 44_100);

    // Missing bank does NOT poison CueLedger, and CoarseRegion -> Exact upgrade works.
    let mut eng = AudioEngine::new_offline(AudioEngineConfig::default());
    let miss_bank = SoundBankId(50);
    let hit_bank = SoundBankId(51);
    eng.banks.register_bag(
        BankKey {
            bank: hit_bank,
            surface: None,
            locale: None,
        },
        vec![synth::sine_clip(330.0, 0.05, 48_000, 0.5)],
        1,
    );
    let melee_miss = test_event(
        0,
        3,
        1,
        Vec3::ZERO,
        RoomId(0),
        SoundOccurrenceKind::Melee {
            bank: hit_bank,
            swish_bank: None,
            surface: None,
            confirmed_hit: false,
        },
    );
    assert!(!eng.submit_event(
        &melee_miss,
        SoundPlaySpec::simple(hit_bank, AudioBus::Local, VoiceClass::LocalAction, 0.8, 0.0),
        &AllowAllDisclosure::default(),
        &NoOcclusion,
    ));
    eng.banks.register_bag(
        BankKey {
            bank: miss_bank,
            surface: None,
            locale: None,
        },
        vec![synth::sine_clip(700.0, 0.05, 48_000, 0.5)],
        1,
    );
    let mut spec_swish =
        SoundPlaySpec::simple(hit_bank, AudioBus::Local, VoiceClass::LocalAction, 0.8, 0.0);
    spec_swish.miss_bank = Some(miss_bank);
    assert!(eng.submit_event(
        &melee_miss,
        spec_swish,
        &AllowAllDisclosure::default(),
        &NoOcclusion
    ));

    // CoarseRegion -> Exact upgrade on CueLedger.
    let mut ledger = CueLedger::new(64);
    let k = test_cue(40, 1, 1);
    assert!(ledger.register_with_precision(k, false, false));
    assert!(!ledger.register_with_precision(k, false, false));
    assert!(ledger.register_with_precision(k, false, true));
    assert!(!ledger.register_with_precision(k, false, true));

    // Autoplay unlock discards stale speech and restarts loops.
    let speech_bank = SoundBankId(60);
    eng.banks.register_bag(
        BankKey {
            bank: speech_bank,
            surface: None,
            locale: Some(LocaleId::EN),
        },
        vec![synth::sine_clip(300.0, 0.02, 48_000, 0.5)],
        1,
    );
    eng.mark_autoplay_blocked();
    let sp_ev = test_event(
        0,
        5,
        1,
        Vec3::ZERO,
        RoomId(0),
        SoundOccurrenceKind::Speech {
            bank: speech_bank,
            subtitle: SubtitleKey(1),
        },
    );
    assert!(!eng.submit_event(
        &sp_ev,
        SoundPlaySpec::simple(speech_bank, AudioBus::Speech, VoiceClass::Speech, 0.8, 0.0),
        &AllowAllDisclosure::default(),
        &NoOcclusion,
    ));
    assert_eq!(eng.discarded_stale_speech, 1);
    eng.unlock_after_gesture(1);

    // Natural speech completion clears engine.active_speech_token_count()!
    assert!(eng.submit_event(
        &sp_ev,
        SoundPlaySpec::simple(speech_bank, AudioBus::Speech, VoiceClass::Speech, 0.8, 0.0),
        &AllowAllDisclosure::default(),
        &NoOcclusion,
    ));
    assert_eq!(eng.active_speech_token_count(), 1);
    let mut drain = vec![0.0_f32; 2_000 * 2];
    eng.render_block(2, &mut drain);
    eng.poll_gc_and_completions();
    assert_eq!(eng.active_speech_token_count(), 0);

    // CaptionQueue sorted by descending priority & bounded.
    let mut cq = CaptionQueue::new(LocaleId::EN).with_max_cues(2);
    for (serial, prio) in [(1, 10u8), (2, 90), (3, 50)] {
        let _ = cq.push(
            CaptionCue {
                event_id: EventId {
                    epoch: 1,
                    tick: 0,
                    system: SystemId::Audio,
                    order: serial,
                },
                cue_key: test_cue(u64::from(serial), 1, 1),
                subtitle_key: SubtitleKey(u64::from(serial)),
                text: None,
                speaker: None,
                category: CaptionCategory::Sfx,
                is_prediction: false,
                locale: LocaleId::EN,
                priority: prio,
                direction: CaptionDirection::None,
                expires_at_tick: 100,
                source_gen: 1,
                grant_revision: GrantRevision(1),
            },
            DisclosureLevel::ListenerLocal,
        );
    }
    assert_eq!(cq.active().len(), 2);
    assert_eq!(cq.active()[0].priority, 90);
    assert_eq!(cq.active()[1].priority, 50);

    // reject_prediction wrapper & checkpoint restore resets stride state.
    let mut spec_l =
        SoundPlaySpec::simple(hit_bank, AudioBus::Local, VoiceClass::LocalAction, 0.8, 0.0);
    spec_l.layer_banks = BTreeMap::new();
    let mut pred_ev = test_event(
        0,
        8,
        1,
        Vec3::ZERO,
        RoomId(0),
        SoundOccurrenceKind::Ambience { bank: hit_bank },
    );
    pred_ev.is_predicted = true;
    eng.submit_event(
        &pred_ev,
        spec_l,
        &AllowAllDisclosure::default(),
        &NoOcclusion,
    );
    eng.reject_prediction(pred_ev.cue_key);
    eng.steps.set_phase_fraction(EntityId::new(1, 1), 1, 0.75);
    eng.restore_checkpoint(20);
    assert_eq!(eng.steps.phase_fraction(EntityId::new(1, 1)), 0.0);
}

#[test]
fn audit_recheck_rereveal_causal_binaural_layers_mirror_and_underrun_edge() {
    // 1. Same-gen re-reveal permitted on revision revocation; full-gen revocation blocks all revs.
    let mut engine = AudioEngine::new_offline(AudioEngineConfig::default());
    let bank = SoundBankId(70);
    engine.banks.register_bag(
        BankKey {
            bank,
            surface: None,
            locale: None,
        },
        vec![synth::looping_tone(440.0, 2_400, 48_000, 0.5)],
        1,
    );
    let actor = EntityId::new(1, 70);
    let mut old_ev = test_event(
        0,
        70,
        1,
        Vec3::new(0.0, 0.0, -2.0),
        RoomId(0),
        SoundOccurrenceKind::Ambience { bank },
    );
    old_ev.subtitle_key = Some(SubtitleKey(701));
    let mut high_rev_ev = old_ev.clone();
    high_rev_ev.cue_key = test_cue(70, 1, 99);
    high_rev_ev.subtitle_key = Some(SubtitleKey(702));

    let spec = SoundPlaySpec::simple(bank, AudioBus::Ambience, VoiceClass::Ambience, 0.7, 0.0);
    assert!(engine.submit_event(
        &old_ev,
        spec.clone(),
        &AllowAllDisclosure {
            revision: GrantRevision(3),
        },
        &NoOcclusion,
    ));
    assert!(engine.submit_event(
        &high_rev_ev,
        spec.clone(),
        &AllowAllDisclosure {
            revision: GrantRevision(10),
        },
        &NoOcclusion,
    ));

    // Revision-scoped revocation at gen 1 (< 5): kills rev 3, preserves active rev 10!
    engine.revoke_source_with_revision(actor, 1, GrantRevision(5));
    assert!(
        !engine
            .offline_mixer()
            .unwrap()
            .is_cue_playing(old_ev.cue_key)
    );
    assert!(
        engine
            .offline_mixer()
            .unwrap()
            .is_cue_playing(high_rev_ev.cue_key)
    );

    // Late rev 3 is still blocked; legitimate same-gen re-reveal at rev 5 SUCCEEDS!
    let mut stale_ev = old_ev.clone();
    stale_ev.cue_key = test_cue(70, 1, 2);
    assert!(!engine.submit_event(
        &stale_ev,
        spec.clone(),
        &AllowAllDisclosure {
            revision: GrantRevision(3),
        },
        &NoOcclusion,
    ));
    let mut rereveal_ev = old_ev;
    rereveal_ev.cue_key = test_cue(70, 1, 5);
    rereveal_ev.subtitle_key = Some(SubtitleKey(705));
    assert!(engine.submit_event(
        &rereveal_ev,
        spec.clone(),
        &AllowAllDisclosure {
            revision: GrantRevision(5),
        },
        &NoOcclusion,
    ));
    assert!(
        engine
            .captions
            .active()
            .iter()
            .any(|c| c.cue_key == rereveal_ev.cue_key)
    );

    // Full-gen revocation blocks even rev 99 at gen 1!
    engine.revoke_source(actor, 1);
    let mut blocked_high = rereveal_ev;
    blocked_high.cue_key = test_cue(70, 1, 6);
    assert!(!engine.submit_event(
        &blocked_high,
        spec.clone(),
        &AllowAllDisclosure {
            revision: GrantRevision(99),
        },
        &NoOcclusion,
    ));

    // 2. Near-center BinauralPanner (pan=0.01) never reads stale oldest ring sample on wrap.
    let mut bp = BinauralPanner::new(48_000);
    bp.snap_direction(0.01, 1.0);
    let _ = bp.process_smoothed(10.0); // write huge spike at index 0
    let mut wrap_max = 0.0_f32;
    for i in 1..132 {
        let (l, r) = bp.process_smoothed(0.0);
        if i >= 120 {
            wrap_max = wrap_max.max(l.abs().max(r.abs()));
        }
    }
    assert!(
        wrap_max < 1e-4,
        "stale oldest ring sample leaked at near-center pan wrap: {wrap_max}"
    );

    // 3. reject_prediction stops ALL secondary layers of a predicted 4-layer WeaponShot.
    let mut layer_eng = AudioEngine::new_offline(AudioEngineConfig::default());
    layer_eng.banks.register_bag(
        BankKey {
            bank,
            surface: None,
            locale: None,
        },
        vec![synth::looping_tone(330.0, 2_400, 48_000, 0.4)],
        1,
    );
    let mut shot = test_event(
        0,
        2,
        1,
        Vec3::ZERO,
        RoomId(0),
        SoundOccurrenceKind::WeaponShot {
            bank,
            hearing_range_m: 40.0,
        },
    );
    shot.is_predicted = true;
    shot.layers = vec![
        SoundLayerKind::Primary,
        SoundLayerKind::Mechanical,
        SoundLayerKind::DistantReport,
        SoundLayerKind::RoomTail,
    ];
    assert!(layer_eng.submit_event(&shot, spec, &AllowAllDisclosure::default(), &NoOcclusion));
    assert_eq!(layer_eng.offline_mixer().unwrap().active_voice_count(), 4);
    layer_eng.reject_prediction(shot.cue_key);
    let mut drain = vec![0.0_f32; 1_200 * 2]; // 25 ms > 20 ms linear reject fade
    layer_eng.render_block(2, &mut drain);
    assert_eq!(layer_eng.offline_mixer().unwrap().active_voice_count(), 0);

    // 4. rebuild_realtime_callback mirrors bus_gains, master_gain, and headphone_spatialization.
    layer_eng.set_bus_gain(AudioBus::Music, 0.25);
    layer_eng.set_master_gain(0.75);
    layer_eng.set_headphone_spatialization(true);
    let mut cb = layer_eng
        .rebuild_realtime_callback(44_100, 32, 3)
        .expect("rebuild");
    let mut dummy = [0.0_f32; 16];
    cb.render_interleaved_f32(&mut dummy);
    assert!((cb.bus_gain_target(AudioBus::Music) - 0.25).abs() < 1e-6);

    // 5. Starved stream increments underruns once per starvation transition (not once per sample).
    let clip = synth::sine_clip(440.0, 0.01, 48_000, 0.5);
    let mut src = StreamingAudioSource::new(clip, 256, false).expect("stream");
    let mut st_eng = AudioEngine::new_offline(AudioEngineConfig::default());
    assert!(st_eng.attach_stream(test_cue(88, 1, 1), &mut src, AudioBus::Music, 1.0, 0.0));
    let mut starve = vec![0.0_f32; 500 * 2];
    st_eng.render_block(1, &mut starve);
    assert_eq!(st_eng.status().underruns, 1);
}

#[test]
fn exact_captions_require_acoustic_reach_and_survive_muted_missing_audio() {
    let mut engine = AudioEngine::new_offline(AudioEngineConfig::default());
    engine.set_listener(ListenerTransform::default(), RoomId(1));
    engine.set_muted(true);
    let subtitle = SubtitleKey(1);
    let mut event = test_event(
        0,
        1,
        1,
        Vec3::X * 4.0,
        RoomId(2),
        SoundOccurrenceKind::Speech {
            bank: SoundBankId(2),
            subtitle,
        },
    );
    event.subtitle_key = Some(subtitle);
    let disclosure = AllowAllDisclosure::default();
    let spec = SoundPlaySpec::simple(
        SoundBankId(2),
        AudioBus::Speech,
        VoiceClass::Speech,
        1.0,
        0.0,
    );

    assert!(!engine.submit_event(&event, spec.clone(), &disclosure, &NoOcclusion));
    assert!(engine.captions.active().is_empty());

    event.room = RoomId(1);
    event.max_range_m = 4.0;
    assert!(!engine.submit_event(&event, spec.clone(), &disclosure, &NoOcclusion));
    assert!(engine.captions.active().is_empty());

    event.max_range_m = 5.0;
    assert!(!engine.submit_event(&event, spec, &disclosure, &NoOcclusion));
    assert_eq!(engine.captions.active().len(), 1);
    assert_eq!(engine.captions.active()[0].subtitle_key, subtitle);
}
