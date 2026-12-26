//! All 72 enterable homes (A01–L06) across the 12 Karst Valley districts.

use super::DistrictId::{self, *};
use super::{AnchorId, CompassDir, KmCoord};
use super::atlas::landmark;
use serde::{Deserialize, Serialize};

/// The six modular household archetypes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HouseholdArchetype {
    TwoUpCottage,
    RailLodging,
    FloodHouse,
    WalkUpFlat,
    QuarryTerrace,
    KeeperCabin,
}

impl HouseholdArchetype {
    /// Catalog triplet prefix in P7.
    pub fn catalog_prefix(self) -> &'static str {
        match self {
            Self::TwoUpCottage => "HOME_TwoUp_Cottage",
            Self::RailLodging => "HOME_Rail_Lodging",
            Self::FloodHouse => "HOME_Flood_House",
            Self::WalkUpFlat => "HOME_WalkUp_Flat",
            Self::QuarryTerrace => "HOME_Quarry_Terrace",
            Self::KeeperCabin => "HOME_Keeper_Cabin",
        }
    }
}

/// Condition state selecting the source mesh from each catalog triplet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HomeCondition {
    Authored,
    Adapted,
    Damaged,
}

/// Shared modular clearance and furnishing specifications for enterable homes.
pub mod clearance {
    pub const SNAP_M: f64 = 0.25;
    pub const CLEAR_OPENING_M: f64 = 1.1;
    pub const CIRCULATION_M: f64 = 1.25;
    pub const EXIT_TURN_M: f64 = 1.5;
    pub const PLAYER_RADIUS_M: f64 = 0.43;
    pub const EXITS_PER_OCCUPIED_FLOOR: u8 = 2;
    pub const BED_SIZE_M: (f64, f64) = (2.0, 0.9);
    pub const TABLE_SIZE_M: (f64, f64) = (1.2, 0.7);
    pub const CHAIR_SIZE_CM: f64 = 45.0;
    pub const SHELF_INTERVAL_CM: f64 = 35.0;
    pub const EVIDENCE_TRAY_DEPTH_CM: f64 = 12.0;
}

/// Exact specification for one of the 72 enterable homes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HomeSpec {
    pub id: &'static str,
    pub district: DistrictId,
    pub near: AnchorId,
    pub household: &'static str,
    pub evidence: &'static str,
    pub interaction: &'static str,
    pub archetype: HouseholdArchetype,
    pub condition: HomeCondition,
    pub offset_dir: CompassDir,
    pub offset_m: f64,
}

impl HomeSpec {
    /// Derived valley km coordinate relative to the `near` anchor entrance.
    pub fn coord(&self) -> KmCoord {
        let lm = landmark(self.near).expect("home near anchor must exist");
        lm.coord.offset_m(self.offset_dir, self.offset_m)
    }

    /// Full P7 triplet name combining archetype and condition.
    pub fn catalog_name(&self) -> String {
        format!("{}_{:?}", self.archetype.catalog_prefix(), self.condition)
    }
}

use CompassDir::*;
use HomeCondition::*;
use HouseholdArchetype::*;

