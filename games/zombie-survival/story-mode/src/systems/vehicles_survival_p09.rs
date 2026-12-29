//! Phase 09 · Vehicles and survival (`095`–`103` and `114`–`124`).
//!
//! Deterministic 60 Hz simulation contracts for vehicle art validation, driving physics,
//! surface response, threshold damage, swept entry/exit, audio telemetry, lighting state,
//! continuous vehicle-infected impacts, interruptible maintenance, unified inventory ledger,
//! seeded container looting, atomic crafting, wound treatment, optional hunger/thirst profile,
//! closed economy, stealth perception, safe houses, wildlife habitats, equipment progression,
//! and difficulty tiers.
//!
//! #![forbid(unsafe_code)] — pure Rust, zero external dependencies beyond workspace crates.

use crate::systems::fleet::{DRIVABLE_STATS, DrivableKind, RoadSurface};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const TICK_HZ: f64 = 60.0;
pub const DT: f64 = 1.0 / TICK_HZ;

// ============================================================================
// 095 · Vehicle art validation (cabin, gauges, wheel pivots, mirrors, seat cam)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VehicleArtSpec {
    pub kind: DrivableKind,
    pub wheel_offsets_m: [(f64, f64, f64); 4],
    pub expected_wheel_offsets_m: [(f64, f64, f64); 4],
    pub has_cabin: bool,
    pub has_gauges: bool,
    pub has_mirrors: bool,
    pub seat_camera_eye_m: (f64, f64, f64),
    pub max_wheel_error_m: f64,
}

impl VehicleArtSpec {
    pub fn max_observed_wheel_offset_m(&self) -> f64 {
        self.wheel_offsets_m
            .iter()
            .zip(self.expected_wheel_offsets_m.iter())
            .map(|(a, b)| {
                let dx = a.0 - b.0;
                let dy = a.1 - b.1;
                let dz = a.2 - b.2;
                (dx * dx + dy * dy + dz * dz).sqrt()
            })
            .fold(0.0_f64, f64::max)
    }

    pub fn is_valid(&self) -> bool {
        self.has_cabin
            && self.has_gauges
            && self.has_mirrors
            && self.seat_camera_eye_m.1 > 0.7
            && self.seat_camera_eye_m.1 < 2.2
            && self.max_observed_wheel_offset_m() <= self.max_wheel_error_m
    }
}

pub const VEHICLE_ART_SPECS: [VehicleArtSpec; 3] = [
    VehicleArtSpec {
        kind: DrivableKind::Hatchback,
        wheel_offsets_m: [
            (-0.78, 0.31, 1.25),
            (0.78, 0.31, 1.25),
            (-0.78, 0.31, -1.25),
            (0.78, 0.31, -1.25),
        ],
        expected_wheel_offsets_m: [
            (-0.78, 0.31, 1.25),
            (0.78, 0.31, 1.25),
            (-0.78, 0.31, -1.25),
            (0.78, 0.31, -1.25),
        ],
        has_cabin: true,
        has_gauges: true,
        has_mirrors: true,
        seat_camera_eye_m: (-0.36, 1.18, 0.15),
        max_wheel_error_m: 0.02,
    },
    VehicleArtSpec {
        kind: DrivableKind::UtilityVan,
        wheel_offsets_m: [
            (-0.88, 0.36, 1.60),
            (0.88, 0.36, 1.60),
            (-0.88, 0.36, -1.60),
            (0.88, 0.36, -1.60),
        ],
        expected_wheel_offsets_m: [
            (-0.88, 0.36, 1.60),
            (0.88, 0.36, 1.60),
            (-0.88, 0.36, -1.60),
            (0.88, 0.36, -1.60),
        ],
        has_cabin: true,
        has_gauges: true,
        has_mirrors: true,
        seat_camera_eye_m: (-0.42, 1.56, 0.55),
        max_wheel_error_m: 0.02,
    },
    VehicleArtSpec {
        kind: DrivableKind::ServicePickup,
        wheel_offsets_m: [
            (-0.86, 0.39, 1.52),
            (0.86, 0.39, 1.52),
            (-0.86, 0.39, -1.52),
            (0.86, 0.39, -1.52),
        ],
        expected_wheel_offsets_m: [
            (-0.86, 0.39, 1.52),
            (0.86, 0.39, 1.52),
            (-0.86, 0.39, -1.52),
            (0.86, 0.39, -1.52),
        ],
        has_cabin: true,
        has_gauges: true,
        has_mirrors: true,
        seat_camera_eye_m: (-0.42, 1.48, 0.32),
        max_wheel_error_m: 0.02,
    },
];

// ============================================================================
// 096 · Driving physics & 097 · Terrain response
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExtendedSurface {
    DryAsphalt,
    WetAsphalt,
    Gravel,
    Mud,
    Water,
}

