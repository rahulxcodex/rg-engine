//! Comprehensive verification tests for District A (Crown Mine) & District B (Pine Line):
//! coordinates, atlas & terrain parity, 65 m lift, 10% grades, zero crossings/collinear overlaps,
//! overhead chair-line clearance, 120–220 m decision spacing, encounter budgets, sound guards,
//! broken-glass B3 acoustic gate, fleet/vehicle invariants, real GLB headers, and JSON export.

use second_bell::systems::fleet::FLEET_ASSIGNMENTS;
use second_bell::systems::terrain::anchor_elevation;
use second_bell::valley::atlas::{landmark, outpost};
use second_bell::valley::districts_ab::{
    A2_TO_A3_LIFT_RISE_M, AB_DECISION_CADENCE, AB_ENCOUNTERS, AB_EQUIPMENT, AB_PA_CHAINS,
    AB_PLACEMENTS, AB_ROUTES, AB_SEPARATED_CROSSINGS, AB_VEHICLES, AssetReadiness,
    B4_DEER_CLEAR_POS, B4_DEER_HIND_POS, CALM_GAP_SECONDS, DECISION_SPACING_MAX_M,
    DECISION_SPACING_MIN_M, INFECTED_RULES, MAX_ACTIVE_INFECTED, MIN_OFFVIEW_APPROACH_M,
    SEARCH_TIMEOUT_SECONDS, b3_acoustic_state, b3_splice_audio_audible, cell_of_m,
    export_ab_layout, s18_bunk_room_accessible, sound_rules,
};
use second_bell::valley::{AnchorId, DistrictId};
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
    // Sharing an endpoint is allowed; interior crossings, T-junctions, and collinear overlaps are not.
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

#[test]
fn district_ab_anchor_cells_atlas_terrain_parity_and_65m_lift() {
    for p in &AB_PLACEMENTS {
        assert_eq!(cell_of_m(p.east_m, p.north_m), p.expected_cell);
        if p.id.is_outpost() {
            let elev = anchor_elevation(p.id);
            assert!(
                elev.is_finite() && elev > 100.0 && elev < 300.0,
                "outpost {:?} elevation out of plausible range: {}",
                p.id,
                elev
            );
            let op = outpost(p.id).expect("outpost in atlas");
            let c = op.coord();
            assert!((c.east * 1000.0 - p.east_m).abs() < 0.5);
            assert!((c.north * 1000.0 - p.north_m).abs() < 0.5);
        } else {
            assert_eq!(
                anchor_elevation(p.id),
                p.elev_m,
                "terrain::anchor_elevation out of sync for {:?}",
                p.id
            );
            let lm = landmark(p.id).expect("landmark in atlas");
            assert!((lm.coord.east * 1000.0 - p.east_m).abs() < 0.5);
            assert!((lm.coord.north * 1000.0 - p.north_m).abs() < 0.5);
        }
    }
    let a2 = anchor_elevation(AnchorId::new(DistrictId::A, 2));
    let a3 = anchor_elevation(AnchorId::new(DistrictId::A, 3));
    assert_eq!(a2, 160.0);
    assert_eq!(a3 - a2, A2_TO_A3_LIFT_RISE_M);
    assert_eq!(A2_TO_A3_LIFT_RISE_M, 65.0);
}

