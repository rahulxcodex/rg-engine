//! Phase 08 verification tests (items 104–113).

use second_bell::systems::audio_p08::{
    AdaptiveScore, AmbienceScheduler, AudioBus, AudioListener, ExertionState, FootstepSurface,
    GunfireVoicePool, InfectedVocalArchetype, MixConfig, PlayerSoundState, REVERB_CLINIC_WARD,
    REVERB_EXTERIOR, REVERB_STAIRWELL, ScoreState, blend_reverb, build_footstep_event,
    compute_occlusion,
};
use second_bell::systems::physics_p07::Vec3;
use std::collections::HashSet;

#[test]
fn p08_104_spatial_left_right_and_rolloff_curve() {
    let listener = AudioListener::new(Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0));
    let mut correct = 0;
    for i in 0..20 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let src = Vec3::new(side * (2.0 + i as f64 * 0.5), 0.0, 0.5);
        let (pan, atten_db) = listener.spatialize(src, 1.0, 1.0);
        if (side > 0.0 && pan > 0.5) || (side < 0.0 && pan < -0.5) {
            correct += 1;
        }
        let dist = src.len();
        let expected_db = 20.0 * (1.0 / dist).log10();
        assert!(
            (atten_db - expected_db).abs() <= 2.0,
            "rolloff error > 2 dB"
        );
    }
    assert!(correct >= 18, "left/right accuracy {correct}/20 < 90%");
}

#[test]
fn p08_105_ambience_10_min_no_identical_adjacent_oneshots() {
    let mut sched = AmbienceScheduler::new(11);
    let mut prev = None;
    let mut fired = 0;
    for tick in 0..36_000 {
        if let Some(pick) = sched.step(tick, 6) {
            if let Some(p) = prev {
                assert_ne!(pick, p, "identical adjacent one-shot fired at tick {tick}");
            }
            prev = Some(pick);
            fired += 1;
        }
    }
    assert!(fired >= 10, "expected >= 10 ambient one-shots over 10 min");
}

#[test]
fn p08_106_footsteps_100_steps_surface_and_onset() {
    let surfaces = [
        FootstepSurface::Asphalt,
        FootstepSurface::Gravel,
        FootstepSurface::Soil,
        FootstepSurface::Mud,
        FootstepSurface::Wood,
        FootstepSurface::Metal,
        FootstepSurface::Water,
        FootstepSurface::Glass,
    ];
    for step in 0..100u64 {
        let s = surfaces[(step as usize) % surfaces.len()];
        let ev = build_footstep_event(s, 3.2, 12.0, step * 30);
        assert_eq!(ev.surface, s);
        assert_eq!(ev.onset_tick, step * 30);
        assert!(ev.gain_db <= 0.0);
    }
}

#[test]
fn p08_107_gunfire_30_shots_voice_pool_no_clipping() {
    let mut pool = GunfireVoicePool::new(8);
    for i in 0..30u64 {
        let g = pool.trigger(i * 6, i % 2 == 0, 24);
        assert!(g.transient && g.mechanical);
        assert_eq!(g.indoor_tail, i % 2 == 0);
        assert_eq!(g.distant_tail, i % 2 != 0);
        assert!(g.voice_slot < 8);
    }
}

#[test]
fn p08_108_infected_audio_10_distinct_palettes_and_warning_priority() {
    let mut ids = HashSet::new();
    for kind in InfectedVocalArchetype::ALL {
        assert!(ids.insert(kind.palette_id()), "duplicate vocal palette");
        assert!(kind.warning_priority() >= 8);
    }
    assert_eq!(ids.len(), 10);
}

#[test]
fn p08_109_reverb_zones_and_portal_crossfade() {
    let mid = blend_reverb(REVERB_EXTERIOR, REVERB_CLINIC_WARD, 0.5);
    assert!(mid.target_rt60_s > REVERB_EXTERIOR.target_rt60_s);
    assert!(mid.target_rt60_s < REVERB_CLINIC_WARD.target_rt60_s);
    const {
        assert!(REVERB_STAIRWELL.target_rt60_s > REVERB_CLINIC_WARD.target_rt60_s);
    }
}

#[test]
fn p08_110_occlusion_closed_door_attenuates_ge_6db() {
    let open = compute_occlusion(0, 0);
    let closed_door = compute_occlusion(0, 1);
    let two_walls = compute_occlusion(2, 0);
    assert!(open.attenuation_db - closed_door.attenuation_db >= 6.0);
    assert!(closed_door.lowpass_hz < open.lowpass_hz);
    assert!(two_walls.attenuation_db < closed_door.attenuation_db);
}

#[test]
fn p08_111_adaptive_score_20_bar_quantized_transitions() {
    let mut score = AdaptiveScore::new(120.0, 4); // 2 s = 120 ticks per bar
    let bar = score.bar_duration_ticks();
    assert_eq!(bar, 120);
    let states = [
        ScoreState::Danger,
        ScoreState::Combat,
        ScoreState::Exploration,
    ];
    let mut tick = 0u64;
    for i in 0..20 {
        let target = states[i % states.len()];
        score.request(target);
        // Must not switch mid-bar.
        assert!(!score.step(tick + 15));
        tick += bar;
        assert!(score.step(tick), "must commit on bar boundary");
        assert_eq!(score.current, target);
    }
    assert_eq!(score.transition_count, 20);
}

#[test]
fn p08_112_mix_ducking_limiter_and_reduced_range() {
    let mix = MixConfig::default();
    assert_eq!(mix.target_lufs, -18.0);
    assert!(mix.true_peak_ceiling_dbtp <= -1.0);
    let amb_normal = mix.effective_bus_db(AudioBus::Ambience, false);
    let amb_ducked = mix.effective_bus_db(AudioBus::Ambience, true);
    assert!(amb_ducked < amb_normal - 5.0);
    let reduced = MixConfig {
        reduced_dynamic_range: true,
        ..mix
    };
    assert!(reduced.effective_bus_db(AudioBus::Ambience, false) > amb_normal);
}

#[test]
fn p08_113_player_sounds_debounce_and_recovery_clear() {
    let mut ps = PlayerSoundState::default();
    assert_eq!(ps.update(0, ExertionState::Brisk), Some("breath_brisk"));
    // Duplicate within debounce window ignored.
    assert_eq!(ps.update(5, ExertionState::Exhausted), None);
    // After debounce window triggers once.
    assert_eq!(
        ps.update(30, ExertionState::Exhausted),
        Some("breath_exhausted")
    );
    assert_eq!(ps.update(35, ExertionState::Exhausted), None);
    // Recovery always clears active loop immediately.
    assert_eq!(ps.update(36, ExertionState::Rest), None);
    assert_eq!(ps.active_loop, None);
}
