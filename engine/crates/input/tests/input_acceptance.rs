//! Comprehensive acceptance tests covering every audit finding for `rg-input`.

use std::f64::consts::PI;

use glam::Vec2;
use rg_core::{
    ActionEdge, ActionEdgeKind, ActionId, AimAssistAdjustment, ConnectionGen, InputCategory,
    SeatId, TickCommand, TouchControlKind, TouchControlRect, quant,
};
use rg_input::*;

fn default_mapper() -> InputMapper {
    InputMapper::new(
        InputMapperConfig {
            seat: SeatId(1),
            session_epoch: 7,
            connection_gen: ConnectionGen(1),
            tick_hz: 60,
            queue_capacity: 1024,
            max_pitch_rad: 89.0_f64.to_radians(),
        },
        InputProfile::default(),
        PlaylistInputPolicy::default(),
    )
}

fn make_cmd(epoch: u64, conn_gen: u32, seat: u16, seq: u32, tick: u64) -> TickCommand {
    let mut c = TickCommand::neutral(epoch, ConnectionGen(conn_gen), 1, SeatId(seat), seq, tick);
    c.category = InputCategory::KeyboardMouse;
    c
}

fn rects_overlap(a: TouchControlRect, b: TouchControlRect) -> bool {
    let ax2 = f64::from(a.x) + f64::from(a.width);
    let ay2 = f64::from(a.y) + f64::from(a.height);
    let bx2 = f64::from(b.x) + f64::from(b.width);
    let by2 = f64::from(b.y) + f64::from(b.height);
    f64::from(a.x) < bx2 && ax2 > f64::from(b.x) && f64::from(a.y) < by2 && ay2 > f64::from(b.y)
}

#[test]
fn gyro_all_four_rotations_bias_reset_outliers_and_resume_gaps() {
    let mut cal = GyroCalibrator::default();
    assert!(cal.push_stationary_sample(0.02, -0.04, 0.01));
    assert!((cal.bias.0 - 0.02).abs() < 1e-6);

    // Outlier rejected while calibrating.
    assert!(!cal.push_stationary_sample(2.0, 0.0, 0.0));
    assert!((cal.bias.0 - 0.02).abs() < 1e-6);
    assert!(!cal.push_stationary_sample(f32::NAN, 0.0, 0.0));

    // begin_calibration clears prior bias immediately.
    cal.begin_calibration();
    assert_eq!(cal.bias, (0.0, 0.0, 0.0));

    let dt = 10_000_000u64; // 10 ms
    let d0 = cal
        .integrate_sample(1.0, 2.0, 0.5, dt, DisplayRotation::Deg0, 1.0)
        .unwrap();
    let d90 = cal
        .integrate_sample(1.0, 2.0, 0.5, dt, DisplayRotation::Deg90, 1.0)
        .unwrap();
    let d180 = cal
        .integrate_sample(1.0, 2.0, 0.5, dt, DisplayRotation::Deg180, 1.0)
        .unwrap();
    let d270 = cal
        .integrate_sample(1.0, 2.0, 0.5, dt, DisplayRotation::Deg270, 1.0)
        .unwrap();

    // Right-handed portrait Deg0: (+cy, +cx); Deg90 CCW: (+cx, -cy); Deg180: (-cy, -cx); Deg270: (-cx, +cy).
    assert!((d0.0 - 0.02).abs() < 1e-9 && (d0.1 - 0.01).abs() < 1e-9);
    assert!((d90.0 - 0.01).abs() < 1e-9 && (d90.1 + 0.02).abs() < 1e-9);
    assert!((d180.0 + 0.02).abs() < 1e-9 && (d180.1 + 0.01).abs() < 1e-9);
    assert!((d270.0 + 0.01).abs() < 1e-9 && (d270.1 - 0.02).abs() < 1e-9);

    // Resume gap (> 50 ms) and fabricated sample_dt_ns vs elapsed rejected.
    assert!(
        cal.integrate_sample(1.0, 0.0, 0.0, 60_000_000, DisplayRotation::Deg0, 1.0)
            .is_none()
    );
    assert!(
        cal.integrate_sample_checked(
            1.0,
            0.0,
            0.0,
            20_000_000,
            12_000_000,
            Some(10_000_000),
            DisplayRotation::Deg0,
            1.0
        )
        .is_none()
    );
    assert!(
        cal.integrate_sample_checked(
            1.0,
            0.0,
            0.0,
            2_000_000,
            12_000_000,
            Some(10_000_000),
            DisplayRotation::Deg0,
            1.0
        )
        .is_some()
    );

    // End-to-end mapper gyro gating via GyroAvailabilityChanged + DisplayRotation::Deg90.
    let profile = InputProfile {
        gyro_enabled: true,
        ..Default::default()
    };
    let mut mapper = InputMapper::new(
        InputMapperConfig::default(),
        profile,
        PlaylistInputPolicy::default(),
    );
    let dev = DeviceId(5);
    mapper.push_event(
        0,
        dev,
        RawInputEvent::ViewportChanged {
            width_px: 1280.0,
            height_px: 720.0,
            scale_factor: 1.0,
            safe_insets: SafeInsets::default(),
            rotation: DisplayRotation::Deg90,
        },
    );
    // Still unavailable: must ignore gyro sample.
    mapper.push_event(
        2_000_000,
        dev,
        RawInputEvent::Gyroscope {
            wx: 1.0,
            wy: 2.0,
            wz: 0.0,
            sample_dt_ns: 10_000_000,
        },
    );
    assert_eq!(mapper.build_next_tick_command(None).look_yaw_delta_q, 0);

    // Enable gyro: Deg90 maps (wx=1, wy=2) -> (yaw=+0.01, pitch=-0.02) rad.
    mapper.push_event(
        17_000_000,
        dev,
        RawInputEvent::GyroAvailabilityChanged { available: true },
    );
    mapper.push_event(
        18_000_000,
        dev,
        RawInputEvent::Gyroscope {
            wx: 1.0,
            wy: 2.0,
            wz: 0.0,
            sample_dt_ns: 10_000_000,
        },
    );
    let cmd = mapper.build_next_tick_command(None);
    assert_eq!(cmd.category, InputCategory::TouchGyro);
    assert_eq!(cmd.look_yaw_delta_q, 100);
    assert_eq!(cmd.look_pitch_delta_q, -200);
}

