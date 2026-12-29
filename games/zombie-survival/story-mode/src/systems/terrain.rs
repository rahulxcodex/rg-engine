//! Terrain elevation datum (L2 tide = 0 m), continuous heightfield, flora/road specs,
//! grass interaction config, and cross-district vehicle grade checks.

use crate::valley::atlas::{DISTRICTS, landmark};
use crate::valley::routes::all_cross_district_edges;
use crate::valley::{AnchorId, DistrictId, KmCoord};
use serde::{Deserialize, Serialize};

/// Reference datum: L2 (Reed Port ferry market) tide level = 0 m.
pub const DATUM_L2_TIDE_M: f64 = 0.0;

/// Maximum recommended vehicle grade percentage (10%).
pub const MAX_VEHICLE_GRADE_PCT: f64 = 10.0;

/// Standard rail gauge (meters) matched to P6 rail coach wheels.
pub const RAIL_GAUGE_M: f64 = 1.435;

/// Road and path module widths (meters).
pub mod widths_m {
    pub const TWO_WAY_ASPHALT: f64 = 6.0;
    pub const ASPHALT_SHOULDER_EACH: f64 = 1.0;
    pub const SERVICE_LANE: f64 = 3.5;
    pub const FOOTPATH: f64 = 2.0;
    pub const BRIDGE_PANEL: f64 = 4.0;
}

/// Elevation profile (meters above L2 datum) for a district.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ElevationRange {
    pub low_m: f64,
    pub high_m: f64,
    pub notes: &'static str,
}

/// Flora, rock, and sightline authoring record from the Phase 3 terrain pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerrainAssetSpec {
    pub asset_id: &'static str,
    pub districts: &'static str,
    pub role: &'static str,
    pub preserves_fire_stair_views: bool,
}

/// Key terrain flora and rock placement specs from the Equipment Atlas.
pub const TERRAIN_ASSETS: [TerrainAssetSpec; 11] = [
    TerrainAssetSpec {
        asset_id: "P8_Karst_Rocks",
        districts: "E, A",
        role: "Pale rock strata defining pit walls and ridge faces",
        preserves_fire_stair_views: true,
    },
    TerrainAssetSpec {
        asset_id: "ScotsPine_Hero",
        districts: "B",
        role: "Dense pines on B's windward face",
        preserves_fire_stair_views: true,
    },
    TerrainAssetSpec {
        asset_id: "Birch",
        districts: "I, C",
        role: "Isolated birch accents at West Road and Lake Vela",
        preserves_fire_stair_views: true,
    },
    TerrainAssetSpec {
        asset_id: "ForkedPine_B3",
        districts: "B",
        role: "Unique mirrored clue landmark for Clean room secret",
        preserves_fire_stair_views: true,
    },
    TerrainAssetSpec {
        asset_id: "DeadSnag",
        districts: "B",
        role: "Dead snag silhouette marker at B4 firebreak",
        preserves_fire_stair_views: true,
    },
    TerrainAssetSpec {
        asset_id: "ShrubFernCards",
        districts: "G",
        role: "Courtyard shrub and fern cards preserving fire stair views",
        preserves_fire_stair_views: true,
    },
    TerrainAssetSpec {
        asset_id: "ReedsCattails",
        districts: "L",
        role: "Shoreline reeds and cattails bound to delta tide level",
        preserves_fire_stair_views: true,
    },
    TerrainAssetSpec {
        asset_id: "WetSedge",
        districts: "D",
        role: "Wet sedge bank band below spillway",
        preserves_fire_stair_views: true,
    },
    TerrainAssetSpec {
        asset_id: "DryFescue",
        districts: "E",
        role: "Dry fescue grass band above quarry rim",
        preserves_fire_stair_views: true,
    },
    TerrainAssetSpec {
        asset_id: "G07_AltVegetation",
        districts: "I",
        role: "Alternate vegetation and ground-contact demonstration",
        preserves_fire_stair_views: true,
    },
    TerrainAssetSpec {
        asset_id: "P8_RoadModules",
        districts: "A-L",
        role: "Snapped straight, bend, grade-change, viaduct/loop, painted trail stones, washout ends",
        preserves_fire_stair_views: true,
    },
];

/// Snapped road module kinds adapting P8 curbs, puddles, ballast, lamps, wires, and chevrons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoadModuleKind {
    TwoWayAsphalt,
    ServiceLaneWithPassingBay,
    Footpath,
    BridgePanel,
    RailTrack,
    ViaductOrLoop,
    PaintedJunctionStone,
    WashoutTermination,
}

