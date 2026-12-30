//! Authored map layout, route geometry, grade-separated crossings (Crosswire upper balcony
//! figure-eight, East Works truck underpass & rooftop cable walk, Civic Steps laundry lift),
//! Home-check reconciliations, encounter/sound budgets, B03/B06 boss mechanics, story flags,
//! and asset-readiness records for **District F (Civic Steps)**, **District G (Crosswire)**,
//! and **District H (East Works)** from the Second Bell Karst Valley master map plan.
//!
//! Zero placeholder policy: only verified real binary `.glb` assets are marked
//! [`AssetReadiness::RealGlbOnDisk`]; catalog-only generic boxes stay
//! [`AssetReadiness::CatalogGenericFallback`]; uncreated assets stay
//! [`AssetReadiness::NotCreated`].

use super::districts_ab::{
    AnchorExport, AnchorPlacement, AssetReadiness, AuthoredRoute, EncounterExport,
    EncounterGroupSpec, EquipmentPlacement, LaneClass, RouteDecisionCadence, RouteExport,
    RoutePoint, SeparatedCrossing, VehicleExport, VehiclePulloutSpec,
};
use super::{AnchorId, DistrictId};
use serde::{Deserialize, Serialize};

/// Boss B03 (The Usher · M16 · F4) combat & safety constants.
pub const B03_DASH_TELEGRAPH_S: f64 = 1.0;
pub const B03_ROPE_BUCKLE_COUNT: u8 = 2;
pub const B03_ROPE_BUCKLE_HP: u16 = 100;
pub const B03_PHASE2_WALKER_PACKS: u8 = 2;
pub const B03_PHASE2_PACK_SIZE: u8 = 3;

/// Boss B06 (The Apron · M28 · H3) combat & cooling constants.
pub const B06_SWEEP_TELEGRAPH_S: f64 = 1.7;
pub const B06_COOLING_BAY_COUNT: u8 = 2;
pub const B06_RIVET_CLUSTER_DAMAGE: u16 = 260;

/// District F hotel key-hook & tag count constants (M15).
pub const F1_HOTEL_KEY_HOOK_COUNT: u8 = 48;
pub const F1_HOOK_GROUPS: u8 = 6;
pub const F2_DISPUTED_TAG_NUMBER: u8 = 49;

/// District G switch bell count (S11) and dead bell index.
pub const G_S11_BELL_CUP_COUNT: u8 = 6;
pub const G_S11_DEAD_CUP_INDEX: u8 = 5;

/// District H S10 pay-packet count.
pub const H_S10_PACKET_COUNT: u8 = 12;

/// Minimum vertical clearance for overhead crossings above street level (meters).
pub const FGH_MIN_OVERHEAD_CLEARANCE_M: f64 = 5.5;

/// Wildlife positions from the District F and H plans.
pub const F4_CROW_POS: (f64, f64) = (2324.0, 2932.0);
pub const H1_CROW_POS: (f64, f64) = (6568.0, 2476.0);

/// Named PA control-to-first-horn chains for Districts F, G, and H.
pub const FGH_PA_CHAINS: [(&str, &str); 3] = [("F1", "F2"), ("G2", "G3"), ("H1", "H2")];

/// M29 invariant: there is strictly NO direct H1–G4 border gate.
/// Return/M29 travel goes H1 → H3 → G1 cable walk → G4 → G3.
pub const H1_G4_DIRECT_BORDER_GATE_ALLOWED: bool = false;

/// M16 NAMES choice at F4 Hearing Hall.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NamesChoice {
    Publish,
    Seal,
}

/// M27 CREW brake assignment choice at H3 Casting Floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CrewBrakeChoice {
    HandBrake,
    PoweredSwitch,
}

impl CrewBrakeChoice {
    /// True if motor noise is suppressed during B07 (hand brake runs silent).
    pub const fn suppresses_b07_motor_noise(self) -> bool {
        matches!(self, Self::HandBrake)
    }

    /// Number of separate locks the player must work manually/via lever.
    pub const fn lock_count(self) -> u8 {
        match self {
            Self::HandBrake => 2,
            Self::PoweredSwitch => 1,
        }
    }

    /// Extra runner pairs drawn when using powered switches.
    pub const fn extra_runner_pairs(self) -> u8 {
        match self {
            Self::HandBrake => 0,
            Self::PoweredSwitch => 1,
        }
    }
}

/// State machine data contract for Boss B03 (The Usher · F4 · M16).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct B03UsherState {
    pub phase: u8,
    pub seat_occupied: bool,
    pub stage_catches_tripped: u8,
    pub rope_buckles_broken: u8,
    pub dash_hit_rail: bool,
}

impl Default for B03UsherState {
    fn default() -> Self {
        Self {
            phase: 1,
            seat_occupied: true,
            stage_catches_tripped: 0,
            rope_buckles_broken: 0,
            dash_hit_rail: false,
        }
    }
}

impl B03UsherState {
    /// Safety invariant from the F plan: the heavy curtain MUST NOT drop on an occupied seat.
    pub fn curtain_can_drop(&self) -> bool {
        !self.seat_occupied && self.stage_catches_tripped >= 2
    }

    /// Boss resolution: either both stage catches drop safely OR both 100-dmg rope buckles break.
    pub fn is_resolved(&self) -> bool {
        self.curtain_can_drop() || self.rope_buckles_broken >= B03_ROPE_BUCKLE_COUNT
    }
}

/// State machine data contract for Boss B06 (The Apron · H3 · M28).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct B06ApronState {
    pub coolant_curtain_west_used: bool,
    pub coolant_curtain_east_used: bool,
    pub outer_gate_closed: bool,
    pub rivet_damage_dealt: u16,
    pub inner_reopen_lever_available: bool,
}

impl Default for B06ApronState {
    fn default() -> Self {
        Self {
            coolant_curtain_west_used: false,
            coolant_curtain_east_used: false,
            outer_gate_closed: false,
            rivet_damage_dealt: 0,
            inner_reopen_lever_available: true,
        }
    }
}

impl B06ApronState {
    /// Boss resolution: opposite bay outer gate closed OR exposed rivet clusters take 260 dmg.
    pub fn is_resolved(&self) -> bool {
        self.outer_gate_closed || self.rivet_damage_dealt >= B06_RIVET_CLUSTER_DAMAGE
    }
}

/// Residential home placement for Districts F, G, and H with `Home-check.csv` reconciliation notes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FghHomeSpec {
    pub id: &'static str,
    pub district: DistrictId,
    pub near: &'static str,
    pub resident: &'static str,
    pub east_m: f64,
    pub north_m: f64,
    pub kit: &'static str,
    pub condition: &'static str,
    /// If Some(phase11_anchor), records the discrepancy listed in `Home-check.csv`.
    pub phase11_anchor_mismatch: Option<&'static str>,
    pub clue_prop: &'static str,
    pub asset_status: AssetReadiness,
}

