//! Phase 04 — Weapons and combat (`043`–`057`).
//!
//! Pure deterministic 60 Hz primitives covering weapon art/socket validation,
//! handling state gating, aiming zeroing, recoil separation, idempotent reload
//! markers, swept ballistics, shot-ID muzzle effects, surface impact lookup,
//! swept melee arcs, anatomical hit detection, damage ordering, attachment
//! compatibility and stat rebuilds, serialized weapon switching, explosive
//! falloff/cover resolution, and the shared Resonance charge ledger.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Simulation tick rate in Hz.
pub const TICK_HZ: f64 = 60.0;
/// Fixed tick duration in seconds.
pub const DT_SEC: f64 = 1.0 / TICK_HZ;
/// Gravity constant (m/s^2).
pub const GRAVITY_MPS2: f64 = 9.81;

/// Simple 3D vector in meters (+X east, +Y up, +Z north).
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

// ---------------------------------------------------------------------------
// 043 · Weapon art & socket validation
// ---------------------------------------------------------------------------

/// Maximum allowed socket alignment error in meters (2 mm).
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

/// Authored weapon model spec checked against exported socket transforms.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeaponArtSpec {
    pub weapon_id: String,
    pub materials_complete: bool,
    pub expected_sockets: BTreeMap<SocketKind, Vec3>,
    pub exported_sockets: BTreeMap<SocketKind, Vec3>,
}

/// Validate that all materials are present and every socket matches within 2 mm.
pub fn validate_weapon_art(spec: &WeaponArtSpec) -> Result<f64, String> {
    if !spec.materials_complete {
        return Err(format!("{}: incomplete materials", spec.weapon_id));
    }
    let mut worst_error = 0.0_f64;
    for (&socket, &expected) in &spec.expected_sockets {
        let actual = spec
            .exported_sockets
            .get(&socket)
            .ok_or_else(|| format!("{}: missing socket {:?}", spec.weapon_id, socket))?;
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

/// Deterministic handling controller that gates firing on `Ready` state
/// and blends pose weight without snapping.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HandlingController {
    pub state: HandlingState,
    pub ready_blend: f64,
    pub blend_step: f64,
}

impl HandlingController {
    pub fn new(blend_step: f64) -> Self {
        Self {
            state: HandlingState::Ready,
            ready_blend: 1.0,
            blend_step: blend_step.clamp(0.01, 1.0),
        }
    }

    pub fn request_state(&mut self, next: HandlingState) {
        self.state = next;
    }

    pub fn tick(&mut self) -> f64 {
        let target = if self.state == HandlingState::Ready {
            1.0
        } else {
            0.0
        };
        let delta = target - self.ready_blend;
        if delta.abs() <= self.blend_step {
            self.ready_blend = target;
        } else {
            self.ready_blend += delta.signum() * self.blend_step;
        }
        self.ready_blend
    }

    pub fn can_fire(&self) -> bool {
        self.state == HandlingState::Ready && self.ready_blend >= 0.999
    }
}

// ---------------------------------------------------------------------------
// 045 · Aiming
// ---------------------------------------------------------------------------

/// Compute vertical sight-to-bore angle offset (radians) for a declared zero distance.
pub fn optic_zero_pitch_rad(sight_height_m: f64, zero_distance_m: f64) -> f64 {
    if zero_distance_m <= 0.0 {
        return 0.0;
    }
    (sight_height_m / zero_distance_m).atan()
}

/// Project predicted impact offset in pixels relative to reticle at `distance_m`.
/// Without spread, at the declared zeroing distance the error is 0 px (≤ 2 px KPI).
pub fn reticle_impact_error_px(
    sight_height_m: f64,
    zero_distance_m: f64,
    distance_m: f64,
    vertical_fov_rad: f64,
    viewport_height_px: f64,
) -> f64 {
    if distance_m <= 0.0 || vertical_fov_rad <= 0.0 {
        return 0.0;
    }
    let zero_pitch = optic_zero_pitch_rad(sight_height_m, zero_distance_m);
    let bore_y_at_dist = distance_m * zero_pitch.tan() - sight_height_m;
    let angle_err = (bore_y_at_dist / distance_m).atan();
    let half_fov_tan = (vertical_fov_rad * 0.5).tan();
    let ndc = angle_err.tan() / half_fov_tan;
    ndc * (viewport_height_px * 0.5)
}

/// Blend hip/ADS FOV and sensitivity deterministically.
pub fn blend_ads(hip_fov: f64, ads_fov: f64, ads_weight: f64) -> f64 {
    let w = ads_weight.clamp(0.0, 1.0);
    hip_fov + (ads_fov - hip_fov) * w
}

// ---------------------------------------------------------------------------
// 046 · Recoil
// ---------------------------------------------------------------------------

/// Separate weapon kick and camera impulse recoil accumulator.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecoilState {
    pub weapon_kick_rad: f64,
    pub camera_impulse_rad: f64,
    pub weapon_damping: f64,
    pub camera_damping: f64,
}

