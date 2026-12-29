//! Authored map layout, route geometry, Lake Vela exclusion & raised foundations,
//! pool/lake separation, Spill Crown gantries/relay rules, Chalk Step switchbacks,
//! encounter/sound budgets, boss mechanics, and asset-readiness records for
//! **District C (Lake Vela)**, **District D (Spill Crown)**, and **District E (Chalk Step)**
//! from the Second Bell Karst Valley master map plan.
//!
//! Zero placeholder policy: only verified real binary `.glb` assets are marked
//! [`AssetReadiness::RealGlbOnDisk`]; sculpted catalog-only exteriors stay
//! [`AssetReadiness::CatalogExteriorOnly`], generic boxes stay
//! [`AssetReadiness::CatalogGenericFallback`], and uncreated assets stay
//! [`AssetReadiness::NotCreated`].

use super::districts_ab::{
    AnchorExport, AnchorPlacement, AssetReadiness, AuthoredRoute, EncounterExport,
    EncounterGroupSpec, EquipmentPlacement, LaneClass, RouteDecisionCadence, RouteExport,
    RoutePoint, SeparatedCrossing, VehicleExport, VehiclePulloutSpec,
};
use super::{AnchorId, DistrictId};
use serde::{Deserialize, Serialize};

/// Lake Vela surface datum (meters above L2 tide = 0 m). Strictly separate from C3 pool level.
pub const LAKE_VELA_SURFACE_M: f64 = 152.0;
/// Lake Vela exclusion center (meters from valley SW corner), matching `build_karst_valley_map.py`.
pub const LAKE_VELA_CENTER_M: (f64, f64) = (4980.0, 5050.0);
/// Lake Vela exclusion semi-axes `(rx, ry)` in meters.
pub const LAKE_VELA_RADII_M: (f64, f64) = (560.0, 420.0);

/// C3 Drowned Hotel pool water level when full (meters above L2 datum). Independent of lake level.
pub const C3_POOL_FULL_M: f64 = 154.6;
/// C3 Drowned Hotel pool water level when drained (meters above L2 datum).
pub const C3_POOL_DRAINED_M: f64 = 151.4;
/// Number of B05 anchor floats and damage per float.
pub const B05_FLOAT_COUNT: u8 = 3;
pub const B05_FLOAT_HP: u16 = 75;
/// Telegraph lead time before a B05 rush (seconds).
pub const B05_WHISTLE_TELEGRAPH_S: f64 = 1.5;

/// C4 suspended basket footprint (meters) and footprint-pair count.
pub const C4_BASKET_WIDTH_M: f64 = 3.6;
pub const C4_BASKET_DEPTH_M: f64 = 2.4;
pub const C4_BASKET_FOOTPRINT_PAIRS: u8 = 8;

/// D4 / B08 Choir constants.
pub const B08_REVERSAL_WARNING_S: f64 = 2.0;
pub const B08_CROWD_GROUPS: u8 = 3;
pub const B08_CROWD_GROUP_SIZE: u8 = 4;
/// Separate 8-lamp arrival hut beyond the D skyline (east of D2/D3 ridge).
pub const D_ARRIVAL_HUT_POS: (f64, f64, f64) = (7860.0, 5480.0, 174.0);
pub const D_ARRIVAL_HUT_LAMPS: u8 = 8;

/// E3 / B09 White Dog constants.
pub const B09_POUNCE_WINDUP_S: f64 = 0.9;
pub const B09_CLASP_COUNT: u8 = 2;
pub const B09_CLASP_HP: u16 = 80;

/// Wildlife positions from the district plans.
pub const C1_TROUT_POS: (f64, f64) = (4328.0, 4562.0);
pub const E1_RESCUE_DOG_POS: (f64, f64) = (680.0, 2448.0);

/// Named PA control-to-first-horn chains for Districts C, D, and E.
pub const CDE_PA_CHAINS: [(&str, &str); 3] = [("C2", "C3"), ("D1", "D2"), ("E1", "E2")];

/// Normalized Lake Vela exclusion distance matching `build_karst_valley_map.py`.
/// Values `< 1.0` lie inside the Phase 11 lake exclusion footprint.
pub fn lake_vela_dist(east_m: f64, north_m: f64) -> f64 {
    let dx = (east_m - LAKE_VELA_CENTER_M.0) / LAKE_VELA_RADII_M.0;
    let dy = (north_m - LAKE_VELA_CENTER_M.1) / LAKE_VELA_RADII_M.1;
    let ang = dy.atan2(dx);
    let wobble = 0.14 * (ang * 3.0 + 0.7).sin() + 0.08 * (ang * 5.0).cos();
    dx.hypot(dy) + wobble
}

/// True if `(east_m, north_m)` falls inside the Phase 11 Lake Vela exclusion footprint (`ld < 1.15`).
pub fn inside_lake_vela_exclusion(east_m: f64, north_m: f64) -> bool {
    lake_vela_dist(east_m, north_m) < 1.15
}

/// State of the C3 hotel pool, strictly decoupled from Lake Vela's surface level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct C3PoolState {
    pub lake_level_m: f64,
    pub pool_level_m: f64,
    pub valve_a_open: bool,
    pub valve_b_open: bool,
    pub lane_dividers_dropped: bool,
    pub floats_broken: u8,
}

impl Default for C3PoolState {
    fn default() -> Self {
        Self {
            lake_level_m: LAKE_VELA_SURFACE_M,
            pool_level_m: C3_POOL_FULL_M,
            valve_a_open: false,
            valve_b_open: false,
            lane_dividers_dropped: false,
            floats_broken: 0,
        }
    }
}

impl C3PoolState {
    /// Opens valve 1 or 2 in either order, lowering only the pool water plane.
    pub fn open_valve(&mut self, valve: u8) {
        match valve {
            1 => self.valve_a_open = true,
            2 => self.valve_b_open = true,
            _ => return,
        }
        let open_count = u8::from(self.valve_a_open) + u8::from(self.valve_b_open);
        let t = f64::from(open_count) * 0.5;
        self.pool_level_m = C3_POOL_FULL_M + (C3_POOL_DRAINED_M - C3_POOL_FULL_M) * t;
    }

    pub fn is_drained(&self) -> bool {
        self.valve_a_open && self.valve_b_open
    }

    /// True if B05 can be resolved (either dividers dropped or all 3 anchor floats broken).
    pub fn b05_resolved(&self) -> bool {
        self.lane_dividers_dropped || self.floats_broken >= B05_FLOAT_COUNT
    }
}

/// M38–M40 reversibility: all departures remain reversible until M40B confirmation.
pub fn departures_reversible(mission_code: &str) -> bool {
    !matches!(mission_code, "M40B" | "M40C" | "M40D")
}

/// True if the E3 M18B encounter is suppressed (during optional hunt S15).
pub fn e3_encounter_suppressed(s15_active: bool) -> bool {
    s15_active
}

/// CHAIR choice at M30 affecting M39 final override behavior.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChairChoice {
    KeepSaye,
    Council,
}

/// True if Saye's personal order interrupts M39 unless S24 supplies blank-air silence.
pub fn m39_saye_interrupts(choice: ChairChoice, s24_blank_air_recorded: bool) -> bool {
    match choice {
        ChairChoice::KeepSaye => !s24_blank_air_recorded,
        ChairChoice::Council => true, // Recorded objection can still interrupt once.
    }
}

/// True if the M37 cable test car is permitted to carry passengers (always false: ballast only).
pub const M37_PASSENGERS_ALLOWED_ON_TEST_CAR: bool = false;

/// Residential home placement for Districts C, D, and E with Phase 11 lake exclusion metadata.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CdeHomeSpec {
    pub id: &'static str,
    pub district: DistrictId,
    pub near: &'static str,
    pub resident: &'static str,
    pub east_m: f64,
    pub north_m: f64,
    pub kit: &'static str,
    pub condition: &'static str,
    pub in_lake_exclusion: bool,
    pub raised_or_flooded_foundation: bool,
    pub dry_upper_connection: &'static str,
    pub asset_status: AssetReadiness,
}

