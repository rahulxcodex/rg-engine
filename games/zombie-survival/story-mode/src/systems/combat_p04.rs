//! Phase 04 — Weapons and combat (`043`–`057`).
//!
//! Deterministic 60 Hz simulation primitives covering weapon art/socket validation
//! (bridged to `weapons::REQUIRED_WEAPON_SOCKETS`), transition-gated handling,
//! ballistic-aware aiming zeroing (`Tuning.csv`: hip 74° / ADS 48° / scale 0.55),
//! separated weapon/camera recoil with AR-30 burst climb, seat-commit reload
//! conservation aligned with `weapons::ReloadState`, 3D swept ballistics with
//! thin-surface substepping and penetration/ricochet limits, shot-ID-deduplicated
//! muzzle effects, surface-tag impact lookup with dedup, geometric swept melee
//! arcs with guard/miss/impact/finish phases, pose-aware anatomical hit detection,
//! `Tuning.csv`-aligned damage pipeline (`plateAbsorb = 0.75`), attachment
//! compatibility and `gear::FittingId` sync with exact base-stat rebuilds,
//! serialized weapon switching with active-weapon cancellation, deduplicated
//! explosive falloff/cover/ignition resolution, and the shared Resonance charge
//! ledger (`Tuning.csv`: max 100, delay 180, interval 30, lock 120, Knock 20).

#![forbid(unsafe_code)]

use crate::gear::{FittingId, fit_weapon_part, remove_resonance_reader};
use crate::weapons::{REQUIRED_WEAPON_SOCKETS, WeaponInstance};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Simulation tick rate in Hz.
pub const TICK_HZ: f64 = 60.0;
/// Fixed tick duration in seconds.
pub const DT_SEC: f64 = 1.0 / TICK_HZ;
/// Gravity constant (m/s^2).
pub const GRAVITY_MPS2: f64 = 9.81;

/// `plan/master/Tuning.csv` camera & sensitivity defaults.
pub const HIP_FOV_DEG: f64 = 74.0;
pub const ADS_FOV_DEG: f64 = 48.0;
pub const ADS_SENSITIVITY_SCALE: f64 = 0.55;
/// `plan/master/Tuning.csv` default armor plate absorption fraction.
pub const PLATE_ABSORB_FRACTION: f64 = 0.75;

/// Simple 3D vector in metres (+X east, +Y up, +Z north).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    pub fn plus(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }

    pub fn minus(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }

    pub fn scale(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn length(self) -> f64 {
        self.dot(self).sqrt()
    }

    pub fn distance(self, other: Self) -> f64 {
        self.minus(other).length()
    }
}

fn finite_or(v: f64, fallback: f64) -> f64 {
    if v.is_finite() { v } else { fallback }
}

// ---------------------------------------------------------------------------
// 043 · Weapon art & socket validation
// ---------------------------------------------------------------------------

/// Maximum allowed socket alignment error in metres (2 mm).
pub const MAX_SOCKET_ERROR_M: f64 = 0.002;

/// Required weapon sockets for first-person art validation.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum SocketKind {
    Muzzle,
    Ejection,
    Sight,
    GripPrimary,
    GripOffhand,
    Magazine,
}

impl SocketKind {
    pub const ALL: [Self; 6] = [
        Self::Muzzle,
        Self::Ejection,
        Self::Sight,
        Self::GripPrimary,
        Self::GripOffhand,
        Self::Magazine,
    ];

    /// Maps to the shared Blender socket name in `weapons::REQUIRED_WEAPON_SOCKETS`.
    pub fn blender_name(self) -> &'static str {
        match self {
            Self::GripPrimary => REQUIRED_WEAPON_SOCKETS[0], // "GripSocket"
            Self::GripOffhand => REQUIRED_WEAPON_SOCKETS[1], // "SupportSocket"
            Self::Sight => REQUIRED_WEAPON_SOCKETS[2],       // "ADSAnchor"
            Self::Muzzle => REQUIRED_WEAPON_SOCKETS[3],      // "Muzzle"
            Self::Ejection => REQUIRED_WEAPON_SOCKETS[4],    // "Eject"
            Self::Magazine => REQUIRED_WEAPON_SOCKETS[5],    // "MagazineSocket"
        }
    }
}

/// Authored weapon model spec checked against exported socket transforms.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeaponArtSpec {
    pub weapon_id: String,
    pub materials_complete: bool,
    pub expected_sockets: BTreeMap<SocketKind, Vec3>,
    pub exported_sockets: BTreeMap<SocketKind, Vec3>,
}

/// Validate that all materials are present, ALL six required sockets exist in both
/// expected and exported maps, coordinates are finite, and every socket matches within 2 mm.
pub fn validate_weapon_art(spec: &WeaponArtSpec) -> Result<f64, String> {
    if !spec.materials_complete {
        return Err(format!("{}: incomplete materials", spec.weapon_id));
    }
    let mut worst_error = 0.0_f64;
    for socket in SocketKind::ALL {
        let expected = spec
            .expected_sockets
            .get(&socket)
            .ok_or_else(|| format!("{}: missing expected socket {:?}", spec.weapon_id, socket))?;
        let actual = spec
            .exported_sockets
            .get(&socket)
            .ok_or_else(|| format!("{}: missing exported socket {:?}", spec.weapon_id, socket))?;
        if !expected.is_finite() || !actual.is_finite() {
            return Err(format!(
                "{}: non-finite socket {:?}",
                spec.weapon_id, socket
            ));
        }
        let err = expected.distance(*actual);
        if err > worst_error {
            worst_error = err;
        }
        if err > MAX_SOCKET_ERROR_M {
            return Err(format!(
                "{}: socket {:?} error {:.4} m exceeds {:.4} m",
                spec.weapon_id, socket, err, MAX_SOCKET_ERROR_M
            ));
        }
    }
    Ok(worst_error)
}

