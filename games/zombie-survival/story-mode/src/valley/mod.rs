//! Phase 2 — Karst Valley atlas, coordinates, districts, routes, streaming, and homes.
//!
//! Isolated from the five-wave/endless arena ruleset and additive to the Phase 1 Story Mode host.

pub mod atlas;
pub mod cottage;
pub mod districts_ab;
pub mod districts_cde;
pub mod districts_fgh;
pub mod districts_ijkl;
pub mod homes;
pub mod routes;
pub mod streaming;

use serde::{Deserialize, Serialize};

/// Planning rectangle width in kilometers (east-west).
pub const VALLEY_WIDTH_KM: f64 = 8.0;
/// Planning rectangle height in kilometers (north-south).
pub const VALLEY_HEIGHT_KM: f64 = 6.0;
/// Total planning rectangle area in km² (8 × 6 km).
pub const VALLEY_TOTAL_AREA_KM2: f64 = 48.0;
/// Area reserved for cliffs, deep water, and scenic edges in km².
pub const VALLEY_RESERVED_AREA_KM2: f64 = 6.0;
/// Target traversable area (including shallow water and skiff routes) in km².
pub const VALLEY_TARGET_TRAVERSABLE_KM2: f64 = 42.0;
/// Alternative rejected 30 × 30 km footprint area in km².
pub const ALTERNATIVE_VALLEY_AREA_KM2: f64 = 900.0;

/// Legacy Sector 07 arena side length in meters (160 × 160 m).
pub const SECTOR_07_SIDE_M: f64 = 160.0;
/// Legacy Sector 07 arena area in km² (0.0256 km²).
pub const SECTOR_07_AREA_KM2: f64 = 0.0256;
/// Number of Sector 07 footprints fitting in the 48 km² rectangle.
pub const SECTOR_07_EQUIVALENT_COUNT: u32 = 1875;

/// West Road Sector 07 center in valley kilometers (east, north).
pub const SECTOR_07_CENTER_KM: KmCoord = KmCoord {
    east: 1.0,
    north: 1.0,
};
/// West Road spawn coordinate in valley kilometers.
pub const WEST_ROAD_SPAWN_KM: KmCoord = KmCoord {
    east: 0.944,
    north: 0.964,
};
/// Sector 07 pad coordinate in valley kilometers.
pub const SECTOR_07_PAD_KM: KmCoord = KmCoord {
    east: 1.0,
    north: 1.0,
};
/// West Road clinic center coordinate in valley kilometers.
pub const WEST_ROAD_CLINIC_KM: KmCoord = KmCoord {
    east: 0.959,
    north: 0.959,
};
/// Local Z positions (in meters) preserved for the two West Road clinic doors (M01).
pub const CLINIC_DOOR_LOCAL_Z_M: [f64; 2] = [36.0, 46.0];

/// Valley world coordinate measured in kilometers from the southwest corner (0, 0).
/// North is up (+north), east is right (+east).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct KmCoord {
    /// Distance east from southwest corner (0.0..=8.0 km).
    pub east: f64,
    /// Distance north from southwest corner (0.0..=6.0 km).
    pub north: f64,
}

impl KmCoord {
    /// Returns true if the coordinate lies inside the 8 × 6 km planning rectangle.
    pub fn in_bounds(self) -> bool {
        (0.0..=VALLEY_WIDTH_KM).contains(&self.east)
            && (0.0..=VALLEY_HEIGHT_KM).contains(&self.north)
    }

    /// Straight-line distance in kilometers.
    pub fn distance_km(self, other: Self) -> f64 {
        (self.east - other.east).hypot(self.north - other.north)
    }

    /// Straight-line distance in meters.
    pub fn distance_m(self, other: Self) -> f64 {
        self.distance_km(other) * 1000.0
    }

    /// Converts a Sector 07 local coordinate (meters, X east, Z south) into valley km.
    ///
    /// Per the plan: "Add local X in kilometers to east and subtract local Z in kilometers
    /// from north."
    pub fn from_sector_07_local(local_x_m: f64, local_z_m: f64) -> Self {
        Self {
            east: SECTOR_07_CENTER_KM.east + (local_x_m / 1000.0),
            north: SECTOR_07_CENTER_KM.north - (local_z_m / 1000.0),
        }
    }

