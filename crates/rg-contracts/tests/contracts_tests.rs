//! Acceptance tests for `rg-contracts` math, fixed-step clock, and disclosure oracle contracts.

use core::f32::consts::FRAC_PI_2;

use rg_contracts::{
    AudiencePolicy, Basis, DisclosureLevel, DisclosureOracle, FixedStepClock, GrantRevision,
    MonotonicNanos, Quat, RegionId, SeatId, TeamDisclosureRule, TeamId, Vec3,
};

#[test]
fn canonical_right_handed_basis_and_quat_forward_neg_z() {
    let id = Quat::IDENTITY;
    assert!((id.forward() - Vec3::new(0.0, 0.0, -1.0)).length() < 1e-5);
    assert!((id.right() - Vec3::new(1.0, 0.0, 0.0)).length() < 1e-5);
    assert!((id.up() - Vec3::new(0.0, 1.0, 0.0)).length() < 1e-5);

    // Turning +90 deg yaw rotates forward (-Z) to left (-X) and right (+X) to -Z.
    let q_left = Quat::from_yaw_pitch(FRAC_PI_2, 0.0);
    assert!((q_left.forward() - Vec3::new(-1.0, 0.0, 0.0)).length() < 1e-5);
    assert!((q_left.right() - Vec3::new(0.0, 0.0, -1.0)).length() < 1e-5);

    let basis = Basis::from_quat(q_left).unwrap();
    // Sound at world (0, 0, -5) is directly to the listener's right (+X in listener space).
    let local = basis.world_to_listener(Vec3::new(0.0, 0.0, -5.0));
    assert!((local.x - 5.0).abs() < 1e-4);
    assert!(local.z.abs() < 1e-4);

    // Positive pitch tilts forward (-Z) upward (+Y).
    let q_up = Quat::from_yaw_pitch(0.0, 0.5);
    assert!(q_up.forward().y > 0.4);
}

#[test]
fn fixed_step_clock_handles_30_120_fps_catchup_and_suspension() {
    let mut clock = FixedStepClock::default_client_60hz();
    let _ = clock.advance_to(MonotonicNanos(0));

    // 30 fps frame (1/30 s) -> 2 ticks exactly without drift across 300 frames (600 ticks).
    let mut total_ticks = 0u32;
    for i in 1..=300u64 {
        let t = (i * 1_000_000_000) / 30;
        let adv = clock.advance_to(MonotonicNanos(t));
        assert!(!adv.suspended_gap_detected);
        total_ticks += adv.ticks_to_run;
    }
    assert_eq!(total_ticks, 600);
    assert_eq!(clock.current_tick().0, 600);

    // 120 fps frame (~8.333 ms) -> every 2 frames yields 1 tick.
    let start_ns = 10_000_000_000u64;
    let mut ticks_120 = 0u32;
    for i in 1..=120u64 {
        let t = start_ns + (i * 1_000_000_000) / 120;
        ticks_120 += clock.advance_to(MonotonicNanos(t)).ticks_to_run;
    }
    assert_eq!(ticks_120, 60);

    // Negative clock delta ignored cleanly.
    let neg = clock.advance_to(MonotonicNanos(start_ns));
    assert!(neg.negative_delta_ignored);
    assert_eq!(neg.ticks_to_run, 0);

    // 1-hour browser tab suspension triggers gap flag, zero burst ticks!
    let suspended = clock.advance_to(MonotonicNanos(start_ns + 3_600_000_000_000));
    assert!(suspended.suspended_gap_detected);
    assert_eq!(suspended.ticks_to_run, 0);

    // 120 ms stall (> 4 ticks = 66.7 ms) clamps catch-up at 4 ticks.
    let stalled = clock.advance_to(MonotonicNanos(start_ns + 3_600_000_000_000 + 120_000_000));
    assert_eq!(stalled.ticks_to_run, 4);
    assert!(stalled.dropped_ticks >= 3);
}

#[test]
fn team_disclosure_rule_enforces_hidden_coarse_and_exact_states() {
    let mut rule = TeamDisclosureRule {
        owner_team: TeamId(1),
        exact_revealed_to_enemies: false,
        hint_region: None,
        revision: GrantRevision(1),
    };
    let pos = Vec3::new(10.0, 0.0, -4.0);

    // Owner always sees exact.
    let owner = rule.authorize(
        Some(TeamId(1)),
        None,
        AudiencePolicy::Public,
        pos,
        None,
        SeatId(1),
        Some(TeamId(1)),
    );
    assert_eq!(owner.level, DisclosureLevel::Exact { position: pos });

    // Enemy sees hidden before hint.
    let enemy_hidden = rule.authorize(
        Some(TeamId(1)),
        None,
        AudiencePolicy::Public,
        pos,
        None,
        SeatId(2),
        Some(TeamId(2)),
    );
    assert_eq!(enemy_hidden.level, DisclosureLevel::Hidden);

    // At 75s stalemate hint, enemy sees coarse region only.
    rule.hint_region = Some(RegionId(42));
    let enemy_hint = rule.authorize(
        Some(TeamId(1)),
        None,
        AudiencePolicy::Public,
        pos,
        None,
        SeatId(2),
        Some(TeamId(2)),
    );
    assert_eq!(
        enemy_hint.level,
        DisclosureLevel::CoarseRegion {
            region: RegionId(42)
        }
    );

    // At 120s exact reveal, enemy sees exact position.
    rule.exact_revealed_to_enemies = true;
    let enemy_exact = rule.authorize(
        Some(TeamId(1)),
        None,
        AudiencePolicy::Public,
        pos,
        None,
        SeatId(2),
        Some(TeamId(2)),
    );
    assert_eq!(enemy_exact.level, DisclosureLevel::Exact { position: pos });
}