/// Validates a raw named socket set exported from Blender against `weapons::REQUIRED_WEAPON_SOCKETS`.
pub fn validate_named_weapon_sockets(weapon_id: &str, names: &[&str]) -> Result<(), String> {
    for req in REQUIRED_WEAPON_SOCKETS {
        if !names.contains(&req) {
            return Err(format!("{weapon_id}: missing Blender socket {req}"));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// 044 · Handling
// ---------------------------------------------------------------------------

/// Weapon handling state machine.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum HandlingState {
    Holstered,
    Raising,
    Ready,
    Lowered,
    Sprinting,
    Obstructed,
    Reloading,
}

/// Deterministic handling controller that gates firing strictly on `Ready`,
/// forbids instant `Holstered -> Ready` snaps, and blends pose weight smoothly.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HandlingController {
    pub state: HandlingState,
    pub ready_blend: f64,
    pub blend_step: f64,
    pub obstruction_distance_m: f64,
}

impl HandlingController {
    pub fn new(blend_step: f64) -> Self {
        Self {
            state: HandlingState::Ready,
            ready_blend: 1.0,
            blend_step: finite_or(blend_step, 0.2).clamp(0.01, 0.5),
            obstruction_distance_m: 10.0,
        }
    }

    /// Requests a state transition. `Holstered -> Ready` routes through `Raising`
    /// so drawing a weapon never snaps directly to firing readiness.
    pub fn request_state(&mut self, next: HandlingState) {
        if self.state == HandlingState::Holstered && next == HandlingState::Ready {
            self.state = HandlingState::Raising;
            return;
        }
        self.state = next;
    }

    /// Updates muzzle-wall obstruction check (< 0.55 m forces `Obstructed`).
    pub fn update_obstruction(&mut self, wall_dist_m: f64) {
        let d = finite_or(wall_dist_m, 10.0).max(0.0);
        self.obstruction_distance_m = d;
        if d < 0.55 && self.state == HandlingState::Ready {
            self.state = HandlingState::Obstructed;
        } else if d >= 0.65 && self.state == HandlingState::Obstructed {
            self.state = HandlingState::Raising;
        }
    }

    pub fn tick(&mut self) -> f64 {
        let target = match self.state {
            HandlingState::Ready | HandlingState::Raising => 1.0,
            _ => 0.0,
        };
        let delta = target - self.ready_blend;
        if delta.abs() <= self.blend_step {
            self.ready_blend = target;
        } else {
            self.ready_blend += delta.signum() * self.blend_step;
        }
        if self.state == HandlingState::Raising && self.ready_blend >= 0.999 {
            self.state = HandlingState::Ready;
        }
        self.ready_blend
    }

    pub fn can_fire(&self) -> bool {
        self.state == HandlingState::Ready && self.ready_blend >= 0.999
    }
}

// ---------------------------------------------------------------------------
// 045 · Aiming (ballistic-aware optic zeroing + FOV/sensitivity blend)
// ---------------------------------------------------------------------------

/// Compute vertical sight-to-bore angle offset (radians) ignoring drop (short-range optic geometry).
pub fn optic_zero_pitch_rad(sight_height_m: f64, zero_distance_m: f64) -> f64 {
    let sh = finite_or(sight_height_m, 0.0);
    let zd = finite_or(zero_distance_m, 0.0);
    if zd <= 0.0 {
        return 0.0;
    }
    (sh / zd).atan()
}

/// Compute vertical sight-to-bore pitch compensating for gravity drop over `zero_distance_m`.
pub fn optic_zero_pitch_ballistic_rad(
    sight_height_m: f64,
    zero_distance_m: f64,
    muzzle_speed_mps: f64,
) -> f64 {
    let sh = finite_or(sight_height_m, 0.0);
    let zd = finite_or(zero_distance_m, 0.0);
    let v = finite_or(muzzle_speed_mps, 0.0);
    if zd <= 0.0 || v <= 0.0 {
        return 0.0;
    }
    let t = zd / v;
    let drop = 0.5 * GRAVITY_MPS2 * t * t;
    ((sh + drop) / zd).atan()
}

/// Project predicted impact offset in pixels relative to reticle at `distance_m`
/// using real ballistic gravity drop for a rifle zeroed at `zero_distance_m`.
pub fn reticle_impact_error_px_ballistic(
    sight_height_m: f64,
    zero_distance_m: f64,
    muzzle_speed_mps: f64,
    distance_m: f64,
    vertical_fov_rad: f64,
    viewport_height_px: f64,
) -> f64 {
    let dist = finite_or(distance_m, 0.0);
    let fov = finite_or(vertical_fov_rad, 0.0);
    let vh = finite_or(viewport_height_px, 0.0);
    let v = finite_or(muzzle_speed_mps, 0.0);
    if dist <= 0.0 || fov <= 0.0 || vh <= 0.0 || v <= 0.0 {
        return 0.0;
    }
    let zero_pitch = optic_zero_pitch_ballistic_rad(sight_height_m, zero_distance_m, v);
    let t = dist / v;
    let bore_y_at_dist = dist * zero_pitch.tan() - 0.5 * GRAVITY_MPS2 * t * t - sight_height_m;
    let angle_err = (bore_y_at_dist / dist).atan();
    let ndc = angle_err.tan() / (fov * 0.5).tan();
    ndc * (vh * 0.5)
}

/// Backward-compatible straight-line reticle offset check.
pub fn reticle_impact_error_px(
    sight_height_m: f64,
    zero_distance_m: f64,
    distance_m: f64,
    vertical_fov_rad: f64,
    viewport_height_px: f64,
) -> f64 {
    let dist = finite_or(distance_m, 0.0);
    let fov = finite_or(vertical_fov_rad, 0.0);
    let vh = finite_or(viewport_height_px, 0.0);
    if dist <= 0.0 || fov <= 0.0 || vh <= 0.0 {
        return 0.0;
    }
    let zero_pitch = optic_zero_pitch_rad(sight_height_m, zero_distance_m);
    let bore_y_at_dist = dist * zero_pitch.tan() - sight_height_m;
    let angle_err = (bore_y_at_dist / dist).atan();
    let ndc = angle_err.tan() / (fov * 0.5).tan();
    ndc * (vh * 0.5)
}

/// Blend hip/ADS FOV or sensitivity deterministically.
pub fn blend_ads(hip_val: f64, ads_val: f64, ads_weight: f64) -> f64 {
    let w = finite_or(ads_weight, 0.0).clamp(0.0, 1.0);
    finite_or(hip_val, 0.0) + (finite_or(ads_val, 0.0) - finite_or(hip_val, 0.0)) * w
}

// ---------------------------------------------------------------------------
// 046 · Recoil (separated weapon kick, camera impulse, seeded burst curve)
// ---------------------------------------------------------------------------

/// Separate weapon kick and camera impulse recoil accumulator.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecoilState {
    pub weapon_kick_rad: f64,
    pub weapon_yaw_rad: f64,
    pub camera_impulse_rad: f64,
    pub camera_yaw_rad: f64,
    pub weapon_damping: f64,
    pub camera_damping: f64,
    pub consecutive_shots: u8,
    pub idle_ticks: u32,
}

