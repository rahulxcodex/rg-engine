//! Authored map layout, route geometry, grade-separated crossings (K4 diagonal passenger bridge
//! over tracks & underpass, J4 attic plank over cart lane, L4-H1 raised road bridge over reed
//! channel), `Home-check.csv` reconciliations (19 disagreements), encounter/sound budgets,
//! B01/B07/B02/B10 boss state machines, story flags (POWER/VOICE/STEWARD/CREW/CHAIR),
//! and asset-readiness records for **District I (West Road)**, **District J (Ration Row)**,
//! **District K (Rail End)**, and **District L (Reed Port)** from the Second Bell Karst Valley
//! master map plan.
//!
//! Zero placeholder policy: every landmark, outpost, home, vehicle, prop, and equipment entry
//! references a verified real binary `.glb` asset on disk (pre-existing Phase 3/4/7/8, LFS,
//! `second_bell_phase1`, or authored in Phase 15 `blender/exports/phase15_ijkl_assets/`).

use super::districts_ab::{
    AnchorExport, AnchorPlacement, AssetReadiness, AuthoredRoute, EncounterExport,
    EncounterGroupSpec, EquipmentPlacement, LaneClass, RouteDecisionCadence, RouteExport,
    RoutePoint, SeparatedCrossing, VehicleExport, VehiclePulloutSpec,
};
use super::districts_fgh::CrossingExport;
use super::{AnchorId, DistrictId};
use serde::{Deserialize, Serialize};

/// Canonical District I spawn coordinate and opening hatchback sight-line coordinate (meters).
pub const I1_SPAWN_POS: (f64, f64) = (944.0, 964.0);
pub const I1_ATLAS_CAR_POS: (f64, f64) = (940.5, 979.0);
pub const I1_PHASE11_CAR_POS: (f64, f64) = (941.0, 945.0);
pub const I1_DOOR_LOCAL_Z_M: [f64; 2] = [36.0, 46.0];
pub const I2_PAD_CENTER_POS: (f64, f64) = (1000.0, 1000.0);

/// Wildlife coordinates from the District K and L plans.
pub const K2_CROW_POS: (f64, f64) = (4898.0, 1168.0);
pub const L4_EEL_POS: (f64, f64) = (7722.0, 1266.0);

/// Named PA control-to-first-horn chains for Districts I, J, K, and L.
pub const IJKL_PA_CHAINS: [(&str, &str); 4] =
    [("I1", "I2"), ("J1", "J2"), ("K2", "K3"), ("L2", "L3")];

/// Refuge anchor per district.
pub const IJKL_REFUGES: [&str; 4] = ["I1", "J1", "K2", "L2"];

/// Coach seating capacity (6 bays × 8 seats = 48 seats; never exceeded by brake car or stranded coach).
pub const K2_COACH_SEATS: u8 = 48;
pub const K2_COACH_BAYS: u8 = 6;
pub const K2_SEATS_PER_BAY: u8 = 8;

/// Boss B01 (The Conductor · M08 · K4) constants.
pub const B01_LANTERN_TELEGRAPH_S: f64 = 1.6;
pub const B01_HARNESS_DAMAGE: u16 = 240;
pub const B01_YARD_WIDTH_M: f64 = 60.0;
pub const B01_YARD_DEPTH_M: f64 = 34.0;

/// Boss B07 (The Coupled · M32 · K1) constants.
pub const B07_CABLE_TELEGRAPH_S: f64 = 1.2;
pub const B07_SHACKLE_DAMAGE_EACH: u16 = 140;

/// Boss B02 (Net Mother · M12 · L2) constants.
pub const B02_SWEEP_TELEGRAPH_S: f64 = 1.3;
pub const B02_FLOAT_KNOT_COUNT: u8 = 2;
pub const B02_FLOAT_KNOT_DAMAGE: u16 = 90;
pub const B02_MISSED_GRAPPLE_HP_COST: u16 = 15;
pub const B02_PONTOON_COUNT: u8 = 3;

/// Boss B10 (The Wax Keeper · S08 · L3) constants.
pub const B10_SLEEVE_TELEGRAPH_S: f64 = 1.4;
pub const B10_STAMP_BOARD_DAMAGE: u16 = 160;

/// Minimum vertical clearance for overhead crossings above ground lanes (meters).
pub const IJKL_MIN_OVERHEAD_CLEARANCE_M: f64 = 5.5;

/// M04 POWER choice (Clinic lights vs Market refrigeration).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PowerChoice {
    Clinic,
    Market,
}

impl PowerChoice {
    pub const fn grants_m33_lit_shutter_path(self) -> bool {
        matches!(self, Self::Clinic)
    }

    pub const fn grants_m31_ration_cache(self) -> bool {
        matches!(self, Self::Market)
    }
}

/// M30 CHAIR choice affecting K2 platform checks & M39 interruptions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChairChoice {
    KeepSaye,
    Council,
}

/// State machine contract for Boss B01 (The Conductor · K4 · M08).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct B01ConductorState {
    pub phase: u8,
    pub shoulder_plate_dislodged: bool,
    pub carriage_door_open: bool,
    pub opposite_lever_pulled: bool,
    pub cage_shut: bool,
    pub harness_damage: u16,
    pub under_platform_crawl_safe: bool,
}

impl Default for B01ConductorState {
    fn default() -> Self {
        Self {
            phase: 1,
            shoulder_plate_dislodged: false,
            carriage_door_open: false,
            opposite_lever_pulled: false,
            cage_shut: false,
            harness_damage: 0,
            under_platform_crawl_safe: true,
        }
    }
}

impl B01ConductorState {
    pub fn is_resolved(&self) -> bool {
        self.shoulder_plate_dislodged
            && (self.cage_shut || self.harness_damage >= B01_HARNESS_DAMAGE)
    }
}

/// State machine contract for Boss B07 (The Coupled · K1 · M32).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct B07CoupledState {
    pub phase: u8,
    pub cable_caught_in_hook: bool,
    pub shackle_a_damage: u16,
    pub shackle_b_damage: u16,
    pub powered_brake_extra_runners: bool,
    pub s05_brake_fitted_to_train: bool,
}

impl Default for B07CoupledState {
    fn default() -> Self {
        Self {
            phase: 1,
            cable_caught_in_hook: false,
            shackle_a_damage: 0,
            shackle_b_damage: 0,
            powered_brake_extra_runners: false,
            s05_brake_fitted_to_train: false,
        }
    }
}

impl B07CoupledState {
    pub fn is_resolved(&self) -> bool {
        self.cable_caught_in_hook
            || (self.shackle_a_damage >= B07_SHACKLE_DAMAGE_EACH
                && self.shackle_b_damage >= B07_SHACKLE_DAMAGE_EACH)
    }
}

/// State machine contract for Boss B02 (Net Mother · L2 · M12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct B02NetMotherState {
    pub phase: u8,
    pub mooring_handles_pulled: u8,
    pub net_cut_loose: bool,
    pub float_knot_damage: [u16; 2],
    pub lifering_visible_from_water: bool,
    pub corner_ladders_accessible: u8,
}

impl Default for B02NetMotherState {
    fn default() -> Self {
        Self {
            phase: 1,
            mooring_handles_pulled: 0,
            net_cut_loose: false,
            float_knot_damage: [0, 0],
            lifering_visible_from_water: true,
            corner_ladders_accessible: 4,
        }
    }
}

impl B02NetMotherState {
    pub fn is_resolved(&self) -> bool {
        self.mooring_handles_pulled >= 2
            && (self.net_cut_loose
                || (self.float_knot_damage[0] >= B02_FLOAT_KNOT_DAMAGE
                    && self.float_knot_damage[1] >= B02_FLOAT_KNOT_DAMAGE))
    }
}

/// State machine contract for Boss B10 (The Wax Keeper · L3 · S08).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct B10WaxKeeperState {
    pub phase: u8,
    pub blank_docket_slipped: bool,
    pub trolley_under_mast: bool,
    pub locked_in_office: bool,
    pub stamp_board_damage: u16,
    pub witness_seal_recovered: bool,
}

impl Default for B10WaxKeeperState {
    fn default() -> Self {
        Self {
            phase: 1,
            blank_docket_slipped: false,
            trolley_under_mast: false,
            locked_in_office: false,
            stamp_board_damage: 0,
            witness_seal_recovered: false,
        }
    }
}

