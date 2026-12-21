//! Acceptance tests for `rg-input` covering `docs/logic/04-input.md` and `docs/logic/09-multiplayer.md`.

use rg_contracts::{
    quant, ActionEdgeKind, ActionId, ConnectionGen, SeatId, Tick, Vec2, WorldEpoch,
};
use rg_input::{
    decode_input_bundle, encode_input_bundle, ActivationMode, AimAssistConfig, AimAssistTarget,
    AndroidMotionAction, AndroidMotionEvent, BindingMap, BotIntentInput, CommandRejectReason,
    DeviceId, DisplayRotation, GamepadAxis, GamepadButton, InputBundle, InputContext, InputMapper,
    InputMapperConfig, InputProfile, InputReplayPlayer, InputReplayRecorder, KeyCode, MouseButton,
    PhysicalControl, PlaylistInputPolicy, RawInputEvent, ReceiverConfig, RemapConflictResolution,
    RemapError, ResponseCurve, SafeInsets, ServerCommandReceiver, TouchPhase, WebGamepadSnapshot,
    WireError,
};

fn default_mapper() -> InputMapper {
    InputMapper::new(InputMapperConfig::default(), InputProfile::default(), 0)
}

#[test]
fn short_tap_between_frames_produces_exact_one_press_and_release() {
    // docs/logic/04-input.md §04.4: Press Jump at 4 ms, release at 9 ms.
    let mut m = default_mapper();
    m.push_event(
        4_000_000,
        DeviceId(1),
        RawInputEvent::Key {
            code: KeyCode::Space,
            pressed: true,
            is_os_repeat: false,
        },
    );
    m.push_event(
        9_000_000,
        DeviceId(1),
        RawInputEvent::Key {
            code: KeyCode::Space,
            pressed: false,
            is_os_repeat: false,
        },
    );

    let cmd0 = m.build_next_tick_command(Tick(0));
    assert_eq!(cmd0.press_count(ActionId::Jump), 1);
    assert!(cmd0.was_released(ActionId::Jump));
    assert!(!cmd0.is_held(ActionId::Jump));

    // Three catch-up ticks add zero extra presses.
    for t in 1..=3 {
        let cmd = m.build_next_tick_command(Tick(t));
        assert_eq!(cmd.press_count(ActionId::Jump), 0);
        assert!(!cmd.is_held(ActionId::Jump));
    }
}

#[test]
fn half_open_tick_window_places_boundary_event_in_next_tick() {
    let mut m = default_mapper();
    // Exact boundary for 60 Hz tick 0 is 16_666_667 ns (1_000_000_000 / 60 = 16_666_666 rem 40 -> +1 on 3rd tick, so tick 0 ends at 16_666_666).
    let tick0_end = 16_666_666;
    m.push_event(
        tick0_end,
        DeviceId(1),
        RawInputEvent::Key {
            code: KeyCode::Space,
            pressed: true,
            is_os_repeat: false,
        },
    );

    let cmd0 = m.build_next_tick_command(Tick(0));
    assert_eq!(cmd0.press_count(ActionId::Jump), 0);
    let cmd1 = m.build_next_tick_command(Tick(1));
    assert_eq!(cmd1.press_count(ActionId::Jump), 1);
}

#[test]
fn mouse_distance_once_and_stick_rate_integration_match_spec_vectors() {
    // docs/logic/04-input.md §04.4:
    // - 12-unit mouse drag at 0.1 deg/unit adds 1.2 deg once.
    // - 90 deg/s stick held for two 60 Hz ticks adds 3.0 deg.
    let mut m = default_mapper();
    m.push_event(
        2_000_000,
        DeviceId(1),
        RawInputEvent::MouseMotion { dx: 12.0, dy: 0.0 },
    );
    // Preview holds exact delta before tick consumes it!
    let (prev_yaw, _) = m.pending_look_preview_rad();
    assert!((prev_yaw.to_degrees() - (-1.2)).abs() < 1e-3);

    let cmd0 = m.build_next_tick_command(Tick(0));
    let (dyaw_deg, _) = (cmd0.look_delta_rad().0.to_degrees(), cmd0.look_delta_rad().1.to_degrees());
    assert!((dyaw_deg - (-1.2)).abs() < 0.02, "got {dyaw_deg}");
    // Preview retired cleanly after consumption!
    assert!(m.pending_look_preview_rad().0.abs() < 1e-5);

    // Right stick 90 deg/s held across two 60 Hz ticks = 3.0 deg.
    let mut ms = default_mapper();
    ms.push_event(
        0,
        DeviceId(2),
        RawInputEvent::GamepadAxis {
            axis: GamepadAxis::RightStickX,
            value: 1.0,
        },
    );
    let c0 = ms.build_next_tick_command(Tick(0));
    let c1 = ms.build_next_tick_command(Tick(1));
    let total_deg = (c0.look_delta_rad().0 + c1.look_delta_rad().0).to_degrees();
    assert!((total_deg - (-3.0)).abs() < 0.05, "got {total_deg}");
}

