//! Memory pool budgets, lifetime tracking, device profile presets, leak auditing,
//! and fence-gated rotating frame scratch arenas (`docs/logic/12.3`, `18.2`).

use crate::InfraError;
use std::collections::BTreeMap;

/// Allocation lifetime and subsystem pool category (`docs/logic/12.3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MemoryPoolKind {
    /// Version tables, stable registries, device descriptions, service pools.
    Persistent,
    /// Component storage and spatial data scoped to a scene generation.
    Scene,
    /// Transient per-frame extracted records and lists.
    Frame,
    /// Compressed staging input during asset load.
    StreamingCompressed,
    /// Decoded CPU asset data awaiting upload or consumption.
    StreamingDecoded,
    /// GPU staging upload buffers.
    GpuStaging,
    /// Resident GPU meshes, textures, and targets.
    GpuResidency,
    /// Preallocated audio sample rings and decoded bank memory.
    Audio,
    /// Protected reserve kept exclusively for critical save completion and recovery.
    CriticalSaveReserve,
}

impl MemoryPoolKind {
    /// Human-readable pool label for diagnostics.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Persistent => "persistent",
            Self::Scene => "scene",
            Self::Frame => "frame",
            Self::StreamingCompressed => "streaming_compressed",
            Self::StreamingDecoded => "streaming_decoded",
            Self::GpuStaging => "gpu_staging",
            Self::GpuResidency => "gpu_residency",
            Self::Audio => "audio",
            Self::CriticalSaveReserve => "critical_save_reserve",
        }
    }
}

/// Device profile memory and texture budgets matching `docs/logic/18.2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceProfileBudgets {
    /// Profile identifier.
    pub name: &'static str,
    /// Target frame rate in Hz.
    pub target_fps: u32,
    /// Total working set budget in bytes.
    pub working_set_bytes: u64,
    /// Texture pool budget in bytes (`0` for headless hosts).
    pub texture_pool_bytes: u64,
    /// Reserved critical save headroom in bytes.
    pub critical_save_reserve_bytes: u64,
}

const MIB: u64 = 1024 * 1024;
const GIB: u64 = 1024 * MIB;

impl DeviceProfileBudgets {
    /// Android baseline, 4 GB device, 30 fps at 720p.
    pub const ANDROID_BASELINE: Self = Self {
        name: "android-baseline",
        target_fps: 30,
        working_set_bytes: 650 * MIB,
        texture_pool_bytes: 200 * MIB,
        critical_save_reserve_bytes: 8 * MIB,
    };

    /// Android performance, 8 GB device, 60 fps at dynamic 900p.
    pub const ANDROID_PERFORMANCE: Self = Self {
        name: "android-performance",
        target_fps: 60,
        working_set_bytes: 1000 * MIB,
        texture_pool_bytes: 360 * MIB,
        critical_save_reserve_bytes: 16 * MIB,
    };

    /// Integrated desktop web browser, 60 fps at 720p.
    pub const DESKTOP_WEB: Self = Self {
        name: "desktop-web",
        target_fps: 60,
        working_set_bytes: 512 * MIB,
        texture_pool_bytes: 160 * MIB,
        critical_save_reserve_bytes: 8 * MIB,
    };

    /// PC high, 6 GB discrete GPU, 60 fps at 1080p.
    pub const PC_HIGH: Self = Self {
        name: "pc-high",
        target_fps: 60,
        working_set_bytes: 5 * GIB / 2,  // 2.5 GiB
        texture_pool_bytes: 5 * GIB / 4, // 1.25 GiB
        critical_save_reserve_bytes: 32 * MIB,
    };

    /// Linux match host, eight seats, 60 ticks/s, zero texture pool.
    pub const LINUX_HOST: Self = Self {
        name: "linux-host",
        target_fps: 60,
        working_set_bytes: 256 * MIB,
        texture_pool_bytes: 0,
        critical_save_reserve_bytes: 8 * MIB,
    };
}

