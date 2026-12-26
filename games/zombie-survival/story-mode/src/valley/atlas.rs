//! All 12 districts (A–L), 48 numbered landmarks, and 12 outposts (A5–L5) in Karst Valley.

use super::DistrictId::{self, *};
use super::{AnchorId, CompassDir, KmCoord};

/// Metadata for a single 2 × 2 km district.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DistrictSpec {
    pub id: DistrictId,
    pub name: &'static str,
    pub refuge: AnchorId,
    /// Walking loop around anchors 1→2→3→4→1.
    pub walking_loop: [AnchorId; 4],
    /// Unlockable 1–3 shortcut link.
    pub shortcut: (AnchorId, AnchorId),
    /// Outpost anchor (always number 5).
    pub outpost: AnchorId,
}

/// Exact specification for one of the 48 primary landmark anchors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandmarkSpec {
    pub id: AnchorId,
    /// Exact P7 source object name from `P7_66_Buildings_Catalog.blend` or hero export.
    pub p7_source: &'static str,
    pub coord: KmCoord,
    pub access: &'static str,
    pub action: &'static str,
    pub find: &'static str,
    pub staging: &'static str,
    pub is_refuge: bool,
}

/// Exact specification for one of the 12 district outposts (A5–L5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OutpostSpec {
    pub id: AnchorId,
    pub parent: AnchorId,
    pub direction: CompassDir,
    pub offset_m: f64,
    pub name: &'static str,
    pub landmark: &'static str,
    pub find: &'static str,
    pub feature: &'static str,
}

impl OutpostSpec {
    /// Derived valley km coordinate from the parent anchor and compass offset.
    pub fn coord(&self) -> KmCoord {
        let parent_lm = landmark(self.parent).expect("outpost parent anchor must exist");
        parent_lm.coord.offset_m(self.direction, self.offset_m)
    }
}