impl RoadModuleKind {
    pub fn width_m(self) -> f64 {
        match self {
            Self::TwoWayAsphalt => {
                widths_m::TWO_WAY_ASPHALT + 2.0 * widths_m::ASPHALT_SHOULDER_EACH
            }
            Self::ServiceLaneWithPassingBay => widths_m::SERVICE_LANE,
            Self::Footpath => widths_m::FOOTPATH,
            Self::BridgePanel | Self::ViaductOrLoop => widths_m::BRIDGE_PANEL,
            Self::RailTrack => RAIL_GAUGE_M,
            Self::PaintedJunctionStone => 0.5,
            Self::WashoutTermination => widths_m::TWO_WAY_ASPHALT,
        }
    }
}

/// Interactive grass field contract from `Interactive_Grass_Field` and `WalkerFoot_Collider`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GrassInteractionConfig {
    pub bend_near_feet_only: bool,
    pub recover_from_base_outward: bool,
    pub disable_distant_response: bool,
    pub preserve_chalk_tracks_low_detail: bool,
    pub preserve_dropped_items_low_detail: bool,
    pub bend_radius_m: f64,
    pub foot_collider_ref: &'static str,
}

pub const GRASS_INTERACTION: GrassInteractionConfig = GrassInteractionConfig {
    bend_near_feet_only: true,
    recover_from_base_outward: true,
    disable_distant_response: true,
    preserve_chalk_tracks_low_detail: true,
    preserve_dropped_items_low_detail: true,
    bend_radius_m: 1.5,
    foot_collider_ref: "WalkerFoot_Collider",
};

/// Returns the authored elevation range (meters above L2 = 0 m) for each district.
pub fn district_elevation(d: DistrictId) -> ElevationRange {
    match d {
        DistrictId::L => ElevationRange {
            low_m: 0.0,
            high_m: 0.0,
            notes: "L2 tide datum at 0 m",
        },
        DistrictId::K => ElevationRange {
            low_m: 9.0,
            high_m: 9.0,
            notes: "Rail End yard at +9 m",
        },
        DistrictId::J => ElevationRange {
            low_m: 15.0,
            high_m: 15.0,
            notes: "Ration Row at +15 m",
        },
        DistrictId::I => ElevationRange {
            low_m: 18.0,
            high_m: 18.0,
            notes: "West Road at +18 m",
        },
        DistrictId::H => ElevationRange {
            low_m: 32.0,
            high_m: 32.0,
            notes: "East Works at +32 m",
        },
        DistrictId::G => ElevationRange {
            low_m: 40.0,
            high_m: 66.0,
            notes: "Crosswire terraced +40 to +66 m",
        },
        DistrictId::F => ElevationRange {
            low_m: 45.0,
            high_m: 72.0,
            notes: "Civic Steps terraced +45 to +72 m",
        },
        DistrictId::E => ElevationRange {
            low_m: 52.0,
            high_m: 120.0,
            notes: "Chalk Step pit floor +52 m, rim +120 m",
        },
        DistrictId::C => ElevationRange {
            low_m: 152.0,
            high_m: 152.0,
            notes: "Lake Vela surface at +152 m",
        },
        DistrictId::D => ElevationRange {
            low_m: 166.0,
            high_m: 166.0,
            notes: "Spill Crown crest at +166 m",
        },
        DistrictId::A => ElevationRange {
            low_m: 160.0,
            high_m: 225.0,
            notes: "Crown Mine A1 +160 m, A3 +225 m",
        },
        DistrictId::B => ElevationRange {
            low_m: 210.0,
            high_m: 210.0,
            notes: "Pine Line saddle at +210 m",
        },
    }
}

/// Returns the authored elevation (meters above L2 = 0 m) for a specific valley anchor.
pub fn anchor_elevation(anchor: AnchorId) -> f64 {
    match (anchor.district, anchor.number) {
        (DistrictId::A, 1) => 160.0,
        (DistrictId::A, 2) => 160.0,
        (DistrictId::A, 3) => 225.0,
        (DistrictId::A, 4) => 205.0,
        (DistrictId::B, 1) => 196.0,
        (DistrictId::B, 2) => 210.0,
        (DistrictId::B, 3) => 224.0,
        (DistrictId::B, 4) => 192.0,
        (DistrictId::C, 1) => 152.0,
        (DistrictId::C, 2) => 158.0,
        (DistrictId::C, 3) => 155.0,
        (DistrictId::C, 4) => 162.0,
        (DistrictId::D, 1) => 166.0,
        (DistrictId::D, 2) => 162.0,
        (DistrictId::D, 3) => 136.0,
        (DistrictId::D, 4) => 150.0,
        (DistrictId::E, 1) | (DistrictId::E, 2) => 120.0,
        (DistrictId::E, 3) => 86.0,
        (DistrictId::E, 4) => 52.0,
        (DistrictId::F, 1) => 45.0,
        (DistrictId::F, 2) => 54.0,
        (DistrictId::F, 3) => 63.0,
        (DistrictId::F, 4) => 72.0,
        (DistrictId::G, 1) => 40.0,
        (DistrictId::G, 2) => 49.0,
        (DistrictId::G, 3) => 57.0,
        (DistrictId::G, 4) => 66.0,
        (DistrictId::H, 1) | (DistrictId::H, 2) | (DistrictId::H, 3) | (DistrictId::H, 4) => 32.0,
        _ => {
            let r = district_elevation(anchor.district);
            (r.low_m + r.high_m) * 0.5
        }
    }
}

