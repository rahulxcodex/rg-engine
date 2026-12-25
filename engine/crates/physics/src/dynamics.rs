//! Optional Rapier integration. The RG query view is updated after each body step.
use crate::{
    ColliderKey, Layers, Mobility, PhysicsError, QueryScene, SceneCollider,
    query_scene::{isometry, pose, vec, vector},
};
use glam::Vec3;
use rapier3d::prelude as rp;
use rg_core::{Pose, TICK_SECONDS};
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Debug, Clone, Copy)]
pub struct BodyMaterial {
    pub friction: f32,
    pub restitution: f32,
}

impl Default for BodyMaterial {
    fn default() -> Self {
        Self {
            friction: 0.6,
            restitution: 0.0,
        }
    }
}

impl BodyMaterial {
    fn valid(self) -> bool {
        self.friction.is_finite() && self.friction >= 0.0 && (0.0..=1.0).contains(&self.restitution)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BodyState {
    pub pose: Pose,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
    pub sleeping: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ContactPair(pub ColliderKey, pub ColliderKey);

pub struct Dynamics {
    pipeline: rp::PhysicsPipeline,
    bodies: rp::RigidBodySet,
    colliders: rp::ColliderSet,
    islands: rp::IslandManager,
    broad: rp::BroadPhaseMultiSap,
    narrow: rp::NarrowPhase,
    impulses: rp::ImpulseJointSet,
    multibodies: rp::MultibodyJointSet,
    ccd: rp::CCDSolver,
    gravity: Vec3,
    parameters: rp::IntegrationParameters,
    dynamic: BTreeMap<ColliderKey, rp::RigidBodyHandle>,
    fixtures: BTreeMap<ColliderKey, (rp::RigidBodyHandle, Pose)>,
    keys: HashMap<rp::ColliderHandle, ColliderKey>,
    materials: BTreeMap<ColliderKey, BodyMaterial>,
    contacts: Vec<ContactPair>,
}

impl Dynamics {
    pub fn new(gravity: Vec3) -> Result<Self, PhysicsError> {
        if !gravity.is_finite() {
            return Err(PhysicsError::InvalidInput);
        }
        Ok(Self {
            pipeline: rp::PhysicsPipeline::new(),
            bodies: rp::RigidBodySet::new(),
            colliders: rp::ColliderSet::new(),
            islands: rp::IslandManager::new(),
            broad: rp::BroadPhaseMultiSap::new(),
            narrow: rp::NarrowPhase::new(),
            impulses: rp::ImpulseJointSet::new(),
            multibodies: rp::MultibodyJointSet::new(),
            ccd: rp::CCDSolver::new(),
            gravity,
            parameters: rp::IntegrationParameters {
                dt: TICK_SECONDS,
                max_ccd_substeps: 4,
                ..Default::default()
            },
            dynamic: BTreeMap::new(),
            fixtures: BTreeMap::new(),
            keys: HashMap::new(),
            materials: BTreeMap::new(),
            contacts: Vec::new(),
        })
    }

    pub fn set_material(
        &mut self,
        key: ColliderKey,
        material: BodyMaterial,
    ) -> Result<(), PhysicsError> {
        if !material.valid() {
            return Err(PhysicsError::InvalidInput);
        }
        if !self.dynamic.contains_key(&key) && !self.fixtures.contains_key(&key) {
            return Err(PhysicsError::MissingCollider(key));
        }
        self.materials.insert(key, material);
        Ok(())
    }

    pub fn spawn(
        &mut self,
        scene: &mut QueryScene,
        key: ColliderKey,
        mut collider: SceneCollider,
        mass: f32,
        material: BodyMaterial,
        ccd: bool,
    ) -> Result<(), PhysicsError> {
        if !mass.is_finite()
            || mass <= 0.0
            || !material.valid()
            || collider.sensor
            || !collider.layers.intersects(Layers::SOLID)
        {
            return Err(PhysicsError::InvalidInput);
        }
        if self.dynamic.contains_key(&key) || self.fixtures.contains_key(&key) {
            return Err(PhysicsError::DuplicateCollider(key));
        }
        collider.mobility = Mobility::Moving;
        scene.insert(key, collider.clone())?;
        let body = self.bodies.insert(
            rp::RigidBodyBuilder::dynamic()
                .position(isometry(collider.pose))
                .ccd_enabled(ccd),
        );
        let part = builder(&collider, material).mass(mass);
        let handle = self
            .colliders
            .insert_with_parent(part, body, &mut self.bodies);
        self.bodies[body].recompute_mass_properties_from_colliders(&self.colliders);
        self.keys.insert(handle, key);
        self.materials.insert(key, material);
        self.dynamic.insert(key, body);
        Ok(())
    }

    pub fn despawn(
        &mut self,
        scene: &mut QueryScene,
        key: ColliderKey,
    ) -> Result<(), PhysicsError> {
        let handle = self
            .dynamic
            .remove(&key)
            .ok_or(PhysicsError::MissingCollider(key))?;
        self.remove_body(handle);
        scene.remove(key);
        self.materials.remove(&key);
        Ok(())
    }

    pub fn apply_impulse(
        &mut self,
        key: ColliderKey,
        impulse: Vec3,
        point: Option<Vec3>,
    ) -> Result<(), PhysicsError> {
        if !impulse.is_finite() || point.is_some_and(|p| !p.is_finite()) {
            return Err(PhysicsError::InvalidInput);
        }
        let body = self.body_mut(key)?;
        if let Some(point) = point {
            body.apply_impulse_at_point(vector(impulse), crate::query_scene::point(point), true);
        } else {
            body.apply_impulse(vector(impulse), true);
        }
        Ok(())
    }

    pub fn add_force(
        &mut self,
        key: ColliderKey,
        force: Vec3,
        torque: Vec3,
    ) -> Result<(), PhysicsError> {
        if !force.is_finite() || !torque.is_finite() {
            return Err(PhysicsError::InvalidInput);
        }
        let body = self.body_mut(key)?;
        body.add_force(vector(force), true);
        body.add_torque(vector(torque), true);
        Ok(())
    }

    pub fn state(&self, key: ColliderKey) -> Option<BodyState> {
        let body = self.bodies.get(*self.dynamic.get(&key)?)?;
        Some(BodyState {
            pose: pose(body.position())?,
            linear_velocity: vec(*body.linvel()),
            angular_velocity: vec(*body.angvel()),
            sleeping: body.is_sleeping(),
        })
    }

    pub fn restore(
        &mut self,
        scene: &mut QueryScene,
        key: ColliderKey,
        state: BodyState,
    ) -> Result<(), PhysicsError> {
        if !state.linear_velocity.is_finite() || !state.angular_velocity.is_finite() {
            return Err(PhysicsError::InvalidInput);
        }
        let body = self.body_mut(key)?;
        scene.set_pose(key, state.pose)?;
        body.set_position(isometry(state.pose), true);
        body.set_linvel(vector(state.linear_velocity), true);
        body.set_angvel(vector(state.angular_velocity), true);
        body.reset_forces(false);
        body.reset_torques(false);
        if state.sleeping {
            body.sleep();
        }
        Ok(())
    }

    pub fn contacts(&self) -> &[ContactPair] {
        &self.contacts
    }

    pub fn tick(&mut self, scene: &mut QueryScene) -> Result<(), PhysicsError> {
        if let Some(&missing) = self.dynamic.keys().find(|&&key| scene.get(key).is_none()) {
            return Err(PhysicsError::MissingCollider(missing));
        }
        self.sync_fixtures(scene);
        for (&key, &handle) in &self.dynamic {
            let material = self.materials[&key];
            let part = self.bodies[handle].colliders()[0];
            self.colliders[part].set_friction(material.friction);
            self.colliders[part].set_restitution(material.restitution);
        }
        self.pipeline.step(
            &vector(self.gravity),
            &self.parameters,
            &mut self.islands,
            &mut self.broad,
            &mut self.narrow,
            &mut self.bodies,
            &mut self.colliders,
            &mut self.impulses,
            &mut self.multibodies,
            &mut self.ccd,
            None,
            &(),
            &(),
        );
        let mut poses = Vec::with_capacity(self.dynamic.len());
        for (&key, &handle) in &self.dynamic {
            let body = &mut self.bodies[handle];
            body.reset_forces(false);
            body.reset_torques(false);
            poses.push((
                key,
                pose(body.position()).ok_or(PhysicsError::InvalidInput)?,
            ));
        }
        scene.set_poses(poses)?;
        self.contacts = self
            .narrow
            .contact_pairs()
            .filter(|pair| pair.has_any_active_contact)
            .filter_map(|pair| {
                let a = *self.keys.get(&pair.collider1)?;
                let b = *self.keys.get(&pair.collider2)?;
                Some(ContactPair(a.min(b), a.max(b)))
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        Ok(())
    }

    /// Returns sorted, unique owner-level contact pairs for the last dynamics step (`logic/02.3`).
    pub fn owner_contact_pairs(&self) -> Vec<(rg_core::EntityId, rg_core::EntityId)> {
        self.contacts
            .iter()
            .filter_map(|ContactPair(a, b)| {
                (a.owner != b.owner).then_some((a.owner.min(b.owner), a.owner.max(b.owner)))
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    fn body_mut(&mut self, key: ColliderKey) -> Result<&mut rp::RigidBody, PhysicsError> {
        self.dynamic
            .get(&key)
            .and_then(|&handle| self.bodies.get_mut(handle))
            .ok_or(PhysicsError::MissingCollider(key))
    }

    fn sync_fixtures(&mut self, scene: &QueryScene) {
        let allowed = |c: &SceneCollider| !c.sensor && c.layers.intersects(Layers::SOLID);
        let removed: Vec<_> = self
            .fixtures
            .keys()
            .copied()
            .filter(|&key| !scene.get(key).is_some_and(allowed))
            .collect();
        for key in removed {
            let (body, _) = self.fixtures.remove(&key).unwrap();
            self.remove_body(body);
            self.materials.remove(&key);
        }
        for (key, collider) in scene
            .iter()
            .filter(|(key, c)| !self.dynamic.contains_key(key) && allowed(c))
        {
            let material = self.materials.get(&key).copied().unwrap_or_default();
            if let Some((handle, previous)) = self.fixtures.get_mut(&key) {
                let body = &mut self.bodies[*handle];
                if collider.mobility == Mobility::Moving {
                    if !body.is_kinematic() {
                        body.set_body_type(rp::RigidBodyType::KinematicPositionBased, true);
                    }
                    body.set_next_kinematic_position(isometry(collider.pose));
                } else {
                    if !body.is_fixed() {
                        body.set_body_type(rp::RigidBodyType::Fixed, true);
                    }
                    if *previous != collider.pose {
                        body.set_position(isometry(collider.pose), true);
                    }
                }
                *previous = collider.pose;
                let parts: Vec<_> = body.colliders().to_vec();
                let groups = groups(collider);
                for part_handle in parts {
                    let part = &mut self.colliders[part_handle];
                    if !std::sync::Arc::ptr_eq(&part.shared_shape().0, &collider.shape.shape.0) {
                        part.set_shape(collider.shape.shape.clone());
                    }
                    if part.collision_groups() != groups {
                        part.set_collision_groups(groups);
                    }
                    part.set_friction(material.friction);
                    part.set_restitution(material.restitution);
                }
            } else {
                let body = match collider.mobility {
                    Mobility::Static => rp::RigidBodyBuilder::fixed(),
                    Mobility::Moving => rp::RigidBodyBuilder::kinematic_position_based(),
                };
                let handle = self.bodies.insert(body.position(isometry(collider.pose)));
                let part = self.colliders.insert_with_parent(
                    builder(collider, material),
                    handle,
                    &mut self.bodies,
                );
                self.keys.insert(part, key);
                self.fixtures.insert(key, (handle, collider.pose));
            }
        }
    }

    fn remove_body(&mut self, handle: rp::RigidBodyHandle) {
        for part in self.bodies[handle].colliders().to_vec() {
            let affected: Vec<_> = self
                .narrow
                .contact_pairs_with(part)
                .flat_map(|pair| [pair.collider1, pair.collider2])
                .filter(|&c| c != part)
                .filter_map(|c| self.colliders.get(c)?.parent())
                .collect();
            for other in affected {
                self.bodies[other].wake_up(true);
            }
            self.keys.remove(&part);
        }
        self.bodies.remove(
            handle,
            &mut self.islands,
            &mut self.colliders,
            &mut self.impulses,
            &mut self.multibodies,
            true,
        );
    }
}

fn builder(collider: &SceneCollider, material: BodyMaterial) -> rp::ColliderBuilder {
    rp::ColliderBuilder::new(collider.shape.shape.clone())
        .friction(material.friction)
        .restitution(material.restitution)
        .collision_groups(groups(collider))
}

fn groups(collider: &SceneCollider) -> rp::InteractionGroups {
    rp::InteractionGroups::new(
        rp::Group::from_bits_retain(collider.layers.0),
        rp::Group::from_bits_retain(collider.mask.0),
    )
}
