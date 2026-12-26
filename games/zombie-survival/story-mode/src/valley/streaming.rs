//! 250 m streaming sector grid (32 × 24), live neighborhood, velocity preview,
//! pin guards, and persistent moved-crowd summaries.

use super::{KmCoord, VALLEY_HEIGHT_KM, VALLEY_WIDTH_KM};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Width and height of each streaming sector in meters.
pub const SECTOR_SIZE_M: f64 = 250.0;
/// Number of sector columns east-west (8000 / 250 = 32).
pub const SECTOR_COLS: usize = 32;
/// Number of sector rows north-south (6000 / 250 = 24).
pub const SECTOR_ROWS: usize = 24;
/// Total number of streaming sectors across the valley rectangle.
pub const TOTAL_SECTORS: usize = SECTOR_COLS * SECTOR_ROWS;

/// Coordinate of a 250 m streaming sector.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SectorCoord {
    pub col: u8,
    pub row: u8,
}

impl SectorCoord {
    /// Converts a valley km coordinate into its containing 250 m sector.
    pub fn from_km(coord: KmCoord) -> Option<Self> {
        if !coord.in_bounds() {
            return None;
        }
        let col =
            ((coord.east * 1000.0 / SECTOR_SIZE_M).floor() as usize).min(SECTOR_COLS - 1) as u8;
        let row =
            ((coord.north * 1000.0 / SECTOR_SIZE_M).floor() as usize).min(SECTOR_ROWS - 1) as u8;
        Some(Self { col, row })
    }

    /// Center of this sector in valley kilometers.
    pub fn center_km(self) -> KmCoord {
        KmCoord {
            east: ((f64::from(self.col) + 0.5) * SECTOR_SIZE_M) / 1000.0,
            north: ((f64::from(self.row) + 0.5) * SECTOR_SIZE_M) / 1000.0,
        }
    }

    /// True if within the 32 × 24 grid.
    pub fn is_valid(self) -> bool {
        (self.col as usize) < SECTOR_COLS && (self.row as usize) < SECTOR_ROWS
    }
}

/// Reason a sector cannot be unloaded mid-motion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SectorPinReason {
    OccupiedVehicle,
    ActivePursuit,
    QuestMechanism,
}

/// Compact representation of a crowd that moved across a sector boundary.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedCrowd {
    pub count: u16,
    pub kind: String,
    pub destination: KmCoordKey,
    pub last_crossing_tick: u64,
}

/// Fixed-point millimeter-scaled km coordinate key for deterministic serialization.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KmCoordKey {
    pub east_m: i32,
    pub north_m: i32,
}

impl From<KmCoord> for KmCoordKey {
    fn from(c: KmCoord) -> Self {
        Self {
            east_m: (c.east * 1000.0).round() as i32,
            north_m: (c.north * 1000.0).round() as i32,
        }
    }
}

/// Live neighborhood state tracking active 3 × 3 sectors, 2-sector velocity preview,
/// and pinned sectors that must not unload.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct StreamingWindow {
    pub live: BTreeSet<SectorCoord>,
    pub preview: BTreeSet<SectorCoord>,
    pub pinned: BTreeSet<(SectorCoord, SectorPinReason)>,
    pub saved_crowds: Vec<SavedCrowd>,
}

impl StreamingWindow {
    /// Computes the 3 × 3 neighborhood centered on `center` plus up to 2 preview sectors
    /// along the normalized velocity vector `(vx, vy)`.
    pub fn compute_window(
        center: KmCoord,
        velocity_mps: (f64, f64),
    ) -> (BTreeSet<SectorCoord>, BTreeSet<SectorCoord>) {
        let mut live = BTreeSet::new();
        let mut preview = BTreeSet::new();
        let Some(c) = SectorCoord::from_km(center) else {
            return (live, preview);
        };
        for dc in -1i16..=1 {
            for dr in -1i16..=1 {
                let nc = i16::from(c.col) + dc;
                let nr = i16::from(c.row) + dr;
                if (0..SECTOR_COLS as i16).contains(&nc) && (0..SECTOR_ROWS as i16).contains(&nr) {
                    live.insert(SectorCoord {
                        col: nc as u8,
                        row: nr as u8,
                    });
                }
            }
        }
        let speed = velocity_mps.0.hypot(velocity_mps.1);
        if speed > 0.01 {
            let ux = velocity_mps.0 / speed;
            let uy = velocity_mps.1 / speed;
            let mut step = 1usize;
            while preview.len() < 2 && step <= 4 {
                let dist_km = (step as f64 * SECTOR_SIZE_M) / 1000.0;
                let probe = KmCoord {
                    east: (center.east + ux * dist_km).clamp(0.0, VALLEY_WIDTH_KM),
                    north: (center.north + uy * dist_km).clamp(0.0, VALLEY_HEIGHT_KM),
                };
                if let Some(sc) = SectorCoord::from_km(probe)
                    && !live.contains(&sc)
                {
                    preview.insert(sc);
                }
                step += 1;
            }
        }
        (live, preview)
    }

