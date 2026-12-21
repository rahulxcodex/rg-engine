//! Scene staging, hierarchical poses, and epoch-scoped entity lifetimes.

use rg_core::{EntityId, Pose};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Stable ID in one authored scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ObjectId(pub u64);

/// Authored entity data. Local poses are rigid transforms in meters.
#[derive(Debug, Clone, Copy)]
pub struct Object {
    /// Unique authoring ID.
    pub id: ObjectId,
    /// Parent in the same scene, or no parent for a root.
    pub parent: Option<ObjectId>,
    /// Pose in parent space, or world space for a root.
    pub local_pose: Pose,
    /// Authored enablement before inheritance.
    pub enabled: bool,
}

/// Read-only view of one live entity.
#[derive(Debug, Clone, Copy)]
pub struct Entity {
    object: Object,
    world_pose: Pose,
    effective_enabled: bool,
}

impl Entity {
    /// Composed rigid pose in world space.
    pub fn world_pose(&self) -> Pose {
        self.world_pose
    }

    /// Whether the object and its ancestors are enabled.
    pub fn is_enabled(&self) -> bool {
        self.effective_enabled
    }
}

/// Errors from scene activation and runtime edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SceneError {
    /// Two objects declared the same ID.
    #[error("duplicate object {0:?}")]
    Duplicate(ObjectId),
    /// The required parent was absent.
    #[error("object {object:?} has missing parent {parent:?}")]
    MissingParent {
        /// Child that declared the parent.
        object: ObjectId,
        /// Unresolved parent.
        parent: ObjectId,
    },
    /// A cycle prevented parent-first activation.
    #[error("scene parent cycle involving or upstream of {0:?}")]
    ParentCycle(ObjectId),
    /// A composed pose exceeded the finite coordinate range.
    #[error("invalid world pose for {0:?}")]
    InvalidWorldPose(ObjectId),
    /// The replacement must use a newer world epoch.
    #[error("scene replacement requires a new epoch")]
    StaleEpoch,
    /// This handle is retired, unknown, or from another epoch.
    #[error("entity {0:?} is no longer live in this scene")]
    MissingEntity(EntityId),
}

/// One active scene. Serials use authored IDs and are never reused within its epoch.
#[derive(Debug)]
pub struct Scene {
    epoch: u64,
    entities: BTreeMap<ObjectId, Entity>,
    parent_first: Vec<ObjectId>,
}

impl Scene {
    /// Validate the complete hierarchy before publishing any live handles.
    pub fn stage(
        epoch: u64,
        objects: impl IntoIterator<Item = Object>,
    ) -> Result<Self, SceneError> {
        let mut entities = BTreeMap::new();
        for object in objects {
            let entity = Entity {
                object,
                world_pose: object.local_pose,
                effective_enabled: object.enabled,
            };
            if entities.insert(object.id, entity).is_some() {
                return Err(SceneError::Duplicate(object.id));
            }
        }

        let mut children = BTreeMap::<_, Vec<_>>::new();
        let mut ready = VecDeque::new();
        for (&id, entity) in &entities {
            if let Some(parent) = entity.object.parent {
                if !entities.contains_key(&parent) {
                    return Err(SceneError::MissingParent { object: id, parent });
                }
                children.entry(parent).or_default().push(id);
            } else {
                ready.push_back(id);
            }
        }
        let mut parent_first = Vec::with_capacity(entities.len());
        let mut pending: BTreeSet<_> = entities.keys().copied().collect();
        while let Some(id) = ready.pop_front() {
            let entity = entities[&id];
            if let Some(parent) = entity.object.parent {
                let parent = entities[&parent];
                let local = entity.object.local_pose;
                let world_pose = Pose::new(
                    parent.world_pose.point(local.position()),
                    parent.world_pose.rotation() * local.rotation(),
                )
                .ok_or(SceneError::InvalidWorldPose(id))?;
                let child = entities.get_mut(&id).unwrap();
                child.world_pose = world_pose;
                child.effective_enabled = child.object.enabled && parent.effective_enabled;
            }
            parent_first.push(id);
            pending.remove(&id);
            if let Some(children) = children.remove(&id) {
                ready.extend(children);
            }
        }
        if let Some(id) = pending.first() {
            return Err(SceneError::ParentCycle(*id));
        }

        Ok(Self {
            epoch,
            entities,
            parent_first,
        })
    }

    /// Stage and atomically replace a scene at the host's structural barrier.
    pub fn replace(
        &mut self,
        epoch: u64,
        objects: impl IntoIterator<Item = Object>,
    ) -> Result<(), SceneError> {
        if epoch <= self.epoch {
            return Err(SceneError::StaleEpoch);
        }
        *self = Self::stage(epoch, objects)?;
        Ok(())
    }

    /// Current world epoch.
    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    /// Resolve an authored ID in this scene, including disabled entities.
    pub fn resolve(&self, id: ObjectId) -> Option<EntityId> {
        self.entities
            .contains_key(&id)
            .then_some(EntityId::new(self.epoch, id.0))
    }

    /// Borrow an entity only if its epoch and serial are still live.
    pub fn get(&self, id: EntityId) -> Option<&Entity> {
        if id.epoch != self.epoch {
            return None;
        }
        self.entities.get(&ObjectId(id.serial))
    }

    /// Change local enablement and recompute inherited enablement at the barrier.
    pub fn set_enabled(&mut self, id: EntityId, enabled: bool) -> Result<(), SceneError> {
        self.get(id).ok_or(SceneError::MissingEntity(id))?;
        self.entities
            .get_mut(&ObjectId(id.serial))
            .unwrap()
            .object
            .enabled = enabled;
        for id in &self.parent_first {
            let entity = self.entities[id];
            let parent_enabled = entity
                .object
                .parent
                .is_none_or(|parent| self.entities[&parent].effective_enabled);
            self.entities.get_mut(id).unwrap().effective_enabled =
                entity.object.enabled && parent_enabled;
        }
        Ok(())
    }

    /// Retire an entity and its owned descendants, children first.
    pub fn retire(&mut self, root: EntityId) -> Result<Vec<EntityId>, SceneError> {
        self.get(root).ok_or(SceneError::MissingEntity(root))?;
        let root = ObjectId(root.serial);
        let mut retired = BTreeSet::new();
        let mut removed = Vec::new();
        self.parent_first.retain(|id| {
            let parent = self.entities[id].object.parent;
            if *id == root || parent.is_some_and(|parent| retired.contains(&parent)) {
                retired.insert(*id);
                removed.push(EntityId::new(self.epoch, id.0));
                false
            } else {
                true
            }
        });
        removed.reverse();
        for id in &removed {
            self.entities.remove(&ObjectId(id.serial));
        }
        Ok(removed)
    }
}
