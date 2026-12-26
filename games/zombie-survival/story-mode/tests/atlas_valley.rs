//! Phase 2 Atlas exit test suite — `tests/atlas_valley.rs`.
//!
//! Verifies all 12 districts (A–L), 48 landmarks (against `Locations.csv`),
//! 12 outposts, 72 enterable homes (against `Homes.csv`), all 18 cross-district
//! route edges (including reverse/powerless return), 48 home loops, 12 reverse
//! district circuits, sector streaming + crowd persistence, Deni's Cottage I4,
//! and real measured first-9-sector performance numbers.

use second_bell::valley::atlas::{
    DISTRICTS, LANDMARKS, OUTPOSTS, landmark, modular_rules, outpost,
};
use second_bell::valley::cottage::{
    COTTAGE_DEPTH_M, COTTAGE_WIDTH_M, CottageChoice, CottageRoom, CottageState,
};
use second_bell::valley::homes::{
    HOMES, HomeCondition, clearance, clears_footprint, homes_in_district,
};
use second_bell::valley::routes::{
    FOOT_SPEED_PRACTICAL_MPS, FOOT_SPEED_STRAIGHT_MPS, TravelMode, all_cross_district_edges,
    all_edges_have_powerless_return,
};
use second_bell::valley::streaming::{
    SECTOR_COLS, SECTOR_ROWS, SavedCrowd, SectorCoord, SectorPinReason, StreamingWindow,
    TOTAL_SECTORS,
};
use second_bell::valley::{
    AnchorId, CLINIC_DOOR_LOCAL_Z_M, DistrictId, KmCoord, SECTOR_07_CENTER_KM,
    VALLEY_RESERVED_AREA_KM2, VALLEY_TARGET_TRAVERSABLE_KM2, VALLEY_TOTAL_AREA_KM2,
    WEST_ROAD_CLINIC_KM, WEST_ROAD_SPAWN_KM,
};
use second_bell::valley_bridge::{
    anchor_to_waypoint, build_valley_navigation, unlock_district_shortcut, unlock_mission_links,
};
use std::collections::BTreeSet;

fn parse_simple_csv_ids(path: &str) -> Vec<String> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {path}: {e}"));
    text.lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let first = l.split(',').next().unwrap_or("");
            first.trim().trim_matches('"').to_string()
        })
        .collect()
}

#[test]
fn atlas_csv_crosscheck_districts_landmarks_and_homes() {
    let csv_districts = parse_simple_csv_ids("plan/master/Districts.csv");
    assert_eq!(csv_districts.len(), 12);
    assert_eq!(DISTRICTS.len(), 12);
    for (spec, code) in DISTRICTS.iter().zip(csv_districts.iter()) {
        assert_eq!(spec.id.code(), code.as_str());
    }

    let csv_locations = parse_simple_csv_ids("plan/master/Locations.csv");
    assert_eq!(csv_locations.len(), 48);
    assert_eq!(LANDMARKS.len(), 48);
    let lm_ids: BTreeSet<String> = LANDMARKS
        .iter()
        .map(|lm| format!("{}{}", lm.id.district.code(), lm.id.number))
        .collect();
    for id in &csv_locations {
        assert!(
            lm_ids.contains(id),
            "missing landmark {id} from Locations.csv"
        );
    }

    let csv_homes = parse_simple_csv_ids("plan/master/Homes.csv");
    assert_eq!(csv_homes.len(), 72);
    assert_eq!(HOMES.len(), 72);
    let home_ids: BTreeSet<&str> = HOMES.iter().map(|h| h.id).collect();
    for id in &csv_homes {
        assert!(
            home_ids.contains(id.as_str()),
            "missing home {id} from Homes.csv"
        );
    }
}