#[test]
fn replay_digest_identical_at_30_60_and_120_render_fps() {
    fn run_at_fps(render_fps: u64) -> u64 {
        let mut m = default_mapper();
        let mut rec = InputReplayRecorder::new(60);
        // Feed deterministic events over 0.25 s regardless of render batching cadence.
        let events = [
            (1_000_000, RawInputEvent::Key { code: KeyCode::KeyW, pressed: true, is_os_repeat: false }),
            (5_000_000, RawInputEvent::MouseMotion { dx: 10.0, dy: -2.0 }),
            (20_000_000, RawInputEvent::Key { code: KeyCode::Space, pressed: true, is_os_repeat: false }),
            (28_000_000, RawInputEvent::Key { code: KeyCode::Space, pressed: false, is_os_repeat: false }),
            (60_000_000, RawInputEvent::GamepadAxis { axis: GamepadAxis::RightStickX, value: 0.75 }),
            (140_000_000, RawInputEvent::Key { code: KeyCode::KeyW, pressed: false, is_os_repeat: false }),
        ];
        let mut idx = 0usize;
        let frame_ns = 1_000_000_000 / render_fps;
        let mut tick = 0u64;
        let mut tick_clock_ns = 0u64;
        for f in 1..=(render_fps / 4) {
            let now = f * frame_ns;
            while idx < events.len() && events[idx].0 <= now {
                m.push_event(events[idx].0, DeviceId(1), events[idx].1);
                idx += 1;
            }
            while tick_clock_ns + 16_666_666 <= now && tick < 12 {
                tick_clock_ns += 16_666_666;
                rec.record(m.build_next_tick_command(Tick(tick)));
                tick += 1;
            }
        }
        rec.digest()
    }

    let d30 = run_at_fps(30);
    let d60 = run_at_fps(60);
    let d120 = run_at_fps(120);
    assert_eq!(d30, d60);
    assert_eq!(d60, d120);
}

#[test]
fn radial_deadzone_matches_exact_spec_and_trigger_hysteresis() {
    let profile = InputProfile {
        stick_deadzone: 0.2,
        stick_curve: ResponseCurve::Linear,
        ..Default::default()
    };
    // docs/logic/04-input.md §04.1: r = 0.6, d = 0.2 => 0.5.
    let (ox, oy) = profile.apply_stick_deadzone(0.6, 0.0);
    assert!((ox - 0.5).abs() < 1e-5);
    assert!(oy.abs() < 1e-5);

    // Trigger hysteresis prevents chatter between 0.35 and 0.55.
    let mut m = default_mapper();
    m.push_event(1_000, DeviceId(2), RawInputEvent::GamepadAxis { axis: GamepadAxis::RightTrigger, value: 0.50 });
    assert!(!m.build_next_tick_command(Tick(0)).is_held(ActionId::Fire));
    m.push_event(18_000_000, DeviceId(2), RawInputEvent::GamepadAxis { axis: GamepadAxis::RightTrigger, value: 0.60 });
    assert!(m.build_next_tick_command(Tick(1)).is_held(ActionId::Fire));
    m.push_event(35_000_000, DeviceId(2), RawInputEvent::GamepadAxis { axis: GamepadAxis::RightTrigger, value: 0.40 });
    assert!(m.build_next_tick_command(Tick(2)).is_held(ActionId::Fire));
    m.push_event(52_000_000, DeviceId(2), RawInputEvent::GamepadAxis { axis: GamepadAxis::RightTrigger, value: 0.30 });
    assert!(!m.build_next_tick_command(Tick(3)).is_held(ActionId::Fire));
}

