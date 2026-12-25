//! Runtime resource manager with coalesced in-flight loads, cancelable claims,
//! peak pool-overlap serialization, corrupt-cache retry, uniform Watchdog preloading,
//! completion fencing, and deterministic LRU eviction (`docs/logic/10.3`).

use crate::AssetError;
use crate::id::{AssetId, PlatformVariantTag};
use rg_core::LocaleId;
use rg_infra::hash::{Sha256Digest, sha256};
use rg_infra::memory::{BudgetReservation, MemoryBudget, MemoryPoolKind};
use std::collections::{BTreeMap, BTreeSet};

/// Resolved runtime cache key (`docs/logic/10.3`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ResourceKey {
    /// Logical asset ID.
    pub asset_id: AssetId,
    /// Active manifest revision hash.
    pub revision_hash: Sha256Digest,
    /// Selected locale.
    pub locale: LocaleId,
    /// Selected device variant.
    pub variant: PlatformVariantTag,
    /// Graphics/audio device generation (invalidated on device loss).
    pub device_gen: u64,
}

/// Priority order during loading and pressure handling (`docs/logic/10.3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum LoadPriority {
    /// Required collision, scripts, navigation, rules.
    RequiredGameplay = 0,
    /// Critical hazard/footstep/dialogue audio cues.
    CriticalCue = 1,
    /// Minimum geometry/materials needed to enter play.
    MinVisual = 2,
    /// Optional high-res mips/decals/props.
    OptionalDetail = 3,
    /// Alternate locale voice packs.
    AltVoice = 4,
}

/// Handle identifying one caller's cancelable claim on a resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClaimId(pub u64);

/// Memory footprint across the four load/residency stages (`docs/logic/10.3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceFootprint {
    /// Compressed input buffer bytes.
    pub compressed_bytes: u64,
    /// Decoded CPU bytes.
    pub decoded_bytes: u64,
    /// GPU/audio staging buffer bytes.
    pub staging_bytes: u64,
    /// Final resident bytes (kept while loaded/cached).
    pub resident_bytes: u64,
}

impl ResourceFootprint {
    /// Simultaneous peak bytes if all three transient stages overlap.
    pub const fn overlap_peak_bytes(self) -> u64 {
        self.compressed_bytes
            .saturating_add(self.decoded_bytes)
            .saturating_add(self.staging_bytes)
    }

    /// Peak bytes when stages run serially (largest single stage).
    pub fn serialized_peak_bytes(self) -> u64 {
        self.compressed_bytes
            .max(self.decoded_bytes)
            .max(self.staging_bytes)
    }
}

/// Strategy selected by [`AssetManager::plan_load_stages`] under memory pressure (`10.3` example).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadStagePlan {
    /// Fits simultaneously without evicting anything.
    Overlapped,
    /// Evict listed unpinned cache keys, then load overlapped.
    EvictThenLoad(Vec<ResourceKey>),
    /// Serialize compressed -> decode -> upload stages to reduce peak overlap.
    SerializeStages,
    /// Evict unpinned cache AND serialize stages.
    EvictAndSerialize(Vec<ResourceKey>),
    /// Defer optional detail or request a smaller approved variant.
    DeferOrLowerVariant,
}

/// Loaded resource entry held inside [`AssetManager`].
#[derive(Debug, Clone)]
struct ResidentEntry {
    footprint: ResourceFootprint,
    priority: LoadPriority,
    pinned_match: bool,
    last_used_seq: u64,
    claims: BTreeSet<ClaimId>,
    pending_fence: Option<u64>,
    payload: Vec<u8>,
    reservations: Vec<BudgetReservation>,
}

