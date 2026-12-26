//! Real integration bridge between Second Bell Phase 1 (`weapons`, `gear`, `atlas`)
//! and the existing RG Engine crates (`rg-equipment`, `rg-animation`, `rg-assets`, `rg-core`).
//!
//! Keeps five-wave and endless balance in `rg_equipment::catalog::reference_catalog()` untouched.

use crate::atlas::GRENADE_FUSE_TICKS;
use crate::weapons::{AmmoPool, FirePattern, WEAPONS, WeaponDef, WeaponFamily};
use glam::Vec3;
use rg_animation::markers::{ClipMarker, FiredMarkerKey, MarkerTracker};
use rg_assets::importers::parse_glb;
use rg_core::{ActionInstanceId, EntityId};
use rg_equipment::attack::{
    ActiveThrowable, ThrowableKind, predict_trajectory, sample_pellet_direction,
};
use rg_equipment::catalog::{
    EquipmentDef, FireMode, RangeKnot, ReloadMode, WeaponFamily as EngineWeaponFamily,
    validate_catalog,
};
use rg_equipment::state::EquippedInstance;

/// Marker IDs aligned with the shared Blender weapon brief (`release`, `seat`, `ready`, `flash`, `return`).
pub const MARKER_FLASH: u32 = 1;
pub const MARKER_RETURN: u32 = 2;
pub const MARKER_RELEASE: u32 = 3;
pub const MARKER_SEAT: u32 = 4;
pub const MARKER_READY: u32 = 5;

/// Fixed simulation tick rate (60 Hz).
pub const TICK_HZ: u32 = 60;

pub(crate) fn engine_fire_mode(pattern: FirePattern) -> FireMode {
    match pattern {
        FirePattern::Automatic => FireMode::Automatic,
        FirePattern::Pump
        | FirePattern::SemiAuto
        | FirePattern::ManualCycle
        | FirePattern::FlareSingle => FireMode::SemiAuto,
        FirePattern::Burst { count, pause_ticks } => FireMode::Burst {
            count,
            reset_ticks: pause_ticks,
        },
        FirePattern::PairedBurst {
            cycle_pause_ticks,
            pair_gap_ticks,
        } => FireMode::Burst {
            count: 2,
            // RG measures reset from the last shot, Story from the first.
            reset_ticks: cycle_pause_ticks.saturating_sub(pair_gap_ticks),
        },
        FirePattern::DrawRelease => FireMode::Charge { max_ticks: 45 },
    }
}

/// Converts a Second Bell Phase 1 [`WeaponDef`] into an immutable engine [`EquipmentDef`].
pub fn to_equipment_def(def: &WeaponDef) -> EquipmentDef {
    let family = match def.family {
        WeaponFamily::Patrol => EngineWeaponFamily::AssaultRifle,
        WeaponFamily::Close => EngineWeaponFamily::Shotgun,
        WeaponFamily::Sidearm => EngineWeaponFamily::Pistol,
        WeaponFamily::Precision => EngineWeaponFamily::PrecisionRifle,
        WeaponFamily::Signal => EngineWeaponFamily::Pistol,
    };
    let mode = engine_fire_mode(def.fire_pattern);
    // Cycling enforces the exact tick interval. Rounding RPM down would add
    // a tick whenever the authored interval does not divide 3600.
    let rpm = (60 * TICK_HZ).div_ceil(u32::from(def.cycle_ticks.max(1)));
    EquipmentDef {
        id: def.id.to_string(),
        family,
        slot: u8::from(def.occupies_long_slot),
        cost: 0,
        fire_modes: vec![mode],
        mag_capacity: u32::from(def.mag_capacity),
        max_reserve: match def.ammo_pool {
            AmmoPool::SharedReserve => 150,
            AmmoPool::Bolts => 12,
            AmmoPool::Flares => 6,
            AmmoPool::UnlimitedP15 => u32::MAX,
        },
        rpm,
        draw_ticks: 12,
        cycle_ticks: def.cycle_ticks,
        pellets: u16::from(def.pellets),
        hip_spread_tan: if def.pellets > 1 { 0.08 } else { 0.02 },
        aim_spread_tan: if def.pellets > 1 { 0.045 } else { 0.004 },
        range_curve: vec![
            RangeKnot {
                distance_m: 0.0,
                damage: f32::from(def.damage),
            },
            RangeKnot {
                distance_m: def.useful_range_m.max(1.0),
                damage: f32::from(def.damage),
            },
            RangeKnot {
                distance_m: (def.useful_range_m * 2.0).max(2.0),
                damage: f32::from(def.damage) * 0.5,
            },
        ],
        zoom_steps: if def.has_sight_socket {
            vec![1.0, 2.5]
        } else {
            vec![1.0]
        },
        has_muzzle_socket: true,
        hearing_range_m: def.noise_m,
        reload: ReloadMode::Magazine {
            duration_ticks: def.reload_ticks,
            commit_tick: def.seat_tick,
        },
        heat_per_shot: 0.0,
        heat_cool_per_tick: 0.0,
        heat_lock: 1.0,
        heat_unlock: 0.3,
    }
}

