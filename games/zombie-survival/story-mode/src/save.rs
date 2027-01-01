//! Versioned Second Bell save snapshots (`schema: 1` legacy + `schema: 2` foundation).
//!
//! Existing schema 1 saves remain loadable unchanged. Migration `v1 -> v2` always
//! runs on a copy and never mutates caller bytes or drops progress.

use super::*;
use crate::contracts::{BossContractState, CompanionState, NpcState};
use crate::dialogue::DialogueState;
use crate::mission::ActiveMissionState;
use crate::registry::{CampaignFlags, MissionId};
use crate::systems::ValleyWorldState;
use rg_infra::vfs::{AtomicSlotStore, StorageBackend, WriteLease};

/// Legacy schema version produced before the campaign foundation.
pub const SAVE_SCHEMA_V1: u32 = 1;
/// Current schema version including campaign flags, dialogue state, missions, and contracts.
pub const SAVE_SCHEMA_V2: u32 = 2;
/// Save profile identifier shared across schema versions.
pub const SAVE_PROFILE: &str = "second-bell.story";

/// Legacy schema 1 snapshot layout (preserved verbatim with optional PR #23 fields).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotV1 {
    /// Must equal [`SAVE_SCHEMA_V1`].
    pub schema: u32,
    /// Must equal [`SAVE_PROFILE`].
    pub profile: String,
    /// Save slot ID.
    pub slot: Id,
    /// Ability actor state.
    pub actor: Actor,
    /// Story progress and skill ledger.
    pub progress: Progress,
    /// Optional loadout state added in PR #23.
    #[serde(default)]
    pub(crate) loadout: Option<loadout::Loadout>,
    /// Optional valley state added in PR #23.
    #[serde(default)]
    pub valley: Option<ValleyWorldState>,
    /// Reference room world state.
    pub world: World,
    /// Skill hook state.
    pub(crate) skills: Skills,
}

/// Extended campaign state introduced in schema 2.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampaignSaveData {
    /// Persistent flags, decisions, side-story outcomes, certificates, and Favor.
    pub flags: CampaignFlags,
    /// Currently active mission runtime state, if any.
    pub active_mission: Option<ActiveMissionState>,
    /// Once-only dialogue history, active line, and danger-interrupted line.
    pub dialogue: DialogueState,
    /// Named NPC states.
    pub npcs: BTreeMap<String, NpcState>,
    /// Single active companion state, if following or waiting.
    pub companion: Option<CompanionState>,
    /// Active boss contract state, if inside a boss encounter.
    pub active_boss: Option<BossContractState>,
    /// Optional serialized valley state (`systems::ValleyWorldState`).
    pub valley_schema: Option<u32>,
    /// Optional Phase 4 field progression state (`M13`–`M16`, `S09`–`S14`, `B03`).
    #[serde(default)]
    pub phase4: Option<crate::phase4::Phase4State>,
    /// Optional Phase 5 field progression state (`M17`–`M20`, `S15`–`S18`, `B04`, `B09`).
    #[serde(default)]
    pub phase5: Option<crate::phase5::Phase5State>,
    /// Optional Phase 6 field progression state (`M21`–`M24`, `S19`–`S22`, `R06`, `B05`).
    #[serde(default)]
    pub phase6: Option<crate::phase6::Phase6State>,
    /// Optional Phase 7 field progression state (`M25`–`M28`, `S23`–`S24`, `R07`, `B06`).
    #[serde(default)]
    pub phase7: Option<crate::phase7::Phase7State>,
    /// Optional Phase 8 field progression state (`M29`–`M32`, `R08`, `B07`, `TAG`, `CHAIR`).
    #[serde(default)]
    pub phase8: Option<crate::phase8::Phase8State>,
    /// Optional Phase 9 field progression state (`M33`–`M36`, `R09`, `STEWARD`, `SCOUT`).
    #[serde(default)]
    pub phase9: Option<crate::phase9::Phase9State>,
    /// Optional Phase 10 field progression state (`M37`–`M40`, `B08`, departures, ending album).
    #[serde(default)]
    pub phase10: Option<crate::phase10::Phase10State>,
    /// Permanent protected pre-M39 return snapshot bytes saved separately from ending album.
    #[serde(default)]
    pub protected_m38_return: Option<Vec<u8>>,
}