/// Deterministic runtime resource manager implementing `docs/logic/10.3`.
#[derive(Debug)]
pub struct AssetManager {
    active_manifest_version: u64,
    device_gen: u64,
    next_claim_id: u64,
    use_seq: u64,
    completed_fence: u64,
    entries: BTreeMap<ResourceKey, ResidentEntry>,
    lru_order: BTreeSet<(u64, AssetId, ResourceKey)>,
    in_flight: BTreeMap<ResourceKey, BTreeSet<ClaimId>>,
    claim_to_key: BTreeMap<ClaimId, (ResourceKey, u64)>, // (key, claimant_gen)
    /// Number of cache hits observed.
    pub cache_hits: u64,
    /// Number of corrupt-cache evictions observed.
    pub corrupt_evictions: u64,
    /// Number of canceled in-flight loads (only when last claim dropped).
    pub canceled_loads: u64,
    /// Number of coalesced duplicate requests sharing an in-flight load.
    pub coalesced_requests: u64,
}

impl AssetManager {
    /// Creates an asset manager bound to `manifest_version` and `device_gen`.
    pub const fn new(manifest_version: u64, device_gen: u64) -> Self {
        Self {
            active_manifest_version: manifest_version,
            device_gen,
            next_claim_id: 1,
            use_seq: 0,
            completed_fence: 0,
            entries: BTreeMap::new(),
            lru_order: BTreeSet::new(),
            in_flight: BTreeMap::new(),
            claim_to_key: BTreeMap::new(),
            cache_hits: 0,
            corrupt_evictions: 0,
            canceled_loads: 0,
            coalesced_requests: 0,
        }
    }

    /// Advances the active manifest version (between sessions only).
    pub fn set_manifest_version(&mut self, manifest_version: u64) {
        if self.active_manifest_version != manifest_version {
            self.active_manifest_version = manifest_version;
            for waiters in std::mem::take(&mut self.in_flight).into_values() {
                if !waiters.is_empty() {
                    self.canceled_loads = self.canceled_loads.saturating_add(1);
                }
                for claim in waiters {
                    self.claim_to_key.remove(&claim);
                }
            }
        }
    }

    /// Bumps device generation after GPU/audio loss so old uploads cannot publish.
    pub fn bump_device_gen(&mut self, budget: &mut MemoryBudget) {
        self.device_gen = self.device_gen.saturating_add(1);
        // Fence values belong to a single device timeline.
        self.completed_fence = 0;
        let stale: Vec<ResourceKey> = self.entries.keys().cloned().collect();
        for key in stale {
            if let Some(entry) = self.entries.remove(&key) {
                self.lru_order
                    .remove(&(entry.last_used_seq, key.asset_id, key));
                for r in entry.reservations {
                    budget.release(r);
                }
            }
        }
        let canceled = std::mem::take(&mut self.in_flight);
        self.canceled_loads = self.canceled_loads.saturating_add(canceled.len() as u64);
        self.claim_to_key.clear();
    }

    /// Advances completed reader/GPU fence so retired entries become evictable.
    pub fn notify_fence_completed(&mut self, fence: u64) {
        self.completed_fence = self.completed_fence.max(fence);
        for entry in self.entries.values_mut() {
            if entry
                .pending_fence
                .is_some_and(|f| self.completed_fence >= f)
            {
                entry.pending_fence = None;
            }
        }
    }

    /// Computes a deterministic eviction/serialization plan (`docs/logic/10.3` 20 MiB vs 26 MiB example).
    pub fn plan_load_stages(
        &self,
        available_bytes: u64,
        footprint: ResourceFootprint,
        priority: LoadPriority,
    ) -> LoadStagePlan {
        let overlap = footprint.overlap_peak_bytes();
        if overlap <= available_bytes {
            return LoadStagePlan::Overlapped;
        }
        let mut reclaimed = 0u64;
        let mut to_evict = Vec::new();
        for (_, _, k) in &self.lru_order {
            let Some(e) = self.entries.get(k) else {
                continue;
            };
            if !e.claims.is_empty()
                || e.pinned_match
                || e.pending_fence.is_some()
                // Never evict required match assets to admit optional detail/higher mip!
                || (priority >= LoadPriority::OptionalDetail
                    && e.priority <= LoadPriority::MinVisual)
            {
                continue;
            }
            to_evict.push(k.clone());
            reclaimed = reclaimed.saturating_add(e.footprint.resident_bytes);
            if available_bytes.saturating_add(reclaimed) >= overlap {
                return LoadStagePlan::EvictThenLoad(to_evict);
            }
        }

        let serial = footprint.serialized_peak_bytes();
        if serial <= available_bytes {
            return LoadStagePlan::SerializeStages;
        }
        if available_bytes.saturating_add(reclaimed) >= serial {
            return LoadStagePlan::EvictAndSerialize(to_evict);
        }
        LoadStagePlan::DeferOrLowerVariant
    }

