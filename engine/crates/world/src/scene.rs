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

/// TRS local transform with optional non-uniform scale for presentation/scene graphs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocalTrs {
    /// Translation in meters.
    pub translation: glam::Vec3,
    /// Unit rotation quaternion.
    pub rotation: glam::Quat,
    /// Non-zero scale vector.
    pub scale: glam::Vec3,
}

impl Default for LocalTrs {
    fn default() -> Self {
        Self {
            translation: glam::Vec3::ZERO,
            rotation: glam::Quat::IDENTITY,
            scale: glam::Vec3::ONE,
        }
    }
}

impl LocalTrs {
    /// Builds the affine 4x4 matrix `T * R * S`.
    pub fn matrix(self) -> glam::Mat4 {
        let r = if self.rotation.is_finite() && self.rotation.length_squared() > 1e-12 {
            self.rotation.normalize()
        } else {
            glam::Quat::IDENTITY
        };
        glam::Mat4::from_scale_rotation_translation(self.scale, r, self.translation)
    }
}

#[derive(Debug, Clone)]
struct TransformNode {
    local: LocalTrs,
    parent: Option<ObjectId>,
    children: Vec<ObjectId>,
    world: glam::Mat4,
    normal_matrix: glam::Mat3,
    dirty: bool,
}

/// Dirty-flag hierarchical TRS transform tree with `Mat4` + cofactor normal-matrix caching
/// and cycle-checked `reparent_keep_world`.
#[derive(Debug, Default, Clone)]
pub struct TransformTree {
    nodes: BTreeMap<ObjectId, TransformNode>,
}

impl TransformTree {
    /// Creates an empty transform tree.
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts or replaces a node with optional parent (rejects missing parents and cycles).
    pub fn insert(
        &mut self,
        id: ObjectId,
        parent: Option<ObjectId>,
        local: LocalTrs,
    ) -> Result<(), SceneError> {
        if !local.translation.is_finite()
            || !local.scale.is_finite()
            || local.scale.x.abs() < 1e-7
            || local.scale.y.abs() < 1e-7
            || local.scale.z.abs() < 1e-7
        {
            return Err(SceneError::InvalidWorldPose(id));
        }
        if let Some(p) = parent {
            if p == id {
                return Err(SceneError::ParentCycle(id));
            }
            if !self.nodes.contains_key(&p) {
                return Err(SceneError::MissingParent {
                    object: id,
                    parent: p,
                });
            }
            if self.is_ancestor(id, p) {
                return Err(SceneError::ParentCycle(id));
            }
        }
        if let Some(prev) = self.nodes.get(&id).and_then(|n| n.parent)
            && let Some(pn) = self.nodes.get_mut(&prev)
        {
            pn.children.retain(|&c| c != id);
        }
        let existing_children = self
            .nodes
            .get(&id)
            .map(|n| n.children.clone())
            .unwrap_or_default();
        self.nodes.insert(
            id,
            TransformNode {
                local,
                parent,
                children: existing_children,
                world: glam::Mat4::IDENTITY,
                normal_matrix: glam::Mat3::IDENTITY,
                dirty: true,
            },
        );
        if let Some(p) = parent
            && let Some(pn) = self.nodes.get_mut(&p)
            && !pn.children.contains(&id)
        {
            pn.children.push(id);
        }
        self.mark_dirty(id);
        Ok(())
    }

    /// Updates a node's local TRS and marks its subtree dirty.
    pub fn set_local(&mut self, id: ObjectId, local: LocalTrs) -> Result<(), SceneError> {
        if !local.translation.is_finite() || !local.scale.is_finite() {
            return Err(SceneError::InvalidWorldPose(id));
        }
        let node = self.nodes.get_mut(&id).ok_or(SceneError::MissingParent {
            object: id,
            parent: id,
        })?;
        node.local = local;
        self.mark_dirty(id);
        Ok(())
    }

    /// Reparents `id` under `new_parent` while preserving its world matrix (`parent_world^-1 * old_world`).
    pub fn reparent_keep_world(
        &mut self,
        id: ObjectId,
        new_parent: Option<ObjectId>,
    ) -> Result<(), SceneError> {
        if !self.nodes.contains_key(&id) {
            return Err(SceneError::MissingParent {
                object: id,
                parent: id,
            });
        }
        if let Some(np) = new_parent {
            if np == id || self.is_ancestor(id, np) {
                return Err(SceneError::ParentCycle(id));
            }
            if !self.nodes.contains_key(&np) {
                return Err(SceneError::MissingParent {
                    object: id,
                    parent: np,
                });
            }
        }
        self.update_dirty();
        let old_world = self.nodes[&id].world;
        let new_local_mat = match new_parent {
            Some(np) => self.nodes[&np].world.inverse() * old_world,
            None => old_world,
        };
        let (scale, rotation, translation) = new_local_mat.to_scale_rotation_translation();
        if !translation.is_finite() || !rotation.is_finite() || !scale.is_finite() {
            return Err(SceneError::InvalidWorldPose(id));
        }
        let old_parent = self.nodes[&id].parent;
        if let Some(op) = old_parent
            && let Some(opn) = self.nodes.get_mut(&op)
        {
            opn.children.retain(|&c| c != id);
        }
        let node = self.nodes.get_mut(&id).unwrap();
        node.parent = new_parent;
        node.local = LocalTrs {
            translation,
            rotation: rotation.normalize(),
            scale,
        };
        if let Some(np) = new_parent
            && let Some(npn) = self.nodes.get_mut(&np)
            && !npn.children.contains(&id)
        {
            npn.children.push(id);
        }
        self.mark_dirty(id);
        Ok(())
    }

