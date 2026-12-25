//! Regression tests for persistence and asset claims.
use rg_assets::id::{AssetId, PlatformVariantTag};
use rg_assets::loader::{AssetManager, LoadPriority, ResourceFootprint, ResourceKey};
use rg_core::LocaleId;
use rg_infra::InfraError;
use rg_infra::hash::sha256;
use rg_infra::memory::MemoryBudget;
use rg_infra::platform::TargetPlatform;
use rg_infra::vfs::{AtomicSlotStore, MemoryStorageBackend, MountKind, MountPath, StorageBackend};
use rg_tools::project::{FieldValue, ProjectDocument};
use rg_tools::transaction::{AutosaveJournal, EditOp, TransactionStack};

#[test]
fn reopened_save_continues_the_committed_generation() {
    let mut storage = MemoryStorageBackend::new(4096);
    let mut slot = AtomicSlotStore::new("review").unwrap();
    for payload in [b"one", b"two"] {
        let lease = slot.acquire_lease();
        slot.commit(&mut storage, lease, payload).unwrap();
    }
    let mut uninitialized = AtomicSlotStore::new("review").unwrap();
    let lease = uninitialized.acquire_lease();
    assert!(uninitialized.commit(&mut storage, lease, b"stale").is_err());

    let mut fresh = AtomicSlotStore::open("review", &storage).unwrap();
    let mut other = AtomicSlotStore::open("review", &storage).unwrap();
    assert_eq!(fresh.load_verified(&storage).unwrap().1, b"two");
    let lease = fresh.acquire_lease();
    fresh.commit(&mut storage, lease, b"three").unwrap();
    assert_eq!(fresh.current_generation(), 3);
    let lease = other.acquire_lease();
    assert!(other.commit(&mut storage, lease, b"stale").is_err());
    assert_eq!(fresh.load_verified(&storage).unwrap().1, b"three");
}

struct TornSnapshot {
    storage: MemoryStorageBackend,
    fault: bool,
}
impl StorageBackend for TornSnapshot {
    fn read(&self, p: &MountPath) -> Result<Vec<u8>, InfraError> {
        self.storage.read(p)
    }
    fn write(&mut self, p: &MountPath, b: &[u8]) -> Result<(), InfraError> {
        if self.fault && p.relative().ends_with("snapshot.rgpr") {
            return self.storage.write(p, &b[..8]);
        }
        self.storage.write(p, b)
    }
    fn remove(&mut self, p: &MountPath) -> Result<bool, InfraError> {
        self.storage.remove(p)
    }
    fn exists(&self, p: &MountPath) -> bool {
        self.storage.exists(p)
    }
    fn list(&self, m: MountKind) -> Vec<MountPath> {
        self.storage.list(m)
    }
    fn free_bytes(&self, m: MountKind) -> u64 {
        self.storage.free_bytes(m)
    }
}

#[test]
fn torn_compaction_keeps_the_previous_snapshot_recoverable() {
    let mut storage = TornSnapshot {
        storage: MemoryStorageBackend::new(4096),
        fault: false,
    };
    let mut journal = AutosaveJournal::new("review", 1).unwrap();
    let mut doc = ProjectDocument::new("p", "s", TargetPlatform::AndroidArm64);
    journal.write_snapshot(&mut storage, &doc).unwrap();
    let tx = TransactionStack::default()
        .apply(
            &mut doc,
            0,
            "set",
            vec![EditOp::SetSetting {
                key: "score".into(),
                value: FieldValue::Int(3),
            }],
        )
        .unwrap();
    storage.fault = true;
    assert!(journal.append_tx(&mut storage, &tx, &doc).is_err());
    let mut fresh = AutosaveJournal::new("review", 1).unwrap();
    let (recovered, replayed, torn_tail) = fresh.recover(&storage).unwrap();
    assert_eq!(recovered.revision, 1);
    assert_eq!(replayed, 1);
    assert!(!torn_tail);

    storage.fault = false;
    journal.append_tx(&mut storage, &tx, &doc).unwrap();
    assert_eq!(journal.durable_tx_count, 1);
    assert_eq!(fresh.recover(&storage).unwrap().1, 0);
}

#[test]
fn asset_claim_survives_a_temporary_budget_failure() {
    let hash = sha256(b"payload");
    let key = ResourceKey {
        asset_id: AssetId(1),
        revision_hash: hash,
        locale: LocaleId::EN,
        variant: PlatformVariantTag::DesktopBc,
        device_gen: 1,
    };
    let mut manager = AssetManager::new(1, 1);
    let (stale_claim, _, _) = manager.request_claim(key.clone(), 1);
    manager.set_manifest_version(2);

    let (claim, _, started) = manager.request_claim(key.clone(), 1);
    assert!(started);
    let (coalesced, _, started) = manager.request_claim(key.clone(), 2);
    assert!(!started);
    let mut publish = |manifest_version, budget: &mut MemoryBudget| {
        manager.publish_loaded(
            key.clone(),
            manifest_version,
            hash,
            b"payload".to_vec(),
            ResourceFootprint {
                compressed_bytes: 7,
                decoded_bytes: 7,
                staging_bytes: 7,
                resident_bytes: 7,
            },
            LoadPriority::RequiredGameplay,
            false,
            budget,
        )
    };
    let mut budget = MemoryBudget::new(100, 0);
    assert!(!publish(1, &mut budget).unwrap());
    assert!(publish(2, &mut MemoryBudget::new(1, 0)).is_err());
    assert!(publish(2, &mut budget).unwrap());
    assert!(manager.get_for_claim(stale_claim, 1).is_none());
    assert_eq!(manager.get_for_claim(claim, 1), Some(b"payload".as_slice()));
    assert_eq!(
        manager.get_for_claim(coalesced, 2),
        Some(b"payload".as_slice())
    );
}