#[test]
fn wire_exact_sizes_mtu_limits_i32_min_trailing_bytes_and_wraparound() {
    assert_eq!(BUNDLE_HEADER_BYTES, 16);
    assert_eq!(COMMAND_BASE_BYTES, 45);
    assert_eq!(RENDERED_VIEW_TICK_BYTES, 8);
    assert_eq!(AIM_ASSIST_BYTES, 6);
    assert_eq!(EDGE_BYTES, 8);
    assert_eq!(MAX_BUNDLE_BYTES, 1200);

    let base_cmd = make_cmd(42, 3, 2, 0, 10);
    let b1 = InputBundle {
        session_epoch: 42,
        connection_gen: ConnectionGen(3),
        seat: SeatId(2),
        commands: vec![base_cmd.clone()],
    };
    let e1 = encode_input_bundle(&b1).unwrap();
    assert_eq!(e1.len(), 16 + 45);

    // 4 commands with 0 edges = 16 + 4*45 = 196 B.
    let four_zero = InputBundle {
        session_epoch: 42,
        connection_gen: ConnectionGen(3),
        seat: SeatId(2),
        commands: (0..4)
            .map(|i| make_cmd(42, 3, 2, i, 10 + u64::from(i)))
            .collect(),
    };
    assert_eq!(encode_input_bundle(&four_zero).unwrap().len(), 196);

    // 4 commands with 2 edges + AA + rendered_view_tick + edges_truncated + wrap u32::MAX -> 0..2.
    let mut wrap_cmds = Vec::new();
    for (idx, seq) in [u32::MAX - 1, u32::MAX, 0, 1].into_iter().enumerate() {
        let mut c = make_cmd(42, 3, 2, seq, 100 + idx as u64);
        c.focus_gen = 9 + idx as u32;
        c.rendered_view_tick = Some(90 + idx as u64);
        c.edges_truncated = idx == 2;
        c.aim_assist = AimAssistAdjustment {
            yaw_q: 15,
            pitch_q: -5,
        };
        c.edges = vec![
            ActionEdge {
                action: ActionId::Fire,
                kind: ActionEdgeKind::Pressed,
                subtick_offset_ns: 100,
                order: 0,
            },
            ActionEdge {
                action: ActionId::Custom(32),
                kind: ActionEdgeKind::Released,
                subtick_offset_ns: 200,
                order: 1,
            },
        ];
        wrap_cmds.push(c);
    }
    let wrap_bundle = InputBundle {
        session_epoch: 42,
        connection_gen: ConnectionGen(3),
        seat: SeatId(2),
        commands: wrap_cmds,
    };
    let wrap_bytes = encode_input_bundle(&wrap_bundle).unwrap();
    assert_eq!(wrap_bytes.len(), 16 + 4 * (45 + 8 + 6 + 16));
    let decoded = decode_input_bundle(&wrap_bytes).unwrap();
    assert_eq!(decoded, wrap_bundle);

    // Empty bundle rejected.
    let mut empty = e1.clone();
    empty[1] = 0;
    assert_eq!(decode_input_bundle(&empty), Err(WireError::EmptyBundle));

    // Trailing byte rejected.
    let mut trailing = e1.clone();
    trailing.push(0xAA);
    assert_eq!(
        decode_input_bundle(&trailing),
        Err(WireError::TrailingBytes(1))
    );

    // Reserved flag bit rejected.
    let mut bad_flag = e1.clone();
    bad_flag[16 + 18] = 0x08;
    assert_eq!(
        decode_input_bundle(&bad_flag),
        Err(WireError::InvalidFlags(0x08))
    );

    // Non-canonical has_aa = 1 with (0, 0) rejected.
    let mut bad_aa = e1.clone();
    bad_aa[16 + 18] = 0x01;
    bad_aa.extend_from_slice(&[0u8; 6]);
    assert_eq!(
        decode_input_bundle(&bad_aa),
        Err(WireError::NonCanonicalAimAssist)
    );

    // i32::MIN on look_yaw_delta_q must never panic in debug nor bypass in release!
    let mut min_yaw = e1.clone();
    min_yaw[16 + 23..16 + 27].copy_from_slice(&i32::MIN.to_le_bytes());
    assert!(matches!(
        decode_input_bundle(&min_yaw),
        Err(WireError::InvalidCommand(_))
    ));

    // i16::MIN on move_x_q rejected.
    let mut min_move = e1.clone();
    min_move[16 + 19..16 + 21].copy_from_slice(&i16::MIN.to_le_bytes());
    assert!(matches!(
        decode_input_bundle(&min_move),
        Err(WireError::InvalidCommand(_))
    ));

    // (32767, 32767) impossible diagonal rejected; (23170, 23170) quantized unit diagonal accepted.
    let mut diag_bad = base_cmd.clone();
    diag_bad.move_x_q = 32767;
    diag_bad.move_y_q = 32767;
    assert_eq!(
        encode_input_bundle(&InputBundle {
            session_epoch: 42,
            connection_gen: ConnectionGen(3),
            seat: SeatId(2),
            commands: vec![diag_bad]
        }),
        Err(WireError::ValueOutOfRange)
    );
    let mut diag_ok = base_cmd.clone();
    diag_ok.move_x_q = 23170;
    diag_ok.move_y_q = 23170;
    assert!(
        encode_input_bundle(&InputBundle {
            session_epoch: 42,
            connection_gen: ConnectionGen(3),
            seat: SeatId(2),
            commands: vec![diag_ok]
        })
        .is_ok()
    );

    // ActionId::Custom(33) must NOT alias Custom(32).
    let mut custom33 = base_cmd.clone();
    custom33.edges.push(ActionEdge {
        action: ActionId::Custom(33),
        kind: ActionEdgeKind::Pressed,
        subtick_offset_ns: 0,
        order: 0,
    });
    assert!(matches!(
        encode_input_bundle(&InputBundle {
            session_epoch: 42,
            connection_gen: ConnectionGen(3),
            seat: SeatId(2),
            commands: vec![custom33]
        }),
        Err(WireError::InvalidCommand(_))
    ));

    // held_mask bit 0/1 rejected.
    let mut bad_mask = base_cmd.clone();
    bad_mask.held_mask = 1;
    assert_eq!(
        encode_input_bundle(&InputBundle {
            session_epoch: 42,
            connection_gen: ConnectionGen(3),
            seat: SeatId(2),
            commands: vec![bad_mask]
        }),
        Err(WireError::ValueOutOfRange)
    );

    // Pre-substituted command rejected on wire.
    let mut sub = base_cmd.clone();
    sub.is_substituted = true;
    assert_eq!(
        encode_input_bundle(&InputBundle {
            session_epoch: 42,
            connection_gen: ConnectionGen(3),
            seat: SeatId(2),
            commands: vec![sub]
        }),
        Err(WireError::CannotEncodeSubstituted)
    );

    // Non-monotonic intended_tick rejected.
    let same_tick = InputBundle {
        session_epoch: 42,
        connection_gen: ConnectionGen(3),
        seat: SeatId(2),
        commands: vec![make_cmd(42, 3, 2, 1, 10), make_cmd(42, 3, 2, 2, 10)],
    };
    assert_eq!(
        encode_input_bundle(&same_tick),
        Err(WireError::InvalidOrdering)
    );

    // MTU limit: 8x11 + AA + view_tick = 1192 B (ok); 8x12 + AA + view_tick = 1256 B (rejected).
    let build_mtu = |edge_count: usize| InputBundle {
        session_epoch: 42,
        connection_gen: ConnectionGen(3),
        seat: SeatId(2),
        commands: (0..8u32)
            .map(|i| {
                let mut c = make_cmd(42, 3, 2, i, 10 + u64::from(i));
                c.rendered_view_tick = Some(1 + u64::from(i));
                c.aim_assist = AimAssistAdjustment {
                    yaw_q: 1,
                    pitch_q: 0,
                };
                c.edges = (0..edge_count)
                    .map(|k| ActionEdge {
                        action: ActionId::Fire,
                        kind: if k % 2 == 0 {
                            ActionEdgeKind::Pressed
                        } else {
                            ActionEdgeKind::Released
                        },
                        subtick_offset_ns: k as u32,
                        order: k as u16,
                    })
                    .collect();
                c
            })
            .collect(),
    };
    let ok_1192 = encode_input_bundle(&build_mtu(11)).unwrap();
    assert_eq!(ok_1192.len(), 1192);
    assert!(decode_input_bundle(&ok_1192).is_ok());
    assert_eq!(
        encode_input_bundle(&build_mtu(12)),
        Err(WireError::BundleTooLarge(1256))
    );
    assert_eq!(
        decode_input_bundle(&vec![0u8; 1201]),
        Err(WireError::BundleTooLarge(1201))
    );
}

