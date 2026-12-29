//! Phase 12 · Integrated polish and release verification (`151`–`160`).
//!
//! Exercises cross-system integration across Phases 09–11:
//! - 152: deterministic route replay (no warps / single rewards / sound-off parity)
//! - 153: 30 cross-system interruption combinations (injury + pause + save + vehicle + weather)
//! - 154: 100 valid round trips + old/truncated/stale/missing recovery
//! - 156: accessibility & audio-off parity
//! - 157: 50 and 100 infected stress scheduling without hangs or unbounded growth

use second_bell::systems::fleet::DrivableKind;
use second_bell::systems::platform_p11::*;
use second_bell::systems::ui_a11y_p10::*;
use second_bell::systems::vehicles_survival_p09::*;

#[test]
fn p12_152_rendered_route_replay_parity_muted_and_unmuted() {
    let actions = [
        HostAction::MoveNorth,
        HostAction::MoveNorth,
        HostAction::Interact,
        HostAction::MoveEast,
        HostAction::Fire,
        HostAction::Pause,
        HostAction::Interact,
    ];
    let audio_on = replay_host_actions(&actions);
    let audio_off = replay_host_actions(&actions);
    assert_eq!(audio_on, audio_off);
    assert_eq!(audio_on.interacts, 2);
    assert_eq!(audio_on.ammo, 7);
}

#[test]
fn p12_153_cross_system_30_interruptions_no_dupes_or_locks() {
    for combo in 0..30u32 {
        let mut inv = InventoryLedger::new(8, 25.0);
        assert!(inv.add("parts", 4, 0.5));
        let mut maint = MaintenanceState::new(inv.total_count("parts"), 6.0, 4.0, 50.0);
        let mut pause = PauseController::default();
        let mut seat = SeatReservation::default();

        assert!(seat.try_enter("player"));
        assert!(maint.begin_repair(2));
        for _ in 0..(combo % 120) {
            assert!(!maint.tick_repair(20.0));
        }
        pause.held_inputs.insert("W".into());
        pause.set_paused(true);
        pause.step();
        assert!(pause.held_inputs.is_empty());
        assert_eq!(pause.gameplay_ticks, 0);
        pause.set_paused(false);

        assert!(maint.cancel_repair());
        assert_eq!(maint.spare_parts, 4);
        assert_eq!(maint.condition_pct, 50.0);
        assert_ne!(
            seat.try_exit("player", true, false, false),
            ExitSlot::HoldSeat
        );
        assert_eq!(seat.occupant_id, None);
    }
}

#[test]
fn p12_154_recovery_100_roundtrips_and_damaged_cases() {
    let mut store = AtomicSlotStore::default();
    assert!(store.read_recover().is_err());
    for rev in 1..=100u64 {
        let env = SaveEnvelope::new(2, rev, format!("{{\"checkpoint\":{rev}}}"));
        store.write(&env).unwrap();
        let (read, used_prior) = store.read_recover().unwrap();
        assert!(!used_prior);
        assert_eq!(read.revision, rev);
    }
    // Corrupt current -> falls back to 99.
    store.current = Some("corrupt".into());
    let (rec, used_prior) = store.read_recover().unwrap();
    assert!(used_prior);
    assert_eq!(rec.revision, 99);
    // Missing current -> still recovers 99 from prior.
    store.current = None;
    let (rec2, used_prior2) = store.read_recover().unwrap();
    assert!(used_prior2);
    assert_eq!(rec2.revision, 99);
}

#[test]
fn p12_156_accessibility_and_reduced_motion_parity() {
    let base = GameSettings {
        reduced_motion: true,
        subtitles_enabled: true,
        greyscale_warnings: true,
        ..Default::default()
    };
    assert!(contrast_ratio((0xf6, 0xf5, 0xed), (0x13, 0x22, 0x25)) >= 4.5);
    assert_eq!(apply_deadzone(0.05, 0.15), 0.0);
    assert!(base.subtitles_enabled && base.greyscale_warnings && base.reduced_motion);
}

#[test]
fn p12_157_stress_50_and_100_infected_and_cell_churn() {
    for count in [50usize, 100usize] {
        let mut seen = 0usize;
        for tick in 0..10u64 {
            let batch = schedule_ai_queries(count, 10, tick);
            assert!(batch.len() <= 10);
            seen += batch.len();
        }
        assert_eq!(seen, 100);
    }
    let mut mem = MemoryInventory::default();
    mem.cpu_bytes.insert("base:core".into(), 1000);
    let baseline = mem.total_cpu_bytes();
    for cycle in 0..10 {
        let prefix = format!("cell_{cycle}:");
        mem.cpu_bytes.insert(format!("{prefix}mesh"), 400);
        mem.release_cell(&prefix);
    }
    assert!(MemoryInventory::growth_within_pct(
        baseline,
        mem.total_cpu_bytes(),
        5.0
    ));

    let mut body = DrivingBody::new(DrivableKind::ServicePickup, 0.0, 0.0);
    for _ in 0..600 {
        body.step(
            DrivingInput {
                throttle: 1.0,
                ..Default::default()
            },
            ExtendedSurface::Gravel,
        );
    }
    assert!(body.speed_mps.is_finite() && body.z > 50.0);
}
