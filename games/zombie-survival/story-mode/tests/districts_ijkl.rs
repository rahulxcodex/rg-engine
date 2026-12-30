//! Verification tests for District I (West Road), District J (Ration Row),
//! District K (Rail End), and District L (Reed Port):
//! coordinates, atlas & terrain parity, `Home-check.csv` reconciliation (19 disagreements),
//! zero accidental ground route crossings, grade-separated crossings (J4 attic plank &
//! K4 diagonal passenger bridge), 10% vehicle grades, 120-220 m decision spacing,
//! encounter budgets, B01/B07/B02/B10 boss state machines, connected tide rules,
//! vehicle counts, wildlife coordinates, equipment readiness, and JSON layout export.

use second_bell::systems::terrain::anchor_elevation;
use second_bell::valley::atlas::{landmark, outpost};
use second_bell::valley::districts_ab::{
    AssetReadiness, DECISION_SPACING_MAX_M, DECISION_SPACING_MIN_M, LaneClass, MAX_ACTIVE_INFECTED,
    cell_of_m,
};
use second_bell::valley::districts_ijkl::{
    B01_HARNESS_DAMAGE, B01_LANTERN_TELEGRAPH_S, B01_YARD_DEPTH_M, B01_YARD_WIDTH_M,
    B01ConductorState, B02_FLOAT_KNOT_COUNT, B02_FLOAT_KNOT_DAMAGE, B02_MISSED_GRAPPLE_HP_COST,
    B02_PONTOON_COUNT, B02_SWEEP_TELEGRAPH_S, B02NetMotherState, B07_CABLE_TELEGRAPH_S,
    B07_SHACKLE_DAMAGE_EACH, B07CoupledState, B10_SLEEVE_TELEGRAPH_S, B10_STAMP_BOARD_DAMAGE,
    B10WaxKeeperState, ChairChoice, I1_ATLAS_CAR_POS, I1_DOOR_LOCAL_Z_M, I1_SPAWN_POS,
    I2_PAD_CENTER_POS, IJKL_DECISION_CADENCE, IJKL_ENCOUNTERS, IJKL_EQUIPMENT, IJKL_EXTRA_ROUTES,
    IJKL_HOMES, IJKL_MIN_OVERHEAD_CLEARANCE_M, IJKL_PA_CHAINS, IJKL_PLACEMENTS, IJKL_REFUGES,
    IJKL_ROUTES, IJKL_SEPARATED_CROSSINGS, IJKL_VEHICLES, K2_COACH_BAYS, K2_COACH_SEATS,
    K2_CROW_POS, K2_SEATS_PER_BAY, L4_EEL_POS, PowerChoice, ReedPortTideState, export_ijkl_layout,
};
use std::collections::BTreeSet;
use std::path::Path;

fn orient(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

fn on_segment(a: (f64, f64), b: (f64, f64), p: (f64, f64)) -> bool {
    let eps = 1e-6;
    p.0 >= a.0.min(b.0) - eps
        && p.0 <= a.0.max(b.0) + eps
        && p.1 >= a.1.min(b.1) - eps
        && p.1 <= a.1.max(b.1) + eps
}

fn segments_touch_or_cross(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)) -> bool {
    let eps = 1e-6;
    let same = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).abs() < eps && (p.1 - q.1).abs() < eps;
    if same(a, c) || same(a, d) || same(b, c) || same(b, d) {
        return false;
    }
    let o1 = orient(a, b, c);
    let o2 = orient(a, b, d);
    let o3 = orient(c, d, a);
    let o4 = orient(c, d, b);
    if ((o1 > eps && o2 < -eps) || (o1 < -eps && o2 > eps))
        && ((o3 > eps && o4 < -eps) || (o3 < -eps && o4 > eps))
    {
        return true;
    }
    (o1.abs() <= eps && on_segment(a, b, c))
        || (o2.abs() <= eps && on_segment(a, b, d))
        || (o3.abs() <= eps && on_segment(c, d, a))
        || (o4.abs() <= eps && on_segment(c, d, b))
}

fn is_declared_separation(id_a: &str, id_b: &str) -> bool {
    IJKL_SEPARATED_CROSSINGS.iter().any(|sc| {
        (sc.upper_route == id_a && sc.lower_route == id_b)
            || (sc.upper_route == id_b && sc.lower_route == id_a)
    })
}