/// All 18 residential addresses across Districts F, G, and H (exact atlas coordinates).
pub const FGH_HOMES: [FghHomeSpec; 18] = [
    // District F · Civic Steps (Walk-up)
    FghHomeSpec {
        id: "F01",
        district: DistrictId::F,
        near: "F1",
        resident: "Volunteer teacher",
        east_m: 3476.0,
        north_m: 2616.0,
        kit: "Walk-up",
        condition: "Authored",
        phase11_anchor_mismatch: None,
        clue_prop: "Bag-drawing roster replacing absent names & matching umbrella desk",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    FghHomeSpec {
        id: "F02",
        district: DistrictId::F,
        near: "F4",
        resident: "Stage carpenter",
        east_m: 2450.0,
        north_m: 2940.0,
        kit: "Walk-up",
        condition: "Adapted",
        phase11_anchor_mismatch: Some("F2"),
        clue_prop: "Dining-table miniature model theatre with working curtain",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    FghHomeSpec {
        id: "F03",
        district: DistrictId::F,
        near: "F2",
        resident: "Retired clerk",
        east_m: 2910.0,
        north_m: 3300.0,
        kit: "Walk-up",
        condition: "Adapted",
        phase11_anchor_mismatch: Some("F3"),
        clue_prop: "Date stamp pressed into flattened loaf & evacuation slip",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    FghHomeSpec {
        id: "F04",
        district: DistrictId::F,
        near: "F3",
        resident: "Sauna attendant",
        east_m: 3500.0,
        north_m: 3670.0,
        kit: "Walk-up",
        condition: "Adapted",
        phase11_anchor_mismatch: Some("F4"),
        clue_prop: "Folded uniform covering ventilation wheel between steam flats",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    FghHomeSpec {
        id: "F05",
        district: DistrictId::F,
        near: "F1",
        resident: "Wedding tailor",
        east_m: 3540.0,
        north_m: 2810.0,
        kit: "Walk-up",
        condition: "Damaged",
        phase11_anchor_mismatch: None,
        clue_prop: "Rolling dress form blocking damaged fire exit / window silhouette",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    FghHomeSpec {
        id: "F06",
        district: DistrictId::F,
        near: "F2",
        resident: "Post collector",
        east_m: 3023.0,
        north_m: 3297.0,
        kit: "Walk-up",
        condition: "Damaged",
        phase11_anchor_mismatch: None,
        clue_prop: "Fallen ceiling pigeonholes & three sortable pre-evacuation cards",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    // District G · Crosswire (Walk-up)
    FghHomeSpec {
        id: "G01",
        district: DistrictId::G,
        near: "G3",
        resident: "Two estranged tenants",
        east_m: 4286.0,
        north_m: 3596.0,
        kit: "Walk-up",
        condition: "Authored",
        phase11_anchor_mismatch: Some("G1"),
        clue_prop: "Two chairs facing opposite sides of shared plugged S12 vent",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    FghHomeSpec {
        id: "G02",
        district: DistrictId::G,
        near: "G2",
        resident: "Repair apprentice",
        east_m: 4780.0,
        north_m: 2470.0,
        kit: "Walk-up",
        condition: "Adapted",
        phase11_anchor_mismatch: None,
        clue_prop: "Cable offcuts knotted into coasters (unravel for wire)",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    FghHomeSpec {
        id: "G03",
        district: DistrictId::G,
        near: "G1",
        resident: "Lift operator",
        east_m: 5680.0,
        north_m: 2940.0,
        kit: "Walk-up",
        condition: "Adapted",
        phase11_anchor_mismatch: Some("G3"),
        clue_prop: "Row of slippers facing lift doors & call-button jam wedge",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    FghHomeSpec {
        id: "G04",
        district: DistrictId::G,
        near: "G4",
        resident: "Switchboard widow",
        east_m: 5060.0,
        north_m: 3590.0,
        kit: "Walk-up",
        condition: "Adapted",
        phase11_anchor_mismatch: None,
        clue_prop: "Kitchen phone ringing through cup on a string",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    FghHomeSpec {
        id: "G05",
        district: DistrictId::G,
        near: "G1",
        resident: "Roof gardener",
        east_m: 5680.0,
        north_m: 3180.0,
        kit: "Walk-up",
        condition: "Damaged",
        phase11_anchor_mismatch: None,
        clue_prop: "Tomatoes through broken roof glazing & rolling watering tank",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    FghHomeSpec {
        id: "G06",
        district: DistrictId::G,
        near: "G4",
        resident: "Late-shift journalist",
        east_m: 5353.0,
        north_m: 3477.0,
        kit: "Walk-up",
        condition: "Damaged",
        phase11_anchor_mismatch: Some("G2"),
        clue_prop: "Scorched press card pinned to window (readable half for log)",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    // District H · East Works (Rail lodging)
    FghHomeSpec {
        id: "H01",
        district: DistrictId::H,
        near: "H2",
        resident: "Mill steward",
        east_m: 6366.0,
        north_m: 3226.0,
        kit: "Rail lodging",
        condition: "Authored",
        phase11_anchor_mismatch: Some("H1"),
        clue_prop: "Signed wages drying over cold iron & pay envelope rubbing",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    FghHomeSpec {
        id: "H02",
        district: DistrictId::H,
        near: "H3",
        resident: "Crane operator",
        east_m: 7530.0,
        north_m: 2740.0,
        kit: "Rail lodging",
        condition: "Adapted",
        phase11_anchor_mismatch: Some("H2"),
        clue_prop: "Coat pocket full of tiny paper cranes leading to viewing hatch",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    FghHomeSpec {
        id: "H03",
        district: DistrictId::H,
        near: "H1",
        resident: "Convoy driver",
        east_m: 6580.0,
        north_m: 2350.0,
        kit: "Rail lodging",
        condition: "Adapted",
        phase11_anchor_mismatch: Some("H3"),
        clue_prop: "Postcard map wall & dashboard chit pin",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    FghHomeSpec {
        id: "H04",
        district: DistrictId::H,
        near: "H4",
        resident: "Battery technician",
        east_m: 7480.0,
        north_m: 3740.0,
        kit: "Rail lodging",
        condition: "Adapted",
        phase11_anchor_mismatch: None,
        clue_prop: "Dinner lamp wired to charged spare battery cell",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    FghHomeSpec {
        id: "H05",
        district: DistrictId::H,
        near: "H2",
        resident: "Printer",
        east_m: 6430.0,
        north_m: 3420.0,
        kit: "Rail lodging",
        condition: "Damaged",
        phase11_anchor_mismatch: Some("H1"),
        clue_prop: "Fallen press roller blocking dry mattress & cradle",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
    FghHomeSpec {
        id: "H06",
        district: DistrictId::H,
        near: "H3",
        resident: "Furnace worker",
        east_m: 7503.0,
        north_m: 2627.0,
        kit: "Rail lodging",
        condition: "Damaged",
        phase11_anchor_mismatch: Some("H2"),
        clue_prop: "Ash floor with two fresh boot print trails to clean coat",
        asset_status: AssetReadiness::RealGlbOnDisk,
    },
];

/// All 15 canonical landmark & outpost placements for Districts F, G, and H.
/// Canonical district refuges for Districts F, G, and H.
pub const FGH_REFUGES: [&str; 3] = ["F1", "G2", "H1"];

/// All 15 canonical landmark & outpost placements for Districts F, G, and H.
pub const FGH_PLACEMENTS: [AnchorPlacement; 15] = [
    // District F · Civic Steps (Refuge F1, target 3.85 km²)
    AnchorPlacement {
        id: AnchorId::new(DistrictId::F, 1),
        name: "Shelter hotel",
        east_m: 3540.0,
        north_m: 2680.0,
        elev_m: 45.0,
        expected_cell: (14, 10),
        target_reach_km2: 3.85,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "Refuge F1 (Courtyard / Laundry): 48 numbered hooks in 6 groups, laundry hatch trolley passage, fresh unpainted wall strip.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::F, 2),
        name: "Registry",
        east_m: 2910.0,
        north_m: 3410.0,
        elev_m: 54.0,
        expected_cell: (11, 13),
        target_reach_km2: 3.85,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "Lobby / Dumbwaiter: queue rails into sorting desk, twin tag trays, chained seal under green lamp, rear service hatch.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::F, 3),
        name: "Public baths",
        east_m: 3680.0,
        north_m: 3670.0,
        elev_m: 63.0,
        expected_cell: (14, 14),
        target_reach_km2: 3.85,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "Skylight / Deliveries: steam curtains between waist-high green tile dividers, brass vent rods, dry chair, towel-boat joke.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::F, 4),
        name: "Hearing hall",
        east_m: 2310.0,
        north_m: 2940.0,
        elev_m: 72.0,
        expected_cell: (9, 11),
        target_reach_km2: 3.85,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "Stage door / Stalls: horseshoe stalls, removable lectern, hinged seat B12, acoustic curtains, B03 The Usher arena.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::F, 5),
        name: "Copy booth",
        east_m: 2910.0,
        north_m: 3240.0,
        elev_m: 52.0,
        expected_cell: (11, 12),
        target_reach_km2: 3.85,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "2-bay outpost (Front counter / Rear gap): violet stamp flag, blank tags, laundry court, salvage cabinet.",
    },
    // District G · Crosswire (Refuge G2, target 3.80 km²)
    AnchorPlacement {
        id: AnchorId::new(DistrictId::G, 1),
        name: "Exchange lift",
        east_m: 5680.0,
        north_m: 3050.0,
        elev_m: 40.0,
        expected_cell: (22, 12),
        target_reach_km2: 3.80,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "Roof / Cage: perforated floor cage, mechanical floor drum, counterlamp, sill-aligned gates.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::G, 2),
        name: "Phone bank",
        east_m: 4640.0,
        north_m: 2470.0,
        elev_m: 49.0,
        expected_cell: (18, 9),
        target_reach_km2: 3.80,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "Refuge G2 (Cable alley / Foyer): 3 numbered cords, privacy screen, distinct plug profiles, dead bell.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::G, 3),
        name: "Balcony flats",
        east_m: 4350.0,
        north_m: 3660.0,
        elev_m: 57.0,
        expected_cell: (17, 14),
        target_reach_km2: 3.80,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "Fire escape / Kitchen: open kitchen hatch to fire stair, sagging washing line, painted escape arrows.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::G, 4),
        name: "Relay tenement",
        east_m: 5240.0,
        north_m: 3590.0,
        elev_m: 66.0,
        expected_cell: (20, 14),
        target_reach_km2: 3.80,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "Roof gap / Stairwell: chipped blue ceramic insulator (R08), loose receiver on dented cradle, balcony door trace.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::G, 5),
        name: "Splice kiosk",
        east_m: 5540.0,
        north_m: 3050.0,
        elev_m: 42.0,
        expected_cell: (22, 12),
        target_reach_km2: 3.80,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "2-bay outpost (Front counter / Rear gap): hanging blue loop, wire, cage stairs, salvage cabinet.",
    },
    // District H · East Works (Refuge H1, target 3.65 km²)
    AnchorPlacement {
        id: AnchorId::new(DistrictId::H, 1),
        name: "Convoy gate",
        east_m: 6580.0,
        north_m: 2460.0,
        elev_m: 32.0,
        expected_cell: (26, 9),
        target_reach_km2: 3.65,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "Refuge H1 (Truck line / Underpass): offset trucks, puddle lamp reflection, pedestrian bypass behind inspection booth.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::H, 2),
        name: "Paper press",
        east_m: 6430.0,
        north_m: 3290.0,
        elev_m: 32.0,
        expected_cell: (25, 13),
        target_reach_km2: 3.65,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "Roller deck / Office: raised roller bed, side wheel, paper catch tray, mirrored stamp, falling red pennant, R04.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::H, 3),
        name: "Casting floor",
        east_m: 7390.0,
        north_m: 2740.0,
        elev_m: 32.0,
        expected_cell: (29, 10),
        target_reach_km2: 3.65,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "Crane stair / Bays: two dark casting channels, apron cooling rack, Bela crane gantry, B06 The Apron arena.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::H, 4),
        name: "Coil store",
        east_m: 7660.0,
        north_m: 3740.0,
        elev_m: 32.0,
        expected_cell: (30, 14),
        target_reach_km2: 3.65,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "Loft / Penstock: raised battery cradles with empty silhouettes, cable tray drop to penstock, exchange lever.",
    },
    AnchorPlacement {
        id: AnchorId::new(DistrictId::H, 5),
        name: "Tire bay",
        east_m: 6580.0,
        north_m: 2580.0,
        elev_m: 32.0,
        expected_cell: (26, 10),
        target_reach_km2: 3.65,
        asset_status: AssetReadiness::RealGlbOnDisk,
        asset_note: "2-bay outpost (Front counter / Rear gap): red jack, armor plate, fuel can, truck gap, salvage cabinet.",
    },
];

// ===== District F · Civic Steps Routes (zero accidental ground crossings) =====
const F1_F2_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 3540.0,
        north_m: 2680.0,
        elev_m: 45.0,
    },
    RoutePoint {
        east_m: 3340.0,
        north_m: 2880.0,
        elev_m: 47.8,
    },
    RoutePoint {
        east_m: 3120.0,
        north_m: 3140.0,
        elev_m: 51.0,
    },
    RoutePoint {
        east_m: 2910.0,
        north_m: 3410.0,
        elev_m: 54.0,
    },
];

const F2_F3_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 2910.0,
        north_m: 3410.0,
        elev_m: 54.0,
    },
    RoutePoint {
        east_m: 3200.0,
        north_m: 3560.0,
        elev_m: 58.2,
    },
    RoutePoint {
        east_m: 3460.0,
        north_m: 3630.0,
        elev_m: 61.0,
    },
    RoutePoint {
        east_m: 3680.0,
        north_m: 3670.0,
        elev_m: 63.0,
    },
];

const F3_F4_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 3680.0,
        north_m: 3670.0,
        elev_m: 63.0,
    },
    RoutePoint {
        east_m: 3360.0,
        north_m: 3820.0,
        elev_m: 65.5,
    },
    RoutePoint {
        east_m: 2780.0,
        north_m: 3780.0,
        elev_m: 68.5,
    },
    RoutePoint {
        east_m: 2430.0,
        north_m: 3420.0,
        elev_m: 70.6,
    },
    RoutePoint {
        east_m: 2310.0,
        north_m: 2940.0,
        elev_m: 72.0,
    },
];

const F4_F1_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 2310.0,
        north_m: 2940.0,
        elev_m: 72.0,
    },
    RoutePoint {
        east_m: 2620.0,
        north_m: 2620.0,
        elev_m: 63.0,
    },
    RoutePoint {
        east_m: 3060.0,
        north_m: 2560.0,
        elev_m: 53.0,
    },
    RoutePoint {
        east_m: 3540.0,
        north_m: 2680.0,
        elev_m: 45.0,
    },
];

// F1 <-> F3 shortcut: eastern colonnade service gallery & interior laundry lift to baths
const F1_F3_SHORTCUT_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 3540.0,
        north_m: 2680.0,
        elev_m: 45.0,
    },
    RoutePoint {
        east_m: 3730.0,
        north_m: 2950.0,
        elev_m: 50.0,
    },
    RoutePoint {
        east_m: 3760.0,
        north_m: 3320.0,
        elev_m: 57.0,
    },
    RoutePoint {
        east_m: 3680.0,
        north_m: 3670.0,
        elev_m: 63.0,
    },
];

const F2_F5_SPUR_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 2910.0,
        north_m: 3410.0,
        elev_m: 54.0,
    },
    RoutePoint {
        east_m: 2910.0,
        north_m: 3240.0,
        elev_m: 52.0,
    },
];

// ===== District G · Crosswire Routes (street loop + overhead figure-eight balcony conduit) =====
const G1_G2_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 5680.0,
        north_m: 3050.0,
        elev_m: 40.0,
    },
    RoutePoint {
        east_m: 5410.0,
        north_m: 2660.0,
        elev_m: 43.2,
    },
    RoutePoint {
        east_m: 5020.0,
        north_m: 2450.0,
        elev_m: 46.5,
    },
    RoutePoint {
        east_m: 4640.0,
        north_m: 2470.0,
        elev_m: 49.0,
    },
];

const G2_G3_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 4640.0,
        north_m: 2470.0,
        elev_m: 49.0,
    },
    RoutePoint {
        east_m: 4360.0,
        north_m: 2820.0,
        elev_m: 52.2,
    },
    RoutePoint {
        east_m: 4280.0,
        north_m: 3240.0,
        elev_m: 55.0,
    },
    RoutePoint {
        east_m: 4350.0,
        north_m: 3660.0,
        elev_m: 57.0,
    },
];

const G3_G4_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 4350.0,
        north_m: 3660.0,
        elev_m: 57.0,
    },
    RoutePoint {
        east_m: 4650.0,
        north_m: 3740.0,
        elev_m: 60.5,
    },
    RoutePoint {
        east_m: 4960.0,
        north_m: 3710.0,
        elev_m: 63.5,
    },
    RoutePoint {
        east_m: 5240.0,
        north_m: 3590.0,
        elev_m: 66.0,
    },
];