/// All 18 residential addresses across Districts C, D, and E (exact atlas offsets).
pub const CDE_HOMES: [CdeHomeSpec; 18] = [
    // District C · Lake Vela (C01, C03, C06 fall inside Phase 11 lake exclusion -> raised/flooded foundations)
    CdeHomeSpec {
        id: "C01",
        district: DistrictId::C,
        near: "C2",
        resident: "Lakeside orderly",
        east_m: 4576.0,
        north_m: 5236.0,
        kit: "Flood house",
        condition: "Authored",
        in_lake_exclusion: true,
        raised_or_flooded_foundation: true,
        dry_upper_connection:
            "Upper timber walkway stitched to C2 infirmary terrace above 152 m lake datum",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    CdeHomeSpec {
        id: "C02",
        district: DistrictId::C,
        near: "C1",
        resident: "Boat painter",
        east_m: 4450.0,
        north_m: 4550.0,
        kit: "Flood house",
        condition: "Adapted",
        in_lake_exclusion: false,
        raised_or_flooded_foundation: false,
        dry_upper_connection: "Direct ground entry on east-west promenade approach",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    CdeHomeSpec {
        id: "C03",
        district: DistrictId::C,
        near: "C3",
        resident: "Wedding photographer",
        east_m: 5300.0,
        north_m: 4910.0,
        kit: "Flood house",
        condition: "Adapted",
        in_lake_exclusion: true,
        raised_or_flooded_foundation: true,
        dry_upper_connection:
            "Raised pilings with dry balcony bridge north to C3 hotel upper floor",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    CdeHomeSpec {
        id: "C04",
        district: DistrictId::C,
        near: "C4",
        resident: "Holiday porter",
        east_m: 5560.0,
        north_m: 5610.0,
        kit: "Flood house",
        condition: "Adapted",
        in_lake_exclusion: false,
        raised_or_flooded_foundation: false,
        dry_upper_connection: "High outer ridge terrace west of C4 cable landing",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    CdeHomeSpec {
        id: "C05",
        district: DistrictId::C,
        near: "C1",
        resident: "Retired lifeguard",
        east_m: 4310.0,
        north_m: 4680.0,
        kit: "Flood house",
        condition: "Damaged",
        in_lake_exclusion: false,
        raised_or_flooded_foundation: false,
        dry_upper_connection: "Balcony return north of C1 resort gate above flood line",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    CdeHomeSpec {
        id: "C06",
        district: DistrictId::C,
        near: "C3",
        resident: "Bath attendant",
        east_m: 5413.0,
        north_m: 4907.0,
        kit: "Flood house",
        condition: "Damaged",
        in_lake_exclusion: true,
        raised_or_flooded_foundation: true,
        dry_upper_connection:
            "Flooded lower stone plinth with dry catwalk north-west to C3 pool rim",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    // District D · Spill Crown (Keeper cabin)
    CdeHomeSpec {
        id: "D01",
        district: DistrictId::D,
        near: "D1",
        resident: "Pressure reader",
        east_m: 6266.0,
        north_m: 5256.0,
        kit: "Keeper cabin",
        condition: "Authored",
        in_lake_exclusion: false,
        raised_or_flooded_foundation: false,
        dry_upper_connection: "Crest road southwest approach",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    CdeHomeSpec {
        id: "D02",
        district: DistrictId::D,
        near: "D3",
        resident: "Basket operator",
        east_m: 7750.0,
        north_m: 4420.0,
        kit: "Keeper cabin",
        condition: "Adapted",
        in_lake_exclusion: false,
        raised_or_flooded_foundation: false,
        dry_upper_connection: "Penstock east terrace bench",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    CdeHomeSpec {
        id: "D03",
        district: DistrictId::D,
        near: "D4",
        resident: "Night announcer",
        east_m: 6620.0,
        north_m: 4540.0,
        kit: "Keeper cabin",
        condition: "Adapted",
        in_lake_exclusion: false,
        raised_or_flooded_foundation: false,
        dry_upper_connection: "South dry trench margin overlooking plunge basin",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    CdeHomeSpec {
        id: "D04",
        district: DistrictId::D,
        near: "D2",
        resident: "Gate mechanic",
        east_m: 6960.0,
        north_m: 5650.0,
        kit: "Keeper cabin",
        condition: "Adapted",
        in_lake_exclusion: false,
        raised_or_flooded_foundation: false,
        dry_upper_connection: "West gallery spur beside counterweight hall",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    CdeHomeSpec {
        id: "D05",
        district: DistrictId::D,
        near: "D3",
        resident: "Window washer",
        east_m: 7610.0,
        north_m: 4550.0,
        kit: "Keeper cabin",
        condition: "Damaged",
        in_lake_exclusion: false,
        raised_or_flooded_foundation: false,
        dry_upper_connection: "North penstock stair landing",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    CdeHomeSpec {
        id: "D06",
        district: DistrictId::D,
        near: "D1",
        resident: "Rescue diver",
        east_m: 6443.0,
        north_m: 5207.0,
        kit: "Keeper cabin",
        condition: "Damaged",
        in_lake_exclusion: false,
        raised_or_flooded_foundation: false,
        dry_upper_connection: "Southeast crest service stair",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    // District E · Chalk Step (Quarry terrace)
    CdeHomeSpec {
        id: "E01",
        district: DistrictId::E,
        near: "E1",
        resident: "Quarry medic",
        east_m: 606.0,
        north_m: 2396.0,
        kit: "Quarry terrace",
        condition: "Authored",
        in_lake_exclusion: false,
        raised_or_flooded_foundation: false,
        dry_upper_connection: "Lower spoil camp terrace",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    CdeHomeSpec {
        id: "E02",
        district: DistrictId::E,
        near: "E2",
        resident: "Survey assistant",
        east_m: 1550.0,
        north_m: 3140.0,
        kit: "Quarry terrace",
        condition: "Adapted",
        in_lake_exclusion: false,
        raised_or_flooded_foundation: false,
        dry_upper_connection: "East survey rim bench",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    CdeHomeSpec {
        id: "E03",
        district: DistrictId::E,
        near: "E4",
        resident: "Pump crew",
        east_m: 510.0,
        north_m: 3570.0,
        kit: "Quarry terrace",
        condition: "Adapted",
        in_lake_exclusion: false,
        raised_or_flooded_foundation: false,
        dry_upper_connection: "South sump approach above wet cut",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    CdeHomeSpec {
        id: "E04",
        district: DistrictId::E,
        near: "E3",
        resident: "Stone cutter",
        east_m: 1490.0,
        north_m: 2420.0,
        kit: "Quarry terrace",
        condition: "Adapted",
        in_lake_exclusion: false,
        raised_or_flooded_foundation: false,
        dry_upper_connection: "West pit bench overlooking white chute",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    CdeHomeSpec {
        id: "E05",
        district: DistrictId::E,
        near: "E4",
        resident: "Roof repairer",
        east_m: 510.0,
        north_m: 3810.0,
        kit: "Quarry terrace",
        condition: "Damaged",
        in_lake_exclusion: false,
        raised_or_flooded_foundation: false,
        dry_upper_connection: "North sump ridge",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
    CdeHomeSpec {
        id: "E06",
        district: DistrictId::E,
        near: "E2",
        resident: "Kennel volunteer",
        east_m: 1523.0,
        north_m: 3027.0,
        kit: "Quarry terrace",
        condition: "Damaged",
        in_lake_exclusion: false,
        raised_or_flooded_foundation: false,
        dry_upper_connection: "Southeast pine shelf below survey rim",
        asset_status: AssetReadiness::CatalogGenericFallback,
    },
];

/// All 15 landmark & outpost placements for Districts C, D, and E.
pub const CDE_PLACEMENTS: [AnchorPlacement; 15] = [
    // District C · Lake Vela (3.00 km² target reach, Refuge C2)
    AnchorPlacement {
        id: AnchorId::new(DistrictId::C, 1),
        name: "Resort gate",
        east_m: 4310.0,
        north_m: 4550.0,
        elev_m: 152.0,
        expected_cell: (17, 18),
        target_reach_km2: 3.00,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "BLDG_C1_Resort_gate is generic box fallback; needs blue flood ticks on pillar, canceled luggage tags, roof flags marking high path.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::C, 2),
        name: "Lake infirmary",
        east_m: 4640.0,
        north_m: 5300.0,
        elev_m: 158.0,
        expected_cell: (18, 21),
        target_reach_km2: 3.00,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "BLDG_C2_Lake_infirmary (refuge) is generic box fallback; needs glass wall dividing linen beds from loading edge, flipping trolley handle, rotating room digit 6/9.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::C, 3),
        name: "Drowned hotel",
        east_m: 5300.0,
        north_m: 5020.0,
        elev_m: 155.0,
        expected_cell: (21, 20),
        target_reach_km2: 3.00,
        asset_status: AssetReadiness::CatalogExteriorOnly,
        asset_note: "Sculpted 3-story BLDG_C3_Drowned_hotel exists in P7 catalog (balconies, portico, flooded band, pool & umbrellas); needs walkable interior, two dry roofs, kitchen bypass, luggage hoist, separate movable pool water plane & B05 lanes.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::C, 4),
        name: "Cable landing",
        east_m: 5740.0,
        north_m: 5610.0,
        elev_m: 162.0,
        expected_cell: (22, 22),
        target_reach_km2: 3.00,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "BLDG_C4_Cable_landing shell is generic box fallback; real 3.6x2.4 m C4_Suspended_Basket.glb (8 footprint pairs) exists and is placed directly.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::C, 5),
        name: "Lost luggage",
        east_m: 4180.0,
        north_m: 4550.0,
        elev_m: 152.5,
        expected_cell: (16, 18),
        target_reach_km2: 3.00,
        asset_status: AssetReadiness::NotCreated,
        asset_note: "Outpost C5 (west 130 m of C1); needs red parasol, dry wrap, tram stairs, rear gap and salvage cabinet.",
    },
    // District D · Spill Crown (3.15 km² target reach, Refuge D1)
    AnchorPlacement {
        id: AnchorId::new(DistrictId::D, 1),
        name: "Crest house",
        east_m: 6330.0,
        north_m: 5320.0,
        elev_m: 166.0,
        expected_cell: (25, 21),
        target_reach_km2: 3.15,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "BLDG_D1_Crest_house (refuge) is generic box fallback; needs square ridge window, eight test drums in two fours, separate brass return bell over platform.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::D, 2),
        name: "Counterweight hall",
        east_m: 7140.0,
        north_m: 5650.0,
        elev_m: 162.0,
        expected_cell: (28, 22),
        target_reach_km2: 3.15,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "BLDG_D2_Counterweight_hall is generic box fallback; needs exposed weight runway behind mesh, readable inspection flags from both levels, slack pin housing (R07).",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::D, 3),
        name: "Penstock stairs",
        east_m: 7610.0,
        north_m: 4420.0,
        elev_m: 136.0,
        expected_cell: (30, 17),
        target_reach_km2: 3.15,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "BLDG_D3_Penstock_stairs is generic box fallback; needs hollow tread above brass plaque, folding-lip inspection basket, dry bypass under overhead pressure pipes.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::D, 4),
        name: "Master relay",
        east_m: 6620.0,
        north_m: 4650.0,
        elev_m: 150.0,
        expected_cell: (26, 18),
        target_reach_km2: 3.15,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "Real binary blender/exports/phase07_buildings/BLDG_D4_Master_relay.glb (8.6 MB) verified and placed directly; needs interior patch bay, moving shutters & Choir lane scripting.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::D, 5),
        name: "Gauge shed",
        east_m: 7420.0,
        north_m: 4420.0,
        elev_m: 138.0,
        expected_cell: (29, 17),
        target_reach_km2: 3.15,
        asset_status: AssetReadiness::NotCreated,
        asset_note: "Outpost D5 (west 190 m of D3); needs black float, spare battery, trench access, rear gap and salvage cabinet.",
    },
    // District E · Chalk Step (3.35 km² target reach, Refuge E1)
    AnchorPlacement {
        id: AnchorId::new(DistrictId::E, 1),
        name: "Spoil camp",
        east_m: 670.0,
        north_m: 2460.0,
        elev_m: 120.0,
        expected_cell: (2, 9),
        target_reach_km2: 3.35,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "BLDG_E1_Spoil_camp (refuge) is generic box fallback; needs road-sign windbreak, blue bowl, rescue lead beside canvas survey table, visible bypass through tent.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::E, 2),
        name: "Survey rim",
        east_m: 1410.0,
        north_m: 3140.0,
        elev_m: 120.0,
        expected_cell: (5, 12),
        target_reach_km2: 3.35,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "BLDG_E2_Survey_rim is generic box fallback; needs twin-axis pivoting silver mirror, two sight stakes, split rock, pale crescent & Long noon stone under bent pine.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::E, 3),
        name: "White pit",
        east_m: 1670.0,
        north_m: 2420.0,
        elev_m: 86.0,
        expected_cell: (6, 9),
        target_reach_km2: 3.35,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "BLDG_E3_White_pit is generic box fallback; needs chalk-white chute, two bins, sliding kennel grille, whistle cord cleat, shadowed return ladder & B09 arena.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::E, 4),
        name: "Sump shaft",
        east_m: 510.0,
        north_m: 3680.0,
        elev_m: 52.0,
        expected_cell: (2, 14),
        target_reach_km2: 3.35,
        asset_status: AssetReadiness::CatalogGenericFallback,
        asset_note: "BLDG_E4_Sump_shaft is generic box fallback; needs two differently striped handwheels, wet-wall painted frog, animated falling water bands revealing yellow footholds.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::E, 5),
        name: "Lime weighbridge",
        east_m: 1670.0,
        north_m: 2570.0,
        elev_m: 92.0,
        expected_cell: (6, 10),
        target_reach_km2: 3.35,
        asset_status: AssetReadiness::NotCreated,
        asset_note: "Outpost E5 (north 150 m of E3); needs yellow scale, chalk, scree approach, rear gap and salvage cabinet.",
    },
];

// ---- District C Routes (zero crossings; deep lake stays outside high hotel route) ----
const C_PROMENADE_EW: [RoutePoint; 6] = [
    RoutePoint {
        east_m: 4310.0,
        north_m: 4550.0,
        elev_m: 152.0,
    },
    RoutePoint {
        east_m: 4550.0,
        north_m: 4550.0,
        elev_m: 152.8,
    },
    RoutePoint {
        east_m: 4860.0,
        north_m: 4550.0,
        elev_m: 153.2,
    },
    RoutePoint {
        east_m: 5200.0,
        north_m: 4550.0,
        elev_m: 153.0,
    },
    RoutePoint {
        east_m: 5520.0,
        north_m: 4720.0,
        elev_m: 154.2,
    },
    RoutePoint {
        east_m: 5300.0,
        north_m: 5020.0,
        elev_m: 155.0,
    },
];
const C1_C2_WEST_TERRACE: [RoutePoint; 5] = [
    RoutePoint {
        east_m: 4310.0,
        north_m: 4550.0,
        elev_m: 152.0,
    },
    RoutePoint {
        east_m: 4240.0,
        north_m: 4790.0,
        elev_m: 155.0,
    },
    RoutePoint {
        east_m: 4260.0,
        north_m: 5060.0,
        elev_m: 156.5,
    },
    RoutePoint {
        east_m: 4410.0,
        north_m: 5260.0,
        elev_m: 157.8,
    },
    RoutePoint {
        east_m: 4640.0,
        north_m: 5300.0,
        elev_m: 158.0,
    },
];
const C2_C3_HIGH_OUTER: [RoutePoint; 5] = [
    RoutePoint {
        east_m: 4640.0,
        north_m: 5300.0,
        elev_m: 158.0,
    },
    RoutePoint {
        east_m: 4820.0,
        north_m: 5640.0,
        elev_m: 161.0,
    },
    RoutePoint {
        east_m: 5200.0,
        north_m: 5680.0,
        elev_m: 161.5,
    },
    RoutePoint {
        east_m: 5520.0,
        north_m: 5450.0,
        elev_m: 159.0,
    },
    RoutePoint {
        east_m: 5300.0,
        north_m: 5020.0,
        elev_m: 155.0,
    },
];
const C3_C4_EAST_TERRACE: [RoutePoint; 4] = [
    RoutePoint {
        east_m: 5300.0,
        north_m: 5020.0,
        elev_m: 155.0,
    },
    RoutePoint {
        east_m: 5590.0,
        north_m: 5160.0,
        elev_m: 157.5,
    },
    RoutePoint {
        east_m: 5720.0,
        north_m: 5390.0,
        elev_m: 160.0,
    },
    RoutePoint {
        east_m: 5740.0,
        north_m: 5610.0,
        elev_m: 162.0,
    },
];
const C4_C1_OUTER_ROAD: [RoutePoint; 6] = [
    RoutePoint {
        east_m: 5740.0,
        north_m: 5610.0,
        elev_m: 162.0,
    },
    RoutePoint {
        east_m: 5890.0,
        north_m: 5250.0,
        elev_m: 160.0,
    },
    RoutePoint {
        east_m: 5860.0,
        north_m: 4720.0,
        elev_m: 158.0,
    },
    RoutePoint {
        east_m: 5460.0,
        north_m: 4320.0,
        elev_m: 156.0,
    },
    RoutePoint {
        east_m: 4820.0,
        north_m: 4240.0,
        elev_m: 154.0,
    },
    RoutePoint {
        east_m: 4310.0,
        north_m: 4550.0,
        elev_m: 152.0,
    },
];
const C1_C3_HOTEL_RAMP_CUT: [RoutePoint; 3] = [
    RoutePoint {
        east_m: 4310.0,
        north_m: 4550.0,
        elev_m: 152.0,
    },
    RoutePoint {
        east_m: 4890.0,
        north_m: 4680.0,
        elev_m: 155.8,
    },
    RoutePoint {
        east_m: 5300.0,
        north_m: 5020.0,
        elev_m: 155.0,
    },
];
const C1_C5_LUGGAGE_SPUR: [RoutePoint; 2] = [
    RoutePoint {
        east_m: 4310.0,
        north_m: 4550.0,
        elev_m: 152.0,
    },
    RoutePoint {
        east_m: 4180.0,
        north_m: 4550.0,
        elev_m: 152.5,
    },
];
const B4_C1_FIREBREAK_EAST: [RoutePoint; 3] = [
    RoutePoint {
        east_m: 3990.0,
        north_m: 4620.0,
        elev_m: 170.0,
    },
    RoutePoint {
        east_m: 4110.0,
        north_m: 4585.0,
        elev_m: 161.0,
    },
    RoutePoint {
        east_m: 4310.0,
        north_m: 4550.0,
        elev_m: 152.0,
    },
];
const C4_D1_CREST_BRIDGE: [RoutePoint; 3] = [
    RoutePoint {
        east_m: 5740.0,
        north_m: 5610.0,
        elev_m: 162.0,
    },
    RoutePoint {
        east_m: 6040.0,
        north_m: 5470.0,
        elev_m: 164.0,
    },
    RoutePoint {
        east_m: 6330.0,
        north_m: 5320.0,
        elev_m: 166.0,
    },
];
const C4_CABLE_OVERHEAD: [RoutePoint; 3] = [
    RoutePoint {
        east_m: 5300.0,
        north_m: 5020.0,
        elev_m: 178.0,
    },
    RoutePoint {
        east_m: 5540.0,
        north_m: 5330.0,
        elev_m: 184.0,
    },
    RoutePoint {
        east_m: 5740.0,
        north_m: 5610.0,
        elev_m: 186.0,
    },
];

// ---- District D Routes (zero crossings; three gantries converge around D4) ----
const D1_D2_CREST_ARC: [RoutePoint; 4] = [
    RoutePoint {
        east_m: 6330.0,
        north_m: 5320.0,
        elev_m: 166.0,
    },
    RoutePoint {
        east_m: 6580.0,
        north_m: 5520.0,
        elev_m: 165.0,
    },
    RoutePoint {
        east_m: 6870.0,
        north_m: 5620.0,
        elev_m: 163.5,
    },
    RoutePoint {
        east_m: 7140.0,
        north_m: 5650.0,
        elev_m: 162.0,
    },
];
const D2_D3_EAST_GALLERY: [RoutePoint; 5] = [
    RoutePoint {
        east_m: 7140.0,
        north_m: 5650.0,
        elev_m: 162.0,
    },
    RoutePoint {
        east_m: 7390.0,
        north_m: 5380.0,
        elev_m: 156.0,
    },
    RoutePoint {
        east_m: 7520.0,
        north_m: 5060.0,
        elev_m: 150.0,
    },
    RoutePoint {
        east_m: 7590.0,
        north_m: 4740.0,
        elev_m: 143.0,
    },
    RoutePoint {
        east_m: 7610.0,
        north_m: 4420.0,
        elev_m: 136.0,
    },
];
const D3_D4_DRY_TRENCH: [RoutePoint; 4] = [
    RoutePoint {
        east_m: 7610.0,
        north_m: 4420.0,
        elev_m: 136.0,
    },
    RoutePoint {
        east_m: 7280.0,
        north_m: 4380.0,
        elev_m: 141.0,
    },
    RoutePoint {
        east_m: 6930.0,
        north_m: 4470.0,
        elev_m: 145.5,
    },
    RoutePoint {
        east_m: 6620.0,
        north_m: 4650.0,
        elev_m: 150.0,
    },
];
const D4_D1_VALVE_ARCH: [RoutePoint; 4] = [
    RoutePoint {
        east_m: 6620.0,
        north_m: 4650.0,
        elev_m: 150.0,
    },
    RoutePoint {
        east_m: 6430.0,
        north_m: 4860.0,
        elev_m: 155.5,
    },
    RoutePoint {
        east_m: 6340.0,
        north_m: 5090.0,
        elev_m: 161.0,
    },
    RoutePoint {
        east_m: 6330.0,
        north_m: 5320.0,
        elev_m: 166.0,
    },
];
const D1_D3_GANTRY_CUT: [RoutePoint; 4] = [
    RoutePoint {
        east_m: 6330.0,
        north_m: 5320.0,
        elev_m: 166.0,
    },
    RoutePoint {
        east_m: 6760.0,
        north_m: 5110.0,
        elev_m: 158.0,
    },
    RoutePoint {
        east_m: 7190.0,
        north_m: 4820.0,
        elev_m: 148.0,
    },
    RoutePoint {
        east_m: 7610.0,
        north_m: 4420.0,
        elev_m: 136.0,
    },
];
const D3_D5_GAUGE_SPUR: [RoutePoint; 2] = [
    RoutePoint {
        east_m: 7610.0,
        north_m: 4420.0,
        elev_m: 136.0,
    },
    RoutePoint {
        east_m: 7420.0,
        north_m: 4420.0,
        elev_m: 138.0,
    },
];
const D3_H4_PENSTOCK_SOUTH: [RoutePoint; 3] = [
    RoutePoint {
        east_m: 7610.0,
        north_m: 4420.0,
        elev_m: 136.0,
    },
    RoutePoint {
        east_m: 7640.0,
        north_m: 4210.0,
        elev_m: 120.0,
    },
    RoutePoint {
        east_m: 7660.0,
        north_m: 4000.0,
        elev_m: 104.0,
    },
];
const D2_ARRIVAL_HUT_PATH: [RoutePoint; 3] = [
    RoutePoint {
        east_m: 7140.0,
        north_m: 5650.0,
        elev_m: 162.0,
    },
    RoutePoint {
        east_m: 7540.0,
        north_m: 5620.0,
        elev_m: 168.0,
    },
    RoutePoint {
        east_m: 7860.0,
        north_m: 5480.0,
        elev_m: 174.0,
    },
];
const D_BASKET_OVERHEAD: [RoutePoint; 3] = [
    RoutePoint {
        east_m: 7140.0,
        north_m: 5650.0,
        elev_m: 178.0,
    },
    RoutePoint {
        east_m: 7375.0,
        north_m: 5035.0,
        elev_m: 172.0,
    },
    RoutePoint {
        east_m: 7610.0,
        north_m: 4420.0,
        elev_m: 160.0,
    },
];

// ---- District E Routes (two switchbacks around white pit; ZERO X-crossings!) ----
const E1_E2_SWITCHBACK_NORTH: [RoutePoint; 5] = [
    RoutePoint {
        east_m: 670.0,
        north_m: 2460.0,
        elev_m: 120.0,
    },
    RoutePoint {
        east_m: 655.0,
        north_m: 2740.0,
        elev_m: 120.0,
    },
    RoutePoint {
        east_m: 840.0,
        north_m: 2950.0,
        elev_m: 120.0,
    },
    RoutePoint {
        east_m: 1140.0,
        north_m: 3040.0,
        elev_m: 120.0,
    },
    RoutePoint {
        east_m: 1410.0,
        north_m: 3140.0,
        elev_m: 120.0,
    },
];
const E2_E3_SCREE_SWITCHBACK: [RoutePoint; 5] = [
    RoutePoint {
        east_m: 1410.0,
        north_m: 3140.0,
        elev_m: 120.0,
    },
    RoutePoint {
        east_m: 1680.0,
        north_m: 3010.0,
        elev_m: 111.0,
    },
    RoutePoint {
        east_m: 1860.0,
        north_m: 2810.0,
        elev_m: 102.0,
    },
    RoutePoint {
        east_m: 1830.0,
        north_m: 2590.0,
        elev_m: 93.0,
    },
    RoutePoint {
        east_m: 1670.0,
        north_m: 2420.0,
        elev_m: 86.0,
    },
];
const E3_E4_SOUTH_WEST_RIM: [RoutePoint; 6] = [
    RoutePoint {
        east_m: 1670.0,
        north_m: 2420.0,
        elev_m: 86.0,
    },
    RoutePoint {
        east_m: 1440.0,
        north_m: 2630.0,
        elev_m: 90.0,
    },
    RoutePoint {
        east_m: 1160.0,
        north_m: 2860.0,
        elev_m: 92.0,
    },
    RoutePoint {
        east_m: 920.0,
        north_m: 3180.0,
        elev_m: 76.0,
    },
    RoutePoint {
        east_m: 710.0,
        north_m: 3470.0,
        elev_m: 64.0,
    },
    RoutePoint {
        east_m: 510.0,
        north_m: 3680.0,
        elev_m: 52.0,
    },
];
const E4_E1_PUMP_WALK: [RoutePoint; 5] = [
    RoutePoint {
        east_m: 510.0,
        north_m: 3680.0,
        elev_m: 52.0,
    },
    RoutePoint {
        east_m: 440.0,
        north_m: 3340.0,
        elev_m: 68.0,
    },
    RoutePoint {
        east_m: 460.0,
        north_m: 3010.0,
        elev_m: 86.0,
    },
    RoutePoint {
        east_m: 540.0,
        north_m: 2710.0,
        elev_m: 104.0,
    },
    RoutePoint {
        east_m: 670.0,
        north_m: 2460.0,
        elev_m: 120.0,
    },
];
const E1_E3_CAMP_PIT_CUT: [RoutePoint; 4] = [
    RoutePoint {
        east_m: 670.0,
        north_m: 2460.0,
        elev_m: 120.0,
    },
    RoutePoint {
        east_m: 980.0,
        north_m: 2410.0,
        elev_m: 109.0,
    },
    RoutePoint {
        east_m: 1320.0,
        north_m: 2370.0,
        elev_m: 97.5,
    },
    RoutePoint {
        east_m: 1670.0,
        north_m: 2420.0,
        elev_m: 86.0,
    },
];
const E3_E5_WEIGHBRIDGE_SPUR: [RoutePoint; 2] = [
    RoutePoint {
        east_m: 1670.0,
        north_m: 2420.0,
        elev_m: 86.0,
    },
    RoutePoint {
        east_m: 1670.0,
        north_m: 2570.0,
        elev_m: 92.0,
    },
];
const F4_E2_SURVEY_TRAIL: [RoutePoint; 3] = [
    RoutePoint {
        east_m: 1990.0,
        north_m: 3260.0,
        elev_m: 94.0,
    },
    RoutePoint {
        east_m: 1710.0,
        north_m: 3210.0,
        elev_m: 107.0,
    },
    RoutePoint {
        east_m: 1410.0,
        north_m: 3140.0,
        elev_m: 120.0,
    },
];
const E4_A1_DRY_SHAFT_NORTH: [RoutePoint; 2] = [
    RoutePoint {
        east_m: 510.0,
        north_m: 3680.0,
        elev_m: 52.0,
    },
    RoutePoint {
        east_m: 530.0,
        north_m: 3990.0,
        elev_m: 78.0,
    },
];
const I2_E1_RELIEF_BYPASS: [RoutePoint; 3] = [
    RoutePoint {
        east_m: 780.0,
        north_m: 2010.0,
        elev_m: 90.0,
    },
    RoutePoint {
        east_m: 720.0,
        north_m: 2230.0,
        elev_m: 105.0,
    },
    RoutePoint {
        east_m: 670.0,
        north_m: 2460.0,
        elev_m: 120.0,
    },
];
const E2_E3_CRADLE_OVERHEAD: [RoutePoint; 3] = [
    RoutePoint {
        east_m: 1410.0,
        north_m: 3140.0,
        elev_m: 138.0,
    },
    RoutePoint {
        east_m: 1545.0,
        north_m: 2780.0,
        elev_m: 122.0,
    },
    RoutePoint {
        east_m: 1670.0,
        north_m: 2420.0,
        elev_m: 106.0,
    },
];

/// All authored non-crossing routes for Districts C, D, and E.
pub const CDE_ROUTES: [AuthoredRoute; 28] = [
    // District C
    AuthoredRoute {
        id: "C_Promenade_EW",
        from: "C1",
        to: "C3",
        lane_class: LaneClass::ServiceLane,
        points: &C_PROMENADE_EW,
        unlock_mission: 23,
        bidirectional: true,
        deliberate_vista: false,
        note: "East-west waterfront promenade aligned E->W; floods under spill warning after M24.",
    },
    AuthoredRoute {
        id: "C1_C2_WestTerrace",
        from: "C1",
        to: "C2",
        lane_class: LaneClass::ServiceLane,
        points: &C1_C2_WEST_TERRACE,
        unlock_mission: 23,
        bidirectional: true,
        deliberate_vista: false,
        note: "Dry raised west terrace stitching C1 gate to C2 infirmary above flooded shopfronts.",
    },
    AuthoredRoute {
        id: "C2_C3_HighOuter",
        from: "C2",
        to: "C3",
        lane_class: LaneClass::ServiceLane,
        points: &C2_C3_HIGH_OUTER,
        unlock_mission: 24,
        bidirectional: true,
        deliberate_vista: false,
        note: "High outer dry hotel route keeping deep Lake Vela strictly outside.",
    },
    AuthoredRoute {
        id: "C3_C4_EastTerrace",
        from: "C3",
        to: "C4",
        lane_class: LaneClass::ServiceLane,
        points: &C3_C4_EAST_TERRACE,
        unlock_mission: 24,
        bidirectional: true,
        deliberate_vista: false,
        note: "Luggage-hoist & dry terrace path from C3 hotel rim up to C4 cable landing.",
    },
    AuthoredRoute {
        id: "C4_C1_OuterRoad",
        from: "C4",
        to: "C1",
        lane_class: LaneClass::RoadWithShoulders,
        points: &C4_C1_OUTER_ROAD,
        unlock_mission: 24,
        bidirectional: true,
        deliberate_vista: false,
        note: "High outer return road circling past Lake Vela; stays <= 10% vehicle grade.",
    },
    AuthoredRoute {
        id: "C1_C3_HotelRampCut",
        from: "C1",
        to: "C3",
        lane_class: LaneClass::Footpath,
        points: &C1_C3_HOTEL_RAMP_CUT,
        unlock_mission: 24,
        bidirectional: true,
        deliberate_vista: false,
        note: "Earned C1<->C3 shortcut via hotel ramp to the pool balcony.",
    },
    AuthoredRoute {
        id: "C1_C5_LuggageSpur",
        from: "C1",
        to: "C5",
        lane_class: LaneClass::Footpath,
        points: &C1_C5_LUGGAGE_SPUR,
        unlock_mission: 23,
        bidirectional: true,
        deliberate_vista: false,
        note: "Tram-stair spur west 130 m to C5 lost luggage outpost.",
    },
    AuthoredRoute {
        id: "B4_C1_FirebreakEast",
        from: "B4",
        to: "C1",
        lane_class: LaneClass::RoadWithShoulders,
        points: &B4_C1_FIREBREAK_EAST,
        unlock_mission: 23,
        bidirectional: true,
        deliberate_vista: false,
        note: "Eastern half of M23 B4-C1 firebreak crossing.",
    },
    AuthoredRoute {
        id: "C4_D1_CrestBridge",
        from: "C4",
        to: "D1",
        lane_class: LaneClass::RoadWithShoulders,
        points: &C4_D1_CREST_BRIDGE,
        unlock_mission: 25,
        bidirectional: true,
        deliberate_vista: false,
        note: "M25 C4-D1 crest bridge with drum layby and safe return-crew turn.",
    },
    AuthoredRoute {
        id: "C3_C4_CableOverhead",
        from: "C3",
        to: "C4",
        lane_class: LaneClass::OverheadLine,
        points: &C4_CABLE_OVERHEAD,
        unlock_mission: 24,
        bidirectional: true,
        deliberate_vista: false,
        note: "Overhead C4 cable path supporting the 3.6 x 2.4 m ballast basket.",
    },
    // District D
    AuthoredRoute {
        id: "D1_D2_CrestArc",
        from: "D1",
        to: "D2",
        lane_class: LaneClass::RoadWithShoulders,
        points: &D1_D2_CREST_ARC,
        unlock_mission: 25,
        bidirectional: true,
        deliberate_vista: false,
        note: "White concrete dam crest arc from D1 crest house to D2 counterweight hall.",
    },
    AuthoredRoute {
        id: "D2_D3_EastGallery",
        from: "D2",
        to: "D3",
        lane_class: LaneClass::ServiceLane,
        points: &D2_D3_EAST_GALLERY,
        unlock_mission: 25,
        bidirectional: true,
        deliberate_vista: false,
        note: "Lit maintenance gallery descending along east dam face to D3 penstock stairs.",
    },
    AuthoredRoute {
        id: "D3_D4_DryTrench",
        from: "D3",
        to: "D4",
        lane_class: LaneClass::ServiceLane,
        points: &D3_D4_DRY_TRENCH,
        unlock_mission: 26,
        bidirectional: true,
        deliberate_vista: false,
        note: "Dry trench joining penstock bypass to D4 master relay.",
    },
    AuthoredRoute {
        id: "D4_D1_ValveArch",
        from: "D4",
        to: "D1",
        lane_class: LaneClass::ServiceLane,
        points: &D4_D1_VALVE_ARCH,
        unlock_mission: 25,
        bidirectional: true,
        deliberate_vista: false,
        note: "Protected gantry return from D4 valve arch up to D1 crest refuge.",
    },
    AuthoredRoute {
        id: "D1_D3_GantryCut",
        from: "D1",
        to: "D3",
        lane_class: LaneClass::Footpath,
        points: &D1_D3_GANTRY_CUT,
        unlock_mission: 26,
        bidirectional: true,
        deliberate_vista: false,
        note: "Earned D1<->D3 high gantry shortcut overlooking empty basin & Choir lanes.",
    },
    AuthoredRoute {
        id: "D3_D5_GaugeSpur",
        from: "D3",
        to: "D5",
        lane_class: LaneClass::Footpath,
        points: &D3_D5_GAUGE_SPUR,
        unlock_mission: 25,
        bidirectional: true,
        deliberate_vista: false,
        note: "Trench spur west 190 m to D5 gauge shed outpost.",
    },
    AuthoredRoute {
        id: "D3_H4_PenstockSouth",
        from: "D3",
        to: "H4",
        lane_class: LaneClass::Footpath,
        points: &D3_H4_PENSTOCK_SOUTH,
        unlock_mission: 26,
        bidirectional: true,
        deliberate_vista: false,
        note: "M26 D3-H4 lit service stair descending toward H4 coil store.",
    },
    AuthoredRoute {
        id: "D2_ArrivalHut_Skyline",
        from: "D2",
        to: "D_ARRIVAL",
        lane_class: LaneClass::Footpath,
        points: &D2_ARRIVAL_HUT_PATH,
        unlock_mission: 38,
        bidirectional: true,
        deliberate_vista: false,
        note: "Independent route to the separate 8-lamp arrival hut beyond the skyline.",
    },
    AuthoredRoute {
        id: "D2_D3_BasketOverhead",
        from: "D2",
        to: "D3",
        lane_class: LaneClass::OverheadLine,
        points: &D_BASKET_OVERHEAD,
        unlock_mission: 26,
        bidirectional: true,
        deliberate_vista: false,
        note: "Overhead inspection basket runway separated above D1_D3_GantryCut.",
    },
    // District E
    AuthoredRoute {
        id: "E1_E2_SwitchbackNorth",
        from: "E1",
        to: "E2",
        lane_class: LaneClass::RoadWithShoulders,
        points: &E1_E2_SWITCHBACK_NORTH,
        unlock_mission: 17,
        bidirectional: true,
        deliberate_vista: false,
        note: "Primary north switchback rim road keeping survey rim E2 readable from E1.",
    },
    AuthoredRoute {
        id: "E2_E3_ScreeSwitchback",
        from: "E2",
        to: "E3",
        lane_class: LaneClass::ServiceLane,
        points: &E2_E3_SCREE_SWITCHBACK,
        unlock_mission: 18,
        bidirectional: true,
        deliberate_vista: false,
        note: "Outer east switchback bench descending from survey rim E2 into white pit E3.",
    },
    AuthoredRoute {
        id: "E3_E4_SouthWestRim",
        from: "E3",
        to: "E4",
        lane_class: LaneClass::RoadWithShoulders,
        points: &E3_E4_SOUTH_WEST_RIM,
        unlock_mission: 18,
        bidirectional: true,
        deliberate_vista: false,
        note:
            "Outer south-west quarry bench bypassing E1 to reach E4 sump shaft with ZERO crossings.",
    },
    AuthoredRoute {
        id: "E4_E1_PumpWalk",
        from: "E4",
        to: "E1",
        lane_class: LaneClass::ServiceLane,
        points: &E4_E1_PUMP_WALK,
        unlock_mission: 18,
        bidirectional: true,
        deliberate_vista: false,
        note: "West pump-walk climb returning from E4 sump shaft up to E1 spoil camp.",
    },
    AuthoredRoute {
        id: "E1_E3_CampPitCut",
        from: "E1",
        to: "E3",
        lane_class: LaneClass::Footpath,
        points: &E1_E3_CAMP_PIT_CUT,
        unlock_mission: 18,
        bidirectional: true,
        deliberate_vista: false,
        note: "Earned E1<->E3 camp-ramp shortcut along the near white pit ledge.",
    },
    AuthoredRoute {
        id: "E3_E5_WeighbridgeSpur",
        from: "E3",
        to: "E5",
        lane_class: LaneClass::Footpath,
        points: &E3_E5_WEIGHBRIDGE_SPUR,
        unlock_mission: 18,
        bidirectional: true,
        deliberate_vista: false,
        note: "Chalk spur north 150 m from E3 to E5 lime weighbridge outpost.",
    },
    AuthoredRoute {
        id: "F4_E2_SurveyTrail",
        from: "F4",
        to: "E2",
        lane_class: LaneClass::ServiceLane,
        points: &F4_E2_SURVEY_TRAIL,
        unlock_mission: 17,
        bidirectional: true,
        deliberate_vista: false,
        note: "M17 F4-E2 survey trail approaching E2 from the east.",
    },
    AuthoredRoute {
        id: "E4_A1_DryShaftNorth",
        from: "E4",
        to: "A1",
        lane_class: LaneClass::Footpath,
        points: &E4_A1_DRY_SHAFT_NORTH,
        unlock_mission: 18,
        bidirectional: true,
        deliberate_vista: false,
        note: "M18 E4-A1 dry shaft climb north toward Crown Mine A1.",
    },
    AuthoredRoute {
        id: "I2_E1_ReliefBypass",
        from: "I2",
        to: "E1",
        lane_class: LaneClass::ServiceLane,
        points: &I2_E1_RELIEF_BYPASS,
        unlock_mission: 34,
        bidirectional: true,
        deliberate_vista: false,
        note: "M34 I2-E1 relief bypass climbing north from West Road with 3 sequential snags.",
    },
];

/// Overhead cradle rail for District E (separate from ground switchbacks).
pub const E2_E3_CRADLE_ROUTE: AuthoredRoute = AuthoredRoute {
    id: "E2_E3_CradleOverhead",
    from: "E2",
    to: "E3",
    lane_class: LaneClass::OverheadLine,
    points: &E2_E3_CRADLE_OVERHEAD,
    unlock_mission: 18,
    bidirectional: true,
    deliberate_vista: false,
    note: "Overhead rock-cradle rail crossing above the white pit; no ground junction.",
};

/// Vertically separated crossings (overhead cableway / basket / cradle) that do NOT create ground junctions.
pub const CDE_SEPARATED_CROSSINGS: [SeparatedCrossing; 2] = [
    SeparatedCrossing {
        id: "D_Basket_Over_GantryCut",
        upper_route: "D2_D3_BasketOverhead",
        lower_route: "D1_D3_GantryCut",
        approx_east_m: 7375.0,
        approx_north_m: 5035.0,
        clearance_m: 12.0,
        creates_junction: false,
    },
    SeparatedCrossing {
        id: "E_RimBridge_Over_PitGallery",
        upper_route: "E1_E2_SwitchbackNorth",
        lower_route: "E3_E4_SouthWestRim",
        approx_east_m: 1046.1,
        approx_north_m: 3011.8,
        clearance_m: 35.0,
        creates_junction: false,
    },
];

/// Decision-spacing cadence (120–220 m per master plan) along key ground routes.
pub const CDE_DECISION_CADENCE: [RouteDecisionCadence; 9] = [
    RouteDecisionCadence {
        route_id: "C_Promenade_EW",
        total_length_m: 1624.4,
        decision_intervals: 9,
        summary: "East-west promenade bays, flood ticks, luggage tags & dry roof ramps",
    },
    RouteDecisionCadence {
        route_id: "C1_C2_WestTerrace",
        total_length_m: 1004.2,
        decision_intervals: 6,
        summary: "West terrace landings, shopfront bypasses & infirmary stairs",
    },
    RouteDecisionCadence {
        route_id: "C2_C3_HighOuter",
        total_length_m: 1643.9,
        decision_intervals: 9,
        summary: "High outer lakeside benches, pine viewpoints & hotel upper pass",
    },
    RouteDecisionCadence {
        route_id: "C3_C4_EastTerrace",
        total_length_m: 807.1,
        decision_intervals: 5,
        summary: "Kitchen terrace, luggage hoist landing & cable approach",
    },
    RouteDecisionCadence {
        route_id: "D1_D2_CrestArc",
        total_length_m: 898.6,
        decision_intervals: 5,
        summary: "Crest drum layby, pressure flags & counterweight catwalk",
    },
    RouteDecisionCadence {
        route_id: "D2_D3_EastGallery",
        total_length_m: 1361.6,
        decision_intervals: 8,
        summary: "Lit dam gallery bays, valve landings & penstock head",
    },
    RouteDecisionCadence {
        route_id: "D3_D4_DryTrench",
        total_length_m: 1052.3,
        decision_intervals: 6,
        summary: "Overhead pipe bypass, dry trench bends & relay arch",
    },
    RouteDecisionCadence {
        route_id: "E1_E2_SwitchbackNorth",
        total_length_m: 1161.4,
        decision_intervals: 7,
        summary: "Pine stand bends, survey stakes & rim mirror sightline",
    },
    RouteDecisionCadence {
        route_id: "E2_E3_ScreeSwitchback",
        total_length_m: 1024.2,
        decision_intervals: 6,
        summary: "East quarry benches, resting shelves & white pit descent",
    },
];

/// Proposed first encounters for Districts C, D, and E (exact point budgets from district plans).
pub const CDE_ENCOUNTERS: [EncounterGroupSpec; 12] = [
    // District C
    EncounterGroupSpec {
        site: "C1",
        beat: "M23B",
        counts: &[("INF05", 2), ("INF01", 1)],
        total_points: 5,
        cue: "trout",
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "C2",
        beat: "M24A",
        counts: &[("INF01", 4)],
        total_points: 4,
        cue: "trolley",
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "C3",
        beat: "M36B",
        counts: &[("INF05", 1), ("INF06", 1), ("INF01", 2)],
        total_points: 6,
        cue: "pool",
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "C4",
        beat: "M37B",
        counts: &[("INF06", 1), ("INF02", 1), ("INF01", 2)],
        total_points: 6,
        cue: "weight",
        is_side_story: false,
    },
    // District D
    EncounterGroupSpec {
        site: "D1",
        beat: "M25A",
        counts: &[("INF01", 4)],
        total_points: 4,
        cue: "flag",
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "D2",
        beat: "M25C",
        counts: &[("INF06", 2), ("INF01", 1)],
        total_points: 5,
        cue: "valve",
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "D3",
        beat: "M26B",
        counts: &[("INF06", 1), ("INF01", 3)],
        total_points: 5,
        cue: "basket",
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "D4",
        beat: "M39B",
        counts: &[("INF01", 10), ("INF02", 2)],
        total_points: 14,
        cue: "relay",
        is_side_story: false,
    },
    // District E
    EncounterGroupSpec {
        site: "E1",
        beat: "M17A",
        counts: &[("INF01", 3)],
        total_points: 3,
        cue: "dog",
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "E2",
        beat: "M17C",
        counts: &[("INF07", 4)],
        total_points: 4,
        cue: "stake",
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "E3",
        beat: "M18B",
        counts: &[("INF02", 1), ("INF07", 2), ("INF01", 2)],
        total_points: 6,
        cue: "chain",
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "E4",
        beat: "M18C",
        counts: &[("INF06", 1), ("INF01", 2), ("INF07", 1)],
        total_points: 5,
        cue: "pump",
        is_side_story: false,
    },
];

/// All 24 searchable pullout vehicles + 2 named service pickups across Districts C, D, and E.
/// Every asset uses a verified binary `.glb` pulled on disk (including real `ART10` hatchback!).
pub const CDE_VEHICLES: [VehiclePulloutSpec; 26] = [
    // District C (8 searchable pullouts; C2 ambulance counts once)
    VehiclePulloutSpec {
        id: "VEH_C1_DeliveryVan",
        district: DistrictId::C,
        anchor: "C1",
        east_m: 4334.0,
        north_m: 4524.0,
        rot_rad: 0.25,
        glb_rel_path: "blender/exports/p6_art20_delivery_van.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_C2_CarA",
        district: DistrictId::C,
        anchor: "C2",
        east_m: 4614.0,
        north_m: 5276.0,
        rot_rad: 1.1,
        glb_rel_path: "blender/exports/p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_C3_CarB",
        district: DistrictId::C,
        anchor: "C3",
        east_m: 5272.0,
        north_m: 5048.0,
        rot_rad: -0.6,
        glb_rel_path: "blender/exports/p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_C4_Taxi",
        district: DistrictId::C,
        anchor: "C4",
        east_m: 5768.0,
        north_m: 5624.0,
        rot_rad: 0.4,
        glb_rel_path: "blender/exports/p6_art20_taxi.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_C1_Flatbed",
        district: DistrictId::C,
        anchor: "C1",
        east_m: 4286.0,
        north_m: 4522.0,
        rot_rad: -0.2,
        glb_rel_path: "blender/exports/p6_art20_flatbed_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_C2_Salvage",
        district: DistrictId::C,
        anchor: "C2",
        east_m: 4668.0,
        north_m: 5318.0,
        rot_rad: 2.1,
        glb_rel_path: "blender/exports/p6_art20_salvage_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_C3_Jeep",
        district: DistrictId::C,
        anchor: "C3",
        east_m: 5328.0,
        north_m: 4994.0,
        rot_rad: 1.4,
        glb_rel_path: "blender/exports/p6_art20_maintenance_jeep.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_C2_Ambulance",
        district: DistrictId::C,
        anchor: "C2",
        east_m: 4662.0,
        north_m: 5284.0,
        rot_rad: 1.2,
        glb_rel_path: "blender/exports/p6_art20_ambulance.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    // District D (8 searchable pullouts)
    VehiclePulloutSpec {
        id: "VEH_D1_DeliveryVan",
        district: DistrictId::D,
        anchor: "D1",
        east_m: 6306.0,
        north_m: 5342.0,
        rot_rad: 0.3,
        glb_rel_path: "blender/exports/p6_art20_delivery_van.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_D2_CarA",
        district: DistrictId::D,
        anchor: "D2",
        east_m: 7112.0,
        north_m: 5672.0,
        rot_rad: -0.5,
        glb_rel_path: "blender/exports/p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_D3_CarB",
        district: DistrictId::D,
        anchor: "D3",
        east_m: 7638.0,
        north_m: 4402.0,
        rot_rad: 1.2,
        glb_rel_path: "blender/exports/p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_D4_Taxi",
        district: DistrictId::D,
        anchor: "D4",
        east_m: 6648.0,
        north_m: 4674.0,
        rot_rad: 0.8,
        glb_rel_path: "blender/exports/p6_art20_taxi.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_D1_Ambulance",
        district: DistrictId::D,
        anchor: "D1",
        east_m: 6302.0,
        north_m: 5292.0,
        rot_rad: -0.8,
        glb_rel_path: "blender/exports/p6_art20_ambulance.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_D2_Flatbed",
        district: DistrictId::D,
        anchor: "D2",
        east_m: 7168.0,
        north_m: 5678.0,
        rot_rad: 0.2,
        glb_rel_path: "blender/exports/p6_art20_flatbed_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_D3_Salvage",
        district: DistrictId::D,
        anchor: "D3",
        east_m: 7640.0,
        north_m: 4444.0,
        rot_rad: -1.1,
        glb_rel_path: "blender/exports/p6_art20_salvage_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_D4_Jeep",
        district: DistrictId::D,
        anchor: "D4",
        east_m: 6592.0,
        north_m: 4626.0,
        rot_rad: 2.4,
        glb_rel_path: "blender/exports/p6_art20_maintenance_jeep.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    // District E (8 searchable pullouts + 2 drivable service pickups at E1 & E2)
    VehiclePulloutSpec {
        id: "VEH_E1_DeliveryVan",
        district: DistrictId::E,
        anchor: "E1",
        east_m: 642.0,
        north_m: 2436.0,
        rot_rad: 0.2,
        glb_rel_path: "blender/exports/p6_art20_delivery_van.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_E2_CarA",
        district: DistrictId::E,
        anchor: "E2",
        east_m: 1438.0,
        north_m: 3118.0,
        rot_rad: -0.7,
        glb_rel_path: "blender/exports/p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_E3_CarB",
        district: DistrictId::E,
        anchor: "E3",
        east_m: 1696.0,
        north_m: 2394.0,
        rot_rad: 1.5,
        glb_rel_path: "blender/exports/p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_E4_Taxi",
        district: DistrictId::E,
        anchor: "E4",
        east_m: 482.0,
        north_m: 3656.0,
        rot_rad: 0.6,
        glb_rel_path: "blender/exports/p6_art20_taxi.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_E1_Ambulance",
        district: DistrictId::E,
        anchor: "E1",
        east_m: 644.0,
        north_m: 2494.0,
        rot_rad: -0.4,
        glb_rel_path: "blender/exports/p6_art20_ambulance.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_E2_Flatbed",
        district: DistrictId::E,
        anchor: "E2",
        east_m: 1436.0,
        north_m: 3172.0,
        rot_rad: 0.1,
        glb_rel_path: "blender/exports/p6_art20_flatbed_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_E3_Salvage",
        district: DistrictId::E,
        anchor: "E3",
        east_m: 1644.0,
        north_m: 2394.0,
        rot_rad: 2.2,
        glb_rel_path: "blender/exports/p6_art20_salvage_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_E4_Jeep",
        district: DistrictId::E,
        anchor: "E4",
        east_m: 538.0,
        north_m: 3704.0,
        rot_rad: -1.3,
        glb_rel_path: "blender/exports/p6_art20_maintenance_jeep.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_E1_ServicePickup",
        district: DistrictId::E,
        anchor: "E1",
        east_m: 690.0,
        north_m: 2476.0,
        rot_rad: 0.6,
        glb_rel_path: "blender/exports/p6_art20_service_pickup.glb",
        drivable: true,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_E2_ServicePickup",
        district: DistrictId::E,
        anchor: "E2",
        east_m: 1392.0,
        north_m: 3152.0,
        rot_rad: -0.8,
        glb_rel_path: "blender/exports/p6_art20_service_pickup.glb",
        drivable: true,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
];

/// Equipment placements for Districts C, D, and E.
pub const CDE_EQUIPMENT: [EquipmentPlacement; 8] = [
    EquipmentPlacement {
        code: "IC32",
        item: "descent kit",
        site: "C4",
        access: "M24",
        readiness: AssetReadiness::NotCreated,
    },
    EquipmentPlacement {
        code: "IC56",
        item: "antiseptic",
        site: "C2",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC59",
        item: "trauma pad",
        site: "C2",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC36",
        item: "brace",
        site: "D3",
        access: "local search",
        readiness: AssetReadiness::NotCreated,
    },
    EquipmentPlacement {
        code: "IC15",
        item: "rescue bow",
        site: "E1",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC31",
        item: "survey lens",
        site: "E2",
        access: "M17",
        readiness: AssetReadiness::NotCreated,
    },
    EquipmentPlacement {
        code: "IC51",
        item: "climber gloves",
        site: "E2",
        access: "local search",
        readiness: AssetReadiness::NotCreated,
    },
    EquipmentPlacement {
        code: "IC53",
        item: "chalk pouch",
        site: "E5",
        access: "local search",
        readiness: AssetReadiness::NotCreated,
    },
];

/// Serializable home export consumed by `build_districts_cde_map.py`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HomeExport {
    pub id: String,
    pub district: String,
    pub near: String,
    pub east_m: f64,
    pub north_m: f64,
    pub in_lake_exclusion: bool,
    pub raised_or_flooded_foundation: bool,
    pub asset_status: AssetReadiness,
}

/// Serializable layout bundle consumed directly by `blender/scripts/phase11_map/build_districts_cde_map.py`
/// so Rust and Blender share one exact source of truth.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CdeLayoutExport {
    pub anchors: Vec<AnchorExport>,
    pub homes: Vec<HomeExport>,
    pub routes: Vec<RouteExport>,
    pub vehicles: Vec<VehicleExport>,
    pub encounters: Vec<EncounterExport>,
    pub arrival_hut_pos: (f64, f64, f64),
    pub c1_trout_pos: (f64, f64),
    pub e1_dog_pos: (f64, f64),
    pub lake_center_m: (f64, f64),
    pub lake_radii_m: (f64, f64),
    pub lake_surface_m: f64,
    pub pool_full_m: f64,
    pub pool_drained_m: f64,
    pub pa_chains: Vec<(String, String)>,
}

/// Builds the canonical serializable layout bundle for Blender / tooling consumption.
pub fn export_cde_layout() -> CdeLayoutExport {
    let mut routes: Vec<RouteExport> = CDE_ROUTES
        .iter()
        .map(|r| RouteExport {
            id: r.id.to_owned(),
            from: r.from.to_owned(),
            to: r.to.to_owned(),
            kind: r.lane_class.kind_tag().to_owned(),
            width_m: r.lane_class.total_width_m(),
            points: r.points.to_vec(),
        })
        .collect();
    routes.push(RouteExport {
        id: E2_E3_CRADLE_ROUTE.id.to_owned(),
        from: E2_E3_CRADLE_ROUTE.from.to_owned(),
        to: E2_E3_CRADLE_ROUTE.to.to_owned(),
        kind: E2_E3_CRADLE_ROUTE.lane_class.kind_tag().to_owned(),
        width_m: E2_E3_CRADLE_ROUTE.lane_class.total_width_m(),
        points: E2_E3_CRADLE_ROUTE.points.to_vec(),
    });
    CdeLayoutExport {
        anchors: CDE_PLACEMENTS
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
        homes: CDE_HOMES
            .iter()
            .map(|h| HomeExport {
                id: h.id.to_owned(),
                district: h.district.code().to_owned(),
                near: h.near.to_owned(),
                east_m: h.east_m,
                north_m: h.north_m,
                in_lake_exclusion: h.in_lake_exclusion,
                raised_or_flooded_foundation: h.raised_or_flooded_foundation,
                asset_status: h.asset_status,
            })
            .collect(),
        routes,
        vehicles: CDE_VEHICLES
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
        encounters: CDE_ENCOUNTERS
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
        arrival_hut_pos: D_ARRIVAL_HUT_POS,
        c1_trout_pos: C1_TROUT_POS,
        e1_dog_pos: E1_RESCUE_DOG_POS,
        lake_center_m: LAKE_VELA_CENTER_M,
        lake_radii_m: LAKE_VELA_RADII_M,
        lake_surface_m: LAKE_VELA_SURFACE_M,
        pool_full_m: C3_POOL_FULL_M,
        pool_drained_m: C3_POOL_DRAINED_M,
        pa_chains: CDE_PA_CHAINS
            .iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect(),
    }
}