/// All 12 Karst Valley districts (A–L).
pub const DISTRICTS: [DistrictSpec; 12] = [
    DistrictSpec {
        id: A,
        name: "Crown Mine",
        refuge: AnchorId::new(A, 3),
        walking_loop: [
            AnchorId::new(A, 1),
            AnchorId::new(A, 2),
            AnchorId::new(A, 3),
            AnchorId::new(A, 4),
        ],
        shortcut: (AnchorId::new(A, 1), AnchorId::new(A, 3)),
        outpost: AnchorId::new(A, 5),
    },
    DistrictSpec {
        id: B,
        name: "Pine Line",
        refuge: AnchorId::new(B, 2),
        walking_loop: [
            AnchorId::new(B, 1),
            AnchorId::new(B, 2),
            AnchorId::new(B, 3),
            AnchorId::new(B, 4),
        ],
        shortcut: (AnchorId::new(B, 1), AnchorId::new(B, 3)),
        outpost: AnchorId::new(B, 5),
    },
    DistrictSpec {
        id: C,
        name: "Lake Vela",
        refuge: AnchorId::new(C, 2),
        walking_loop: [
            AnchorId::new(C, 1),
            AnchorId::new(C, 2),
            AnchorId::new(C, 3),
            AnchorId::new(C, 4),
        ],
        shortcut: (AnchorId::new(C, 1), AnchorId::new(C, 3)),
        outpost: AnchorId::new(C, 5),
    },
    DistrictSpec {
        id: D,
        name: "Spill Crown",
        refuge: AnchorId::new(D, 1),
        walking_loop: [
            AnchorId::new(D, 1),
            AnchorId::new(D, 2),
            AnchorId::new(D, 3),
            AnchorId::new(D, 4),
        ],
        shortcut: (AnchorId::new(D, 1), AnchorId::new(D, 3)),
        outpost: AnchorId::new(D, 5),
    },
    DistrictSpec {
        id: E,
        name: "Chalk Step",
        refuge: AnchorId::new(E, 1),
        walking_loop: [
            AnchorId::new(E, 1),
            AnchorId::new(E, 2),
            AnchorId::new(E, 3),
            AnchorId::new(E, 4),
        ],
        shortcut: (AnchorId::new(E, 1), AnchorId::new(E, 3)),
        outpost: AnchorId::new(E, 5),
    },
    DistrictSpec {
        id: F,
        name: "Civic Steps",
        refuge: AnchorId::new(F, 1),
        walking_loop: [
            AnchorId::new(F, 1),
            AnchorId::new(F, 2),
            AnchorId::new(F, 3),
            AnchorId::new(F, 4),
        ],
        shortcut: (AnchorId::new(F, 1), AnchorId::new(F, 3)),
        outpost: AnchorId::new(F, 5),
    },
    DistrictSpec {
        id: G,
        name: "Crosswire",
        refuge: AnchorId::new(G, 2),
        walking_loop: [
            AnchorId::new(G, 1),
            AnchorId::new(G, 2),
            AnchorId::new(G, 3),
            AnchorId::new(G, 4),
        ],
        shortcut: (AnchorId::new(G, 1), AnchorId::new(G, 3)),
        outpost: AnchorId::new(G, 5),
    },
    DistrictSpec {
        id: H,
        name: "East Works",
        refuge: AnchorId::new(H, 1),
        walking_loop: [
            AnchorId::new(H, 1),
            AnchorId::new(H, 2),
            AnchorId::new(H, 3),
            AnchorId::new(H, 4),
        ],
        shortcut: (AnchorId::new(H, 1), AnchorId::new(H, 3)),
        outpost: AnchorId::new(H, 5),
    },
    DistrictSpec {
        id: I,
        name: "West Road",
        refuge: AnchorId::new(I, 1),
        walking_loop: [
            AnchorId::new(I, 1),
            AnchorId::new(I, 2),
            AnchorId::new(I, 3),
            AnchorId::new(I, 4),
        ],
        shortcut: (AnchorId::new(I, 1), AnchorId::new(I, 3)),
        outpost: AnchorId::new(I, 5),
    },
    DistrictSpec {
        id: J,
        name: "Ration Row",
        refuge: AnchorId::new(J, 1),
        walking_loop: [
            AnchorId::new(J, 1),
            AnchorId::new(J, 2),
            AnchorId::new(J, 3),
            AnchorId::new(J, 4),
        ],
        shortcut: (AnchorId::new(J, 1), AnchorId::new(J, 3)),
        outpost: AnchorId::new(J, 5),
    },
    DistrictSpec {
        id: K,
        name: "Rail End",
        refuge: AnchorId::new(K, 2),
        walking_loop: [
            AnchorId::new(K, 1),
            AnchorId::new(K, 2),
            AnchorId::new(K, 3),
            AnchorId::new(K, 4),
        ],
        shortcut: (AnchorId::new(K, 1), AnchorId::new(K, 3)),
        outpost: AnchorId::new(K, 5),
    },
    DistrictSpec {
        id: L,
        name: "Reed Port",
        refuge: AnchorId::new(L, 2),
        walking_loop: [
            AnchorId::new(L, 1),
            AnchorId::new(L, 2),
            AnchorId::new(L, 3),
            AnchorId::new(L, 4),
        ],
        shortcut: (AnchorId::new(L, 1), AnchorId::new(L, 3)),
        outpost: AnchorId::new(L, 5),
    },
];