impl B10WaxKeeperState {
    pub fn is_resolved(&self) -> bool {
        self.blank_docket_slipped
            && self.trolley_under_mast
            && (self.locked_in_office || self.stamp_board_damage >= B10_STAMP_BOARD_DAMAGE)
    }
}

/// Connected tide state controlling all four Reed Port moorings (L1..L4) simultaneously.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReedPortTideState {
    /// Tide height relative to L2 datum (0.0 m = high/normal, -1.8 m = low mud exposure in M11/M12).
    pub level_m: f64,
    pub high_catwalk_restored: bool,
    pub l4_bridge_raised: bool,
    pub s08_deferred: bool,
}

impl ReedPortTideState {
    /// M12 invariant: the L4–H1 road bridge opens at M12 even when S08 is deferred.
    pub const fn can_open_l4_h1_bridge(&self, mission: u8) -> bool {
        mission >= 12
    }

    pub fn low_lock_walkable(&self) -> bool {
        self.level_m <= -1.2
    }
}

/// Residential home placement for Districts I, J, K, and L with `Home-check.csv` reconciliations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IjklHomeSpec {
    pub id: &'static str,
    pub district: DistrictId,
    pub near: &'static str,
    pub resident: &'static str,
    pub east_m: f64,
    pub north_m: f64,
    pub kit: &'static str,
    pub condition: &'static str,
    /// Records the Phase 11 anchor discrepancy listed in `Home-check.csv` when present.
    pub phase11_anchor_mismatch: Option<&'static str>,
    pub clue_prop: &'static str,
    pub glb_rel_path: &'static str,
    pub asset_status: AssetReadiness,
}