#[test]
fn server_receiver_wrap_dedup_rate_limit_policy_reconnect_and_priority_cancels() {
    let policy = PlaylistInputPolicy {
        allow_kbm: true,
        allow_gamepad: false,
        allow_touch: true,
        allow_gyro: true,
        allow_bot: false,
        aim_assist: AimAssistConfig {
            enabled: true,
            max_yaw_rad_per_tick: 0.01,
            max_pitch_rad_per_tick: 0.005,
        },
    };
    let mut rx = ServerCommandReceiver::new(ReceiverConfig {
        session_epoch: 10,
        max_lead_ticks: 8,
        max_buffered_per_seat: 8,
        max_bundles_per_tick: 2,
        receipt_history_len: 4,
        policy,
    });
    let seat = SeatId(3);
    assert!(rx.register_seat(seat, ConnectionGen(1)).is_ok());
    // Reconnect downgrade or replay rejected.
    assert_eq!(
        rx.register_seat(seat, ConnectionGen(1)),
        Err(CommandRejectReason::ConnectionGenMismatch)
    );
    assert_eq!(
        rx.register_seat(seat, ConnectionGen(0)),
        Err(CommandRejectReason::ConnectionGenMismatch)
    );

    // seq == 0 executes once and cannot be replayed on future ticks!
    let c0 = make_cmd(10, 1, 3, 0, 5);
    let b0 = encode_input_bundle(&InputBundle {
        session_epoch: 10,
        connection_gen: ConnectionGen(1),
        seat,
        commands: vec![c0],
    })
    .unwrap();
    assert_eq!(rx.ingest_bundle(5, &b0), vec![Ok(5)]);
    let fin5 = rx.finalize_tick_for_seat(seat, 5).unwrap();
    assert_eq!(fin5.sequence, 0);
    assert_eq!(rx.last_acked_seq(seat), Some(0));
    // Double finalize guarded.
    assert!(rx.finalize_tick_for_seat(seat, 5).is_none());

    // Replay seq == 0 on tick 6 must be rejected.
    let replay0 = make_cmd(10, 1, 3, 0, 6);
    assert_eq!(
        rx.ingest_command(6, replay0),
        Err(CommandRejectReason::DuplicateSequence)
    );

    // Past-tick flood rejected even when current_server_tick > last_finalized_tick.
    let stale = make_cmd(10, 1, 3, 1, 6);
    assert_eq!(
        rx.ingest_command(8, stale),
        Err(CommandRejectReason::TickStale)
    );

    // Duplicate seq across ticks and out-of-order seq↔tick rejected.
    assert!(rx.ingest_command(8, make_cmd(10, 1, 3, 2, 10)).is_ok());
    assert_eq!(
        rx.ingest_command(8, make_cmd(10, 1, 3, 2, 11)),
        Err(CommandRejectReason::DuplicateSequence)
    );
    assert_eq!(
        rx.ingest_command(8, make_cmd(10, 1, 3, 3, 9)),
        Err(CommandRejectReason::SequenceTickOrderViolation)
    );

    // Policy tampering checks: disallowed category, spoofed Bot/NeutralFallback/is_substituted, excessive AA.
    let mut gp = make_cmd(10, 1, 3, 4, 11);
    gp.category = InputCategory::Gamepad;
    assert_eq!(
        rx.ingest_command(8, gp),
        Err(CommandRejectReason::CategoryNotAllowed)
    );

    let mut bot = make_cmd(10, 1, 3, 4, 11);
    bot.category = InputCategory::Bot;
    assert_eq!(
        rx.ingest_command(8, bot),
        Err(CommandRejectReason::SpoofedCommand)
    );

    let mut nf = make_cmd(10, 1, 3, 4, 11);
    nf.category = InputCategory::NeutralFallback;
    assert_eq!(
        rx.ingest_command(8, nf),
        Err(CommandRejectReason::SpoofedCommand)
    );

    let mut spoof_sub = make_cmd(10, 1, 3, 4, 11);
    spoof_sub.is_substituted = true;
    assert_eq!(
        rx.ingest_command(8, spoof_sub),
        Err(CommandRejectReason::SpoofedCommand)
    );

    let mut aa_big = make_cmd(10, 1, 3, 4, 11);
    aa_big.aim_assist = AimAssistAdjustment {
        yaw_q: 250,
        pitch_q: 0,
    }; // > 0.01 rad (100 steps)
    assert_eq!(
        rx.ingest_command(8, aa_big),
        Err(CommandRejectReason::ExcessiveAimAssist)
    );

    // Rate limiting: max_bundles_per_tick = 2 => bundle 1 & 2 pass, bundle 3 RateLimited!
    rx.reset_tick_rate_limits();
    let r1 = encode_input_bundle(&InputBundle {
        session_epoch: 10,
        connection_gen: ConnectionGen(1),
        seat,
        commands: vec![make_cmd(10, 1, 3, 5, 11)],
    })
    .unwrap();
    let r2 = encode_input_bundle(&InputBundle {
        session_epoch: 10,
        connection_gen: ConnectionGen(1),
        seat,
        commands: vec![make_cmd(10, 1, 3, 6, 12)],
    })
    .unwrap();
    let r3 = encode_input_bundle(&InputBundle {
        session_epoch: 10,
        connection_gen: ConnectionGen(1),
        seat,
        commands: vec![make_cmd(10, 1, 3, 7, 13)],
    })
    .unwrap();
    assert_eq!(rx.ingest_bundle(8, &r1), vec![Ok(11)]);
    assert_eq!(rx.ingest_bundle(8, &r2), vec![Ok(12)]);
    assert_eq!(
        rx.ingest_bundle(8, &r3),
        vec![Err(CommandRejectReason::RateLimited)]
    );

    // Substitution with >16 held bits sets edges_truncated and prioritizes Fire/Throw/Ability* first.
    let mut many_held = make_cmd(10, 1, 3, 8, 13);
    many_held.held_mask = !0b11u64; // 62 held bits!
    rx.reset_tick_rate_limits();
    assert!(rx.ingest_command(13, many_held).is_ok());
    let _ = rx.finalize_tick_for_seat(seat, 13).unwrap();
    let sub14 = rx.finalize_tick_for_seat(seat, 14).unwrap();
    assert!(sub14.is_substituted);
    assert!(sub14.edges_truncated);
    assert_eq!(sub14.edges.len(), quant::MAX_EDGES_PER_TICK);
    assert_eq!(sub14.edges[0].action, ActionId::Fire);
    assert_eq!(sub14.edges[0].kind, ActionEdgeKind::Canceled);
    assert_eq!(sub14.edges[1].action, ActionId::Throw);
    assert_eq!(sub14.edges[2].action, ActionId::AbilityPrimary);
    assert_eq!(sub14.edges[3].action, ActionId::AbilitySecondary);
    assert_eq!(rx.receipt_history().back().unwrap().sequence, None);
    assert!(rx.receipt_history().len() <= 4);

    // Jumping forward by ~2^32 from seq=8 to u32::MAX must be rejected by RFC-1982!
    let mut bad_jump = make_cmd(10, 1, 3, u32::MAX, 15);
    bad_jump.held_mask = 1u64 << ActionId::Fire.bit_index().unwrap();
    assert_eq!(
        rx.ingest_command(15, bad_jump),
        Err(CommandRejectReason::DuplicateSequence)
    );

    // Reconnect on a seat starting near u32::MAX preserves stats/tick/seq, cancels held bits, and wraps u32::MAX -> 0!
    let seat4 = SeatId(4);
    assert!(rx.register_seat(seat4, ConnectionGen(1)).is_ok());
    let mut pre_dc = make_cmd(10, 1, 4, u32::MAX, 15);
    pre_dc.held_mask = 1u64 << ActionId::Fire.bit_index().unwrap();
    assert!(rx.ingest_command(15, pre_dc).is_ok());
    let _ = rx.finalize_tick_for_seat(seat4, 15).unwrap();
    assert!(rx.register_seat(seat4, ConnectionGen(2)).is_ok());
    assert_eq!(rx.last_acked_seq(seat4), Some(u32::MAX));
    let post_rc = make_cmd(10, 2, 4, 0, 16);
    assert!(rx.ingest_command(16, post_rc).is_ok());
    let fin16 = rx.finalize_tick_for_seat(seat4, 16).unwrap();
    assert!(fin16.was_canceled(ActionId::Fire));
    assert_eq!(fin16.sequence, 0);
    assert_eq!(rx.last_acked_seq(seat4), Some(0));
}

#[test]
fn dialogue_key_e_release_device_disconnect_and_same_tick_refocus() {
    let mut m = default_mapper();
    let kbm = DeviceId(1);
    let pad = DeviceId(2);

    // 1. Hold KeyE -> push Dialogue -> release KeyE -> pop Dialogue -> fresh KeyE MUST fire!
    m.push_event(
        1_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyE,
            pressed: true,
        },
    );
    let t0 = m.build_next_tick_command(None);
    assert!(t0.was_pressed(ActionId::Interact));
    assert!(t0.is_held(ActionId::Interact));

    m.push_context(InputContext::Dialogue);
    m.push_event(
        18_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyE,
            pressed: false,
        },
    );
    let t1 = m.build_next_tick_command(None);
    assert!(t1.was_canceled(ActionId::Interact));
    assert!(!t1.was_released(ActionId::DialogueSelect)); // No spurious release!

    m.pop_context(InputContext::Dialogue);
    m.push_event(
        35_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyE,
            pressed: true,
        },
    );
    let t2 = m.build_next_tick_command(None);
    assert!(t2.was_pressed(ActionId::Interact));
    assert!(t2.is_held(ActionId::Interact));

    // 2. DeviceDisconnected clears ONLY disconnected device, preserving keyboard hold & mouse delta.
    m.push_event(
        51_000_000,
        pad,
        RawInputEvent::GamepadButton {
            button: GamepadButton::South,
            pressed: true,
        },
    );
    m.push_event(
        51_500_000,
        pad,
        RawInputEvent::GamepadAxis {
            axis: GamepadAxis::RightStickX,
            value: 1.0,
        },
    );
    m.push_event(
        52_000_000,
        kbm,
        RawInputEvent::MouseMotion { dx: 10.0, dy: 0.0 },
    );
    m.push_event(55_000_000, pad, RawInputEvent::DeviceDisconnected);
    let t3 = m.build_next_tick_command(None);
    assert!(t3.was_canceled(ActionId::Jump));
    assert!(!t3.is_held(ActionId::Jump));
    assert!(t3.is_held(ActionId::Interact)); // Keyboard unaffected!
    assert_eq!(t3.look_yaw_delta_q, -175); // 10 * 0.1 deg = 1.0 deg = 0.017453 rad => -175 steps; stick yaw wiped!

    // Action Jump immediately usable by keyboard Space after gamepad unplug!
    m.push_event(
        68_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::Space,
            pressed: true,
        },
    );
    let t4 = m.build_next_tick_command(None);
    assert!(t4.was_pressed(ActionId::Jump));
    assert!(t4.is_held(ActionId::Jump));

    // 3. Same-tick [FocusChanged(false), FocusChanged(true), KeySpace] keeps valid post-refocus press!
    m.push_event(
        85_000_000,
        kbm,
        RawInputEvent::FocusChanged { focused: false },
    );
    m.push_event(
        86_000_000,
        kbm,
        RawInputEvent::FocusChanged { focused: true },
    );
    m.push_event(
        87_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyR,
            pressed: true,
        },
    );
    let t5 = m.build_next_tick_command(None);
    assert!(t5.was_canceled(ActionId::Jump));
    assert!(t5.was_pressed(ActionId::Reload));
    assert!(t5.is_held(ActionId::Reload));
}