/// All 48 numbered landmarks (A1–L4) with exact coordinates and P7 source names.
#[expect(
    clippy::approx_constant,
    reason = "E2 is 3.14 km north on the authored map"
)]
pub const LANDMARKS: [LandmarkSpec; 48] = [
    // A · Crown Mine | refuge A3
    LandmarkSpec {
        id: AnchorId::new(A, 1),
        p7_source: "BLDG_A1_Extractor_stairs",
        coord: KmCoord {
            east: 0.55,
            north: 4.31,
        },
        access: "Rock stair or fan duct",
        action: "Read airflow ribbons",
        find: "Filter",
        staging: "Hang three frayed ribbons over fan throat. Pivot grate inward. White dust reveals overhead clinger.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(A, 2),
        p7_source: "BLDG_A2_Gallery_grille",
        coord: KmCoord {
            east: 1.23,
            north: 4.60,
        },
        access: "Mess hall or supply slot",
        action: "Pass a token through",
        find: "Ration",
        staging: "Waist-height brass slot through black grille. Finger clearance both sides. Rear mess light frames Ana.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(A, 3),
        p7_source: "BLDG_A3_Ridge_shelter",
        coord: KmCoord {
            east: 0.92,
            north: 5.28,
        },
        access: "Freight lift or ladder",
        action: "Count the beds",
        find: "Wrap",
        staging: "Tier bunks around central lift, stripe freight edge. Clear a 24-bed annex behind flag curtains.",
        is_refuge: true,
    },
    LandmarkSpec {
        id: AnchorId::new(A, 4),
        p7_source: "BLDG_A4_Listening_post",
        coord: KmCoord {
            east: 1.69,
            north: 5.54,
        },
        access: "Ice path or service cabin",
        action: "Trace an echo",
        find: "Cell",
        staging: "Low roof catches snow. Isolate short caster and chalk scuff from writing desk. Open downhill hatch.",
        is_refuge: false,
    },
    // B · Pine Line | refuge B2
    LandmarkSpec {
        id: AnchorId::new(B, 1),
        p7_source: "BLDG_B1_Chair_station",
        coord: KmCoord {
            east: 2.25,
            north: 5.31,
        },
        access: "Loading bay or chair line",
        action: "Balance the chair",
        find: "Wire",
        staging: "Number paired chairs, suspended boot rack and a brass level. Make chair platform a separate moving deck.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(B, 2),
        p7_source: "BLDG_B2_Lookout",
        coord: KmCoord {
            east: 2.60,
            north: 4.54,
        },
        access: "Fire stairs or pine shelf",
        action: "Check a signal flag",
        find: "Bolt bundle",
        staging: "Wrap fire stairs around red beacon. Three vane pivots above a glass map case. Bare pine shelf below.",
        is_refuge: true,
    },
    LandmarkSpec {
        id: AnchorId::new(B, 3),
        p7_source: "BLDG_B3_Radio_studio",
        coord: KmCoord {
            east: 3.16,
            north: 5.57,
        },
        access: "Glass hall or sound booth",
        action: "Splice an order",
        find: "Tape copy",
        staging: "Forked pine framed twice in angled glass. Separate reel spindles, splice lever and lamp behind frosted window.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(B, 4),
        p7_source: "BLDG_B4_Firebreak",
        coord: KmCoord {
            east: 3.70,
            north: 4.72,
        },
        access: "Shed ramp or fallen tower",
        action: "Turn three horns",
        find: "Flare",
        staging: "Three turntable horns above a scorched bowl. Flat rear inspection plates cast long shadows. Peelable bark at ramp.",
        is_refuge: false,
    },
    // C · Lake Vela | refuge C2
    LandmarkSpec {
        id: AnchorId::new(C, 1),
        p7_source: "BLDG_C1_Resort_gate",
        coord: KmCoord {
            east: 4.31,
            north: 4.55,
        },
        access: "Lake tram or hotel ramp",
        action: "Mark the high flood line",
        find: "Cloth",
        staging: "Blue flood ticks climb gate pillar. String canceled luggage tags across low entry. Roof flags mark high path.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(C, 2),
        p7_source: "BLDG_C2_Lake_infirmary",
        coord: KmCoord {
            east: 4.64,
            north: 5.30,
        },
        access: "Roof or luggage hoist",
        action: "Lift medicine boxes",
        find: "Medkit",
        staging: "Divide linen beds from loading edge by a glass wall. Trolley handle flips, loose room digit rotates.",
        is_refuge: true,
    },
    LandmarkSpec {
        id: AnchorId::new(C, 3),
        p7_source: "BLDG_C3_Drowned_hotel",
        coord: KmCoord {
            east: 5.30,
            north: 5.02,
        },
        access: "Pool balcony or kitchens",
        action: "Drain the pool",
        find: "Filter",
        staging: "Build pool as empty tiled shell with stepped rim, twin intakes, high kitchen pass and movable water plane.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(C, 4),
        p7_source: "BLDG_C4_Cable_landing",
        coord: KmCoord {
            east: 5.74,
            north: 5.61,
        },
        access: "Promenade or service rail",
        action: "Lift a ballast car",
        find: "Brace",
        staging: "Yellow cable stripe crosses passenger rail. Eight footprint pairs, ballast carriage, folding guard and load pointer.",
        is_refuge: false,
    },
    // D · Spill Crown | refuge D1
    LandmarkSpec {
        id: AnchorId::new(D, 1),
        p7_source: "BLDG_D1_Crest_house",
        coord: KmCoord {
            east: 6.33,
            north: 5.32,
        },
        access: "Footbridge or ridge path",
        action: "Signal the departure",
        find: "Plate",
        staging: "Frame far ridge in square window. Eight test drums in two fours. Hang separate brass return bell over platform.",
        is_refuge: true,
    },
    LandmarkSpec {
        id: AnchorId::new(D, 2),
        p7_source: "BLDG_D2_Counterweight_hall",
        coord: KmCoord {
            east: 7.14,
            north: 5.65,
        },
        access: "Gallery or catwalk",
        action: "Lock a moving arm",
        find: "Scrap",
        staging: "Expose weight runway behind mesh, keep inspection flags legible from both levels. Pin housing opens at rest.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(D, 3),
        p7_source: "BLDG_D3_Penstock_stairs",
        coord: KmCoord {
            east: 7.61,
            north: 4.42,
        },
        access: "Stairs or basket",
        action: "Measure the load",
        find: "Cell",
        staging: "One hollow tread above a brass plaque, basket with folding lip. Dry bypass under overhead pressure pipes.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(D, 4),
        p7_source: "BLDG_D4_Master_relay",
        coord: KmCoord {
            east: 6.62,
            north: 4.65,
        },
        access: "Valve arch or dry trench",
        action: "Stop Lev’s voice",
        find: "Patch record",
        staging: "Fan three grated lanes around a relay cabinet. One thick lead reaches a hand-height patch bay. Leave room for Choir.",
        is_refuge: false,
    },
    // E · Chalk Step | refuge E1
    LandmarkSpec {
        id: AnchorId::new(E, 1),
        p7_source: "BLDG_E1_Spoil_camp",
        coord: KmCoord {
            east: 0.67,
            north: 2.46,
        },
        access: "Trail or chalk ramp",
        action: "Open the bypass",
        find: "Water",
        staging: "Windbreak of old road signs. Blue bowl and rescue lead beside canvas survey table. Keep bypass visible through tent.",
        is_refuge: true,
    },
    LandmarkSpec {
        id: AnchorId::new(E, 2),
        p7_source: "BLDG_E2_Survey_rim",
        coord: KmCoord {
            east: 1.41,
            north: 3.14,
        },
        access: "Pines or cradle rail",
        action: "Align a mirror",
        find: "Lens case",
        staging: "Pivot silver mirror on twin axes. Two sight stakes, split rock and pale crescent. Shield glint from noon washout.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(E, 3),
        p7_source: "BLDG_E3_White_pit",
        coord: KmCoord {
            east: 1.67,
            north: 2.42,
        },
        access: "Cradle or scree",
        action: "Balance ballast",
        find: "Scrap",
        staging: "Chalk-white chute frames two bins and a sliding grille. Loop whistle cord on dark cleat. Return ladder in shadow.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(E, 4),
        p7_source: "BLDG_E4_Sump_shaft",
        coord: KmCoord {
            east: 0.51,
            north: 3.68,
        },
        access: "Pump walk or drain",
        action: "Route water pulses",
        find: "Resin",
        staging: "Stripe two handwheels differently. Frog on wet wall. Animate water bands down shaft to reveal yellow footholds.",
        is_refuge: false,
    },
    // F · Civic Steps | refuge F1
    LandmarkSpec {
        id: AnchorId::new(F, 1),
        p7_source: "BLDG_F1_Shelter_hotel",
        coord: KmCoord {
            east: 3.54,
            north: 2.68,
        },
        access: "Courtyard or laundry",
        action: "Read numbered hooks",
        find: "Ration",
        staging: "Number 48 hooks in six groups. Laundry hatch frames a trolley passage. One strip of fresh unpainted wall beyond.",
        is_refuge: true,
    },
    LandmarkSpec {
        id: AnchorId::new(F, 2),
        p7_source: "BLDG_F2_Registry",
        coord: KmCoord {
            east: 2.91,
            north: 3.41,
        },
        access: "Lobby or dumbwaiter",
        action: "Dispute a tag",
        find: "Seal",
        staging: "Queue rails reverse into a sorting desk. Twin tag trays and chained seal under green lamp. Service hatch at rear.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(F, 3),
        p7_source: "BLDG_F3_Public_baths",
        coord: KmCoord {
            east: 3.68,
            north: 3.67,
        },
        access: "Skylight or deliveries",
        action: "Vent the steam",
        find: "Wrap",
        staging: "Steam curtains between waist-high tile dividers. Brass vent rods and a dry chair. Light ceiling exit through haze.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(F, 4),
        p7_source: "BLDG_F4_Hearing_hall",
        coord: KmCoord {
            east: 2.31,
            north: 2.94,
        },
        access: "Stage door or stalls",
        action: "Break the sound loop",
        find: "Ammo",
        staging: "Horseshoe stalls around removable lectern. Hinged seat B12. Hang acoustic curtains clear of two aisle exits.",
        is_refuge: false,
    },
    // G · Crosswire | refuge G2
    LandmarkSpec {
        id: AnchorId::new(G, 1),
        p7_source: "BLDG_G1_Exchange_lift",
        coord: KmCoord {
            east: 5.68,
            north: 3.05,
        },
        access: "Roof or cage",
        action: "Call a floor",
        find: "Wire",
        staging: "Cage with perforated floor, mechanical floor drum and counterlamp. Align at every sill before gates open.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(G, 2),
        p7_source: "BLDG_G2_Phone_bank",
        coord: KmCoord {
            east: 4.64,
            north: 2.47,
        },
        access: "Cable alley or foyer",
        action: "Match three callers",
        find: "Cell",
        staging: "Three numbered cords cross an operator shelf. Privacy screen blocks notes. Give each line a distinct plug profile.",
        is_refuge: true,
    },
    LandmarkSpec {
        id: AnchorId::new(G, 3),
        p7_source: "BLDG_G3_Balcony_flats",
        coord: KmCoord {
            east: 4.35,
            north: 3.66,
        },
        access: "Fire escape or kitchen",
        action: "Hang a listening line",
        find: "Cloth",
        staging: "Open kitchen hatch to fire stair. Sag washing line between two anchor eyes. Leave painted escape arrows below.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(G, 4),
        p7_source: "BLDG_G4_Relay_tenement",
        coord: KmCoord {
            east: 5.24,
            north: 3.59,
        },
        access: "Roof gap or stairwell",
        action: "Intercept a promise",
        find: "Boost",
        staging: "Chip one ceramic insulator. Loose receiver against a dented cradle. Trace scrape through balcony door to rear stair.",
        is_refuge: false,
    },
    // H · East Works | refuge H1
    LandmarkSpec {
        id: AnchorId::new(H, 1),
        p7_source: "BLDG_H1_Convoy_gate",
        coord: KmCoord {
            east: 6.58,
            north: 2.46,
        },
        access: "Truck line or underpass",
        action: "Read a lamp number",
        find: "Ammo",
        staging: "Offset trucks into a gate. One lamp number reflects in a puddle. Place pedestrian bypass behind inspection booth.",
        is_refuge: true,
    },
    LandmarkSpec {
        id: AnchorId::new(H, 2),
        p7_source: "BLDG_H2_Paper_press",
        coord: KmCoord {
            east: 6.43,
            north: 3.29,
        },
        access: "Roller deck or office",
        action: "Copy a seal",
        find: "Resin",
        staging: "Raised roller bed with side wheel, paper catch tray and mirrored stamp. Show stopped state with falling red pennant.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(H, 3),
        p7_source: "BLDG_H3_Casting_floor",
        coord: KmCoord {
            east: 7.39,
            north: 2.74,
        },
        access: "Crane stair or bays",
        action: "Cool an apron",
        find: "Plate",
        staging: "Two dark casting channels, an apron cooling rack and crane shadow. Pivot overhead hook away from stair on clear.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(H, 4),
        p7_source: "BLDG_H4_Coil_store",
        coord: KmCoord {
            east: 7.66,
            north: 3.74,
        },
        access: "Loft or penstock",
        action: "Exchange a battery",
        find: "Cell",
        staging: "Raised battery cradles with painted empty silhouettes. Cable tray drops to penstock. Isolate exchange lever.",
        is_refuge: false,
    },
    // I · West Road | refuge I1
    LandmarkSpec {
        id: AnchorId::new(I, 1),
        p7_source: "BLDG_I1_West_Road_clinic",
        coord: KmCoord {
            east: 0.959,
            north: 0.959,
        },
        access: "North or south door",
        action: "Pass the case",
        find: "Medkit",
        staging: "Keep both clinic doors. Tray beneath shutter, cup cord, numbered bands and pharmacy slot on opposite approach.",
        is_refuge: true,
    },
    LandmarkSpec {
        id: AnchorId::new(I, 2),
        p7_source: "BLDG_I2_Sector_07_pad",
        coord: KmCoord {
            east: 1.00,
            north: 1.00,
        },
        access: "West or east gap",
        action: "Wind the phone",
        find: "Pack",
        staging: "Retain painted H and three sight lanes. Field phone handle and folding cot behind low jersey barrier.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(I, 3),
        p7_source: "BLDG_I3_Blue_laundry",
        coord: KmCoord {
            east: 0.48,
            north: 1.53,
        },
        access: "Garden or attic",
        action: "Change the feed",
        find: "Cloth",
        staging: "Three linked laundry drums, colored feed cord, icebox and an attic skylight over a sloping garden shed.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(I, 4),
        p7_source: "BLDG_I4_Line_cottages",
        coord: KmCoord {
            east: 1.69,
            north: 1.40,
        },
        access: "Porch or cellar",
        action: "Trace the PA",
        find: "Wire",
        staging: "Porch meter and cellar lead converge at patched wall. Copper thread on sewing table points upstairs.",
        is_refuge: false,
    },
    // J · Ration Row | refuge J1
    LandmarkSpec {
        id: AnchorId::new(J, 1),
        p7_source: "BLDG_J1_Ration_hall",
        coord: KmCoord {
            east: 2.36,
            north: 1.19,
        },
        access: "Awnings or queue",
        action: "Sort date stamps",
        find: "Ration",
        staging: "Orange awnings show through flour haze. Separate date wheels, bread drawer and two queue gates.",
        is_refuge: true,
    },
    LandmarkSpec {
        id: AnchorId::new(J, 2),
        p7_source: "BLDG_J2_Tin_alley",
        coord: KmCoord {
            east: 2.88,
            north: 0.44,
        },
        access: "Tunnel or arcade",
        action: "Tap a pipe",
        find: "Scrap",
        staging: "Pin a loose gutter above coal chute. Cut a reachable elbow. Sorted bottle bin at arcade ladder foot.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(J, 3),
        p7_source: "BLDG_J3_Cold_store",
        coord: KmCoord {
            east: 3.23,
            north: 1.56,
        },
        access: "Roof or storeroom",
        action: "Start the freezer",
        find: "Boost",
        staging: "Frosted doors hide a blue pilot light. Slide crate between freezer bays. Hand release on both faces.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(J, 4),
        p7_source: "BLDG_J4_Transformer_row",
        coord: KmCoord {
            east: 3.70,
            north: 0.88,
        },
        access: "Attics or court",
        action: "Choose a live feed",
        find: "Cell",
        staging: "Expose two feed paddles under separate ceramic symbols. Link attics by removable plank above cart lane.",
        is_refuge: false,
    },
    // K · Rail End | refuge K2
    LandmarkSpec {
        id: AnchorId::new(K, 1),
        p7_source: "BLDG_K1_Ticket_office",
        coord: KmCoord {
            east: 4.30,
            north: 0.68,
        },
        access: "Chute or street",
        action: "Unlock the window",
        find: "Flare",
        staging: "Hinged ticket pane faces two approach lanes. Place card punch on tether. Hide coal chute behind schedule board.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(K, 2),
        p7_source: "BLDG_K2_Coach_shed",
        coord: KmCoord {
            east: 4.89,
            north: 1.19,
        },
        access: "Apron or undercarriage",
        action: "Release a brake",
        find: "Ammo",
        staging: "Mark 48 coach seats as six bays of eight. Brake car sight window looks into occupied mechanism space.",
        is_refuge: true,
    },
    LandmarkSpec {
        id: AnchorId::new(K, 3),
        p7_source: "BLDG_K3_Baggage_room",
        coord: KmCoord {
            east: 5.22,
            north: 1.66,
        },
        access: "Carousel or back alley",
        action: "Copy the roster",
        find: "Pack",
        staging: "Carousel bends around a copy desk. Dotted spur switch and a low lost-property drawer beneath red suitcase.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(K, 4),
        p7_source: "BLDG_K4_Dispatch_perch",
        coord: KmCoord {
            east: 5.63,
            north: 0.94,
        },
        access: "Tracks or bridge",
        action: "Set the points",
        find: "Stun",
        staging: "Elevate sight booth over both points. Twin striped stops, crawl gap, opposite signal levers and rehearsal board.",
        is_refuge: false,
    },
    // L · Reed Port | refuge L2
    LandmarkSpec {
        id: AnchorId::new(L, 1),
        p7_source: "BLDG_L1_Boathouse",
        coord: KmCoord {
            east: 6.22,
            north: 0.95,
        },
        access: "Siding or reed walk",
        action: "Launch a skiff",
        find: "Resin",
        staging: "Skiff rolls on sloped timber rails. Knot board and chipped oars face reed walk. Moor empty hull for joke.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(L, 2),
        p7_source: "BLDG_L2_Ferry_market",
        coord: KmCoord {
            east: 6.85,
            north: 1.50,
        },
        access: "Fish gate or pontoon",
        action: "Set two moorings",
        find: "Water",
        staging: "Three pontoons form a broken rectangle around fish stalls. White rings, slack floats and ladders at corners.",
        is_refuge: true,
    },
    LandmarkSpec {
        id: AnchorId::new(L, 3),
        p7_source: "BLDG_L3_Grounded_boat",
        coord: KmCoord {
            east: 7.39,
            north: 0.56,
        },
        access: "Hatch or cabin",
        action: "Inspect the hold",
        find: "Smoke",
        staging: "Heel tug toward sandbar. Open skylight over compass and numbered drawers. Leave twin passages around mast.",
        is_refuge: false,
    },
    LandmarkSpec {
        id: AnchorId::new(L, 4),
        p7_source: "BLDG_L4_Eel_lock",
        coord: KmCoord {
            east: 7.71,
            north: 1.28,
        },
        access: "Rack or lock wall",
        action: "Read the tide",
        find: "Filter",
        staging: "Yellow teeth on tide dial, pivoting rack and dry locker. Retract water from plank before inviting crossing.",
        is_refuge: false,
    },
];

