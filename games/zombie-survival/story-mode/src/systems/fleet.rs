//! Fleet dispatch, vehicle stats, West Road hatchback interactions, driving physics,
//! interaction verbs, and maritime/rail craft.

use crate::valley::{AnchorId, DistrictId::*};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The three recoverable drivable vehicle archetypes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrivableKind {
    Hatchback,
    UtilityVan,
    ServicePickup,
}

/// Performance, tank, and cargo specifications for drivable vehicles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VehicleStats {
    pub kind: DrivableKind,
    pub home_anchor: AnchorId,
    pub tank_units: f64,
    pub burn_per_km: f64,
    pub range_km: f64,
    pub max_speed_kmh: f64,
    pub cargo_slots: u8,
    pub portable_bench: bool,
}

pub const DRIVABLE_STATS: [VehicleStats; 3] = [
    VehicleStats {
        kind: DrivableKind::Hatchback,
        home_anchor: AnchorId::new(I, 1),
        tank_units: 12.0,
        burn_per_km: 1.0,
        range_km: 12.0,
        max_speed_kmh: 50.0,
        cargo_slots: 4,
        portable_bench: false,
    },
    VehicleStats {
        kind: DrivableKind::UtilityVan,
        home_anchor: AnchorId::new(H, 1),
        tank_units: 16.0,
        burn_per_km: 2.0,
        range_km: 8.0,
        max_speed_kmh: 42.0,
        cargo_slots: 10,
        portable_bench: true,
    },
    VehicleStats {
        kind: DrivableKind::ServicePickup,
        home_anchor: AnchorId::new(E, 1),
        tank_units: 15.0,
        burn_per_km: 1.5,
        range_km: 10.0,
        max_speed_kmh: 45.0,
        cargo_slots: 6,
        portable_bench: false,
    },
];

/// Assignment record for district vehicles and maritime/rail craft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FleetAssignment {
    pub asset: &'static str,
    pub anchor: AnchorId,
    pub drivable: bool,
    pub notes: &'static str,
}

pub const FLEET_ASSIGNMENTS: [FleetAssignment; 17] = [
    FleetAssignment {
        asset: "p6_art10_west_road_hatchback",
        anchor: AnchorId::new(I, 1),
        drivable: true,
        notes: "Stranded clinic worker hatchback at local (-59.5, 21)",
    },
    FleetAssignment {
        asset: "p6_art20_utility_van",
        anchor: AnchorId::new(H, 1),
        drivable: true,
        notes: "Drivable utility van with portable bench; parked duplicate at I4",
    },
    FleetAssignment {
        asset: "p6_art20_service_pickup",
        anchor: AnchorId::new(E, 1),
        drivable: true,
        notes: "High-clearance service pickup; survey duplicate at E2",
    },
    FleetAssignment {
        asset: "p6_art20_delivery_van",
        anchor: AnchorId::new(J, 3),
        drivable: false,
        notes: "Searchable district vehicle",
    },
    FleetAssignment {
        asset: "p6_art20_taxi",
        anchor: AnchorId::new(F, 1),
        drivable: false,
        notes: "Searchable district vehicle",
    },
    FleetAssignment {
        asset: "p6_art20_ambulance",
        anchor: AnchorId::new(C, 2),
        drivable: false,
        notes: "Searchable district vehicle",
    },
    FleetAssignment {
        asset: "p6_art20_flatbed_truck",
        anchor: AnchorId::new(H, 3),
        drivable: false,
        notes: "Searchable district vehicle",
    },
    FleetAssignment {
        asset: "p6_art20_salvage_truck",
        anchor: AnchorId::new(H, 1),
        drivable: false,
        notes: "Searchable district vehicle",
    },
    FleetAssignment {
        asset: "p6_art20_maintenance_jeep",
        anchor: AnchorId::new(B, 2),
        drivable: false,
        notes: "Searchable district vehicle",
    },
    FleetAssignment {
        asset: "p6_art20_stripped_wreck",
        anchor: AnchorId::new(K, 1),
        drivable: false,
        notes: "Immobile stripped wreck with removed wheels",
    },
    FleetAssignment {
        asset: "p6_art21_rail_coach",
        anchor: AnchorId::new(K, 2),
        drivable: false,
        notes: "Brake-car interior variant uses coach shell",
    },
    FleetAssignment {
        asset: "p6_art21_rail_service_cart",
        anchor: AnchorId::new(K, 2),
        drivable: true,
        notes: "Rail service cart on I-J-K spur",
    },
    FleetAssignment {
        asset: "p6_art21_rail_crossing_signals",
        anchor: AnchorId::new(K, 4),
        drivable: false,
        notes: "Crossing warning signals",
    },
    FleetAssignment {
        asset: "p6_art21_rowable_skiff",
        anchor: AnchorId::new(L, 1),
        drivable: true,
        notes: "Rowable skiff between L1-L4 moorings",
    },
    FleetAssignment {
        asset: "p6_art21_pontoon_mooring",
        anchor: AnchorId::new(L, 2),
        drivable: false,
        notes: "Repeated four times at L2",
    },
    FleetAssignment {
        asset: "p6_art21_grounded_tug",
        anchor: AnchorId::new(L, 3),
        drivable: false,
        notes: "Grounded tug with compass and numbered drawers",
    },
    FleetAssignment {
        asset: "C4_suspended_basket",
        anchor: AnchorId::new(C, 4),
        drivable: true,
        notes: "Suspended 3.6 x 2.4 m basket with waist rail, folding gate, eight foot stencils",
    },
];