#[test]
fn dual_bindings_os_repeats_diagonal_clamp_and_micro_look_residuals() {
    let mut m = default_mapper();
    // Hold both Crouch keys (ControlLeft & C); releasing one must stay crouched!
    m.push_event(1_000, DeviceId(1), RawInputEvent::Key { code: KeyCode::ControlLeft, pressed: true, is_os_repeat: false });
    m.push_event(2_000, DeviceId(1), RawInputEvent::Key { code: KeyCode::KeyC, pressed: true, is_os_repeat: false });
    // OS auto-repeat press must NOT emit a second press!
    m.push_event(3_000, DeviceId(1), RawInputEvent::Key { code: KeyCode::KeyC, pressed: true, is_os_repeat: true });
    let c0 = m.build_next_tick_command(Tick(0));
    assert_eq!(c0.press_count(ActionId::Crouch), 1);
    assert!(c0.is_held(ActionId::Crouch));

    m.push_event(18_000_000, DeviceId(1), RawInputEvent::Key { code: KeyCode::ControlLeft, pressed: false, is_os_repeat: false });
    let c1 = m.build_next_tick_command(Tick(1));
    assert!(c1.is_held(ActionId::Crouch));
    m.push_event(35_000_000, DeviceId(1), RawInputEvent::Key { code: KeyCode::KeyC, pressed: false, is_os_repeat: false });
    let c2 = m.build_next_tick_command(Tick(2));
    assert!(!c2.is_held(ActionId::Crouch));

    // Diagonal W+D clamps to unit disk <= 1.0.
    m.push_event(52_000_000, DeviceId(1), RawInputEvent::Key { code: KeyCode::KeyW, pressed: true, is_os_repeat: false });
    m.push_event(52_000_000, DeviceId(1), RawInputEvent::Key { code: KeyCode::KeyD, pressed: true, is_os_repeat: false });
    let c3 = m.build_next_tick_command(Tick(3));
    assert!(c3.move_vec().length() <= 1.0005);

    // Residual carry: 10 micro mouse steps of 0.3 quantized units accumulate to 3 units!
    let mut mr = default_mapper();
    // 0.3 / ANGLE_STEPS_PER_RAD radians
    let step_dx = -(0.3 / quant::ANGLE_STEPS_PER_RAD) as f32 / mr.profile.mouse_rad_per_unit;
    let mut sum_q = 0i32;
    for t in 0..10u64 {
        mr.push_event(t * 16_666_666 + 1_000_000, DeviceId(1), RawInputEvent::MouseMotion { dx: step_dx, dy: 0.0 });
        sum_q += mr.build_next_tick_command(Tick(t)).look_yaw_delta_q;
    }
    assert_eq!(sum_q, 3);
}

#[test]
fn context_switch_focus_loss_and_pointer_recapture_emit_cancel_not_release() {
    let mut m = default_mapper();
    // Hold Interact + Fire.
    m.push_event(1_000, DeviceId(1), RawInputEvent::Key { code: KeyCode::KeyE, pressed: true, is_os_repeat: false });
    m.push_event(2_000, DeviceId(1), RawInputEvent::MouseButton { button: MouseButton::Left, pressed: true });
    let c0 = m.build_next_tick_command(Tick(0));
    assert!(c0.is_held(ActionId::Interact));
    assert!(c0.is_held(ActionId::Fire));

    // Push Dialogue: cancels inherited holds with Canceled (never Released!) and blocks walking/firing while keeping Look.
    m.push_context(InputContext::Dialogue);
    m.push_event(18_000_000, DeviceId(1), RawInputEvent::Key { code: KeyCode::KeyW, pressed: true, is_os_repeat: false });
    m.push_event(18_000_000, DeviceId(1), RawInputEvent::MouseMotion { dx: 5.0, dy: 0.0 });
    let c1 = m.build_next_tick_command(Tick(1));
    assert!(c1.was_canceled(ActionId::Fire));
    assert!(!c1.was_released(ActionId::Fire));
    assert!(!c1.is_held(ActionId::Fire));
    assert_eq!(c1.move_y_q, 0);
    assert!(c1.look_yaw_delta_q != 0);

    // Pop back to Gameplay and test pointer-lock synthetic warp discard.
    m.pop_context(InputContext::Dialogue);
    m.push_event(35_000_000, DeviceId(1), RawInputEvent::PointerLockChanged { locked: true });
    m.push_event(36_000_000, DeviceId(1), RawInputEvent::MouseMotion { dx: 500.0, dy: -300.0 });
    let c2 = m.build_next_tick_command(Tick(2));
    assert_eq!(c2.look_yaw_delta_q, 0);
    assert_eq!(c2.look_pitch_delta_q, 0);

    // Focus loss cancels without releasing.
    m.push_event(52_000_000, DeviceId(1), RawInputEvent::FocusChanged { focused: false });
    let c3 = m.build_next_tick_command(Tick(3));
    assert!(c3.look_yaw_delta_q == 0);
    assert_eq!(c3.move_x_q, 0);
}