const G4_G1_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 5240.0,
        north_m: 3590.0,
        elev_m: 66.0,
    },
    RoutePoint {
        east_m: 5520.0,
        north_m: 3420.0,
        elev_m: 56.0,
    },
    RoutePoint {
        east_m: 5660.0,
        north_m: 3230.0,
        elev_m: 46.5,
    },
    RoutePoint {
        east_m: 5680.0,
        north_m: 3050.0,
        elev_m: 40.0,
    },
];

// Ground cross-court spur G2 <-> G4 (central north-south street alley)
const G2_G4_STREET_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 4640.0,
        north_m: 2470.0,
        elev_m: 49.0,
    },
    RoutePoint {
        east_m: 4860.0,
        north_m: 2880.0,
        elev_m: 54.5,
    },
    RoutePoint {
        east_m: 5060.0,
        north_m: 3280.0,
        elev_m: 60.5,
    },
    RoutePoint {
        east_m: 5240.0,
        north_m: 3590.0,
        elev_m: 66.0,
    },
];

// Overhead G1 <-> G3 shortcut: elevated balcony/conduit figure-eight bridge passing OVER G2_G4_STREET_PTS!
// Intersection in 2D at (4971.6, 3103.3): street is 57.85 m, overhead deck is 67.82 m (+9.97 m clearance).
const G1_G3_BALCONY_OVERHEAD_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 5680.0,
        north_m: 3050.0,
        elev_m: 50.0,
    },
    RoutePoint {
        east_m: 5260.0,
        north_m: 3010.0,
        elev_m: 64.0,
    },
    RoutePoint {
        east_m: 4920.0,
        north_m: 3120.0,
        elev_m: 68.5,
    },
    RoutePoint {
        east_m: 4580.0,
        north_m: 3390.0,
        elev_m: 69.0,
    },
    RoutePoint {
        east_m: 4350.0,
        north_m: 3660.0,
        elev_m: 67.0,
    },
];

