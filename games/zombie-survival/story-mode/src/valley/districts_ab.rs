//! Authored map layout, placement corrections, non-crossing route geometry,
//! decision-spacing POIs, encounter/sound budgets, acoustic gates, and
//! asset-readiness records for **District A (Crown Mine)** and
//! **District B (Pine Line)** from the Second Bell Karst Valley master map plan.
//!
//! Zero placeholder policy: generic stand-in assets are explicitly flagged as
//! [`AssetReadiness::GenericStandIn`] and uncreated hero buildings remain
//! [`AssetReadiness::CatalogGenericFallback`] or [`AssetReadiness::NotCreated`].

use super::{AnchorId, DistrictId};
use crate::systems::terrain::widths_m;
use serde::{Deserialize, Serialize};

/// Width of one Karst Valley streaming cell in meters.
pub const CELL_SIZE_M: f64 = 250.0;
/// Total grid columns (8 km / 250 m).
pub const GRID_COLS: u8 = 32;
/// Total grid rows (6 km / 250 m).
pub const GRID_ROWS: u8 = 24;

/// Maximum simultaneous fully active infected bodies including boss bodies.
pub const MAX_ACTIVE_INFECTED: u8 = 18;
/// Maximum nearby attackers engaged simultaneously.
pub const MAX_NEARBY_ATTACKERS: u8 = 2;
/// Maximum distant special infected engaged simultaneously.
pub const MAX_DISTANT_SPECIALS: u8 = 1;
/// Minimum off-view spawn distance on visible approach paths (meters).
pub const MIN_OFFVIEW_APPROACH_M: f64 = 30.0;
/// Minimum calm gap between threat waves (seconds).
pub const CALM_GAP_SECONDS: f64 = 6.0;
/// Search duration after losing evidence (seconds).
pub const SEARCH_TIMEOUT_SECONDS: f64 = 12.0;

/// Master plan decision-spacing bounds along non-vista ground routes (meters).
pub const DECISION_SPACING_MIN_M: f64 = 120.0;
pub const DECISION_SPACING_MAX_M: f64 = 220.0;

/// Master sound propagation radii (meters) and timing rules (seconds).
pub mod sound_rules {
    pub const HORN_RADIUS_M: f64 = 80.0;
    pub const PA_RADIUS_M: f64 = 150.0;
    pub const GLASS_RADIUS_M: f64 = 22.0;
    pub const CROUCH_RADIUS_M: f64 = 3.0;
    pub const SOLID_WALL_FACTOR: f64 = 0.5;
    pub const HEAVY_RAIN_FACTOR: f64 = 0.75;
    pub const LOCAL_CALL_SECONDS: f64 = 5.0;
    pub const FLAT_BOX_CRANK_SECONDS: f64 = 10.0;
    pub const CONE_COOLING_SECONDS: f64 = 45.0;
    pub const BELL_CARRIER_ALERT_M: f64 = 45.0;

    /// Effective hearing radius after passing `solid_walls` and optional heavy rain.
    /// Negative or non-finite inputs safely clamp to `0.0`.
    pub fn effective_radius_m(base_radius_m: f64, solid_walls: u8, heavy_rain: bool) -> f64 {
        if !base_radius_m.is_finite() || base_radius_m <= 0.0 {
            return 0.0;
        }
        let wall_scale = SOLID_WALL_FACTOR.powi(i32::from(solid_walls));
        let rain_scale = if heavy_rain { HEAVY_RAIN_FACTOR } else { 1.0 };
        base_radius_m * wall_scale * rain_scale
    }
}

/// Master infected archetype entry (INF01–INF10).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InfectedRule {
    pub code: &'static str,
    pub name: &'static str,
    pub first_mission: u8,
    pub hp: u16,
    pub speed_mps: f64,
    pub damage: u16,
    pub budget_points: u8,
    pub windup_s: f64,
}

/// Exact population table from the master map plan (`INF01`–`INF10`).
pub const INFECTED_RULES: [InfectedRule; 10] = [
    InfectedRule {
        code: "INF01",
        name: "Walker",
        first_mission: 1,
        hp: 82,
        speed_mps: 1.34,
        damage: 12,
        budget_points: 1,
        windup_s: 0.8,
    },
    InfectedRule {
        code: "INF02",
        name: "Runner",
        first_mission: 3,
        hp: 65,
        speed_mps: 3.32,
        damage: 16,
        budget_points: 2,
        windup_s: 0.55,
    },
    InfectedRule {
        code: "INF03",
        name: "Breaker",
        first_mission: 4,
        hp: 115,
        speed_mps: 1.6,
        damage: 20,
        budget_points: 3,
        windup_s: 0.0,
    },
    InfectedRule {
        code: "INF04",
        name: "Brute",
        first_mission: 6,
        hp: 220,
        speed_mps: 0.99,
        damage: 28,
        budget_points: 4,
        windup_s: 1.5,
    },
    InfectedRule {
        code: "INF05",
        name: "Wader",
        first_mission: 10,
        hp: 90,
        speed_mps: 2.0,
        damage: 14,
        budget_points: 2,
        windup_s: 1.0,
    },
    InfectedRule {
        code: "INF06",
        name: "Listener",
        first_mission: 13,
        hp: 74,
        speed_mps: 1.9,
        damage: 18,
        budget_points: 2,
        windup_s: 0.0,
    },
    InfectedRule {
        code: "INF07",
        name: "Sleeper",
        first_mission: 17,
        hp: 52,
        speed_mps: 2.4,
        damage: 10,
        budget_points: 1,
        windup_s: 1.8,
    },
    InfectedRule {
        code: "INF08",
        name: "Clinger",
        first_mission: 19,
        hp: 68,
        speed_mps: 2.1,
        damage: 17,
        budget_points: 2,
        windup_s: 1.2,
    },
    InfectedRule {
        code: "INF09",
        name: "Bell carrier",
        first_mission: 26,
        hp: 126,
        speed_mps: 1.8,
        damage: 12,
        budget_points: 2,
        windup_s: 2.0,
    },
    InfectedRule {
        code: "INF10",
        name: "Shadow",
        first_mission: 26,
        hp: 138,
        speed_mps: 2.6,
        damage: 21,
        budget_points: 3,
        windup_s: 1.0,
    },
];

