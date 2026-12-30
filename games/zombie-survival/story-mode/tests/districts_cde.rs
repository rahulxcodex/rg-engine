//! Comprehensive verification tests for District C (Lake Vela), District D (Spill Crown),
//! and District E (Chalk Step):
//! coordinates, atlas & terrain parity, Lake Vela exclusion & raised foundations (C01/C03/C06),
//! pool/lake level separation, C4 3.6×2.4 m basket (8 marks), D4/B08 reversibility & Choir rules,
//! E3/B09 rules & switchback zero-crossing guarantee, 10% vehicle grades, 120–220 m decision spacing,
//! encounter budgets, vehicle edge clearances, real binary GLB headers, and JSON layout export.

use second_bell::systems::terrain::anchor_elevation;
use second_bell::valley::atlas::{landmark, outpost};
use second_bell::valley::districts_ab::{
    AssetReadiness, DECISION_SPACING_MAX_M, DECISION_SPACING_MIN_M, INFECTED_RULES, LaneClass,
    MAX_ACTIVE_INFECTED, cell_of_m,
};
use second_bell::valley::districts_cde::{
    B05_FLOAT_COUNT, B05_FLOAT_HP, B05_WHISTLE_TELEGRAPH_S, B08_CROWD_GROUP_SIZE, B08_CROWD_GROUPS,
    B08_REVERSAL_WARNING_S, B09_CLASP_COUNT, B09_CLASP_HP, B09_POUNCE_WINDUP_S, C3_POOL_DRAINED_M,
    C3_POOL_FULL_M, C3PoolState, C4_BASKET_DEPTH_M, C4_BASKET_FOOTPRINT_PAIRS, C4_BASKET_WIDTH_M,
    CDE_DECISION_CADENCE, CDE_ENCOUNTERS, CDE_EQUIPMENT, CDE_HOMES, CDE_PA_CHAINS, CDE_PLACEMENTS,
    CDE_ROUTES, CDE_SEPARATED_CROSSINGS, CDE_VEHICLES, ChairChoice, D_ARRIVAL_HUT_LAMPS,
    E2_E3_CRADLE_ROUTE, LAKE_VELA_SURFACE_M, M37_PASSENGERS_ALLOWED_ON_TEST_CAR,
    departures_reversible, e3_encounter_suppressed, export_cde_layout, inside_lake_vela_exclusion,
    m39_saye_interrupts,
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

#[test]
fn cde_anchors_cells_atlas_terrain_and_lake_exclusion() {
    for p in &CDE_PLACEMENTS {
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

    // Verify Phase 11 Lake Vela exclusion flags match exact mathematical check for C01–C06
    for h in &CDE_HOMES {
        let computed = inside_lake_vela_exclusion(h.east_m, h.north_m);
        if matches!(h.id, "C01" | "C03" | "C06") {
            assert!(
                h.in_lake_exclusion && h.raised_or_flooded_foundation,
                "{} must be flagged inside lake exclusion with raised/flooded foundation",
                h.id
            );
            assert!(
                !h.dry_upper_connection.is_empty(),
                "{} must specify dry upper connection",
                h.id
            );
            assert!(
                computed,
                "{} at ({}, {}) expected inside Phase 11 lake exclusion ellipse",
                h.id, h.east_m, h.north_m
            );
        } else {
            assert!(
                !h.in_lake_exclusion,
                "{} unexpectedly flagged in lake",
                h.id
            );
        }
    }
}

#[test]
fn cde_routes_zero_crossings_grades_overhead_clearance_and_cadence() {
    let mut all_routes: Vec<_> = CDE_ROUTES.iter().collect();
    all_routes.push(&E2_E3_CRADLE_ROUTE);

    for route in &all_routes {
        assert!(route.bidirectional);
        if route.lane_class.is_vehicle_route() {
            assert!(
                route.max_grade_pct() <= 10.0,
                "{} grade {:.2}% exceeds 10%",
                route.id,
                route.max_grade_pct()
            );
        }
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
        // Endpoint parity with CDE_PLACEMENTS when endpoint is in C/D/E
        let check_end = |label: &str, rp: (f64, f64)| {
            if let Some(a) = CDE_PLACEMENTS
                .iter()
                .find(|p| format!("{}{}", p.id.district.code(), p.id.number) == label)
            {
                assert!(
                    (a.east_m - rp.0).abs() < 0.01 && (a.north_m - rp.1).abs() < 0.01,
                    "route {} endpoint {} mismatch",
                    route.id,
                    label
                );
            }
        };
        let first = pts.first().expect("non-empty route");
        let last = pts.last().expect("non-empty route");
        check_end(route.from, (first.east_m, first.north_m));
        check_end(route.to, (last.east_m, last.north_m));
    }

    // Zero ground-route crossings across all C, D, E routes
    for (i, ra) in all_routes.iter().enumerate() {
        for rb in all_routes.iter().skip(i + 1) {
            if ra.lane_class == LaneClass::OverheadLine || rb.lane_class == LaneClass::OverheadLine
            {
                continue;
            }
            let declared_sep = CDE_SEPARATED_CROSSINGS.iter().any(|s| {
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

    // Declared separated crossing clearance check
    for sep in &CDE_SEPARATED_CROSSINGS {
        assert!(!sep.creates_junction);
        let upper = all_routes
            .iter()
            .find(|r| r.id == sep.upper_route)
            .expect("upper");
        let lower = all_routes
            .iter()
            .find(|r| r.id == sep.lower_route)
            .expect("lower");
        let mut found_clearance: Option<f64> = None;
        for wa in upper.points.windows(2) {
            for wb in lower.points.windows(2) {
                let (x1, y1, z1) = (wa[0].east_m, wa[0].north_m, wa[0].elev_m);
                let (x2, y2, z2) = (wa[1].east_m, wa[1].north_m, wa[1].elev_m);
                let (x3, y3, z3) = (wb[0].east_m, wb[0].north_m, wb[0].elev_m);
                let (x4, y4, z4) = (wb[1].east_m, wb[1].north_m, wb[1].elev_m);
                let denom = (x1 - x2) * (y3 - y4) - (y1 - y2) * (x3 - x4);
                if denom.abs() < 1e-9 {
                    continue;
                }
                let t = ((x1 - x3) * (y3 - y4) - (y1 - y3) * (x3 - x4)) / denom;
                let u = ((x1 - x3) * (y1 - y2) - (y1 - y3) * (x1 - x2)) / denom;
                if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                    let zu = z1 + t * (z2 - z1);
                    let zl = z3 + u * (z4 - z3);
                    found_clearance = Some(zu - zl);
                }
            }
        }
        let clr = found_clearance.unwrap_or_else(|| {
            let up = upper.sample_at_t(0.5).expect("upper mid");
            let lo = lower.sample_at_t(0.5).expect("lower mid");
            up.elev_m - lo.elev_m
        });
        assert!(
            clr >= sep.clearance_m,
            "{}: clearance {:.2} m < {:.2} m",
            sep.id,
            clr,
            sep.clearance_m
        );
    }

    // Verify 120–220 m decision spacing cadence and route length parity
    for cad in &CDE_DECISION_CADENCE {
        let route = all_routes
            .iter()
            .find(|r| r.id == cad.route_id)
            .expect("cadence route");
        let actual_len = route.horizontal_length_m();
        assert!(
            (cad.total_length_m - actual_len).abs() < 1.5,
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

    // Verify C2_C3_HighOuter keeps deep lake outside (lake_dist >= 0.90 along outer path)
    let high_outer = CDE_ROUTES
        .iter()
        .find(|r| r.id == "C2_C3_HighOuter")
        .expect("high outer");
    for pt in &high_outer.points[1..high_outer.points.len() - 1] {
        assert!(
            !inside_lake_vela_exclusion(pt.east_m, pt.north_m),
            "C2_C3_HighOuter midpoint ({}, {}) dips inside deep Lake Vela!",
            pt.east_m,
            pt.north_m
        );
    }
}

#[test]
fn cde_pool_lake_separation_bosses_and_mission_gates() {
    // Pool drain strictly independent of Lake Vela water level
    let mut pool = C3PoolState::default();
    assert_eq!(pool.lake_level_m, LAKE_VELA_SURFACE_M);
    assert_eq!(pool.pool_level_m, C3_POOL_FULL_M);
    pool.open_valve(2); // either order allowed
    assert!(!pool.is_drained());
    assert_eq!(pool.lake_level_m, LAKE_VELA_SURFACE_M);
    assert!(pool.pool_level_m < C3_POOL_FULL_M && pool.pool_level_m > C3_POOL_DRAINED_M);
    pool.open_valve(1);
    assert!(pool.is_drained());
    assert_eq!(pool.pool_level_m, C3_POOL_DRAINED_M);
    assert_eq!(pool.lake_level_m, LAKE_VELA_SURFACE_M);
    assert!(!pool.b05_resolved());
    pool.floats_broken = B05_FLOAT_COUNT;
    assert!(pool.b05_resolved());
    assert_eq!(B05_FLOAT_HP, 75);
    assert_eq!(B05_WHISTLE_TELEGRAPH_S, 1.5);

    // C4 basket specs & M37 ballast-only rule
    assert_eq!((C4_BASKET_WIDTH_M, C4_BASKET_DEPTH_M), (3.6, 2.4));
    assert_eq!(C4_BASKET_FOOTPRINT_PAIRS, 8);
    const _: () = assert!(!M37_PASSENGERS_ALLOWED_ON_TEST_CAR);

    // D / B08 Choir & arrival hut & M38/M39/M40B reversibility
    assert_eq!(B08_REVERSAL_WARNING_S, 2.0);
    assert_eq!(B08_CROWD_GROUPS * B08_CROWD_GROUP_SIZE, 12);
    assert_eq!(D_ARRIVAL_HUT_LAMPS, 8);
    assert!(departures_reversible("M38A"));
    assert!(departures_reversible("M39D"));
    assert!(!departures_reversible("M40B"));
    assert!(!m39_saye_interrupts(ChairChoice::KeepSaye, true));
    assert!(m39_saye_interrupts(ChairChoice::KeepSaye, false));
    assert!(m39_saye_interrupts(ChairChoice::Council, true));

    // E3 / B09 White Dog & S15 suppression
    assert_eq!(B09_POUNCE_WINDUP_S, 0.9);
    assert_eq!(B09_CLASP_COUNT, 2);
    assert_eq!(B09_CLASP_HP, 80);
    assert!(e3_encounter_suppressed(true));
    assert!(!e3_encounter_suppressed(false));

    // Encounter budgets
    assert_eq!(INFECTED_RULES.len(), 10);
    for enc in &CDE_ENCOUNTERS {
        assert_eq!(
            enc.computed_points(),
            Some(enc.total_points),
            "{} {}",
            enc.site,
            enc.beat
        );
        assert!(enc.total_bodies() <= MAX_ACTIVE_INFECTED);
    }
    assert_eq!(CDE_PA_CHAINS, [("C2", "C3"), ("D1", "D2"), ("E1", "E2")]);
}

#[test]
fn cde_vehicles_equipment_glbs_and_json_export() {
    let mut ids = BTreeSet::new();
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");

    for v in &CDE_VEHICLES {
        assert!(ids.insert(v.id), "duplicate vehicle ID {}", v.id);
        for r in &CDE_ROUTES {
            if r.lane_class == LaneClass::OverheadLine {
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
                let edge_dist = (v.east_m - (ax + t * vx)).hypot(v.north_m - (ay + t * vy)) - hw;
                assert!(
                    edge_dist >= 3.0,
                    "vehicle {} at ({}, {}) too close ({:.2} m) to route {}",
                    v.id,
                    v.east_m,
                    v.north_m,
                    edge_dist,
                    r.id
                );
            }
        }
        assert_eq!(v.readiness, AssetReadiness::RealGlbOnDisk);
        let full = repo_root.join(v.glb_rel_path);
        let bytes = std::fs::read(&full)
            .unwrap_or_else(|e| panic!("missing GLB {}: {}", full.display(), e));
        assert!(
            bytes.starts_with(b"glTF"),
            "non-binary LFS pointer {}",
            full.display()
        );
    }

    assert_eq!(CDE_EQUIPMENT.len(), 8);
    for (code, rel) in [
        (
            "IC32",
            "blender/exports/phase13_cde_assets/equipment/IC32_Descent_Kit.glb",
        ),
        ("IC56", "blender/exports/phase03/P3_Antiseptic.glb"),
        ("IC59", "blender/exports/phase03/P3_TraumaPad.glb"),
        (
            "IC36",
            "blender/exports/phase13_cde_assets/equipment/IC36_Door_Brace.glb",
        ),
        ("IC15", "blender/exports/art17_rescue_bow_rigged.glb"),
        (
            "IC31",
            "blender/exports/phase13_cde_assets/equipment/IC31_Survey_Lens.glb",
        ),
        (
            "IC51",
            "blender/exports/phase13_cde_assets/equipment/IC51_Climber_Gloves.glb",
        ),
        (
            "IC53",
            "blender/exports/phase13_cde_assets/equipment/IC53_Chalk_Pouch.glb",
        ),
    ] {
        assert!(
            CDE_EQUIPMENT
                .iter()
                .any(|e| e.code == code && e.readiness == AssetReadiness::RealGlbOnDisk)
        );
        let full = repo_root.join(rel);
        let bytes = std::fs::read(&full)
            .unwrap_or_else(|e| panic!("missing equip GLB {}: {}", full.display(), e));
        assert!(bytes.starts_with(b"glTF"), "non-binary {}", full.display());
    }

    // Verify all 15 landmarks/outposts and all 18 homes report RealGlbOnDisk
    for p in &CDE_PLACEMENTS {
        assert_eq!(p.asset_status, AssetReadiness::RealGlbOnDisk, "{:?}", p.id);
    }
    for h in &CDE_HOMES {
        assert_eq!(h.asset_status, AssetReadiness::RealGlbOnDisk, "{}", h.id);
    }

    // Verify D4 hero GLB is real binary on disk
    let d4_bytes =
        std::fs::read(repo_root.join("blender/exports/phase07_buildings/BLDG_D4_Master_relay.glb"))
            .expect("BLDG_D4_Master_relay.glb");
    assert!(d4_bytes.starts_with(b"glTF"));

    // Emit canonical layout JSON consumed directly by build_districts_cde_map.py
    let layout = export_cde_layout();
    assert_eq!(layout.anchors.len(), 15);
    assert_eq!(layout.homes.len(), 18);
    assert_eq!(layout.routes.len(), 29);
    assert_eq!(layout.vehicles.len(), 26);
    assert_eq!(layout.encounters.len(), 12);
    let out_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/districts_cde_layout.json");
    let json = serde_json::to_string_pretty(&layout).expect("serialize CDE layout");
    std::fs::write(&out_path, json).expect("write districts_cde_layout.json");
}