const G1_G5_SPUR_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 5680.0,
        north_m: 3050.0,
        elev_m: 40.0,
    },
    RoutePoint {
        east_m: 5540.0,
        north_m: 3050.0,
        elev_m: 42.0,
    },
];

// ===== District H · East Works Routes (loop + grade-separated truck underpass shortcut) =====
const H1_H2_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 6580.0,
        north_m: 2460.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 6420.0,
        north_m: 2740.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 6370.0,
        north_m: 3020.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 6430.0,
        north_m: 3290.0,
        elev_m: 32.0,
    },
];

const H2_H3_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 6430.0,
        north_m: 3290.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 6680.0,
        north_m: 2980.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 6860.0,
        north_m: 2680.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 6980.0,
        north_m: 2490.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 7200.0,
        north_m: 2620.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 7390.0,
        north_m: 2740.0,
        elev_m: 32.0,
    },
];

const H3_H4_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 7390.0,
        north_m: 2740.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 7580.0,
        north_m: 3040.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 7680.0,
        north_m: 3400.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 7660.0,
        north_m: 3740.0,
        elev_m: 32.0,
    },
];

const H4_H1_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 7660.0,
        north_m: 3740.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 7860.0,
        north_m: 3380.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 7860.0,
        north_m: 2780.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 7600.0,
        north_m: 2320.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 7080.0,
        north_m: 2280.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 6580.0,
        north_m: 2460.0,
        elev_m: 32.0,
    },
];

// Grade-separated truck underpass shortcut H1 <-> H3 crossing cleanly BELOW H2_H3_FoundryRoad
// at (6921.3, 2583.0) at 25.5 m (surface H2_H3 stays at 32.0 m -> exact 6.50 m clearance, max grade 3.07%).
const H1_H3_UNDERPASS_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 6580.0,
        north_m: 2460.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 6780.0,
        north_m: 2530.0,
        elev_m: 25.5,
    },
    RoutePoint {
        east_m: 7060.0,
        north_m: 2635.0,
        elev_m: 25.5,
    },
    RoutePoint {
        east_m: 7390.0,
        north_m: 2740.0,
        elev_m: 32.0,
    },
];

