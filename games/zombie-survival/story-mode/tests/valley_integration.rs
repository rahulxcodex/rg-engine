//! Integration tests verifying Second Bell Phase 2/3 wired into real `rg-engine` crates.

use rg_equipment::catalog::FireMode;
use second_bell::valley::{AnchorId, DistrictId};
use second_bell::valley_bridge::{
    ENGINE_CAPABILITY_STATUS, anchor_to_waypoint, build_valley_navigation, second_bell_fire_mode,
    unlock_district_shortcut, unlock_mission_links, valley_motor_settings, waypoint_to_anchor,
};

#[test]
fn valley_navigation_routes_through_rg_world_and_respects_mission_unlocks() {
    let mut nav = build_valley_navigation().expect("48-anchor valley nav graph must build");
    let i1 = anchor_to_waypoint(AnchorId::new(DistrictId::I, 1));
    let i3 = anchor_to_waypoint(AnchorId::new(DistrictId::I, 3));
    let j1 = anchor_to_waypoint(AnchorId::new(DistrictId::J, 1));

    assert_eq!(
        waypoint_to_anchor(i1),
        Some(AnchorId::new(DistrictId::I, 1))
    );
    assert_eq!(
        waypoint_to_anchor(j1),
        Some(AnchorId::new(DistrictId::J, 1))
    );

    // Within district I, 1->2->3 is open even before unlocking the 1-3 shortcut.
    let loop_route = nav
        .route(i1, i3, 64)
        .expect("route ok")
        .expect("loop connected");
    assert_eq!(loop_route.first().copied(), Some(i1));
    assert_eq!(loop_route.last().copied(), Some(i3));
    assert_eq!(loop_route.len(), 3, "I1->I2->I3 before shortcut");

    // Unlocking the 1-3 shortcut provides the direct 2-hop link.
    unlock_district_shortcut(&mut nav, DistrictId::I).expect("unlock shortcut");
    let direct = nav
        .route(i1, i3, 64)
        .expect("route ok")
        .expect("shortcut connected");
    assert_eq!(direct.len(), 2, "I1->I3 after shortcut");

    // Cross-district edge I4-J1 is closed before M02.
    assert!(nav.route(i1, j1, 128).expect("route ok").is_none());

    // Completing M02 opens I4<->J1 bidirectionally.
    assert_eq!(unlock_mission_links(&mut nav, 2).expect("unlock M02"), 1);
    let forward = nav
        .route(i1, j1, 128)
        .expect("route ok")
        .expect("I1->J1 reachable after M02");
    let backward = nav
        .route(j1, i1, 128)
        .expect("route ok")
        .expect("J1->I1 powerless return");
    assert_eq!(forward.first().copied(), Some(i1));
    assert_eq!(forward.last().copied(), Some(j1));
    assert_eq!(backward.first().copied(), Some(j1));
    assert_eq!(backward.last().copied(), Some(i1));
}

#[test]
fn motor_settings_and_fire_modes_match_engine_primitives() {
    let motor = valley_motor_settings();
    assert!((motor.radius - 0.43).abs() < 1e-5);
    assert!((motor.walk_speed - 3.0).abs() < 1e-5);
    assert!((motor.sprint_speed - 4.7).abs() < 1e-5);

    assert_eq!(second_bell_fire_mode("AR-30"), Some(FireMode::Automatic));
    assert_eq!(
        second_bell_fire_mode("CoilCarbine"),
        Some(FireMode::Burst {
            count: 3,
            reset_ticks: 16
        })
    );
    assert_eq!(
        second_bell_fire_mode("RainlineR18"),
        Some(FireMode::Burst {
            count: 2,
            reset_ticks: 13
        })
    );
    assert_eq!(
        second_bell_fire_mode("RescueBow"),
        Some(FireMode::Charge { max_ticks: 45 })
    );
    assert!(ENGINE_CAPABILITY_STATUS.len() >= 10);
}

#[test]
fn saved_missions_open_both_directions_and_preserve_sector_axes() {
    use second_bell::Room;
    use second_bell::valley::routes::all_cross_district_edges;
    let mut room = Room::new(3);
    let closed = room.progress().valley_navigation().unwrap();
    let clinic = anchor_to_waypoint(AnchorId::new(DistrictId::I, 1));
    let position = closed.position(clinic).unwrap();
    assert!((position.x + 41.).abs() < 0.001 && (position.z - 41.).abs() < 0.001);
    for edge in all_cross_district_edges() {
        let a = anchor_to_waypoint(edge.from);
        let b = anchor_to_waypoint(edge.to);
        assert!(closed.route(a, b, 128).unwrap().is_none());
        room.complete(edge.unlock_mission.into());
    }
    let restored = Room::restore(3, &room.checkpoint(false).unwrap()).unwrap();
    let open = restored.progress().valley_navigation().unwrap();
    for edge in all_cross_district_edges() {
        let a = anchor_to_waypoint(edge.from);
        let b = anchor_to_waypoint(edge.to);
        assert_eq!(open.route(a, b, 128).unwrap(), Some(vec![a, b]));
        assert_eq!(open.route(b, a, 128).unwrap(), Some(vec![b, a]));
    }
}