#[test]
fn routes_endpoints_grades_decision_spacing_and_crossings() {
    for route in &AB_ROUTES {
        assert!(route.bidirectional);
        if route.lane_class.is_vehicle_route() {
            assert!(
                route.max_grade_pct() <= 10.0,
                "{} grade {:.2}%",
                route.id,
                route.max_grade_pct()
            );
        }
        // Self-intersection check
        let pts = route.points;
        for i in 0..pts.len().saturating_sub(1) {
            for j in (i + 2)..pts.len().saturating_sub(1) {
                assert!(
                    !segments_touch_or_cross(
                        (pts[i].east_m, pts[i].north_m),
                        (pts[i + 1].east_m, pts[i + 1].north_m),
                        (pts[j].east_m, pts[j].north_m),
                        (pts[j + 1].east_m, pts[j + 1].north_m),
                    ),
                    "self-intersection in {}",
                    route.id
                );
            }
        }
        // Endpoint parity with AB_PLACEMENTS when endpoint is in A/B
        let check_end = |label: &str, rp: (f64, f64)| {
            if let Some(a) = AB_PLACEMENTS
                .iter()
                .find(|p| format!("{}{}", p.id.district.code(), p.id.number) == label)
            {
                assert!((a.east_m - rp.0).abs() < 0.01 && (a.north_m - rp.1).abs() < 0.01);
            }
        };
        let first = pts.first().expect("non-empty route");
        let last = pts.last().expect("non-empty route");
        check_end(route.from, (first.east_m, first.north_m));
        check_end(route.to, (last.east_m, last.north_m));
    }

    // Cross-route intersection & collinear/T-junction check
    for (i, ra) in AB_ROUTES.iter().enumerate() {
        for rb in AB_ROUTES.iter().skip(i + 1) {
            let declared_sep = AB_SEPARATED_CROSSINGS.iter().any(|s| {
                !s.creates_junction
                    && ((s.upper_route == ra.id && s.lower_route == rb.id)
                        || (s.upper_route == rb.id && s.lower_route == ra.id))
            });
            if declared_sep {
                continue;
            }
            for wa in ra.points.windows(2) {
                for wb in rb.points.windows(2) {
                    assert!(
                        !segments_touch_or_cross(
                            (wa[0].east_m, wa[0].north_m),
                            (wa[1].east_m, wa[1].north_m),
                            (wb[0].east_m, wb[0].north_m),
                            (wb[1].east_m, wb[1].north_m),
                        ),
                        "crossing/overlap between {} and {}",
                        ra.id,
                        rb.id
                    );
                }
            }
        }
    }

    // Verify ALL declared separated crossings achieve >= clearance_m vertically
    for sep in &AB_SEPARATED_CROSSINGS {
        assert!(!sep.creates_junction);
        let upper = AB_ROUTES
            .iter()
            .find(|r| r.id == sep.upper_route)
            .expect("upper");
        let lower = AB_ROUTES
            .iter()
            .find(|r| r.id == sep.lower_route)
            .expect("lower");
        let up = upper.sample_at_t(0.5).expect("upper mid");
        let lo = lower.sample_at_t(0.5).expect("lower mid");
        assert!(
            up.elev_m - lo.elev_m >= sep.clearance_m,
            "{}: actual clearance {:.2} m < required {:.2} m",
            sep.id,
            up.elev_m - lo.elev_m,
            sep.clearance_m
        );
    }

    // Verify 120–220 m decision cadence AND length parity across all non-vista ground routes
    for cad in &AB_DECISION_CADENCE {
        let route = AB_ROUTES
            .iter()
            .find(|r| r.id == cad.route_id)
            .expect("cadence route");
        let actual_len = route.horizontal_length_m();
        assert!(
            (cad.total_length_m - actual_len).abs() < 1.0,
            "{} declared len {:.1} m != actual {:.2} m",
            cad.route_id,
            cad.total_length_m,
            actual_len
        );
        let spacing = cad.spacing_m();
        assert!(
            (DECISION_SPACING_MIN_M..=DECISION_SPACING_MAX_M).contains(&spacing),
            "{} spacing {:.1} m outside 120–220 m",
            cad.route_id,
            spacing
        );
    }
}