    /// Recomputes world and normal matrices only for dirty subtrees.
    pub fn update_dirty(&mut self) {
        let roots: Vec<ObjectId> = self
            .nodes
            .iter()
            .filter_map(|(&id, n)| n.parent.is_none().then_some(id))
            .collect();
        let mut stack: Vec<(ObjectId, glam::Mat4, bool)> = roots
            .into_iter()
            .map(|id| (id, glam::Mat4::IDENTITY, false))
            .collect();
        while let Some((id, parent_world, parent_dirty)) = stack.pop() {
            let (world, dirty, children) = {
                let node = match self.nodes.get_mut(&id) {
                    Some(n) => n,
                    None => continue,
                };
                let recompute = node.dirty || parent_dirty;
                if recompute {
                    node.world = parent_world * node.local.matrix();
                    let linear = glam::Mat3::from_mat4(node.world);
                    let det = linear.determinant();
                    node.normal_matrix = if det.is_finite() && det.abs() > 1e-12 {
                        linear.inverse().transpose()
                    } else {
                        glam::Mat3::IDENTITY
                    };
                    node.dirty = false;
                }
                (node.world, recompute, node.children.clone())
            };
            for child in children {
                stack.push((child, world, dirty));
            }
        }
    }

    /// Returns cached `(world_matrix, normal_matrix)` after flushing dirty transforms.
    pub fn world_and_normal(&mut self, id: ObjectId) -> Option<(glam::Mat4, glam::Mat3)> {
        if !self.nodes.contains_key(&id) {
            return None;
        }
        self.update_dirty();
        self.nodes.get(&id).map(|n| (n.world, n.normal_matrix))
    }

    fn is_ancestor(&self, ancestor: ObjectId, mut node: ObjectId) -> bool {
        while let Some(n) = self.nodes.get(&node) {
            let Some(p) = n.parent else {
                return false;
            };
            if p == ancestor {
                return true;
            }
            node = p;
        }
        false
    }

    fn mark_dirty(&mut self, root: ObjectId) {
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            if let Some(n) = self.nodes.get_mut(&id) {
                if n.dirty {
                    continue;
                }
                n.dirty = true;
                stack.extend(n.children.iter().copied());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_tree_normal_matrix_reparent_keep_world_and_cycle_guard() {
        let mut tree = TransformTree::new();
        let root = ObjectId(1);
        let child = ObjectId(2);
        let alt = ObjectId(3);
        tree.insert(
            root,
            None,
            LocalTrs {
                translation: glam::Vec3::new(2.0, 0.0, 0.0),
                rotation: glam::Quat::IDENTITY,
                scale: glam::Vec3::new(2.0, 1.0, 1.0),
            },
        )
        .unwrap();
        tree.insert(
            child,
            Some(root),
            LocalTrs {
                translation: glam::Vec3::new(1.0, 3.0, 0.0),
                rotation: glam::Quat::IDENTITY,
                scale: glam::Vec3::ONE,
            },
        )
        .unwrap();
        tree.insert(
            alt,
            None,
            LocalTrs {
                translation: glam::Vec3::new(0.0, 1.0, 5.0),
                rotation: glam::Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
                scale: glam::Vec3::ONE,
            },
        )
        .unwrap();
        // Reject cycle: making root a child of child.
        assert!(matches!(
            tree.reparent_keep_world(root, Some(child)),
            Err(SceneError::ParentCycle(_))
        ));
        let (before_w, before_n) = tree.world_and_normal(child).unwrap();
        assert!((before_w.w_axis.x - 4.0).abs() < 1e-5);
        assert!((before_n.x_axis.x - 0.5).abs() < 1e-5);
        tree.reparent_keep_world(child, Some(alt)).unwrap();
        let (after_w, _) = tree.world_and_normal(child).unwrap();
        assert!(
            after_w
                .w_axis
                .truncate()
                .distance(before_w.w_axis.truncate())
                < 1e-4
        );
    }
}
