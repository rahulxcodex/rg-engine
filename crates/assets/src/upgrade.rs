//! Content upgrade staging, four-version compatibility enforcement, rollback pinning,
//! browser service-worker session isolation, offline chapter readiness, and save isolation
//! (`docs/logic/10.4`, `RG-Engine §20`).

use crate::AssetError;
use crate::id::AssetId;
use crate::pack::{ReleaseManifest, SignatureVerifier};
use rg_core::EngineVersions;
use rg_infra::vfs::{MountKind, MountPath, StorageBackend};
use std::collections::{BTreeMap, BTreeSet};

/// State of a staged content update (`docs/logic/10.4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpgradeStageState {
    /// No update in progress.
    Idle,
    /// Immutable packs are being downloaded/verified in staging.
    Staging {
        /// Manifest version being staged.
        target_version: u64,
    },
    /// All packs, hashes, signatures, and compatibility checks succeeded.
    Verified {
        /// Verified manifest version awaiting session boundary activation.
        target_version: u64,
    },
    /// Staged update activated cleanly.
    Activated,
    /// Activation failed; restored previous known-good manifest.
    RolledBack,
    /// Partial staging discarded after restart or verification failure.
    Aborted,
}

/// Manages immutable release manifests, safe activation, and rollback (`docs/logic/10.4`).
#[derive(Debug, Clone)]
pub struct UpgradeManager {
    runtime_versions: EngineVersions,
    supported_capabilities: u64,
    active: Option<ReleaseManifest>,
    previous_good: Option<ReleaseManifest>,
    staged: Option<ReleaseManifest>,
    state: UpgradeStageState,
    /// Active sessions pinned to a specific manifest version (browser SW isolation).
    pinned_sessions: BTreeMap<String, u64>,
    /// Chapters whose complete required dependency closure is verified locally.
    installed_offline_chapters: BTreeSet<String>,
}

impl UpgradeManager {
    /// Creates an upgrade manager with an initial known-good `active` manifest.
    pub fn new(
        runtime_versions: EngineVersions,
        supported_capabilities: u64,
        initial: Option<ReleaseManifest>,
    ) -> Self {
        Self {
            runtime_versions,
            supported_capabilities,
            active: initial,
            previous_good: None,
            staged: None,
            state: UpgradeStageState::Idle,
            pinned_sessions: BTreeMap::new(),
            installed_offline_chapters: BTreeSet::new(),
        }
    }

    /// Current upgrade state.
    pub const fn state(&self) -> UpgradeStageState {
        self.state
    }

    /// Active manifest version, if any.
    pub fn active_version(&self) -> Option<u64> {
        self.active
            .as_ref()
            .map(|m| m.versions.content_manifest_version)
    }

    /// Previous known-good rollback manifest version, if any.
    pub fn rollback_version(&self) -> Option<u64> {
        self.previous_good
            .as_ref()
            .map(|m| m.versions.content_manifest_version)
    }

    /// Pins a running session to its current manifest version so upgrades cannot swap files mid-session.
    pub fn pin_session(&mut self, session_id: impl Into<String>) -> Option<u64> {
        let ver = self.active_version()?;
        self.pinned_sessions.insert(session_id.into(), ver);
        Some(ver)
    }

    /// Releases a session pin when the match/chapter closes.
    pub fn release_session(&mut self, session_id: &str) {
        self.pinned_sessions.remove(session_id);
    }

    /// Begins staging a candidate manifest after checking compatibility, signature, and storage headroom.
    pub fn stage_manifest<V: SignatureVerifier>(
        &mut self,
        candidate: ReleaseManifest,
        verifier: &V,
        available_storage_bytes: u64,
    ) -> Result<(), AssetError> {
        candidate
            .versions
            .check_compatible_with(&self.runtime_versions, self.supported_capabilities)
            .map_err(AssetError::IncompatibleVersion)?;
        let digest = candidate.canonical_digest();
        if !verifier.verify(&digest, &candidate.signature) {
            self.state = UpgradeStageState::Aborted;
            return Err(AssetError::Verification(
                "manifest signature verification failed".into(),
            ));
        }
        let needed: u64 = candidate
            .packs
            .iter()
            .map(|p| p.stored_bytes)
            .fold(0u64, u64::saturating_add);
        if needed > available_storage_bytes {
            self.state = UpgradeStageState::Aborted;
            return Err(AssetError::Budget(format!(
                "insufficient storage for staged upgrade: need {needed} bytes, have {available_storage_bytes}"
            )));
        }
        let target_version = candidate.versions.content_manifest_version;
        self.staged = Some(candidate);
        self.state = UpgradeStageState::Verified { target_version };
        Ok(())
    }

    /// Discards an incomplete partial staging area (e.g. Android restart recovery).
    pub fn discard_partial_staging(&mut self) {
        if matches!(
            self.state,
            UpgradeStageState::Staging { .. } | UpgradeStageState::Verified { .. }
        ) {
            self.staged = None;
            self.state = UpgradeStageState::Aborted;
        }
    }