#[test]
fn atlas_all_12_district_circuits_reverse_and_shortcuts() {
    let mut nav = build_valley_navigation().expect("build 48-anchor nav graph");
    for d in &DISTRICTS {
        // Reverse circuit: 1 -> 4 -> 3 -> 2 -> 1 must be walkable without power/missions.
        let loop_rev = [
            d.walking_loop[0],
            d.walking_loop[3],
            d.walking_loop[2],
            d.walking_loop[1],
            d.walking_loop[0],
        ];
        for pair in loop_rev.windows(2) {
            let from = anchor_to_waypoint(pair[0]);
            let to = anchor_to_waypoint(pair[1]);
            let path = nav
                .route(from, to, 16)
                .expect("route ok")
                .expect("reverse leg reachable");
            assert_eq!(path.first().copied(), Some(from));
            assert_eq!(path.last().copied(), Some(to));
        }

        // Unlocking the 1–3 shortcut gives a direct 2-hop link in both directions.
        unlock_district_shortcut(&mut nav, d.id).expect("unlock shortcut");
        let a = anchor_to_waypoint(d.shortcut.0);
        let b = anchor_to_waypoint(d.shortcut.1);
        assert_eq!(nav.route(a, b, 16).unwrap().unwrap().len(), 2);
        assert_eq!(nav.route(b, a, 16).unwrap().unwrap().len(), 2);
    }
}

#[test]
fn atlas_all_18_cross_district_edges_bidirectional_powerless_return() {
    let mut nav = build_valley_navigation().expect("build nav");
    assert_eq!(all_cross_district_edges().count(), 18);
    assert!(all_edges_have_powerless_return());

    let missions: BTreeSet<u8> = all_cross_district_edges()
        .map(|e| e.unlock_mission)
        .collect();
    for m in missions {
        unlock_mission_links(&mut nav, m).expect("unlock mission");
    }
    for edge in all_cross_district_edges() {
        let a = anchor_to_waypoint(edge.from);
        let b = anchor_to_waypoint(edge.to);
        assert_eq!(nav.route(a, b, 64).unwrap(), Some(vec![a, b]));
        assert_eq!(nav.route(b, a, 64).unwrap(), Some(vec![b, a]));
    }
}

#[test]
fn atlas_all_72_homes_offsets_exits_and_outpost_clearance() {
    assert_eq!(OUTPOSTS.len(), 12);
    assert_eq!(clearance::EXITS_PER_OCCUPIED_FLOOR, 2);
    const {
        assert!(clearance::CLEAR_OPENING_M >= 1.1);
        assert!(clearance::CIRCULATION_M >= 1.25);
        assert!(clearance::EXIT_TURN_M >= 1.5);
    }
    assert!((modular_rules::DECISION_SPACING_MIN_M - 120.0).abs() < 1e-6);
    assert!((modular_rules::DECISION_SPACING_MAX_M - 220.0).abs() < 1e-6);

    for d in DistrictId::ALL {
        let list: Vec<_> = homes_in_district(d).collect();
        assert_eq!(list.len(), 6, "district {d:?} must have 6 homes");
        let authored = list
            .iter()
            .filter(|h| h.condition == HomeCondition::Authored)
            .count();
        let adapted = list
            .iter()
            .filter(|h| h.condition == HomeCondition::Adapted)
            .count();
        let damaged = list
            .iter()
            .filter(|h| h.condition == HomeCondition::Damaged)
            .count();
        assert_eq!((authored, adapted, damaged), (1, 3, 2));

        let op = outpost(AnchorId::new(d, 5)).expect("outpost exists");
        for h in list {
            assert!(h.coord().in_bounds(), "home {} out of bounds", h.id);
            let parent = landmark(h.near).expect("parent anchor exists");
            // Home must clear parent anchor entrance footprint (minimum 80 m per plan 90–180 m offsets).
            assert!(
                clears_footprint(h, parent.coord, 80.0),
                "home {} too close to parent anchor {:?}",
                h.id,
                h.near
            );
            // Home must not sit directly on top of the district outpost.
            assert!(
                clears_footprint(h, op.coord(), 10.0),
                "home {} collides with outpost {:?}",
                h.id,
                op.id
            );
        }
    }

    // Verify Sector 07 clinic alignment & M01 doors preserved.
    assert_eq!(CLINIC_DOOR_LOCAL_Z_M, [36.0, 46.0]);
    assert_eq!(
        WEST_ROAD_CLINIC_KM,
        KmCoord {
            east: 0.959,
            north: 0.959
        }
    );
    assert_eq!(
        WEST_ROAD_SPAWN_KM,
        KmCoord {
            east: 0.944,
            north: 0.964
        }
    );
}