/// Zero-based 250 m cell coordinates `(col, row)`.
pub fn cell_of_m(east_m: f64, north_m: f64) -> (u8, u8) {
    let col = ((east_m / CELL_SIZE_M).floor() as i32).clamp(0, i32::from(GRID_COLS) - 1) as u8;
    let row = ((north_m / CELL_SIZE_M).floor() as i32).clamp(0, i32::from(GRID_ROWS) - 1) as u8;
    (col, row)
}

/// Verified on-disk art status for a map landmark, prop, vehicle, or creature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetReadiness {
    /// Real binary `.glb` matching the exact authored asset requirement.
    RealGlbOnDisk,
    /// Real binary `.glb` on disk, used temporarily as a generic stand-in pending a specific variant.
    GenericStandIn,
    /// Sculpted exterior exists inside `build_50plus_buildings_catalog.py`, missing hero interior/props.
    CatalogExteriorOnly,
    /// Only a generic box-with-windows fallback exists in `build_50plus_buildings_catalog.py`.
    CatalogGenericFallback,
    /// Asset has not been created in Blender yet.
    NotCreated,
}

/// Single waypoint along a graded map route polyline `(east_m, north_m, elev_m)`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RoutePoint {
    pub east_m: f64,
    pub north_m: f64,
    pub elev_m: f64,
}

/// Width class matching the master map plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LaneClass {
    /// 2.0 m footpath.
    Footpath,
    /// 3.5 m service lane.
    ServiceLane,
    /// 6.0 m road with 1.0 m shoulders on each side (8.0 m total).
    RoadWithShoulders,
    /// Vertical lift shaft / cage / ladder (exempt from vehicle 10% grade limit).
    VerticalLift,
    /// Suspended overhead cable/chair line (grade-separated from ground roads).
    OverheadLine,
}

impl LaneClass {
    /// Nominal carriageway width in meters (excluding shoulders).
    pub fn width_m(self) -> f64 {
        match self {
            Self::Footpath => widths_m::FOOTPATH,
            Self::ServiceLane => widths_m::SERVICE_LANE,
            Self::RoadWithShoulders => widths_m::TWO_WAY_ASPHALT,
            Self::VerticalLift => 4.0,
            Self::OverheadLine => 2.5,
        }
    }

    /// Total width including shoulders (meters).
    pub fn total_width_m(self) -> f64 {
        match self {
            Self::RoadWithShoulders => {
                widths_m::TWO_WAY_ASPHALT + 2.0 * widths_m::ASPHALT_SHOULDER_EACH
            }
            other => other.width_m(),
        }
    }

    /// True if vehicles are expected to drive this segment (subject to 10% grade limit).
    pub fn is_vehicle_route(self) -> bool {
        matches!(self, Self::RoadWithShoulders | Self::ServiceLane)
    }

    /// Short string tag exported to Blender JSON.
    pub fn kind_tag(self) -> &'static str {
        match self {
            Self::Footpath => "foot",
            Self::ServiceLane => "service",
            Self::RoadWithShoulders => "road",
            Self::VerticalLift => "lift",
            Self::OverheadLine => "overhead",
        }
    }
}

/// Authored non-crossing route segment connecting two anchors or crossing gates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AuthoredRoute {
    pub id: &'static str,
    pub from: &'static str,
    pub to: &'static str,
    pub unlock_mission: u8,
    pub lane_class: LaneClass,
    pub bidirectional: bool,
    pub deliberate_vista: bool,
    pub note: &'static str,
    pub points: &'static [RoutePoint],
}

impl AuthoredRoute {
    /// Total 2D horizontal length in meters along the polyline.
    pub fn horizontal_length_m(&self) -> f64 {
        self.points
            .windows(2)
            .map(|w| (w[1].east_m - w[0].east_m).hypot(w[1].north_m - w[0].north_m))
            .sum()
    }

    /// Maximum percent grade across all segments of the polyline.
    pub fn max_grade_pct(&self) -> f64 {
        self.points
            .windows(2)
            .map(|w| {
                let h = (w[1].east_m - w[0].east_m).hypot(w[1].north_m - w[0].north_m);
                let dz = (w[1].elev_m - w[0].elev_m).abs();
                if h <= 0.01 {
                    if dz > 0.01 { f64::INFINITY } else { 0.0 }
                } else {
                    (dz / h) * 100.0
                }
            })
            .fold(0.0, f64::max)
    }

    /// Interpolates elevation along the polyline at fraction `t` in `0.0..=1.0`.
    pub fn sample_at_t(&self, t: f64) -> Option<RoutePoint> {
        let len = self.horizontal_length_m();
        if self.points.is_empty() || len <= 0.0 {
            return self.points.first().copied();
        }
        let target = t.clamp(0.0, 1.0) * len;
        let mut acc = 0.0;
        for w in self.points.windows(2) {
            let seg = (w[1].east_m - w[0].east_m).hypot(w[1].north_m - w[0].north_m);
            if acc + seg >= target && seg > 0.0 {
                let u = (target - acc) / seg;
                return Some(RoutePoint {
                    east_m: w[0].east_m + (w[1].east_m - w[0].east_m) * u,
                    north_m: w[0].north_m + (w[1].north_m - w[0].north_m) * u,
                    elev_m: w[0].elev_m + (w[1].elev_m - w[0].elev_m) * u,
                });
            }
            acc += seg;
        }
        self.points.last().copied()
    }

    /// Minimum horizontal segment length check helper: returns all consecutive segment lengths.
    pub fn segment_lengths_m(&self) -> Vec<f64> {
        self.points
            .windows(2)
            .map(|w| (w[1].east_m - w[0].east_m).hypot(w[1].north_m - w[0].north_m))
            .collect()
    }
}

/// Authored decision POI spacing record along a non-vista ground route.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RouteDecisionCadence {
    pub route_id: &'static str,
    pub total_length_m: f64,
    pub decision_intervals: u8,
    pub summary: &'static str,
}

impl RouteDecisionCadence {
    /// Uniform spacing between decision beats (meters).
    pub fn spacing_m(&self) -> f64 {
        self.total_length_m / f64::from(self.decision_intervals.max(1))
    }
}