/// Readable license/home plates tied to each vehicle's district/anchor.
pub const FLEET_PLATES: [(&str, &str); 10] = [
    ("p6_art10_west_road_hatchback", "KV-I1-01"),
    ("p6_art20_utility_van", "KV-H1-02"),
    ("p6_art20_service_pickup", "KV-E1-03"),
    ("p6_art20_delivery_van", "KV-J3-04"),
    ("p6_art20_taxi", "KV-F1-05"),
    ("p6_art20_ambulance", "KV-C2-06"),
    ("p6_art20_flatbed_truck", "KV-H3-07"),
    ("p6_art20_salvage_truck", "KV-H1-08"),
    ("p6_art20_maintenance_jeep", "KV-B2-09"),
    ("p6_art20_stripped_wreck", "KV-K1-WRK"),
];

/// Opposite landing set beyond the D skyline (contained ending set).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OppositeLandingSet {
    pub has_hut: bool,
    pub has_return_bell: bool,
    pub numbered_lamps: u8,
}

pub const D_OPPOSITE_LANDING: OppositeLandingSet = OppositeLandingSet {
    has_hut: true,
    has_return_bell: true,
    numbered_lamps: 8,
};

/// Local coordinates (meters) of the West Road clinic worker's hatchback.
pub const WEST_ROAD_HATCHBACK_LOCAL_XZ: (f64, f64) = (-59.5, 21.0);
/// Dimensions (meters) of the C4 suspended cable basket.
pub const C4_BASKET_SIZE_M: (f64, f64) = (3.6, 2.4);
/// Maximum interaction prompt distance (meters).
pub const INTERACTION_RANGE_M: f64 = 1.8;

/// Interaction verb contract (1.8 m high-contrast prompt, tap normal, hold slow/force).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InteractionVerbSpec {
    pub verb: &'static str,
    pub tap_action: &'static str,
    pub hold_alternative: &'static str,
    pub noise_preview_m: u16,
}

pub const VEHICLE_INTERACTION_VERBS: [InteractionVerbSpec; 4] = [
    InteractionVerbSpec {
        verb: "Door",
        tap_action: "Open driver door",
        hold_alternative: "Ease open quietly or kick wide",
        noise_preview_m: 12,
    },
    InteractionVerbSpec {
        verb: "Cab",
        tap_action: "Sit / flip visor / open glove box",
        hold_alternative: "Read duty card & check dash clock",
        noise_preview_m: 2,
    },
    InteractionVerbSpec {
        verb: "Hood",
        tap_action: "Prop hood / inspect condition",
        hold_alternative: "Remove or fit battery cell / repair belt",
        noise_preview_m: 6,
    },
    InteractionVerbSpec {
        verb: "Rear hatch",
        tap_action: "Open with duty key",
        hold_alternative: "Pry bent latch (breaks lock)",
        noise_preview_m: 20,
    },
];

/// Surface condition affecting braking and stopping distance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoadSurface {
    DryAsphalt,
    WetAsphalt,
    Mud,
    Flooded,
}

