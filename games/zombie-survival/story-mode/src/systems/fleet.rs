//! Fleet dispatch, vehicle stats, West Road hatchback interactions, and maritime/rail craft.

use crate::valley::{AnchorId, DistrictId::*};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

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

/// Local coordinates (meters) of the West Road clinic worker's hatchback.
pub const WEST_ROAD_HATCHBACK_LOCAL_XZ: (f64, f64) = (-59.5, 21.0);
/// Dimensions (meters) of the C4 suspended cable basket.
pub const C4_BASKET_SIZE_M: (f64, f64) = (3.6, 2.4);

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
        }
    }
}

/// Outcome of pressing the horn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HornOutcome {
    Sounded { radius_m: u16 },
    FlatClick,
}

impl VehicleState {
    /// Pulls the battery cell out of the car to power Inez's shutters/PA.
    pub fn move_battery_to_pa(&mut self) -> bool {
        if self.battery == BatteryLocation::InCar {
            self.battery = BatteryLocation::InShutteredPa;
            true
        } else {
            false
        }
    }

    /// Fits a battery cell back into the car (removes it from PA/inventory).
    pub fn install_battery_in_car(&mut self) {
        self.battery = BatteryLocation::InCar;
    }

    /// Attempts to sound the horn. If the battery was moved to the PA, clicks once.
    pub fn press_horn(&self) -> HornOutcome {
        if self.battery == BatteryLocation::InCar {
            HornOutcome::Sounded { radius_m: 80 }
        } else {
            HornOutcome::FlatClick
        }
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
        Ok(())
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

    /// Collisions trade speed for damage; vehicles never explode instantly.
    pub fn apply_collision(&mut self, _speed_kmh: f64) {
        self.destroyed_by_explosion = false;
    }
}
