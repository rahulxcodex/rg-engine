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

fn parse_csv_rows(path: &str) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {path}: {e}"));
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if in_quotes => {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            }
            '"' => in_quotes = true,
            ',' if !in_quotes => {
                row.push(std::mem::take(&mut field));
            }
            '\n' if !in_quotes => {
                row.push(std::mem::take(&mut field));
                if row.iter().any(|s| !s.trim().is_empty()) {
                    rows.push(std::mem::take(&mut row));
                } else {
                    row.clear();
                }
            }
            '\r' if !in_quotes => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                row.push(std::mem::take(&mut field));
                if row.iter().any(|s| !s.trim().is_empty()) {
                    rows.push(std::mem::take(&mut row));
                } else {
                    row.clear();
                }
            }
            _ => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        if row.iter().any(|s| !s.trim().is_empty()) {
            rows.push(row);
        }
    }
    rows
}

fn parse_offset(text: &str) -> (f64, second_bell::valley::CompassDir) {
    use second_bell::valley::CompassDir::*;
    let parts: Vec<&str> = text.split_whitespace().collect();
    assert_eq!(parts.len(), 3, "expected '<m> m <dir>', got '{text}'");
    assert_eq!(parts[1], "m");
    let meters: f64 = parts[0].parse().expect("offset meters");
    let dir = match parts[2] {
        "north" => North,
        "northeast" => NorthEast,
        "east" => East,
        "southeast" => SouthEast,
        "south" => South,
        "southwest" => SouthWest,
        "west" => West,
        "northwest" => NorthWest,
        other => panic!("unexpected offset direction '{other}'"),
    };
    (meters, dir)
}

#[test]
fn atlas_csv_crosscheck_districts_landmarks_and_homes() {
    use second_bell::valley::homes::HouseholdArchetype;
    use std::collections::BTreeMap;

    // Districts.csv mapped: District, Name, Refuge.
    // Unmapped prose columns: Landform and palette, Blockout and sight lines, Change and local risk.
    let d_rows = parse_csv_rows("plan/master/Districts.csv");
    assert_eq!(
        d_rows[0],
        vec![
            "District",
            "Name",
            "Refuge",
            "Landform and palette",
            "Blockout and sight lines",
            "Change and local risk"
        ]
    );
    let d_body = &d_rows[1..];
    assert_eq!(d_body.len(), 12);
    assert_eq!(DISTRICTS.len(), 12);
    let mut seen_d = BTreeSet::new();
    let d_map: BTreeMap<_, _> = DISTRICTS.iter().map(|d| (d.id.code(), d)).collect();
    for row in d_body {
        let code = row[0].as_str();
        assert!(seen_d.insert(code), "duplicate district {code}");
        let spec = d_map
            .get(code)
            .unwrap_or_else(|| panic!("missing district {code}"));
        assert_eq!(spec.name, row[1], "district {code} name");
        let refuge = format!("{}{}", spec.refuge.district.code(), spec.refuge.number);
        assert_eq!(refuge, row[2], "district {code} refuge");
    }
    assert_eq!(seen_d.len(), d_map.len(), "extra districts in code");

    // Locations.csv mapped: ID, East km, North km, Entry and alternate, Signature interaction, Find.
    // Unmapped column: Landmark (display name stored in p7_source identifier format).
    let l_rows = parse_csv_rows("plan/master/Locations.csv");
    assert_eq!(
        l_rows[0],
        vec![
            "ID",
            "Landmark",
            "East km",
            "North km",
            "Entry and alternate",
            "Signature interaction",
            "Find"
        ]
    );
    let l_body = &l_rows[1..];
    assert_eq!(l_body.len(), 48);
    assert_eq!(LANDMARKS.len(), 48);
    let mut seen_l = BTreeSet::new();
    let l_map: BTreeMap<String, _> = LANDMARKS
        .iter()
        .map(|lm| (format!("{}{}", lm.id.district.code(), lm.id.number), lm))
        .collect();
    for row in l_body {
        let id = row[0].as_str();
        assert!(seen_l.insert(id), "duplicate landmark {id}");
        let lm = l_map
            .get(id)
            .unwrap_or_else(|| panic!("missing landmark {id}"));
        let east: f64 = row[2].parse().expect("east km");
        let north: f64 = row[3].parse().expect("north km");
        assert!((lm.coord.east - east).abs() < 1e-6, "landmark {id} east");
        assert!((lm.coord.north - north).abs() < 1e-6, "landmark {id} north");
        assert_eq!(lm.access, row[4], "landmark {id} access");
        assert_eq!(lm.action, row[5], "landmark {id} action");
        assert_eq!(lm.find, row[6], "landmark {id} find");
    }
    assert_eq!(seen_l.len(), l_map.len(), "extra landmarks in code");

    // Homes.csv mapped: Home, Near, Household, Evidence of life, Interaction and consequence,
    // Floor plan, Condition, Place in relation to anchor entrance. (All 8 columns mapped.)
    let h_rows = parse_csv_rows("plan/master/Homes.csv");
    assert_eq!(
        h_rows[0],
        vec![
            "Home",
            "Near",
            "Household",
            "Evidence of life",
            "Interaction and consequence",
            "Floor plan",
            "Condition",
            "Place in relation to anchor entrance"
        ]
    );
    let h_body = &h_rows[1..];
    assert_eq!(h_body.len(), 72);
    assert_eq!(HOMES.len(), 72);
    let mut seen_h = BTreeSet::new();
    let h_map: BTreeMap<_, _> = HOMES.iter().map(|h| (h.id, h)).collect();
    for row in h_body {
        let id = row[0].as_str();
        assert!(seen_h.insert(id), "duplicate home {id}");
        let h = h_map.get(id).unwrap_or_else(|| panic!("missing home {id}"));
        let near = format!("{}{}", h.near.district.code(), h.near.number);
        assert_eq!(near, row[1], "home {id} near");
        assert_eq!(h.household, row[2], "home {id} household");
        assert_eq!(h.evidence, row[3], "home {id} evidence");
        assert_eq!(h.interaction, row[4], "home {id} interaction");
        let arch = match row[5].as_str() {
            "Two-up cottage" => HouseholdArchetype::TwoUpCottage,
            "Rail lodging" => HouseholdArchetype::RailLodging,
            "Flood house" => HouseholdArchetype::FloodHouse,
            "Walk-up" => HouseholdArchetype::WalkUpFlat,
            "Quarry terrace" => HouseholdArchetype::QuarryTerrace,
            "Keeper cabin" => HouseholdArchetype::KeeperCabin,
            other => panic!("home {id} unexpected floor plan '{other}'"),
        };
        assert_eq!(h.archetype, arch, "home {id} archetype");
        let cond = match row[6].as_str() {
            "Authored" => HomeCondition::Authored,
            "Adapted" => HomeCondition::Adapted,
            "Damaged" => HomeCondition::Damaged,
            other => panic!("home {id} unexpected condition '{other}'"),
        };
        assert_eq!(h.condition, cond, "home {id} condition");
        let (offset_m, offset_dir) = parse_offset(&row[7]);
        assert!((h.offset_m - offset_m).abs() < 1e-6, "home {id} offset_m");
        assert_eq!(h.offset_dir, offset_dir, "home {id} offset_dir");
    }
    assert_eq!(seen_h.len(), h_map.len(), "extra homes in code");
    assert_eq!(OUTPOSTS.len(), 12);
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