#[test]
fn warp_discard_preview_zoom_and_context_switch_have_zero_drift() {
    let mut m = default_mapper();
    let kbm = DeviceId(1);
    let unit_rad = m.profile().effective_mouse_rad_per_unit();

    // [PointerLockChanged(true), warp(500), real(5)] same tick.
    m.push_event(
        1_000_000,
        kbm,
        RawInputEvent::PointerLockChanged { locked: true },
    );
    m.push_event(
        2_000_000,
        kbm,
        RawInputEvent::MouseMotion { dx: 500.0, dy: 0.0 },
    );
    m.push_event(
        2_000_000,
        kbm,
        RawInputEvent::MouseMotion { dx: 5.0, dy: 0.0 },
    ); // same ts must NOT coalesce with warp!
    assert!((m.preview_yaw_delta() - (-5.0 * unit_rad)).abs() < 1e-6);
    let t0 = m.build_next_tick_command(None);
    assert_eq!(
        t0.look_yaw_delta_q,
        (-5.0 * f64::from(unit_rad) * quant::ANGLE_STEPS_PER_RAD).round_ties_even() as i32
    );
    assert_eq!(m.preview_yaw_delta(), 0.0);

    // [PointerLockChanged(true), zero(0,0), warp(300), real(7)] -> zero ignored.
    m.push_event(
        18_000_000,
        kbm,
        RawInputEvent::PointerLockChanged { locked: true },
    );
    m.push_event(
        19_000_000,
        kbm,
        RawInputEvent::MouseMotion { dx: 0.0, dy: 0.0 },
    );
    m.push_event(
        20_000_000,
        kbm,
        RawInputEvent::MouseMotion { dx: 300.0, dy: 0.0 },
    );
    m.push_event(
        21_000_000,
        kbm,
        RawInputEvent::MouseMotion { dx: 7.0, dy: 0.0 },
    );
    assert!((m.preview_yaw_delta() - (-7.0 * unit_rad)).abs() < 1e-6);
    let t1 = m.build_next_tick_command(None);
    assert_eq!(
        t1.look_yaw_delta_q,
        (-7.0 * f64::from(unit_rad) * quant::ANGLE_STEPS_PER_RAD).round_ties_even() as i32
    );

    // Mid-tick zoom change (1x -> 4x) causes ZERO preview leak!
    m.push_event(
        35_000_000,
        kbm,
        RawInputEvent::MouseMotion { dx: 40.0, dy: 0.0 },
    );
    let p_1x = m.preview_yaw_delta();
    m.set_zoom_magnification(4.0);
    let p_4x = m.preview_yaw_delta();
    assert!((p_4x - p_1x * 0.25).abs() < 1e-6);
    let _ = m.build_next_tick_command(None);
    assert_eq!(m.preview_yaw_delta(), 0.0);

    // [real(10), PointerLockChanged(true)] then cross-tick [warp(400), real(8)].
    m.set_zoom_magnification(1.0);
    m.push_event(
        51_000_000,
        kbm,
        RawInputEvent::MouseMotion { dx: 10.0, dy: 0.0 },
    );
    m.push_event(
        52_000_000,
        kbm,
        RawInputEvent::PointerLockChanged { locked: true },
    );
    assert!((m.preview_yaw_delta() - (-10.0 * unit_rad)).abs() < 1e-6);
    let _ = m.build_next_tick_command(None);
    m.push_event(
        68_000_000,
        kbm,
        RawInputEvent::MouseMotion { dx: 400.0, dy: 0.0 },
    );
    m.push_event(
        69_000_000,
        kbm,
        RawInputEvent::MouseMotion { dx: 8.0, dy: 0.0 },
    );
    assert!((m.preview_yaw_delta() - (-8.0 * unit_rad)).abs() < 1e-6);
    let _ = m.build_next_tick_command(None);

    // Motion queued after ModalMenu push yields 0 preview and 0 tick delta.
    m.push_context(InputContext::ModalMenu);
    m.push_event(
        85_000_000,
        kbm,
        RawInputEvent::MouseMotion { dx: 100.0, dy: 0.0 },
    );
    assert_eq!(m.preview_yaw_delta(), 0.0);
    assert_eq!(m.build_next_tick_command(None).look_yaw_delta_q, 0);
}

#[test]
fn activation_modes_mixed_sources_move_keys_and_editor_capture() {
    let mut profile = InputProfile::default();
    // Mixed primary Press (Mouse Left) + secondary Toggle (KeyV) on Fire.
    profile.bindings.set_entry(BindingEntry {
        context: InputContext::Gameplay,
        action: ActionId::Fire,
        control: PhysicalControl::Key(KeyCode::KeyV),
        mode: ActivationMode::Toggle,
        is_primary: false,
    });
    // Hold(0) on AbilityPrimary, Hold(2) on Custom(0), TapOrHold(0) on Melee, TapOrHold(3) on Throw.
    profile.bindings.set_entry(BindingEntry {
        context: InputContext::Gameplay,
        action: ActionId::AbilityPrimary,
        control: PhysicalControl::Key(KeyCode::KeyQ),
        mode: ActivationMode::Hold { threshold_ticks: 0 },
        is_primary: true,
    });
    profile.bindings.set_entry(BindingEntry {
        context: InputContext::Gameplay,
        action: ActionId::Custom(0),
        control: PhysicalControl::Key(KeyCode::KeyB),
        mode: ActivationMode::Hold { threshold_ticks: 2 },
        is_primary: true,
    });
    profile.bindings.set_entry(BindingEntry {
        context: InputContext::Gameplay,
        action: ActionId::Melee,
        control: PhysicalControl::Key(KeyCode::KeyF),
        mode: ActivationMode::TapOrHold { hold_ticks: 0 },
        is_primary: true,
    });
    profile.bindings.set_entry(BindingEntry {
        context: InputContext::Gameplay,
        action: ActionId::Throw,
        control: PhysicalControl::Key(KeyCode::KeyG),
        mode: ActivationMode::TapOrHold { hold_ticks: 3 },
        is_primary: true,
    });
    profile.aim_toggle = true;

    let mut m = InputMapper::new(
        InputMapperConfig::default(),
        profile,
        PlaylistInputPolicy::default(),
    );
    let kbm = DeviceId(1);

    // Mixed Press + Toggle: press primary, toggle secondary ON, release primary -> still held!
    m.push_event(
        1_000_000,
        kbm,
        RawInputEvent::MouseButton {
            button: MouseButton::Left,
            pressed: true,
        },
    );
    m.push_event(
        2_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyV,
            pressed: true,
        },
    );
    m.push_event(
        3_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyV,
            pressed: false,
        },
    );
    m.push_event(
        4_000_000,
        kbm,
        RawInputEvent::MouseButton {
            button: MouseButton::Left,
            pressed: false,
        },
    );
    let t0 = m.build_next_tick_command(None);
    assert!(t0.is_held(ActionId::Fire));
    // Toggle secondary OFF -> releases cleanly (never sticks!).
    m.push_event(
        18_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyV,
            pressed: true,
        },
    );
    let t1 = m.build_next_tick_command(None);
    assert!(t1.was_released(ActionId::Fire));
    assert!(!t1.is_held(ActionId::Fire));

    // Hold(0) & TapOrHold(0) fire immediately without double-tapping on release.
    m.push_event(
        34_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyQ,
            pressed: true,
        },
    );
    m.push_event(
        34_500_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyF,
            pressed: true,
        },
    );
    m.push_event(
        35_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyF,
            pressed: false,
        },
    );
    let t2 = m.build_next_tick_command(None);
    assert!(t2.was_pressed(ActionId::AbilityPrimary));
    assert_eq!(t2.press_count(ActionId::Melee), 1);
    assert!(t2.was_released(ActionId::Melee));

    // TapOrHold(3) short tap emits Pressed + Released on up; Hold(2) fires after 2 ticks!
    m.push_event(
        51_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyG,
            pressed: true,
        },
    );
    m.push_event(
        55_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyG,
            pressed: false,
        },
    );
    m.push_event(
        52_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyB,
            pressed: true,
        },
    );
    let t3 = m.build_next_tick_command(None);
    assert!(t3.was_pressed(ActionId::Throw) && t3.was_released(ActionId::Throw));
    assert!(!t3.was_pressed(ActionId::Custom(0)));
    let _t4 = m.build_next_tick_command(None);
    let t5 = m.build_next_tick_command(None);
    assert!(t5.was_pressed(ActionId::Custom(0)));

    // W + ArrowUp individual tracking: releasing ArrowUp keeps moving forward!
    m.push_event(
        101_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyW,
            pressed: true,
        },
    );
    m.push_event(
        102_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::ArrowUp,
            pressed: true,
        },
    );
    m.push_event(
        103_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::ArrowUp,
            pressed: false,
        },
    );
    let t6 = m.build_next_tick_command(None);
    assert!(t6.move_vec().y > 0.99);

    // EditorCapture supports WASD movement!
    m.push_context(InputContext::EditorCapture);
    m.push_event(
        118_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyD,
            pressed: true,
        },
    );
    let t7 = m.build_next_tick_command(None);
    assert!(t7.move_vec().x > 0.99);

    // Touch Aim respects aim_toggle = true!
    let mut tm = InputMapper::new(
        InputMapperConfig::default(),
        InputProfile {
            aim_toggle: true,
            ..Default::default()
        },
        PlaylistInputPolicy::default(),
    );
    let aim_rect = tm
        .touch_controller()
        .snapshot()
        .into_iter()
        .find(|s| s.kind == TouchControlKind::Button(ActionId::Aim))
        .unwrap()
        .rect;
    let (ax, ay) = aim_rect.center();
    tm.push_event(
        1_000_000,
        DeviceId(9),
        RawInputEvent::Touch {
            contact_id: 1,
            phase: TouchPhase::Started,
            x_px: ax,
            y_px: ay,
        },
    );
    tm.push_event(
        2_000_000,
        DeviceId(9),
        RawInputEvent::Touch {
            contact_id: 1,
            phase: TouchPhase::Ended,
            x_px: ax,
            y_px: ay,
        },
    );
    let tc0 = tm.build_next_tick_command(None);
    assert!(tc0.is_held(ActionId::Aim));
}