impl RoadSurface {
    /// Stopping distance multiplier relative to dry asphalt.
    pub fn stopping_distance_factor(self) -> f64 {
        match self {
            Self::DryAsphalt => 1.0,
            Self::WetAsphalt => 1.3,
            Self::Mud => 1.8,
            Self::Flooded => 2.2,
        }
    }
}

/// Where the single battery cell is currently installed (exclusive: PA/shutters vs car).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BatteryLocation {
    InCar,
    InShutteredPa,
    InInventory,
}

/// Reason a car fails to start (distinguished clearly in feedback).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartFailure {
    EmptyTank,
    MissingBelt,
    DeadBattery,
    MissingKey,
    EngineOverheated,
}

/// Outcome of pressing the horn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HornOutcome {
    Sounded { radius_m: u16 },
    FlatClick,
}

/// Persistent state of a physical interactive vehicle (defaulting to the West Road hatchback).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VehicleState {
    pub vehicle_id: String,
    pub door_open: bool,
    pub hood_open: bool,
    pub hatch_open: bool,
    pub hatch_latch_broken: bool,
    pub visor_photo_taken: bool,
    pub glovebox_open: bool,
    pub has_key: bool,
    pub belt_intact: bool,
    pub fuel_units: f64,
    pub battery: BatteryLocation,
    pub side_glass_intact: bool,
    pub rolled_downhill_to_stop: bool,
    pub cargo: Vec<String>,
    pub destroyed_by_explosion: bool,
    pub broken_windows: BTreeSet<String>,
    #[serde(default)]
    pub chassis_damage: f64,
    #[serde(default)]
    pub engine_heat: f64,
    #[serde(default)]
    pub charge_pct: f64,
    #[serde(default)]
    pub flat_tire_side: Option<String>,
    #[serde(default)]
    pub reverse_lamps_on: bool,
    #[serde(default)]
    pub headlights_on: bool,
    #[serde(default)]
    pub hazards_on: bool,
    #[serde(default)]
    pub wipers_on: bool,
    #[serde(default)]
    pub duty_card_read: bool,
    #[serde(default)]
    pub wedged: bool,
    #[serde(default = "default_cargo_cap")]
    pub cargo_capacity: u8,
    #[serde(default = "default_burn_per_km")]
    pub burn_per_km: f64,
    #[serde(default)]
    pub odometer_km: f64,
    #[serde(default)]
    pub last_turnout: String,
}

fn default_cargo_cap() -> u8 {
    4
}

fn default_burn_per_km() -> f64 {
    1.0
}

impl Default for VehicleState {
    fn default() -> Self {
        Self {
            vehicle_id: "I1_hatchback".into(),
            door_open: false,
            hood_open: false,
            hatch_open: false,
            hatch_latch_broken: false,
            visor_photo_taken: false,
            glovebox_open: false,
            has_key: false,
            belt_intact: true,
            fuel_units: 6.0,
            battery: BatteryLocation::InCar,
            side_glass_intact: true,
            rolled_downhill_to_stop: false,
            cargo: Vec::new(),
            destroyed_by_explosion: false,
            broken_windows: BTreeSet::new(),
            chassis_damage: 0.0,
            engine_heat: 0.0,
            charge_pct: 100.0,
            flat_tire_side: None,
            reverse_lamps_on: false,
            headlights_on: false,
            hazards_on: false,
            wipers_on: false,
            duty_card_read: false,
            wedged: false,
            cargo_capacity: 4,
            burn_per_km: 1.0,
            odometer_km: 0.0,
            last_turnout: "I1".into(),
        }
    }
}

impl VehicleState {
    /// Creates a vehicle initialized from a `DrivableKind` archetype.
    pub fn from_kind(kind: DrivableKind) -> Self {
        let stats = DRIVABLE_STATS
            .iter()
            .find(|s| s.kind == kind)
            .copied()
            .unwrap_or(DRIVABLE_STATS[0]);
        let id = match kind {
            DrivableKind::Hatchback => "I1_hatchback",
            DrivableKind::UtilityVan => "H1_utility_van",
            DrivableKind::ServicePickup => "E1_service_pickup",
        };
        Self {
            vehicle_id: id.into(),
            fuel_units: stats.tank_units,
            cargo_capacity: stats.cargo_slots,
            burn_per_km: stats.burn_per_km,
            last_turnout: format!(
                "{}{}",
                stats.home_anchor.district.code(),
                stats.home_anchor.number
            ),
            ..Self::default()
        }
    }