    /// Converts a valley km coordinate back into Sector 07 local meters (X east, Z south).
    pub fn to_sector_07_local(self) -> (f64, f64) {
        let local_x_m = (self.east - SECTOR_07_CENTER_KM.east) * 1000.0;
        let local_z_m = (SECTOR_07_CENTER_KM.north - self.north) * 1000.0;
        (local_x_m, local_z_m)
    }

    /// Returns which 2 × 2 km district contains this coordinate, if in bounds.
    pub fn district(self) -> Option<DistrictId> {
        if !self.in_bounds() {
            return None;
        }
        let col = ((self.east / 2.0).floor() as usize).min(3);
        let row = ((self.north / 2.0).floor() as usize).min(2);
        // Grid north-to-south: A..D (row 2), E..H (row 1), I..L (row 0)
        Some(match (row, col) {
            (2, 0) => DistrictId::A,
            (2, 1) => DistrictId::B,
            (2, 2) => DistrictId::C,
            (2, 3) => DistrictId::D,
            (1, 0) => DistrictId::E,
            (1, 1) => DistrictId::F,
            (1, 2) => DistrictId::G,
            (1, 3) => DistrictId::H,
            (0, 0) => DistrictId::I,
            (0, 1) => DistrictId::J,
            (0, 2) => DistrictId::K,
            (0, 3) => DistrictId::L,
            _ => unreachable!("col in 0..=3 and row in 0..=2"),
        })
    }

    /// Returns a new coordinate displaced by compass direction and distance in meters.
    pub fn offset_m(self, dir: CompassDir, meters: f64) -> Self {
        let km = meters / 1000.0;
        let (de, dn) = dir.unit_vector();
        Self {
            east: self.east + de * km,
            north: self.north + dn * km,
        }
    }
}

/// Cardinal and intercardinal compass directions used for outpost and home offsets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CompassDir {
    North,
    South,
    East,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

impl CompassDir {
    /// Unit vector (east, north).
    pub fn unit_vector(self) -> (f64, f64) {
        let d = std::f64::consts::FRAC_1_SQRT_2;
        match self {
            Self::North => (0.0, 1.0),
            Self::South => (0.0, -1.0),
            Self::East => (1.0, 0.0),
            Self::West => (-1.0, 0.0),
            Self::NorthEast => (d, d),
            Self::NorthWest => (-d, d),
            Self::SouthEast => (d, -d),
            Self::SouthWest => (-d, -d),
        }
    }
}

/// The twelve 2 × 2 km districts of Karst Valley.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DistrictId {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
}

impl DistrictId {
    /// All twelve districts in alphabetical (north-to-south, west-to-east) order.
    pub const ALL: [Self; 12] = [
        Self::A,
        Self::B,
        Self::C,
        Self::D,
        Self::E,
        Self::F,
        Self::G,
        Self::H,
        Self::I,
        Self::J,
        Self::K,
        Self::L,
    ];

    /// Grid bounds (west, south, east, north) in kilometers.
    pub fn bounds_km(self) -> (f64, f64, f64, f64) {
        let (row, col) = match self {
            Self::A => (2, 0),
            Self::B => (2, 1),
            Self::C => (2, 2),
            Self::D => (2, 3),
            Self::E => (1, 0),
            Self::F => (1, 1),
            Self::G => (1, 2),
            Self::H => (1, 3),
            Self::I => (0, 0),
            Self::J => (0, 1),
            Self::K => (0, 2),
            Self::L => (0, 3),
        };
        let west = (col as f64) * 2.0;
        let south = (row as f64) * 2.0;
        (west, south, west + 2.0, south + 2.0)
    }

    /// Canonical single-letter code ("A".."L").
    pub fn code(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
            Self::E => "E",
            Self::F => "F",
            Self::G => "G",
            Self::H => "H",
            Self::I => "I",
            Self::J => "J",
            Self::K => "K",
            Self::L => "L",
        }
    }
}

/// Unique identifier for a numbered landmark anchor (e.g., A1..L4) or outpost (A5..L5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AnchorId {
    /// Owning district (A..L).
    pub district: DistrictId,
    /// Anchor number: 1..=4 for primary anchors, 5 for outpost.
    pub number: u8,
}

impl AnchorId {
    /// Constructs a new anchor identifier.
    pub const fn new(district: DistrictId, number: u8) -> Self {
        Self { district, number }
    }

    /// True if this is a district outpost (number 5).
    pub const fn is_outpost(self) -> bool {
        self.number == 5
    }
}