    /// Pins a sector so it cannot unload while a vehicle, pursuit, or quest mechanism is active.
    pub fn pin(&mut self, sector: SectorCoord, reason: SectorPinReason) {
        if sector.is_valid() {
            self.pinned.insert((sector, reason));
            self.live.insert(sector);
            self.preview.remove(&sector);
        }
    }

    /// Releases a specific pin reason from a sector.
    pub fn unpin(&mut self, sector: SectorCoord, reason: SectorPinReason) {
        self.pinned.remove(&(sector, reason));
    }

    /// Returns true if the sector is pinned for any reason.
    pub fn is_pinned(&self, sector: SectorCoord) -> bool {
        self.pinned.iter().any(|(s, _)| *s == sector)
    }

    /// Updates the streaming window, retaining any pinned sectors even outside the 3 × 3 ring.
    pub fn update(&mut self, center: KmCoord, velocity_mps: (f64, f64)) {
        let (mut live, mut preview) = Self::compute_window(center, velocity_mps);
        for &(sec, _) in &self.pinned {
            live.insert(sec);
            preview.remove(&sec);
        }
        self.live = live;
        self.preview = preview;
    }

    /// Attempts to unload `sector`. Returns false if pinned.
    pub fn try_unload(&mut self, sector: SectorCoord) -> bool {
        if self.is_pinned(sector) {
            return false;
        }
        self.live.remove(&sector)
    }

    /// Records a crowd moving across a sector boundary for persistence.
    pub fn record_crowd(&mut self, crowd: SavedCrowd) {
        self.saved_crowds.push(crowd);
    }

    /// Approximate in-memory footprint in bytes of the live window, preview ring, pins, and saved crowds.
    pub fn estimated_memory_bytes(&self) -> usize {
        let base = std::mem::size_of::<Self>();
        let live_b = self.live.len() * (std::mem::size_of::<SectorCoord>() + 24);
        let preview_b = self.preview.len() * (std::mem::size_of::<SectorCoord>() + 24);
        let pin_b =
            self.pinned.len() * (std::mem::size_of::<(SectorCoord, SectorPinReason)>() + 24);
        let crowd_b: usize = self
            .saved_crowds
            .iter()
            .map(|c| std::mem::size_of::<SavedCrowd>() + c.kind.len())
            .sum();
        base + live_b + preview_b + pin_b + crowd_b
    }

    /// Runs a deterministic benchmark stepping across the first 9 sectors (3×3 neighborhood around Sector 07)
    /// and returns real measured counts, update time, memory footprint, and covered area in km².
    pub fn measure_first_nine_sectors(iterations: usize) -> ValleyMetrics {
        let mut window = Self::default();
        let center = super::SECTOR_07_CENTER_KM;
        let iters = iterations.max(1);
        let start = std::time::Instant::now();
        for i in 0..iters {
            let phase = (i % 9) as f64;
            let dx = ((phase % 3.0) - 1.0) * 0.125;
            let dn = ((phase / 3.0).floor() - 1.0) * 0.125;
            window.update(
                KmCoord {
                    east: (center.east + dx).clamp(0.0, VALLEY_WIDTH_KM),
                    north: (center.north + dn).clamp(0.0, VALLEY_HEIGHT_KM),
                },
                (3.0, 0.5),
            );
        }
        let elapsed = start.elapsed();
        let sector_area_km2 = (SECTOR_SIZE_M * SECTOR_SIZE_M) / 1_000_000.0;
        let live_count = window.live.len();
        let preview_count = window.preview.len();
        ValleyMetrics {
            live_sectors: live_count,
            preview_sectors: preview_count,
            total_sectors_in_valley: TOTAL_SECTORS,
            live_area_km2: live_count as f64 * sector_area_km2,
            total_planning_area_km2: super::VALLEY_TOTAL_AREA_KM2,
            target_traversable_km2: super::VALLEY_TARGET_TRAVERSABLE_KM2,
            avg_update_nanos: elapsed.as_nanos() / (iters as u128),
            window_memory_bytes: window.estimated_memory_bytes(),
        }
    }
}

/// Measured streaming and footprint telemetry reported by the valley exit test and browser view.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ValleyMetrics {
    pub live_sectors: usize,
    pub preview_sectors: usize,
    pub total_sectors_in_valley: usize,
    pub live_area_km2: f64,
    pub total_planning_area_km2: f64,
    pub target_traversable_km2: f64,
    pub avg_update_nanos: u128,
    pub window_memory_bytes: usize,
}