#[test]
fn ijkl_anchors_cells_atlas_terrain_and_home_check() {
    assert_eq!(IJKL_PLACEMENTS.len(), 20);
    assert_eq!(IJKL_REFUGES, ["I1", "J1", "K2", "L2"]);
    assert_eq!(IJKL_PA_CHAINS.len(), 4);
    assert_eq!(I1_SPAWN_POS, (944.0, 964.0));
    assert_eq!(I1_ATLAS_CAR_POS, (940.5, 979.0));
    assert_eq!(I1_DOOR_LOCAL_Z_M, [36.0, 46.0]);
    assert_eq!(I2_PAD_CENTER_POS, (1000.0, 1000.0));
    assert_eq!(K2_CROW_POS, (4898.0, 1168.0));
    assert_eq!(L4_EEL_POS, (7722.0, 1266.0));

    for p in &IJKL_PLACEMENTS {
        assert_eq!(p.asset_status, AssetReadiness::RealGlbOnDisk, "{}", p.name);
        assert_eq!(
            cell_of_m(p.east_m, p.north_m),
            p.expected_cell,
            "{:?}",
            p.id
        );
        if p.id.is_outpost() {
            let op = outpost(p.id).expect("outpost in atlas");
            let c = op.coord();
            assert!((c.east * 1000.0 - p.east_m).abs() < 0.5, "{:?}", p.id);
            assert!((c.north * 1000.0 - p.north_m).abs() < 0.5, "{:?}", p.id);
        } else {
            assert_eq!(anchor_elevation(p.id), p.elev_m, "elevation {:?}", p.id);
            let lm = landmark(p.id).expect("landmark in atlas");
            assert!(
                (lm.coord.east * 1000.0 - p.east_m).abs() < 0.5,
                "{:?}",
                p.id
            );
            assert!(
                (lm.coord.north * 1000.0 - p.north_m).abs() < 0.5,
                "{:?}",
                p.id
            );
        }
    }

    assert_eq!(IJKL_HOMES.len(), 24);
    let mismatches = IJKL_HOMES
        .iter()
        .filter(|h| h.phase11_anchor_mismatch.is_some())
        .count();
    assert_eq!(mismatches, 19, "Home-check.csv lists 19 IJKL disagreements");
    let home_ids: BTreeSet<&str> = IJKL_HOMES.iter().map(|h| h.id).collect();
    assert_eq!(home_ids.len(), 24);
    for h in &IJKL_HOMES {
        assert_eq!(h.asset_status, AssetReadiness::RealGlbOnDisk, "{}", h.id);
        assert!((0.0..=8000.0).contains(&h.east_m), "{}", h.id);
        assert!((0.0..=2000.0).contains(&h.north_m), "{}", h.id);
    }
}

#[test]
fn ijkl_routes_no_unseparated_crossings_and_grade_limits() {
    let all_routes: Vec<_> = IJKL_ROUTES.iter().chain(IJKL_EXTRA_ROUTES.iter()).collect();
    assert_eq!(all_routes.len(), 29);

    for r in &all_routes {
        assert!(r.points.len() >= 2, "{}", r.id);
        assert!(r.horizontal_length_m() > 10.0, "{}", r.id);
        if r.lane_class.is_vehicle_route() {
            assert!(
                r.max_grade_pct() <= 10.0,
                "route {} exceeds 10% grade: {:.2}%",
                r.id,
                r.max_grade_pct()
            );
        }
    }

    for sc in &IJKL_SEPARATED_CROSSINGS {
        assert!(!sc.creates_junction, "{}", sc.id);
        assert!(sc.clearance_m >= IJKL_MIN_OVERHEAD_CLEARANCE_M, "{}", sc.id);
    }

    for i in 0..all_routes.len() {
        for j in (i + 1)..all_routes.len() {
            let a = all_routes[i];
            let b = all_routes[j];
            if a.lane_class == LaneClass::OverheadLine || b.lane_class == LaneClass::OverheadLine {
                if is_declared_separation(a.id, b.id) {
                    continue;
                }
                continue;
            }
            for wa in a.points.windows(2) {
                for wb in b.points.windows(2) {
                    assert!(
                        !segments_touch_or_cross(
                            (wa[0].east_m, wa[0].north_m),
                            (wa[1].east_m, wa[1].north_m),
                            (wb[0].east_m, wb[0].north_m),
                            (wb[1].east_m, wb[1].north_m),
                        ),
                        "Unseparated ground crossing between {} and {}",
                        a.id,
                        b.id
                    );
                }
            }
        }
    }

    for dc in &IJKL_DECISION_CADENCE {
        let s = dc.spacing_m();
        assert!(
            (DECISION_SPACING_MIN_M..=DECISION_SPACING_MAX_M).contains(&s),
            "Decision spacing out of bounds for {}: {:.1} m",
            dc.route_id,
            s
        );
    }
}