/// All 12 district outposts (A5–L5), each two adjacent 4 m bays with a rear gap and one cabinet.
pub const OUTPOSTS: [OutpostSpec; 12] = [
    OutpostSpec {
        id: AnchorId::new(A, 5),
        parent: AnchorId::new(A, 1),
        direction: CompassDir::East,
        offset_m: 180.0,
        name: "Fan hut",
        landmark: "ribbon windsock",
        find: "spare filter",
        feature: "fan duct",
    },
    OutpostSpec {
        id: AnchorId::new(B, 5),
        parent: AnchorId::new(B, 2),
        direction: CompassDir::South,
        offset_m: 160.0,
        name: "Needle hut",
        landmark: "broken vane",
        find: "bolts",
        feature: "pine shelf",
    },
    OutpostSpec {
        id: AnchorId::new(C, 5),
        parent: AnchorId::new(C, 1),
        direction: CompassDir::West,
        offset_m: 130.0,
        name: "Lost luggage",
        landmark: "red parasol",
        find: "dry wrap",
        feature: "tram stairs",
    },
    OutpostSpec {
        id: AnchorId::new(D, 5),
        parent: AnchorId::new(D, 3),
        direction: CompassDir::West,
        offset_m: 190.0,
        name: "Gauge shed",
        landmark: "black float",
        find: "spare battery",
        feature: "trench",
    },
    OutpostSpec {
        id: AnchorId::new(E, 5),
        parent: AnchorId::new(E, 3),
        direction: CompassDir::North,
        offset_m: 150.0,
        name: "Lime weighbridge",
        landmark: "yellow scale",
        find: "chalk",
        feature: "scree",
    },
    OutpostSpec {
        id: AnchorId::new(F, 5),
        parent: AnchorId::new(F, 2),
        direction: CompassDir::South,
        offset_m: 170.0,
        name: "Copy booth",
        landmark: "violet stamp flag",
        find: "blank tags",
        feature: "laundry court",
    },
    OutpostSpec {
        id: AnchorId::new(G, 5),
        parent: AnchorId::new(G, 1),
        direction: CompassDir::West,
        offset_m: 140.0,
        name: "Splice kiosk",
        landmark: "hanging blue loop",
        find: "wire",
        feature: "cage stairs",
    },
    OutpostSpec {
        id: AnchorId::new(H, 5),
        parent: AnchorId::new(H, 1),
        direction: CompassDir::North,
        offset_m: 120.0,
        name: "Tire bay",
        landmark: "red jack",
        find: "plate",
        feature: "truck gap",
    },
    OutpostSpec {
        id: AnchorId::new(I, 5),
        parent: AnchorId::new(I, 3),
        direction: CompassDir::East,
        offset_m: 180.0,
        name: "Garden pump",
        landmark: "white sheets",
        find: "flask tap",
        feature: "drain",
    },
    OutpostSpec {
        id: AnchorId::new(J, 5),
        parent: AnchorId::new(J, 3),
        direction: CompassDir::East,
        offset_m: 165.0,
        name: "Milk stop",
        landmark: "striped churn",
        find: "ration",
        feature: "rear awning",
    },
    OutpostSpec {
        id: AnchorId::new(K, 5),
        parent: AnchorId::new(K, 2),
        direction: CompassDir::South,
        offset_m: 140.0,
        name: "Signal hut",
        landmark: "crossed boards",
        find: "smoke",
        feature: "bridge",
    },
    OutpostSpec {
        id: AnchorId::new(L, 5),
        parent: AnchorId::new(L, 2),
        direction: CompassDir::West,
        offset_m: 175.0,
        name: "Bait shop",
        landmark: "cork crown",
        find: "filter",
        feature: "plank walk",
    },
];