    /// Returns whether fast travel is permitted (never while pinned).
    pub fn fast_travel_allowed(pinned: bool) -> bool {
        !pinned
    }

    /// Pulls the battery cell out of the car to power Inez's shutters/PA.
    pub fn move_battery_to_pa(&mut self) -> bool {
        if self.battery == BatteryLocation::InCar {
            self.battery = BatteryLocation::InShutteredPa;
            self.headlights_on = false;
            self.hazards_on = false;
            self.wipers_on = false;
            true
        } else {
            false
        }
    }

    /// Fits a battery cell back into the car (removes it from PA/inventory).
    pub fn install_battery_in_car(&mut self) {
        self.battery = BatteryLocation::InCar;
        self.charge_pct = self.charge_pct.max(50.0);
    }

    /// Attempts to sound the horn. If the battery was moved to the PA, clicks once.
    pub fn press_horn(&self) -> HornOutcome {
        if self.battery == BatteryLocation::InCar {
            HornOutcome::Sounded { radius_m: 80 }
        } else {
            HornOutcome::FlatClick
        }
    }

    /// Flips visor and takes the photograph once.
    pub fn take_visor_photo(&mut self) -> bool {
        if self.visor_photo_taken {
            false
        } else {
            self.visor_photo_taken = true;
            true
        }
    }

    /// Opens glove box and reads the clinic duty card (revealing I3 address).
    pub fn open_glovebox(&mut self) {
        self.glovebox_open = true;
        self.duty_card_read = true;
    }

    /// Toggles headlights (requires battery in car).
    pub fn toggle_headlights(&mut self) -> bool {
        if self.battery != BatteryLocation::InCar {
            self.headlights_on = false;
            return false;
        }
        self.headlights_on = !self.headlights_on;
        if self.headlights_on {
            self.charge_pct = (self.charge_pct - 2.0).max(0.0);
        }
        true
    }

    /// Toggles the driver door open/closed.
    pub fn toggle_door(&mut self) -> bool {
        self.door_open = !self.door_open;
        self.door_open
    }

    /// Toggles the engine hood open/closed.
    pub fn toggle_hood(&mut self) -> bool {
        self.hood_open = !self.hood_open;
        self.hood_open
    }

    /// Toggles hazard flashers (requires battery in car).
    pub fn toggle_hazards(&mut self) -> bool {
        if self.battery != BatteryLocation::InCar {
            self.hazards_on = false;
            return false;
        }
        self.hazards_on = !self.hazards_on;
        self.hazards_on
    }

    /// Toggles windshield wipers (requires battery in car).
    pub fn toggle_wipers(&mut self) -> bool {
        if self.battery != BatteryLocation::InCar {
            self.wipers_on = false;
            return false;
        }
        self.wipers_on = !self.wipers_on;
        self.wipers_on
    }

    /// Sets or clears which side has a flat tire (steering-pull tuning left unspecified).
    pub fn set_flat_tire(&mut self, side: Option<&str>) {
        self.flat_tire_side = side.map(str::to_owned);
    }

    /// Repairs any flat tire, clearing `flat_tire_side`.
    pub fn repair_flat_tire(&mut self) -> bool {
        self.flat_tire_side.take().is_some()
    }

    /// Attempts to start the engine, returning a specific failure reason if unable.
    pub fn try_start(&self) -> Result<(), StartFailure> {
        if !self.has_key {
            return Err(StartFailure::MissingKey);
        }
        if self.battery != BatteryLocation::InCar {
            return Err(StartFailure::DeadBattery);
        }
        if !self.belt_intact {
            return Err(StartFailure::MissingBelt);
        }
        if self.fuel_units <= 0.0 {
            return Err(StartFailure::EmptyTank);
        }
        if self.engine_heat >= 100.0 {
            return Err(StartFailure::EngineOverheated);
        }
        Ok(())
    }