#[test]
fn ijkl_encounters_bosses_choices_and_tide() {
    assert_eq!(IJKL_ENCOUNTERS.len(), 16);
    for enc in &IJKL_ENCOUNTERS {
        assert_eq!(
            enc.computed_points(),
            Some(enc.total_points),
            "{}",
            enc.beat
        );
        assert!(
            enc.total_bodies() <= MAX_ACTIVE_INFECTED,
            "{} exceeds active cap",
            enc.beat
        );
    }

    assert_eq!(K2_COACH_BAYS * K2_SEATS_PER_BAY, K2_COACH_SEATS);
    assert_eq!(K2_COACH_SEATS, 48);

    // Choices
    assert!(PowerChoice::Clinic.grants_m33_lit_shutter_path());
    assert!(PowerChoice::Market.grants_m31_ration_cache());
    assert_ne!(ChairChoice::KeepSaye, ChairChoice::Council);

    // Boss B01
    assert_eq!(B01_LANTERN_TELEGRAPH_S, 1.6);
    assert_eq!((B01_YARD_WIDTH_M, B01_YARD_DEPTH_M), (60.0, 34.0));
    let mut b01 = B01ConductorState::default();
    assert!(!b01.is_resolved());
    assert!(b01.under_platform_crawl_safe);
    b01.shoulder_plate_dislodged = true;
    b01.harness_damage = B01_HARNESS_DAMAGE;
    assert!(b01.is_resolved());

    // Boss B07
    assert_eq!(B07_CABLE_TELEGRAPH_S, 1.2);
    let mut b07 = B07CoupledState::default();
    assert!(!b07.is_resolved());
    b07.shackle_a_damage = B07_SHACKLE_DAMAGE_EACH;
    b07.shackle_b_damage = B07_SHACKLE_DAMAGE_EACH;
    assert!(b07.is_resolved());

    // Boss B02
    assert_eq!(B02_SWEEP_TELEGRAPH_S, 1.3);
    assert_eq!(B02_FLOAT_KNOT_COUNT, 2);
    assert_eq!(B02_PONTOON_COUNT, 3);
    assert_eq!(B02_MISSED_GRAPPLE_HP_COST, 15);
    let mut b02 = B02NetMotherState::default();
    assert!(b02.lifering_visible_from_water);
    assert_eq!(b02.corner_ladders_accessible, 4);
    b02.mooring_handles_pulled = 2;
    b02.float_knot_damage = [B02_FLOAT_KNOT_DAMAGE, B02_FLOAT_KNOT_DAMAGE];
    assert!(b02.is_resolved());

    // Boss B10
    assert_eq!(B10_SLEEVE_TELEGRAPH_S, 1.4);
    let b10 = B10WaxKeeperState {
        blank_docket_slipped: true,
        trolley_under_mast: true,
        stamp_board_damage: B10_STAMP_BOARD_DAMAGE,
        ..Default::default()
    };
    assert!(b10.is_resolved());

    // Reed Port tide invariants
    let tide = ReedPortTideState {
        level_m: -1.5,
        high_catwalk_restored: true,
        l4_bridge_raised: true,
        s08_deferred: true,
    };
    assert!(tide.low_lock_walkable());
    assert!(tide.can_open_l4_h1_bridge(12));
    assert!(!tide.can_open_l4_h1_bridge(11));
}

#[test]
fn ijkl_vehicles_equipment_and_export_json() {
    assert_eq!(IJKL_VEHICLES.len(), 44);
    let veh_ids: BTreeSet<&str> = IJKL_VEHICLES.iter().map(|v| v.id).collect();
    assert_eq!(veh_ids.len(), 44);
    for v in &IJKL_VEHICLES {
        assert_eq!(v.readiness, AssetReadiness::RealGlbOnDisk, "{}", v.id);
    }

    assert_eq!(IJKL_EQUIPMENT.len(), 36);
    for eq in &IJKL_EQUIPMENT {
        assert_eq!(eq.readiness, AssetReadiness::RealGlbOnDisk, "{}", eq.code);
    }

    let layout = export_ijkl_layout();
    assert_eq!(layout.anchors.len(), 20);
    assert_eq!(layout.homes.len(), 24);
    assert_eq!(layout.routes.len(), 29);
    assert_eq!(layout.vehicles.len(), 44);
    assert_eq!(layout.encounters.len(), 16);

    let json = serde_json::to_string_pretty(&layout).expect("serialize ijkl layout");
    let out_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/districts_ijkl_layout.json");
    std::fs::write(&out_path, format!("{json}\n")).expect("write districts_ijkl_layout.json");
}