/// Versioned schema 2 snapshot.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotV2 {
    /// Must equal [`SAVE_SCHEMA_V2`].
    pub schema: u32,
    /// Must equal [`SAVE_PROFILE`].
    pub profile: String,
    /// Save slot ID.
    pub slot: Id,
    /// Ability actor state.
    pub actor: Actor,
    /// Story progress and skill ledger.
    pub progress: Progress,
    /// Optional loadout state from PR #23.
    #[serde(default)]
    pub(crate) loadout: Option<loadout::Loadout>,
    /// Reference room world state.
    pub world: World,
    /// Skill hook state.
    pub(crate) skills: Skills,
    /// Campaign foundation state added in v2.
    #[serde(default)]
    pub campaign: CampaignSaveData,
    /// Optional full Phase 2/3 valley world snapshot.
    #[serde(default)]
    pub valley: Option<ValleyWorldState>,
}

/// Migrates a decoded [`SnapshotV1`] into a [`SnapshotV2`] strictly on a copy.
pub fn migrate_v1_to_v2(v1: &SnapshotV1) -> Result<SnapshotV2, Failure> {
    if v1.schema != SAVE_SCHEMA_V1 || v1.profile != SAVE_PROFILE {
        return Err(Failure::Invalid);
    }
    let mut campaign = CampaignSaveData::default();
    if v1.progress.missions_contains(8) {
        campaign.flags.storm = crate::registry::StormStage::Rising;
    }
    if v1.progress.missions_contains(24) {
        campaign.flags.storm = crate::registry::StormStage::SpillWarning;
    }
    if v1.progress.frozen {
        campaign.flags.departure_committed = true;
    }
    let _ = MissionId::MIN;
    Ok(SnapshotV2 {
        schema: SAVE_SCHEMA_V2,
        profile: v1.profile.clone(),
        slot: v1.slot,
        actor: v1.actor.clone(),
        progress: v1.progress.clone(),
        loadout: v1.loadout.clone(),
        world: v1.world.clone(),
        skills: v1.skills.clone(),
        campaign,
        valley: v1.valley.clone(),
    })
}

/// Decodes raw save bytes of either schema 1 or schema 2, migrating v1 -> v2 on a copy.
pub fn decode_and_migrate(bytes: &[u8]) -> Result<(SnapshotV2, u32), Failure> {
    let header: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| Failure::Invalid)?;
    let schema = header
        .get("schema")
        .and_then(serde_json::Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or(Failure::Invalid)?;
    match schema {
        SAVE_SCHEMA_V1 => {
            let v1: SnapshotV1 = serde_json::from_slice(bytes).map_err(|_| Failure::Invalid)?;
            let v2 = migrate_v1_to_v2(&v1)?;
            Ok((v2, SAVE_SCHEMA_V1))
        }
        SAVE_SCHEMA_V2 => {
            let v2: SnapshotV2 = serde_json::from_slice(bytes).map_err(|_| Failure::Invalid)?;
            if v2.profile != SAVE_PROFILE {
                return Err(Failure::Invalid);
            }
            if let Some(valley) = &v2.valley
                && valley.schema != ValleyWorldState::CURRENT_SCHEMA
            {
                return Err(Failure::Invalid);
            }
            Ok((v2, SAVE_SCHEMA_V2))
        }
        _ => Err(Failure::Invalid),
    }
}

impl Room {
    /// Serializes a legacy schema 1 checkpoint (preserved for existing callers and tests).
    pub fn checkpoint(&mut self, suspend: bool) -> Result<Vec<u8>, Failure> {
        if suspend {
            self.actor.cancel();
        }
        if self.actor.winding().is_some() {
            return Err(Failure::Unsafe);
        }
        serde_json::to_vec(&SnapshotV1 {
            schema: SAVE_SCHEMA_V1,
            profile: SAVE_PROFILE.into(),
            slot: self.slot,
            actor: self.actor.clone(),
            progress: self.progress.clone(),
            loadout: Some(self.loadout.clone()),
            valley: Some(self.valley.clone()),
            world: self.world.clone(),
            skills: self.skills.clone(),
        })
        .map_err(|_| Failure::Invalid)
    }