impl RecoilState {
    pub fn new(weapon_damping: f64, camera_damping: f64) -> Self {
        Self {
            weapon_kick_rad: 0.0,
            camera_impulse_rad: 0.0,
            weapon_damping: weapon_damping.clamp(0.0, 1.0),
            camera_damping: camera_damping.clamp(0.0, 1.0),
        }
    }

    pub fn apply_shot(&mut self, kick: f64, cam_impulse: f64) {
        self.weapon_kick_rad += kick.max(0.0);
        self.camera_impulse_rad += cam_impulse.max(0.0);
    }

    pub fn tick(&mut self) {
        self.weapon_kick_rad *= 1.0 - self.weapon_damping;
        self.camera_impulse_rad *= 1.0 - self.camera_damping;
        if self.weapon_kick_rad < 1e-6 {
            self.weapon_kick_rad = 0.0;
        }
        if self.camera_impulse_rad < 1e-6 {
            self.camera_impulse_rad = 0.0;
        }
    }
}

// ---------------------------------------------------------------------------
// 047 · Reload (idempotent markers)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ReloadMarker {
    Idle,
    MagRemoved,
    MagInserted,
    Chambered,
}

/// Conserves rounds strictly across interrupts at any reload marker.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReloadState {
    pub mag_rounds: u32,
    pub mag_capacity: u32,
    pub reserve_rounds: u32,
    pub marker: ReloadMarker,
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
            removed_committed: false,
            inserted_committed: false,
            pending_load: 0,
        }
    }

    pub fn total_rounds(&self) -> u32 {
        self.mag_rounds + self.reserve_rounds + self.pending_load
    }

    pub fn begin_reload(&mut self) -> bool {
        if self.marker != ReloadMarker::Idle || self.mag_rounds >= self.mag_capacity {
            return false;
        }
        if self.reserve_rounds == 0 {
            return false;
        }
        self.marker = ReloadMarker::MagRemoved;
        self.removed_committed = false;
        self.inserted_committed = false;
        self.pending_load = 0;
        true
    }

    /// Idempotent transfer at `MagRemoved` -> moves current mag rounds to reserve.
    pub fn commit_mag_remove(&mut self) {
        if self.marker != ReloadMarker::MagRemoved || self.removed_committed {
            return;
        }
        self.reserve_rounds += self.mag_rounds;
        self.mag_rounds = 0;
        self.removed_committed = true;
        self.marker = ReloadMarker::MagInserted;
    }

    /// Idempotent transfer at `MagInserted` -> reserves rounds from pool into magazine.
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
        self.marker = ReloadMarker::Idle;
    }

    /// Interrupt reload safely at any point; rounds are never created or lost.
    pub fn interrupt(&mut self) {
        if self.pending_load > 0 {
            self.reserve_rounds += self.pending_load;
            self.pending_load = 0;
        }
        self.marker = ReloadMarker::Idle;
        self.removed_committed = false;
        self.inserted_committed = false;
    }
}

// ---------------------------------------------------------------------------
// 048 · Ballistics
// ---------------------------------------------------------------------------

/// Analytic projectile position under gravity at time `t_sec`.
pub fn ballistic_position(origin: Vec3, velocity: Vec3, t_sec: f64) -> Vec3 {
    Vec3::new(
        origin.x + velocity.x * t_sec,
        origin.y + velocity.y * t_sec - 0.5 * GRAVITY_MPS2 * t_sec * t_sec,
        origin.z + velocity.z * t_sec,
    )
}

/// Evaluate swept ballistic trajectory at fixed 60 Hz ticks with substeps.
/// Returns the interpolated impact position where the ray crosses `target_z`.
pub fn sweep_ballistic_to_plane_z(
    origin: Vec3,
    velocity: Vec3,
    target_z: f64,
    substeps: u32,
) -> Option<Vec3> {
    if velocity.z <= 0.0 || target_z < origin.z {
        return None;
    }
    let steps = substeps.max(1) as f64;
    let dt = DT_SEC / steps;
    let mut prev = origin;
    for i in 1..=10_000 {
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

// ---------------------------------------------------------------------------
// 049 · Muzzle effects
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MuzzleEffectEvent {
    pub shot_id: u64,
    pub flash: bool,
    pub smoke: bool,
    pub light: bool,
    pub casing: bool,
}

/// Emits muzzle effects strictly for committed shots; dry fire emits `None`.
pub fn emit_muzzle_effect(committed_shot_id: Option<u64>) -> Option<MuzzleEffectEvent> {
    let shot_id = committed_shot_id?;
    Some(MuzzleEffectEvent {
        shot_id,
        flash: true,
        smoke: true,
        light: true,
        casing: true,
    })
}

// ---------------------------------------------------------------------------
// 050 · Impact effects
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

// ---------------------------------------------------------------------------
// 051 · Melee (swept arc, unique victims per swing)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MeleeSwingTracker {
    pub swing_id: u64,
    hit_victims: BTreeSet<String>,
}

impl MeleeSwingTracker {
    pub fn begin_swing(&mut self) {
        self.swing_id += 1;
        self.hit_victims.clear();
    }

    /// Returns `true` if `victim_id` should take damage (not wall-blocked and not already hit this swing).
    pub fn try_register_hit(&mut self, victim_id: &str, occluded_by_wall: bool) -> bool {
        if occluded_by_wall {
            return false;
        }
        self.hit_victims.insert(victim_id.to_string())
    }
}

// ---------------------------------------------------------------------------
// 052 · Hit detection (anatomical zones)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum HitZone {
    Head,
    Torso,
    Limb,
    Miss,
}