/// Converts and validates all 12 Phase 1 ranged weapons through `rg_equipment::catalog::validate_catalog`.
pub fn validated_story_catalog() -> Result<Vec<EquipmentDef>, String> {
    let defs: Vec<EquipmentDef> = WEAPONS.iter().map(to_equipment_def).collect();
    validate_catalog(&defs, 4, TICK_HZ).map_err(|e| e.to_string())?;
    Ok(defs)
}

/// Live weapon wrapper pairing an engine [`EquippedInstance`] with an engine [`MarkerTracker`].
#[derive(Debug)]
pub struct StoryWeaponRig {
    /// Converted engine weapon definition.
    pub def: EquipmentDef,
    /// Engine weapon state machine.
    pub instance: EquippedInstance,
    /// Engine animation clip marker tracker (`flash`, `return`, `release`, `seat`, `ready`).
    pub markers: MarkerTracker,
    /// Authored reload clip markers derived from `seat_tick` and `reload_ticks`.
    pub reload_markers: Vec<ClipMarker>,
    /// Authored fire clip markers (`flash`, `return`).
    pub fire_markers: Vec<ClipMarker>,
}

impl StoryWeaponRig {
    /// Builds a ready weapon rig backed by `rg-equipment` and `rg-animation`.
    pub fn new(story_def: &WeaponDef, instance_gen: u32) -> Self {
        let def = to_equipment_def(story_def);
        let instance = EquippedInstance::new(&def, instance_gen, TICK_HZ);
        let reload_markers = vec![
            ClipMarker {
                tick_offset: 18.min(u64::from(story_def.seat_tick)),
                marker_id: MARKER_RELEASE,
                layer: 0,
            },
            ClipMarker {
                tick_offset: u64::from(story_def.seat_tick),
                marker_id: MARKER_SEAT,
                layer: 0,
            },
            ClipMarker {
                tick_offset: u64::from(story_def.reload_ticks),
                marker_id: MARKER_READY,
                layer: 0,
            },
        ];
        let fire_markers = vec![
            ClipMarker {
                tick_offset: 3,
                marker_id: MARKER_FLASH,
                layer: 0,
            },
            ClipMarker {
                tick_offset: 10,
                marker_id: MARKER_RETURN,
                layer: 0,
            },
        ];
        Self {
            def,
            instance,
            markers: MarkerTracker::default(),
            reload_markers,
            fire_markers,
        }
    }