impl RecoilState {
    pub fn new(weapon_damping: f64, camera_damping: f64) -> Self {
        Self {
            weapon_kick_rad: 0.0,
            weapon_yaw_rad: 0.0,
            camera_impulse_rad: 0.0,
            camera_yaw_rad: 0.0,
            weapon_damping: finite_or(weapon_damping, 0.25).clamp(0.01, 0.99),
            camera_damping: finite_or(camera_damping, 0.15).clamp(0.01, 0.99),
            consecutive_shots: 0,
            idle_ticks: 0,
        }
    }

    pub fn apply_shot(&mut self, kick: f64, cam_impulse: f64) {
        self.apply_seeded_shot(kick, cam_impulse, 0, 1.0);
    }

    /// Applies one shot with deterministic seeded horizontal drift and weapon climb factor
    /// (matching `weapons::WeaponInstance::vertical_climb_factor`).
    pub fn apply_seeded_shot(&mut self, kick: f64, cam_impulse: f64, seed: u64, climb_factor: f64) {
        self.consecutive_shots = self.consecutive_shots.saturating_add(1);
        self.idle_ticks = 0;
        let climb = finite_or(climb_factor, 1.0).clamp(0.25, 3.0);
        let k = finite_or(kick, 0.0).max(0.0) * climb;
        let c = finite_or(cam_impulse, 0.0).max(0.0) * climb;
        // Deterministic signed yaw hash from seed + burst index.
        let h = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(u64::from(self.consecutive_shots));
        let yaw_unit = ((h >> 33) as f64 / ((1_u64 << 31) as f64)) * 2.0 - 1.0;

        self.weapon_kick_rad = (self.weapon_kick_rad + k).min(0.45);
        self.camera_impulse_rad = (self.camera_impulse_rad + c).min(0.30);
        self.weapon_yaw_rad = (self.weapon_yaw_rad + yaw_unit * k * 0.25).clamp(-0.2, 0.2);
        self.camera_yaw_rad = (self.camera_yaw_rad + yaw_unit * c * 0.20).clamp(-0.15, 0.15);
    }

    pub fn tick(&mut self) {
        self.idle_ticks = self.idle_ticks.saturating_add(1);
        if self.idle_ticks >= 20 {
            self.consecutive_shots = 0;
        }
        let wd = 1.0 - self.weapon_damping;
        let cd = 1.0 - self.camera_damping;
        self.weapon_kick_rad *= wd;
        self.weapon_yaw_rad *= wd;
        self.camera_impulse_rad *= cd;
        self.camera_yaw_rad *= cd;
        if self.weapon_kick_rad.abs() < 1e-6 {
            self.weapon_kick_rad = 0.0;
        }
        if self.weapon_yaw_rad.abs() < 1e-6 {
            self.weapon_yaw_rad = 0.0;
        }
        if self.camera_impulse_rad.abs() < 1e-6 {
            self.camera_impulse_rad = 0.0;
        }
        if self.camera_yaw_rad.abs() < 1e-6 {
            self.camera_yaw_rad = 0.0;
        }
    }
}

// ---------------------------------------------------------------------------
// 047 · Reload (idempotent markers + seat-commit conservation)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ReloadMarker {
    Idle,
    MagRemoved,
    MagInserted,
    Chambered,
}

/// Conserves rounds strictly across interrupts at ANY reload marker.
/// Interrupting BEFORE `MagInserted` commits restores `previous_mag_rounds`
/// so cancelling an unfinished reload never leaves the magazine emptied.
/// Interrupting ON/AFTER `MagInserted` returns pending rounds cleanly or commits once.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReloadState {
    pub mag_rounds: u32,
    pub mag_capacity: u32,
    pub reserve_rounds: u32,
    pub marker: ReloadMarker,
    previous_mag_rounds: u32,
    removed_committed: bool,
    inserted_committed: bool,
    pending_load: u32,
}

impl ReloadState {
    pub fn new(mag_rounds: u32, mag_capacity: u32, reserve_rounds: u32) -> Self {
        Self {
            mag_rounds: mag_rounds.min(mag_capacity),
            mag_capacity,
            reserve_rounds,
            marker: ReloadMarker::Idle,
            previous_mag_rounds: mag_rounds.min(mag_capacity),
            removed_committed: false,
            inserted_committed: false,
            pending_load: 0,
        }
    }