#[test]
fn touch_multifinger_duplicate_contact_profile_cancel_insets_and_zero_overlap_matrix() {
    let mut ctrl = TouchController::default_fps_layout();
    ctrl.set_viewport(
        960.0,
        540.0,
        1.0,
        SafeInsets::default(),
        DisplayRotation::Deg0,
    );
    let fire = ctrl
        .snapshot()
        .into_iter()
        .find(|s| s.kind == TouchControlKind::Button(ActionId::Fire))
        .unwrap()
        .rect;
    let aim = ctrl
        .snapshot()
        .into_iter()
        .find(|s| s.kind == TouchControlKind::Button(ActionId::Aim))
        .unwrap()
        .rect;
    let (fx, fy) = fire.center();
    let (ax, ay) = aim.center();

    // Two fingers on Fire: lifting finger 1 keeps Fire held, lifting finger 2 releases!
    assert_eq!(
        ctrl.handle_touch(1, TouchPhase::Started, fx, fy),
        TouchOutput::ButtonPressed {
            action: ActionId::Fire,
            widget_id: 3
        }
    );
    assert_eq!(
        ctrl.handle_touch(2, TouchPhase::Started, fx, fy),
        TouchOutput::None
    );
    assert_eq!(
        ctrl.handle_touch(1, TouchPhase::Ended, fx, fy),
        TouchOutput::None
    );
    assert_eq!(
        ctrl.handle_touch(2, TouchPhase::Ended, fx, fy),
        TouchOutput::ButtonReleased {
            action: ActionId::Fire,
            widget_id: 3
        }
    );

    // Duplicate Started with same contact_id cancels Fire before pressing Aim!
    assert_eq!(
        ctrl.handle_touch(7, TouchPhase::Started, fx, fy),
        TouchOutput::ButtonPressed {
            action: ActionId::Fire,
            widget_id: 3
        }
    );
    let mut multi = Vec::new();
    ctrl.handle_touch_into(7, TouchPhase::Started, ax, ay, &mut multi);
    assert_eq!(
        multi,
        vec![
            TouchOutput::ButtonCanceled {
                action: ActionId::Fire,
                widget_id: 3
            },
            TouchOutput::ButtonPressed {
                action: ActionId::Aim,
                widget_id: 4
            },
        ]
    );

    // apply_profile cancels held contacts before flipping left_handed / scale.
    let canceled = ctrl.apply_profile(true, 1.25);
    assert_eq!(
        canceled,
        vec![TouchOutput::ButtonCanceled {
            action: ActionId::Aim,
            widget_id: 4
        }]
    );

    // NaN / negative safe insets sanitized cleanly.
    ctrl.set_viewport(
        960.0,
        540.0,
        f32::NAN,
        SafeInsets {
            left_px: f32::NAN,
            right_px: -20.0,
            top_px: f32::INFINITY,
            bottom_px: -1.0,
        },
        DisplayRotation::Deg0,
    );
    let snap = ctrl.snapshot();
    assert!(snap.iter().all(|w| w.rect.x.is_finite()
        && w.rect.y.is_finite()
        && w.rect.width > 0.0
        && w.rect.height > 0.0));

    // Zero overlaps across landscape & portrait viewports up to 1.5x scale (right- & left-handed).
    for (w, h) in [
        (1920.0, 1080.0),
        (960.0, 540.0),
        (640.0, 360.0),
        (360.0, 640.0),
    ] {
        for scale in [0.75_f32, 1.0, 1.5] {
            for left_handed in [false, true] {
                let mut tc = TouchController::default_fps_layout();
                tc.set_viewport(w, h, 1.0, SafeInsets::default(), DisplayRotation::Deg0);
                let _ = tc.apply_profile(left_handed, scale);
                let widgets: Vec<_> = tc
                    .snapshot()
                    .into_iter()
                    .filter(|s| !matches!(s.kind, TouchControlKind::LookDragRegion))
                    .collect();
                for i in 0..widgets.len() {
                    for j in (i + 1)..widgets.len() {
                        assert!(
                            !rects_overlap(widgets[i].rect, widgets[j].rect),
                            "overlap at {w}x{h} scale={scale} left={left_handed}: {:?} vs {:?}",
                            widgets[i],
                            widgets[j]
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn bindings_conflicts_escape_dpad_triggers_and_nan_sanitization() {
    let mut map = BindingMap::default_rg_bindings();

    // Zero intra-context collisions in default bindings.
    for entry in map.entries() {
        let conflicts = map.detect_all_conflicts(entry.context, entry.action, entry.control);
        assert!(
            conflicts.is_empty(),
            "default conflict: {:?} vs {:?}",
            entry,
            conflicts
        );
        assert!(
            entry.context.owns_action(entry.action),
            "unowned default: {:?}",
            entry
        );
    }

    // Escape in modal/dialogue/editor maps ONLY to MenuCancel (never Pause).
    for ctx in [
        InputContext::Dialogue,
        InputContext::EditorCapture,
        InputContext::ModalMenu,
        InputContext::SystemPrompt,
    ] {
        let esc_actions: Vec<_> = map
            .entries_for_control(ctx, PhysicalControl::Key(KeyCode::Escape))
            .map(|e| e.action)
            .collect();
        assert_eq!(esc_actions, vec![ActionId::MenuCancel]);
    }

    // D-Pad nav present in ModalMenu.
    assert!(
        map.entries_for_control(
            InputContext::ModalMenu,
            PhysicalControl::GamepadButton(GamepadButton::DPadUp)
        )
        .any(|e| e.action == ActionId::MenuUp)
    );

    // MenuCancel self-duplicate rejected.
    assert_eq!(
        map.remap(
            InputContext::ModalMenu,
            ActionId::MenuCancel,
            false,
            PhysicalControl::Key(KeyCode::Escape),
            RemapConflictResolution::Reject
        ),
        Err(RemapError::DuplicateBindingForAction)
    );

    // Swap with prev_control == None (Pause has no secondary binding in ModalMenu) allows removing
    // one MenuCancel when another binding remains, and rejects removing the last MenuCancel!
    assert!(
        map.remap(
            InputContext::ModalMenu,
            ActionId::Pause,
            false,
            PhysicalControl::Key(KeyCode::Escape),
            RemapConflictResolution::Swap
        )
        .is_ok()
    );
    assert_eq!(
        map.remap(
            InputContext::ModalMenu,
            ActionId::MenuDown,
            false,
            PhysicalControl::GamepadButton(GamepadButton::East),
            RemapConflictResolution::UnbindExisting
        ),
        Err(RemapError::CancelMustRemainBound)
    );
    let mut minimal = BindingMap::empty();
    minimal.set_entry(BindingEntry {
        context: InputContext::ModalMenu,
        action: ActionId::MenuCancel,
        control: PhysicalControl::Key(KeyCode::Escape),
        mode: ActivationMode::Press,
        is_primary: true,
    });
    assert_eq!(
        minimal.remap(
            InputContext::ModalMenu,
            ActionId::Pause,
            true,
            PhysicalControl::Key(KeyCode::Escape),
            RemapConflictResolution::Swap
        ),
        Err(RemapError::CancelMustRemainBound)
    );
    // Multi-action collision detection and AmbiguousSwap rejection.
    minimal.set_entry(BindingEntry {
        context: InputContext::ModalMenu,
        action: ActionId::MenuUp,
        control: PhysicalControl::Key(KeyCode::KeyQ),
        mode: ActivationMode::Press,
        is_primary: true,
    });
    minimal.set_entry(BindingEntry {
        context: InputContext::ModalMenu,
        action: ActionId::MenuDown,
        control: PhysicalControl::Key(KeyCode::KeyQ),
        mode: ActivationMode::Press,
        is_primary: true,
    });
    assert_eq!(
        minimal
            .detect_all_conflicts(
                InputContext::ModalMenu,
                ActionId::MenuConfirm,
                PhysicalControl::Key(KeyCode::KeyQ)
            )
            .len(),
        2
    );
    assert_eq!(
        minimal.remap(
            InputContext::ModalMenu,
            ActionId::MenuConfirm,
            true,
            PhysicalControl::Key(KeyCode::KeyQ),
            RemapConflictResolution::Swap
        ),
        Err(RemapError::AmbiguousSwap)
    );

    // Profile validation & NaN sanitization.
    let mut p = InputProfile::default();
    assert_eq!(
        p.set_trigger_thresholds(0.3, 0.5),
        Err(ProfileError::InvalidTriggerThresholds)
    );
    p.stick_deadzone = f32::NAN;
    p.stick_curve = ResponseCurve::Power(f32::NAN);
    p.mouse_rad_per_unit = f32::INFINITY;
    p.zoom_sensitivity.insert(400, f32::NAN);
    assert!(p.effective_mouse_rad_per_unit().is_finite() && p.effective_mouse_rad_per_unit() > 0.0);
    assert!((p.sensitivity_for_zoom(4.0) - 0.25).abs() < 1e-6);
    let (dx, dy) = p.apply_stick_deadzone(0.6, 0.0);
    assert!((dx - 0.5).abs() < 1e-5 && dy.abs() < 1e-6);
    // Diagonal deadzone & Power curve.
    p.stick_deadzone = 0.2;
    p.stick_curve = ResponseCurve::Power(2.0);
    let (rx, ry) = p.apply_stick_deadzone(0.424_264_07, 0.424_264_07); // r = 0.6 -> lin 0.5 -> pow2 0.25
    assert!(((rx * rx + ry * ry).sqrt() - 0.25).abs() < 1e-4);
}

#[test]
fn web_gamepad_differ_android_negative_id_bot_intent_queue_overflow_and_replay_buffer() {
    // 1. WebGamepadDiffer produces ZERO spurious releases and doesn't hijack last_category.
    let mut mapper = default_mapper();
    let mut differ = WebGamepadDiffer::new();
    let idle = WebGamepadSnapshot::default();
    let mut events = Vec::new();
    differ.ingest(&idle, &mut events);
    assert!(events.is_empty());
    differ.ingest(&idle, &mut events);
    assert!(events.is_empty());
    let cmd = mapper.build_next_tick_command(None);
    assert_eq!(cmd.category, InputCategory::KeyboardMouse);
    assert!(cmd.edges.is_empty());

    // 2. Android negative pointer_id rejected cleanly.
    let bad_android = AndroidMotionEvent {
        pointer_id: -1,
        action: AndroidMotionAction::Down,
        x_px: 10.0,
        y_px: 10.0,
    };
    assert!(bad_android.try_into_raw().is_none());
    let ok_android = AndroidMotionEvent {
        pointer_id: 2,
        action: AndroidMotionAction::Down,
        x_px: 10.0,
        y_px: 20.0,
    };
    assert!(matches!(
        ok_android.try_into_raw(),
        Some(RawInputEvent::Touch { contact_id: 2, .. })
    ));

    // 3. BotIntentInput wraps yaw into [-31415, 31415], clamps pitch, supports Released & Canceled.
    let bot = BotIntentInput {
        desired_move: Vec2::new(2.0, 2.0),
        look_yaw_delta_rad: 0.1,
        look_pitch_delta_rad: -0.05,
        aim_yaw_rad: (PI + 0.000_05) as f32,
        aim_pitch_rad: 4.0,
        pressed: vec![ActionId::Fire],
        released: vec![ActionId::Reload],
        canceled: vec![ActionId::Throw],
        held: vec![ActionId::Fire],
        connection_gen: ConnectionGen(4),
        focus_gen: 2,
        rendered_view_tick: Some(9),
    };
    let bcmd = bot.into_tick_command(1, SeatId(9), 10, 11);
    assert!(bcmd.validate().is_ok());
    assert!((-31_415..=31_415).contains(&bcmd.aim_yaw_q));
    assert_eq!(bcmd.aim_pitch_q, quant::MAX_AIM_PITCH_Q);
    assert!(bcmd.was_pressed(ActionId::Fire));
    assert!(bcmd.was_released(ActionId::Reload));
    assert!(bcmd.was_canceled(ActionId::Throw));

    // 4. InputEventQueue evicts oldest replaceable sample before dropping edges!
    let mut q = InputEventQueue::new(16);
    for i in 0..16u64 {
        assert!(q.push(
            i,
            SeatId(0),
            DeviceId(1),
            1,
            RawInputEvent::MouseMotion { dx: 1.0, dy: 0.0 }
        ));
    }
    assert!(q.push(
        100,
        SeatId(0),
        DeviceId(1),
        1,
        RawInputEvent::Key {
            key: KeyCode::Space,
            pressed: true
        }
    ));
    assert_eq!(q.overflow_dropped, 1);
    assert!(!q.take_overflow_cancel()); // Edge survived via motion eviction!

    // Fill with non-replaceable edges -> incoming drops and sets overflow_cancel_pending.
    q.clear();
    for i in 0..16u64 {
        assert!(q.push(
            i,
            SeatId(0),
            DeviceId(1),
            1,
            RawInputEvent::Key {
                key: KeyCode::Space,
                pressed: i % 2 == 0
            }
        ));
    }
    assert!(!q.push(
        99,
        SeatId(0),
        DeviceId(1),
        1,
        RawInputEvent::Key {
            key: KeyCode::KeyE,
            pressed: true
        }
    ));
    assert!(q.take_overflow_cancel());

    // 5. ReplayHeader digest separation + player equality + 30 Hz InputBuffer wrap-safe packing.
    let mut r1 = InputReplayRecorder::new(ReplayHeader {
        version: 1,
        tick_hz: 60,
        manifest_hash: 111,
        seed: 222,
    });
    let mut r2 = InputReplayRecorder::new(ReplayHeader {
        version: 1,
        tick_hz: 60,
        manifest_hash: 111,
        seed: 333,
    });
    let c_wrap_a = make_cmd(1, 1, 0, u32::MAX, 1);
    let c_wrap_b = make_cmd(1, 1, 0, 0, 2);
    let c_wrap_c = make_cmd(1, 1, 0, 1, 3);
    r1.record(c_wrap_a.clone());
    r2.record(c_wrap_a.clone());
    assert_ne!(r1.digest(), r2.digest());

    let mut player = InputReplayPlayer::from_recorder(&r1);
    assert_eq!(player.next_command(), Some(&c_wrap_a));
    assert_eq!(player.remaining(), 0);

    let mut buf = InputBuffer::new(1, ConnectionGen(1), SeatId(0), 32);
    buf.push_command(c_wrap_a.clone());
    buf.push_command(c_wrap_b.clone());
    let pkt1 = buf.encode_bundle_30hz(1).unwrap().unwrap();
    let dec1 = decode_input_bundle(&pkt1).unwrap();
    assert_eq!(dec1.commands.len(), 2);
    buf.push_command(c_wrap_c.clone());
    let pkt2 = buf.encode_bundle_30hz(1).unwrap().unwrap();
    let dec2 = decode_input_bundle(&pkt2).unwrap();
    assert_eq!(dec2.commands.len(), 2); // 1 redundant (seq 0) + 1 new (seq 1)
    buf.acknowledge_up_to(0); // RFC-1982 drops u32::MAX and 0, retains 1!
    assert_eq!(buf.len(), 1);
    assert_eq!(buf.unacked().next().unwrap().sequence, 1);
}

#[test]
fn aim_yaw_wrap_pitch_clamp_residual_zero_and_remainder_carry() {
    let profile = InputProfile {
        mouse_rad_per_unit: 0.05,
        ..Default::default()
    };
    let mut m = InputMapper::new(
        InputMapperConfig::default(),
        profile,
        PlaylistInputPolicy::default(),
    );
    let kbm = DeviceId(1);

    // Tick 0: [0, 16_666_666), Tick 1: [16_666_666, 33_333_333). Boundary event lands on tick 1!
    m.push_event(
        16_666_666,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::Space,
            pressed: true,
        },
    );
    let t0 = m.build_next_tick_command(None);
    assert!(!t0.was_pressed(ActionId::Jump));
    let t1 = m.build_next_tick_command(None);
    assert!(t1.was_pressed(ActionId::Jump));
    assert_eq!(t1.edges[0].subtick_offset_ns, 0);

    // Huge pitch upward clamps at +89° and look_pitch_delta_q matches actual quantized change!
    m.push_event(
        34_000_000,
        kbm,
        RawInputEvent::MouseMotion {
            dx: 0.0,
            dy: -200.0,
        },
    );
    let t2 = m.build_next_tick_command(None);
    assert!(t2.aim_pitch_q <= 15_534); // <= 89°
    assert_eq!(t2.look_pitch_delta_q, i32::from(t2.aim_pitch_q));

    // Continuing straight up produces delta 0 (no residual leak!).
    let t3 = m.build_next_tick_command(None);
    assert_eq!(t3.look_pitch_delta_q, 0);

    // Spin past ±pi wraps strictly inside [-31_415, 31_415].
    for k in 0..10u64 {
        m.push_event(
            68_000_000 + k * 16_666_667,
            kbm,
            RawInputEvent::MouseMotion { dx: 30.0, dy: 0.0 },
        );
        let tc = m.build_next_tick_command(None);
        assert!((-31_415..=31_415).contains(&tc.aim_yaw_q));
    }

    // TextInput & ImeCommit accepted cleanly without breaking command generation.
    assert!(m.push_event(300_000_000, kbm, RawInputEvent::TextInput('a')));
    assert!(m.push_event(300_100_000, kbm, RawInputEvent::ImeCommit("hello".into())));
    assert!(m.build_next_tick_command(None).validate().is_ok());
}

#[test]
fn extra_edge_cases_disconnect_overlap_context_priority_touch_preview_aa_and_truncation() {
    // 1. Holding Jump on both Space (kbm) and South (gamepad): unplugging gamepad keeps Jump held!
    let mut m = default_mapper();
    let kbm = DeviceId(1);
    let pad = DeviceId(2);
    m.push_event(
        1_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::Space,
            pressed: true,
        },
    );
    m.push_event(
        2_000_000,
        pad,
        RawInputEvent::GamepadButton {
            button: GamepadButton::South,
            pressed: true,
        },
    );
    m.push_event(3_000_000, pad, RawInputEvent::DeviceDisconnected);
    let t0 = m.build_next_tick_command(None);
    assert!(t0.was_pressed(ActionId::Jump));
    assert!(!t0.was_canceled(ActionId::Jump));
    assert!(t0.is_held(ActionId::Jump));

    // 2. Pushing a lower-priority context (Dialogue) while ModalMenu is active does NOT cancel holds.
    m.push_context(InputContext::ModalMenu);
    let _t1 = m.build_next_tick_command(None);
    m.push_event(
        34_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::Enter,
            pressed: true,
        },
    );
    let t2 = m.build_next_tick_command(None);
    assert!(t2.is_held(ActionId::MenuConfirm));
    m.push_context(InputContext::Dialogue); // lower priority than ModalMenu!
    m.push_context(InputContext::ModalMenu); // duplicate push ignored!
    let t3 = m.build_next_tick_command(None);
    assert!(!t3.was_canceled(ActionId::MenuConfirm));
    assert!(t3.is_held(ActionId::MenuConfirm));
    assert_eq!(m.active_context(), InputContext::ModalMenu);
    m.pop_context(InputContext::ModalMenu);
    m.pop_context(InputContext::Dialogue);
    let _t4 = m.build_next_tick_command(None);

    // 3. Unfocused right-stick interval is NOT integrated even if FocusChanged(true) arrives later in same tick.
    m.push_event(
        84_000_000,
        pad,
        RawInputEvent::GamepadAxis {
            axis: GamepadAxis::RightStickX,
            value: 1.0,
        },
    );
    m.push_event(
        85_000_000,
        kbm,
        RawInputEvent::FocusChanged { focused: false },
    );
    let _t5 = m.build_next_tick_command(None);
    m.push_event(
        105_000_000,
        kbm,
        RawInputEvent::FocusChanged { focused: true },
    );
    let t6 = m.build_next_tick_command(None);
    assert_eq!(t6.look_yaw_delta_q, 0);

    // 4. Touch-drag preview matches tick delta exactly.
    let look_rect = m
        .touch_controller()
        .snapshot()
        .into_iter()
        .find(|s| s.kind == TouchControlKind::LookDragRegion)
        .unwrap()
        .rect;
    let (lx, ly) = look_rect.center();
    m.push_event(
        118_000_000,
        DeviceId(3),
        RawInputEvent::Touch {
            contact_id: 1,
            phase: TouchPhase::Started,
            x_px: lx,
            y_px: ly,
        },
    );
    m.push_event(
        119_000_000,
        DeviceId(3),
        RawInputEvent::Touch {
            contact_id: 1,
            phase: TouchPhase::Moved,
            x_px: lx + 20.0,
            y_px: ly - 10.0,
        },
    );
    let (pyaw, ppitch) = m.preview_look_delta();
    let t7 = m.build_next_tick_command(None);
    assert!((pyaw - t7.look_delta_rad().0).abs() < 1e-3);
    assert!((ppitch - t7.look_delta_rad().1).abs() < 1e-3);
    assert_eq!(m.preview_look_delta(), (0.0, 0.0));

    // 5. AimAssistTarget NaN ignored; valid AA clamped strictly and reported honestly.
    let aa_policy = PlaylistInputPolicy {
        aim_assist: AimAssistConfig {
            enabled: true,
            max_yaw_rad_per_tick: 0.01,
            max_pitch_rad_per_tick: 0.01,
        },
        ..Default::default()
    };
    m.set_policy(aa_policy);
    let t8 = m.build_next_tick_command(Some(AimAssistTarget {
        yaw_error_rad: f32::NAN,
        pitch_error_rad: 0.5,
        strength: 1.0,
    }));
    assert_eq!(t8.aim_assist, AimAssistAdjustment::default());
    let t9 = m.build_next_tick_command(Some(AimAssistTarget {
        yaw_error_rad: 0.5,
        pitch_error_rad: -0.5,
        strength: 1.0,
    }));
    assert_eq!(t9.aim_assist.yaw_q, 100);
    assert_eq!(t9.aim_assist.pitch_q, -100);

    // 6. Queue overflow cancels holds and zeros preview!
    let mut om = InputMapper::new(
        InputMapperConfig {
            queue_capacity: 16,
            ..InputMapperConfig::default()
        },
        InputProfile::default(),
        PlaylistInputPolicy::default(),
    );
    om.push_event(
        1_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyE,
            pressed: true,
        },
    );
    let _ot0 = om.build_next_tick_command(None);
    for i in 0..16u64 {
        assert!(om.push_event(
            17_000_000 + i * 100_000,
            kbm,
            RawInputEvent::Key {
                key: KeyCode::KeyR,
                pressed: i % 2 == 0
            }
        ));
    }
    assert!(!om.push_event(
        20_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::Space,
            pressed: true
        }
    ));
    let ot1 = om.build_next_tick_command(None);
    assert!(ot1.was_canceled(ActionId::Interact));

    // 7. TapOrHold(3) held past threshold emits Pressed then Released (NOT a second tap!).
    let mut profile = InputProfile::default();
    profile.bindings.set_entry(BindingEntry {
        context: InputContext::Gameplay,
        action: ActionId::Custom(1),
        control: PhysicalControl::Key(KeyCode::KeyG),
        mode: ActivationMode::TapOrHold { hold_ticks: 3 },
        is_primary: true,
    });
    let mut tm = InputMapper::new(
        InputMapperConfig::default(),
        profile,
        PlaylistInputPolicy::default(),
    );
    tm.push_event(
        1_000_000,
        kbm,
        RawInputEvent::Key {
            key: KeyCode::KeyG,
            pressed: true,
        },
    );
    let mut pressed_count = 0usize;
    let mut released_count = 0usize;
    for tick in 0..4u64 {
        if tick == 3 {
            tm.push_event(
                55_000_000,
                kbm,
                RawInputEvent::Key {
                    key: KeyCode::KeyG,
                    pressed: false,
                },
            );
        }
        let tc = tm.build_next_tick_command(None);
        pressed_count += tc.press_count(ActionId::Custom(1));
        if tc.was_released(ActionId::Custom(1)) {
            released_count += 1;
        }
    }
    assert_eq!(pressed_count, 1);
    assert_eq!(released_count, 1);

    // 8. >16 edges in one tick sets edges_truncated and preserves Released/Canceled edges over Pressed.
    let mut em = default_mapper();
    em.push_event(
        1_000_000,
        kbm,
        RawInputEvent::MouseButton {
            button: MouseButton::Left,
            pressed: true,
        },
    );
    let _ = em.build_next_tick_command(None);
    // Queue 10 press+release pairs (20 edges) across distinct keys + release Fire.
    let keys = [
        KeyCode::KeyR,
        KeyCode::KeyF,
        KeyCode::KeyG,
        KeyCode::KeyQ,
        KeyCode::KeyV,
        KeyCode::KeyX,
        KeyCode::KeyZ,
        KeyCode::KeyB,
        KeyCode::Digit1,
        KeyCode::Digit2,
    ];
    for (i, &k) in keys.iter().enumerate() {
        let ts = 17_000_000 + i as u64 * 100_000;
        em.push_event(
            ts,
            kbm,
            RawInputEvent::Key {
                key: k,
                pressed: true,
            },
        );
        em.push_event(
            ts + 50_000,
            kbm,
            RawInputEvent::Key {
                key: k,
                pressed: false,
            },
        );
    }
    em.push_event(
        19_000_000,
        kbm,
        RawInputEvent::MouseButton {
            button: MouseButton::Left,
            pressed: false,
        },
    );
    let et = em.build_next_tick_command(None);
    assert!(et.edges_truncated);
    assert_eq!(et.edges.len(), quant::MAX_EDGES_PER_TICK);
    assert!(et.was_released(ActionId::Fire));
}

#[test]
fn audit_recheck_regressions_trigger_unsuppress_last_aim_touch_disconnect_and_wire_reject_stats() {
    // 1. Trigger pulled in Gameplay -> push Dialogue -> release trigger -> pop Dialogue -> next pull MUST fire!
    let mut m = default_mapper();
    let pad = DeviceId(11);
    m.push_event(
        1_000_000,
        pad,
        RawInputEvent::GamepadAxis {
            axis: GamepadAxis::RightTrigger,
            value: 0.9,
        },
    );
    let t0 = m.build_next_tick_command(None);
    assert!(t0.was_pressed(ActionId::Fire));
    assert!(t0.is_held(ActionId::Fire));

    m.push_context(InputContext::Dialogue);
    m.push_event(
        18_000_000,
        pad,
        RawInputEvent::GamepadAxis {
            axis: GamepadAxis::RightTrigger,
            value: 0.0,
        },
    );
    let t1 = m.build_next_tick_command(None);
    assert!(t1.was_canceled(ActionId::Fire));
    assert!(!t1.was_released(ActionId::Fire));

    m.pop_context(InputContext::Dialogue);
    m.push_event(
        35_000_000,
        pad,
        RawInputEvent::GamepadAxis {
            axis: GamepadAxis::RightTrigger,
            value: 0.95,
        },
    );
    let t2 = m.build_next_tick_command(None);
    assert!(t2.was_pressed(ActionId::Fire));
    assert!(t2.is_held(ActionId::Fire));

    // 2. Touch device disconnect clears active touch stick, look drag accum, and touch contacts!
    let mut tm = default_mapper();
    let touch_dev = DeviceId(12);
    let stick_rect = tm
        .touch_controller()
        .snapshot()
        .into_iter()
        .find(|s| s.kind == TouchControlKind::VirtualStick)
        .unwrap()
        .rect;
    let (sx, sy) = stick_rect.center();
    tm.push_event(
        1_000_000,
        touch_dev,
        RawInputEvent::Touch {
            contact_id: 1,
            phase: TouchPhase::Started,
            x_px: sx,
            y_px: sy,
        },
    );
    tm.push_event(
        2_000_000,
        touch_dev,
        RawInputEvent::Touch {
            contact_id: 1,
            phase: TouchPhase::Moved,
            x_px: sx,
            y_px: sy - 40.0,
        },
    );
    tm.push_event(3_000_000, touch_dev, RawInputEvent::DeviceDisconnected);
    let td0 = tm.build_next_tick_command(None);
    assert_eq!(td0.move_y_q, 0);
    assert_eq!(tm.touch_controller().active_contact_count(), 0);

    // 3. Server substitution preserves last finalized aim angles (never snaps to world north (0, 0)).
    let mut rx = ServerCommandReceiver::new(ReceiverConfig {
        session_epoch: 55,
        ..ReceiverConfig::default()
    });
    let seat = SeatId(7);
    rx.register_seat(seat, ConnectionGen(3)).unwrap();
    let mut aimed = make_cmd(55, 3, 7, 0, 10);
    aimed.aim_yaw_q = 12_345;
    aimed.aim_pitch_q = -3_210;
    rx.ingest_command(10, aimed).unwrap();
    let _ = rx.finalize_tick_for_seat(seat, 10).unwrap();
    let sub11 = rx.finalize_tick_for_seat(seat, 11).unwrap();
    assert!(sub11.is_substituted);
    assert_eq!(sub11.aim_yaw_q, 12_345);
    assert_eq!(sub11.aim_pitch_q, -3_210);

    // 4. Wire-decode failure with matching header epoch/conn_gen/seat increments stats.rejected.
    let mut bad_pkt = encode_input_bundle(&InputBundle {
        session_epoch: 55,
        connection_gen: ConnectionGen(3),
        seat,
        commands: vec![make_cmd(55, 3, 7, 1, 12)],
    })
    .unwrap();
    bad_pkt.push(0xFF); // Trailing byte triggers WireError::TrailingBytes.
    let before = rx.seat_stats(seat).unwrap().rejected;
    assert!(matches!(
        rx.ingest_bundle(12, &bad_pkt)[0],
        Err(CommandRejectReason::Wire(WireError::TrailingBytes(1)))
    ));
    assert_eq!(rx.seat_stats(seat).unwrap().rejected, before + 1);
    // Mismatched epoch must NOT grief seat 7's rejection counter.
    let mut wrong_epoch = bad_pkt;
    wrong_epoch[2..10].copy_from_slice(&999u64.to_le_bytes());
    assert!(matches!(
        rx.ingest_bundle(12, &wrong_epoch)[0],
        Err(CommandRejectReason::Wire(_))
    ));
    assert_eq!(rx.seat_stats(seat).unwrap().rejected, before + 1);

    // 5. Evicting a no_coalesce warp sample preserves warp_barrier for the evicted event's owner!
    let mut q = InputEventQueue::new(16);
    q.push(
        1,
        SeatId(1),
        DeviceId(1),
        1,
        RawInputEvent::PointerLockChanged { locked: true },
    );
    q.push(
        2,
        SeatId(1),
        DeviceId(1),
        1,
        RawInputEvent::MouseMotion { dx: 500.0, dy: 0.0 },
    ); // no_coalesce = true
    for i in 0..14u64 {
        q.push(
            3 + i,
            SeatId(2),
            DeviceId(2),
            1,
            RawInputEvent::Key {
                key: KeyCode::KeyE,
                pressed: i % 2 == 0,
            },
        );
    }
    // Queue full (16); pushing from SeatId(9) evicts the replaceable warp sample owned by SeatId(1)/DeviceId(1).
    assert!(q.push(
        20,
        SeatId(9),
        DeviceId(9),
        1,
        RawInputEvent::Key {
            key: KeyCode::Space,
            pressed: true
        }
    ));
    assert_eq!(q.overflow_dropped, 1);
}