#[test]
fn encounter_budgets_sound_guards_and_b3_broken_glass_gate() {
    assert_eq!(INFECTED_RULES.len(), 10);
    for enc in &AB_ENCOUNTERS {
        assert_eq!(enc.computed_points(), Some(enc.total_points));
        assert!(enc.total_bodies() <= MAX_ACTIVE_INFECTED);
    }
    assert_eq!(sound_rules::CROUCH_RADIUS_M, 3.0);
    assert_eq!(sound_rules::BELL_CARRIER_ALERT_M, 45.0);
    assert_eq!(CALM_GAP_SECONDS, 6.0);
    assert_eq!(SEARCH_TIMEOUT_SECONDS, 12.0);
    assert_eq!(MIN_OFFVIEW_APPROACH_M, 30.0);
    assert_eq!(sound_rules::effective_radius_m(-10.0, 0, false), 0.0);
    assert_eq!(sound_rules::effective_radius_m(f64::NAN, 0, false), 0.0);
    assert!(
        (sound_rules::effective_radius_m(sound_rules::PA_RADIUS_M, 0, false) - 150.0).abs() < 1e-6
    );
    assert!(
        (sound_rules::effective_radius_m(sound_rules::HORN_RADIUS_M, 1, false) - 40.0).abs() < 1e-6
    );
    assert!(
        (sound_rules::effective_radius_m(sound_rules::HORN_RADIUS_M, 0, true) - 60.0).abs() < 1e-6
    );

    assert!(!b3_splice_audio_audible(21, true));
    assert!(!b3_splice_audio_audible(21, false));
    let intact = b3_acoustic_state(22, true);
    let broken = b3_acoustic_state(22, false);
    assert!(intact.splice_audible && intact.captions_available && intact.voice_outcomes_available);
    assert!(broken.splice_audible && broken.captions_available && broken.voice_outcomes_available);
    assert_eq!(intact.attenuation_factor, 0.5);
    assert_eq!(broken.attenuation_factor, 1.0);
    assert!(!s18_bunk_room_accessible(false));
    assert!(s18_bunk_room_accessible(true));
    assert_eq!(AB_PA_CHAINS, [("A3", "A4"), ("B2", "B3")]);
    assert_eq!(B4_DEER_CLEAR_POS, (3722.0, 4738.0));
    assert!(B4_DEER_HIND_POS.0 > B4_DEER_CLEAR_POS.0);
}

#[test]
fn fleet_equipment_readiness_and_json_layout_export() {
    let mut ids = BTreeSet::new();
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    for v in &AB_VEHICLES {
        assert!(ids.insert(v.id), "duplicate vehicle ID {}", v.id);
        assert!(v.east_m >= 0.0 && v.east_m <= 4000.0);
        assert!(v.north_m >= 4000.0 && v.north_m <= 6000.0);
        // Every parked vehicle must clear all non-overhead route edges by at least 3.0 m
        for r in &AB_ROUTES {
            if r.lane_class == second_bell::valley::districts_ab::LaneClass::OverheadLine {
                continue;
            }
            let hw = r.lane_class.total_width_m() * 0.5;
            for w in r.points.windows(2) {
                let (ax, ay, bx, by) = (w[0].east_m, w[0].north_m, w[1].east_m, w[1].north_m);
                let (vx, vy) = (bx - ax, by - ay);
                let denom = vx * vx + vy * vy;
                let t = if denom < 1e-6 {
                    0.0
                } else {
                    (((v.east_m - ax) * vx + (v.north_m - ay) * vy) / denom).clamp(0.0, 1.0)
                };
                let edge_dist = ((v.east_m - (ax + t * vx)).hypot(v.north_m - (ay + t * vy))) - hw;
                assert!(
                    edge_dist >= 3.0,
                    "vehicle {} at ({},{}) too close ({:.2} m) to route {}",
                    v.id,
                    v.east_m,
                    v.north_m,
                    edge_dist,
                    r.id
                );
            }
        }
        if matches!(
            v.readiness,
            AssetReadiness::RealGlbOnDisk | AssetReadiness::GenericStandIn
        ) {
            let full = repo_root.join(v.glb_rel_path);
            let bytes = std::fs::read(&full)
                .unwrap_or_else(|e| panic!("missing GLB {}: {}", full.display(), e));
            assert!(
                bytes.starts_with(b"glTF"),
                "non-binary LFS pointer {}",
                full.display()
            );
        }
    }
    let stand_ins = AB_VEHICLES
        .iter()
        .filter(|v| v.readiness == AssetReadiness::GenericStandIn)
        .count();
    assert_eq!(
        stand_ins, 4,
        "4 stripped hatchback stand-ins must be tagged GenericStandIn"
    );
    assert!(FLEET_ASSIGNMENTS.iter().any(|f| {
        f.asset == "p6_art20_maintenance_jeep" && f.anchor == AnchorId::new(DistrictId::B, 2)
    }));
    assert_eq!(AB_EQUIPMENT.len(), 8);

    // Emit canonical layout JSON consumed directly by build_districts_ab_map.py
    let layout = export_ab_layout();
    assert_eq!(layout.anchors.len(), 10);
    assert_eq!(layout.routes.len(), 15);
    assert_eq!(layout.vehicles.len(), 16);
    assert_eq!(layout.encounters.len(), 9);
    let out_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/districts_ab_layout.json");
    let json = serde_json::to_string_pretty(&layout).expect("serialize layout");
    std::fs::write(&out_path, json).expect("write layout json");
}