#[test]
fn three_simultaneous_touches_keep_contact_ownership_and_rotation_cancels() {
    let mut m = default_mapper();
    let layouts = m.touch.layout_snapshots();
    let stick = layouts.iter().find(|w| w.widget_id == 1).unwrap().rect;
    let look = layouts.iter().find(|w| w.widget_id == 2).unwrap().rect;
    let fire = layouts.iter().find(|w| w.widget_id == 3).unwrap().rect;

    let scale = 2.0; // default scale factor in TouchController
    let (sx, sy) = stick.center();
    let (lx, ly) = look.center();
    let (fx, fy) = fire.center();

    // Finger 1 starts on virtual stick, finger 2 starts on look drag, finger 3 holds fire.
    m.push_event(1_000, DeviceId(3), RawInputEvent::Touch { contact_id: 1, phase: TouchPhase::Started, x_px: sx * scale, y_px: sy * scale });
    m.push_event(1_500, DeviceId(3), RawInputEvent::Touch { contact_id: 2, phase: TouchPhase::Started, x_px: lx * scale, y_px: ly * scale });
    m.push_event(2_000, DeviceId(3), RawInputEvent::Touch { contact_id: 3, phase: TouchPhase::Started, x_px: fx * scale, y_px: fy * scale });

    // Finger 1 drags far right INTO look region — must still drive stick, NOT look!
    m.push_event(4_000_000, DeviceId(3), RawInputEvent::Touch { contact_id: 1, phase: TouchPhase::Moved, x_px: (lx + 20.0) * scale, y_px: sy * scale });
    // Finger 2 drags look by 10 logical px.
    m.push_event(5_000_000, DeviceId(3), RawInputEvent::Touch { contact_id: 2, phase: TouchPhase::Moved, x_px: (lx + 10.0) * scale, y_px: ly * scale });

    let c0 = m.build_next_tick_command(Tick(0));
    assert!(c0.move_x_q > 30_000);
    assert!(c0.is_held(ActionId::Fire));
    assert!(c0.look_yaw_delta_q < 0);

    // Lifting finger 1 zeroes stick while fire (finger 3) stays held!
    m.push_event(18_000_000, DeviceId(3), RawInputEvent::Touch { contact_id: 1, phase: TouchPhase::Ended, x_px: (lx + 20.0) * scale, y_px: sy * scale });
    let c1 = m.build_next_tick_command(Tick(1));
    assert_eq!(c1.move_x_q, 0);
    assert!(c1.is_held(ActionId::Fire));

    // Screen rotation rebuilds safe-area anchors and cancels active fire touch safely!
    m.push_event(35_000_000, DeviceId(3), RawInputEvent::ViewportChanged {
        width_px: 1080.0,
        height_px: 1920.0,
        scale_factor: 2.0,
        safe_insets: SafeInsets { left: 0.0, top: 64.0, right: 0.0, bottom: 32.0 },
        rotation: DisplayRotation::Deg90,
    });
    let c2 = m.build_next_tick_command(Tick(2));
    assert!(c2.was_canceled(ActionId::Fire));
    assert!(!c2.is_held(ActionId::Fire));
    assert_eq!(m.touch.active_contact_count(), 0);
}