/// Look up a district spec by ID.
pub fn district(id: DistrictId) -> &'static DistrictSpec {
    &DISTRICTS[DistrictId::ALL.iter().position(|&d| d == id).unwrap()]
}

/// Look up a landmark spec by anchor ID.
pub fn landmark(id: AnchorId) -> Option<&'static LandmarkSpec> {
    LANDMARKS.iter().find(|l| l.id == id)
}

/// Look up an outpost spec by anchor ID.
pub fn outpost(id: AnchorId) -> Option<&'static OutpostSpec> {
    OUTPOSTS.iter().find(|o| o.id == id)
}

/// Modular kit and control-height rules shared across atlas buildings.
pub mod modular_rules {
    pub const WALL_GRID_M: f64 = 4.0;
    pub const STAIR_FLIGHT_M: f64 = 3.0;
    pub const CONTROL_HEIGHT_MIN_M: f64 = 0.85;
    pub const CONTROL_HEIGHT_MAX_M: f64 = 1.25;
    pub const TURNING_SPACE_M: f64 = 1.5;
    pub const RAISED_SYMBOL_CM: f64 = 4.0;
    pub const DECISION_SPACING_MIN_M: f64 = 120.0;
    pub const DECISION_SPACING_MAX_M: f64 = 220.0;
}