/// Active reservation handle returned by [`MemoryBudget::reserve`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BudgetReservation {
    /// Unique reservation handle ID.
    pub id: u64,
    /// Pool charged for this reservation.
    pub pool: MemoryPoolKind,
    /// Reserved byte count.
    pub bytes: u64,
    /// Scene generation owning this reservation (`0` for persistent).
    pub generation: u64,
}

#[derive(Debug, Default, Clone, Copy)]
struct PoolState {
    limit_bytes: Option<u64>,
    current_bytes: u64,
    peak_bytes: u64,
    denied_requests: u64,
}

/// Telemetry snapshot of one or all memory pools.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllocationReport {
    /// Total currently live bytes across all pools.
    pub total_current_bytes: u64,
    /// Total peak simultaneous bytes observed.
    pub total_peak_bytes: u64,
    /// Number of currently unreleased reservation handles.
    pub outstanding_handles: usize,
    /// Per-pool `(current, peak, limit, denied)` breakdown.
    pub pools: BTreeMap<MemoryPoolKind, (u64, u64, u64, u64)>,
}

/// Deterministic memory budget ledger accounting for peak overlap, critical reserves, and leaks.
#[derive(Debug, Clone)]
pub struct MemoryBudget {
    total_limit_bytes: u64,
    total_current_bytes: u64,
    total_peak_bytes: u64,
    critical_reserve_bytes: u64,
    pools: BTreeMap<MemoryPoolKind, PoolState>,
    active: BTreeMap<u64, (MemoryPoolKind, u64, u64)>,
    next_id: u64,
}

impl MemoryBudget {
    /// Creates a budget tracker with an overall working-set cap and protected save reserve.
    pub fn new(total_limit_bytes: u64, critical_reserve_bytes: u64) -> Self {
        Self {
            total_limit_bytes,
            total_current_bytes: 0,
            total_peak_bytes: 0,
            critical_reserve_bytes: critical_reserve_bytes.min(total_limit_bytes),
            pools: BTreeMap::new(),
            active: BTreeMap::new(),
            next_id: 1,
        }
    }

    /// Configures a dedicated per-pool cap (`0` explicitly forbids allocations in that pool).
    pub fn set_pool_limit(&mut self, pool: MemoryPoolKind, limit_bytes: u64) {
        self.pools.entry(pool).or_default().limit_bytes = Some(limit_bytes);
    }

    /// Clears a dedicated per-pool cap so the pool is bounded only by global headroom.
    pub fn clear_pool_limit(&mut self, pool: MemoryPoolKind) {
        if let Some(state) = self.pools.get_mut(&pool) {
            state.limit_bytes = None;
        }
    }

    /// Builds a tracker from a [`DeviceProfileBudgets`] preset.
    pub fn from_profile(profile: DeviceProfileBudgets) -> Self {
        let mut budget = Self::new(
            profile.working_set_bytes,
            profile.critical_save_reserve_bytes,
        );
        budget.set_pool_limit(
            MemoryPoolKind::CriticalSaveReserve,
            profile.critical_save_reserve_bytes,
        );
        budget.set_pool_limit(MemoryPoolKind::GpuResidency, profile.texture_pool_bytes);
        budget
    }

    /// Available global bytes for normal (non-critical-save) allocations without double-charging
    /// bytes already consumed inside [`MemoryPoolKind::CriticalSaveReserve`].
    pub fn available_normal_bytes(&self) -> u64 {
        let critical_used = self
            .pools
            .get(&MemoryPoolKind::CriticalSaveReserve)
            .map_or(0, |s| s.current_bytes);
        let non_critical_used = self.total_current_bytes.saturating_sub(critical_used);
        let reserved_headroom = self.critical_reserve_bytes.max(critical_used);
        self.total_limit_bytes
            .saturating_sub(reserved_headroom)
            .saturating_sub(non_critical_used)
    }