    /// Requests a claim on `key`, coalescing equal in-flight keys and hitting resident cache first.
    /// Returns `(claim_id, already_resident, started_new_load)`.
    pub fn request_claim(&mut self, key: ResourceKey, claimant_gen: u64) -> (ClaimId, bool, bool) {
        let claim = ClaimId(self.next_claim_id);
        self.next_claim_id = self.next_claim_id.wrapping_add(1).max(1);
        self.use_seq = self.use_seq.saturating_add(1);
        self.claim_to_key.insert(claim, (key.clone(), claimant_gen));

        if let Some(entry) = self.entries.get_mut(&key) {
            self.lru_order
                .remove(&(entry.last_used_seq, key.asset_id, key.clone()));
            entry.claims.insert(claim);
            entry.last_used_seq = self.use_seq;
            self.lru_order
                .insert((entry.last_used_seq, key.asset_id, key));
            self.cache_hits = self.cache_hits.saturating_add(1);
            return (claim, true, false);
        }
        let waiters = self.in_flight.entry(key).or_default();
        let started_new = waiters.is_empty();
        if !started_new {
            self.coalesced_requests = self.coalesced_requests.saturating_add(1);
        }
        waiters.insert(claim);
        (claim, false, started_new)
    }

    /// Publishes verified decoded payload iff manifest version, device generation, and at least
    /// one active claimant match (`docs/logic/10.3`).
    #[allow(clippy::too_many_arguments)]
    pub fn publish_loaded(
        &mut self,
        key: ResourceKey,
        manifest_version: u64,
        expected_hash: Sha256Digest,
        payload: Vec<u8>,
        footprint: ResourceFootprint,
        priority: LoadPriority,
        pinned_match: bool,
        budget: &mut MemoryBudget,
    ) -> Result<bool, AssetError> {
        if manifest_version != self.active_manifest_version || key.device_gen != self.device_gen {
            return Ok(false);
        }
        if sha256(&payload) != expected_hash {
            self.corrupt_evictions = self.corrupt_evictions.saturating_add(1);
            return Err(AssetError::Verification(
                "loaded payload hash mismatch".into(),
            ));
        }
        if self.in_flight.get(&key).is_none_or(BTreeSet::is_empty) {
            return Ok(false);
        }
        let res = budget.reserve(
            MemoryPoolKind::GpuResidency,
            footprint.resident_bytes,
            key.device_gen,
        )?;
        let claims = self
            .in_flight
            .remove(&key)
            .expect("waiters checked before reserving memory");
        self.use_seq = self.use_seq.saturating_add(1);
        if let Some(prev) = self.entries.get(&key) {
            self.lru_order
                .remove(&(prev.last_used_seq, key.asset_id, key.clone()));
        }
        self.lru_order
            .insert((self.use_seq, key.asset_id, key.clone()));
        self.entries.insert(
            key,
            ResidentEntry {
                footprint,
                priority,
                pinned_match,
                last_used_seq: self.use_seq,
                claims,
                pending_fence: None,
                payload,
                reservations: vec![res],
            },
        );
        Ok(true)
    }