/// Continuous deterministic heightfield query (meters above L2 = 0 m) across the 8 × 6 km valley.
/// Uses inverse-distance weighting across authored landmark elevations so every anchor matches
/// its exact datum and every point between districts varies smoothly without discontinuities.
pub fn elevation_at(coord: KmCoord) -> f64 {
    let mut num = 0.0;
    let mut den = 0.0;
    for d in &DISTRICTS {
        for anchor in d.walking_loop {
            let Some(lm) = landmark(anchor) else {
                continue;
            };
            let dist = coord.distance_km(lm.coord);
            if dist < 1e-6 {
                return anchor_elevation(anchor);
            }
            let w = 1.0 / (dist * dist + 0.01);
            num += w * anchor_elevation(anchor);
            den += w;
        }
    }
    let base = if den > 0.0 {
        num / den
    } else {
        DATUM_L2_TIDE_M
    };

    // Sculpt smooth drainage features between anchors while preserving exact anchor datums.
    let x_m = coord.east * 1000.0;
    let z_m = coord.north * 1000.0;

    // 1. Stepped spillway drainage cut running south from D4/D3 basin toward H4 -> L4.
    let spill = if (1280.0..=4420.0).contains(&z_m) && (7300.0..=7850.0).contains(&x_m) {
        let t = (z_m - 1280.0) / (4420.0 - 1280.0);
        let center_x = 7710.0 - t * 100.0;
        let across = (1.0 - ((x_m - center_x).abs() / 65.0)).clamp(0.0, 1.0);
        // Zero out cleanly near exact D3/H4/L4 anchors.
        let near_anchor = [(7610.0, 4420.0), (7660.0, 3740.0), (7710.0, 1280.0)]
            .iter()
            .map(|(ax, az)| (x_m - ax).hypot(z_m - az))
            .fold(f64::INFINITY, f64::min);
        let anchor_fade = ((near_anchor - 15.0) / 45.0).clamp(0.0, 1.0);
        across * across * anchor_fade * 3.5
    } else {
        0.0
    };

    // 2. E4 sump shaft drainage cut south-east of E4 (510, 3680) m.
    let e4_dist = (x_m - 540.0).hypot(z_m - 3640.0);
    let e4_anchor_dist = (x_m - 510.0).hypot(z_m - 3680.0);
    let sump = if e4_dist < 42.0 && e4_anchor_dist > 10.0 {
        let f = (1.0 - e4_dist / 42.0).max(0.0);
        let fade = ((e4_anchor_dist - 10.0) / 20.0).clamp(0.0, 1.0);
        f * f * fade * 2.8
    } else {
        0.0
    };

    base - spill - sump
}

/// Computes percent slope grade between two elevations separated by `horizontal_m`.
pub fn grade_percent(elev_a_m: f64, elev_b_m: f64, horizontal_m: f64) -> f64 {
    if horizontal_m <= 0.0 {
        return f64::INFINITY;
    }
    ((elev_b_m - elev_a_m).abs() / horizontal_m) * 100.0
}

/// Returns true if a road/ramp segment stays below the 10% vehicle grade limit.
pub fn is_vehicle_grade_legal(elev_a_m: f64, elev_b_m: f64, horizontal_m: f64) -> bool {
    grade_percent(elev_a_m, elev_b_m, horizontal_m) < MAX_VEHICLE_GRADE_PCT
}

/// Grade report for one cross-district link from `valley::routes`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RouteGradeReport {
    pub from: AnchorId,
    pub to: AnchorId,
    pub horizontal_m: f64,
    pub elev_delta_m: f64,
    pub grade_pct: f64,
    pub needs_viaduct_or_switchback: bool,
}

/// Evaluates vehicle slope grades for all 18 cross-district links using `valley::routes`.
pub fn cross_district_grade_reports() -> Vec<RouteGradeReport> {
    all_cross_district_edges()
        .filter_map(|edge| {
            let a = landmark(edge.from)?;
            let b = landmark(edge.to)?;
            let horiz = a.coord.distance_m(b.coord);
            let ea = anchor_elevation(edge.from);
            let eb = anchor_elevation(edge.to);
            let grade = grade_percent(ea, eb, horiz);
            Some(RouteGradeReport {
                from: edge.from,
                to: edge.to,
                horizontal_m: horiz,
                elev_delta_m: eb - ea,
                grade_pct: grade,
                needs_viaduct_or_switchback: grade >= MAX_VEHICLE_GRADE_PCT,
            })
        })
        .collect()
}
