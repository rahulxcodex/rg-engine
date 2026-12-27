//! Phase 02 — Terrain & Settlements: unified cell manifest, destructible surfaces,
//! interactive environment tags, and persistent world delta log.
//!
//! All coordinates use metres (+X east, +Z north) aligned with `valley::streaming`
//! (32 × 24 = 768 sectors at 250 m) and `systems::terrain::elevation_at`.

use crate::valley::streaming::{SECTOR_COLS, SECTOR_ROWS, SECTOR_SIZE_M, SectorCoord};
use crate::valley::{DistrictId, KmCoord, VALLEY_HEIGHT_KM, VALLEY_WIDTH_KM};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Breakable surface material family (item 026).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BreakableMaterial {
    Glass,
    Fence,
    Furniture,
}

/// Visual and collision state of a destructible prop (item 026).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DestructionState {
    Intact,
    Damaged,
    Broken,
}

impl DestructionState {
    /// Applies one material hit; returns the next state without skipping Damaged unless force is high.
    pub fn apply_hit(self, high_force: bool) -> Self {
        match (self, high_force) {
            (Self::Broken, _) => Self::Broken,
            (Self::Damaged, _) => Self::Broken,
            (Self::Intact, true) => Self::Broken,
            (Self::Intact, false) => Self::Damaged,
        }
    }

    /// True if the physical opening is passable and must match the visual hole within 5 cm.
    pub fn is_open(self) -> bool {
        matches!(self, Self::Broken)
    }
}

/// Tagged interactive environment object kind (item 027).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InteractableTag {
    Drawer,
    Switch,
    Door,
    LootSocket,
}

/// Persistent delta record for a single stable world object ID (item 030).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum WorldDelta {
    /// Corpse settled on the ground at deterministic world position.
    Corpse {
        x: f64,
        z: f64,
        yaw: f64,
        pose: String,
    },
    /// Moved or dropped prop stored with stable ID and owner/position.
    MovedItem {
        x: f64,
        z: f64,
        yaw: f64,
        removed: bool,
    },
    /// Broken surface state mirrored identically between art and collision.
    BrokenSurface {
        material: BreakableMaterial,
        state: DestructionState,
        opening_w_m: f64,
        opening_h_m: f64,
    },
    /// One-shot or toggled interactive environment socket (drawer/switch/door/loot).
    Interactable {
        tag: InteractableTag,
        used: bool,
        state_code: u8,
    },
}

/// Deterministic ordered delta store keyed by stable object ID (item 030).
/// Survives sector unload, reload, and opposite-side entry exactly.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WorldDeltaLog {
    /// Current canonical state per stable ID (e.g. `home.I01.glass_kitchen`, `corpse.wr_01`).
    pub entries: BTreeMap<String, WorldDelta>,
    /// Monotonic edit sequence counter for deterministic ordering & replay verification.
    pub revision: u64,
    /// Optional ordered edit keys preserving application history across reloads.
    #[serde(default)]
    pub order: Vec<String>,
}

impl WorldDeltaLog {
    /// Records or updates a delta by stable ID. Returns false if ID is empty or coords non-finite.
    pub fn apply(&mut self, id: impl Into<String>, delta: WorldDelta) -> bool {
        let id = id.into();
        if id.trim().is_empty() || id.len() > 128 {
            return false;
        }
        let valid = match &delta {
            WorldDelta::Corpse { x, z, yaw, .. } => valid_world_pose(*x, *z, *yaw),
            WorldDelta::MovedItem { x, z, yaw, .. } => valid_world_pose(*x, *z, *yaw),
            WorldDelta::BrokenSurface {
                opening_w_m,
                opening_h_m,
                ..
            } => {
                opening_w_m.is_finite()
                    && opening_h_m.is_finite()
                    && *opening_w_m >= 0.0
                    && *opening_h_m >= 0.0
            }
            WorldDelta::Interactable { .. } => true,
        };
        if !valid {
            return false;
        }
        self.revision = self.revision.saturating_add(1);
        self.order.retain(|existing| existing != &id);
        self.order.push(id.clone());
        self.entries.insert(id, delta);
        true
    }

    /// One-shot interaction helper (item 027): returns `true` only the first time a tagged object is used.
    /// Switches and doors may also be toggled via `toggle_interactable`.
    pub fn use_once(&mut self, id: impl Into<String>, tag: InteractableTag) -> bool {
        let id = id.into();
        if matches!(
            self.entries.get(&id),
            Some(WorldDelta::Interactable { used: true, .. })
        ) {
            return false;
        }
        self.apply(
            id,
            WorldDelta::Interactable {
                tag,
                used: true,
                state_code: 1,
            },
        )
    }