/// All 72 enterable homes (6 per district: 1 Authored, 3 Adapted, 2 Damaged).
pub const HOMES: [HomeSpec; 72] = [
    // A · Crown Mine (Quarry terrace)
    HomeSpec { id: "A01", district: A, near: AnchorId::new(A, 3), household: "Shift seamstress", evidence: "A dozen shortened sleeves hang by length. The last still has pins.", interaction: "Hang spare flag cloth between bunks and reveal the caretaker’s note about quiet hours.", archetype: QuarryTerrace, condition: Authored, offset_dir: SouthWest, offset_m: 90.0 },
    HomeSpec { id: "A02", district: A, near: AnchorId::new(A, 1), household: "Fan keeper", evidence: "Paper swallows point at a grille.", interaction: "Open a vent for direction. The draft slams an unsecured door.", archetype: QuarryTerrace, condition: Adapted, offset_dir: East, offset_m: 140.0 },
    HomeSpec { id: "A03", district: A, near: AnchorId::new(A, 2), household: "Night cook", evidence: "The last pan fits only half the stove.", interaction: "Slide it aside to find two dry rations for the gallery.", archetype: QuarryTerrace, condition: Adapted, offset_dir: South, offset_m: 110.0 },
    HomeSpec { id: "A04", district: A, near: AnchorId::new(A, 4), household: "Rock inspector", evidence: "A thumb-smoothed notebook holds limestone chips.", interaction: "Tap a hollow wall and uncover a tool niche.", archetype: QuarryTerrace, condition: Adapted, offset_dir: West, offset_m: 180.0 },
    HomeSpec { id: "A05", district: A, near: AnchorId::new(A, 3), household: "Sisters in adjoining rooms", evidence: "A clothesline of messages crosses a collapsed stair.", interaction: "Pull the line to read one last reply and recover cloth.", archetype: QuarryTerrace, condition: Damaged, offset_dir: North, offset_m: 130.0 },
    HomeSpec { id: "A06", district: A, near: AnchorId::new(A, 1), household: "Retired blaster", evidence: "Hearing defenders still warm beside a kettle.", interaction: "Cut the whistling stove before the sleepers turn.", archetype: QuarryTerrace, condition: Damaged, offset_dir: SouthEast, offset_m: 160.0 },
    // B · Pine Line (Keeper cabin)
    HomeSpec { id: "B01", district: B, near: AnchorId::new(B, 2), household: "Fire watcher", evidence: "A chair has worn a complete circle into the floor.", interaction: "Rotate to a pencilled bearing and mark a clear ridge path.", archetype: KeeperCabin, condition: Authored, offset_dir: SouthWest, offset_m: 90.0 },
    HomeSpec { id: "B02", district: B, near: AnchorId::new(B, 3), household: "Voice actor", evidence: "A blanket tent encloses a kitchen microphone.", interaction: "Duck inside to take a private radio call.", archetype: KeeperCabin, condition: Adapted, offset_dir: East, offset_m: 140.0 },
    HomeSpec { id: "B03", district: B, near: AnchorId::new(B, 1), household: "Chairlift mechanic", evidence: "A cracked chair hangs from exposed rafters.", interaction: "Lower it for a step to a high medicine cupboard.", archetype: KeeperCabin, condition: Adapted, offset_dir: South, offset_m: 110.0 },
    HomeSpec { id: "B04", district: B, near: AnchorId::new(B, 4), household: "Wildlife painter", evidence: "An unfinished canvas places a deer on the fire road.", interaction: "Swing the easel to hide the lit window.", archetype: KeeperCabin, condition: Adapted, offset_dir: West, offset_m: 180.0 },
    HomeSpec { id: "B05", district: B, near: AnchorId::new(B, 2), household: "Twin apprentices", evidence: "Two camp beds stand over one intact floor joist.", interaction: "Shift a bed to cross the rotten boards safely.", archetype: KeeperCabin, condition: Damaged, offset_dir: North, offset_m: 130.0 },
    HomeSpec { id: "B06", district: B, near: AnchorId::new(B, 3), household: "Overnight producer", evidence: "A scorched recording slate sits in an ash pan.", interaction: "Wipe the slate to reveal the studio’s alternate entry sign.", archetype: KeeperCabin, condition: Damaged, offset_dir: SouthEast, offset_m: 160.0 },
    // C · Lake Vela (Flood house)
    HomeSpec { id: "C01", district: C, near: AnchorId::new(C, 2), household: "Lakeside orderly", evidence: "Towels line the stairs above each former water level.", interaction: "Unroll a clean strip down the dry stair to guide an injured visitor.", archetype: FloodHouse, condition: Authored, offset_dir: SouthWest, offset_m: 90.0 },
    HomeSpec { id: "C02", district: C, near: AnchorId::new(C, 1), household: "Boat painter", evidence: "Sample boards float face down in the kitchen.", interaction: "Flip one for a reflective signal plate.", archetype: FloodHouse, condition: Adapted, offset_dir: East, offset_m: 140.0 },
    HomeSpec { id: "C03", district: C, near: AnchorId::new(C, 3), household: "Wedding photographer", evidence: "Prints dry along the bedroom fan cord.", interaction: "Turn off the fan before opening a fragile album for the journal.", archetype: FloodHouse, condition: Adapted, offset_dir: South, offset_m: 110.0 },
    HomeSpec { id: "C04", district: C, near: AnchorId::new(C, 4), household: "Holiday porter", evidence: "Luggage tags cover a tea chest used as a seat.", interaction: "Tilt it into position as a step onto the porch roof.", archetype: FloodHouse, condition: Adapted, offset_dir: West, offset_m: 180.0 },
    HomeSpec { id: "C05", district: C, near: AnchorId::new(C, 1), household: "Retired lifeguard", evidence: "A split paddle braces a damaged wall.", interaction: "Take the spare line without pulling the brace or use the safer balcony.", archetype: FloodHouse, condition: Damaged, offset_dir: North, offset_m: 130.0 },
    HomeSpec { id: "C06", district: C, near: AnchorId::new(C, 3), household: "Bath attendant", evidence: "A tilted bath still holds dry folded towels.", interaction: "Pull its plug to drain the entry and expose a fallen locker key.", archetype: FloodHouse, condition: Damaged, offset_dir: SouthEast, offset_m: 160.0 },
    // D · Spill Crown (Keeper cabin)
    HomeSpec { id: "D01", district: D, near: AnchorId::new(D, 1), household: "Pressure reader", evidence: "A wall of colored string connects the windows to meter sketches.", interaction: "Follow one to a blind corner that overlooks the lower floodgate.", archetype: KeeperCabin, condition: Authored, offset_dir: SouthWest, offset_m: 90.0 },
    HomeSpec { id: "D02", district: D, near: AnchorId::new(D, 3), household: "Basket operator", evidence: "The coat hook carries a homemade rope seat.", interaction: "Lower supplies through the kitchen floor instead of using the stairs.", archetype: KeeperCabin, condition: Adapted, offset_dir: East, offset_m: 140.0 },
    HomeSpec { id: "D03", district: D, near: AnchorId::new(D, 4), household: "Night announcer", evidence: "A breakfast plate sits under a stopped clock.", interaction: "Wind it for a ten-second mechanical diversion.", archetype: KeeperCabin, condition: Adapted, offset_dir: South, offset_m: 110.0 },
    HomeSpec { id: "D04", district: D, near: AnchorId::new(D, 2), household: "Gate mechanic", evidence: "Old valve wheels make a circular table.", interaction: "Unclip a spare handle to open the pantry shutter.", archetype: KeeperCabin, condition: Adapted, offset_dir: West, offset_m: 180.0 },
    HomeSpec { id: "D05", district: D, near: AnchorId::new(D, 3), household: "Window washer", evidence: "A bent scaffold crosses a broken balcony.", interaction: "Pin it to the sill and use the outside return path.", archetype: KeeperCabin, condition: Damaged, offset_dir: North, offset_m: 130.0 },
    HomeSpec { id: "D06", district: D, near: AnchorId::new(D, 1), household: "Rescue diver", evidence: "A cracked brass mask reflects the room upside down.", interaction: "Use it to inspect a blind stair without leaning over.", archetype: KeeperCabin, condition: Damaged, offset_dir: SouthEast, offset_m: 160.0 },
    // E · Chalk Step (Quarry terrace)
    HomeSpec { id: "E01", district: E, near: AnchorId::new(E, 1), household: "Quarry medic", evidence: "Every household jar bears a handwritten injury date.", interaction: "Compare the labels to find a sealed trauma pad behind a cracked jar.", archetype: QuarryTerrace, condition: Authored, offset_dir: SouthWest, offset_m: 90.0 },
    HomeSpec { id: "E02", district: E, near: AnchorId::new(E, 2), household: "Survey assistant", evidence: "Survey lines cross a family map of walking holidays.", interaction: "Stack two transparent pages to mark the shallow scree route.", archetype: QuarryTerrace, condition: Adapted, offset_dir: East, offset_m: 140.0 },
    HomeSpec { id: "E03", district: E, near: AnchorId::new(E, 4), household: "Pump crew", evidence: "A blanket plugged into a cellar seam flutters.", interaction: "Pull it to inspect the tunnel. Replace it to reduce the sound upstairs.", archetype: QuarryTerrace, condition: Adapted, offset_dir: South, offset_m: 110.0 },
    HomeSpec { id: "E04", district: E, near: AnchorId::new(E, 3), household: "Stone cutter", evidence: "A home-made chess set is missing a rook.", interaction: "Return a carved offcut to its base and open a hidden drawer.", archetype: QuarryTerrace, condition: Adapted, offset_dir: West, offset_m: 180.0 },
    HomeSpec { id: "E05", district: E, near: AnchorId::new(E, 4), household: "Roof repairer", evidence: "Rain pours through one half of a shared bed.", interaction: "Stretch a tarp to create a dry resting point.", archetype: QuarryTerrace, condition: Damaged, offset_dir: North, offset_m: 130.0 },
    HomeSpec { id: "E06", district: E, near: AnchorId::new(E, 2), household: "Kennel volunteer", evidence: "The dog flap is jammed with limestone dust.", interaction: "Clear it to see fresh tracks moving uphill.", archetype: QuarryTerrace, condition: Damaged, offset_dir: SouthEast, offset_m: 160.0 },
    // F · Civic Steps (Walk-up)
    HomeSpec { id: "F01", district: F, near: AnchorId::new(F, 1), household: "Volunteer teacher", evidence: "Children’s absent names have been replaced by drawings of their bags.", interaction: "Match an umbrella to a desk for a handwritten shelter route.", archetype: WalkUpFlat, condition: Authored, offset_dir: SouthWest, offset_m: 90.0 },
    HomeSpec { id: "F02", district: F, near: AnchorId::new(F, 4), household: "Stage carpenter", evidence: "The dining table doubles as a tiny model theatre.", interaction: "Test a working miniature stage curtain before the hearing.", archetype: WalkUpFlat, condition: Adapted, offset_dir: East, offset_m: 140.0 },
    HomeSpec { id: "F03", district: F, near: AnchorId::new(F, 2), household: "Retired clerk", evidence: "A date stamp lies in a flattened loaf.", interaction: "Check the impression against an evacuation slip.", archetype: WalkUpFlat, condition: Adapted, offset_dir: South, offset_m: 110.0 },
    HomeSpec { id: "F04", district: F, near: AnchorId::new(F, 3), household: "Sauna attendant", evidence: "A folded uniform covers a ventilation wheel.", interaction: "Turn it to clear the steam between two flats.", archetype: WalkUpFlat, condition: Adapted, offset_dir: West, offset_m: 180.0 },
    HomeSpec { id: "F05", district: F, near: AnchorId::new(F, 1), household: "Wedding tailor", evidence: "A dress form blocks a fire exit in a damaged flat.", interaction: "Roll it aside or move it to the window to cast a misleading shadow.", archetype: WalkUpFlat, condition: Damaged, offset_dir: North, offset_m: 130.0 },
    HomeSpec { id: "F06", district: F, near: AnchorId::new(F, 2), household: "Post collector", evidence: "Pigeonholes have fallen through the ceiling.", interaction: "Sort three cards to find a letter signed before the evacuation.", archetype: WalkUpFlat, condition: Damaged, offset_dir: SouthEast, offset_m: 160.0 },
    // G · Crosswire (Walk-up)
    HomeSpec { id: "G01", district: G, near: AnchorId::new(G, 3), household: "Two estranged tenants", evidence: "Two chairs face opposite sides of the same plugged vent.", interaction: "Remove the cloth and listen to both sides of S12.", archetype: WalkUpFlat, condition: Authored, offset_dir: SouthWest, offset_m: 90.0 },
    HomeSpec { id: "G02", district: G, near: AnchorId::new(G, 2), household: "Repair apprentice", evidence: "Cable offcuts are knotted into coasters.", interaction: "Unravel one for wire or leave it on the table for Min.", archetype: WalkUpFlat, condition: Adapted, offset_dir: East, offset_m: 140.0 },
    HomeSpec { id: "G03", district: G, near: AnchorId::new(G, 1), household: "Lift operator", evidence: "A row of slippers faces the lift doors.", interaction: "Jam the call button to keep the cage on this floor briefly.", archetype: WalkUpFlat, condition: Adapted, offset_dir: South, offset_m: 110.0 },
    HomeSpec { id: "G04", district: G, near: AnchorId::new(G, 4), household: "Switchboard widow", evidence: "The kitchen phone rings through a cup on a string.", interaction: "Move the cup to the far room to relocate the sound.", archetype: WalkUpFlat, condition: Adapted, offset_dir: West, offset_m: 180.0 },
    HomeSpec { id: "G05", district: G, near: AnchorId::new(G, 1), household: "Roof gardener", evidence: "Tomatoes grow through the broken roof glazing.", interaction: "Roll the tank to water them and open a crawl route.", archetype: WalkUpFlat, condition: Damaged, offset_dir: North, offset_m: 130.0 },
    HomeSpec { id: "G06", district: G, near: AnchorId::new(G, 4), household: "Late-shift journalist", evidence: "A scorched press card is pinned to the window.", interaction: "Use the readable half to identify a voice in the exchange log.", archetype: WalkUpFlat, condition: Damaged, offset_dir: SouthEast, offset_m: 160.0 },
    // H · East Works (Rail lodging)
    HomeSpec { id: "H01", district: H, near: AnchorId::new(H, 2), household: "Mill steward", evidence: "Signed wages dry over a cold iron.", interaction: "Take a rubbing of a pay envelope and give it to Vik.", archetype: RailLodging, condition: Authored, offset_dir: SouthWest, offset_m: 90.0 },
    HomeSpec { id: "H02", district: H, near: AnchorId::new(H, 3), household: "Crane operator", evidence: "A coat pocket is full of tiny paper cranes.", interaction: "Follow the paper trail to a viewing hatch over the hot floor.", archetype: RailLodging, condition: Adapted, offset_dir: East, offset_m: 140.0 },
    HomeSpec { id: "H03", district: H, near: AnchorId::new(H, 1), household: "Convoy driver", evidence: "One wall is a map made from postcards.", interaction: "Pin the dashboard chit to the route to learn an early shortcut.", archetype: RailLodging, condition: Adapted, offset_dir: South, offset_m: 110.0 },
    HomeSpec { id: "H04", district: H, near: AnchorId::new(H, 4), household: "Battery technician", evidence: "A dinner lamp runs off a charged spare.", interaction: "Take the cell or spend the night in a lit room.", archetype: RailLodging, condition: Adapted, offset_dir: West, offset_m: 180.0 },
    HomeSpec { id: "H05", district: H, near: AnchorId::new(H, 2), household: "Printer", evidence: "A fallen roller blocks the only dry mattress.", interaction: "Push it into its cradle to open a warm cot.", archetype: RailLodging, condition: Damaged, offset_dir: North, offset_m: 130.0 },
    HomeSpec { id: "H06", district: H, near: AnchorId::new(H, 3), household: "Furnace worker", evidence: "Ash coats everything except two fresh sets of boot prints.", interaction: "Follow the second pair to a clean coat under the stairs.", archetype: RailLodging, condition: Damaged, offset_dir: SouthEast, offset_m: 160.0 },
    // I · West Road (Two-up cottage)
    HomeSpec { id: "I01", district: I, near: AnchorId::new(I, 4), household: "Deni’s line cottage", evidence: "Flour on a sill, wet boots and a trip line tied to a chair.", interaction: "Disarm the kitchen bell, inspect the meter and leave via the sewing room.", archetype: TwoUpCottage, condition: Authored, offset_dir: SouthWest, offset_m: 90.0 },
    HomeSpec { id: "I02", district: I, near: AnchorId::new(I, 3), household: "Clinic driver", evidence: "The face on a visor photograph appears on a wash-day calendar.", interaction: "Match the coat from the car to its owner in S02.", archetype: TwoUpCottage, condition: Adapted, offset_dir: East, offset_m: 140.0 },
    HomeSpec { id: "I03", district: I, near: AnchorId::new(I, 2), household: "Airfield cleaner", evidence: "An entire kitchen drawer holds bent windsock clips.", interaction: "Clip up a red rag to see which way smoke will travel.", archetype: TwoUpCottage, condition: Adapted, offset_dir: South, offset_m: 110.0 },
    HomeSpec { id: "I04", district: I, near: AnchorId::new(I, 1), household: "Night nurse", evidence: "The freezer contains sealed medical jars beside melting peas.", interaction: "Recover a cold pack for the walk to the laundry.", archetype: TwoUpCottage, condition: Adapted, offset_dir: West, offset_m: 180.0 },
    HomeSpec { id: "I05", district: I, near: AnchorId::new(I, 3), household: "Plasterer", evidence: "A drainpipe has punched through the back wall.", interaction: "Fit a bucket to slow the drip and hear a hidden walker.", archetype: TwoUpCottage, condition: Damaged, offset_dir: North, offset_m: 130.0 },
    HomeSpec { id: "I06", district: I, near: AnchorId::new(I, 4), household: "Retired bus driver", evidence: "A broken front room is full of route boards.", interaction: "Shift one to expose a safe crossing behind the garden.", archetype: TwoUpCottage, condition: Damaged, offset_dir: SouthEast, offset_m: 160.0 },
    // J · Ration Row (Two-up cottage)
    HomeSpec { id: "J01", district: J, near: AnchorId::new(J, 1), household: "Baker’s upstairs flat", evidence: "A tiny bread oven feeds the adjoining kitchen through a hatch.", interaction: "Send a warm ration to the queue or use the hatch to retrieve the baker’s ledger clue.", archetype: TwoUpCottage, condition: Authored, offset_dir: SouthWest, offset_m: 90.0 },
    HomeSpec { id: "J02", district: J, near: AnchorId::new(J, 3), household: "Freezer mechanic", evidence: "A desk fan chills a row of bottled drinks.", interaction: "Take a boost or switch the fan to cover quiet movement.", archetype: TwoUpCottage, condition: Adapted, offset_dir: East, offset_m: 140.0 },
    HomeSpec { id: "J03", district: J, near: AnchorId::new(J, 2), household: "Bottle collector", evidence: "Every wall has a different color of sorted glass.", interaction: "Pull one intact bottle without disturbing the metal rack.", archetype: TwoUpCottage, condition: Adapted, offset_dir: South, offset_m: 110.0 },
    HomeSpec { id: "J04", district: J, near: AnchorId::new(J, 4), household: "Electrician", evidence: "A toy village lights up with the street circuits.", interaction: "Preview how M04 will change one street or the other.", archetype: TwoUpCottage, condition: Adapted, offset_dir: West, offset_m: 180.0 },
    HomeSpec { id: "J05", district: J, near: AnchorId::new(J, 1), household: "Market singer", evidence: "Loose awning cloth has fallen through an upstairs shop.", interaction: "Tighten a cord to make a dry entry into the arcade.", archetype: TwoUpCottage, condition: Damaged, offset_dir: North, offset_m: 130.0 },
    HomeSpec { id: "J06", district: J, near: AnchorId::new(J, 4), household: "Produce sellers", evidence: "A cracked window has been packed with orange crates.", interaction: "Lift the top crate to reveal a family evacuation arrow.", archetype: TwoUpCottage, condition: Damaged, offset_dir: SouthEast, offset_m: 160.0 },
    // K · Rail End (Rail lodging)
    HomeSpec { id: "K01", district: K, near: AnchorId::new(K, 2), household: "Brake crew", evidence: "A service uniform has two left gloves sewn into its belt.", interaction: "Trace a thumb patch to Bo and hear why he no longer wears one.", archetype: RailLodging, condition: Authored, offset_dir: SouthWest, offset_m: 90.0 },
    HomeSpec { id: "K02", district: K, near: AnchorId::new(K, 1), household: "Ticket inspector", evidence: "A paper chain stretches over the bunk beds.", interaction: "Unfold it to learn the coach numbering system.", archetype: RailLodging, condition: Adapted, offset_dir: East, offset_m: 140.0 },
    HomeSpec { id: "K03", district: K, near: AnchorId::new(K, 4), household: "Flag stitcher", evidence: "An old railway map backs the sewing table.", interaction: "Slide the lamp to locate a dry crawl path beneath the rails.", archetype: RailLodging, condition: Adapted, offset_dir: South, offset_m: 110.0 },
    HomeSpec { id: "K04", district: K, near: AnchorId::new(K, 3), household: "Porter’s family", evidence: "There are luggage scales where the bathroom mat should be.", interaction: "Weigh a pack to preview its load limit before a long escort.", archetype: RailLodging, condition: Adapted, offset_dir: West, offset_m: 180.0 },
    HomeSpec { id: "K05", district: K, near: AnchorId::new(K, 2), household: "Wagon cleaner", evidence: "A collapsing coal rack leans on the rear gate.", interaction: "Shovel a narrow opening to unlock the gate from outside.", archetype: RailLodging, condition: Damaged, offset_dir: North, offset_m: 130.0 },
    HomeSpec { id: "K06", district: K, near: AnchorId::new(K, 1), household: "Telegraph clerk", evidence: "A dead receiver clicks whenever a cart passes the damaged window.", interaction: "Jam its plate with a folded note to prevent repeated noise.", archetype: RailLodging, condition: Damaged, offset_dir: SouthEast, offset_m: 160.0 },
    // L · Reed Port (Flood house)
    HomeSpec { id: "L01", district: L, near: AnchorId::new(L, 2), household: "Dock witness", evidence: "A jacket sleeve stitched with sealing wax hangs above a tide line.", interaction: "Compare wax impressions for the packet hunt and dry a witness card.", archetype: FloodHouse, condition: Authored, offset_dir: SouthWest, offset_m: 90.0 },
    HomeSpec { id: "L02", district: L, near: AnchorId::new(L, 1), household: "Net mender", evidence: "A hairbrush is being used to space knots.", interaction: "Repair a snag to open an alternate exit onto the dock.", archetype: FloodHouse, condition: Adapted, offset_dir: East, offset_m: 140.0 },
    HomeSpec { id: "L03", district: L, near: AnchorId::new(L, 3), household: "Ship cook", evidence: "Spoons mark the water level along the kitchen skirting.", interaction: "Remove the noisiest before a wader crosses underneath.", archetype: FloodHouse, condition: Adapted, offset_dir: South, offset_m: 110.0 },
    HomeSpec { id: "L04", district: L, near: AnchorId::new(L, 4), household: "Lock assistant", evidence: "A wooden fish on a bedroom mobile points toward the sluice.", interaction: "Spin it to see its painted yellow tooth and hear the lock clue.", archetype: FloodHouse, condition: Adapted, offset_dir: West, offset_m: 180.0 },
    HomeSpec { id: "L05", district: L, near: AnchorId::new(L, 2), household: "Flood evacuees", evidence: "A bathtub is lashed into a makeshift cargo boat.", interaction: "Float a crate of blankets to the dry steps.", archetype: FloodHouse, condition: Damaged, offset_dir: North, offset_m: 130.0 },
    HomeSpec { id: "L06", district: L, near: AnchorId::new(L, 1), household: "Lantern maker", evidence: "Dented lamp shades cover a collapsed pantry window.", interaction: "Hang one over the jetty lamp to cut glare and reveal the waterline.", archetype: FloodHouse, condition: Damaged, offset_dir: SouthEast, offset_m: 160.0 },
];

/// Look up a home by postal ID (e.g., "I01").
pub fn home(id: &str) -> Option<&'static HomeSpec> {
    HOMES.iter().find(|h| h.id == id)
}

/// Returns all 6 homes belonging to a district.
pub fn homes_in_district(d: DistrictId) -> impl Iterator<Item = &'static HomeSpec> {
    HOMES.iter().filter(move |h| h.district == d)
}

/// Checks that a home clears its district outpost and parent anchor footprint by at least `min_m`.
pub fn clears_footprint(home: &HomeSpec, other: KmCoord, min_m: f64) -> bool {
    home.coord().distance_m(other) >= min_m
}