#[test]
fn gyro_calibration_rotation_and_resume_gap_rejection() {
    let mut m = default_mapper();
    m.profile.gyro_enabled = true;
    m.gyro.begin_calibration();
    m.gyro.push_stationary_sample(0.1, 0.2, 0.0);
    m.gyro.push_stationary_sample(0.1, 0.2, 0.0);

    // Reading equal to bias produces zero delta.
    assert_eq!(
        m.gyro.integrate_sample(0.1, 0.2, 0.0, 10_000_000, DisplayRotation::Deg0, 1.0),
        Some((0.0, 0.0))
    );
    // Huge resume gap (1 s > 50 ms) is rejected.
    assert_eq!(
        m.gyro.integrate_sample(2.0, 0.2, 0.0, 1_000_000_000, DisplayRotation::Deg0, 1.0),
        None
    );
}

#[test]
fn remap_validation_protects_cancel_and_zoom_scales_sensitivity() {
    let mut map = BindingMap::default_rg_bindings();
    // Conflict detection when mapping Reload onto Space (Jump).
    assert!(matches!(
        map.remap(
            InputContext::Gameplay,
            ActionId::Reload,
            true,
            PhysicalControl::Key(KeyCode::Space),
            RemapConflictResolution::Reject
        ),
        Err(RemapError::Conflict(_))
    ));
    // Swap succeeds.
    map.remap(
        InputContext::Gameplay,
        ActionId::Reload,
        true,
        PhysicalControl::Key(KeyCode::Space),
        RemapConflictResolution::Swap,
    )
    .unwrap();
    assert_eq!(
        map.lookup(InputContext::Gameplay, PhysicalControl::Key(KeyCode::Space))[0],
        (ActionId::Reload, ActivationMode::Press)
    );
    assert_eq!(
        map.lookup(InputContext::Gameplay, PhysicalControl::Key(KeyCode::KeyR))[0],
        (ActionId::Jump, ActivationMode::Press)
    );

    // Cannot unbind last MenuCancel in ModalMenu!
    let mut menu_map = BindingMap::default_rg_bindings();
    menu_map
        .remap(
            InputContext::ModalMenu,
            ActionId::MenuConfirm,
            false,
            PhysicalControl::GamepadButton(GamepadButton::East),
            RemapConflictResolution::UnbindExisting,
        )
        .unwrap();
    assert_eq!(
        menu_map.remap(
            InputContext::ModalMenu,
            ActionId::MenuConfirm,
            true,
            PhysicalControl::Key(KeyCode::Escape),
            RemapConflictResolution::UnbindExisting,
        ),
        Err(RemapError::CancelMustRemainBound)
    );

    // Zoom sensitivity scaling.
    let profile = InputProfile::default();
    assert!((profile.sensitivity_for_zoom(1.0) - 1.0).abs() < 1e-5);
    assert!((profile.sensitivity_for_zoom(2.0) - 0.5).abs() < 1e-5);
    assert!((profile.sensitivity_for_zoom(8.0) - 0.125).abs() < 1e-5);
}

#[test]
fn playlist_aim_assist_disabled_by_default_and_capped_when_enabled() {
    let mut m = default_mapper();
    m.pending_aim_assist_target = Some(AimAssistTarget {
        yaw_error_rad: 0.2,
        pitch_error_rad: 0.1,
        strength: 1.0,
    });
    let off = m.build_next_tick_command(Tick(0));
    assert_eq!(off.aim_assist.yaw_q, 0);

    m.set_playlist_policy(PlaylistInputPolicy {
        aim_assist: AimAssistConfig {
            enabled: true,
            max_yaw_rad_per_tick: 0.01,
            max_pitch_rad_per_tick: 0.005,
        },
        ..Default::default()
    });
    m.pending_aim_assist_target = Some(AimAssistTarget {
        yaw_error_rad: 0.5,
        pitch_error_rad: -0.5,
        strength: 1.0,
    });
    let on = m.build_next_tick_command(Tick(1));
    assert_eq!(on.aim_assist.yaw_q, 100); // 0.01 * 10000
    assert_eq!(on.aim_assist.pitch_q, -50); // -0.005 * 10000
}