/// All 24 residential addresses across Districts I, J, K, and L (exact atlas coordinates).
pub const IJKL_HOMES: [IjklHomeSpec; 24] = [
    // District I · West Road (Two-up cottage)
    IjklHomeSpec {
        id: "I01",
        district: DistrictId::I,
        near: "I4",
        resident: "Deni's line cottage",
        east_m: 1626.0,
        north_m: 1336.0,
        kit: "Two-up cottage",
        condition: "Authored",
        phase11_anchor_mismatch: Some("I1"),
        clue_prop: "Flour sill, wet boots, trip line tied to chair, kitchen bell, meter & sewing room",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_I01_Deni_Line_Cottage.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "I02",
        district: DistrictId::I,
        near: "I3",
        resident: "Clinic driver",
        east_m: 620.0,
        north_m: 1530.0,
        kit: "Two-up cottage",
        condition: "Adapted",
        phase11_anchor_mismatch: Some("I2"),
        clue_prop: "Visor photo matching wash-day calendar & car coat for S02",
        glb_rel_path: "phase07_buildings/ART14_I02_Clinic_Driver_Home.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "I03",
        district: DistrictId::I,
        near: "I2",
        resident: "Airfield cleaner",
        east_m: 1000.0,
        north_m: 890.0,
        kit: "Two-up cottage",
        condition: "Adapted",
        phase11_anchor_mismatch: Some("I3"),
        clue_prop: "Kitchen drawer of bent windsock clips & red smoke rag",
        glb_rel_path: "phase07_buildings/ART15_I03_Airfield_Cleaner_Home.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "I04",
        district: DistrictId::I,
        near: "I1",
        resident: "Night nurse",
        east_m: 779.0,
        north_m: 959.0,
        kit: "Two-up cottage",
        condition: "Adapted",
        phase11_anchor_mismatch: Some("I4"),
        clue_prop: "Freezer with sealed medical jars beside melting peas & cold pack",
        glb_rel_path: "phase07_buildings/ART16_I04_Night_Nurse_Home.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "I05",
        district: DistrictId::I,
        near: "I3",
        resident: "Plasterer",
        east_m: 480.0,
        north_m: 1660.0,
        kit: "Two-up cottage",
        condition: "Damaged",
        phase11_anchor_mismatch: Some("I1"),
        clue_prop: "Drainpipe through back wall & drip bucket revealing hidden walker",
        glb_rel_path: "phase07_buildings/ART17_I05_Plasterer_Home.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "I06",
        district: DistrictId::I,
        near: "I4",
        resident: "Retired bus driver",
        east_m: 1803.0,
        north_m: 1287.0,
        kit: "Two-up cottage",
        condition: "Damaged",
        phase11_anchor_mismatch: Some("I2"),
        clue_prop: "Route boards blocking broken front room hiding safe crossing",
        glb_rel_path: "phase07_buildings/ART18_I06_Bus_Driver_Home.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    // District J · Ration Row (Two-up cottage)
    IjklHomeSpec {
        id: "J01",
        district: DistrictId::J,
        near: "J1",
        resident: "Baker's upstairs flat",
        east_m: 2296.0,
        north_m: 1126.0,
        kit: "Two-up cottage",
        condition: "Authored",
        phase11_anchor_mismatch: None,
        clue_prop: "Tiny bread oven feeding adjoining kitchen hatch & baker's ledger clue",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_J01_Baker_Flat.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "J02",
        district: DistrictId::J,
        near: "J3",
        resident: "Freezer mechanic",
        east_m: 3370.0,
        north_m: 1560.0,
        kit: "Two-up cottage",
        condition: "Adapted",
        phase11_anchor_mismatch: Some("J2"),
        clue_prop: "Desk fan chilling bottled drinks covering quiet movement",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_J02_Freezer_Mechanic.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "J03",
        district: DistrictId::J,
        near: "J2",
        resident: "Bottle collector",
        east_m: 2880.0,
        north_m: 330.0,
        kit: "Two-up cottage",
        condition: "Adapted",
        phase11_anchor_mismatch: Some("J3"),
        clue_prop: "Color-sorted glass wall racks with removable intact bottle",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_J03_Bottle_Collector.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "J04",
        district: DistrictId::J,
        near: "J4",
        resident: "Electrician",
        east_m: 3520.0,
        north_m: 880.0,
        kit: "Two-up cottage",
        condition: "Adapted",
        phase11_anchor_mismatch: None,
        clue_prop: "Toy village model wired to preview M04 street circuit choice",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_J04_Electrician_Village.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "J05",
        district: DistrictId::J,
        near: "J1",
        resident: "Market singer",
        east_m: 2360.0,
        north_m: 1320.0,
        kit: "Two-up cottage",
        condition: "Damaged",
        phase11_anchor_mismatch: None,
        clue_prop: "Loose awning cloth fallen through upstairs shop & tightening cord",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_J05_Market_Singer.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "J06",
        district: DistrictId::J,
        near: "J4",
        resident: "Produce sellers",
        east_m: 3813.0,
        north_m: 767.0,
        kit: "Two-up cottage",
        condition: "Damaged",
        phase11_anchor_mismatch: Some("J2"),
        clue_prop: "Orange crates packed in cracked window hiding evacuation arrow",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_J06_Produce_Sellers.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    // District K · Rail End (Rail lodging)
    IjklHomeSpec {
        id: "K01",
        district: DistrictId::K,
        near: "K2",
        resident: "Brake crew",
        east_m: 4826.0,
        north_m: 1126.0,
        kit: "Rail lodging",
        condition: "Authored",
        phase11_anchor_mismatch: Some("K1"),
        clue_prop: "Service uniform with two left gloves sewn to belt & thumb patch",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_K01_Brake_Crew.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "K02",
        district: DistrictId::K,
        near: "K1",
        resident: "Ticket inspector",
        east_m: 4440.0,
        north_m: 680.0,
        kit: "Rail lodging",
        condition: "Adapted",
        phase11_anchor_mismatch: Some("K2"),
        clue_prop: "Paper chain across bunk beds encoding coach numbering system",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_K02_Ticket_Inspector.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "K03",
        district: DistrictId::K,
        near: "K4",
        resident: "Flag stitcher",
        east_m: 5630.0,
        north_m: 830.0,
        kit: "Rail lodging",
        condition: "Adapted",
        phase11_anchor_mismatch: Some("K3"),
        clue_prop: "Railway map behind sewing table & sliding lamp revealing crawl path",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_K03_Flag_Stitcher.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "K04",
        district: DistrictId::K,
        near: "K3",
        resident: "Porter's family",
        east_m: 5040.0,
        north_m: 1660.0,
        kit: "Rail lodging",
        condition: "Adapted",
        phase11_anchor_mismatch: Some("K4"),
        clue_prop: "Luggage scales replacing bath mat for pack load preview",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_K04_Porter_Family.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "K05",
        district: DistrictId::K,
        near: "K2",
        resident: "Wagon cleaner",
        east_m: 4890.0,
        north_m: 1320.0,
        kit: "Rail lodging",
        condition: "Damaged",
        phase11_anchor_mismatch: Some("K1"),
        clue_prop: "Collapsing coal rack leaning on rear gate with shoveled opening",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_K05_Wagon_Cleaner.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "K06",
        district: DistrictId::K,
        near: "K1",
        resident: "Telegraph clerk",
        east_m: 4413.0,
        north_m: 567.0,
        kit: "Rail lodging",
        condition: "Damaged",
        phase11_anchor_mismatch: Some("K2"),
        clue_prop: "Clicking dead receiver beside damaged window jammed with folded note",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_K06_Telegraph_Clerk.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    // District L · Reed Port (Flood house)
    IjklHomeSpec {
        id: "L01",
        district: DistrictId::L,
        near: "L2",
        resident: "Dock witness",
        east_m: 6786.0,
        north_m: 1436.0,
        kit: "Flood house",
        condition: "Authored",
        phase11_anchor_mismatch: Some("L1"),
        clue_prop: "Wax-stitched jacket sleeve above tide line & drying witness card",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_L01_Dock_Witness.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "L02",
        district: DistrictId::L,
        near: "L1",
        resident: "Net mender",
        east_m: 6360.0,
        north_m: 950.0,
        kit: "Flood house",
        condition: "Adapted",
        phase11_anchor_mismatch: Some("L2"),
        clue_prop: "Hairbrush knot spacer & net snag exit onto dock",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_L02_Net_Mender.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "L03",
        district: DistrictId::L,
        near: "L3",
        resident: "Ship cook",
        east_m: 7390.0,
        north_m: 450.0,
        kit: "Flood house",
        condition: "Adapted",
        phase11_anchor_mismatch: None,
        clue_prop: "Water-level spoons along kitchen skirting above wader underpass",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_L03_Ship_Cook.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "L04",
        district: DistrictId::L,
        near: "L4",
        resident: "Lock assistant",
        east_m: 7530.0,
        north_m: 1280.0,
        kit: "Flood house",
        condition: "Adapted",
        phase11_anchor_mismatch: None,
        clue_prop: "Spinning wooden fish mobile with painted yellow tooth clue",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_L04_Lock_Assistant.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "L05",
        district: DistrictId::L,
        near: "L2",
        resident: "Flood evacuees",
        east_m: 6850.0,
        north_m: 1630.0,
        kit: "Flood house",
        condition: "Damaged",
        phase11_anchor_mismatch: Some("L1"),
        clue_prop: "Bathtub lashed as cargo boat carrying crate of blankets to steps",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_L05_Flood_Evacuees.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    IjklHomeSpec {
        id: "L06",
        district: DistrictId::L,
        near: "L1",
        resident: "Lantern maker",
        east_m: 6333.0,
        north_m: 837.0,
        kit: "Flood house",
        condition: "Damaged",
        phase11_anchor_mismatch: Some("L2"),
        clue_prop: "Dented lamp shades over collapsed pantry window & jetty glare hood",
        glb_rel_path: "phase15_ijkl_assets/homes/HOME_L06_Lantern_Maker.glb",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
];

/// All 20 canonical landmark & outpost placements for Districts I, J, K, and L.
pub const IJKL_PLACEMENTS: [AnchorPlacement; 20] = [
    // District I · West Road (Refuge I1, target 3.75 km², +18 m)
    AnchorPlacement {
        id: AnchorId::new(DistrictId::I, 1),
        name: "West Road clinic",
        east_m: 959.0,
        north_m: 959.0,
        elev_m: 18.0,
        expected_cell: (3, 3),
        target_reach_km2: 3.75,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "ART09_I1_WestRoad_Clinic.glb (phase07) + BLDG_I_Dispatch_Booth_5x4.glb (phase15) + R01 intake tray.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::I, 2),
        name: "Sector 07 pad",
        east_m: 1000.0,
        north_m: 1000.0,
        elev_m: 18.0,
        expected_cell: (4, 4),
        target_reach_km2: 3.75,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "BLDG_I2_Sector_07_pad.glb (phase15): painted H, jersey barriers, field phone, cot & paper helicopter board.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::I, 3),
        name: "Blue laundry",
        east_m: 480.0,
        north_m: 1530.0,
        elev_m: 18.0,
        expected_cell: (1, 6),
        target_reach_km2: 3.75,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "ART12_I3_Blue_Laundry.glb (phase07) + S01/S02/Secret embroidered drum props (phase15).",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::I, 4),
        name: "Line cottages",
        east_m: 1690.0,
        north_m: 1400.0,
        elev_m: 18.0,
        expected_cell: (6, 5),
        target_reach_km2: 3.75,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "ART11_I4_Deni_Cottage.glb (phase07) + HOME_I01_Deni_Line_Cottage.glb (phase15).",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::I, 5),
        name: "Garden pump",
        east_m: 660.0,
        north_m: 1530.0,
        elev_m: 18.0,
        expected_cell: (2, 6),
        target_reach_km2: 3.75,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "ART13_I5_Garden_Pump.glb (phase07): white sheets, flask tap, drain, rear gap & salvage cabinet.",
    },
    // District J · Ration Row (Refuge J1, target 3.85 km², +15 m)
    AnchorPlacement {
        id: AnchorId::new(DistrictId::J, 1),
        name: "Ration hall",
        east_m: 2360.0,
        north_m: 1190.0,
        elev_m: 15.0,
        expected_cell: (9, 4),
        target_reach_km2: 3.85,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "BLDG_J1_Ration_hall.glb (phase15): dull orange awnings, date wheels, bread drawer, two queue gates.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::J, 2),
        name: "Tin alley",
        east_m: 2880.0,
        north_m: 440.0,
        elev_m: 15.0,
        expected_cell: (11, 1),
        target_reach_km2: 3.85,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "BLDG_J2_Tin_alley.glb (phase15): coal chute, arcade ladder, loose gutter R02, sorted bottle bin.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::J, 3),
        name: "Cold store",
        east_m: 3230.0,
        north_m: 1560.0,
        elev_m: 15.0,
        expected_cell: (12, 6),
        target_reach_km2: 3.85,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "BLDG_J3_Cold_store.glb (phase15): frosted doors, blue pilot light, glass corridor, dual hand releases.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::J, 4),
        name: "Transformer row",
        east_m: 3700.0,
        north_m: 880.0,
        elev_m: 15.0,
        expected_cell: (14, 3),
        target_reach_km2: 3.85,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "BLDG_J4_Transformer_row.glb (phase15): twin feed paddles, ceramic symbols, attic plank over cart lane.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::J, 5),
        name: "Milk stop",
        east_m: 3395.0,
        north_m: 1560.0,
        elev_m: 15.0,
        expected_cell: (13, 6),
        target_reach_km2: 3.85,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "BLDG_J5_Milk_stop.glb (phase15): 2-bay outpost, striped churn, ration cabinet, rear awning & gap.",
    },
    // District K · Rail End (Refuge K2, target 3.70 km², +9 m)
    AnchorPlacement {
        id: AnchorId::new(DistrictId::K, 1),
        name: "Ticket office",
        east_m: 4300.0,
        north_m: 680.0,
        elev_m: 9.0,
        expected_cell: (17, 2),
        target_reach_km2: 3.70,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "BLDG_K1_Ticket_office.glb (phase15): hinged pane, tethered punch, hidden coal chute, B07 wagon approach.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::K, 2),
        name: "Coach shed",
        east_m: 4890.0,
        north_m: 1190.0,
        elev_m: 9.0,
        expected_cell: (19, 4),
        target_reach_km2: 3.70,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "BLDG_K2_Coach_shed.glb (phase15): 6x8=48 seats marked, brake car window, undercarriage crawl.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::K, 3),
        name: "Baggage room",
        east_m: 5220.0,
        north_m: 1660.0,
        elev_m: 9.0,
        expected_cell: (20, 6),
        target_reach_km2: 3.70,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "BLDG_K3_Baggage_room.glb (phase15): curved carousel, copy desk, dotted spur, red suitcase & drawer.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::K, 4),
        name: "Dispatch perch",
        east_m: 5630.0,
        north_m: 940.0,
        elev_m: 9.0,
        expected_cell: (22, 3),
        target_reach_km2: 3.70,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "BLDG_K4_Dispatch_perch.glb (phase15): elevated booth, twin striped stops, opposite signal levers, B01 yard.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::K, 5),
        name: "Signal hut",
        east_m: 4890.0,
        north_m: 1050.0,
        elev_m: 9.0,
        expected_cell: (19, 4),
        target_reach_km2: 3.70,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "BLDG_K5_Signal_hut.glb (phase15): 2-bay outpost, crossed boards, smoke cabinet, bridge edge & rear gap.",
    },
    // District L · Reed Port (Refuge L2, target 3.10 km², 0 m datum)
    AnchorPlacement {
        id: AnchorId::new(DistrictId::L, 1),
        name: "Boathouse",
        east_m: 6220.0,
        north_m: 950.0,
        elev_m: 0.0,
        expected_cell: (24, 3),
        target_reach_km2: 3.10,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "BLDG_L1_Boathouse.glb (phase15): sloped timber rails, knot board, chipped oars, reed walk landing.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::L, 2),
        name: "Ferry market",
        east_m: 6850.0,
        north_m: 1500.0,
        elev_m: 0.0,
        expected_cell: (27, 6),
        target_reach_km2: 3.10,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "BLDG_L2_Ferry_market.glb (phase15): fish stalls, broken 3-pontoon ring, corner ladders, white liferings.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::L, 3),
        name: "Grounded boat",
        east_m: 7390.0,
        north_m: 560.0,
        elev_m: 0.0,
        expected_cell: (29, 2),
        target_reach_km2: 3.10,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "BLDG_L3_Grounded_boat.glb (phase15) + p6_art21_grounded_tug.glb: sandbar berth, skylight, compass drawers.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::L, 4),
        name: "Eel lock",
        east_m: 7710.0,
        north_m: 1280.0,
        elev_m: 0.0,
        expected_cell: (30, 5),
        target_reach_km2: 3.10,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "BLDG_L4_Eel_lock.glb (phase15): yellow-tooth tide dial, pivoting rack, sluice wall & dry locker.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::L, 5),
        name: "Bait shop",
        east_m: 6675.0,
        north_m: 1500.0,
        elev_m: 0.0,
        expected_cell: (26, 6),
        target_reach_km2: 3.10,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "BLDG_L5_Bait_shop.glb (phase15): 2-bay outpost, cork crown, filter cabinet, plank walk & rear gap.",
    },
];

// ===== District I · West Road Routes (zero accidental ground crossings) =====
const I1_I2_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 959.0,
        north_m: 959.0,
        elev_m: 18.0,
    },
    RoutePoint {
        east_m: 978.0,
        north_m: 978.0,
        elev_m: 18.0,
    },
    RoutePoint {
        east_m: 1000.0,
        north_m: 1000.0,
        elev_m: 18.0,
    },
];
const I2_I3_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 1000.0,
        north_m: 1000.0,
        elev_m: 18.0,
    },
    RoutePoint {
        east_m: 840.0,
        north_m: 1180.0,
        elev_m: 18.0,
    },
    RoutePoint {
        east_m: 660.0,
        north_m: 1360.0,
        elev_m: 18.0,
    },
    RoutePoint {
        east_m: 480.0,
        north_m: 1530.0,
        elev_m: 18.0,
    },
];
const I3_I4_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 480.0,
        north_m: 1530.0,
        elev_m: 18.0,
    },
    RoutePoint {
        east_m: 920.0,
        north_m: 1620.0,
        elev_m: 18.0,
    },
    RoutePoint {
        east_m: 1320.0,
        north_m: 1540.0,
        elev_m: 18.0,
    },
    RoutePoint {
        east_m: 1690.0,
        north_m: 1400.0,
        elev_m: 18.0,
    },
];
const I4_I1_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 1690.0,
        north_m: 1400.0,
        elev_m: 18.0,
    },
    RoutePoint {
        east_m: 1480.0,
        north_m: 1160.0,
        elev_m: 18.0,
    },
    RoutePoint {
        east_m: 1220.0,
        north_m: 960.0,
        elev_m: 18.0,
    },
    RoutePoint {
        east_m: 959.0,
        north_m: 959.0,
        elev_m: 18.0,
    },
];
const I1_I3_SHORTCUT_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 959.0,
        north_m: 959.0,
        elev_m: 18.0,
    },
    RoutePoint {
        east_m: 720.0,
        north_m: 1080.0,
        elev_m: 18.0,
    },
    RoutePoint {
        east_m: 560.0,
        north_m: 1290.0,
        elev_m: 18.0,
    },
    RoutePoint {
        east_m: 480.0,
        north_m: 1530.0,
        elev_m: 18.0,
    },
];
const I3_I5_SPUR_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 480.0,
        north_m: 1530.0,
        elev_m: 18.0,
    },
    RoutePoint {
        east_m: 660.0,
        north_m: 1530.0,
        elev_m: 18.0,
    },
];