    pub fn from_weapon(weapon: &WeaponInstance, reserve_rounds: u32) -> Self {
        Self::new(
            u32::from(weapon.mag),
            u32::from(weapon.def().mag_capacity),
            reserve_rounds,
        )
    }

    pub fn total_rounds(&self) -> u32 {
        self.mag_rounds + self.reserve_rounds + self.pending_load
    }

    pub fn begin_reload(&mut self) -> bool {
        if self.marker != ReloadMarker::Idle
            || self.mag_capacity == 0
            || self.mag_rounds >= self.mag_capacity
            || self.reserve_rounds == 0
        {
            return false;
        }
        self.previous_mag_rounds = self.mag_rounds;
        self.marker = ReloadMarker::MagRemoved;
        self.removed_committed = false;
        self.inserted_committed = false;
        self.pending_load = 0;
        true
    }

    /// Idempotent transfer at `MagRemoved` -> moves current mag rounds into reserve temporarily.
    pub fn commit_mag_remove(&mut self) {
        if self.marker != ReloadMarker::MagRemoved || self.removed_committed {
            return;
        }
        self.reserve_rounds += self.mag_rounds;
        self.mag_rounds = 0;
        self.removed_committed = true;
        self.marker = ReloadMarker::MagInserted;
    }

    /// Idempotent transfer at `MagInserted` -> moves up to `mag_capacity` from reserve to pending.
    pub fn commit_mag_insert(&mut self) {
        if self.marker != ReloadMarker::MagInserted || self.inserted_committed {
            return;
        }
        let take = self.mag_capacity.min(self.reserve_rounds);
        self.reserve_rounds -= take;
        self.pending_load = take;
        self.inserted_committed = true;
        self.marker = ReloadMarker::Chambered;
    }

    /// Finalize chambering into active magazine.
    pub fn commit_chamber(&mut self) {
        if self.marker != ReloadMarker::Chambered {
            return;
        }
        self.mag_rounds += self.pending_load;
        self.pending_load = 0;
        self.removed_committed = false;
        self.inserted_committed = false;
        self.marker = ReloadMarker::Idle;
    }

    /// Interrupt reload safely at any marker.
    /// - Before `MagInserted` commits: restores `previous_mag_rounds` from reserve (never empties mag!).
    /// - After `MagInserted` commits (at `Chambered`): commits pending magazine cleanly once.
    ///
    /// In every case, `total_rounds()` is strictly conserved.
    pub fn interrupt(&mut self) {
        if self.marker == ReloadMarker::Idle {
            return;
        }
        if self.inserted_committed {
            // Seat already committed: keep the seated magazine rounds.
            self.mag_rounds += self.pending_load;
            self.pending_load = 0;
        } else if self.removed_committed {
            // Cancelled before seat: put the original magazine back in cleanly.
            let restore = self.previous_mag_rounds.min(self.reserve_rounds);
            self.reserve_rounds -= restore;
            self.mag_rounds = restore;
        }
        self.marker = ReloadMarker::Idle;
        self.removed_committed = false;
        self.inserted_committed = false;
    }
}

// ---------------------------------------------------------------------------
// 048 · Ballistics (3D swept trajectories, penetration & ricochet limits)
// ---------------------------------------------------------------------------

/// Analytic projectile position under gravity at time `t_sec`.
pub fn ballistic_position(origin: Vec3, velocity: Vec3, t_sec: f64) -> Vec3 {
    let t = finite_or(t_sec, 0.0).max(0.0);
    Vec3::new(
        origin.x + velocity.x * t,
        origin.y + velocity.y * t - 0.5 * GRAVITY_MPS2 * t * t,
        origin.z + velocity.z * t,
    )
}

/// Evaluate swept ballistic trajectory along ANY 3D horizontal/angled direction until
/// horizontal travel distance from `origin` reaches `target_distance_m`.
pub fn sweep_ballistic_to_distance(
    origin: Vec3,
    velocity: Vec3,
    target_distance_m: f64,
    substeps: u32,
) -> Option<Vec3> {
    if !origin.is_finite() || !velocity.is_finite() || !target_distance_m.is_finite() {
        return None;
    }
    let horiz_speed = (velocity.x * velocity.x + velocity.z * velocity.z).sqrt();
    if horiz_speed <= 1e-6 || target_distance_m < 0.0 {
        return None;
    }
    let steps = substeps.max(1) as f64;
    let dt = DT_SEC / steps;
    let mut prev = origin;
    let mut prev_d = 0.0;
    for i in 1..=20_000 {
        let t = (i as f64) * dt;
        let curr = ballistic_position(origin, velocity, t);
        let dx = curr.x - origin.x;
        let dz = curr.z - origin.z;
        let curr_d = (dx * dx + dz * dz).sqrt();
        if curr_d >= target_distance_m {
            let dd = curr_d - prev_d;
            let alpha = if dd.abs() > 1e-12 {
                (target_distance_m - prev_d) / dd
            } else {
                0.0
            };
            return Some(Vec3::new(
                prev.x + (curr.x - prev.x) * alpha,
                prev.y + (curr.y - prev.y) * alpha,
                prev.z + (curr.z - prev.z) * alpha,
            ));
        }
        prev = curr;
        prev_d = curr_d;
    }
    None
}