#[test]
fn wire_codec_fits_273_byte_budget_and_rejects_malformed_packets() {
    let mut m = InputMapper::new(
        InputMapperConfig {
            seat: SeatId(2),
            session_epoch: WorldEpoch(7),
            connection_gen: ConnectionGen(3),
            ..Default::default()
        },
        InputProfile::default(),
        0,
    );
    let mut cmds = Vec::new();
    for t in 0..4u64 {
        m.push_event(t * 16_666_666 + 2_000_000, DeviceId(1), RawInputEvent::Key { code: KeyCode::KeyW, pressed: true, is_os_repeat: false });
        if t == 1 {
            m.push_event(t * 16_666_666 + 4_000_000, DeviceId(1), RawInputEvent::Key { code: KeyCode::Space, pressed: true, is_os_repeat: false });
        }
        cmds.push(m.build_next_tick_command(Tick(t)));
    }
    let bundle = InputBundle {
        session_epoch: WorldEpoch(7),
        connection_gen: ConnectionGen(3),
        seat: SeatId(2),
        commands: cmds.clone(),
    };
    let encoded = encode_input_bundle(&bundle).unwrap();
    // docs/logic/09-multiplayer.md §09.2: <= 273 bytes average for 2 new + recent tail!
    assert!(encoded.len() < 273, "encoded len was {}", encoded.len());

    let decoded = decode_input_bundle(&encoded).unwrap();
    assert_eq!(bundle, decoded);

    // Reject header mismatch on encode.
    let bad_header = InputBundle {
        session_epoch: WorldEpoch(99),
        connection_gen: ConnectionGen(3),
        seat: SeatId(2),
        commands: cmds,
    };
    assert_eq!(encode_input_bundle(&bad_header), Err(WireError::HeaderMismatch));

    // Reject bad version & truncated data.
    let mut bad_ver = encoded.clone();
    bad_ver[0] = 0x99;
    assert_eq!(decode_input_bundle(&bad_ver), Err(WireError::UnsupportedVersion(0x99)));
    assert_eq!(decode_input_bundle(&encoded[..10]), Err(WireError::Truncated));

    // Verify replay player round-trips identically.
    let mut rec = InputReplayRecorder::new(60);
    for c in &decoded.commands {
        rec.record(c.clone());
    }
    let mut player = InputReplayPlayer::from_recorder(&rec);
    assert_eq!(player.remaining(), 4);
    assert_eq!(player.next_command().unwrap().sequence, 1);
}

#[test]
fn platform_adapters_translate_android_web_and_bot_inputs() {
    let raw: RawInputEvent = AndroidMotionEvent {
        pointer_id: 5,
        action: AndroidMotionAction::Down,
        x_px: 100.0,
        y_px: 200.0,
    }
    .into();
    assert!(matches!(
        raw,
        RawInputEvent::Touch {
            contact_id: 5,
            phase: TouchPhase::Started,
            ..
        }
    ));

    let gp = WebGamepadSnapshot {
        axes: [0.5, -0.8, 0.0, 0.0],
        buttons_pressed: [false; 16],
        left_trigger: 0.2,
        right_trigger: 0.9,
    };
    let events = gp.into_raw_events();
    assert!(events.iter().any(|e| matches!(
        e,
        RawInputEvent::GamepadAxis { axis: GamepadAxis::LeftStickY, value } if (*value - 0.8).abs() < 1e-5
    )));

    let bot_cmd = BotIntentInput {
        desired_move: Vec2::new(2.0, 0.0), // clamped to unit disk
        look_yaw_delta_rad: 0.1,
        look_pitch_delta_rad: 0.0,
        aim_yaw_rad: 0.1,
        aim_pitch_rad: 0.0,
        pressed: vec![ActionId::Fire],
        held: vec![ActionId::Fire],
    }
    .into_tick_command(WorldEpoch(1), SeatId(7), 3, Tick(12));
    assert!(bot_cmd.move_vec().length() <= 1.0005);
    assert!(bot_cmd.was_pressed(ActionId::Fire));
    assert!(bot_cmd.is_held(ActionId::Fire));
}

