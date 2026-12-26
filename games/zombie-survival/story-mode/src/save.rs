//! One phase-six snapshot. Absolute dates share the saved next simulation tick.
use super::*;
use rg_infra::vfs::{AtomicSlotStore, StorageBackend, WriteLease};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    schema: u32,
    profile: String,
    slot: Id,
    actor: Actor,
    progress: Progress,
    loadout: Option<loadout::Loadout>,
    valley: Option<systems::ValleyWorldState>,
    world: World,
    skills: Skills,
}
impl Room {
    pub fn checkpoint(&mut self, suspend: bool) -> Result<Vec<u8>, Failure> {
        if suspend {
            self.actor.cancel();
        }
        if self.actor.winding().is_some() {
            return Err(Failure::Unsafe);
        }
        serde_json::to_vec(&Snapshot {
            schema: 2,
            loadout: Some(self.loadout.clone()),
            valley: Some(self.valley.clone()),
            profile: "second-bell.story".into(),
            slot: self.slot,
            actor: self.actor.clone(),
            progress: self.progress.clone(),
            world: self.world.clone(),
            skills: self.skills.clone(),
        })
        .map_err(|_| Failure::Invalid)
    }
    pub fn restore(slot: Id, bytes: &[u8]) -> Result<Self, Failure> {
        let Snapshot {
            schema,
            loadout,
            valley,
            profile,
            slot: key,
            mut actor,
            progress,
            world,
            skills,
        } = serde_json::from_slice(bytes).map_err(|_| Failure::Invalid)?;
        let (catalog, rebuilt) = Self::rebuild(slot, &progress)?;
        let (loadout, valley) = match (schema, loadout, valley) {
            (1, None, None) => {
                let mut initial = loadout::Loadout::new();
                initial.apply_bench(&progress);
                (initial, rebuilt)
            }
            (2, Some(saved), Some(valley))
                if saved.valid(&progress)
                    && valley.validate().is_ok()
                    && valley.fragments == rebuilt.fragments =>
            {
                (saved, valley)
            }
            _ => return Err(Failure::Invalid),
        };
        let mut seen = std::collections::BTreeSet::new();
        if slot != key
            || profile != "second-bell.story"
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
        Ok(Self {
            slot,
            catalog,
            loadout,
            valley,
            actor,
            progress,
            world,
            skills,
        })
    }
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