    /// Available bytes inside a specific pool (capped by global headroom).
    pub fn available_in_pool(&self, pool: MemoryPoolKind) -> u64 {
        let global = if pool == MemoryPoolKind::CriticalSaveReserve {
            self.total_limit_bytes
                .saturating_sub(self.total_current_bytes)
        } else {
            self.available_normal_bytes()
        };
        match self.pools.get(&pool).and_then(|s| s.limit_bytes) {
            Some(limit) => {
                let current = self.pools.get(&pool).map_or(0, |s| s.current_bytes);
                global.min(limit.saturating_sub(current))
            }
            None => global,
        }
    }

    /// Reserves `bytes` in `pool` tagged with `generation`, rejecting overflow before mutation.
    pub fn reserve(
        &mut self,
        pool: MemoryPoolKind,
        bytes: u64,
        generation: u64,
    ) -> Result<BudgetReservation, InfraError> {
        let avail = self.available_in_pool(pool);
        if bytes > avail {
            self.pools.entry(pool).or_default().denied_requests += 1;
            return Err(InfraError::BudgetExhausted {
                pool: pool.label().into(),
                requested: bytes,
                available: avail,
            });
        }
        let next_total = self.total_current_bytes.checked_add(bytes).ok_or_else(|| {
            InfraError::BudgetExhausted {
                pool: pool.label().into(),
                requested: bytes,
                available: avail,
            }
        })?;
        let state = self.pools.entry(pool).or_default();
        let next_pool = state.current_bytes.saturating_add(bytes);
        state.current_bytes = next_pool;
        state.peak_bytes = state.peak_bytes.max(next_pool);

        self.total_current_bytes = next_total;
        self.total_peak_bytes = self.total_peak_bytes.max(next_total);

        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(1);
        self.active.insert(id, (pool, bytes, generation));
        Ok(BudgetReservation {
            id,
            pool,
            bytes,
            generation,
        })
    }

    /// Releases a previously issued reservation. Double-release is a safe no-op returning `false`.
    pub fn release(&mut self, reservation: BudgetReservation) -> bool {
        let Some((pool, bytes, _)) = self.active.remove(&reservation.id) else {
            return false;
        };
        if let Some(state) = self.pools.get_mut(&pool) {
            state.current_bytes = state.current_bytes.saturating_sub(bytes);
        }
        self.total_current_bytes = self.total_current_bytes.saturating_sub(bytes);
        true
    }

    /// Releases all reservations belonging to `generation` (used when a scene finishes teardown).
    pub fn release_generation(&mut self, generation: u64) -> usize {
        let ids: Vec<u64> = self
            .active
            .iter()
            .filter_map(|(&id, &(_, _, item_gen))| (item_gen == generation).then_some(id))
            .collect();
        for id in &ids {
            if let Some((pool, bytes, _)) = self.active.remove(id) {
                if let Some(state) = self.pools.get_mut(&pool) {
                    state.current_bytes = state.current_bytes.saturating_sub(bytes);
                }
                self.total_current_bytes = self.total_current_bytes.saturating_sub(bytes);
            }
        }
        ids.len()
    }

    /// Current number of live unreleased handles.
    pub fn outstanding_handles(&self) -> usize {
        self.active.len()
    }

    /// Produces a deterministic telemetry snapshot (`u64::MAX` denotes no per-pool cap).
    pub fn report(&self) -> AllocationReport {
        let pools = self
            .pools
            .iter()
            .map(|(&k, s)| {
                (
                    k,
                    (
                        s.current_bytes,
                        s.peak_bytes,
                        s.limit_bytes.unwrap_or(u64::MAX),
                        s.denied_requests,
                    ),
                )
            })
            .collect();
        AllocationReport {
            total_current_bytes: self.total_current_bytes,
            total_peak_bytes: self.total_peak_bytes,
            outstanding_handles: self.active.len(),
            pools,
        }
    }
}

/// Safe aligned linear byte bump arena for per-frame scratch allocations (`docs/logic/12.3`).
#[derive(Debug, Clone)]
pub struct FrameBumpArena {
    storage: Vec<u8>,
    cursor: usize,
    peak: usize,
}