const H1_H5_SPUR_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 6580.0,
        north_m: 2460.0,
        elev_m: 32.0,
    },
    RoutePoint {
        east_m: 6580.0,
        north_m: 2580.0,
        elev_m: 32.0,
    },
];

// ===== Cross-district links within F-G-H corridor =====
// M15: G2 -> F1 (Hotel shutters, south civic approach)
const G2_F1_LINK_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 4640.0,
        north_m: 2470.0,
        elev_m: 49.0,
    },
    RoutePoint {
        east_m: 4220.0,
        north_m: 2420.0,
        elev_m: 47.5,
    },
    RoutePoint {
        east_m: 3820.0,
        north_m: 2520.0,
        elev_m: 46.2,
    },
    RoutePoint {
        east_m: 3540.0,
        north_m: 2680.0,
        elev_m: 45.0,
    },
];

// M30: G3 -> F3 (Witness route, northern upper street)
const G3_F3_LINK_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 4350.0,
        north_m: 3660.0,
        elev_m: 57.0,
    },
    RoutePoint {
        east_m: 4040.0,
        north_m: 3740.0,
        elev_m: 60.2,
    },
    RoutePoint {
        east_m: 3830.0,
        north_m: 3720.0,
        elev_m: 62.0,
    },
    RoutePoint {
        east_m: 3680.0,
        north_m: 3670.0,
        elev_m: 63.0,
    },
];

// M14: H3 -> G1 (Rooftop cable walk, OVERHEAD spanning H/G industrial border)
const H3_G1_OVERHEAD_PTS: &[RoutePoint] = &[
    RoutePoint {
        east_m: 7390.0,
        north_m: 2740.0,
        elev_m: 46.0,
    },
    RoutePoint {
        east_m: 6960.0,
        north_m: 2940.0,
        elev_m: 54.0,
    },
    RoutePoint {
        east_m: 6420.0,
        north_m: 3030.0,
        elev_m: 56.0,
    },
    RoutePoint {
        east_m: 5980.0,
        north_m: 3060.0,
        elev_m: 55.0,
    },
    RoutePoint {
        east_m: 5680.0,
        north_m: 3050.0,
        elev_m: 50.0,
    },
];

/// Note: Ground/street routes inside F, G, H plus cross-district links G2-F1 & G3-F3.
/// Overhead routes (`G1_G3_BalconyFigure8`, `H3_G1_CableWalk`) and underpass (`H1_H3_TruckUnderpass`)
/// are grade-separated in Z.
pub const FGH_ROUTES: [AuthoredRoute; 20] = [
    AuthoredRoute {
        id: "F1_F2_Colonnade",
        from: "F1",
        to: "F2",
        unlock_mission: 15,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "Terraced civic square colonnade from shelter hotel to registry",
        points: F1_F2_PTS,
    },
    AuthoredRoute {
        id: "F2_F3_UpperTerrace",
        from: "F2",
        to: "F3",
        unlock_mission: 30,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "Upper terrace lane from registry to public baths",
        points: F2_F3_PTS,
    },
    AuthoredRoute {
        id: "F3_F4_NorthArc",
        from: "F3",
        to: "F4",
        unlock_mission: 16,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "Northern civic ridge looping baths to hearing hall",
        points: F3_F4_PTS,
    },
    AuthoredRoute {
        id: "F4_F1_SouthMarket",
        from: "F4",
        to: "F1",
        unlock_mission: 16,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "Covered market street descending from hearing hall to refuge hotel",
        points: F4_F1_PTS,
    },
    AuthoredRoute {
        id: "F1_F3_LaundryLift",
        from: "F1",
        to: "F3",
        unlock_mission: 30,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "East service gallery and hotel laundry lift shortcut up to baths",
        points: F1_F3_SHORTCUT_PTS,
    },
    AuthoredRoute {
        id: "F2_F5_OutpostSpur",
        from: "F2",
        to: "F5",
        unlock_mission: 15,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "170 m south footpath to F5 Copy booth outpost",
        points: F2_F5_SPUR_PTS,
    },
    AuthoredRoute {
        id: "G1_G2_SouthStreet",
        from: "G1",
        to: "G2",
        unlock_mission: 14,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "South street loop from exchange lift to phone bank refuge",
        points: G1_G2_PTS,
    },
    AuthoredRoute {
        id: "G2_G3_WestStreet",
        from: "G2",
        to: "G3",
        unlock_mission: 29,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "West street loop past ringing kiosks to balcony flats",
        points: G2_G3_PTS,
    },
    AuthoredRoute {
        id: "G3_G4_NorthStreet",
        from: "G3",
        to: "G4",
        unlock_mission: 29,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "North courtyard street linking balcony flats to relay tenement",
        points: G3_G4_PTS,
    },
    AuthoredRoute {
        id: "G4_G1_EastStreet",
        from: "G4",
        to: "G1",
        unlock_mission: 14,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "East street descent from relay tenement to exchange lift",
        points: G4_G1_PTS,
    },
    AuthoredRoute {
        id: "G2_G4_CrossCourtAlley",
        from: "G2",
        to: "G4",
        unlock_mission: 14,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "Central ground alley running beneath the upper balcony figure-eight",
        points: G2_G4_STREET_PTS,
    },
    AuthoredRoute {
        id: "G1_G3_BalconyFigure8",
        from: "G1",
        to: "G3",
        unlock_mission: 14,
        lane_class: LaneClass::OverheadLine,
        bidirectional: true,
        deliberate_vista: true,
        note: "Grade-separated upper balcony figure-eight & conduit walk above G2-G4 alley",
        points: G1_G3_BALCONY_OVERHEAD_PTS,
    },
    AuthoredRoute {
        id: "G1_G5_OutpostSpur",
        from: "G1",
        to: "G5",
        unlock_mission: 14,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "140 m west footpath to G5 Splice kiosk outpost",
        points: G1_G5_SPUR_PTS,
    },
    AuthoredRoute {
        id: "H1_H2_PaperLane",
        from: "H1",
        to: "H2",
        unlock_mission: 13,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "West lane segmented by pressed-paper stacks from convoy gate to press",
        points: H1_H2_PTS,
    },
    AuthoredRoute {
        id: "H2_H3_FoundryRoad",
        from: "H2",
        to: "H3",
        unlock_mission: 27,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "Industrial road from paper press to casting floor cooling islands",
        points: H2_H3_PTS,
    },
    AuthoredRoute {
        id: "H3_H4_CoilService",
        from: "H3",
        to: "H4",
        unlock_mission: 26,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "East casting-bay service lane rising to coil store loft",
        points: H3_H4_PTS,
    },
    AuthoredRoute {
        id: "H4_H1_PerimeterLoop",
        from: "H4",
        to: "H1",
        unlock_mission: 26,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "Outer east-south yard perimeter road keeping the casting district loop clear",
        points: H4_H1_PTS,
    },
    AuthoredRoute {
        id: "H1_H3_TruckUnderpass",
        from: "H1",
        to: "H3",
        unlock_mission: 28,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "Grade-separated sunken truck underpass shortcut beneath H2-H3 foundry road (6.50 m clearance)",
        points: H1_H3_UNDERPASS_PTS,
    },
    AuthoredRoute {
        id: "H1_H5_OutpostSpur",
        from: "H1",
        to: "H5",
        unlock_mission: 13,
        lane_class: LaneClass::Footpath,
        bidirectional: true,
        deliberate_vista: false,
        note: "120 m north footpath to H5 Tire bay outpost",
        points: H1_H5_SPUR_PTS,
    },
    AuthoredRoute {
        id: "G2_F1_HotelShutters",
        from: "G2",
        to: "F1",
        unlock_mission: 15,
        lane_class: LaneClass::RoadWithShoulders,
        bidirectional: true,
        deliberate_vista: false,
        note: "M15 cross-district link from G2 phone bank to F1 hotel shutters",
        points: G2_F1_LINK_PTS,
    },
];