    /// Drops one caller's claim. Cancels an in-flight load only when the LAST claimant leaves.
    /// Keeps the highest outstanding submission fence across all claimants.
    pub fn release_claim(&mut self, claim: ClaimId, fence: Option<u64>) -> bool {
        let Some((key, _)) = self.claim_to_key.remove(&claim) else {
            return false;
        };
        if let Some(waiters) = self.in_flight.get_mut(&key) {
            waiters.remove(&claim);
            if waiters.is_empty() {
                self.in_flight.remove(&key);
                self.canceled_loads = self.canceled_loads.saturating_add(1);
                return true;
            }
            return false;
        }
        if let Some(entry) = self.entries.get_mut(&key) {
            entry.claims.remove(&claim);
            entry.pending_fence = entry
                .pending_fence
                .max(fence.filter(|&f| f > self.completed_fence));
            return true;
        }
        false
    }

    /// Reads resident payload bytes if available and matching `claimant_gen`.
    pub fn get_for_claim(&self, claim: ClaimId, expected_claimant_gen: u64) -> Option<&[u8]> {
        let (key, claim_gen) = self.claim_to_key.get(&claim)?;
        if *claim_gen != expected_claimant_gen {
            return None;
        }
        self.entries.get(key).map(|e| e.payload.as_slice())
    }

    /// Fetches verified bytes with cache fallback and bounded retries from a trusted source (`10.3`).
    pub fn fetch_verified_with_retry(
        &mut self,
        expected_hash: Sha256Digest,
        max_retries: usize,
        mut read_cache: impl FnMut() -> Option<Vec<u8>>,
        mut evict_cache: impl FnMut(),
        mut fetch_trusted: impl FnMut(usize) -> Option<Vec<u8>>,
    ) -> Result<Vec<u8>, AssetError> {
        if let Some(cached) = read_cache() {
            if sha256(&cached) == expected_hash {
                return Ok(cached);
            }
            evict_cache();
            self.corrupt_evictions = self.corrupt_evictions.saturating_add(1);
        }
        for attempt in 0..=max_retries {
            if let Some(bytes) = fetch_trusted(attempt)
                && sha256(&bytes) == expected_hash
            {
                return Ok(bytes);
            }
        }
        Err(AssetError::Verification(
            "asset could not be verified within retry budget".into(),
        ))
    }

    /// Evicts unpinned, unclaimed, unfenced resources in deterministic LRU `(last_used_seq, asset_id)`
    /// order until `target_bytes` are freed.
    pub fn evict_lru(&mut self, target_bytes: u64, budget: &mut MemoryBudget) -> u64 {
        let mut freed = 0u64;
        let mut retired = Vec::new();
        for item @ (_, _, key) in &self.lru_order {
            if freed >= target_bytes {
                break;
            }
            let Some(entry) = self.entries.get(key) else {
                continue;
            };
            if !entry.claims.is_empty() || entry.pinned_match || entry.pending_fence.is_some() {
                continue;
            }
            freed = freed.saturating_add(entry.footprint.resident_bytes);
            retired.push(item.clone());
        }
        for item in retired {
            self.lru_order.remove(&item);
            if let Some(entry) = self.entries.remove(&item.2) {
                for reservation in entry.reservations {
                    budget.release(reservation);
                }
            }
        }
        freed
    }

    /// Returns `true` if `key` is currently resident.
    pub fn is_resident(&self, key: &ResourceKey) -> bool {
        self.entries.contains_key(key)
    }