impl FrameBumpArena {
    /// Creates a bump arena with fixed `capacity_bytes`.
    pub fn new(capacity_bytes: usize) -> Self {
        Self {
            storage: vec![0u8; capacity_bytes],
            cursor: 0,
            peak: 0,
        }
    }

    /// Allocates an aligned mutable slice of `len` zeroed bytes, returning `None` if exhausted.
    pub fn alloc_aligned(&mut self, len: usize, align: usize) -> Option<&mut [u8]> {
        let a = align.max(1).next_power_of_two();
        let aligned = self.cursor.checked_add(a - 1)? & !(a - 1);
        let end = aligned.checked_add(len)?;
        if end > self.storage.len() {
            return None;
        }
        self.cursor = end;
        self.peak = self.peak.max(end);
        let slice = &mut self.storage[aligned..end];
        slice.fill(0);
        Some(slice)
    }

    /// Copies `data` into the arena with the requested power-of-two alignment.
    pub fn push_bytes(&mut self, data: &[u8], align: usize) -> Option<&[u8]> {
        let dst = self.alloc_aligned(data.len(), align)?;
        dst.copy_from_slice(data);
        Some(dst)
    }

    /// Resets the cursor to zero in O(1) while retaining backing memory.
    pub fn reset(&mut self) {
        self.cursor = 0;
    }

    /// Bytes currently allocated since the last reset.
    pub const fn used_bytes(&self) -> usize {
        self.cursor
    }

    /// High-water mark observed across frames.
    pub const fn peak_bytes(&self) -> usize {
        self.peak
    }

    /// Total backing capacity in bytes.
    pub fn capacity_bytes(&self) -> usize {
        self.storage.len()
    }
}

/// One frame scratch slot guarded by active CPU reader count and a GPU completion fence (`12.3`).
#[derive(Debug)]
struct ScratchSlot<T> {
    items: Vec<T>,
    capacity: usize,
    cpu_readers: u32,
    gpu_fence: Option<u64>,
}

/// Rotating pool of linear frame scratch arenas reused only after CPU readers finish and
/// GPU completion fences pass (`docs/logic/12.3`, `01.3`).
#[derive(Debug)]
pub struct RotatingFrameArenas<T> {
    slots: Vec<ScratchSlot<T>>,
    current: usize,
    completed_gpu_fence: u64,
}

impl<T> RotatingFrameArenas<T> {
    /// Creates `slot_count` arenas each with an element cap `capacity`.
    pub fn new(slot_count: usize, capacity: usize) -> Result<Self, InfraError> {
        if slot_count == 0 || capacity == 0 {
            return Err(InfraError::Invalid(
                "arena slot_count and capacity must be > 0",
            ));
        }
        let mut slots = Vec::with_capacity(slot_count);
        for _ in 0..slot_count {
            slots.push(ScratchSlot {
                items: Vec::with_capacity(capacity),
                capacity,
                cpu_readers: 0,
                gpu_fence: None,
            });
        }
        Ok(Self {
            slots,
            current: 0,
            completed_gpu_fence: 0,
        })
    }

    /// Advances the completed GPU fence value, unlocking older arenas for reuse.
    pub fn notify_gpu_fence_completed(&mut self, fence: u64) {
        self.completed_gpu_fence = self.completed_gpu_fence.max(fence);
    }

    /// Rotates to the next reusable arena and clears it. Returns an error if all slots are still fenced.
    pub fn begin_frame(&mut self) -> Result<usize, InfraError> {
        for offset in 1..=self.slots.len() {
            let idx = (self.current + offset) % self.slots.len();
            let slot = &self.slots[idx];
            let gpu_done = slot.gpu_fence.is_none_or(|f| self.completed_gpu_fence >= f);
            if slot.cpu_readers == 0 && gpu_done {
                self.current = idx;
                self.slots[idx].items.clear();
                self.slots[idx].gpu_fence = None;
                return Ok(idx);
            }
        }
        Err(InfraError::QueueFull)
    }

