//! Terrain elevation datum (L2 tide = 0 m), road/path/bridge widths, and vehicle grade checks.

use crate::valley::DistrictId;
use serde::{Deserialize, Serialize};

/// Reference datum: L2 (Reed Port ferry market) tide level = 0 m.
pub const DATUM_L2_TIDE_M: f64 = 0.0;

/// Maximum recommended vehicle grade percentage (10%).
pub const MAX_VEHICLE_GRADE_PCT: f64 = 10.0;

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