impl ExtendedSurface {
    pub fn from_road_surface(s: RoadSurface) -> Self {
        match s {
            RoadSurface::DryAsphalt => Self::DryAsphalt,
            RoadSurface::WetAsphalt => Self::WetAsphalt,
            RoadSurface::Mud => Self::Mud,
            RoadSurface::Flooded => Self::Water,
        }
    }

    pub fn friction_mu(self) -> f64 {
        match self {
            Self::DryAsphalt => 0.90,
            Self::WetAsphalt => 0.70,
            Self::Gravel => 0.62,
            Self::Mud => 0.45,
            Self::Water => 0.38,
        }
    }

    pub fn rolling_drag(self) -> f64 {
        match self {
            Self::DryAsphalt => 0.14,
            Self::WetAsphalt => 0.18,
            Self::Gravel => 0.28,
            Self::Mud => 0.55,
            Self::Water => 0.75,
        }
    }

    pub fn sink_m(self) -> f64 {
        match self {
            Self::DryAsphalt | Self::WetAsphalt => 0.0,
            Self::Gravel => 0.02,
            Self::Mud => 0.08,
            Self::Water => 0.14,
        }
    }

    /// Expected braking distance multiplier relative to DryAsphalt (including rolling drag).
    pub fn braking_ratio(self) -> f64 {
        let base_decel = 8.2 + Self::DryAsphalt.rolling_drag();
        let surf_decel = 8.2 * (self.friction_mu() / 0.90) + self.rolling_drag();
        base_decel / surf_decel
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrivingTuning {
    pub kind: DrivableKind,
    pub mass_kg: f64,
    pub peak_accel_mps2: f64,
    pub brake_decel_mps2: f64,
    pub max_steer_rad: f64,
    pub wheelbase_m: f64,
    pub max_speed_mps: f64,
    /// Gear shift speed thresholds (m/s).
    pub gear_speeds_mps: [f64; 4],
}

impl DrivingTuning {
    pub fn for_kind(kind: DrivableKind) -> Self {
        let stats = DRIVABLE_STATS
            .iter()
            .find(|s| s.kind == kind)
            .copied()
            .unwrap_or(DRIVABLE_STATS[0]);
        let max_speed_mps = stats.max_speed_kmh / 3.6;
        match kind {
            DrivableKind::Hatchback => Self {
                kind,
                mass_kg: 1180.0,
                peak_accel_mps2: 2.85,
                brake_decel_mps2: 8.2,
                max_steer_rad: 0.56,
                wheelbase_m: 2.50,
                max_speed_mps,
                gear_speeds_mps: [4.0, 8.0, 11.5, max_speed_mps],
            },
            DrivableKind::UtilityVan => Self {
                kind,
                mass_kg: 2150.0,
                peak_accel_mps2: 2.05,
                brake_decel_mps2: 7.4,
                max_steer_rad: 0.50,
                wheelbase_m: 3.20,
                max_speed_mps,
                gear_speeds_mps: [3.2, 6.2, 9.2, max_speed_mps],
            },
            DrivableKind::ServicePickup => Self {
                kind,
                mass_kg: 1840.0,
                peak_accel_mps2: 2.40,
                brake_decel_mps2: 7.8,
                max_steer_rad: 0.52,
                wheelbase_m: 3.04,
                max_speed_mps,
                gear_speeds_mps: [3.5, 7.0, 10.2, max_speed_mps],
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DrivingInput {
    pub throttle: f64,
    pub brake: f64,
    pub steer: f64,
    pub reverse: bool,
    pub left_indicator: bool,
    pub right_indicator: bool,
    pub headlights: bool,
    pub high_beam: bool,
    pub hazards: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrivingBody {
    pub kind: DrivableKind,
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub speed_mps: f64,
    pub gear: u8,
    pub rpm: f64,
    pub weight_transfer_pitch: f64,
    pub suspension_compression: f64,
    pub damage_handling_scale: f64,
    pub engine_power_scale: f64,
}

impl DrivingBody {
    pub fn new(kind: DrivableKind, x: f64, z: f64) -> Self {
        Self {
            kind,
            x,
            z,
            yaw: 0.0,
            speed_mps: 0.0,
            gear: 1,
            rpm: 850.0,
            weight_transfer_pitch: 0.0,
            suspension_compression: 0.0,
            damage_handling_scale: 1.0,
            engine_power_scale: 1.0,
        }
    }

    pub fn speed_kmh(&self) -> f64 {
        self.speed_mps.abs() * 3.6
    }

    /// Advances exactly one 60 Hz deterministic simulation tick.
    pub fn step(&mut self, input: DrivingInput, surface: ExtendedSurface) {
        let tuning = DrivingTuning::for_kind(self.kind);
        let throttle = input.throttle.clamp(0.0, 1.0);
        let brake = input.brake.clamp(0.0, 1.0);
        let steer = input.steer.clamp(-1.0, 1.0) * self.damage_handling_scale.clamp(0.35, 1.0);
        let mu = surface.friction_mu();
        let drag = surface.rolling_drag();

        let prev_speed = self.speed_mps;
        let drive_dir = if input.reverse { -1.0 } else { 1.0 };
        let drive_accel =
            drive_dir * throttle * tuning.peak_accel_mps2 * self.engine_power_scale * (mu / 0.90);
        let brake_decel = brake * tuning.brake_decel_mps2 * (mu / 0.90);

        let mut next = self.speed_mps + drive_accel * DT;
        // Rolling drag always opposes motion.
        let drag_step = (drag + 0.002 * next * next) * DT;
        if next.abs() <= drag_step {
            next = 0.0;
        } else {
            next -= drag_step * next.signum();
        }
        // Service brakes.
        if brake_decel > 0.0 {
            let b_step = brake_decel * DT;
            if next.abs() <= b_step {
                next = 0.0;
            } else {
                next -= b_step * next.signum();
            }
        }

        let max_fwd = tuning.max_speed_mps * self.engine_power_scale.clamp(0.25, 1.0);
        let max_rev = max_fwd * 0.35;
        self.speed_mps = next.clamp(-max_rev, max_fwd);

        // Bicycle model steering.
        let steer_angle = steer * tuning.max_steer_rad;
        if self.speed_mps.abs() > 0.05 {
            self.yaw += (self.speed_mps / tuning.wheelbase_m) * steer_angle.tan() * DT;
        }
        self.x += self.yaw.sin() * self.speed_mps * DT;
        self.z += self.yaw.cos() * self.speed_mps * DT;

        let accel_eff = (self.speed_mps - prev_speed) / DT;
        self.weight_transfer_pitch = (-accel_eff * 0.012).clamp(-0.08, 0.08);
        self.suspension_compression = surface.sink_m();

        let abs_v = self.speed_mps.abs();
        let new_gear = if input.reverse && self.speed_mps <= 0.05 {
            0
        } else if abs_v < tuning.gear_speeds_mps[0] {
            1
        } else if abs_v < tuning.gear_speeds_mps[1] {
            2
        } else if abs_v < tuning.gear_speeds_mps[2] {
            3
        } else {
            4
        };
        self.gear = new_gear;
        let band_max = match new_gear {
            0 => tuning.gear_speeds_mps[0].max(1.0),
            1 => tuning.gear_speeds_mps[0],
            2 => tuning.gear_speeds_mps[1],
            3 => tuning.gear_speeds_mps[2],
            _ => tuning.gear_speeds_mps[3],
        };
        let ratio = (abs_v / band_max.max(0.5)).clamp(0.0, 1.0);
        self.rpm = 850.0 + ratio * 4200.0 + throttle * 450.0;
    }
}

// ============================================================================
// 098 · Vehicle damage thresholds
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DamageTier {
    Intact,
    Dented,
    CrackedGlass,
    SmokingEngine,
    Disabled,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VehicleDamageState {
    pub energy_kj: f64,
    pub panel_damage_pct: f64,
    pub glass_cracked: bool,
    pub engine_damage_pct: f64,
    pub handling_damage_pct: f64,
}

impl Default for VehicleDamageState {
    fn default() -> Self {
        Self {
            energy_kj: 0.0,
            panel_damage_pct: 0.0,
            glass_cracked: false,
            engine_damage_pct: 0.0,
            handling_damage_pct: 0.0,
        }
    }
}

impl VehicleDamageState {
    pub fn apply_impact_kj(&mut self, kj: f64) {
        if !kj.is_finite() || kj <= 0.0 {
            return;
        }
        self.energy_kj += kj;
        self.panel_damage_pct = (self.panel_damage_pct + kj * 1.4).min(100.0);
        if self.energy_kj >= 22.0 {
            self.glass_cracked = true;
        }
        if self.energy_kj >= 35.0 {
            self.engine_damage_pct = ((self.energy_kj - 25.0) * 1.35).min(100.0);
        }
        self.handling_damage_pct = (self.panel_damage_pct * 0.55).min(70.0);
    }

    pub fn tier(&self) -> DamageTier {
        if self.engine_damage_pct >= 95.0 {
            DamageTier::Disabled
        } else if self.engine_damage_pct >= 45.0 {
            DamageTier::SmokingEngine
        } else if self.glass_cracked {
            DamageTier::CrackedGlass
        } else if self.panel_damage_pct >= 12.0 {
            DamageTier::Dented
        } else {
            DamageTier::Intact
        }
    }

    pub fn handling_scale(&self) -> f64 {
        (1.0 - self.handling_damage_pct * 0.008).clamp(0.4, 1.0)
    }

    pub fn engine_power_scale(&self) -> f64 {
        if self.engine_damage_pct >= 95.0 {
            0.0
        } else {
            (1.0 - self.engine_damage_pct * 0.006).clamp(0.35, 1.0)
        }
    }
}

// ============================================================================
// 099 · Entry and exit seat reservation & swept clearance
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitSlot {
    DriverDoor,
    PassengerDoor,
    RearHatch,
    HoldSeat,
}

#[derive(Clone, Debug, Default)]
pub struct SeatReservation {
    pub occupant_id: Option<String>,
}

impl SeatReservation {
    pub fn try_enter(&mut self, actor_id: &str) -> bool {
        if self.occupant_id.is_some() {
            return false;
        }
        self.occupant_id = Some(actor_id.to_string());
        true
    }

    pub fn try_exit(
        &mut self,
        actor_id: &str,
        driver_clear: bool,
        passenger_clear: bool,
        rear_clear: bool,
    ) -> ExitSlot {
        if self.occupant_id.as_deref() != Some(actor_id) {
            return ExitSlot::HoldSeat;
        }
        let slot = if driver_clear {
            ExitSlot::DriverDoor
        } else if passenger_clear {
            ExitSlot::PassengerDoor
        } else if rear_clear {
            ExitSlot::RearHatch
        } else {
            ExitSlot::HoldSeat
        };
        if slot != ExitSlot::HoldSeat {
            self.occupant_id = None;
        }
        slot
    }
}

// ============================================================================
// 100 · Vehicle sound telemetry smoothing
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VehicleAudioTelemetry {
    pub smoothed_rpm: f64,
    pub last_gear: u8,
    pub load_01: f64,
    pub tyre_slip_01: f64,
    pub crossfade_ticks_remaining: u8,
}

impl Default for VehicleAudioTelemetry {
    fn default() -> Self {
        Self {
            smoothed_rpm: 850.0,
            last_gear: 1,
            load_01: 0.0,
            tyre_slip_01: 0.0,
            crossfade_ticks_remaining: 0,
        }
    }
}

impl VehicleAudioTelemetry {
    /// Updates audio layer telemetry; converges within 6 ticks (100 ms at 60 Hz).
    pub fn update(&mut self, target_rpm: f64, gear: u8, throttle: f64, slip: f64) {
        if gear != self.last_gear {
            self.last_gear = gear;
            self.crossfade_ticks_remaining = 6;
        } else if self.crossfade_ticks_remaining > 0 {
            self.crossfade_ticks_remaining -= 1;
        }
        let alpha = 0.45;
        self.smoothed_rpm += (target_rpm.clamp(700.0, 6500.0) - self.smoothed_rpm) * alpha;
        self.load_01 = throttle.clamp(0.0, 1.0);
        self.tyre_slip_01 = slip.clamp(0.0, 1.0);
    }
}

// ============================================================================
// 101 · Vehicle lighting derived strictly from vehicle state
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VehicleLightState {
    pub headlamps: bool,
    pub high_beam: bool,
    pub brake_lights: bool,
    pub reverse_lights: bool,
    pub left_indicator: bool,
    pub right_indicator: bool,
    pub dashboard_lit: bool,
}

pub fn derive_vehicle_lights(
    battery_present: bool,
    engine_on: bool,
    input: DrivingInput,
    speed_mps: f64,
) -> VehicleLightState {
    if !battery_present {
        return VehicleLightState {
            headlamps: false,
            high_beam: false,
            brake_lights: false,
            reverse_lights: false,
            left_indicator: false,
            right_indicator: false,
            dashboard_lit: false,
        };
    }
    VehicleLightState {
        headlamps: input.headlights,
        high_beam: input.headlights && input.high_beam,
        brake_lights: input.brake > 0.05,
        reverse_lights: input.reverse && speed_mps <= 0.05,
        left_indicator: input.left_indicator || input.hazards,
        right_indicator: input.right_indicator || input.hazards,
        dashboard_lit: engine_on || input.headlights,
    }
}

// ============================================================================
// 102 · Continuous vehicle-infected impacts with deduplicated contact IDs
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImpactOutcome {
    pub contact_id: u64,
    pub target_id: u64,
    pub damage: f64,
    pub impulse_ns: f64,
    pub new_vehicle_speed_mps: f64,
}

#[derive(Clone, Debug, Default)]
pub struct VehicleImpactTracker {
    seen_contacts: BTreeSet<u64>,
}

impl VehicleImpactTracker {
    /// Sweeps vehicle capsule segment from `(x0, z0)` to `(x1, z1)` against a circular target.
    #[allow(clippy::too_many_arguments)]
    pub fn sweep_contact(
        &mut self,
        contact_id: u64,
        target_id: u64,
        x0: f64,
        z0: f64,
        x1: f64,
        z1: f64,
        tx: f64,
        tz: f64,
        combined_radius_m: f64,
        vehicle_mass_kg: f64,
        vehicle_speed_mps: f64,
    ) -> Option<ImpactOutcome> {
        if self.seen_contacts.contains(&contact_id) {
            return None;
        }
        let dx = x1 - x0;
        let dz = z1 - z0;
        let len_sq = dx * dx + dz * dz;
        let t = if len_sq <= 1e-12 {
            0.0
        } else {
            (((tx - x0) * dx + (tz - z0) * dz) / len_sq).clamp(0.0, 1.0)
        };
        let cx = x0 + dx * t;
        let cz = z0 + dz * t;
        let dist = (tx - cx).hypot(tz - cz);
        if dist > combined_radius_m {
            return None;
        }
        self.seen_contacts.insert(contact_id);
        let speed = vehicle_speed_mps.abs();
        let target_mass = 78.0;
        let impulse = speed * target_mass * 1.15;
        let speed_loss = (impulse / vehicle_mass_kg.max(100.0)).min(speed * 0.5);
        let new_speed = (speed - speed_loss) * vehicle_speed_mps.signum();
        let damage = (speed * 14.0).clamp(0.0, 260.0);
        Some(ImpactOutcome {
            contact_id,
            target_id,
            damage,
            impulse_ns: impulse,
            new_vehicle_speed_mps: new_speed,
        })
    }

    pub fn clear_contact(&mut self, contact_id: u64) {
        self.seen_contacts.remove(&contact_id);
    }
}

// ============================================================================
// 103 · Maintenance (fuel transfer, parts, duration, interruption)
// ============================================================================

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MaintenanceState {
    pub spare_parts: u32,
    pub fuel_can_units: f64,
    pub tank_units: f64,
    pub tank_capacity: f64,
    pub condition_pct: f64,
    pub active_repair_ticks: Option<u32>,
    pub repair_duration_ticks: u32,
    pub reserved_parts: u32,
}

impl MaintenanceState {
    pub fn new(spare_parts: u32, fuel_can_units: f64, tank_units: f64, condition_pct: f64) -> Self {
        Self {
            spare_parts,
            fuel_can_units,
            tank_units,
            tank_capacity: 12.0,
            condition_pct: condition_pct.clamp(0.0, 100.0),
            active_repair_ticks: None,
            repair_duration_ticks: 180,
            reserved_parts: 0,
        }
    }

    pub fn begin_repair(&mut self, parts_cost: u32) -> bool {
        if self.active_repair_ticks.is_some() || self.spare_parts < parts_cost {
            return false;
        }
        self.spare_parts -= parts_cost;
        self.reserved_parts = parts_cost;
        self.active_repair_ticks = Some(0);
        true
    }

    pub fn cancel_repair(&mut self) -> bool {
        if self.active_repair_ticks.is_none() {
            return false;
        }
        self.spare_parts += self.reserved_parts;
        self.reserved_parts = 0;
        self.active_repair_ticks = None;
        true
    }

    /// Returns `true` on the exact commit tick when parts spend and repair completes.
    pub fn tick_repair(&mut self, restore_pct: f64) -> bool {
        let Some(elapsed) = self.active_repair_ticks else {
            return false;
        };
        let next = elapsed + 1;
        if next >= self.repair_duration_ticks {
            self.active_repair_ticks = None;
            self.reserved_parts = 0;
            self.condition_pct = (self.condition_pct + restore_pct.max(0.0)).min(100.0);
            true
        } else {
            self.active_repair_ticks = Some(next);
            false
        }
    }

    pub fn transfer_fuel(&mut self, amount: f64) -> f64 {
        if !amount.is_finite() || amount <= 0.0 {
            return 0.0;
        }
        let room = (self.tank_capacity - self.tank_units).max(0.0);
        let moved = amount.min(self.fuel_can_units).min(room);
        self.fuel_can_units -= moved;
        self.tank_units += moved;
        moved
    }
}

// ============================================================================
// 114 · Unified Inventory Ledger
// ============================================================================

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InventorySlot {
    pub item_id: String,
    pub count: u32,
    pub unit_weight_kg: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InventoryLedger {
    pub max_slots: usize,
    pub max_weight_kg: f64,
    pub slots: Vec<InventorySlot>,
    pub quick_bar: [Option<String>; 4],
}

impl InventoryLedger {
    pub fn new(max_slots: usize, max_weight_kg: f64) -> Self {
        Self {
            max_slots,
            max_weight_kg,
            slots: Vec::new(),
            quick_bar: [None, None, None, None],
        }
    }

    pub fn total_weight_kg(&self) -> f64 {
        self.slots
            .iter()
            .map(|s| s.unit_weight_kg * f64::from(s.count))
            .sum()
    }

    pub fn total_count(&self, item_id: &str) -> u32 {
        self.slots
            .iter()
            .filter(|s| s.item_id == item_id)
            .map(|s| s.count)
            .sum()
    }

    pub fn add(&mut self, item_id: &str, count: u32, unit_weight_kg: f64) -> bool {
        if count == 0 || !unit_weight_kg.is_finite() || unit_weight_kg < 0.0 {
            return false;
        }
        if self.total_weight_kg() + unit_weight_kg * f64::from(count) > self.max_weight_kg + 1e-9 {
            return false;
        }
        if let Some(existing) = self.slots.iter_mut().find(|s| s.item_id == item_id) {
            existing.count += count;
            return true;
        }
        if self.slots.len() >= self.max_slots {
            return false;
        }
        self.slots.push(InventorySlot {
            item_id: item_id.to_string(),
            count,
            unit_weight_kg,
        });
        true
    }

    pub fn remove(&mut self, item_id: &str, count: u32) -> bool {
        if count == 0 || self.total_count(item_id) < count {
            return false;
        }
        let mut remaining = count;
        for slot in &mut self.slots {
            if slot.item_id == item_id && remaining > 0 {
                let take = slot.count.min(remaining);
                slot.count -= take;
                remaining -= take;
            }
        }
        self.slots.retain(|s| s.count > 0);
        true
    }

    pub fn split_slot(&mut self, index: usize, split_count: u32) -> bool {
        if self.slots.len() >= self.max_slots {
            return false;
        }
        let Some(slot) = self.slots.get_mut(index) else {
            return false;
        };
        if split_count == 0 || split_count >= slot.count {
            return false;
        }
        let item_id = slot.item_id.clone();
        let w = slot.unit_weight_kg;
        slot.count -= split_count;
        self.slots.push(InventorySlot {
            item_id,
            count: split_count,
            unit_weight_kg: w,
        });
        true
    }

    pub fn move_slot(&mut self, from: usize, to: usize) -> bool {
        if from >= self.slots.len() || to >= self.slots.len() {
            return false;
        }
        self.slots.swap(from, to);
        true
    }
}

// ============================================================================
// 115 · Seeded Container Looting
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LootContainer {
    pub container_id: String,
    pub seed: u64,
    pub opened: bool,
    pub items: BTreeMap<String, u32>,
}

impl LootContainer {
    pub fn seeded(container_id: &str, seed: u64) -> Self {
        let mut h = seed;
        for b in container_id.bytes() {
            h = h
                .wrapping_mul(6364136223846793005)
                .wrapping_add(u64::from(b));
        }
        let mut items = BTreeMap::new();
        let bandages = ((h >> 8) % 3) as u32 + 1;
        let scrap = ((h >> 16) % 5) as u32 + 1;
        items.insert("bandage".to_string(), bandages);
        items.insert("scrap".to_string(), scrap);
        Self {
            container_id: container_id.to_string(),
            seed,
            opened: false,
            items,
        }
    }

    pub fn take(&mut self, item_id: &str, qty: u32) -> u32 {
        self.opened = true;
        let Some(avail) = self.items.get_mut(item_id) else {
            return 0;
        };
        let taken = (*avail).min(qty);
        *avail -= taken;
        if *avail == 0 {
            self.items.remove(item_id);
        }
        taken
    }
}

// ============================================================================
// 116 · Atomic Crafting with reservations & rollback
// ============================================================================

#[derive(Clone, Debug, PartialEq)]
pub struct CraftingRecipe {
    pub id: &'static str,
    pub requires_bench: bool,
    pub required_tool: Option<&'static str>,
    pub ingredients: &'static [(&'static str, u32)],
    pub output_item: &'static str,
    pub output_count: u32,
    pub output_weight_kg: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CraftReservation {
    pub recipe_id: String,
    pub reserved: Vec<(String, u32, f64)>,
}

pub fn begin_craft(
    inv: &mut InventoryLedger,
    recipe: &CraftingRecipe,
    at_bench: bool,
    tools: &BTreeSet<String>,
) -> Result<CraftReservation, &'static str> {
    if recipe.requires_bench && !at_bench {
        return Err("bench_required");
    }
    if let Some(tool) = recipe.required_tool
        && !tools.contains(tool)
    {
        return Err("tool_required");
    }
    for (item, qty) in recipe.ingredients {
        if inv.total_count(item) < *qty {
            return Err("missing_ingredient");
        }
    }
    let mut reserved: Vec<(String, u32, f64)> = Vec::new();
    for (item, qty) in recipe.ingredients {
        let w = inv
            .slots
            .iter()
            .find(|s| s.item_id == *item)
            .map_or(0.1, |s| s.unit_weight_kg);
        if !inv.remove(item, *qty) {
            for (r_item, r_qty, r_w) in reserved {
                inv.add(&r_item, r_qty, r_w);
            }
            return Err("reserve_failed");
        }
        reserved.push(((*item).to_string(), *qty, w));
    }
    Ok(CraftReservation {
        recipe_id: recipe.id.to_string(),
        reserved,
    })
}

pub fn cancel_craft(inv: &mut InventoryLedger, res: CraftReservation) {
    for (item, qty, w) in res.reserved {
        inv.add(&item, qty, w);
    }
}

pub fn commit_craft(
    inv: &mut InventoryLedger,
    recipe: &CraftingRecipe,
    res: CraftReservation,
) -> bool {
    if inv.add(
        recipe.output_item,
        recipe.output_count,
        recipe.output_weight_kg,
    ) {
        true
    } else {
        cancel_craft(inv, res);
        false
    }
}

// ============================================================================
// 117 · Health & Wound Treatment Matrix
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WoundKind {
    Abrasion,
    DeepCut,
    Sprain,
    Fracture,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TreatmentKind {
    Bandage,
    Tourniquet,
    Splint,
    Painkiller,
}

pub fn treatment_effect(wound: WoundKind, treatment: TreatmentKind) -> (bool, f64, u32) {
    match (wound, treatment) {
        (WoundKind::Abrasion, TreatmentKind::Bandage) => (true, 22.0, 120),
        (WoundKind::DeepCut, TreatmentKind::Tourniquet) => (true, 35.0, 180),
        (WoundKind::Sprain, TreatmentKind::Painkiller) => (true, 18.0, 90),
        (WoundKind::Fracture, TreatmentKind::Splint) => (true, 25.0, 240),
        // Wrong treatments are rejected cleanly and never consumed silently.
        _ => (false, 0.0, 0),
    }
}

// ============================================================================
// 118 · Optional Hunger & Thirst Survival Profile
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SurvivalProfile {
    pub enabled: bool,
    pub hunger: f64,
    pub thirst: f64,
    pub rest: f64,
    pub hunger_drain_per_day: f64,
    pub thirst_drain_per_day: f64,
    pub rest_drain_per_day: f64,
}

impl Default for SurvivalProfile {
    fn default() -> Self {
        Self {
            enabled: false,
            hunger: 100.0,
            thirst: 100.0,
            rest: 100.0,
            hunger_drain_per_day: 45.0,
            thirst_drain_per_day: 65.0,
            rest_drain_per_day: 35.0,
        }
    }
}

impl SurvivalProfile {
    pub fn step_day_fraction(&mut self, day_fraction: f64) {
        if !self.enabled || !day_fraction.is_finite() || day_fraction <= 0.0 {
            return;
        }
        self.hunger = (self.hunger - self.hunger_drain_per_day * day_fraction).clamp(0.0, 100.0);
        self.thirst = (self.thirst - self.thirst_drain_per_day * day_fraction).clamp(0.0, 100.0);
        self.rest = (self.rest - self.rest_drain_per_day * day_fraction).clamp(0.0, 100.0);
    }
}

// ============================================================================
// 119 · Closed Economy & Trade Ledger
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EconomyLedger {
    pub player_tickets: u32,
    pub vendor_tickets: u32,
    pub player_stock: BTreeMap<String, u32>,
    pub vendor_stock: BTreeMap<String, u32>,
}

impl EconomyLedger {
    /// Buy price is always strictly >= sell price so round-trips yield zero unintended profit.
    pub fn buy_price(base: u32) -> u32 {
        base.max(2)
    }

    pub fn sell_price(base: u32) -> u32 {
        ((f64::from(base.max(2))) * 0.7).floor() as u32
    }

    pub fn buy(&mut self, item: &str, qty: u32, base_price: u32) -> bool {
        let cost = Self::buy_price(base_price).saturating_mul(qty);
        let avail = self.vendor_stock.get(item).copied().unwrap_or(0);
        if qty == 0 || avail < qty || self.player_tickets < cost {
            return false;
        }
        self.player_tickets -= cost;
        self.vendor_tickets += cost;
        *self.vendor_stock.entry(item.to_string()).or_insert(0) -= qty;
        *self.player_stock.entry(item.to_string()).or_insert(0) += qty;
        true
    }

    pub fn sell(&mut self, item: &str, qty: u32, base_price: u32) -> bool {
        let payout = Self::sell_price(base_price).saturating_mul(qty);
        let avail = self.player_stock.get(item).copied().unwrap_or(0);
        if qty == 0 || avail < qty || self.vendor_tickets < payout {
            return false;
        }
        self.player_tickets += payout;
        self.vendor_tickets -= payout;
        *self.player_stock.entry(item.to_string()).or_insert(0) -= qty;
        *self.vendor_stock.entry(item.to_string()).or_insert(0) += qty;
        true
    }
}

// ============================================================================
// 120 · Stealth Perception Model
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StealthSample {
    pub distance_m: f64,
    pub crouched: bool,
    pub light_01: f64,
    pub cover_01: f64,
    pub noise_db: f64,
}

pub fn stealth_detection_rate(sample: StealthSample) -> f64 {
    let stance = if sample.crouched { 0.48 } else { 1.0 };
    let vis = sample.light_01.clamp(0.1, 1.0) * (1.0 - sample.cover_01.clamp(0.0, 0.85));
    let dist_factor = (1.0 / (sample.distance_m.max(1.0) * 0.14 + 0.5)).min(1.5);
    let noise_factor = ((sample.noise_db - 20.0).max(0.0) / 50.0).clamp(0.0, 1.4);
    (stance * vis * dist_factor + noise_factor * 0.55).max(0.0)
}

// ============================================================================
// 121 · Safe Houses
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SafeHouseState {
    pub refuge_id: String,
    pub security_level: u8,
    pub storage: BTreeMap<String, u32>,
    pub upgrades: BTreeSet<String>,
}

impl SafeHouseState {
    pub fn can_rest(&self, in_pursuit: bool) -> bool {
        !in_pursuit
    }

    pub fn try_rest(&self, in_pursuit: bool) -> Result<&'static str, &'static str> {
        if in_pursuit {
            Err("unsafe_during_pursuit")
        } else {
            Ok("rested")
        }
    }
}

// ============================================================================
// 122 · Wildlife Habitat Simulation
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnimalActivity {
    Forage,
    Flee,
    Sleep,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HabitatAnimal {
    pub id: String,
    pub x: f64,
    pub z: f64,
    pub activity: AnimalActivity,
    pub stationary_ticks: u32,
}

impl HabitatAnimal {
    pub fn step_cycle(
        &mut self,
        is_night: bool,
        threat_nearby: bool,
        inside_sealed_room_fn: impl Fn(f64, f64) -> bool,
    ) {
        let prev = (self.x, self.z);
        if threat_nearby {
            self.activity = AnimalActivity::Flee;
            self.x += 0.08;
        } else if is_night {
            self.activity = AnimalActivity::Sleep;
        } else {
            self.activity = AnimalActivity::Forage;
            self.z += 0.03;
        }
        if inside_sealed_room_fn(self.x, self.z) {
            self.x = prev.0;
            self.z = prev.1;
        }
        if (self.x - prev.0).hypot(self.z - prev.1) < 1e-4 && self.activity != AnimalActivity::Sleep
        {
            self.stationary_ticks += 1;
        } else {
            self.stationary_ticks = 0;
        }
    }
}

// ============================================================================
// 123 · Equipment Progression (fixed modifier ordering & exact revert)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EquipmentBaseStats {
    pub damage: f64,
    pub stability: f64,
    pub noise_m: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EquipmentUpgrade {
    pub id: &'static str,
    pub tier: u8,
    pub damage_add: f64,
    pub stability_add: f64,
    pub noise_mult: f64,
}

pub fn apply_upgrades(
    base: EquipmentBaseStats,
    upgrades: &[EquipmentUpgrade],
) -> EquipmentBaseStats {
    let mut sorted: Vec<EquipmentUpgrade> = upgrades.to_vec();
    sorted.sort_by_key(|u| (u.tier, u.id));
    let mut out = base;
    for u in &sorted {
        out.damage += u.damage_add;
        out.stability += u.stability_add;
    }
    for u in &sorted {
        out.noise_m *= u.noise_mult;
    }
    out
}

// ============================================================================
// 124 · Difficulty Tiers (story flags preserved across tiers)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DifficultyTier {
    Assisted,
    Standard,
    Hard,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DifficultyTable {
    pub tier: DifficultyTier,
    pub enemy_damage_mult: f64,
    pub resource_mult: f64,
    pub enemy_hp_mult: f64,
    pub preserves_story_flags: bool,
}

impl DifficultyTier {
    pub fn table(self) -> DifficultyTable {
        match self {
            Self::Assisted => DifficultyTable {
                tier: self,
                enemy_damage_mult: 0.70,
                resource_mult: 1.35,
                enemy_hp_mult: 0.85,
                preserves_story_flags: true,
            },
            Self::Standard => DifficultyTable {
                tier: self,
                enemy_damage_mult: 1.0,
                resource_mult: 1.0,
                enemy_hp_mult: 1.0,
                preserves_story_flags: true,
            },
            Self::Hard => DifficultyTable {
                tier: self,
                enemy_damage_mult: 1.40,
                resource_mult: 0.72,
                enemy_hp_mult: 1.25,
                preserves_story_flags: true,
            },
        }
    }
}