    /// Pushes one transient item into arena `slot_idx`.
    pub fn push(&mut self, slot_idx: usize, value: T) -> Result<usize, InfraError> {
        let slot = self
            .slots
            .get_mut(slot_idx)
            .ok_or(InfraError::Invalid("invalid arena slot"))?;
        if slot.cpu_readers != 0 || slot.gpu_fence.is_some() {
            return Err(InfraError::Invalid("frame arena is in use"));
        }
        if slot.items.len() >= slot.capacity {
            return Err(InfraError::BudgetExhausted {
                pool: "frame_arena".into(),
                requested: 1,
                available: 0,
            });
        }
        let index = slot.items.len();
        slot.items.push(value);
        Ok(index)
    }

    /// Acquires a CPU reader pin on `slot_idx` so it cannot be reused until released.
    pub fn add_cpu_reader(&mut self, slot_idx: usize) {
        if let Some(slot) = self.slots.get_mut(slot_idx) {
            slot.cpu_readers = slot.cpu_readers.saturating_add(1);
        }
    }

    /// Releases a CPU reader pin on `slot_idx`.
    pub fn release_cpu_reader(&mut self, slot_idx: usize) {
        if let Some(slot) = self.slots.get_mut(slot_idx) {
            slot.cpu_readers = slot.cpu_readers.saturating_sub(1);
        }
    }

    /// Attaches a GPU submission fence guarding `slot_idx` until completion.
    pub fn tag_gpu_fence(&mut self, slot_idx: usize, fence: u64) {
        if let Some(slot) = self.slots.get_mut(slot_idx) {
            slot.gpu_fence = Some(slot.gpu_fence.map_or(fence, |previous| previous.max(fence)));
        }
    }

    /// Reads slice contents of arena `slot_idx`.
    pub fn items(&self, slot_idx: usize) -> Option<&[T]> {
        self.slots.get(slot_idx).map(|s| s.items.as_slice())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_budget_protects_critical_save_reserve_and_tracks_peak() {
        let mut budget = MemoryBudget::new(100, 20);
        let r1 = budget
            .reserve(MemoryPoolKind::StreamingDecoded, 60, 1)
            .unwrap();
        // Only 20 normal bytes left (20 reserved for critical saves).
        assert!(
            budget
                .reserve(MemoryPoolKind::StreamingDecoded, 25, 1)
                .is_err()
        );
        let save_res = budget
            .reserve(MemoryPoolKind::CriticalSaveReserve, 20, 1)
            .unwrap();
        assert_eq!(budget.outstanding_handles(), 2);
        assert!(budget.release(r1));
        assert!(!budget.release(r1));
        assert!(budget.release(save_res));
        assert_eq!(budget.report().total_peak_bytes, 80);
        assert_eq!(budget.outstanding_handles(), 0);
    }

    #[test]
    fn rotating_frame_arenas_wait_for_readers_and_gpu_fences() {
        let mut arenas = RotatingFrameArenas::<u32>::new(2, 4).unwrap();
        let a = arenas.begin_frame().unwrap();
        arenas.push(a, 10).unwrap();
        arenas.add_cpu_reader(a);
        assert!(arenas.push(a, 20).is_err());
        arenas.tag_gpu_fence(a, 5);
        arenas.tag_gpu_fence(a, 2);
        arenas.notify_gpu_fence_completed(2);

        let b = arenas.begin_frame().unwrap();
        arenas.tag_gpu_fence(b, 6);
        assert!(arenas.begin_frame().is_err());

        arenas.release_cpu_reader(a);
        assert!(arenas.push(a, 30).is_err());
        assert_eq!(arenas.items(a).unwrap(), &[10]);
        assert!(arenas.begin_frame().is_err());

        arenas.notify_gpu_fence_completed(5);
        assert_eq!(arenas.begin_frame().unwrap(), a);
        assert!(arenas.items(a).unwrap().is_empty());
    }
}