/// Classify a hit height relative to target feet on a standing 1.80 m humanoid.
pub fn classify_hit_zone(radial_offset_m: f64, height_from_feet_m: f64) -> HitZone {
    if radial_offset_m > 0.35 || !(0.0..=1.90).contains(&height_from_feet_m) {
        return HitZone::Miss;
    }
    if height_from_feet_m >= 1.50 && radial_offset_m <= 0.16 {
        HitZone::Head
    } else if height_from_feet_m >= 0.85 && radial_offset_m <= 0.28 {
        HitZone::Torso
    } else {
        HitZone::Limb
    }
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
pub fn apply_damage(
    base_damage: f64,
    zone: HitZone,
    armor: f64,
    armor_absorption: f64,
    health: f64,
    causes_bleed: bool,
) -> DamageOutcome {
    let mult = match zone {
        HitZone::Head => 2.0,
        HitZone::Torso => 1.0,
        HitZone::Limb => 0.75,
        HitZone::Miss => 0.0,
    };
    let scaled = base_damage.max(0.0) * mult;
    let absorb_ratio = armor_absorption.clamp(0.0, 1.0);
    let armor_dmg = (scaled * absorb_ratio).min(armor.max(0.0));
    let health_dmg = (scaled - armor_dmg).max(0.0);
    let health_remaining = (health - health_dmg).max(0.0);
    let armor_remaining = (armor - armor_dmg).max(0.0);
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
// 054 · Attachments (base-stat rebuild)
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
            base_recoil,
            base_weight_kg,
            equipped: BTreeMap::new(),
        }
    }

    pub fn equip(&mut self, att: AttachmentDef) -> Result<(), &'static str> {
        if !att.compatible_weapons.contains(&self.weapon_id) {
            return Err("incompatible attachment");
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

// ---------------------------------------------------------------------------
// 055 · Switching (serialized equip queue)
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

    pub fn request_swap(&mut self, target: &str, holster_ticks: u32) -> bool {
        if !self.inventory.contains(target) || target == self.active_weapon {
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
// 056 · Explosives (falloff separated from cover occlusion)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum CoverType {
    None,
    SoftCover,
    HardCover,
}

/// Compute explosive damage using linear radial falloff separated from cover occlusion.
pub fn compute_blast_damage(
    peak_damage: f64,
    radius_m: f64,
    distance_m: f64,
    cover: CoverType,
) -> f64 {
    if radius_m <= 0.0 || distance_m >= radius_m {
        return 0.0;
    }
    let falloff = (1.0 - (distance_m.max(0.0) / radius_m)).clamp(0.0, 1.0);
    let occlusion = match cover {
        CoverType::None => 1.0,
        CoverType::SoftCover => 0.4,
        CoverType::HardCover => 0.0,
    };
    peak_damage.max(0.0) * falloff * occlusion
}

// ---------------------------------------------------------------------------
// 057 · Resonance charge ledger
// ---------------------------------------------------------------------------

pub const BASE_RESONANCE_MAX_CHARGE: u32 = 100;
pub const BASE_KNOCK_COST: u32 = 20;

/// Unified Resonance charge ledger that rejects insufficient charge and replayed event IDs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResonanceLedger {
    pub charge: u32,
    pub max_charge: u32,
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
            seen_event_ids: BTreeSet::new(),
        }
    }

    pub fn spend(&mut self, event_id: u64, cost: u32) -> Result<u32, &'static str> {
        if self.seen_event_ids.contains(&event_id) {
            return Err("replayed resonance event");
        }
        if self.charge < cost {
            return Err("insufficient resonance charge");
        }
        self.charge -= cost;
        self.seen_event_ids.insert(event_id);
        Ok(self.charge)
    }

    pub fn spend_knock(&mut self, event_id: u64) -> Result<u32, &'static str> {
        self.spend(event_id, BASE_KNOCK_COST)
    }
}