// ===== District J · Ration Row Routes =====
const J1_J2_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 2360.0,
        north_m: 1190.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 2490.0,
        north_m: 910.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 2680.0,
        north_m: 660.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 2880.0,
        north_m: 440.0,
        elev_m: 15.0,
    },
];
const J2_J3_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 2880.0,
        north_m: 440.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 3120.0,
        north_m: 740.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 3200.0,
        north_m: 1180.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 3230.0,
        north_m: 1560.0,
        elev_m: 15.0,
    },
];
const J3_J4_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 3230.0,
        north_m: 1560.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 3480.0,
        north_m: 1360.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 3620.0,
        north_m: 1120.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 3700.0,
        north_m: 880.0,
        elev_m: 15.0,
    },
];
const J4_J1_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 3700.0,
        north_m: 880.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 3880.0,
        north_m: 1320.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 3640.0,
        north_m: 1790.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 2880.0,
        north_m: 1840.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 2320.0,
        north_m: 1580.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 2360.0,
        north_m: 1190.0,
        elev_m: 15.0,
    },
];
const J1_J3_SHORTCUT_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 2360.0,
        north_m: 1190.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 2660.0,
        north_m: 1410.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 2940.0,
        north_m: 1520.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 3230.0,
        north_m: 1560.0,
        elev_m: 15.0,
    },
];
const J4_ATTIC_OVERHEAD_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 3700.0,
        north_m: 880.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 3630.0,
        north_m: 960.0,
        elev_m: 21.0,
    },
    RoutePoint {
        east_m: 3560.0,
        north_m: 1050.0,
        elev_m: 21.0,
    },
    RoutePoint {
        east_m: 3480.0,
        north_m: 1120.0,
        elev_m: 15.0,
    },
];
const J3_J5_SPUR_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 3230.0,
        north_m: 1560.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 3395.0,
        north_m: 1560.0,
        elev_m: 15.0,
    },
];

// ===== District K · Rail End Routes =====
const K1_K2_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 4300.0,
        north_m: 680.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 4520.0,
        north_m: 860.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 4720.0,
        north_m: 1040.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 4890.0,
        north_m: 1190.0,
        elev_m: 9.0,
    },
];
const K2_K3_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 4890.0,
        north_m: 1190.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 4980.0,
        north_m: 1410.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 5110.0,
        north_m: 1560.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 5220.0,
        north_m: 1660.0,
        elev_m: 9.0,
    },
];
const K3_K4_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 5220.0,
        north_m: 1660.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 5410.0,
        north_m: 1420.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 5560.0,
        north_m: 1180.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 5630.0,
        north_m: 940.0,
        elev_m: 9.0,
    },
];
const K4_K1_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 5630.0,
        north_m: 940.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 5900.0,
        north_m: 1380.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 5360.0,
        north_m: 1890.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 4460.0,
        north_m: 1740.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 4200.0,
        north_m: 1120.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 4300.0,
        north_m: 680.0,
        elev_m: 9.0,
    },
];
const K1_K3_SHORTCUT_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 4300.0,
        north_m: 680.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 4460.0,
        north_m: 1180.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 4780.0,
        north_m: 1580.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 5220.0,
        north_m: 1660.0,
        elev_m: 9.0,
    },
];
const K4_BRIDGE_OVERHEAD_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 5630.0,
        north_m: 940.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 5480.0,
        north_m: 1000.0,
        elev_m: 16.0,
    },
    RoutePoint {
        east_m: 5160.0,
        north_m: 1100.0,
        elev_m: 16.0,
    },
    RoutePoint {
        east_m: 4890.0,
        north_m: 1190.0,
        elev_m: 9.0,
    },
];
const K2_K5_SPUR_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 4890.0,
        north_m: 1190.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 4890.0,
        north_m: 1050.0,
        elev_m: 9.0,
    },
];