/// Grade-separated crossing note (crossings do NOT create new junctions).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeparatedCrossing {
    pub id: &'static str,
    pub upper_route: &'static str,
    pub lower_route: &'static str,
    pub approx_east_m: f64,
    pub approx_north_m: f64,
    pub clearance_m: f64,
    pub creates_junction: bool,
}

/// Corrected elevation & placement record for District A & B anchors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnchorPlacement {
    pub id: AnchorId,
    pub name: &'static str,
    pub east_m: f64,
    pub north_m: f64,
    pub elev_m: f64,
    pub expected_cell: (u8, u8),
    pub target_reach_km2: f64,
    pub asset_status: AssetReadiness,
    pub asset_note: &'static str,
}

/// Encounter group budget entry from District A & B tables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncounterGroupSpec {
    pub site: &'static str,
    pub beat: &'static str,
    pub cue: &'static str,
    pub total_points: u8,
    pub counts: &'static [(&'static str, u8)],
    pub is_side_story: bool,
}

impl EncounterGroupSpec {
    /// Computes the point cost directly from `INFECTED_RULES`.
    /// Returns `None` if any `INFxx` code is unrecognized (never silently ignores typos).
    pub fn computed_points(&self) -> Option<u8> {
        let mut total = 0u8;
        for (code, n) in self.counts {
            let rule = INFECTED_RULES.iter().find(|r| r.code == *code)?;
            total = total.checked_add(rule.budget_points.checked_mul(*n)?)?;
        }
        Some(total)
    }

    /// Total infected body count in this encounter group.
    pub fn total_bodies(&self) -> u8 {
        self.counts.iter().map(|(_, n)| *n).sum()
    }
}

/// Searchable pullout vehicle or named world asset placement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VehiclePulloutSpec {
    pub id: &'static str,
    pub district: DistrictId,
    pub anchor: &'static str,
    pub east_m: f64,
    pub north_m: f64,
    pub rot_rad: f64,
    pub glb_rel_path: &'static str,
    pub drivable: bool,
    pub readiness: AssetReadiness,
}

/// District B3 acoustic state returned by [`b3_acoustic_state`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct B3AcousticState {
    pub splice_audible: bool,
    pub captions_available: bool,
    pub voice_outcomes_available: bool,
    pub attenuation_factor: f64,
}

/// District A & B anchor placements incorporating the explicit 65 m lift correction
/// (`A2` base at 160 m → `A3` ridge shelter at 225 m = exact 65 m vertical rise).
pub const AB_PLACEMENTS: [AnchorPlacement; 10] = [
    AnchorPlacement {
        id: AnchorId::new(DistrictId::A, 1),
        name: "Extractor stairs",
        east_m: 550.0,
        north_m: 4310.0,
        elev_m: 160.0,
        expected_cell: (2, 17),
        target_reach_km2: 3.25,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "BLDG_A1_Extractor_stairs is generic box fallback in catalog; needs rock stair, fan duct, inward grate, 3 frayed ribbons, white dust ceiling.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::A, 2),
        name: "Gallery grille",
        east_m: 1230.0,
        north_m: 4600.0,
        elev_m: 160.0,
        expected_cell: (4, 18),
        target_reach_km2: 3.25,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "Corrected from 190 m to 160 m (synced in systems::terrain) so freight lift rises full 65 m to A3 (225 m).",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::A, 3),
        name: "Ridge shelter",
        east_m: 920.0,
        north_m: 5280.0,
        elev_m: 225.0,
        expected_cell: (3, 21),
        target_reach_km2: 3.25,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "BLDG_A3_Ridge_shelter is generic box fallback; needs central 65 m lift, separate descending cage & ladder, 24-bed annex, S18 bunk wing, heat outlet, flaps.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::A, 4),
        name: "Listening post",
        east_m: 1690.0,
        north_m: 5540.0,
        elev_m: 205.0,
        expected_cell: (6, 22),
        target_reach_km2: 3.25,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "BLDG_A4_Listening_post is generic box fallback; needs snow roof, short-caster chair & chalk scuff (R06), desk, downhill hatch, service cabin.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::A, 5),
        name: "Fan hut",
        east_m: 730.0,
        north_m: 4310.0,
        elev_m: 162.0,
        expected_cell: (2, 17),
        target_reach_km2: 3.25,
        asset_status: AssetReadiness::NotCreated,
        asset_note: "A5 outpost (A1 east 180 m) has no dedicated Blender GLB; needs ribbon windsock, spare filter, fan duct, rear gap, salvage cabinet.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::B, 1),
        name: "Chair station",
        east_m: 2250.0,
        north_m: 5310.0,
        elev_m: 196.0,
        expected_cell: (9, 21),
        target_reach_km2: 3.55,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "BLDG_B1_Chair_station is generic box fallback; needs loading bay, paired numbered chairs, moving platform deck, boot rack, brass level.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::B, 2),
        name: "Lookout",
        east_m: 2600.0,
        north_m: 4540.0,
        elev_m: 210.0,
        expected_cell: (10, 18),
        target_reach_km2: 3.55,
        asset_status: AssetReadiness::CatalogExteriorOnly,
        asset_note: "BLDG_B2_Lookout has sculpted exterior in catalog script (lines 311–358); missing 3 weather vanes, glass map case, signal flag, walkable cab & pine shelf.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::B, 3),
        name: "Radio studio",
        east_m: 3160.0,
        north_m: 5570.0,
        elev_m: 224.0,
        expected_cell: (12, 22),
        target_reach_km2: 3.55,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "BLDG_B3_Radio_studio is generic box fallback; needs double-glass acoustic boundary, sound booth, reel spindles, splice lever, carousel, mirrors.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::B, 4),
        name: "Firebreak",
        east_m: 3700.0,
        north_m: 4720.0,
        elev_m: 192.0,
        expected_cell: (14, 18),
        target_reach_km2: 3.55,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "BLDG_B4_Firebreak is generic box fallback; needs 3 turntable horns over scorched bowl, rear inspection plates, shed ramp, fallen tower, R09 bark snag.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::B, 5),
        name: "Needle hut",
        east_m: 2600.0,
        north_m: 4380.0,
        elev_m: 204.0,
        expected_cell: (10, 17),
        target_reach_km2: 3.55,
        asset_status: AssetReadiness::NotCreated,
        asset_note: "B5 outpost (B2 south 160 m) has no dedicated Blender GLB; needs broken vane, bolts, pine shelf, rear gap, salvage cabinet.",
    },
];