    /// Advances reload marker crossings in `(prev_tick, current_tick]` using `rg-animation`.
    pub fn advance_reload_markers(
        &mut self,
        action: ActionInstanceId,
        prev_tick: Option<u64>,
        current_tick: u64,
        suppress_side_effects: bool,
    ) -> Vec<FiredMarkerKey> {
        let dur = match self.def.reload {
            ReloadMode::Magazine { duration_ticks, .. } => u64::from(duration_ticks),
            _ => 0,
        };
        self.markers.advance(
            action,
            dur,
            false,
            prev_tick,
            current_tick,
            &self.reload_markers,
            suppress_side_effects,
        )
    }
}

/// Deterministic uniform-disk pellet sampling powered by `rg_equipment::attack::sample_pellet_direction`.
pub fn sample_weapon_pellets(
    def: &WeaponDef,
    aim_dir: Vec3,
    aimed: bool,
    run_seed: u64,
    actor: EntityId,
    shot_occurrence: u64,
) -> Vec<Vec3> {
    let cone = if def.pellets > 1 {
        if aimed { 0.045 } else { 0.08 }
    } else if aimed {
        0.004
    } else {
        0.02
    };
    (0..u16::from(def.pellets))
        .map(|i| {
            // The S8 has one guaranteed centre pellet and eight spread samples.
            let spread = if def.id == "s8_breacher" && i == 0 {
                0.0
            } else {
                cone
            };
            sample_pellet_direction(aim_dir, spread, run_seed, actor, shot_occurrence, i)
        })
        .collect()
}

/// Spawns a world-owned engine [`ActiveThrowable`] matching Phase 1 fuse rules.
pub fn spawn_story_throwable(
    occurrence_id: u64,
    owner: EntityId,
    kind: ThrowableKind,
    now_tick: u64,
    origin: Vec3,
    velocity: Vec3,
) -> ActiveThrowable {
    ActiveThrowable {
        occurrence_id,
        owner,
        kind,
        position: origin,
        velocity,
        detonate_at_tick: now_tick.saturating_add(u64::from(GRENADE_FUSE_TICKS)),
        detonated: false,
        restitution: 0.35,
        friction: 0.45,
    }
}

/// Predicts a throw preview arc using `rg_equipment::attack::predict_trajectory`.
pub fn preview_story_throw(origin: Vec3, velocity: Vec3, steps: usize) -> Vec<Vec3> {
    predict_trajectory(
        origin,
        velocity,
        9.81,
        1.0 / f32::from(TICK_HZ as u16),
        steps,
    )
}

/// Parsed summary of a GLB v2 asset loaded through `rg_assets::importers::parse_glb`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlbAssetSummary {
    /// glTF version (must be 2).
    pub version: u32,
    /// Number of meshes in the GLB JSON chunk.
    pub mesh_count: usize,
    /// Number of materials in the GLB JSON chunk.
    pub material_count: usize,
    /// Number of animations in the GLB JSON chunk.
    pub animation_count: usize,
    /// Named nodes found in the GLB JSON chunk.
    pub node_names: Vec<String>,
    /// True if a binary payload chunk is present.
    pub has_bin_chunk: bool,
}

/// Loads and inspects a Blender-exported `.glb` using the real engine `rg_assets::importers::parse_glb`.
pub fn load_phase1_glb(raw: &[u8]) -> Result<GlbAssetSummary, String> {
    let container = parse_glb(raw).map_err(|e| e.to_string())?;
    let v: serde_json::Value =
        serde_json::from_slice(&container.json_chunk).map_err(|e| e.to_string())?;
    let arr_len = |k: &str| v.get(k).and_then(|x| x.as_array()).map_or(0, Vec::len);
    let node_names = v
        .get("nodes")
        .and_then(|x| x.as_array())
        .map(|nodes| {
            nodes
                .iter()
                .filter_map(|n| n.get("name").and_then(|s| s.as_str()).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    Ok(GlbAssetSummary {
        version: container.version,
        mesh_count: arr_len("meshes"),
        material_count: arr_len("materials"),
        animation_count: arr_len("animations"),
        node_names,
        has_bin_chunk: container.bin_chunk.is_some(),
    })
}