/// Additional cross-district routes (G3-F3 Witness link & H3-G1 Rooftop cable walk).
pub const FGH_EXTRA_ROUTES: [AuthoredRoute; 2] = [
    AuthoredRoute {
        id: "G3_F3_WitnessRoute",
        from: "G3",
        to: "F3",
        unlock_mission: 30,
        lane_class: LaneClass::ServiceLane,
        bidirectional: true,
        deliberate_vista: false,
        note: "M30 witness route joining G3 balcony flats to F3 public baths delivery hatch",
        points: G3_F3_LINK_PTS,
    },
    AuthoredRoute {
        id: "H3_G1_RooftopCableWalk",
        from: "H3",
        to: "G1",
        unlock_mission: 14,
        lane_class: LaneClass::OverheadLine,
        bidirectional: true,
        deliberate_vista: true,
        note: "M14 overhead trunk cable walk between casting-floor roofs and G1 exchange lift",
        points: H3_G1_OVERHEAD_PTS,
    },
];

/// Explicit grade-separated crossings preventing accidental 2D intersections in F, G, and H.
pub const FGH_SEPARATED_CROSSINGS: [SeparatedCrossing; 4] = [
    SeparatedCrossing {
        id: "X_G_Fig8_Over_Alley",
        upper_route: "G1_G3_BalconyFigure8",
        lower_route: "G2_G4_CrossCourtAlley",
        approx_east_m: 4971.6,
        approx_north_m: 3103.3,
        clearance_m: 9.97,
        creates_junction: false,
    },
    SeparatedCrossing {
        id: "X_H_Road_Over_Underpass",
        upper_route: "H2_H3_FoundryRoad",
        lower_route: "H1_H3_TruckUnderpass",
        approx_east_m: 6921.3,
        approx_north_m: 2583.0,
        clearance_m: 6.50,
        creates_junction: false,
    },
    SeparatedCrossing {
        id: "X_HG_CableWalk_Over_PaperLane",
        upper_route: "H3_G1_RooftopCableWalk",
        lower_route: "H1_H2_PaperLane",
        approx_east_m: 6372.9,
        approx_north_m: 3033.2,
        clearance_m: 23.89,
        creates_junction: false,
    },
    SeparatedCrossing {
        id: "X_HG_CableWalk_Over_FoundryRoad",
        upper_route: "H3_G1_RooftopCableWalk",
        lower_route: "H2_H3_FoundryRoad",
        approx_east_m: 6673.8,
        approx_north_m: 2987.7,
        clearance_m: 23.06,
        creates_junction: false,
    },
];

/// Decision-spacing POIs (strictly 120–220 m) along every non-vista ground route in F, G, H.
pub const FGH_DECISION_CADENCE: [RouteDecisionCadence; 17] = [
    RouteDecisionCadence {
        route_id: "F1_F2_Colonnade",
        total_length_m: 965.5,
        decision_intervals: 6,
        summary: "Colonnade bays, shuttered kiosks, and laundry detour markers",
    },
    RouteDecisionCadence {
        route_id: "F2_F3_UpperTerrace",
        total_length_m: 819.4,
        decision_intervals: 5,
        summary: "Terrace stairs, steam vents, and copy-booth signage",
    },
    RouteDecisionCadence {
        route_id: "F3_F4_NorthArc",
        total_length_m: 1931.7,
        decision_intervals: 11,
        summary: "Bath arches, covered walkways, and hearing-hall poster walls",
    },
    RouteDecisionCadence {
        route_id: "F4_F1_SouthMarket",
        total_length_m: 1384.4,
        decision_intervals: 8,
        summary: "Covered market awnings, shuttered side alleys, and civic plaza steps",
    },
    RouteDecisionCadence {
        route_id: "F1_F3_LaundryLift",
        total_length_m: 1060.4,
        decision_intervals: 6,
        summary: "Service gallery hatches, trolley alcoves, and lift call landings",
    },
    RouteDecisionCadence {
        route_id: "G1_G2_SouthStreet",
        total_length_m: 1297.8,
        decision_intervals: 8,
        summary: "Exchange alleyways, splice booths, and ringing kiosk turns",
    },
    RouteDecisionCadence {
        route_id: "G2_G3_WestStreet",
        total_length_m: 1301.6,
        decision_intervals: 8,
        summary: "Collapsed courtyard turns, fire-escape shadows, and escape arrows",
    },
    RouteDecisionCadence {
        route_id: "G3_G4_NorthStreet",
        total_length_m: 926.6,
        decision_intervals: 5,
        summary: "Overhead washing lines, insulator poles, and stairwell cut-throughs",
    },
    RouteDecisionCadence {
        route_id: "G4_G1_EastStreet",
        total_length_m: 744.7,
        decision_intervals: 4,
        summary: "Relay tenement stairwells, conduit boxes, and exchange lift signage",
    },
    RouteDecisionCadence {
        route_id: "G2_G4_CrossCourtAlley",
        total_length_m: 1271.0,
        decision_intervals: 7,
        summary: "Central ground alley under overhead balcony figure-eight span",
    },
    RouteDecisionCadence {
        route_id: "H1_H2_PaperLane",
        total_length_m: 883.5,
        decision_intervals: 5,
        summary: "Pressed-paper stacks, convoy lamps, and puddle reflections",
    },
    RouteDecisionCadence {
        route_id: "H2_H3_FoundryRoad",
        total_length_m: 1453.1,
        decision_intervals: 9,
        summary: "Roller sheds, bridge deck over underpass, cooling islands, and slag fences",
    },
    RouteDecisionCadence {
        route_id: "H3_H4_CoilService",
        total_length_m: 1069.3,
        decision_intervals: 6,
        summary: "Crane stairways, battery racks, and penstock warning beacons",
    },
    RouteDecisionCadence {
        route_id: "H4_H1_PerimeterLoop",
        total_length_m: 2593.2,
        decision_intervals: 15,
        summary: "Outer industrial fence line, drainage culverts, and convoy turnouts",
    },
    RouteDecisionCadence {
        route_id: "H1_H3_TruckUnderpass",
        total_length_m: 857.2,
        decision_intervals: 5,
        summary: "Sunken portal ramps, sodium underpass lights, and drainage grates",
    },
    RouteDecisionCadence {
        route_id: "G2_F1_HotelShutters",
        total_length_m: 1157.8,
        decision_intervals: 7,
        summary: "Cross-district hotel shutters approach and civic checkpoint signs",
    },
    RouteDecisionCadence {
        route_id: "G3_F3_WitnessRoute",
        total_length_m: 689.2,
        decision_intervals: 4,
        summary: "Witness route markers toward public baths delivery hatch",
    },
];