/// Lift rise verification between A2 gallery base and A3 ridge shelter.
pub const A2_TO_A3_LIFT_RISE_M: f64 = 65.0;

// Route polylines (curved & graded to avoid bowtie crossings and respect 10% vehicle grades).
static ROUTE_E4_A1: [RoutePoint; 5] = [
    RoutePoint {
        east_m: 510.0,
        north_m: 3680.0,
        elev_m: 52.0,
    },
    RoutePoint {
        east_m: 470.0,
        north_m: 3860.0,
        elev_m: 80.0,
    },
    RoutePoint {
        east_m: 530.0,
        north_m: 4020.0,
        elev_m: 112.0,
    },
    RoutePoint {
        east_m: 515.0,
        north_m: 4170.0,
        elev_m: 138.0,
    },
    RoutePoint {
        east_m: 550.0,
        north_m: 4310.0,
        elev_m: 160.0,
    },
];

static ROUTE_A1_A2: [RoutePoint; 5] = [
    RoutePoint {
        east_m: 550.0,
        north_m: 4310.0,
        elev_m: 160.0,
    },
    RoutePoint {
        east_m: 730.0,
        north_m: 4310.0,
        elev_m: 162.0,
    },
    RoutePoint {
        east_m: 910.0,
        north_m: 4410.0,
        elev_m: 161.0,
    },
    RoutePoint {
        east_m: 1080.0,
        north_m: 4510.0,
        elev_m: 160.0,
    },
    RoutePoint {
        east_m: 1230.0,
        north_m: 4600.0,
        elev_m: 160.0,
    },
];

static ROUTE_A2_A3_LIFT: [RoutePoint; 3] = [
    RoutePoint {
        east_m: 1230.0,
        north_m: 4600.0,
        elev_m: 160.0,
    },
    RoutePoint {
        east_m: 1060.0,
        north_m: 4940.0,
        elev_m: 160.0,
    },
    RoutePoint {
        east_m: 920.0,
        north_m: 5280.0,
        elev_m: 225.0,
    },
];

static ROUTE_A3_A4: [RoutePoint; 5] = [
    RoutePoint {
        east_m: 920.0,
        north_m: 5280.0,
        elev_m: 225.0,
    },
    RoutePoint {
        east_m: 1120.0,
        north_m: 5340.0,
        elev_m: 222.0,
    },
    RoutePoint {
        east_m: 1320.0,
        north_m: 5410.0,
        elev_m: 217.0,
    },
    RoutePoint {
        east_m: 1510.0,
        north_m: 5480.0,
        elev_m: 211.0,
    },
    RoutePoint {
        east_m: 1690.0,
        north_m: 5540.0,
        elev_m: 205.0,
    },
];

static ROUTE_A4_A1_RETURN: [RoutePoint; 7] = [
    RoutePoint {
        east_m: 1690.0,
        north_m: 5540.0,
        elev_m: 205.0,
    },
    RoutePoint {
        east_m: 1710.0,
        north_m: 5200.0,
        elev_m: 192.0,
    },
    RoutePoint {
        east_m: 1660.0,
        north_m: 4820.0,
        elev_m: 176.0,
    },
    RoutePoint {
        east_m: 1490.0,
        north_m: 4440.0,
        elev_m: 164.0,
    },
    RoutePoint {
        east_m: 1210.0,
        north_m: 4180.0,
        elev_m: 160.0,
    },
    RoutePoint {
        east_m: 860.0,
        north_m: 4160.0,
        elev_m: 159.0,
    },
    RoutePoint {
        east_m: 550.0,
        north_m: 4310.0,
        elev_m: 160.0,
    },
];

static ROUTE_A1_A3_SHORTCUT: [RoutePoint; 5] = [
    RoutePoint {
        east_m: 550.0,
        north_m: 4310.0,
        elev_m: 160.0,
    },
    RoutePoint {
        east_m: 480.0,
        north_m: 4580.0,
        elev_m: 175.0,
    },
    RoutePoint {
        east_m: 520.0,
        north_m: 4860.0,
        elev_m: 193.0,
    },
    RoutePoint {
        east_m: 690.0,
        north_m: 5110.0,
        elev_m: 210.0,
    },
    RoutePoint {
        east_m: 920.0,
        north_m: 5280.0,
        elev_m: 225.0,
    },
];

static ROUTE_A4_B1: [RoutePoint; 4] = [
    RoutePoint {
        east_m: 1690.0,
        north_m: 5540.0,
        elev_m: 205.0,
    },
    RoutePoint {
        east_m: 1890.0,
        north_m: 5470.0,
        elev_m: 203.0,
    },
    RoutePoint {
        east_m: 2080.0,
        north_m: 5390.0,
        elev_m: 200.0,
    },
    RoutePoint {
        east_m: 2250.0,
        north_m: 5310.0,
        elev_m: 196.0,
    },
];

static ROUTE_E1_A3: [RoutePoint; 5] = [
    RoutePoint {
        east_m: 670.0,
        north_m: 2460.0,
        elev_m: 120.0,
    },
    RoutePoint {
        east_m: 310.0,
        north_m: 3420.0,
        elev_m: 150.0,
    },
    RoutePoint {
        east_m: 290.0,
        north_m: 4460.0,
        elev_m: 180.0,
    },
    RoutePoint {
        east_m: 340.0,
        north_m: 5060.0,
        elev_m: 208.0,
    },
    RoutePoint {
        east_m: 920.0,
        north_m: 5280.0,
        elev_m: 225.0,
    },
];

static ROUTE_B1_B2_FIREROAD: [RoutePoint; 6] = [
    RoutePoint {
        east_m: 2250.0,
        north_m: 5310.0,
        elev_m: 196.0,
    },
    RoutePoint {
        east_m: 2320.0,
        north_m: 5150.0,
        elev_m: 199.0,
    },
    RoutePoint {
        east_m: 2390.0,
        north_m: 4990.0,
        elev_m: 202.0,
    },
    RoutePoint {
        east_m: 2460.0,
        north_m: 4830.0,
        elev_m: 205.0,
    },
    RoutePoint {
        east_m: 2530.0,
        north_m: 4680.0,
        elev_m: 208.0,
    },
    RoutePoint {
        east_m: 2600.0,
        north_m: 4540.0,
        elev_m: 210.0,
    },
];

