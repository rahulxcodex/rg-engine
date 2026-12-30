//! Comprehensive verification tests for District F (Civic Steps), District G (Crosswire),
//! and District H (East Works):
//! coordinates, atlas & terrain parity, `Home-check.csv` reconciliation (11 disagreements),
//! zero accidental ground route crossings, grade-separated crossings (G figure-eight balcony walk,
//! H truck underpass, H3-G1 rooftop cable walk), no illegal H1-G4 border gate, 10% vehicle grades,
//! 120-220 m decision spacing, encounter budgets, B03/B06 boss state machines, M27 CREW rules,
//! vehicle edge clearances, wildlife coordinates, equipment readiness, and JSON layout export.

use second_bell::systems::terrain::anchor_elevation;
use second_bell::valley::atlas::{landmark, outpost};
use second_bell::valley::districts_ab::{
    AssetReadiness, DECISION_SPACING_MAX_M, DECISION_SPACING_MIN_M, LaneClass, MAX_ACTIVE_INFECTED,
    cell_of_m,
};
use second_bell::valley::districts_fgh::{
    B03_DASH_TELEGRAPH_S, B03_PHASE2_PACK_SIZE, B03_PHASE2_WALKER_PACKS, B03_ROPE_BUCKLE_COUNT,
    B03_ROPE_BUCKLE_HP, B03UsherState, B06_COOLING_BAY_COUNT, B06_RIVET_CLUSTER_DAMAGE,
    B06_SWEEP_TELEGRAPH_S, B06ApronState, CrewBrakeChoice, F1_HOOK_GROUPS, F1_HOTEL_KEY_HOOK_COUNT,
    F2_DISPUTED_TAG_NUMBER, F4_CROW_POS, FGH_DECISION_CADENCE, FGH_ENCOUNTERS, FGH_EQUIPMENT,
    FGH_EXTRA_ROUTES, FGH_HOMES, FGH_MIN_OVERHEAD_CLEARANCE_M, FGH_PA_CHAINS, FGH_PLACEMENTS,
    FGH_REFUGES, FGH_ROUTES, FGH_SEPARATED_CROSSINGS, FGH_VEHICLES, G_S11_BELL_CUP_COUNT,
    G_S11_DEAD_CUP_INDEX, H_S10_PACKET_COUNT, H1_CROW_POS, H1_G4_DIRECT_BORDER_GATE_ALLOWED,
    export_fgh_layout,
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
    FGH_SEPARATED_CROSSINGS.iter().any(|sc| {
        (sc.upper_route == id_a && sc.lower_route == id_b)
            || (sc.upper_route == id_b && sc.lower_route == id_a)
    })
}

fn segment_intersection_xy(
    a: (f64, f64),
    b: (f64, f64),
    c: (f64, f64),
    d: (f64, f64),
) -> Option<(f64, f64)> {
    let r = (b.0 - a.0, b.1 - a.1);
    let s = (d.0 - c.0, d.1 - c.1);
    let denom = r.0 * s.1 - r.1 * s.0;
    if denom.abs() < 1e-6 {
        return None;
    }
    let t = ((c.0 - a.0) * s.1 - (c.1 - a.1) * s.0) / denom;
    let u = ((c.0 - a.0) * r.1 - (c.1 - a.1) * r.0) / denom;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some((a.0 + t * r.0, a.1 + t * r.1))
    } else {
        None
    }
}