/// Backward-compatible swept evaluation to a `+Z` target plane.
pub fn sweep_ballistic_to_plane_z(
    origin: Vec3,
    velocity: Vec3,
    target_z: f64,
    substeps: u32,
) -> Option<Vec3> {
    if !origin.is_finite() || !velocity.is_finite() || velocity.z <= 0.0 || target_z < origin.z {
        return None;
    }
    let steps = substeps.max(1) as f64;
    let dt = DT_SEC / steps;
    let mut prev = origin;
    for i in 1..=20_000 {
        let t = (i as f64) * dt;
        let curr = ballistic_position(origin, velocity, t);
        if curr.z >= target_z {
            let dz = curr.z - prev.z;
            let alpha = if dz.abs() > 1e-12 {
                (target_z - prev.z) / dz
            } else {
                0.0
            };
            return Some(Vec3::new(
                prev.x + (curr.x - prev.x) * alpha,
                prev.y + (curr.y - prev.y) * alpha,
                target_z,
            ));
        }
        prev = curr;
    }
    None
}

/// Evaluates whether a projectile penetrates a surface of `thickness_m` or ricochets
/// off a grazing steel hit (limits energy retention and maximum ricochet angle).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BallisticMaterialResult {
    pub penetrated: bool,
    pub ricocheted: bool,
    pub retained_energy_ratio: f64,
}

pub fn resolve_surface_penetration(
    material: SurfaceMaterial,
    thickness_m: f64,
    incidence_deg_from_normal: f64,
    penetration_rating_m: f64,
) -> BallisticMaterialResult {
    let thick = finite_or(thickness_m, 1.0).max(0.0);
    let ang = finite_or(incidence_deg_from_normal, 0.0).clamp(0.0, 90.0);
    let pen = finite_or(penetration_rating_m, 0.0).max(0.0);

    let resistance = match material {
        SurfaceMaterial::Glass => 0.15,
        SurfaceMaterial::Timber => 0.55,
        SurfaceMaterial::Flesh => 0.65,
        SurfaceMaterial::Soil => 1.25,
        SurfaceMaterial::Concrete => 2.5,
        SurfaceMaterial::Steel => 4.0,
    };
    if material == SurfaceMaterial::Steel && ang >= 72.0 {
        return BallisticMaterialResult {
            penetrated: false,
            ricocheted: true,
            retained_energy_ratio: 0.45,
        };
    }
    let effective_thick = thick * resistance;
    if pen > effective_thick && effective_thick < 10.0 {
        BallisticMaterialResult {
            penetrated: true,
            ricocheted: false,
            retained_energy_ratio: (1.0 - effective_thick / pen).clamp(0.1, 1.0),
        }
    } else {
        BallisticMaterialResult {
            penetrated: false,
            ricocheted: false,
            retained_energy_ratio: 0.0,
        }
    }
}

// ---------------------------------------------------------------------------
// 049 · Muzzle effects (shot-ID deduplication + socket origins)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MuzzleEffectEvent {
    pub shot_id: u64,
    pub flash: bool,
    pub smoke: bool,
    pub light: bool,
    pub casing: bool,
    pub muzzle_pos: Vec3,
    pub eject_pos: Vec3,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MuzzleEffectEmitter {
    seen_shot_ids: BTreeSet<u64>,
}

impl MuzzleEffectEmitter {
    /// Emits exactly one muzzle effect bundle per unique committed shot ID.
    /// Dry fire (`None`) and duplicate/replayed IDs emit `None`.
    pub fn emit(
        &mut self,
        committed_shot_id: Option<u64>,
        muzzle_pos: Vec3,
        eject_pos: Vec3,
    ) -> Option<MuzzleEffectEvent> {
        let shot_id = committed_shot_id?;
        if !muzzle_pos.is_finite() || !eject_pos.is_finite() {
            return None;
        }
        if !self.seen_shot_ids.insert(shot_id) {
            return None;
        }
        Some(MuzzleEffectEvent {
            shot_id,
            flash: true,
            smoke: true,
            light: true,
            casing: true,
            muzzle_pos,
            eject_pos,
        })
    }
}

/// Stateless helper emitting muzzle effects strictly for committed shots; dry fire emits `None`.
pub fn emit_muzzle_effect(committed_shot_id: Option<u64>) -> Option<MuzzleEffectEvent> {
    let mut emitter = MuzzleEffectEmitter::default();
    emitter.emit(committed_shot_id, Vec3::default(), Vec3::default())
}

// ---------------------------------------------------------------------------
// 050 · Impact effects (surface lookup + tag normalization + dedup)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum SurfaceMaterial {
    Steel,
    Timber,
    Glass,
    Concrete,
    Soil,
    Flesh,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ImpactResponse {
    pub material: SurfaceMaterial,
    pub debris: &'static str,
    pub sound: &'static str,
    pub scar: &'static str,
}

pub fn lookup_impact_response(material: SurfaceMaterial) -> ImpactResponse {
    let (debris, sound, scar) = match material {
        SurfaceMaterial::Steel => ("sparks", "impact_metal", "ricochet_mark"),
        SurfaceMaterial::Timber => ("splinters", "impact_wood", "gouge"),
        SurfaceMaterial::Glass => ("shards", "impact_glass", "fracture"),
        SurfaceMaterial::Concrete => ("dust_chips", "impact_stone", "chip"),
        SurfaceMaterial::Soil => ("clods", "impact_dirt", "scuff"),
        SurfaceMaterial::Flesh => ("mist", "impact_flesh", "wound"),
    };
    ImpactResponse {
        material,
        debris,
        sound,
        scar,
    }
}