    /// Toggles a switch or door exactly once per call and persists state code `0 <-> 1`.
    pub fn toggle_interactable(
        &mut self,
        id: impl Into<String>,
        tag: InteractableTag,
    ) -> Option<u8> {
        if !matches!(tag, InteractableTag::Switch | InteractableTag::Door) {
            return None;
        }
        let id = id.into();
        let next = match self.entries.get(&id) {
            Some(WorldDelta::Interactable { state_code: 1, .. }) => 0,
            _ => 1,
        };
        self.apply(
            id,
            WorldDelta::Interactable {
                tag,
                used: true,
                state_code: next,
            },
        );
        Some(next)
    }

    /// Advances a destructible surface deterministically and returns the new state.
    pub fn damage_surface(
        &mut self,
        id: impl Into<String>,
        material: BreakableMaterial,
        high_force: bool,
        opening_w_m: f64,
        opening_h_m: f64,
    ) -> Option<DestructionState> {
        let id = id.into();
        let prev = match self.entries.get(&id) {
            Some(WorldDelta::BrokenSurface { state, .. }) => *state,
            _ => DestructionState::Intact,
        };
        let next = prev.apply_hit(high_force);
        let ok = self.apply(
            id,
            WorldDelta::BrokenSurface {
                material,
                state: next,
                opening_w_m: if next.is_open() { opening_w_m } else { 0.0 },
                opening_h_m: if next.is_open() { opening_h_m } else { 0.0 },
            },
        );
        ok.then_some(next)
    }

    /// Validates all persisted records contain legal bounds and unique history entries.
    pub fn is_valid(&self) -> bool {
        if self.entries.len() != self.order.len() {
            return false;
        }
        self.order.iter().all(|id| self.entries.contains_key(id))
            && self.entries.iter().all(|(id, delta)| {
                !id.trim().is_empty()
                    && match delta {
                        WorldDelta::Corpse { x, z, yaw, .. }
                        | WorldDelta::MovedItem { x, z, yaw, .. } => valid_world_pose(*x, *z, *yaw),
                        WorldDelta::BrokenSurface {
                            opening_w_m,
                            opening_h_m,
                            ..
                        } => {
                            opening_w_m.is_finite()
                                && opening_h_m.is_finite()
                                && *opening_w_m >= 0.0
                                && *opening_h_m >= 0.0
                        }
                        WorldDelta::Interactable { .. } => true,
                    }
            })
    }

    /// Deterministic semantic state hash (excluding wall-clock/render data) using FNV-1a 64-bit.
    /// Floats are quantized to millimetres / milliradians so JSON round-trips and cross-host
    /// replays produce identical hashes without 1-ULP drift.
    pub fn state_hash(&self) -> String {
        let mut h: u64 = 0xcbf29ce484222325;
        let mut feed = |bytes: &[u8]| {
            for &b in bytes {
                h ^= u64::from(b);
                h = h.wrapping_mul(0x100000001b3);
            }
        };
        let q = |v: f64| (v * 1000.0).round() as i64;
        for (id, delta) in &self.entries {
            feed(id.as_bytes());
            feed(&[0x1f]);
            match delta {
                WorldDelta::Corpse { x, z, yaw, pose } => {
                    feed(b"C");
                    feed(&q(*x).to_le_bytes());
                    feed(&q(*z).to_le_bytes());
                    feed(&q(*yaw).to_le_bytes());
                    feed(pose.as_bytes());
                }
                WorldDelta::MovedItem { x, z, yaw, removed } => {
                    feed(b"M");
                    feed(&q(*x).to_le_bytes());
                    feed(&q(*z).to_le_bytes());
                    feed(&q(*yaw).to_le_bytes());
                    feed(&[u8::from(*removed)]);
                }
                WorldDelta::BrokenSurface {
                    material,
                    state,
                    opening_w_m,
                    opening_h_m,
                } => {
                    feed(b"B");
                    feed(&[*material as u8, *state as u8]);
                    feed(&q(*opening_w_m).to_le_bytes());
                    feed(&q(*opening_h_m).to_le_bytes());
                }
                WorldDelta::Interactable {
                    tag,
                    used,
                    state_code,
                } => {
                    feed(b"I");
                    feed(&[*tag as u8, u8::from(*used), *state_code]);
                }
            }
            feed(&[0x1e]);
        }
        format!("{h:016x}")
    }
}