// ===== District L · Reed Port Routes =====
const L1_L2_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 6220.0,
        north_m: 950.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 6360.0,
        north_m: 1180.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 6580.0,
        north_m: 1380.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 6850.0,
        north_m: 1500.0,
        elev_m: 0.0,
    },
];
const L2_L3_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 6850.0,
        north_m: 1500.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 7040.0,
        north_m: 1220.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 7220.0,
        north_m: 890.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 7390.0,
        north_m: 560.0,
        elev_m: 0.0,
    },
];
const L3_L4_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 7390.0,
        north_m: 560.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 7590.0,
        north_m: 760.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 7690.0,
        north_m: 1020.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 7710.0,
        north_m: 1280.0,
        elev_m: 0.0,
    },
];
const L4_L1_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 7710.0,
        north_m: 1280.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 7420.0,
        north_m: 1740.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 6680.0,
        north_m: 1820.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 6180.0,
        north_m: 1460.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 6220.0,
        north_m: 950.0,
        elev_m: 0.0,
    },
];
const L1_L3_SHORTCUT_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 6220.0,
        north_m: 950.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 6560.0,
        north_m: 660.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 6980.0,
        north_m: 520.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 7390.0,
        north_m: 560.0,
        elev_m: 0.0,
    },
];
const L2_L5_SPUR_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 6850.0,
        north_m: 1500.0,
        elev_m: 0.0,
    },
    RoutePoint {
        east_m: 6675.0,
        north_m: 1500.0,
        elev_m: 0.0,
    },
];

// ===== Cross-District Links (I4–J1, J2–K1, K2–L1) =====
const I4_J1_LINK_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 1690.0,
        north_m: 1400.0,
        elev_m: 18.0,
    },
    RoutePoint {
        east_m: 1860.0,
        north_m: 1360.0,
        elev_m: 17.2,
    },
    RoutePoint {
        east_m: 2040.0,
        north_m: 1310.0,
        elev_m: 16.5,
    },
    RoutePoint {
        east_m: 2210.0,
        north_m: 1250.0,
        elev_m: 15.8,
    },
    RoutePoint {
        east_m: 2360.0,
        north_m: 1190.0,
        elev_m: 15.0,
    },
];
const J2_K1_LINK_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 2880.0,
        north_m: 440.0,
        elev_m: 15.0,
    },
    RoutePoint {
        east_m: 3280.0,
        north_m: 480.0,
        elev_m: 13.5,
    },
    RoutePoint {
        east_m: 3760.0,
        north_m: 560.0,
        elev_m: 11.4,
    },
    RoutePoint {
        east_m: 4300.0,
        north_m: 680.0,
        elev_m: 9.0,
    },
];
const K2_L1_LINK_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 4890.0,
        north_m: 1190.0,
        elev_m: 9.0,
    },
    RoutePoint {
        east_m: 5210.0,
        north_m: 940.0,
        elev_m: 6.8,
    },
    RoutePoint {
        east_m: 5490.0,
        north_m: 760.0,
        elev_m: 4.8,
    },
    RoutePoint {
        east_m: 5860.0,
        north_m: 790.0,
        elev_m: 2.2,
    },
    RoutePoint {
        east_m: 6220.0,
        north_m: 950.0,
        elev_m: 0.0,
    },
];

/// Primary 27 authored routes across Districts I, J, K, and L.
pub const IJKL_ROUTES: [AuthoredRoute; 27] = [
    // District I
    AuthoredRoute {
        id: "I1_I2",
        from: "I1",
        to: "I2",
        unlock_mission: 1,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "West Road opening lane from clinic doors past parked car to Sector 07 pad",
        points: I1_I2_PTS,
    },
    AuthoredRoute {
        id: "I2_I3",
        from: "I2",
        to: "I3",
        unlock_mission: 1,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "West Road garden lane toward Blue Laundry",
        points: I2_I3_PTS,
    },
    AuthoredRoute {
        id: "I3_I4",
        from: "I3",
        to: "I4",
        unlock_mission: 2,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "Grounded PA cable walk past three blind garden windows",
        points: I3_I4_PTS,
    },
    AuthoredRoute {
        id: "I4_I1",
        from: "I4",
        to: "I1",
        unlock_mission: 2,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "Return road from line cottages behind clinic intake",
        points: I4_I1_PTS,
    },
    AuthoredRoute {
        id: "I1_I3_SHORTCUT",
        from: "I1",
        to: "I3",
        unlock_mission: 4,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "Rear clinic garden shortcut to wash yard",
        points: I1_I3_SHORTCUT_PTS,
    },
    AuthoredRoute {
        id: "I3_I5_SPUR",
        from: "I3",
        to: "I5",
        unlock_mission: 1,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "Garden pump outpost spur",
        points: I3_I5_SPUR_PTS,
    },
    // District J
    AuthoredRoute {
        id: "J1_J2",
        from: "J1",
        to: "J2",
        unlock_mission: 3,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "Sloping awning lane descending to Tin alley",
        points: J1_J2_PTS,
    },
    AuthoredRoute {
        id: "J2_J3",
        from: "J2",
        to: "J3",
        unlock_mission: 3,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "Service alley up to Cold store",
        points: J2_J3_PTS,
    },
    AuthoredRoute {
        id: "J3_J4",
        from: "J3",
        to: "J4",
        unlock_mission: 4,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "Cart lane connecting Cold store and Transformer row",
        points: J3_J4_PTS,
    },
    AuthoredRoute {
        id: "J4_J1",
        from: "J4",
        to: "J1",
        unlock_mission: 4,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "Outer market loop returning to Ration hall",
        points: J4_J1_PTS,
    },
    AuthoredRoute {
        id: "J1_J3_SHORTCUT",
        from: "J1",
        to: "J3",
        unlock_mission: 4,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "Pantry service lane to cold storage",
        points: J1_J3_SHORTCUT_PTS,
    },
    AuthoredRoute {
        id: "J4_ATTIC_OVERHEAD",
        from: "J4",
        to: "J3",
        unlock_mission: 4,
        lane_class: LaneClass::OverheadLine,
        bidirectional: true,
        deliberate_vista: false,
        note: "Removable attic plank crossing above Transformer row cart lane",
        points: J4_ATTIC_OVERHEAD_PTS,
    },
    AuthoredRoute {
        id: "J3_J5_SPUR",
        from: "J3",
        to: "J5",
        unlock_mission: 3,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "Milk stop outpost spur",
        points: J3_J5_SPUR_PTS,
    },
    // District K
    AuthoredRoute {
        id: "K1_K2",
        from: "K1",
        to: "K2",
        unlock_mission: 6,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "Ticket lane alongside parallel yard tracks to Coach shed",
        points: K1_K2_PTS,
    },
    AuthoredRoute {
        id: "K2_K3",
        from: "K2",
        to: "K3",
        unlock_mission: 7,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "Platform apron running north to Baggage room",
        points: K2_K3_PTS,
    },
    AuthoredRoute {
        id: "K3_K4",
        from: "K3",
        to: "K4",
        unlock_mission: 7,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "Switchyard service path to Dispatch perch",
        points: K3_K4_PTS,
    },
    AuthoredRoute {
        id: "K4_K1",
        from: "K4",
        to: "K1",
        unlock_mission: 8,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: true,
        note: "South embankment bypass framing broken-bridge washout vista",
        points: K4_K1_PTS,
    },
    AuthoredRoute {
        id: "K1_K3_SHORTCUT",
        from: "K1",
        to: "K3",
        unlock_mission: 8,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "Ticket chute shortcut to baggage back lane",
        points: K1_K3_SHORTCUT_PTS,
    },
    AuthoredRoute {
        id: "K4_BRIDGE_OVERHEAD",
        from: "K4",
        to: "K2",
        unlock_mission: 8,
        lane_class: LaneClass::OverheadLine,
        bidirectional: true,
        deliberate_vista: true,
        note: "Diagonal passenger bridge spanning parallel Rail End tracks",
        points: K4_BRIDGE_OVERHEAD_PTS,
    },
    AuthoredRoute {
        id: "K2_K5_SPUR",
        from: "K2",
        to: "K5",
        unlock_mission: 6,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "Signal hut outpost spur",
        points: K2_K5_SPUR_PTS,
    },
    // District L
    AuthoredRoute {
        id: "L1_L2",
        from: "L1",
        to: "L2",
        unlock_mission: 9,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "Reed walk & skiff channel between Boathouse and Ferry market",
        points: L1_L2_PTS,
    },
    AuthoredRoute {
        id: "L2_L3",
        from: "L2",
        to: "L3",
        unlock_mission: 10,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "Channel loop & shallow shelf to grounded tug sandbar",
        points: L2_L3_PTS,
    },
    AuthoredRoute {
        id: "L3_L4",
        from: "L3",
        to: "L4",
        unlock_mission: 11,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "Low lock shelf and dry catwalk approach to Eel lock",
        points: L3_L4_PTS,
    },
    AuthoredRoute {
        id: "L4_L1",
        from: "L4",
        to: "L1",
        unlock_mission: 12,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: true,
        note: "North perimeter embankment & raised road bridge approach",
        points: L4_L1_PTS,
    },
    AuthoredRoute {
        id: "L1_L3_SHORTCUT",
        from: "L1",
        to: "L3",
        unlock_mission: 10,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "Direct south reed channel crossing to sandbar",
        points: L1_L3_SHORTCUT_PTS,
    },
    AuthoredRoute {
        id: "L2_L5_SPUR",
        from: "L2",
        to: "L5",
        unlock_mission: 9,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "Bait shop plank walk spur",
        points: L2_L5_SPUR_PTS,
    },
    // Cross-District I4 -> J1
    AuthoredRoute {
        id: "I4_J1_LINK",
        from: "I4",
        to: "J1",
        unlock_mission: 2,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "Clinic fence crossing with district arrow & stretcher garden lane",
        points: I4_J1_LINK_PTS,
    },
];