/// All 12 proposed first encounters across Districts F, G, and H (exact plan budgets).
pub const FGH_ENCOUNTERS: [EncounterGroupSpec; 12] = [
    // District F · Civic Steps
    EncounterGroupSpec {
        site: "F1",
        beat: "M15A",
        total_points: 4,
        cue: "key",
        counts: &[("INF01", 4)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "F2",
        beat: "M15C",
        total_points: 5,
        cue: "book",
        counts: &[("INF06", 1), ("INF01", 3)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "F3",
        beat: "M30B",
        total_points: 5,
        cue: "steam",
        counts: &[("INF06", 2), ("INF01", 1)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "F4",
        beat: "M16C",
        total_points: 6,
        cue: "feedback",
        counts: &[("INF01", 6)],
        is_side_story: false,
    },
    // District G · Crosswire
    EncounterGroupSpec {
        site: "G1",
        beat: "M14B",
        total_points: 4,
        cue: "lift_cage",
        counts: &[("INF06", 1), ("INF01", 2)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "G2",
        beat: "M14C",
        total_points: 6,
        cue: "phone_one",
        counts: &[("INF06", 2), ("INF01", 2)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "G3",
        beat: "M29C",
        total_points: 5,
        cue: "kettle",
        counts: &[("INF02", 1), ("INF01", 3)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "G4",
        beat: "M29B",
        total_points: 6,
        cue: "patch",
        counts: &[("INF10", 1), ("INF06", 1), ("INF01", 1)],
        is_side_story: false,
    },
    // District H · East Works
    EncounterGroupSpec {
        site: "H1",
        beat: "M13A",
        total_points: 5,
        cue: "crow",
        counts: &[("INF02", 1), ("INF01", 3)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "H2",
        beat: "M13C",
        total_points: 5,
        cue: "printer",
        counts: &[("INF06", 2), ("INF01", 1)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "H3",
        beat: "M27C",
        total_points: 7,
        cue: "steam",
        counts: &[("INF06", 1), ("INF04", 1), ("INF01", 1)],
        is_side_story: false,
    },
    EncounterGroupSpec {
        site: "H4",
        beat: "M26C",
        total_points: 3,
        cue: "lights",
        counts: &[("INF09", 1), ("INF01", 1)],
        is_side_story: false,
    },
];

/// All 25 vehicles across Districts F (8), G (8), and H (9 — 3 named + 6 pullout).
pub const FGH_VEHICLES: [VehiclePulloutSpec; 25] = [
    // District F · Civic Steps (named F1 taxi counted once + 7 pullout = 8)
    VehiclePulloutSpec {
        id: "VEH_F1_Taxi_Named",
        district: DistrictId::F,
        anchor: "F1",
        east_m: 3556.0,
        north_m: 2660.0,
        rot_rad: 0.35,
        glb_rel_path: "blender/exports/p6_art20_taxi.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_F1_DeliveryVan",
        district: DistrictId::F,
        anchor: "F1",
        east_m: 3512.0,
        north_m: 2692.0,
        rot_rad: 1.1,
        glb_rel_path: "blender/exports/p6_art20_delivery_van.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_F2_CarA",
        district: DistrictId::F,
        anchor: "F2",
        east_m: 2882.0,
        north_m: 3428.0,
        rot_rad: -0.4,
        glb_rel_path: "blender/exports/p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::GenericStandIn,
    },
    VehiclePulloutSpec {
        id: "VEH_F3_CarB",
        district: DistrictId::F,
        anchor: "F3",
        east_m: 3706.0,
        north_m: 3654.0,
        rot_rad: 2.1,
        glb_rel_path: "blender/exports/p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::GenericStandIn,
    },
    VehiclePulloutSpec {
        id: "VEH_F4_Ambulance",
        district: DistrictId::F,
        anchor: "F4",
        east_m: 2286.0,
        north_m: 2918.0,
        rot_rad: 0.75,
        glb_rel_path: "blender/exports/p6_art20_ambulance.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_F1_Flatbed",
        district: DistrictId::F,
        anchor: "F1",
        east_m: 3566.0,
        north_m: 2704.0,
        rot_rad: -0.8,
        glb_rel_path: "blender/exports/p6_art20_flatbed_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_F2_Salvage",
        district: DistrictId::F,
        anchor: "F2",
        east_m: 2936.0,
        north_m: 3430.0,
        rot_rad: 1.55,
        glb_rel_path: "blender/exports/p6_art20_salvage_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_F3_Jeep",
        district: DistrictId::F,
        anchor: "F3",
        east_m: 3654.0,
        north_m: 3688.0,
        rot_rad: -1.2,
        glb_rel_path: "blender/exports/p6_art20_maintenance_jeep.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    // District G · Crosswire (8 searchable pullout vehicles)
    VehiclePulloutSpec {
        id: "VEH_G1_DeliveryVan",
        district: DistrictId::G,
        anchor: "G1",
        east_m: 5708.0,
        north_m: 3036.0,
        rot_rad: 0.5,
        glb_rel_path: "blender/exports/p6_art20_delivery_van.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_G2_CarA",
        district: DistrictId::G,
        anchor: "G2",
        east_m: 4614.0,
        north_m: 2450.0,
        rot_rad: -0.35,
        glb_rel_path: "blender/exports/p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::GenericStandIn,
    },
    VehiclePulloutSpec {
        id: "VEH_G3_CarB",
        district: DistrictId::G,
        anchor: "G3",
        east_m: 4324.0,
        north_m: 3640.0,
        rot_rad: 1.4,
        glb_rel_path: "blender/exports/p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::GenericStandIn,
    },
    VehiclePulloutSpec {
        id: "VEH_G4_Taxi",
        district: DistrictId::G,
        anchor: "G4",
        east_m: 5266.0,
        north_m: 3610.0,
        rot_rad: 2.3,
        glb_rel_path: "blender/exports/p6_art20_taxi.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_G1_Ambulance",
        district: DistrictId::G,
        anchor: "G1",
        east_m: 5704.0,
        north_m: 3078.0,
        rot_rad: -1.1,
        glb_rel_path: "blender/exports/p6_art20_ambulance.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_G2_Flatbed",
        district: DistrictId::G,
        anchor: "G2",
        east_m: 4668.0,
        north_m: 2450.0,
        rot_rad: 0.9,
        glb_rel_path: "blender/exports/p6_art20_flatbed_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_G3_Salvage",
        district: DistrictId::G,
        anchor: "G3",
        east_m: 4376.0,
        north_m: 3682.0,
        rot_rad: -0.6,
        glb_rel_path: "blender/exports/p6_art20_salvage_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_G4_Jeep",
        district: DistrictId::G,
        anchor: "G4",
        east_m: 5212.0,
        north_m: 3608.0,
        rot_rad: 0.25,
        glb_rel_path: "blender/exports/p6_art20_maintenance_jeep.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    // District H · East Works (3 named + 6 pullout = 9)
    VehiclePulloutSpec {
        id: "VEH_H1_UtilityVan_Named",
        district: DistrictId::H,
        anchor: "H1",
        east_m: 6604.0,
        north_m: 2450.0,
        rot_rad: 0.15,
        glb_rel_path: "blender/exports/p6_art20_utility_van.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_H3_Flatbed_Named",
        district: DistrictId::H,
        anchor: "H3",
        east_m: 7364.0,
        north_m: 2758.0,
        rot_rad: -0.45,
        glb_rel_path: "blender/exports/p6_art20_flatbed_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_H1_Salvage_Named",
        district: DistrictId::H,
        anchor: "H1",
        east_m: 6552.0,
        north_m: 2474.0,
        rot_rad: 1.05,
        glb_rel_path: "blender/exports/p6_art20_salvage_truck.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_H1_DeliveryVan",
        district: DistrictId::H,
        anchor: "H1",
        east_m: 6606.0,
        north_m: 2486.0,
        rot_rad: -0.9,
        glb_rel_path: "blender/exports/p6_art20_delivery_van.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_H2_CarA",
        district: DistrictId::H,
        anchor: "H2",
        east_m: 6404.0,
        north_m: 3274.0,
        rot_rad: 0.65,
        glb_rel_path: "blender/exports/p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::GenericStandIn,
    },
    VehiclePulloutSpec {
        id: "VEH_H3_CarB",
        district: DistrictId::H,
        anchor: "H3",
        east_m: 7416.0,
        north_m: 2722.0,
        rot_rad: 1.85,
        glb_rel_path: "blender/exports/p6_art10_west_road_hatchback.glb",
        drivable: false,
        readiness: AssetReadiness::GenericStandIn,
    },
    VehiclePulloutSpec {
        id: "VEH_H4_Taxi",
        district: DistrictId::H,
        anchor: "H4",
        east_m: 7686.0,
        north_m: 3756.0,
        rot_rad: -0.5,
        glb_rel_path: "blender/exports/p6_art20_taxi.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_H1_Ambulance",
        district: DistrictId::H,
        anchor: "H1",
        east_m: 6554.0,
        north_m: 2434.0,
        rot_rad: 2.15,
        glb_rel_path: "blender/exports/p6_art20_ambulance.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    VehiclePulloutSpec {
        id: "VEH_H2_Jeep",
        district: DistrictId::H,
        anchor: "H2",
        east_m: 6456.0,
        north_m: 3308.0,
        rot_rad: -1.3,
        glb_rel_path: "blender/exports/p6_art20_maintenance_jeep.glb",
        drivable: false,
        readiness: AssetReadiness::RealGlbOnDisk,
    },
];

/// All 13 equipment placements across Districts F, G, and H with verified GLB readiness.
pub const FGH_EQUIPMENT: [EquipmentPlacement; 13] = [
    // District F · Civic Steps
    EquipmentPlacement {
        code: "IC13",
        item: "service rifle",
        site: "F4",
        access: "M16",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC40",
        item: "low optic",
        site: "F2",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC48",
        item: "quiet soles",
        site: "F1",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC58",
        item: "coffee",
        site: "F3",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    // District G · Crosswire
    EquipmentPlacement {
        code: "IC41",
        item: "reflector",
        site: "G2",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC55",
        item: "paint pot",
        site: "G3",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC62",
        item: "Rainline R18",
        site: "G1",
        access: "after M14 · lift cage",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    // District H · East Works
    EquipmentPlacement {
        code: "IC03",
        item: "plate",
        site: "H5",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC14",
        item: "coil carbine",
        site: "H1",
        access: "M28",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC42",
        item: "muzzle brake",
        site: "H3",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC50",
        item: "mechanic gloves",
        site: "H4",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC60",
        item: "fuel can",
        site: "H5",
        access: "local search",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
    EquipmentPlacement {
        code: "IC63",
        item: "Kiln Bell K4",
        site: "H3",
        access: "after M28 · cooled bay",
        readiness: AssetReadiness::RealGlbOnDisk,
    },
];

/// Serializable home export consumed by `build_districts_fgh_map.py`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FghHomeExport {
    pub id: String,
    pub district: String,
    pub near: String,
    pub east_m: f64,
    pub north_m: f64,
    pub phase11_anchor_mismatch: Option<String>,
    pub asset_status: AssetReadiness,
}

/// Serializable layout bundle consumed directly by `blender/scripts/phase11_map/build_districts_fgh_map.py`
/// so Rust and Blender share one exact source of truth.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FghLayoutExport {
    pub anchors: Vec<AnchorExport>,
    pub homes: Vec<FghHomeExport>,
    pub routes: Vec<RouteExport>,
    pub separated_crossings: Vec<CrossingExport>,
    pub vehicles: Vec<VehicleExport>,
    pub encounters: Vec<EncounterExport>,
    pub f4_crow_pos: (f64, f64),
    pub h1_crow_pos: (f64, f64),
    pub pa_chains: Vec<(String, String)>,
}

/// Serializable grade-separated crossing metadata.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CrossingExport {
    pub id: String,
    pub upper_route_id: String,
    pub lower_route_id: String,
    pub east_m: f64,
    pub north_m: f64,
    pub clearance_m: f64,
}

/// Builds the canonical serializable layout bundle for Blender / tooling consumption.
pub fn export_fgh_layout() -> FghLayoutExport {
    let routes: Vec<RouteExport> = FGH_ROUTES
        .iter()
        .chain(FGH_EXTRA_ROUTES.iter())
        .map(|r| RouteExport {
            id: r.id.to_owned(),
            from: r.from.to_owned(),
            to: r.to.to_owned(),
            kind: r.lane_class.kind_tag().to_owned(),
            width_m: r.lane_class.total_width_m(),
            points: r.points.to_vec(),
        })
        .collect();
    FghLayoutExport {
        anchors: FGH_PLACEMENTS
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
        homes: FGH_HOMES
            .iter()
            .map(|h| FghHomeExport {
                id: h.id.to_owned(),
                district: h.district.code().to_owned(),
                near: h.near.to_owned(),
                east_m: h.east_m,
                north_m: h.north_m,
                phase11_anchor_mismatch: h.phase11_anchor_mismatch.map(str::to_owned),
                asset_status: h.asset_status,
            })
            .collect(),
        routes,
        separated_crossings: FGH_SEPARATED_CROSSINGS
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
        vehicles: FGH_VEHICLES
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
        encounters: FGH_ENCOUNTERS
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
        f4_crow_pos: F4_CROW_POS,
        h1_crow_pos: H1_CROW_POS,
        pa_chains: FGH_PA_CHAINS
            .iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect(),
    }
}