fn valid_world_pose(x: f64, z: f64, yaw: f64) -> bool {
    x.is_finite()
        && z.is_finite()
        && yaw.is_finite()
        && (0.0..=VALLEY_WIDTH_KM * 1000.0).contains(&x)
        && (0.0..=VALLEY_HEIGHT_KM * 1000.0).contains(&z)
}

/// Unified streaming cell manifest metadata (item 029).
/// Terrain, roads, vegetation, props, buildings, and collision all bind to one sector key.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CellManifestEntry {
    pub sector: SectorCoord,
    pub district: DistrictId,
    pub west_m: f64,
    pub south_m: f64,
    pub east_m: f64,
    pub north_m: f64,
    /// Shared corner heights (SW, SE, NW, NE) in metres so adjacent tiles match exactly.
    pub corner_heights_m: [f64; 4],
    pub site_ids: Vec<String>,
    pub has_collision: bool,
    pub has_art: bool,
}

/// Builds a deterministic cell manifest for every valid 250 m sector in the 8 × 6 km valley.
pub fn build_cell_manifest() -> Vec<CellManifestEntry> {
    use crate::systems::terrain::elevation_at;
    let mut cells = Vec::with_capacity(SECTOR_COLS * SECTOR_ROWS);
    for row in 0..SECTOR_ROWS as u8 {
        for col in 0..SECTOR_COLS as u8 {
            let west_m = f64::from(col) * SECTOR_SIZE_M;
            let south_m = f64::from(row) * SECTOR_SIZE_M;
            let east_m = west_m + SECTOR_SIZE_M;
            let north_m = south_m + SECTOR_SIZE_M;
            let km = |x: f64, z: f64| KmCoord {
                east: x / 1000.0,
                north: z / 1000.0,
            };
            let sw = elevation_at(km(west_m, south_m));
            let se = elevation_at(km(east_m, south_m));
            let nw = elevation_at(km(west_m, north_m));
            let ne = elevation_at(km(east_m, north_m));
            let district = km(west_m + SECTOR_SIZE_M * 0.5, south_m + SECTOR_SIZE_M * 0.5)
                .district()
                .unwrap_or(DistrictId::I);

            let mut site_ids = Vec::new();
            let inside = |c: KmCoord| {
                let x = c.east * 1000.0;
                let z = c.north * 1000.0;
                x >= west_m && x < east_m && z >= south_m && z < north_m
            };
            for l in crate::valley::atlas::LANDMARKS {
                if inside(l.coord) {
                    site_ids.push(format!("{}{}", l.id.district.code(), l.id.number));
                }
            }
            for o in crate::valley::atlas::OUTPOSTS {
                if inside(o.coord()) {
                    site_ids.push(format!("{}{}", o.id.district.code(), o.id.number));
                }
            }
            for h in crate::valley::homes::HOMES {
                if inside(h.coord()) {
                    site_ids.push(h.id.to_string());
                }
            }
            cells.push(CellManifestEntry {
                sector: SectorCoord { col, row },
                district,
                west_m,
                south_m,
                east_m,
                north_m,
                corner_heights_m: [sw, se, nw, ne],
                site_ids,
                has_collision: true,
                has_art: true,
            });
        }
    }
    cells
}

/// Checks shared border height error across all 768 cells (target <= 0.01 m).
pub fn max_cell_border_height_error_m(cells: &[CellManifestEntry]) -> f64 {
    let mut map: BTreeMap<(u8, u8), &CellManifestEntry> = BTreeMap::new();
    for c in cells {
        map.insert((c.sector.col, c.sector.row), c);
    }
    let mut max_err = 0.0f64;
    for c in cells {
        if let Some(east) = map.get(&(c.sector.col + 1, c.sector.row)) {
            max_err = max_err
                .max((c.corner_heights_m[1] - east.corner_heights_m[0]).abs())
                .max((c.corner_heights_m[3] - east.corner_heights_m[2]).abs());
        }
        if let Some(north) = map.get(&(c.sector.col, c.sector.row + 1)) {
            max_err = max_err
                .max((c.corner_heights_m[2] - north.corner_heights_m[0]).abs())
                .max((c.corner_heights_m[3] - north.corner_heights_m[1]).abs());
        }
    }
    max_err
}