#[test]
fn fgh_anchors_cells_atlas_terrain_and_home_check() {
    assert_eq!(FGH_PLACEMENTS.len(), 15);
    for p in &FGH_PLACEMENTS {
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
            assert_eq!(
                anchor_elevation(p.id),
                p.elev_m,
                "terrain::anchor_elevation mismatch for {:?}",
                p.id
            );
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

    // Verify all 18 residential addresses and Home-check.csv mismatch count (3 F + 3 G + 5 H = 11)
    assert_eq!(FGH_HOMES.len(), 18);
    let mismatches: Vec<&str> = FGH_HOMES
        .iter()
        .filter(|h| h.phase11_anchor_mismatch.is_some())
        .map(|h| h.id)
        .collect();
    assert_eq!(
        mismatches,
        vec![
            "F02", "F03", "F04", "G01", "G03", "G06", "H01", "H02", "H03", "H05", "H06"
        ],
        "must reconcile all 11 F/G/H disagreements from Home-check.csv"
    );
    // Double-check against actual Home-check.csv file on disk
    let csv = include_str!("../plan/map/districts/Home-check.csv");
    for h in &FGH_HOMES {
        let found = csv
            .lines()
            .any(|line| line.starts_with(&format!("{},", h.id)));
        assert_eq!(
            found,
            h.phase11_anchor_mismatch.is_some(),
            "Home-check.csv mismatch parity for {}",
            h.id
        );
    }

    // Verify refuge assignments: F1, G2, H1
    assert_eq!(FGH_REFUGES, ["F1", "G2", "H1"]);

    // M29 invariant: no direct H1-G4 border gate allowed
    const { assert!(!H1_G4_DIRECT_BORDER_GATE_ALLOWED) };
    for r in FGH_ROUTES.iter().chain(FGH_EXTRA_ROUTES.iter()) {
        assert!(
            !((r.from == "H1" && r.to == "G4") || (r.from == "G4" && r.to == "H1")),
            "illegal H1-G4 border gate detected: {}",
            r.id
        );
    }
}

#[test]
fn fgh_routes_have_no_accidental_crossings_and_legal_grades() {
    let all_routes: Vec<_> = FGH_ROUTES.iter().chain(FGH_EXTRA_ROUTES.iter()).collect();
    let mut ids = BTreeSet::new();
    for r in &all_routes {
        assert!(ids.insert(r.id), "duplicate route id {}", r.id);
        assert!(r.points.len() >= 2, "route {} needs >= 2 points", r.id);
        assert!(r.bidirectional, "route {} must stay bidirectional", r.id);
        if r.lane_class.is_vehicle_route() {
            let max_grade = r.max_grade_pct();
            assert!(
                max_grade < 10.0,
                "vehicle route {} exceeds 10% grade ({max_grade:.2}%)",
                r.id
            );
        }
    }

    // Check every pair of route segments for unexpected 2D intersections
    let mut declared_hits = BTreeSet::new();
    for i in 0..all_routes.len() {
        for j in (i + 1)..all_routes.len() {
            let a = all_routes[i];
            let b = all_routes[j];
            for sa in a.points.windows(2) {
                let p0 = (sa[0].east_m, sa[0].north_m);
                let p1 = (sa[1].east_m, sa[1].north_m);
                for sb in b.points.windows(2) {
                    let q0 = (sb[0].east_m, sb[0].north_m);
                    let q1 = (sb[1].east_m, sb[1].north_m);
                    if segments_touch_or_cross(p0, p1, q0, q1) {
                        assert!(
                            is_declared_separation(a.id, b.id),
                            "unexpected 2D crossing between {} and {} near {:?}",
                            a.id,
                            b.id,
                            segment_intersection_xy(p0, p1, q0, q1)
                        );
                        let (ix, iy) = segment_intersection_xy(p0, p1, q0, q1)
                            .expect("intersection coordinates");
                        let ta = ((ix - p0.0).hypot(iy - p0.1) / (p1.0 - p0.0).hypot(p1.1 - p0.1))
                            .clamp(0.0, 1.0);
                        let tb = ((ix - q0.0).hypot(iy - q0.1) / (q1.0 - q0.0).hypot(q1.1 - q0.1))
                            .clamp(0.0, 1.0);
                        let za = sa[0].elev_m + ta * (sa[1].elev_m - sa[0].elev_m);
                        let zb = sb[0].elev_m + tb * (sb[1].elev_m - sb[0].elev_m);
                        let dz = (za - zb).abs();
                        assert!(
                            dz >= FGH_MIN_OVERHEAD_CLEARANCE_M,
                            "real interpolated clearance {dz:.2} m < {FGH_MIN_OVERHEAD_CLEARANCE_M} m for {} x {} at ({ix:.1}, {iy:.1})",
                            a.id,
                            b.id
                        );
                        let sc = FGH_SEPARATED_CROSSINGS
                            .iter()
                            .find(|c| {
                                (c.upper_route == a.id && c.lower_route == b.id)
                                    || (c.upper_route == b.id && c.lower_route == a.id)
                            })
                            .expect("declared crossing");
                        assert!(
                            (sc.approx_east_m - ix).hypot(sc.approx_north_m - iy) < 2.0,
                            "stale coords for {}: declared ({}, {}) vs actual ({ix:.1}, {iy:.1})",
                            sc.id,
                            sc.approx_east_m,
                            sc.approx_north_m
                        );
                        assert!(
                            (sc.clearance_m - dz).abs() < 0.25,
                            "stale clearance for {}: declared {} vs actual {dz:.2}",
                            sc.id,
                            sc.clearance_m
                        );
                        let key = if a.id < b.id {
                            (a.id, b.id)
                        } else {
                            (b.id, a.id)
                        };
                        declared_hits.insert(key);
                    }
                }
            }
        }
    }
    assert_eq!(
        declared_hits.len(),
        FGH_SEPARATED_CROSSINGS.len(),
        "every declared separated crossing must correspond to an actual crossing"
    );

    // Check clearances and non-junction rule on every declared separated crossing
    for sc in &FGH_SEPARATED_CROSSINGS {
        assert!(
            !sc.creates_junction,
            "crossing {} must not create a junction",
            sc.id
        );
        assert!(
            sc.clearance_m >= FGH_MIN_OVERHEAD_CLEARANCE_M,
            "insufficient clearance on {} over {}: {} m",
            sc.upper_route,
            sc.lower_route,
            sc.clearance_m
        );
    }

    // Check decision cadence spacing (120-220 m) AND exact route horizontal length parity
    for dc in &FGH_DECISION_CADENCE {
        let route = all_routes
            .iter()
            .find(|r| r.id == dc.route_id)
            .expect("cadence route exists");
        assert!(!route.deliberate_vista);
        assert_ne!(route.lane_class, LaneClass::OverheadLine);
        let actual_len = route.horizontal_length_m();
        assert!(
            (dc.total_length_m - actual_len).abs() < 1.5,
            "cadence length mismatch for {}: declared {} vs actual {actual_len:.1}",
            dc.route_id,
            dc.total_length_m
        );
        let seg = dc.spacing_m();
        assert!(
            (DECISION_SPACING_MIN_M..=DECISION_SPACING_MAX_M).contains(&seg),
            "route {} decision spacing {seg:.1} m outside [{DECISION_SPACING_MIN_M}, {DECISION_SPACING_MAX_M}]",
            dc.route_id
        );
    }
}

#[test]
fn fgh_encounters_bosses_story_constants_and_pa_chains() {
    assert_eq!(FGH_PA_CHAINS, [("F1", "F2"), ("G2", "G3"), ("H1", "H2")]);
    assert_eq!(FGH_ENCOUNTERS.len(), 12);
    for enc in &FGH_ENCOUNTERS {
        let computed = enc.computed_points().expect("valid INF codes");
        assert_eq!(
            computed, enc.total_points,
            "point mismatch for {} {}",
            enc.site, enc.beat
        );
        let units = enc.total_bodies();
        assert!(units > 0 && units <= MAX_ACTIVE_INFECTED);
        assert!(
            computed <= 12,
            "encounter {} {} exceeds budget ({computed})",
            enc.site,
            enc.beat
        );
    }

    // B03 The Usher rules
    assert_eq!(B03_DASH_TELEGRAPH_S, 1.0);
    assert_eq!(B03_ROPE_BUCKLE_COUNT, 2);
    assert_eq!(B03_ROPE_BUCKLE_HP, 100);
    assert_eq!(B03_PHASE2_WALKER_PACKS * B03_PHASE2_PACK_SIZE, 6);
    let mut b03 = B03UsherState {
        stage_catches_tripped: 2,
        ..Default::default()
    };
    assert!(
        !b03.curtain_can_drop(),
        "curtain MUST wait on occupied seat"
    );
    assert!(!b03.is_resolved());
    b03.seat_occupied = false;
    assert!(b03.curtain_can_drop());
    assert!(b03.is_resolved());
    let b03_alt = B03UsherState {
        rope_buckles_broken: 2,
        ..Default::default()
    };
    assert!(
        b03_alt.is_resolved(),
        "two rope buckles resolve B03 even with occupied seat"
    );

    // B06 The Apron rules
    assert_eq!(B06_SWEEP_TELEGRAPH_S, 1.7);
    assert_eq!(B06_COOLING_BAY_COUNT, 2);
    assert_eq!(B06_RIVET_CLUSTER_DAMAGE, 260);
    let mut b06 = B06ApronState::default();
    assert!(!b06.is_resolved());
    b06.rivet_damage_dealt = 259;
    assert!(!b06.is_resolved());
    b06.rivet_damage_dealt = 260;
    assert!(b06.is_resolved());
    assert!(b06.inner_reopen_lever_available);

    // M27 CREW brake choice
    assert!(CrewBrakeChoice::HandBrake.suppresses_b07_motor_noise());
    assert_eq!(CrewBrakeChoice::HandBrake.lock_count(), 2);
    assert_eq!(CrewBrakeChoice::HandBrake.extra_runner_pairs(), 0);
    assert!(!CrewBrakeChoice::PoweredSwitch.suppresses_b07_motor_noise());
    assert_eq!(CrewBrakeChoice::PoweredSwitch.lock_count(), 1);
    assert_eq!(CrewBrakeChoice::PoweredSwitch.extra_runner_pairs(), 1);

    // Plan prop count invariants
    assert_eq!(F1_HOTEL_KEY_HOOK_COUNT, 48);
    assert_eq!(F1_HOOK_GROUPS, 6);
    assert_eq!(F2_DISPUTED_TAG_NUMBER, 49);
    assert_eq!(G_S11_BELL_CUP_COUNT, 6);
    assert_eq!(G_S11_DEAD_CUP_INDEX, 5);
    assert_eq!(H_S10_PACKET_COUNT, 12);
}

#[test]
fn fgh_vehicles_wildlife_equipment_and_json_export() {
    assert_eq!(FGH_VEHICLES.len(), 25);
    let mut seen_ids = BTreeSet::new();
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("repo root");

    // Edge clearance between any two vehicles >= 10 m
    for (i, v) in FGH_VEHICLES.iter().enumerate() {
        assert!(seen_ids.insert(v.id), "duplicate vehicle id {}", v.id);
        let anchor = FGH_PLACEMENTS
            .iter()
            .find(|p| format!("{}{}", p.id.district.code(), p.id.number) == v.anchor)
            .expect("vehicle anchor exists");
        let dist_to_anchor = (v.east_m - anchor.east_m).hypot(v.north_m - anchor.north_m);
        assert!(
            (18.0..=55.0).contains(&dist_to_anchor),
            "vehicle {} distance {dist_to_anchor:.1} m outside pullout band",
            v.id
        );
        for other in &FGH_VEHICLES[(i + 1)..] {
            let sep = (v.east_m - other.east_m).hypot(v.north_m - other.north_m);
            assert!(
                sep >= 12.0,
                "vehicles {} and {} too close ({sep:.1} m)",
                v.id,
                other.id
            );
        }
        assert!(
            repo_root.join(v.glb_rel_path).exists(),
            "vehicle GLB missing: {}",
            v.glb_rel_path
        );
    }

    // Named wildlife coords match plans
    assert_eq!(F4_CROW_POS, (2324.0, 2932.0));
    assert_eq!(H1_CROW_POS, (6568.0, 2476.0));

    // Equipment readiness honesty check (4 F + 3 G + 6 H = 13)
    assert_eq!(FGH_EQUIPMENT.len(), 13);
    let real_codes: BTreeSet<&str> = FGH_EQUIPMENT
        .iter()
        .filter(|e| e.readiness == AssetReadiness::RealGlbOnDisk)
        .map(|e| e.code)
        .collect();
    assert_eq!(
        real_codes,
        BTreeSet::from([
            "IC03", "IC13", "IC14", "IC40", "IC41", "IC42", "IC48", "IC50", "IC55", "IC58", "IC60",
            "IC62", "IC63",
        ])
    );

    // Export canonical JSON layout consumed by build_districts_fgh_map.py
    let bundle = export_fgh_layout();
    assert_eq!(bundle.anchors.len(), 15);
    assert_eq!(bundle.homes.len(), 18);
    assert_eq!(bundle.routes.len(), 22);
    assert_eq!(bundle.separated_crossings.len(), 4);
    assert_eq!(bundle.vehicles.len(), 25);
    assert_eq!(bundle.encounters.len(), 12);

    let out_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/districts_fgh_layout.json");
    let json = serde_json::to_string_pretty(&bundle).expect("serialize fgh layout");
    std::fs::write(&out_path, format!("{json}\n")).expect("write districts_fgh_layout.json");
    assert!(out_path.exists());
}