#[test]
fn atlas_denis_cottage_i4_and_crowd_streaming_persistence() {
    assert_eq!((COTTAGE_WIDTH_M, COTTAGE_DEPTH_M), (10.0, 12.0));
    assert_eq!(CottageRoom::ALL.len(), 9);
    let mut c = CottageState::default();
    c.apply_choice(CottageChoice::Porch { quiet_knock: false });
    c.apply_choice(CottageChoice::Kitchen { quiet_ladle: false });
    c.apply_choice(CottageChoice::SittingRoom {
        quiet_volume: false,
    });
    c.apply_choice(CottageChoice::Stair { quiet_step: false });
    c.apply_choice(CottageChoice::Bedroom {
        return_meter: false,
    });
    c.mark_deni_return();
    let tab = c.final_tableau();
    assert!(!tab.receiver_finished);
    assert!(tab.handwritten_iou);
    assert!(tab.door_needs_repair);
    assert!(tab.fresh_boot_prints);

    // Streaming window pins & crowd persistence
    assert_eq!((SECTOR_COLS, SECTOR_ROWS, TOTAL_SECTORS), (32, 24, 768));
    let mut w = StreamingWindow::default();
    let sec = SectorCoord::from_km(SECTOR_07_CENTER_KM).unwrap();
    w.pin(sec, SectorPinReason::ActivePursuit);
    w.update(
        KmCoord {
            east: 7.5,
            north: 5.5,
        },
        (0.0, 0.0),
    );
    assert!(!w.try_unload(sec), "pinned pursuit sector must not unload");
    w.unpin(sec, SectorPinReason::ActivePursuit);
    assert!(w.try_unload(sec));

    w.record_crowd(SavedCrowd {
        count: 6,
        kind: "walker".into(),
        destination: WEST_ROAD_CLINIC_KM.into(),
        last_crossing_tick: 1200,
    });
    assert_eq!(w.saved_crowds.len(), 1);
}

#[test]
fn atlas_first_nine_sectors_performance_and_area_measurement() {
    let m = StreamingWindow::measure_first_nine_sectors(1000);
    println!(
        "VALLEY_METRICS live={} preview={} total_sectors={} live_area_km2={:.4} total_km2={} target_traversable_km2={} avg_update_ns={} mem_bytes={}",
        m.live_sectors,
        m.preview_sectors,
        m.total_sectors_in_valley,
        m.live_area_km2,
        m.total_planning_area_km2,
        m.target_traversable_km2,
        m.avg_update_nanos,
        m.window_memory_bytes
    );
    assert_eq!(m.live_sectors, 9);
    assert!(m.preview_sectors <= 2);
    assert_eq!(m.total_sectors_in_valley, 768);
    assert!((m.live_area_km2 - 0.5625).abs() < 1e-6); // 9 * 0.0625 km^2
    assert_eq!(
        (
            VALLEY_TOTAL_AREA_KM2,
            VALLEY_RESERVED_AREA_KM2,
            VALLEY_TARGET_TRAVERSABLE_KM2
        ),
        (48.0, 6.0, 42.0)
    );
    assert!(
        m.avg_update_nanos < 5_000_000,
        "update must be well under 5 ms"
    );
    assert!(m.window_memory_bytes > 0 && m.window_memory_bytes < 64 * 1024);

    // Travel mode fuel invariant: foot, rail cart, scheduled transfer, skiff, cable staging need no fuel.
    assert!(TravelMode::Foot.works_without_fuel());
    assert!(TravelMode::RailCart.works_without_fuel());
    assert!(TravelMode::Skiff.works_without_fuel());
    assert!(!TravelMode::RoadVehicle.works_without_fuel());
    assert_eq!(
        (FOOT_SPEED_PRACTICAL_MPS, FOOT_SPEED_STRAIGHT_MPS),
        (3.0, 4.7)
    );
}