// Raised so chair-line pylons and sagged cable stay >= 13.0 m above the fire road everywhere.
static ROUTE_B1_B2_CHAIRS: [RoutePoint; 3] = [
    RoutePoint {
        east_m: 2250.0,
        north_m: 5310.0,
        elev_m: 212.0,
    },
    RoutePoint {
        east_m: 2425.0,
        north_m: 4925.0,
        elev_m: 224.0,
    },
    RoutePoint {
        east_m: 2600.0,
        north_m: 4540.0,
        elev_m: 228.0,
    },
];

static ROUTE_B2_B3: [RoutePoint; 6] = [
    RoutePoint {
        east_m: 2600.0,
        north_m: 4540.0,
        elev_m: 210.0,
    },
    RoutePoint {
        east_m: 2780.0,
        north_m: 4660.0,
        elev_m: 213.0,
    },
    RoutePoint {
        east_m: 2920.0,
        north_m: 4840.0,
        elev_m: 216.0,
    },
    RoutePoint {
        east_m: 3020.0,
        north_m: 5060.0,
        elev_m: 219.0,
    },
    RoutePoint {
        east_m: 3100.0,
        north_m: 5320.0,
        elev_m: 222.0,
    },
    RoutePoint {
        east_m: 3160.0,
        north_m: 5570.0,
        elev_m: 224.0,
    },
];

static ROUTE_B3_B4: [RoutePoint; 6] = [
    RoutePoint {
        east_m: 3160.0,
        north_m: 5570.0,
        elev_m: 224.0,
    },
    RoutePoint {
        east_m: 3310.0,
        north_m: 5410.0,
        elev_m: 218.0,
    },
    RoutePoint {
        east_m: 3440.0,
        north_m: 5230.0,
        elev_m: 211.0,
    },
    RoutePoint {
        east_m: 3550.0,
        north_m: 5050.0,
        elev_m: 204.0,
    },
    RoutePoint {
        east_m: 3635.0,
        north_m: 4880.0,
        elev_m: 198.0,
    },
    RoutePoint {
        east_m: 3700.0,
        north_m: 4720.0,
        elev_m: 192.0,
    },
];

static ROUTE_B4_B1_PERIMETER: [RoutePoint; 8] = [
    RoutePoint {
        east_m: 3700.0,
        north_m: 4720.0,
        elev_m: 192.0,
    },
    RoutePoint {
        east_m: 3520.0,
        north_m: 4540.0,
        elev_m: 196.0,
    },
    RoutePoint {
        east_m: 3260.0,
        north_m: 4400.0,
        elev_m: 200.0,
    },
    RoutePoint {
        east_m: 2940.0,
        north_m: 4330.0,
        elev_m: 203.0,
    },
    RoutePoint {
        east_m: 2600.0,
        north_m: 4380.0,
        elev_m: 204.0,
    },
    RoutePoint {
        east_m: 2300.0,
        north_m: 4590.0,
        elev_m: 202.0,
    },
    RoutePoint {
        east_m: 2190.0,
        north_m: 4940.0,
        elev_m: 199.0,
    },
    RoutePoint {
        east_m: 2250.0,
        north_m: 5310.0,
        elev_m: 196.0,
    },
];

static ROUTE_B1_B3_SHORTCUT: [RoutePoint; 5] = [
    RoutePoint {
        east_m: 2250.0,
        north_m: 5310.0,
        elev_m: 196.0,
    },
    RoutePoint {
        east_m: 2470.0,
        north_m: 5420.0,
        elev_m: 203.0,
    },
    RoutePoint {
        east_m: 2710.0,
        north_m: 5500.0,
        elev_m: 211.0,
    },
    RoutePoint {
        east_m: 2940.0,
        north_m: 5550.0,
        elev_m: 218.0,
    },
    RoutePoint {
        east_m: 3160.0,
        north_m: 5570.0,
        elev_m: 224.0,
    },
];

static ROUTE_B4_C1: [RoutePoint; 4] = [
    RoutePoint {
        east_m: 3700.0,
        north_m: 4720.0,
        elev_m: 192.0,
    },
    RoutePoint {
        east_m: 3910.0,
        north_m: 4660.0,
        elev_m: 179.0,
    },
    RoutePoint {
        east_m: 4120.0,
        north_m: 4600.0,
        elev_m: 165.0,
    },
    RoutePoint {
        east_m: 4310.0,
        north_m: 4550.0,
        elev_m: 152.0,
    },
];