#[test]
fn server_receiver_dedups_rejects_stale_and_substitutes_safely() {
    let mut rx = ServerCommandReceiver::new(ReceiverConfig {
        session_epoch: WorldEpoch(1),
        max_future_lead_ticks: 10,
        max_buffer_len: 16,
        max_move_hold_ticks: 2,
        max_bundles_per_tick: 4,
    });
    rx.register_seat(SeatId(1), ConnectionGen(2));

    let mut m = InputMapper::new(
        InputMapperConfig {
            seat: SeatId(1),
            session_epoch: WorldEpoch(1),
            connection_gen: ConnectionGen(2),
            ..Default::default()
        },
        InputProfile::default(),
        0,
    );
    m.push_event(1_000, DeviceId(1), RawInputEvent::Key { code: KeyCode::KeyW, pressed: true, is_os_repeat: false });
    m.push_event(1_000, DeviceId(1), RawInputEvent::MouseButton { button: MouseButton::Left, pressed: true });
    let cmd1 = m.build_next_tick_command(Tick(1));

    // Wrong epoch rejected.
    let mut wrong_epoch = cmd1.clone();
    wrong_epoch.session_epoch = WorldEpoch(99);
    assert_eq!(rx.ingest_command(Tick(1), wrong_epoch).unwrap_err().reason, CommandRejectReason::WrongEpoch);

    // Stale connection rejected.
    let mut stale_conn = cmd1.clone();
    stale_conn.connection_gen = ConnectionGen(1);
    assert_eq!(rx.ingest_command(Tick(1), stale_conn).unwrap_err().reason, CommandRejectReason::StaleConnection);

    // Excessive future lead rejected.
    let mut future = cmd1.clone();
    future.intended_tick = Tick(50);
    assert_eq!(rx.ingest_command(Tick(1), future).unwrap_err().reason, CommandRejectReason::ExcessiveFutureLead);

    // Valid command accepted; duplicate rejected.
    rx.ingest_command(Tick(1), cmd1.clone()).unwrap();
    assert_eq!(rx.ingest_command(Tick(1), cmd1.clone()).unwrap_err().reason, CommandRejectReason::AlreadyFinalized);

    let (got1, rc1) = rx.finalize_tick_for_seat(SeatId(1), Tick(1)).unwrap();
    assert!(!rc1.substituted);
    assert_eq!(rc1.last_acked_seq, 1);
    assert!(got1.is_held(ActionId::Fire));

    // Tick 2 missing: holds move for tick 2 (1/2), clears Fire with Canceled (never Released!).
    let (sub2, rc2) = rx.finalize_tick_for_seat(SeatId(1), Tick(2)).unwrap();
    assert!(rc2.substituted);
    assert!(sub2.move_y_q > 30_000);
    assert!(!sub2.is_held(ActionId::Fire));
    assert!(sub2.edges.iter().any(|e| e.action == ActionId::Fire && e.kind == ActionEdgeKind::Canceled));
    assert!(!sub2.edges.iter().any(|e| e.action == ActionId::Fire && e.kind == ActionEdgeKind::Released));

    // Tick 3 missing (2/2): still holds move.
    let (sub3, _) = rx.finalize_tick_for_seat(SeatId(1), Tick(3)).unwrap();
    assert!(sub3.move_y_q > 30_000);

    // Tick 4 missing (3/2): goes fully neutral!
    let (sub4, _) = rx.finalize_tick_for_seat(SeatId(1), Tick(4)).unwrap();
    assert_eq!(sub4.move_y_q, 0);

    // Late packet for tick 2 cannot reopen finalized tick!
    let mut late = cmd1;
    late.sequence = 99;
    late.intended_tick = Tick(2);
    assert_eq!(rx.ingest_command(Tick(4), late).unwrap_err().reason, CommandRejectReason::AlreadyFinalized);

    // Disconnect immediately zeroes move.
    rx.mark_disconnected(SeatId(1));
    let (dc, _) = rx.finalize_tick_for_seat(SeatId(1), Tick(5)).unwrap();
    assert_eq!(dc.move_y_q, 0);
}