    /// Drives `distance_km` along `surface`, burning fuel, warming the engine, and
    /// returning the stopping distance factor (mud extends stopping distance).
    pub fn drive_km(
        &mut self,
        distance_km: f64,
        surface: RoadSurface,
    ) -> Result<f64, StartFailure> {
        self.try_start()?;
        if distance_km <= 0.0 {
            return Ok(surface.stopping_distance_factor());
        }
        let max_km = self.fuel_units / self.burn_per_km.max(0.1);
        let traveled = distance_km.min(max_km);
        self.fuel_units = (self.fuel_units - traveled * self.burn_per_km).max(0.0);
        self.odometer_km += traveled;
        self.engine_heat = (self.engine_heat + traveled * 6.0).min(100.0);
        self.reverse_lamps_on = false;
        Ok(surface.stopping_distance_factor())
    }

    /// Engages reverse gear and illuminates reverse lamps.
    pub fn set_reverse(&mut self, reversing: bool) {
        self.reverse_lamps_on = reversing && self.battery == BatteryLocation::InCar;
    }

    /// True if engine heat is high enough to emit warning smoke before failure.
    pub fn engine_smoking(&self) -> bool {
        self.engine_heat >= 75.0
    }

    /// Stores an item in vehicle cargo if within slot capacity.
    pub fn store_cargo(&mut self, item: &str) -> bool {
        if self.cargo.len() >= usize::from(self.cargo_capacity) {
            return false;
        }
        self.cargo.push(item.to_string());
        true
    }

    /// True if cargo is securely locked (broken rear hatch latch cannot secure storage).
    pub fn cargo_secured(&self) -> bool {
        !self.hatch_latch_broken
    }

    /// Recovers a genuinely wedged vehicle back to its last turnout.
    pub fn recover_to_turnout(&mut self) -> &str {
        self.wedged = false;
        self.rolled_downhill_to_stop = false;
        &self.last_turnout
    }

    /// Pries the bent rear hatch latch (carries 20 m noise; broken lock cannot secure cargo).
    pub fn pry_rear_hatch(&mut self) -> u16 {
        self.hatch_open = true;
        self.hatch_latch_broken = true;
        20
    }

    /// Breaks intact side glass once (returns true only the first time; no repeated smash reward).
    pub fn break_side_glass(&mut self, pane_id: &str) -> bool {
        self.side_glass_intact = false;
        self.broken_windows.insert(pane_id.to_string())
    }

    /// Pushes a stalled car downhill into a marked stop.
    pub fn roll_downhill(&mut self) {
        self.rolled_downhill_to_stop = true;
    }

    /// Chooses a safe exit seat/hatch when the primary door faces a wall.
    pub fn safe_exit(primary_blocked: bool, other_front_blocked: bool) -> &'static str {
        if !primary_blocked {
            "driver_door"
        } else if !other_front_blocked {
            "other_front_seat"
        } else {
            "roof_hatch"
        }
    }

    /// Collisions trade speed for damage and engine heat; vehicles never explode instantly.
    pub fn apply_collision(&mut self, speed_kmh: f64) {
        let impact = speed_kmh.max(0.0);
        self.chassis_damage = (self.chassis_damage + impact * 0.6).min(100.0);
        self.engine_heat = (self.engine_heat + impact * 0.4).min(100.0);
        self.destroyed_by_explosion = false;
    }
}

/// Multi-vehicle registry keyed by vehicle ID for district fleet persistence.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FleetRegistry {
    pub vehicles: BTreeMap<String, VehicleState>,
}

impl FleetRegistry {
    /// Initializes the three recoverable drivable vehicles.
    pub fn with_drivables() -> Self {
        let mut vehicles = BTreeMap::new();
        for kind in [
            DrivableKind::Hatchback,
            DrivableKind::UtilityVan,
            DrivableKind::ServicePickup,
        ] {
            let v = VehicleState::from_kind(kind);
            vehicles.insert(v.vehicle_id.clone(), v);
        }
        Self { vehicles }
    }

    /// Returns plate ID for an asset if assigned.
    pub fn plate_for(asset: &str) -> Option<&'static str> {
        FLEET_PLATES
            .iter()
            .find(|(id, _)| *id == asset)
            .map(|(_, plate)| *plate)
    }

    /// Returns whether an assigned asset is drivable (the K1 stripped wreck never is).
    pub fn is_drivable_asset(asset: &str) -> bool {
        FLEET_ASSIGNMENTS
            .iter()
            .find(|a| a.asset == asset)
            .is_some_and(|a| a.drivable)
    }
}