    /// Activates the verified staged manifest ONLY between sessions (zero pinned sessions).
    pub fn activate_between_sessions(&mut self) -> Result<u64, AssetError> {
        if !self.pinned_sessions.is_empty() {
            return Err(AssetError::Invalid(
                "cannot activate content upgrade while active sessions remain pinned".into(),
            ));
        }
        let Some(next) = self.staged.take() else {
            return Err(AssetError::Missing("no verified staged manifest".into()));
        };
        let ver = next.versions.content_manifest_version;
        if let Some(prev) = self.active.replace(next) {
            self.previous_good = Some(prev);
        }
        self.state = UpgradeStageState::Activated;
        Ok(ver)
    }

    /// Rolls back to the previous known-good manifest if startup/validation of the new release fails.
    /// Refuses rolling back underneath active pinned sessions (`docs/logic/10.4`).
    pub fn rollback(&mut self) -> Result<u64, AssetError> {
        if !self.pinned_sessions.is_empty() {
            return Err(AssetError::Invalid(
                "cannot roll back manifest while active sessions remain pinned".into(),
            ));
        }
        let Some(prev) = self.previous_good.take() else {
            return Err(AssetError::Missing(
                "rollback failed: no previous compatible manifest pinned".into(),
            ));
        };
        let ver = prev.versions.content_manifest_version;
        self.active = Some(prev);
        self.state = UpgradeStageState::RolledBack;
        Ok(ver)
    }

    /// Marks an offline chapter installed ONLY when its entire required closure is present locally.
    pub fn verify_offline_chapter(
        &mut self,
        chapter_id: &str,
        required_assets: &[AssetId],
        locally_available: &BTreeSet<AssetId>,
    ) -> bool {
        let ready = required_assets
            .iter()
            .all(|id| locally_available.contains(id));
        if ready {
            self.installed_offline_chapters
                .insert(chapter_id.to_string());
        } else {
            self.installed_offline_chapters.remove(chapter_id);
        }
        ready
    }

    /// Returns `true` iff `chapter_id`'s full required closure is verified locally.
    pub fn is_offline_chapter_ready(&self, chapter_id: &str) -> bool {
        self.installed_offline_chapters.contains(chapter_id)
    }

    /// Verifies saves live strictly outside `MountKind::ReplaceableCache` (`10.4`).
    pub fn assert_saves_isolated<S: StorageBackend>(storage: &S) -> Result<(), AssetError> {
        let cache_paths: Vec<MountPath> = storage.list(MountKind::ReplaceableCache);
        if cache_paths
            .iter()
            .any(|p| p.relative().starts_with("saves/"))
        {
            return Err(AssetError::Verification(
                "save data found inside replaceable cache mount".into(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id::CompatibilityVersions;
    use crate::pack::{HmacStagingVerifier, PackManifestEntry, PackPartition};
    use rg_infra::hash::sha256;

    fn manifest(ver: u64, caps: u64, size: u64) -> ReleaseManifest {
        ReleaseManifest {
            versions: CompatibilityVersions {
                content_manifest_version: ver,
                required_capabilities: caps,
                ..CompatibilityVersions::initial()
            },
            gameplay_hash: sha256(b"gp"),
            cosmetic_hash: sha256(b"cos"),
            packs: vec![PackManifestEntry {
                filename: "shared_gameplay.rgpk".into(),
                partition: PackPartition::SharedGameplay,
                pack_sha256: sha256(b"pk"),
                stored_bytes: size,
                decoded_bytes: size,
                asset_ids: vec![AssetId(1)],
            }],
            notices: vec![],
            signature: vec![],
        }
    }

    #[test]
    fn upgrade_blocks_incompatible_caps_pins_sessions_and_rolls_back() {
        let verifier = HmacStagingVerifier::new(b"test-secret");
        let mut m1 = manifest(1, 0, 100);
        verifier.sign(&mut m1);
        let mut mgr = UpgradeManager::new(EngineVersions::default(), 0b01, Some(m1));

        // Reject incompatible remote capability primitive.
        let mut bad_cap = manifest(2, 0b10, 100);
        verifier.sign(&mut bad_cap);
        assert!(matches!(
            mgr.stage_manifest(bad_cap, &verifier, 1000),
            Err(AssetError::IncompatibleVersion(_))
        ));

        // Valid upgrade waits until pinned session finishes.
        let mut m2 = manifest(2, 0b01, 100);
        verifier.sign(&mut m2);
        mgr.pin_session("match-1");
        mgr.stage_manifest(m2, &verifier, 1000).unwrap();
        assert!(mgr.activate_between_sessions().is_err());
        mgr.release_session("match-1");
        assert_eq!(mgr.activate_between_sessions().unwrap(), 2);
        assert_eq!(mgr.rollback_version(), Some(1));
        assert_eq!(mgr.rollback().unwrap(), 1);
    }
}