/// Additional cross-district links (J2–K1, K2–L1).
pub const IJKL_EXTRA_ROUTES: [AuthoredRoute; 2] = [
    AuthoredRoute {
        id: "J2_K1_LINK",
        from: "J2",
        to: "K1",
        unlock_mission: 5,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "Coal passage crossing with ladder above flood line",
        points: J2_K1_LINK_PTS,
    },
    AuthoredRoute {
        id: "K2_L1_LINK",
        from: "K2",
        to: "L1",
        unlock_mission: 8,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "Freight gate siding opening from Rail End to Reed Port",
        points: K2_L1_LINK_PTS,
    },
];

/// Grade-separated crossings (crossings do NOT create ground junctions).
pub const IJKL_SEPARATED_CROSSINGS: [SeparatedCrossing; 2] = [
    SeparatedCrossing {
        id: "X_J4_Attic_Over_Cart_Lane",
        upper_route: "J4_ATTIC_OVERHEAD",
        lower_route: "J3_J4",
        approx_east_m: 3620.0,
        approx_north_m: 1120.0,
        clearance_m: 6.0,
        creates_junction: false,
    },
    SeparatedCrossing {
        id: "X_K4_Passenger_Bridge_Over_Tracks",
        upper_route: "K4_BRIDGE_OVERHEAD",
        lower_route: "K2_K3",
        approx_east_m: 5050.0,
        approx_north_m: 1140.0,
        clearance_m: 7.0,
        creates_junction: false,
    },
];

/// Decision-spacing cadence records along non-vista ground routes (120–220 m bounds).
pub const IJKL_DECISION_CADENCE: [RouteDecisionCadence; 16] = [
    RouteDecisionCadence {
        route_id: "I2_I3",
        total_length_m: 745.0,
        decision_intervals: 4,
        summary: "Park bend, dip drain, wash yard, blue door",
    },
    RouteDecisionCadence {
        route_id: "I3_I4",
        total_length_m: 1245.0,
        decision_intervals: 7,
        summary: "Three blind windows, meter pole, fence, porch",
    },
    RouteDecisionCadence {
        route_id: "I4_I1",
        total_length_m: 895.0,
        decision_intervals: 5,
        summary: "Cottage ditch, mailbox bay, junction, clinic",
    },
    RouteDecisionCadence {
        route_id: "I1_I3_SHORTCUT",
        total_length_m: 775.0,
        decision_intervals: 4,
        summary: "Rear intake, garden gate, hedge gap, laundry",
    },
    RouteDecisionCadence {
        route_id: "J1_J2",
        total_length_m: 915.0,
        decision_intervals: 5,
        summary: "Awning gap, queue gate, alley bend, grate",
    },
    RouteDecisionCadence {
        route_id: "J2_J3",
        total_length_m: 1165.0,
        decision_intervals: 7,
        summary: "Chute ladder, glass bin, service lane, cold bay",
    },
    RouteDecisionCadence {
        route_id: "J3_J4",
        total_length_m: 830.0,
        decision_intervals: 5,
        summary: "Freezer bay, milk turn, cart corner, court",
    },
    RouteDecisionCadence {
        route_id: "J1_J3_SHORTCUT",
        total_length_m: 940.0,
        decision_intervals: 5,
        summary: "Pantry lane, crate stack, side shutter, cold room",
    },
    RouteDecisionCadence {
        route_id: "K1_K2",
        total_length_m: 785.0,
        decision_intervals: 5,
        summary: "Schedule board, coal chute, stencil track, shed",
    },
    RouteDecisionCadence {
        route_id: "K2_K3",
        total_length_m: 550.0,
        decision_intervals: 3,
        summary: "Apron bay, undercarriage pit, baggage door",
    },
    RouteDecisionCadence {
        route_id: "K3_K4",
        total_length_m: 855.0,
        decision_intervals: 5,
        summary: "Spur switch, mail siding, signal mast, perch",
    },
    RouteDecisionCadence {
        route_id: "L1_L2",
        total_length_m: 840.0,
        decision_intervals: 5,
        summary: "Slipway rail, reed bend, mooring ring, market",
    },
    RouteDecisionCadence {
        route_id: "L2_L3",
        total_length_m: 1090.0,
        decision_intervals: 6,
        summary: "Pontoon corner, float gate, channel shelf, bow",
    },
    RouteDecisionCadence {
        route_id: "L3_L4",
        total_length_m: 810.0,
        decision_intervals: 5,
        summary: "Sandbar post, mud shelf, sluice rack, dial",
    },
    RouteDecisionCadence {
        route_id: "I4_J1_LINK",
        total_length_m: 705.0,
        decision_intervals: 4,
        summary: "Clinic fence, stretcher lane, arrow sign, hall",
    },
    RouteDecisionCadence {
        route_id: "K2_L1_LINK",
        total_length_m: 1355.0,
        decision_intervals: 8,
        summary: "Freight gate, embankment, culvert, boathouse",
    },
];