/// All authored non-crossing routes for Districts A & B (plus neighbour handoffs).
pub const AB_ROUTES: [AuthoredRoute; 15] = [
    AuthoredRoute {
        id: "E4_A1_dry_shaft",
        from: "E4",
        to: "A1",
        unlock_mission: 18,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "Dry shaft; show falling water and paint return arrows below fan duct.",
        points: &ROUTE_E4_A1,
    },
    AuthoredRoute {
        id: "A1_A2_fan_tunnel",
        from: "A1",
        to: "A2",
        unlock_mission: 0,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "Compressed low fan tunnel with A5 fan hut spur and white-dust ceiling roosts.",
        points: &ROUTE_A1_A2,
    },
    AuthoredRoute {
        id: "A2_A3_lift_65m",
        from: "A2",
        to: "A3",
        unlock_mission: 0,
        lane_class: LaneClass::VerticalLift,
        bidirectional: true,
        deliberate_vista: false,
        note: "Full 65 m freight lift rise (160 → 225 m); separate descending cage & ladder return.",
        points: &ROUTE_A2_A3_LIFT,
    },
    AuthoredRoute {
        id: "A3_A4_roof_spine",
        from: "A3",
        to: "A4",
        unlock_mission: 0,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: true,
        note: "High roof spine with long valley vistas and frost exposure.",
        points: &ROUTE_A3_A4,
    },
    AuthoredRoute {
        id: "A4_A1_supply_return",
        from: "A4",
        to: "A1",
        unlock_mission: 0,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "Low supply return path looping east/south around A2–A3 so no bowtie junction forms.",
        points: &ROUTE_A4_A1_RETURN,
    },
    AuthoredRoute {
        id: "A1_A3_extractor_climb",
        from: "A1",
        to: "A3",
        unlock_mission: 20,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "Earned A1 ↔ A3 extractor service climb shortcut on west rim.",
        points: &ROUTE_A1_A3_SHORTCUT,
    },
    AuthoredRoute {
        id: "A4_B1_high_path",
        from: "A4",
        to: "B1",
        unlock_mission: 21,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: true,
        note: "Lands below chair line; keeps service cabin foot return.",
        points: &ROUTE_A4_B1,
    },
    AuthoredRoute {
        id: "E1_A3_quarry_lift",
        from: "E1",
        to: "A3",
        unlock_mission: 34,
        lane_class: LaneClass::VerticalLift,
        bidirectional: true,
        deliberate_vista: false,
        note: "M34 quarry lift with dry switchbacks and shelter heat outlet if lift fails.",
        points: &ROUTE_E1_A3,
    },
    AuthoredRoute {
        id: "B1_B2_fire_road",
        from: "B1",
        to: "B2",
        unlock_mission: 0,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "6 m road + 1 m shoulders below suspended chair line; vehicle-grade ≤ 10%.",
        points: &ROUTE_B1_B2_FIREROAD,
    },
    AuthoredRoute {
        id: "B1_B2_chair_line",
        from: "B1",
        to: "B2",
        unlock_mission: 0,
        lane_class: LaneClass::OverheadLine,
        bidirectional: true,
        deliberate_vista: true,
        note: "Suspended chair line passing ≥13 m above fire road; creates no road junction.",
        points: &ROUTE_B1_B2_CHAIRS,
    },
    AuthoredRoute {
        id: "B2_B3_pine_shelf",
        from: "B2",
        to: "B3",
        unlock_mission: 0,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "Curved pine shelf climbing east to radio studio glass hall.",
        points: &ROUTE_B2_B3,
    },
    AuthoredRoute {
        id: "B3_B4_telephone_forest",
        from: "B3",
        to: "B4",
        unlock_mission: 0,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "Follows audible gap between false signals down toward limestone bowl.",
        points: &ROUTE_B3_B4,
    },
    AuthoredRoute {
        id: "B4_B1_perimeter_road",
        from: "B4",
        to: "B1",
        unlock_mission: 0,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "Southern perimeter road past B5 needle hut; replaces old crossing bowtie.",
        points: &ROUTE_B4_B1_PERIMETER,
    },
    AuthoredRoute {
        id: "B1_B3_chair_service_trail",
        from: "B1",
        to: "B3",
        unlock_mission: 22,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "Earned B1 ↔ B3 north ridge service trail to studio sound booth.",
        points: &ROUTE_B1_B3_SHORTCUT,
    },
    AuthoredRoute {
        id: "B4_C1_firebreak",
        from: "B4",
        to: "C1",
        unlock_mission: 23,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: true,
        note: "Shows drowned hotel above spill line before removing mud route.",
        points: &ROUTE_B4_C1,
    },
];

/// Authored decision-beat cadence (120–220 m between decisions) for every non-vista ground route.
pub const AB_DECISION_CADENCE: [RouteDecisionCadence; 9] = [
    RouteDecisionCadence {
        route_id: "E4_A1_dry_shaft",
        total_length_m: 650.3,
        decision_intervals: 4,
        summary: "Fall-water ledge, arrow bend, fan echo pocket, grate entry.",
    },
    RouteDecisionCadence {
        route_id: "A1_A2_fan_tunnel",
        total_length_m: 758.1,
        decision_intervals: 4,
        summary: "A5 fan hut spur, fan pair 1, white-dust gap, grille mess door.",
    },
    RouteDecisionCadence {
        route_id: "A4_A1_supply_return",
        total_length_m: 2217.0,
        decision_intervals: 12,
        summary: "Downhill cabin, scree turnouts, tin markers, south supply bend, A5 approach.",
    },
    RouteDecisionCadence {
        route_id: "A1_A3_extractor_climb",
        total_length_m: 1150.0,
        decision_intervals: 7,
        summary: "Rim ladder, frost shelf, rest alcove, heat vent, upper catwalk fork.",
    },
    RouteDecisionCadence {
        route_id: "B1_B2_fire_road",
        total_length_m: 846.0,
        decision_intervals: 5,
        summary: "Loading bay, pylon 1, mid-road turnout, pylon 2, lookout bend.",
    },
    RouteDecisionCadence {
        route_id: "B2_B3_pine_shelf",
        total_length_m: 1215.0,
        decision_intervals: 7,
        summary: "Pine shelf step, windbreak, storm pennant, fork cairn, mirror sightline, studio booth.",
    },
    RouteDecisionCadence {
        route_id: "B3_B4_telephone_forest",
        total_length_m: 1015.1,
        decision_intervals: 6,
        summary: "Double-glass exit, false-horn gap 1, pole junction, gap 2, bowl rim.",
    },
    RouteDecisionCadence {
        route_id: "B4_B1_perimeter_road",
        total_length_m: 2329.0,
        decision_intervals: 12,
        summary: "Shed apron, painted deer blind, B5 needle hut spur, west pullout, chair depot.",
    },
    RouteDecisionCadence {
        route_id: "B1_B3_chair_service_trail",
        total_length_m: 955.0,
        decision_intervals: 5,
        summary: "Service stair, guy-wire gap, ridge rock, rear studio approach.",
    },
];

/// Grade-separated crossings (crossings do NOT create new junctions).
pub const AB_SEPARATED_CROSSINGS: [SeparatedCrossing; 1] = [SeparatedCrossing {
    id: "B_chair_over_fireroad",
    upper_route: "B1_B2_chair_line",
    lower_route: "B1_B2_fire_road",
    approx_east_m: 2425.0,
    approx_north_m: 4925.0,
    clearance_m: 13.0,
    creates_junction: false,
}];

