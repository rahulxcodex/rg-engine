//! Phase 11 · Performance, platform and tooling (`137`–`150`).
//!
//! Deterministic contracts for draw sorting, LOD hysteresis, room/frustum culling,
//! memory residency accounting, prioritised asset streaming, animation/physics/AI
//! budgets, versioned atomic save rotation with fallback recovery, stability logging,
//! scalability presets, cross-host 60 Hz snapshot parity, fault-injection hooks,
//! and developer inspector manifests.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

// ============================================================================
// 137 · Rendering cost — opaque draw sorting & batching key
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DrawBatchKey {
    pub pipeline_id: u16,
    pub material_id: u32,
    pub mesh_id: u32,
    pub depth_bucket: u16,
}

pub fn sort_opaque_draws(keys: &mut [DrawBatchKey]) {
    keys.sort();
}

// ============================================================================
// 138 · LOD selection with hysteresis (prevents rest oscillation)
// ============================================================================

pub fn select_lod_with_hysteresis(
    distance_m: f64,
    current_lod: u8,
    thresholds_m: [f64; 2],
    hysteresis_m: f64,
) -> u8 {
    let [t0, t1] = thresholds_m;
    let h = hysteresis_m.max(0.0);
    match current_lod {
        0 => {
            if distance_m > t1 + h {
                2
            } else if distance_m > t0 + h {
                1
            } else {
                0
            }
        }
        1 => {
            if distance_m < t0 - h {
                0
            } else if distance_m > t1 + h {
                2
            } else {
                1
            }
        }
        _ => {
            if distance_m < t0 - h {
                0
            } else if distance_m < t1 - h {
                1
            } else {
                2
            }
        }
    }
}

// ============================================================================
// 139 · Occlusion culling (frustum + room visibility with movement margin)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CullItem {
    pub id: u32,
    pub room_id: u16,
    pub in_frustum: bool,
    pub triangles: u32,
}

pub fn cull_visible_items<'a>(
    items: &'a [CullItem],
    visible_rooms: &BTreeSet<u16>,
) -> (Vec<&'a CullItem>, u32, u32) {
    let mut kept = Vec::new();
    let mut total_tris = 0u32;
    let mut kept_tris = 0u32;
    for item in items {
        total_tris += item.triangles;
        if item.in_frustum && visible_rooms.contains(&item.room_id) {
            kept.push(item);
            kept_tris += item.triangles;
        }
    }
    (kept, kept_tris, total_tris)
}

// ============================================================================
// 140 · Memory residency inventory & growth budget
// ============================================================================

#[derive(Clone, Debug, Default)]
pub struct MemoryInventory {
    pub cpu_bytes: BTreeMap<String, u64>,
    pub gpu_bytes: BTreeMap<String, u64>,
}

impl MemoryInventory {
    pub fn total_cpu_bytes(&self) -> u64 {
        self.cpu_bytes.values().sum()
    }

    pub fn total_gpu_bytes(&self) -> u64 {
        self.gpu_bytes.values().sum()
    }

    pub fn release_cell(&mut self, cell_prefix: &str) {
        self.cpu_bytes.retain(|k, _| !k.starts_with(cell_prefix));
        self.gpu_bytes.retain(|k, _| !k.starts_with(cell_prefix));
    }

    pub fn growth_within_pct(baseline: u64, after: u64, max_pct: f64) -> bool {
        if baseline == 0 {
            return after == 0;
        }
        let growth = (after.saturating_sub(baseline) as f64 / baseline as f64) * 100.0;
        growth <= max_pct
    }
}

// ============================================================================
// 141 · Prioritised asset streaming queue
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum StreamPriority {
    Collision = 0,
    Hero = 1,
    Prop = 2,
    Distant = 3,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamJob {
    pub priority: StreamPriority,
    pub asset_id: String,
    pub size_bytes: u64,
}

pub fn drain_upload_budget(queue: &mut Vec<StreamJob>, budget_bytes: u64) -> Vec<StreamJob> {
    queue.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then_with(|| a.asset_id.cmp(&b.asset_id))
    });
    let mut spent = 0u64;
    let mut loaded = Vec::new();
    let mut remaining = Vec::new();
    for job in queue.drain(..) {
        if spent + job.size_bytes <= budget_bytes || loaded.is_empty() {
            spent += job.size_bytes;
            loaded.push(job);
        } else {
            remaining.push(job);
        }
    }
    *queue = remaining;
    loaded
}

// ============================================================================
// 142 · Animation update decimation & 143 · Physics broad-phase bin
// ============================================================================

pub fn animation_update_stride(distance_m: f64, in_combat: bool) -> u8 {
    if in_combat || distance_m <= 15.0 {
        1
    } else if distance_m <= 35.0 {
        2
    } else {
        4
    }
}

pub fn broad_phase_bin(x_m: f64, z_m: f64, cell_size_m: f64) -> (i32, i32) {
    let cs = cell_size_m.max(1.0);
    ((x_m / cs).floor() as i32, (z_m / cs).floor() as i32)
}

// ============================================================================
// 144 · AI path query budget scheduler
// ============================================================================

pub fn schedule_ai_queries(actor_count: usize, max_per_tick: usize, tick: u64) -> Vec<usize> {
    if actor_count == 0 || max_per_tick == 0 {
        return Vec::new();
    }
    let start = (tick as usize * max_per_tick) % actor_count;
    (0..max_per_tick.min(actor_count))
        .map(|i| (start + i) % actor_count)
        .collect()
}