    /// Serializes a schema 2 checkpoint carrying campaign state and optional valley state.
    pub fn checkpoint_v2(
        &mut self,
        suspend: bool,
        campaign: CampaignSaveData,
        valley: Option<ValleyWorldState>,
    ) -> Result<Vec<u8>, Failure> {
        if suspend {
            self.actor.cancel();
        }
        if self.actor.winding().is_some() {
            return Err(Failure::Unsafe);
        }
        serde_json::to_vec(&SnapshotV2 {
            schema: SAVE_SCHEMA_V2,
            profile: SAVE_PROFILE.into(),
            slot: self.slot,
            actor: self.actor.clone(),
            progress: self.progress.clone(),
            loadout: Some(self.loadout.clone()),
            world: self.world.clone(),
            skills: self.skills.clone(),
            campaign,
            valley: valley.or_else(|| Some(self.valley.clone())),
        })
        .map_err(|_| Failure::Invalid)
    }

    /// Restores a `Room` from either schema 1 or schema 2 bytes (migrating v1 -> v2 in memory).
    pub fn restore(slot: Id, bytes: &[u8]) -> Result<Self, Failure> {
        let (room, _campaign, _valley, _original_schema) = Self::restore_v2(slot, bytes)?;
        Ok(room)
    }

    /// Restores a `Room`, its [`CampaignSaveData`], optional [`ValleyWorldState`], and
    /// the original schema version from either schema 1 or schema 2 bytes.
    pub fn restore_v2(
        slot: Id,
        bytes: &[u8],
    ) -> Result<(Self, CampaignSaveData, Option<ValleyWorldState>, u32), Failure> {
        let (snap, original_schema) = decode_and_migrate(bytes)?;
        let SnapshotV2 {
            schema,
            profile,
            slot: key,
            mut actor,
            progress,
            loadout,
            world,
            skills,
            campaign,
            valley,
        } = snap;
        let (catalog, rebuilt_valley) = Self::rebuild(slot, &progress)?;
        let (loadout, valley) = match (original_schema, loadout, valley) {
            (SAVE_SCHEMA_V1, None, None) => {
                let mut initial = loadout::Loadout::new();
                initial.apply_bench(&progress);
                (initial, rebuilt_valley)
            }
            (_, Some(saved), Some(valley))
                if saved.valid(&progress)
                    && valley.validate().is_ok()
                    && valley.fragments == rebuilt_valley.fragments =>
            {
                (saved, valley)
            }
            (SAVE_SCHEMA_V2, None, valley_opt) => {
                let mut initial = loadout::Loadout::new();
                initial.apply_bench(&progress);
                let v = valley_opt.unwrap_or(rebuilt_valley);
                (initial, v)
            }
            _ => return Err(Failure::Invalid),
        };
        let mut seen = std::collections::BTreeSet::new();
        if slot != key
            || schema != SAVE_SCHEMA_V2
            || profile != SAVE_PROFILE
            || actor.identity().0 != 1
            || actor.sources()
                != &progress
                    .access()
                    .into_iter()
                    .map(|id| (id, Build::from([1])))
                    .collect()
            || world.hp > 100
            || world.walkers.len() > 18
            || world
                .walkers
                .iter()
                .any(|a| !seen.insert(a.id) || a.id == world.car)
        {
            return Err(Failure::Invalid);
        }
        actor.restore(&catalog).map_err(|_| Failure::Invalid)?;
        let valley_opt = Some(valley.clone());
        Ok((
            Self {
                slot,
                catalog,
                actor,
                progress,
                loadout,
                valley,
                world,
                skills,
            },
            campaign,
            valley_opt,
            original_schema,
        ))
    }

    /// Saves atomically through `rg_infra::vfs::AtomicSlotStore` and verifies readback.
    pub fn save<S: StorageBackend>(
        &mut self,
        store: &mut AtomicSlotStore,
        storage: &mut S,
        lease: WriteLease,
    ) -> Result<u64, Failure> {
        let bytes = self.checkpoint(false)?;
        Self::restore(self.slot, &bytes)?;
        let info = store
            .commit(storage, lease, &bytes)
            .map_err(|_| Failure::Storage)?;
        let (verified, data, _) = store.load_verified(storage).map_err(|_| Failure::Storage)?;
        if info.generation != verified.generation || data != bytes {
            return Err(Failure::Storage);
        }
        Ok(info.generation)
    }

    /// Preserve the pre-lock copy separately before committing departure.
    pub fn departure(&mut self) -> Result<Vec<u8>, Failure> {
        if self.progress.frozen || self.skills.pending() {
            return Err(Failure::Unsafe);
        }
        let before = self.checkpoint(false)?;
        self.progress.frozen = true;
        Ok(before)
    }
}