    /// Uniformly preloads all Watchdog candidate assets together so no fetch reveals a selection (`10.2`, `17.3`).
    pub fn request_uniform_preload_group(
        &mut self,
        keys: &[ResourceKey],
        claimant_gen: u64,
    ) -> Vec<ClaimId> {
        let mut sorted = keys.to_vec();
        sorted.sort();
        sorted.dedup();
        sorted
            .into_iter()
            .map(|k| self.request_claim(k, claimant_gen).0)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(id: u128) -> ResourceKey {
        ResourceKey {
            asset_id: AssetId(id),
            revision_hash: sha256(&id.to_le_bytes()),
            locale: LocaleId::EN,
            variant: PlatformVariantTag::DesktopBc,
            device_gen: 1,
        }
    }

    #[test]
    fn earlier_claimant_fence_survives_last_release_and_cache_hit() {
        let mut mgr = AssetManager::new(1, 1);
        let mut budget = MemoryBudget::new(100, 0);
        let k = key(8);
        let (first, _, _) = mgr.request_claim(k.clone(), 1);
        let (last, _, _) = mgr.request_claim(k.clone(), 2);
        assert!(
            mgr.publish_loaded(
                k.clone(),
                1,
                sha256(b"test"),
                b"test".to_vec(),
                ResourceFootprint {
                    compressed_bytes: 0,
                    decoded_bytes: 0,
                    staging_bytes: 0,
                    resident_bytes: 4
                },
                LoadPriority::OptionalDetail,
                false,
                &mut budget
            )
            .unwrap()
        );
        mgr.release_claim(first, Some(9));
        mgr.release_claim(last, Some(4));
        mgr.notify_fence_completed(4);
        assert_eq!(mgr.evict_lru(4, &mut budget), 0);
        let (again, hit, _) = mgr.request_claim(k, 3);
        assert!(hit);
        mgr.release_claim(again, None);
        assert_eq!(mgr.evict_lru(4, &mut budget), 0);
        mgr.notify_fence_completed(9);
        assert_eq!(mgr.evict_lru(4, &mut budget), 4);
        assert!(mgr.lru_order.is_empty());
        assert_eq!(budget.outstanding_handles(), 0);
        mgr.bump_device_gen(&mut budget);
        assert_eq!(mgr.completed_fence, 0);
    }

    #[test]
    fn worked_example_20mib_available_vs_26mib_overlap() {
        let mib = 1024 * 1024;
        let mut mgr = AssetManager::new(1, 1);
        let mut budget = MemoryBudget::new(64 * mib, 0);
        // Existing evictable 6 MiB cache entry.
        let k_old = key(99);
        let (c_old, _, _) = mgr.request_claim(k_old.clone(), 1);
        mgr.publish_loaded(
            k_old,
            1,
            sha256(b"old"),
            b"old".to_vec(),
            ResourceFootprint {
                compressed_bytes: 0,
                decoded_bytes: 0,
                staging_bytes: 0,
                resident_bytes: 6 * mib,
            },
            LoadPriority::OptionalDetail,
            false,
            &mut budget,
        )
        .unwrap();
        mgr.release_claim(c_old, None);

        let load_fp = ResourceFootprint {
            compressed_bytes: 8 * mib,
            decoded_bytes: 12 * mib,
            staging_bytes: 6 * mib,
            resident_bytes: 6 * mib,
        };
        let plan = mgr.plan_load_stages(20 * mib, load_fp, LoadPriority::MinVisual);
        assert!(matches!(plan, LoadStagePlan::EvictThenLoad(ref v) if v.len() == 1));
    }

    #[test]
    fn two_rooms_share_one_mesh_and_last_claim_cancels() {
        let mut mgr = AssetManager::new(1, 1);
        let k = key(10);
        let (c1, hit1, new1) = mgr.request_claim(k.clone(), 1);
        let (c2, hit2, new2) = mgr.request_claim(k.clone(), 2);
        assert!(!hit1 && new1);
        assert!(!hit2 && !new2);
        assert_eq!(mgr.coalesced_requests, 1);
        // Dropping room 1 does NOT cancel load.
        assert!(!mgr.release_claim(c1, None));
        assert_eq!(mgr.canceled_loads, 0);
        // Dropping room 2 cancels load.
        assert!(mgr.release_claim(c2, None));
        assert_eq!(mgr.canceled_loads, 1);
    }
}