// ============================================================================
// 145 · Versioned atomic save slot rotation with prior backup recovery
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveEnvelope {
    pub schema: u32,
    pub revision: u64,
    pub checksum: u64,
    pub payload: String,
}

impl SaveEnvelope {
    pub fn compute_checksum(schema: u32, revision: u64, payload: &str) -> u64 {
        let mut h: u64 = 14695981039346656037;
        for b in schema
            .to_le_bytes()
            .into_iter()
            .chain(revision.to_le_bytes())
            .chain(payload.bytes())
        {
            h ^= u64::from(b);
            h = h.wrapping_mul(1099511628211);
        }
        h
    }

    pub fn new(schema: u32, revision: u64, payload: String) -> Self {
        let checksum = Self::compute_checksum(schema, revision, &payload);
        Self {
            schema,
            revision,
            checksum,
            payload,
        }
    }

    pub fn is_valid(&self) -> bool {
        self.checksum == Self::compute_checksum(self.schema, self.revision, &self.payload)
    }
}

#[derive(Clone, Debug, Default)]
pub struct AtomicSlotStore {
    pub current: Option<String>,
    pub prior: Option<String>,
}

impl AtomicSlotStore {
    pub fn write(&mut self, env: &SaveEnvelope) -> Result<(), &'static str> {
        if !env.is_valid() {
            return Err("invalid_checksum");
        }
        let encoded = serde_json::to_string(env).map_err(|_| "encode_failed")?;
        if let Some(prev) = self.current.take() {
            self.prior = Some(prev);
        }
        self.current = Some(encoded);
        Ok(())
    }

    /// Reads current valid save; falls back to `prior` if current is missing/truncated/corrupt.
    pub fn read_recover(&self) -> Result<(SaveEnvelope, bool), &'static str> {
        if let Some(raw) = &self.current
            && let Ok(env) = serde_json::from_str::<SaveEnvelope>(raw)
            && env.is_valid()
        {
            return Ok((env, false));
        }
        if let Some(raw) = &self.prior
            && let Ok(env) = serde_json::from_str::<SaveEnvelope>(raw)
            && env.is_valid()
        {
            return Ok((env, true));
        }
        Err("no_valid_save")
    }
}

// ============================================================================
// 146 · Stability / soak telemetry log
// ============================================================================

#[derive(Clone, Debug, Default)]
pub struct StabilityLog {
    pub crashes: u32,
    pub device_losses: u32,
    pub hangs: u32,
    pub samples_mb: Vec<f64>,
}

impl StabilityLog {
    pub fn healthy(&self) -> bool {
        self.crashes == 0 && self.hangs == 0
    }
}

// ============================================================================
// 147 · Scalability presets (zero gameplay difference)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum QualityPreset {
    Low,
    Medium,
    High,
    Ultra,
    Custom,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScalabilityProfile {
    pub preset: QualityPreset,
    pub shadow_map_px: u32,
    pub draw_distance_m: f64,
    pub foliage_density_01: f64,
    pub gameplay_tick_hz: u16,
    pub collision_identical: bool,
}

impl QualityPreset {
    pub fn profile(self) -> ScalabilityProfile {
        match self {
            Self::Low => ScalabilityProfile {
                preset: self,
                shadow_map_px: 1024,
                draw_distance_m: 120.0,
                foliage_density_01: 0.45,
                gameplay_tick_hz: 60,
                collision_identical: true,
            },
            Self::Medium => ScalabilityProfile {
                preset: self,
                shadow_map_px: 2048,
                draw_distance_m: 220.0,
                foliage_density_01: 0.70,
                gameplay_tick_hz: 60,
                collision_identical: true,
            },
            Self::High => ScalabilityProfile {
                preset: self,
                shadow_map_px: 2048,
                draw_distance_m: 360.0,
                foliage_density_01: 1.0,
                gameplay_tick_hz: 60,
                collision_identical: true,
            },
            Self::Ultra => ScalabilityProfile {
                preset: self,
                shadow_map_px: 4096,
                draw_distance_m: 520.0,
                foliage_density_01: 1.0,
                gameplay_tick_hz: 60,
                collision_identical: true,
            },
            Self::Custom => ScalabilityProfile {
                preset: self,
                shadow_map_px: 2048,
                draw_distance_m: 280.0,
                foliage_density_01: 0.85,
                gameplay_tick_hz: 60,
                collision_identical: true,
            },
        }
    }
}

// ============================================================================
// 148 · Shared 60 Hz host-agnostic action log replay parity
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HostAction {
    MoveNorth,
    MoveEast,
    Interact,
    Fire,
    Pause,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostSnapshot {
    pub tick: u64,
    pub x_cm: i64,
    pub z_cm: i64,
    pub ammo: u16,
    pub interacts: u32,
}

pub fn replay_host_actions(actions: &[HostAction]) -> HostSnapshot {
    let mut snap = HostSnapshot {
        ammo: 8,
        ..Default::default()
    };
    for act in actions {
        snap.tick += 1;
        match act {
            HostAction::MoveNorth => snap.z_cm += 5,
            HostAction::MoveEast => snap.x_cm += 5,
            HostAction::Interact => snap.interacts += 1,
            HostAction::Fire => snap.ammo = snap.ammo.saturating_sub(1),
            HostAction::Pause => {}
        }
    }
    snap
}