/// Encounter groups across Districts I, J, K, and L (16 main & side-story beats).
pub const IJKL_ENCOUNTERS: [EncounterGroupSpec; 16] = [
    // District I
    EncounterGroupSpec {
        site: "I1",
        beat: "M01A",
        cue: "horn_short",
        total_points: 4,
        counts: &[("INF01", 4)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "I2",
        beat: "M01C",
        cue: "field_phone",
        total_points: 3,
        counts: &[("INF01", 3)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "I3",
        beat: "S01",
        cue: "drum",
        total_points: 3,
        counts: &[("INF01", 3)],
        is_side_story: true,
    },
    EncounterGroupSpec {
        site: "I4",
        beat: "M02C",
        cue: "pa_clear",
        total_points: 4,
        counts: &[("INF01", 4)],
        is_side_story: false,
    },
    // District J
    EncounterGroupSpec {
        site: "J1",
        beat: "M03A",
        cue: "cart",
        total_points: 3,
        counts: &[("INF01", 3)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "J2",
        beat: "M05C",
        cue: "gutter_run",
        total_points: 5,
        counts: &[("INF02", 1), ("INF01", 3)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "J3",
        beat: "M03C",
        cue: "freezer",
        total_points: 3,
        counts: &[("INF02", 1), ("INF01", 1)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "J4",
        beat: "M04C",
        cue: "fuse",
        total_points: 4,
        counts: &[("INF03", 1), ("INF01", 1)],
        is_side_story: false,
    },
    // District K
    EncounterGroupSpec {
        site: "K1",
        beat: "M06A",
        cue: "stamp",
        total_points: 5,
        counts: &[("INF02", 1), ("INF01", 3)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "K2",
        beat: "M06C",
        cue: "brake_hand",
        total_points: 5,
        counts: &[("INF04", 1), ("INF01", 1)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "K3",
        beat: "M07C",
        cue: "seat",
        total_points: 6,
        counts: &[("INF02", 1), ("INF01", 4)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "K4",
        beat: "M08B",
        cue: "points",
        total_points: 2,
        counts: &[("INF01", 2)],
        is_side_story: false,
    },
    // District L
    EncounterGroupSpec {
        site: "L1",
        beat: "M09B",
        cue: "oar",
        total_points: 3,
        counts: &[("INF01", 3)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "L2",
        beat: "M12B",
        cue: "pontoon",
        total_points: 5,
        counts: &[("INF05", 2), ("INF01", 1)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "L3",
        beat: "M10C",
        cue: "deep",
        total_points: 4,
        counts: &[("INF05", 2)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "L4",
        beat: "M11C",
        cue: "sluice",
        total_points: 6,
        counts: &[("INF05", 2), ("INF01", 2)],
        is_side_story: false,
    },
];

/// Named vehicles, rail units, watercraft & roadside pullouts across Districts I, J, K, and L.
pub const IJKL_VEHICLES: [VehiclePulloutSpec; 44] = [
    // District I named + 8 pullouts
    VehiclePulloutSpec {
        id: "VEH_I1_WestRoad_Hatchback",
        district: DistrictId::I,
        anchor: "I1",
        east_m: 940.5,
        north_m: 979.0,
        rot_rad: 0.25,
        glb_rel_path: "p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_I4_Utility_Van",
        district: DistrictId::I,
        anchor: "I4",
        east_m: 1712.0,
        north_m: 1392.0,
        rot_rad: -0.4,
        glb_rel_path: "p6_art20_utility_van.glb",
        drivable: true,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_I1_Delivery_Van",
        district: DistrictId::I,
        anchor: "I1",
        east_m: 985.0,
        north_m: 942.0,
        rot_rad: 0.1,
        glb_rel_path: "p6_art20_delivery_van.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_I2_Car_A",
        district: DistrictId::I,
        anchor: "I2",
        east_m: 1022.0,
        north_m: 982.0,
        rot_rad: -0.3,
        glb_rel_path: "p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_I3_Car_B",
        district: DistrictId::I,
        anchor: "I3",
        east_m: 505.0,
        north_m: 1510.0,
        rot_rad: 0.5,
        glb_rel_path: "p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_I4_Taxi",
        district: DistrictId::I,
        anchor: "I4",
        east_m: 1665.0,
        north_m: 1418.0,
        rot_rad: 1.1,
        glb_rel_path: "p6_art20_taxi.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_I1_Ambulance",
        district: DistrictId::I,
        anchor: "I1",
        east_m: 928.0,
        north_m: 940.0,
        rot_rad: -0.15,
        glb_rel_path: "p6_art20_ambulance.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_I2_Flatbed_Truck",
        district: DistrictId::I,
        anchor: "I2",
        east_m: 978.0,
        north_m: 1025.0,
        rot_rad: 0.8,
        glb_rel_path: "p6_art20_flatbed_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_I3_Salvage_Truck",
        district: DistrictId::I,
        anchor: "I3",
        east_m: 458.0,
        north_m: 1552.0,
        rot_rad: -0.6,
        glb_rel_path: "p6_art20_salvage_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_I4_Maintenance_Jeep",
        district: DistrictId::I,
        anchor: "I4",
        east_m: 1725.0,
        north_m: 1425.0,
        rot_rad: 0.2,
        glb_rel_path: "p6_art20_maintenance_jeep.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    // District J named + 7 additional pullouts (J3 delivery van counted once)
    VehiclePulloutSpec {
        id: "VEH_J3_Delivery_Van",
        district: DistrictId::J,
        anchor: "J3",
        east_m: 3208.0,
        north_m: 1548.0,
        rot_rad: 0.3,
        glb_rel_path: "p6_art20_delivery_van.glb",
        drivable: true,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_J1_Rail_Service_Cart",
        district: DistrictId::J,
        anchor: "J1",
        east_m: 2378.0,
        north_m: 1178.0,
        rot_rad: 0.0,
        glb_rel_path: "p6_art21_rail_service_cart.glb",
        drivable: true,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_J1_Car_A",
        district: DistrictId::J,
        anchor: "J1",
        east_m: 2334.0,
        north_m: 1168.0,
        rot_rad: -0.2,
        glb_rel_path: "p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_J2_Car_B",
        district: DistrictId::J,
        anchor: "J2",
        east_m: 2904.0,
        north_m: 458.0,
        rot_rad: 0.6,
        glb_rel_path: "p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_J3_Taxi",
        district: DistrictId::J,
        anchor: "J3",
        east_m: 3255.0,
        north_m: 1582.0,
        rot_rad: -0.5,
        glb_rel_path: "p6_art20_taxi.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_J4_Ambulance",
        district: DistrictId::J,
        anchor: "J4",
        east_m: 3726.0,
        north_m: 862.0,
        rot_rad: 0.9,
        glb_rel_path: "p6_art20_ambulance.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_J1_Flatbed_Truck",
        district: DistrictId::J,
        anchor: "J1",
        east_m: 2386.0,
        north_m: 1216.0,
        rot_rad: 1.2,
        glb_rel_path: "p6_art20_flatbed_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_J2_Salvage_Truck",
        district: DistrictId::J,
        anchor: "J2",
        east_m: 2856.0,
        north_m: 422.0,
        rot_rad: -0.8,
        glb_rel_path: "p6_art20_salvage_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_J3_Maintenance_Jeep",
        district: DistrictId::J,
        anchor: "J3",
        east_m: 3212.0,
        north_m: 1590.0,
        rot_rad: 0.15,
        glb_rel_path: "p6_art20_maintenance_jeep.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    // District K named + 8 pullouts
    VehiclePulloutSpec {
        id: "VEH_K1_Stripped_Wreck",
        district: DistrictId::K,
        anchor: "K1",
        east_m: 4282.0,
        north_m: 696.0,
        rot_rad: 0.7,
        glb_rel_path: "p6_art20_stripped_wreck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_K2_Rail_Coach",
        district: DistrictId::K,
        anchor: "K2",
        east_m: 4890.0,
        north_m: 1162.0,
        rot_rad: 0.0,
        glb_rel_path: "p6_art21_rail_coach.glb",
        drivable: true,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_K4_Rail_Crossing_Signals",
        district: DistrictId::K,
        anchor: "K4",
        east_m: 5610.0,
        north_m: 926.0,
        rot_rad: 0.0,
        glb_rel_path: "p6_art21_rail_crossing_signals.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_K1_Delivery_Van",
        district: DistrictId::K,
        anchor: "K1",
        east_m: 4326.0,
        north_m: 658.0,
        rot_rad: -0.3,
        glb_rel_path: "p6_art20_delivery_van.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_K2_Car_A",
        district: DistrictId::K,
        anchor: "K2",
        east_m: 4920.0,
        north_m: 1214.0,
        rot_rad: 0.4,
        glb_rel_path: "p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_K3_Car_B",
        district: DistrictId::K,
        anchor: "K3",
        east_m: 5246.0,
        north_m: 1642.0,
        rot_rad: -0.2,
        glb_rel_path: "p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_K4_Taxi",
        district: DistrictId::K,
        anchor: "K4",
        east_m: 5658.0,
        north_m: 918.0,
        rot_rad: 0.5,
        glb_rel_path: "p6_art20_taxi.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_K1_Ambulance",
        district: DistrictId::K,
        anchor: "K1",
        east_m: 4270.0,
        north_m: 660.0,
        rot_rad: 1.0,
        glb_rel_path: "p6_art20_ambulance.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_K2_Flatbed_Truck",
        district: DistrictId::K,
        anchor: "K2",
        east_m: 4862.0,
        north_m: 1212.0,
        rot_rad: -0.6,
        glb_rel_path: "p6_art20_flatbed_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_K3_Salvage_Truck",
        district: DistrictId::K,
        anchor: "K3",
        east_m: 5192.0,
        north_m: 1684.0,
        rot_rad: 0.25,
        glb_rel_path: "p6_art20_salvage_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_K4_Maintenance_Jeep",
        district: DistrictId::K,
        anchor: "K4",
        east_m: 5656.0,
        north_m: 966.0,
        rot_rad: -0.45,
        glb_rel_path: "p6_art20_maintenance_jeep.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    // District L named watercraft + 4 pontoons + 8 pullouts
    VehiclePulloutSpec {
        id: "VEH_L1_Rowable_Skiff",
        district: DistrictId::L,
        anchor: "L1",
        east_m: 6248.0,
        north_m: 936.0,
        rot_rad: 0.35,
        glb_rel_path: "p6_art21_rowable_skiff.glb",
        drivable: true,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_L2_Pontoon_SE",
        district: DistrictId::L,
        anchor: "L2",
        east_m: 6874.0,
        north_m: 1482.0,
        rot_rad: 0.0,
        glb_rel_path: "p6_art21_pontoon_mooring.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_L2_Pontoon_SW",
        district: DistrictId::L,
        anchor: "L2",
        east_m: 6826.0,
        north_m: 1482.0,
        rot_rad: 0.0,
        glb_rel_path: "p6_art21_pontoon_mooring.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_L2_Pontoon_NE",
        district: DistrictId::L,
        anchor: "L2",
        east_m: 6874.0,
        north_m: 1518.0,
        rot_rad: 0.0,
        glb_rel_path: "p6_art21_pontoon_mooring.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_L2_Pontoon_NW",
        district: DistrictId::L,
        anchor: "L2",
        east_m: 6826.0,
        north_m: 1518.0,
        rot_rad: 0.0,
        glb_rel_path: "p6_art21_pontoon_mooring.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_L3_Grounded_Tug",
        district: DistrictId::L,
        anchor: "L3",
        east_m: 7390.0,
        north_m: 560.0,
        rot_rad: -0.25,
        glb_rel_path: "p6_art21_grounded_tug.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_L1_Delivery_Van",
        district: DistrictId::L,
        anchor: "L1",
        east_m: 6192.0,
        north_m: 970.0,
        rot_rad: 0.2,
        glb_rel_path: "p6_art20_delivery_van.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_L2_Car_A",
        district: DistrictId::L,
        anchor: "L2",
        east_m: 6888.0,
        north_m: 1534.0,
        rot_rad: -0.35,
        glb_rel_path: "p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_L3_Car_B",
        district: DistrictId::L,
        anchor: "L3",
        east_m: 7358.0,
        north_m: 586.0,
        rot_rad: 0.55,
        glb_rel_path: "p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_L4_Taxi",
        district: DistrictId::L,
        anchor: "L4",
        east_m: 7742.0,
        north_m: 1262.0,
        rot_rad: 0.85,
        glb_rel_path: "p6_art20_taxi.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_L1_Ambulance",
        district: DistrictId::L,
        anchor: "L1",
        east_m: 6194.0,
        north_m: 924.0,
        rot_rad: -0.5,
        glb_rel_path: "p6_art20_ambulance.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_L2_Flatbed_Truck",
        district: DistrictId::L,
        anchor: "L2",
        east_m: 6814.0,
        north_m: 1536.0,
        rot_rad: 0.1,
        glb_rel_path: "p6_art20_flatbed_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_L3_Salvage_Truck",
        district: DistrictId::L,
        anchor: "L3",
        east_m: 7424.0,
        north_m: 588.0,
        rot_rad: -0.7,
        glb_rel_path: "p6_art20_salvage_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_L4_Maintenance_Jeep",
        district: DistrictId::L,
        anchor: "L4",
        east_m: 7736.0,
        north_m: 1308.0,
        rot_rad: 0.3,
        glb_rel_path: "p6_art20_maintenance_jeep.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
];

/// All 36 equipment items across Districts I, J, K, and L.
pub const IJKL_EQUIPMENT: [EquipmentPlacement; 36] = [
    // District I (13)
    EquipmentPlacement {
        code: "IC01",
        item: "ammo carton",
        site: "I2",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC02",
        item: "medkit",
        site: "I1",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC06",
        item: "smoke",
        site: "I1",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC08",
        item: "olive pack",
        site: "I1",
        access: "spawn bag",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC10",
        item: "AR-30",
        site: "I1",
        access: "M01",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC12",
        item: "P15",
        site: "I1",
        access: "M01",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC17",
        item: "pry bar",
        site: "I1",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC21",
        item: "cloth",
        site: "I3",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC23",
        item: "wire",
        site: "I4",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC26",
        item: "water flask",
        site: "I5",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC28",
        item: "patch lead",
        site: "I4",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC35",
        item: "wrap",
        site: "I3",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC46",
        item: "rain shell",
        site: "I3",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    // District J (6)
    EquipmentPlacement {
        code: "IC04",
        item: "boost",
        site: "J3",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC20",
        item: "scrap",
        site: "J2",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC24",
        item: "cell",
        site: "J4",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC25",
        item: "ration",
        site: "J1",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC34",
        item: "tin decoy",
        site: "J1",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC52",
        item: "bottle",
        site: "J2",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    // District K (7)
    EquipmentPlacement {
        code: "IC05",
        item: "frag",
        site: "K3",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC09",
        item: "weapon case",
        site: "K1",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC11",
        item: "S8",
        site: "K2",
        access: "M06",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC29",
        item: "striker",
        site: "K1",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC33",
        item: "hooded lamp",
        site: "K4",
        access: "M33",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC39",
        item: "shift token",
        site: "K1",
        access: "M05 -> A2 -> M36",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC61",
        item: "Tram Clerk T6",
        site: "K3",
        access: "after M07 · lost property",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    // District L (10)
    EquipmentPlacement {
        code: "IC07",
        item: "stun",
        site: "L1",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC16",
        item: "flare pistol",
        site: "L1",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC19",
        item: "dock hook",
        site: "L2",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC27",
        item: "filter",
        site: "L5",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC30",
        item: "line launcher",
        site: "L3",
        access: "M10 · Ota",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC38",
        item: "flare refill",
        site: "L1",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC44",
        item: "rubber grip",
        site: "L2",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC49",
        item: "wading boots",
        site: "L4",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC54",
        item: "cold flare stick",
        site: "L2",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC65",
        item: "Ferryman F2",
        site: "L4",
        access: "after M12 · dry locker",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
];

/// Serializable home export consumed by `build_districts_ijkl_map.py`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IjklHomeExport {
    pub id: String,
    pub district: String,
    pub near: String,
    pub east_m: f64,
    pub north_m: f64,
    pub phase11_anchor_mismatch: Option<String>,
    pub glb_rel_path: String,
    pub asset_status: AssetReadiness,
}

/// Serializable layout bundle consumed directly by `blender/scripts/phase11_map/build_districts_ijkl_map.py`
/// so Rust and Blender share one exact source of truth.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IjklLayoutExport {
    pub anchors: Vec<AnchorExport>,
    pub homes: Vec<IjklHomeExport>,
    pub routes: Vec<RouteExport>,
    pub separated_crossings: Vec<CrossingExport>,
    pub vehicles: Vec<VehicleExport>,
    pub encounters: Vec<EncounterExport>,
    pub k2_crow_pos: (f64, f64),
    pub l4_eel_pos: (f64, f64),
    pub pa_chains: Vec<(String, String)>,
}

/// Builds the canonical serializable layout bundle for Blender / tooling consumption.
pub fn export_ijkl_layout() -> IjklLayoutExport {
    let routes: Vec<RouteExport> = IJKL_ROUTES
        .iter()
        .chain(IJKL_EXTRA_ROUTES.iter())
        .map(|r| RouteExport {
            id: r.id.to_owned(),
            from: r.from.to_owned(),
            to: r.to.to_owned(),
            kind: r.lane_class.kind_tag().to_owned(),
            width_m: r.lane_class.total_width_m(),
            points: r.points.to_vec(),
        })
        .collect();

    IjklLayoutExport {
        anchors: IJKL_PLACEMENTS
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
        homes: IJKL_HOMES
            .iter()
            .map(|h| IjklHomeExport {
                id: h.id.to_owned(),
                district: h.district.code().to_owned(),
                near: h.near.to_owned(),
                east_m: h.east_m,
                north_m: h.north_m,
                phase11_anchor_mismatch: h.phase11_anchor_mismatch.map(str::to_owned),
                glb_rel_path: h.glb_rel_path.to_owned(),
                asset_status: h.asset_status,
            })
            .collect(),
        routes,
        separated_crossings: IJKL_SEPARATED_CROSSINGS
            .iter()
            .map(|c| CrossingExport {
                id: c.id.to_owned(),
                upper_route_id: c.upper_route.to_owned(),
                lower_route_id: c.lower_route.to_owned(),
                east_m: c.approx_east_m,
                north_m: c.approx_north_m,
                clearance_m: c.clearance_m,
            })
            .collect(),
        vehicles: IJKL_VEHICLES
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
        encounters: IJKL_ENCOUNTERS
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
        k2_crow_pos: K2_CROW_POS,
        l4_eel_pos: L4_EEL_POS,
        pa_chains: IJKL_PA_CHAINS
            .iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect(),
    }
}