/// Resolves arbitrary string material tags with safe `Concrete` fallback for unknown surfaces.
pub fn lookup_impact_response_tag(tag: &str) -> ImpactResponse {
    let mat = match tag.trim().to_ascii_lowercase().as_str() {
        "steel" | "metal" | "iron" => SurfaceMaterial::Steel,
        "timber" | "wood" | "plank" => SurfaceMaterial::Timber,
        "glass" | "window" => SurfaceMaterial::Glass,
        "soil" | "dirt" | "mud" | "grass" => SurfaceMaterial::Soil,
        "flesh" | "infected" | "body" => SurfaceMaterial::Flesh,
        _ => SurfaceMaterial::Concrete,
    };
    lookup_impact_response(mat)
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ImpactEffectDeduplicator {
    emitted_hit_ids: BTreeSet<u64>,
}

impl ImpactEffectDeduplicator {
    pub fn emit_once(&mut self, hit_id: u64, material: SurfaceMaterial) -> Option<ImpactResponse> {
        if !self.emitted_hit_ids.insert(hit_id) {
            return None;
        }
        Some(lookup_impact_response(material))
    }
}

// ---------------------------------------------------------------------------
// 051 · Melee (geometric swept arc, phases, guard & unique victims)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum MeleePhase {
    #[default]
    Idle,
    Windup,
    Active,
    Guard,
    Recovery,
    Finish,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MeleeSwingTracker {
    pub swing_id: u64,
    pub phase: MeleePhase,
    hit_victims: BTreeSet<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MeleeArc {
    pub origin: Vec3,
    pub facing_yaw_rad: f64,
    pub arc_half_rad: f64,
    pub reach_m: f64,
}

impl MeleeSwingTracker {
    pub fn begin_swing(&mut self) {
        self.swing_id += 1;
        self.phase = MeleePhase::Active;
        self.hit_victims.clear();
    }

    pub fn set_phase(&mut self, phase: MeleePhase) {
        self.phase = phase;
    }

    /// Returns `true` if `victim_id` should take damage (not wall-blocked and not already hit this swing).
    pub fn try_register_hit(&mut self, victim_id: &str, occluded_by_wall: bool) -> bool {
        if occluded_by_wall {
            return false;
        }
        self.hit_victims.insert(victim_id.to_string())
    }

    /// Geometric swept-arc check matching reach, horizontal facing cone, wall occlusion,
    /// and per-swing unique victim tracking.
    pub fn try_sweep_hit(
        &mut self,
        victim_id: &str,
        arc: MeleeArc,
        target_pos: Vec3,
        occluded_by_wall: bool,
    ) -> bool {
        if self.phase != MeleePhase::Active && self.phase != MeleePhase::Finish {
            return false;
        }
        if occluded_by_wall
            || !arc.origin.is_finite()
            || !target_pos.is_finite()
            || !arc.facing_yaw_rad.is_finite()
        {
            return false;
        }
        let dx = target_pos.x - arc.origin.x;
        let dz = target_pos.z - arc.origin.z;
        let dist = (dx * dx + dz * dz).sqrt();
        if dist > finite_or(arc.reach_m, 2.4).max(0.0) || dist <= 1e-9 {
            return dist <= 1e-9 && self.hit_victims.insert(victim_id.to_string());
        }
        let angle_to = dx.atan2(dz);
        let mut diff = angle_to - arc.facing_yaw_rad;
        while diff > std::f64::consts::PI {
            diff -= std::f64::consts::TAU;
        }
        while diff < -std::f64::consts::PI {
            diff += std::f64::consts::TAU;
        }
        if diff.abs() > finite_or(arc.arc_half_rad, 0.9).clamp(0.05, std::f64::consts::PI) {
            return false;
        }
        self.hit_victims.insert(victim_id.to_string())
    }
}

// ---------------------------------------------------------------------------
// 052 · Hit detection (pose-aware anatomical zones)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum TargetPose {
    #[default]
    Standing,
    Crouched,
    Staggered,
    Prone,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum HitZone {
    Head,
    Torso,
    Limb,
    Miss,
}

/// Classify a hit relative to target pose and height above ground.
pub fn classify_hit_zone_for_pose(
    radial_offset_m: f64,
    height_from_feet_m: f64,
    pose: TargetPose,
) -> HitZone {
    if !radial_offset_m.is_finite() || !height_from_feet_m.is_finite() || radial_offset_m < 0.0 {
        return HitZone::Miss;
    }
    let scale_h = match pose {
        TargetPose::Standing => 1.0,
        TargetPose::Staggered => 0.92,
        TargetPose::Crouched => 0.68,
        TargetPose::Prone => 0.30,
    };
    let max_h = 1.90 * scale_h;
    if radial_offset_m > 0.35 || !(0.0..=max_h).contains(&height_from_feet_m) {
        return HitZone::Miss;
    }
    if height_from_feet_m >= 1.50 * scale_h && radial_offset_m <= 0.16 {
        HitZone::Head
    } else if height_from_feet_m >= 0.85 * scale_h && radial_offset_m <= 0.28 {
        HitZone::Torso
    } else {
        HitZone::Limb
    }
}

/// Classify a hit height relative to target feet on a standing 1.80 m humanoid.
pub fn classify_hit_zone(radial_offset_m: f64, height_from_feet_m: f64) -> HitZone {
    classify_hit_zone_for_pose(radial_offset_m, height_from_feet_m, TargetPose::Standing)
}

// ---------------------------------------------------------------------------
// 053 · Damage pipeline
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DamageOutcome {
    pub health_remaining: f64,
    pub armor_remaining: f64,
    pub health_damage_applied: f64,
    pub armor_damage_applied: f64,
    pub bleed_added: f64,
    pub incapacitated: bool,
}

/// Apply damage in documented order: limb multiplier -> armour absorption -> health -> bleed -> incapacitation.
/// Guards all inputs against `NaN` / negative values.
pub fn apply_damage(
    base_damage: f64,
    zone: HitZone,
    armor: f64,
    armor_absorption: f64,
    health: f64,
    causes_bleed: bool,
) -> DamageOutcome {
    let dmg_in = finite_or(base_damage, 0.0).max(0.0);
    let armor_in = finite_or(armor, 0.0).max(0.0);
    let health_in = finite_or(health, 0.0).max(0.0);
    let absorb_ratio = finite_or(armor_absorption, PLATE_ABSORB_FRACTION).clamp(0.0, 1.0);

    let mult = match zone {
        HitZone::Head => 2.0,
        HitZone::Torso => 1.0,
        HitZone::Limb => 0.75,
        HitZone::Miss => 0.0,
    };
    let scaled = dmg_in * mult;
    let armor_dmg = (scaled * absorb_ratio).min(armor_in);
    let health_dmg = (scaled - armor_dmg).max(0.0);
    let health_remaining = (health_in - health_dmg).max(0.0);
    let armor_remaining = (armor_in - armor_dmg).max(0.0);
    let bleed_added = if causes_bleed && health_dmg > 0.0 {
        health_dmg * 0.1
    } else {
        0.0
    };
    DamageOutcome {
        health_remaining,
        armor_remaining,
        health_damage_applied: health_dmg,
        armor_damage_applied: armor_dmg,
        bleed_added,
        incapacitated: health_remaining <= 0.0,
    }
}

// ---------------------------------------------------------------------------
// 054 · Attachments (base-stat rebuild + `gear::FittingId` sync)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum AttachmentSlot {
    Optic,
    Muzzle,
    Underbarrel,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AttachmentDef {
    pub id: String,
    pub slot: AttachmentSlot,
    pub compatible_weapons: BTreeSet<String>,
    pub recoil_delta: f64,
    pub weight_delta_kg: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeaponDerivedStats {
    pub recoil: f64,
    pub weight_kg: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AttachmentLoadout {
    pub weapon_id: String,
    pub base_recoil: f64,
    pub base_weight_kg: f64,
    pub equipped: BTreeMap<AttachmentSlot, AttachmentDef>,
}

impl AttachmentLoadout {
    pub fn new(weapon_id: &str, base_recoil: f64, base_weight_kg: f64) -> Self {
        Self {
            weapon_id: weapon_id.to_string(),
            base_recoil: finite_or(base_recoil, 1.0).max(0.0),
            base_weight_kg: finite_or(base_weight_kg, 0.0).max(0.0),
            equipped: BTreeMap::new(),
        }
    }

    pub fn equip(&mut self, att: AttachmentDef) -> Result<(), &'static str> {
        if !att.compatible_weapons.contains(&self.weapon_id) {
            return Err("incompatible attachment");
        }
        if !att.recoil_delta.is_finite() || !att.weight_delta_kg.is_finite() {
            return Err("non-finite attachment stat delta");
        }
        self.equipped.insert(att.slot, att);
        Ok(())
    }

    pub fn remove(&mut self, slot: AttachmentSlot) -> Option<AttachmentDef> {
        self.equipped.remove(&slot)
    }

    /// Always rebuild derived stats from base to avoid drift on add/remove/reload.
    pub fn derived_stats(&self) -> WeaponDerivedStats {
        let mut recoil = self.base_recoil;
        let mut weight_kg = self.base_weight_kg;
        for att in self.equipped.values() {
            recoil += att.recoil_delta;
            weight_kg += att.weight_delta_kg;
        }
        WeaponDerivedStats {
            recoil: recoil.max(0.0),
            weight_kg: weight_kg.max(0.0),
        }
    }
}

/// Bridges Phase 04 attachment compatibility directly to `gear::FittingId` on a `WeaponInstance`.
pub fn fit_story_fitting(weapon: &mut WeaponInstance, ic_id: &str) -> Result<(), &'static str> {
    let part = FittingId::from_ic_id(ic_id).ok_or("unknown fitting ic_id")?;
    if !fit_weapon_part(weapon, part) {
        return Err("incompatible fitting or slot occupied");
    }
    Ok(())
}

/// Clears any sight/handling/reader fittings so base weapon stats are fully restored.
pub fn strip_story_fittings(weapon: &mut WeaponInstance) {
    weapon.sight_fitting = None;
    weapon.handling_fitting = None;
    remove_resonance_reader(weapon);
}

// ---------------------------------------------------------------------------
// 055 · Switching (serialized equip queue + active-weapon cancellation)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeaponSwitcher {
    pub active_weapon: String,
    pub pending_weapon: Option<String>,
    pub inventory: BTreeSet<String>,
    pub holster_ticks_remaining: u32,
}

impl WeaponSwitcher {
    pub fn new(active: &str, inventory: impl IntoIterator<Item = String>) -> Self {
        let mut inv: BTreeSet<String> = inventory.into_iter().collect();
        inv.insert(active.to_string());
        Self {
            active_weapon: active.to_string(),
            pending_weapon: None,
            inventory: inv,
            holster_ticks_remaining: 0,
        }
    }

    /// Requests a serialized weapon swap. Requesting the already-active weapon
    /// while a swap is pending **cancels** the pending swap cleanly.
    pub fn request_swap(&mut self, target: &str, holster_ticks: u32) -> bool {
        if !self.inventory.contains(target) {
            return false;
        }
        if target == self.active_weapon {
            if self.pending_weapon.is_some() {
                self.pending_weapon = None;
                self.holster_ticks_remaining = 0;
                return true;
            }
            return false;
        }
        self.pending_weapon = Some(target.to_string());
        self.holster_ticks_remaining = holster_ticks;
        true
    }

    pub fn tick(&mut self) {
        if self.pending_weapon.is_none() {
            return;
        }
        if self.holster_ticks_remaining > 0 {
            self.holster_ticks_remaining -= 1;
        }
        if self.holster_ticks_remaining == 0
            && let Some(next) = self.pending_weapon.take()
        {
            self.active_weapon = next;
        }
    }
}

// ---------------------------------------------------------------------------
// 056 · Explosives (falloff separated from cover occlusion + once-per-target)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum CoverType {
    None,
    SoftCover,
    HardCover,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BlastOutcome {
    pub damage: f64,
    pub fragment_damage: f64,
    pub ignited: bool,
}

/// Compute explosive damage using linear radial falloff separated from cover occlusion.
pub fn compute_blast_damage(
    peak_damage: f64,
    radius_m: f64,
    distance_m: f64,
    cover: CoverType,
) -> f64 {
    let peak = finite_or(peak_damage, 0.0).max(0.0);
    let r = finite_or(radius_m, 0.0);
    let d = finite_or(distance_m, f64::INFINITY).max(0.0);
    if r <= 0.0 || d >= r {
        return 0.0;
    }
    let falloff = (1.0 - d / r).clamp(0.0, 1.0);
    let occlusion = match cover {
        CoverType::None => 1.0,
        CoverType::SoftCover => 0.4,
        CoverType::HardCover => 0.0,
    };
    peak * falloff * occlusion
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BlastResolver {
    hit_targets: BTreeSet<String>,
}

impl BlastResolver {
    /// Resolves blast damage, fragments, and ignition at most once per target ID.
    pub fn apply_once(
        &mut self,
        target_id: &str,
        peak_damage: f64,
        radius_m: f64,
        distance_m: f64,
        cover: CoverType,
        incendiary: bool,
    ) -> Option<BlastOutcome> {
        if !self.hit_targets.insert(target_id.to_string()) {
            return None;
        }
        let damage = compute_blast_damage(peak_damage, radius_m, distance_m, cover);
        let fragment_damage = match cover {
            CoverType::None => damage * 0.25,
            CoverType::SoftCover => damage * 0.15,
            CoverType::HardCover => 0.0,
        };
        let ignited = incendiary && damage > 0.0 && cover != CoverType::HardCover;
        Some(BlastOutcome {
            damage,
            fragment_damage,
            ignited,
        })
    }
}

// ---------------------------------------------------------------------------
// 057 · Resonance charge ledger (`Tuning.csv` timings + replay/lock/unlock)
// ---------------------------------------------------------------------------

pub const BASE_RESONANCE_MAX_CHARGE: u32 = 100;
pub const BASE_KNOCK_COST: u32 = 20;
pub const BASE_HUSH_COST: u32 = 35;
pub const BASE_RECOIL_COST: u32 = 60;
/// `Tuning.csv`: `resonanceDelay = 180`, `resonanceInterval = 30`, `resonanceLock = 120`.
pub const RESONANCE_REGEN_DELAY_TICKS: u32 = 180;
pub const RESONANCE_REGEN_INTERVAL_TICKS: u32 = 30;
pub const RESONANCE_SHARED_LOCK_TICKS: u32 = 120;

/// Unified Resonance charge ledger that rejects locked/unowned casts, zero-cost spam,
/// insufficient charge, and replayed event IDs, and recovers at commit + 210 ticks on Standard.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResonanceLedger {
    pub charge: u32,
    pub max_charge: u32,
    pub unlocked: bool,
    pub delay_ticks_remaining: u32,
    pub interval_ticks_remaining: u32,
    pub shared_lock_ticks_remaining: u32,
    seen_event_ids: BTreeSet<u64>,
}

impl Default for ResonanceLedger {
    fn default() -> Self {
        Self::new(BASE_RESONANCE_MAX_CHARGE)
    }
}

impl ResonanceLedger {
    pub fn new(max_charge: u32) -> Self {
        Self {
            charge: max_charge,
            max_charge,
            unlocked: true,
            delay_ticks_remaining: 0,
            interval_ticks_remaining: 0,
            shared_lock_ticks_remaining: 0,
            seen_event_ids: BTreeSet::new(),
        }
    }

    pub fn spend(&mut self, event_id: u64, cost: u32) -> Result<u32, &'static str> {
        if !self.unlocked {
            return Err("resonance not unlocked");
        }
        if cost == 0 {
            return Err("invalid zero-cost resonance event");
        }
        if self.seen_event_ids.contains(&event_id) {
            return Err("replayed resonance event");
        }
        if self.charge < cost {
            return Err("insufficient resonance charge");
        }
        self.charge -= cost;
        self.seen_event_ids.insert(event_id);
        self.delay_ticks_remaining = RESONANCE_REGEN_DELAY_TICKS;
        self.interval_ticks_remaining = RESONANCE_REGEN_INTERVAL_TICKS;
        self.shared_lock_ticks_remaining = RESONANCE_SHARED_LOCK_TICKS;
        Ok(self.charge)
    }

    pub fn spend_knock(&mut self, event_id: u64) -> Result<u32, &'static str> {
        self.spend(event_id, BASE_KNOCK_COST)
    }

    /// Advances regeneration delay/interval by one 60 Hz tick.
    /// First +1 charge arrives at commit + `180 + 30 = 210` ticks (`Tuning.csv`).
    pub fn tick(&mut self) {
        if self.shared_lock_ticks_remaining > 0 {
            self.shared_lock_ticks_remaining -= 1;
        }
        if self.charge >= self.max_charge {
            self.delay_ticks_remaining = 0;
            self.interval_ticks_remaining = RESONANCE_REGEN_INTERVAL_TICKS;
            return;
        }
        if self.delay_ticks_remaining > 0 {
            self.delay_ticks_remaining -= 1;
            return;
        }
        if self.interval_ticks_remaining > 0 {
            self.interval_ticks_remaining -= 1;
        }
        if self.interval_ticks_remaining == 0 {
            self.charge = (self.charge + 1).min(self.max_charge);
            self.interval_ticks_remaining = RESONANCE_REGEN_INTERVAL_TICKS;
        }
    }
}