/// Proposed first encounters for Districts A & B (exact budgets from district plans).
pub const AB_ENCOUNTERS: [EncounterGroupSpec; 9] = [
    EncounterGroupSpec {
        site: "A1",
        beat: "M19C",
        cue: "fan",
        total_points: 4,
        counts: &[("INF08", 2)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "A2",
        beat: "M20A",
        cue: "token",
        total_points: 5,
        counts: &[("INF07", 1), ("INF08", 1), ("INF01", 2)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "A3",
        beat: "M34C",
        cue: "winter",
        total_points: 6,
        counts: &[("INF06", 1), ("INF02", 1), ("INF01", 2)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "A4",
        beat: "M21B",
        cue: "chair",
        total_points: 4,
        counts: &[("INF07", 2), ("INF01", 2)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "A3",
        beat: "S18",
        cue: "winter",
        total_points: 3,
        counts: &[("INF07", 3)],
        is_side_story: true,
    },
    EncounterGroupSpec {
        site: "B1",
        beat: "M21C",
        cue: "radio",
        total_points: 5,
        counts: &[("INF06", 1), ("INF01", 3)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "B2",
        beat: "M35A",
        cue: "wind",
        total_points: 5,
        counts: &[("INF08", 1), ("INF01", 3)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "B3",
        beat: "M22C",
        cue: "carousel",
        total_points: 7,
        counts: &[("INF06", 2), ("INF01", 3)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "B4",
        beat: "M35C",
        cue: "false_horn",
        total_points: 10,
        counts: &[("INF01", 6), ("INF02", 2)],
        is_side_story: false,
    },
];

/// Evaluates B3's double-glass acoustic boundary for both intact and broken glass.
/// Both `VOICE` outcomes remain completable with captions even when glass is broken or muted.
pub fn b3_acoustic_state(mission_progress: u8, double_glass_intact: bool) -> B3AcousticState {
    let unlocked = mission_progress >= 22;
    let attenuation_factor = if double_glass_intact {
        sound_rules::SOLID_WALL_FACTOR
    } else {
        1.0
    };
    B3AcousticState {
        splice_audible: unlocked,
        captions_available: unlocked,
        voice_outcomes_available: unlocked,
        attenuation_factor,
    }
}

/// Convenience check returning whether B3's isolated splice / S20 audio is permitted.
pub fn b3_splice_audio_audible(mission_progress: u8, double_glass_intact: bool) -> bool {
    b3_acoustic_state(mission_progress, double_glass_intact).splice_audible
}

/// Returns whether S18's reclaimed bunk room may open to residents.
pub fn s18_bunk_room_accessible(sleepers_cleared: bool) -> bool {
    sleepers_cleared
}

/// District A & B roadside pullout vehicles (8 in A, 7 + named jeep in B).
/// Four stripped hatchback slots use `p6_art20_stripped_wreck.glb` explicitly tagged
/// [`AssetReadiness::GenericStandIn`] until dedicated `ART10` variants are exported.
pub const AB_VEHICLES: [VehiclePulloutSpec; 16] = [
    // District A (8 searchable vehicles)
    VehiclePulloutSpec {
        id: "VEH_A1_delivery_van",
        district: DistrictId::A,
        anchor: "A1",
        east_m: 572.0,
        north_m: 4294.0,
        rot_rad: 0.25,
        glb_rel_path: "blender/exports/p6_art20_delivery_van.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_A1_ambulance",
        district: DistrictId::A,
        anchor: "A1",
        east_m: 526.0,
        north_m: 4326.0,
        rot_rad: -0.60,
        glb_rel_path: "blender/exports/p6_art20_ambulance.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_A2_car_a_stripped",
        district: DistrictId::A,
        anchor: "A2",
        east_m: 1252.0,
        north_m: 4584.0,
        rot_rad: 0.85,
        glb_rel_path: "blender/exports/p6_art20_stripped_wreck.glb",
        drivable: false,
        readiness: AssetReadiness::GenericStandIn,
    },
    VehiclePulloutSpec {
        id: "VEH_A2_flatbed_truck",
        district: DistrictId::A,
        anchor: "A2",
        east_m: 1208.0,
        north_m: 4618.0,
        rot_rad: 0.10,
        glb_rel_path: "blender/exports/p6_art20_flatbed_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_A3_car_b_stripped",
        district: DistrictId::A,
        anchor: "A3",
        east_m: 944.0,
        north_m: 5262.0,
        rot_rad: -0.45,
        glb_rel_path: "blender/exports/p6_art20_stripped_wreck.glb",
        drivable: false,
        readiness: AssetReadiness::GenericStandIn,
    },
    VehiclePulloutSpec {
        id: "VEH_A3_salvage_truck",
        district: DistrictId::A,
        anchor: "A3",
        east_m: 896.0,
        north_m: 5298.0,
        rot_rad: 1.15,
        glb_rel_path: "blender/exports/p6_art20_salvage_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_A4_taxi",
        district: DistrictId::A,
        anchor: "A4",
        east_m: 1712.0,
        north_m: 5522.0,
        rot_rad: 0.35,
        glb_rel_path: "blender/exports/p6_art20_taxi.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_A4_maintenance_jeep",
        district: DistrictId::A,
        anchor: "A4",
        east_m: 1668.0,
        north_m: 5556.0,
        rot_rad: -0.80,
        glb_rel_path: "blender/exports/p6_art20_maintenance_jeep.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    // District B (7 searchable pullouts + 1 named maintenance jeep at B2 2618, 4554)
    VehiclePulloutSpec {
        id: "VEH_B1_delivery_van",
        district: DistrictId::B,
        anchor: "B1",
        east_m: 2274.0,
        north_m: 5296.0,
        rot_rad: 0.40,
        glb_rel_path: "blender/exports/p6_art20_delivery_van.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_B1_ambulance",
        district: DistrictId::B,
        anchor: "B1",
        east_m: 2228.0,
        north_m: 5328.0,
        rot_rad: -0.35,
        glb_rel_path: "blender/exports/p6_art20_ambulance.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_B2_car_a_stripped",
        district: DistrictId::B,
        anchor: "B2",
        east_m: 2578.0,
        north_m: 4526.0,
        rot_rad: 0.72,
        glb_rel_path: "blender/exports/p6_art20_stripped_wreck.glb",
        drivable: false,
        readiness: AssetReadiness::GenericStandIn,
    },
    VehiclePulloutSpec {
        id: "VEH_B2_flatbed_truck",
        district: DistrictId::B,
        anchor: "B2",
        east_m: 2624.0,
        north_m: 4520.0,
        rot_rad: -0.15,
        glb_rel_path: "blender/exports/p6_art20_flatbed_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_B2_maintenance_jeep",
        district: DistrictId::B,
        anchor: "B2",
        east_m: 2620.0,
        north_m: 4544.0,
        rot_rad: -0.40,
        glb_rel_path: "blender/exports/p6_art20_maintenance_jeep.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_B3_car_b_stripped",
        district: DistrictId::B,
        anchor: "B3",
        east_m: 3184.0,
        north_m: 5560.0,
        rot_rad: 0.55,
        glb_rel_path: "blender/exports/p6_art20_stripped_wreck.glb",
        drivable: false,
        readiness: AssetReadiness::GenericStandIn,
    },
    VehiclePulloutSpec {
        id: "VEH_B3_salvage_truck",
        district: DistrictId::B,
        anchor: "B3",
        east_m: 3138.0,
        north_m: 5588.0,
        rot_rad: -0.95,
        glb_rel_path: "blender/exports/p6_art20_salvage_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_B4_taxi",
        district: DistrictId::B,
        anchor: "B4",
        east_m: 3674.0,
        north_m: 4710.0,
        rot_rad: 0.20,
        glb_rel_path: "blender/exports/p6_art20_taxi.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
];

/// Wildlife spawn clearing in District B (pair: primary buck + pale-ear hind).
pub const B4_DEER_CLEAR_POS: (f64, f64) = (3722.0, 4738.0);
pub const B4_DEER_HIND_POS: (f64, f64) = (3727.5, 4742.0);

/// Named PA horn chain directions (refuge threshold -> clockwise next horn).
pub const AB_PA_CHAINS: [(&str, &str); 2] = [("A3", "A4"), ("B2", "B3")];

/// Named equipment spawns inside Districts A & B.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EquipmentPlacement {
    pub code: &'static str,
    pub item: &'static str,
    pub site: &'static str,
    pub access: &'static str,
    pub readiness: AssetReadiness,
}

pub const AB_EQUIPMENT: [EquipmentPlacement; 8] = [
    EquipmentPlacement {
        code: "IC22",
        item: "resin",
        site: "A2",
        access: "local search",
        readiness: AssetReadiness::NotCreated,
    },
    EquipmentPlacement {
        code: "IC43",
        item: "sling",
        site: "A3",
        access: "local search",
        readiness: AssetReadiness::NotCreated,
    },
    EquipmentPlacement {
        code: "IC47",
        item: "quilted jacket",
        site: "A3",
        access: "local search",
        readiness: AssetReadiness::NotCreated,
    },
    EquipmentPlacement {
        code: "IC18",
        item: "hatchet",
        site: "B1",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC37",
        item: "bolt bundle",
        site: "B2",
        access: "local search",
        readiness: AssetReadiness::NotCreated,
    },
    EquipmentPlacement {
        code: "IC45",
        item: "padded stock",
        site: "B1",
        access: "local search",
        readiness: AssetReadiness::NotCreated,
    },
    EquipmentPlacement {
        code: "IC57",
        item: "heating sachet",
        site: "B5",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC64",
        item: "Snowglass S3",
        site: "B2",
        access: "after M21 · fire stairs",
        readiness: AssetReadiness::NotCreated,
    },
];

/// Serializable layout bundle consumed directly by `blender/scripts/phase11_map/build_districts_ab_map.py`
/// so Rust and Blender share one exact source of truth.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AbLayoutExport {
    pub anchors: Vec<AnchorExport>,
    pub routes: Vec<RouteExport>,
    pub vehicles: Vec<VehicleExport>,
    pub encounters: Vec<EncounterExport>,
    pub deer_pair: [(f64, f64); 2],
    pub pa_chains: [(String, String); 2],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AnchorExport {
    pub id: String,
    pub name: String,
    pub east_m: f64,
    pub north_m: f64,
    pub elev_m: f64,
    pub asset_status: AssetReadiness,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RouteExport {
    pub id: String,
    pub from: String,
    pub to: String,
    pub kind: String,
    pub width_m: f64,
    pub points: Vec<RoutePoint>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VehicleExport {
    pub id: String,
    pub anchor: String,
    pub east_m: f64,
    pub north_m: f64,
    pub rot_rad: f64,
    pub glb_rel_path: String,
    pub readiness: AssetReadiness,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EncounterExport {
    pub site: String,
    pub beat: String,
    pub cue: String,
    pub is_side_story: bool,
    pub units: Vec<(String, u8)>,
}

/// Builds the canonical serializable layout bundle for Blender / tooling consumption.
pub fn export_ab_layout() -> AbLayoutExport {
    AbLayoutExport {
        anchors: AB_PLACEMENTS
            .iter()
            .map(|p| AnchorExport {
                id: format!("{}{}", p.id.district.code(), p.id.number),
                name: p.name.to_owned(),
                east_m: p.east_m,
                north_m: p.north_m,
                elev_m: p.elev_m,
                asset_status: p.asset_status,
            })
            .collect(),
        routes: AB_ROUTES
            .iter()
            .map(|r| RouteExport {
                id: r.id.to_owned(),
                from: r.from.to_owned(),
                to: r.to.to_owned(),
                kind: r.lane_class.kind_tag().to_owned(),
                width_m: r.lane_class.total_width_m(),
                points: r.points.to_vec(),
            })
            .collect(),
        vehicles: AB_VEHICLES
            .iter()
            .map(|v| VehicleExport {
                id: v.id.to_owned(),
                anchor: v.anchor.to_owned(),
                east_m: v.east_m,
                north_m: v.north_m,
                rot_rad: v.rot_rad,
                glb_rel_path: v.glb_rel_path.to_owned(),
                readiness: v.readiness,
            })
            .collect(),
        encounters: AB_ENCOUNTERS
            .iter()
            .map(|e| EncounterExport {
                site: e.site.to_owned(),
                beat: e.beat.to_owned(),
                cue: e.cue.to_owned(),
                is_side_story: e.is_side_story,
                units: e
                    .counts
                    .iter()
                    .map(|(c, n)| ((*c).to_owned(), *n))
                    .collect(),
            })
            .collect(),
        deer_pair: [B4_DEER_CLEAR_POS, B4_DEER_HIND_POS],
        pa_chains: [
            (AB_PA_CHAINS[0].0.to_owned(), AB_PA_CHAINS[0].1.to_owned()),
            (AB_PA_CHAINS[1].0.to_owned(), AB_PA_CHAINS[1].1.to_owned()),
        ],
    }
}
