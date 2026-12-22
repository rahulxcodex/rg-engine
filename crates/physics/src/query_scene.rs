use crate::PhysicsError;
use glam::Vec3;
use parry3d::{
    na::{Isometry3, Point3, Quaternion, Translation3, UnitQuaternion, Vector3},
    query::{self, Ray, ShapeCastOptions},
    shape::{SharedShape, TriMeshFlags},
};
use rg_core::{Aabb, AcousticOccluder, Bvh, EntityId, OcclusionResult, PortalAcousticState, Pose};
use std::collections::{BTreeMap, VecDeque};

pub const CONTACT_MARGIN: f32 = 0.001;
const TIE_METERS: f32 = 0.00001;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ColliderKey {
    pub owner: EntityId,
    pub part: u16,
}

impl ColliderKey {
    pub const fn new(owner: EntityId, part: u16) -> Self {
        Self { owner, part }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layers(pub u32);

impl Layers {
    pub const NONE: Self = Self(0);
    pub const ALL: Self = Self(u32::MAX);
    pub const SOLID: Self = Self(1 << 0);
    pub const SIGHT: Self = Self(1 << 1);
    pub const COVER: Self = Self(1 << 2);
    pub const HURT: Self = Self(1 << 3);
    pub const SENSOR: Self = Self(1 << 4);
    pub const INTERACTION: Self = Self(1 << 5);
    pub const ACOUSTIC: Self = Self(1 << 6);
    pub const ACTOR: Self = Self(1 << 7);

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
    pub const fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
}

pub use rg_core::SurfaceId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mobility {
    Static,
    Moving,
}

#[derive(Debug, Clone)]
pub struct ColliderShape {
    pub(crate) shape: SharedShape,
    pub(crate) convex: bool,
}

impl ColliderShape {
    pub fn ball(radius: f32) -> Result<Self, PhysicsError> {
        if !radius.is_finite() || radius <= 0.0 {
            return Err(PhysicsError::InvalidInput);
        }
        Ok(Self {
            shape: SharedShape::ball(radius),
            convex: true,
        })
    }

    pub fn cuboid(half_extents: Vec3) -> Result<Self, PhysicsError> {
        if !half_extents.is_finite() || half_extents.min_element() <= 0.0 {
            return Err(PhysicsError::InvalidInput);
        }
        Ok(Self {
            shape: SharedShape::cuboid(half_extents.x, half_extents.y, half_extents.z),
            convex: true,
        })
    }

    pub fn capsule(radius: f32, height: f32) -> Result<Self, PhysicsError> {
        if !radius.is_finite() || !height.is_finite() || radius <= 0.0 || height < 2.0 * radius {
            return Err(PhysicsError::InvalidInput);
        }
        if height == 2.0 * radius {
            return Self::ball(radius);
        }
        Ok(Self {
            shape: SharedShape::capsule_y(height * 0.5 - radius, radius),
            convex: true,
        })
    }

    pub fn convex_hull(points: &[Vec3]) -> Result<Self, PhysicsError> {
        if points.len() < 4 || points.iter().any(|p| !p.is_finite()) {
            return Err(PhysicsError::InvalidInput);
        }
        let points: Vec<_> = points.iter().copied().map(point).collect();
        let shape = SharedShape::convex_hull(&points).ok_or(PhysicsError::InvalidInput)?;
        Ok(Self {
            shape,
            convex: true,
        })
    }

    /// One cooked static cell. Parry keeps the triangle BVH with the shared mesh.
    pub fn triangle_mesh(
        vertices: &[Vec3],
        triangles: Vec<[u32; 3]>,
    ) -> Result<Self, PhysicsError> {
        if triangles.is_empty()
            || vertices.iter().any(|v| !v.is_finite())
            || triangles
                .iter()
                .flatten()
                .any(|&i| i as usize >= vertices.len())
        {
            return Err(PhysicsError::InvalidInput);
        }
        for &[a, b, c] in &triangles {
            let a = vertices[a as usize];
            let area = (vertices[b as usize] - a)
                .cross(vertices[c as usize] - a)
                .length_squared();
            if !area.is_finite() || area <= 1e-16 {
                return Err(PhysicsError::InvalidInput);
            }
        }
        let shape = SharedShape::trimesh_with_flags(
            vertices.iter().copied().map(point).collect(),
            triangles,
            TriMeshFlags::FIX_INTERNAL_EDGES,
        )
        .map_err(|_| PhysicsError::InvalidInput)?;
        Ok(Self {
            shape,
            convex: false,
        })
    }

    pub fn bounds_height(&self, pose: Pose) -> Result<f32, PhysicsError> {
        let bounds = self.bounds(pose)?;
        Ok(bounds.max().y - bounds.min().y)
    }

    pub fn bounds(&self, pose: Pose) -> Result<Aabb, PhysicsError> {
        let aabb = self.shape.compute_aabb(&isometry(pose));
        Aabb::new(vec(aabb.mins.coords), vec(aabb.maxs.coords)).ok_or(PhysicsError::InvalidInput)
    }
}

#[derive(Debug, Clone)]
pub struct SceneCollider {
    pub shape: ColliderShape,
    pub pose: Pose,
    pub layers: Layers,
    pub mask: Layers,
    pub surface: SurfaceId,
    pub mobility: Mobility,
    pub sensor: bool,
}

impl SceneCollider {
    pub fn solid(shape: ColliderShape, pose: Pose, surface: SurfaceId) -> Self {
        Self {
            shape,
            pose,
            layers: Layers::SOLID
                .union(Layers::SIGHT)
                .union(Layers::COVER)
                .union(Layers::ACOUSTIC),
            mask: Layers::ALL,
            surface,
            mobility: Mobility::Static,
            sensor: false,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct QueryFilter {
    pub layers: Layers,
    pub source: Layers,
    pub exclude_owner: Option<EntityId>,
    pub exclude_collider: Option<ColliderKey>,
    pub include_sensors: bool,
}

impl QueryFilter {
    pub const fn new(layers: Layers) -> Self {
        Self {
            layers,
            source: Layers::ALL,
            exclude_owner: None,
            exclude_collider: None,
            include_sensors: false,
        }
    }

    pub const fn excluding(mut self, id: EntityId) -> Self {
        self.exclude_owner = Some(id);
        self
    }

    fn accepts(self, key: ColliderKey, collider: &SceneCollider) -> bool {
        self.exclude_owner != Some(key.owner)
            && self.exclude_collider != Some(key)
            && self.layers.intersects(collider.layers)
            && self.source.intersects(collider.mask)
            && (self.include_sensors || !collider.sensor)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Hit {
    pub collider: ColliderKey,
    pub surface: SurfaceId,
    pub distance: f32,
    pub fraction: f32,
    pub point: Vec3,
    pub normal: Vec3,
    pub feature: u32,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Penetration {
    pub collider: ColliderKey,
    pub depth: f32,
    pub normal: Vec3,
}

#[derive(Debug, Default, Clone)]
pub struct QueryScene {
    colliders: BTreeMap<ColliderKey, (SceneCollider, Aabb)>,
    statics: Bvh<ColliderKey>,
    moving: Bvh<ColliderKey>,
}

impl QueryScene {
    pub fn from_colliders(
        colliders: impl IntoIterator<Item = (ColliderKey, SceneCollider)>,
    ) -> Result<Self, PhysicsError> {
        let mut scene = Self::default();
        for (key, collider) in colliders {
            let bounds = validate_collider(&collider)?;
            if scene.colliders.insert(key, (collider, bounds)).is_some() {
                return Err(PhysicsError::DuplicateCollider(key));
            }
        }
        scene.rebuild(Mobility::Static);
        scene.rebuild(Mobility::Moving);
        Ok(scene)
    }

    pub fn insert(
        &mut self,
        key: ColliderKey,
        collider: SceneCollider,
    ) -> Result<(), PhysicsError> {
        if self.colliders.contains_key(&key) {
            return Err(PhysicsError::DuplicateCollider(key));
        }
        let mobility = collider.mobility;
        let bounds = validate_collider(&collider)?;
        self.colliders.insert(key, (collider, bounds));
        self.rebuild(mobility);
        Ok(())
    }

    pub fn remove(&mut self, key: ColliderKey) -> Option<SceneCollider> {
        let (removed, _) = self.colliders.remove(&key)?;
        self.rebuild(removed.mobility);
        Some(removed)
    }

    pub fn get(&self, key: ColliderKey) -> Option<&SceneCollider> {
        self.colliders.get(&key).map(|(entry, _)| entry)
    }

    pub fn iter(&self) -> impl Iterator<Item = (ColliderKey, &SceneCollider)> {
        self.colliders.iter().map(|(&key, (entry, _))| (key, entry))
    }

    pub fn set_pose(&mut self, key: ColliderKey, pose: Pose) -> Result<(), PhysicsError> {
        self.set_poses([(key, pose)])
    }

    /// Validate the full batch before publishing any poses.
    pub fn set_poses(
        &mut self,
        poses: impl IntoIterator<Item = (ColliderKey, Pose)>,
    ) -> Result<(), PhysicsError> {
        let changes = poses
            .into_iter()
            .map(|(key, pose)| {
                let collider = self.get(key).ok_or(PhysicsError::MissingCollider(key))?;
                Ok((key, pose, collider.shape.bounds(pose)?))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if changes.is_empty() {
            return Ok(());
        }
        let mut edited_static = false;
        let mut edited_moving = false;
        for (key, pose, bounds) in changes {
            let (collider, stored) = self.colliders.get_mut(&key).unwrap();
            collider.pose = pose;
            *stored = bounds;
            edited_static |= collider.mobility == Mobility::Static;
            edited_moving |= collider.mobility == Mobility::Moving;
        }
        if edited_static {
            self.statics.refit(|key| self.colliders[&key].1);
        }
        if edited_moving {
            self.moving.refit(|key| self.colliders[&key].1);
        }
        Ok(())
    }

    /// Replaces an existing collider's shape in-place without remove+insert double BVH rebuilds.
    pub fn update_shape(
        &mut self,
        key: ColliderKey,
        shape: ColliderShape,
    ) -> Result<(), PhysicsError> {
        let existing = self.get(key).ok_or(PhysicsError::MissingCollider(key))?;
        let bounds = shape.bounds(existing.pose)?;
        let (collider, stored) = self.colliders.get_mut(&key).unwrap();
        collider.shape = shape;
        *stored = bounds;
        let mobility = collider.mobility;
        match mobility {
            Mobility::Static => self.statics.refit(|k| self.colliders[&k].1),
            Mobility::Moving => self.moving.refit(|k| self.colliders[&k].1),
        }
        Ok(())
    }

    fn rebuild(&mut self, mobility: Mobility) {
        let entries = self
            .colliders
            .iter()
            .filter(|(_, (c, _))| c.mobility == mobility)
            .map(|(&key, (_, bounds))| (key, *bounds))
            .collect();
        *match mobility {
            Mobility::Static => &mut self.statics,
            Mobility::Moving => &mut self.moving,
        } = Bvh::build(entries);
    }

    pub(crate) fn candidates(
        &self,
        bounds: Aabb,
        filter: QueryFilter,
    ) -> Vec<(ColliderKey, &SceneCollider)> {
        let mut out = Vec::new();
        let mut accept = |key| {
            let collider = &self.colliders[&key].0;
            if filter.accepts(key, collider) {
                out.push((key, collider));
            }
        };
        self.statics
            .visit(|aabb| aabb.intersects(bounds), &mut accept);
        self.moving.visit(|aabb| aabb.intersects(bounds), accept);
        out.sort_unstable_by_key(|entry| entry.0);
        out
    }

    fn ray_candidates(
        &self,
        origin: Vec3,
        dir: Vec3,
        distance: f32,
        filter: QueryFilter,
    ) -> Vec<(ColliderKey, &SceneCollider)> {
        let mut out = Vec::new();
        let mut accept = |key| {
            let collider = &self.colliders[&key].0;
            if filter.accepts(key, collider) {
                out.push((key, collider));
            }
        };
        self.statics.visit(
            |aabb| aabb.ray_intersect_t(origin, dir, distance).is_some(),
            &mut accept,
        );
        self.moving.visit(
            |aabb| aabb.ray_intersect_t(origin, dir, distance).is_some(),
            accept,
        );
        out.sort_unstable_by_key(|entry| entry.0);
        out
    }

    pub fn raycast(
        &self,
        origin: Vec3,
        direction: Vec3,
        distance: f32,
        filter: QueryFilter,
    ) -> Result<Option<Hit>, PhysicsError> {
        if !distance.is_finite() || distance <= 0.0 {
            return Err(PhysicsError::InvalidInput);
        }
        let direction = direction
            .try_normalize()
            .ok_or(PhysicsError::InvalidInput)?;
        let end = origin + direction * distance;
        if !origin.is_finite() || !end.is_finite() {
            return Err(PhysicsError::InvalidInput);
        }
        let ray = Ray::new(point(origin), vector(direction));
        let hits = self
            .ray_candidates(origin, direction, distance, filter)
            .into_iter()
            .filter_map(|(key, collider)| {
                let hit = collider.shape.shape.cast_ray_and_get_normal(
                    &isometry(collider.pose),
                    &ray,
                    distance,
                    true,
                )?;
                let feature = match hit.feature {
                    parry3d::shape::FeatureId::Face(i)
                    | parry3d::shape::FeatureId::Edge(i)
                    | parry3d::shape::FeatureId::Vertex(i) => i,
                    _ => u32::MAX,
                };
                Some(Hit {
                    collider: key,
                    surface: collider.surface,
                    distance: hit.time_of_impact,
                    fraction: hit.time_of_impact / distance,
                    point: origin + direction * hit.time_of_impact,
                    normal: vec(hit.normal),
                    feature,
                })
            })
            .collect();
        Ok(self.earliest(hits).into_iter().next())
    }

    pub fn sweep(
        &self,
        shape: &ColliderShape,
        pose: Pose,
        delta: Vec3,
        filter: QueryFilter,
    ) -> Result<Option<Hit>, PhysicsError> {
        Ok(self
            .sweep_group(shape, pose, delta, filter, true)?
            .into_iter()
            .next())
    }

    /// Return contacts at the earliest impact, with solid cover taking precedence in ties.
    pub fn sweep_group(
        &self,
        shape: &ColliderShape,
        pose: Pose,
        delta: Vec3,
        filter: QueryFilter,
        stop_at_penetration: bool,
    ) -> Result<Vec<Hit>, PhysicsError> {
        self.sweep_group_where(shape, pose, delta, filter, stop_at_penetration, |_| true)
    }

    pub(crate) fn sweep_group_where(
        &self,
        shape: &ColliderShape,
        pose: Pose,
        delta: Vec3,
        filter: QueryFilter,
        stop_at_penetration: bool,
        include: impl Fn(ColliderKey) -> bool,
    ) -> Result<Vec<Hit>, PhysicsError> {
        if !shape.convex {
            return Err(PhysicsError::UnsupportedShape);
        }
        let length = delta.length();
        if !length.is_finite() {
            return Err(PhysicsError::InvalidInput);
        }
        if length <= f32::EPSILON {
            return Ok(Vec::new());
        }
        let bounds = shape.bounds(pose)?;
        let end = bounds.translated(delta).ok_or(PhysicsError::InvalidInput)?;
        let start_iso = isometry(pose);
        let velocity = vector(delta);
        let options = ShapeCastOptions {
            max_time_of_impact: 1.0,
            stop_at_penetration,
            ..Default::default()
        };
        let mut hits = Vec::new();
        for (key, collider) in self.candidates(bounds.union(end), filter) {
            if !include(key) {
                continue;
            }
            let other = isometry(collider.pose);
            if let Some(hit) = query::cast_shapes(
                &start_iso,
                &velocity,
                &*shape.shape,
                &other,
                &Vector3::zeros(),
                &*collider.shape.shape,
                options,
            )
            .map_err(|_| PhysicsError::UnsupportedShape)?
            {
                let normal = collider.pose.rotation() * vec(hit.normal2.into_inner());
                if !stop_at_penetration && hit.time_of_impact <= 1e-6 && delta.dot(normal) >= -1e-6
                {
                    continue;
                }
                hits.push(Hit {
                    collider: key,
                    surface: collider.surface,
                    distance: length * hit.time_of_impact,
                    fraction: hit.time_of_impact,
                    point: collider.pose.point(vec(hit.witness2.coords)),
                    normal,
                    feature: u32::MAX,
                });
            }
        }
        Ok(self.earliest(hits))
    }

    pub(crate) fn rotation_fraction(
        &self,
        shape: &ColliderShape,
        start: Pose,
        end: Pose,
        filter: QueryFilter,
        include: impl Fn(ColliderKey) -> bool,
    ) -> Result<f32, PhysicsError> {
        let bounds = shape.bounds(Pose::IDENTITY)?;
        let radius = bounds.min().abs().max(bounds.max().abs()).length();
        let min = start.position().min(end.position()) - Vec3::splat(radius);
        let max = start.position().max(end.position()) + Vec3::splat(radius);
        let region = Aabb::new(min, max).ok_or(PhysicsError::InvalidInput)?;
        let angular = rotation_delta(start, end);
        let delta = end.position() - start.position();
        let speed = delta.length() + angular.length() * radius;
        if !speed.is_finite() {
            return Err(PhysicsError::InvalidInput);
        }
        if speed <= f32::EPSILON {
            return Ok(1.0);
        }
        let motion = query::NonlinearRigidMotion::new(
            isometry(start),
            Point3::origin(),
            vector(delta),
            vector(angular),
        );
        let mut fraction: f32 = 1.0;
        for (key, collider) in self.candidates(region, filter) {
            if !include(key) {
                continue;
            }
            let other = query::NonlinearRigidMotion::constant_position(isometry(collider.pose));
            if let Some(hit) = query::cast_shapes_nonlinear(
                &motion,
                &*shape.shape,
                &other,
                &*collider.shape.shape,
                0.0,
                fraction,
                false,
            )
            .map_err(|_| PhysicsError::UnsupportedShape)?
            {
                fraction = (hit.time_of_impact - CONTACT_MARGIN / speed).clamp(0.0, fraction);
            }
        }
        Ok(fraction)
    }

    fn earliest(&self, mut hits: Vec<Hit>) -> Vec<Hit> {
        let Some(earliest) = hits.iter().map(|h| h.distance).min_by(f32::total_cmp) else {
            return hits;
        };
        hits.retain(|hit| hit.distance <= earliest + TIE_METERS);
        hits.sort_unstable_by_key(|hit| {
            let cover = self.colliders[&hit.collider]
                .0
                .layers
                .intersects(Layers::COVER);
            (!cover, hit.collider, hit.feature)
        });
        hits
    }

    pub fn overlap(
        &self,
        shape: &ColliderShape,
        pose: Pose,
        filter: QueryFilter,
    ) -> Result<Vec<ColliderKey>, PhysicsError> {
        if !shape.convex {
            return Err(PhysicsError::UnsupportedShape);
        }
        let mut result = Vec::new();
        let at = isometry(pose);
        for (key, collider) in self.candidates(shape.bounds(pose)?, filter) {
            if intersects(shape, at, collider)? {
                result.push(key);
            }
        }
        Ok(result)
    }

    pub(crate) fn penetrations(
        &self,
        shape: &ColliderShape,
        pose: Pose,
        filter: QueryFilter,
    ) -> Result<Vec<Penetration>, PhysicsError> {
        let at = isometry(pose);
        let mut result = Vec::new();
        for (key, collider) in self.candidates(shape.bounds(pose)?, filter) {
            if let Some(contact) = query::contact(
                &at,
                &*shape.shape,
                &isometry(collider.pose),
                &*collider.shape.shape,
                0.0,
            )
            .map_err(|_| PhysicsError::UnsupportedShape)?
                && contact.dist < -TIE_METERS
            {
                result.push(Penetration {
                    collider: key,
                    depth: -contact.dist,
                    normal: vec(contact.normal2.into_inner()),
                });
            }
        }
        result.sort_unstable_by(|a, b| {
            b.depth
                .total_cmp(&a.depth)
                .then(a.collider.cmp(&b.collider))
        });
        Ok(result)
    }
}

fn validate_collider(collider: &SceneCollider) -> Result<Aabb, PhysicsError> {
    if (collider.mobility == Mobility::Moving || collider.sensor) && !collider.shape.convex {
        return Err(PhysicsError::UnsupportedShape);
    }
    collider.shape.bounds(collider.pose)
}

pub(crate) fn intersects(
    shape: &ColliderShape,
    at: Isometry3<f32>,
    other: &SceneCollider,
) -> Result<bool, PhysicsError> {
    query::intersection_test(
        &at,
        &*shape.shape,
        &isometry(other.pose),
        &*other.shape.shape,
    )
    .map_err(|_| PhysicsError::UnsupportedShape)
}

pub(crate) fn rotation_delta(start: Pose, end: Pose) -> Vec3 {
    let delta = end.rotation() * start.rotation().conjugate();
    let shortest = if delta.w < 0.0 { -delta } else { delta };
    shortest.to_scaled_axis()
}

pub(crate) fn isometry(pose: Pose) -> Isometry3<f32> {
    let q = pose.rotation();
    Isometry3::from_parts(
        Translation3::from(vector(pose.position())),
        UnitQuaternion::new_normalize(Quaternion::new(q.w, q.x, q.y, q.z)),
    )
}

#[cfg(feature = "dynamics")]
pub(crate) fn pose(value: &Isometry3<f32>) -> Option<Pose> {
    let q = value.rotation.quaternion();
    Pose::new(
        vec(value.translation.vector),
        glam::Quat::from_xyzw(q.i, q.j, q.k, q.w),
    )
}

pub(crate) fn vector(v: Vec3) -> Vector3<f32> {
    Vector3::new(v.x, v.y, v.z)
}
pub(crate) fn point(v: Vec3) -> Point3<f32> {
    Point3::from(vector(v))
}
pub(crate) fn vec(v: Vector3<f32>) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}

/// Exact-tick read-only query scenes. The authority resets at epoch/round changes and
/// checks live generations and teleport eligibility before acting on a historic hit.
#[derive(Debug)]
pub struct QueryHistory {
    frames: VecDeque<(u64, QueryScene)>,
    capacity: usize,
}

impl QueryHistory {
    pub fn new(capacity: usize) -> Self {
        Self {
            frames: VecDeque::new(),
            capacity: capacity.max(1),
        }
    }

    pub fn record(&mut self, tick: u64, scene: &QueryScene) -> Result<(), PhysicsError> {
        if self.frames.back().is_some_and(|(last, _)| *last >= tick) {
            return Err(PhysicsError::InvalidInput);
        }
        if self.frames.len() == self.capacity {
            self.frames.pop_front();
        }
        self.frames.push_back((tick, scene.clone()));
        Ok(())
    }

    pub fn at(&self, tick: u64) -> Option<&QueryScene> {
        let idx = self
            .frames
            .binary_search_by_key(&tick, |(time, _)| *time)
            .ok()?;
        Some(&self.frames[idx].1)
    }

    /// Interpolate continuous transforms between two consecutive saved ticks.
    /// The caller supplies continuity from its own teleport, life and round ledger.
    /// Structural and filter changes take effect on the newer tick.
    pub fn sample(
        &self,
        earlier: u64,
        alpha: f32,
        continuous: impl Fn(ColliderKey) -> bool,
    ) -> Result<Option<QueryScene>, PhysicsError> {
        if !(0.0..=1.0).contains(&alpha) {
            return Err(PhysicsError::InvalidInput);
        }
        let Some(previous) = self.at(earlier) else {
            return Ok(None);
        };
        if alpha == 0.0 {
            return Ok(Some(previous.clone()));
        }
        let Some(next) = earlier.checked_add(1).and_then(|tick| self.at(tick)) else {
            return Ok(None);
        };
        if alpha == 1.0 {
            return Ok(Some(next.clone()));
        }
        let mut scene = previous.clone();
        scene.set_poses(previous.iter().filter_map(|(key, before)| {
            let after = next.get(key)?;
            let same_shape = std::sync::Arc::ptr_eq(&before.shape.shape.0, &after.shape.shape.0);
            if before.pose == after.pose || !same_shape || !continuous(key) {
                return None;
            }
            Some((key, before.pose.interpolate(after.pose, alpha)))
        }))?;
        Ok(Some(scene))
    }

    pub fn clear(&mut self) {
        self.frames.clear();
    }
}

/// [`AcousticOccluder`] backed by a [`QueryScene`] with per-surface transmission loss in dB (`logic/02.1`, `03.2`).
#[derive(Debug)]
pub struct QuerySceneAcousticOccluder<'a> {
    scene: &'a QueryScene,
    filter: QueryFilter,
    default_loss_db: f32,
    surface_losses: BTreeMap<SurfaceId, f32>,
}

impl<'a> QuerySceneAcousticOccluder<'a> {
    /// Creates an occluder tracing rays with `filter` and falling back to `default_loss_db`.
    pub fn new(scene: &'a QueryScene, filter: QueryFilter, default_loss_db: f32) -> Self {
        Self {
            scene,
            filter,
            default_loss_db: if default_loss_db.is_finite() {
                default_loss_db.max(0.0)
            } else {
                PortalAcousticState::FALLBACK_BLOCKED_LOSS_DB
            },
            surface_losses: BTreeMap::new(),
        }
    }

    /// Sets the transmission loss in dB for a specific surface.
    pub fn with_surface_loss(mut self, surface: SurfaceId, loss_db: f32) -> Self {
        if loss_db.is_finite() && loss_db >= 0.0 {
            self.surface_losses.insert(surface, loss_db);
        }
        self
    }
}

impl AcousticOccluder for QuerySceneAcousticOccluder<'_> {
    fn trace_occlusion_loss_db(&self, from: Vec3, to: Vec3) -> OcclusionResult {
        if !from.is_finite() || !to.is_finite() {
            return OcclusionResult {
                loss_db: PortalAcousticState::FALLBACK_BLOCKED_LOSS_DB,
                budget_exhausted: true,
            };
        }
        let delta = to - from;
        let dist = delta.length();
        if dist <= 1e-4 {
            return OcclusionResult::CLEAR;
        }
        let Ok(hit) = self.scene.raycast(from, delta / dist, dist, self.filter) else {
            return OcclusionResult {
                loss_db: PortalAcousticState::FALLBACK_BLOCKED_LOSS_DB,
                budget_exhausted: true,
            };
        };
        if let Some(hit) = hit {
            let loss = self
                .surface_losses
                .get(&hit.surface)
                .copied()
                .unwrap_or(self.default_loss_db);
            OcclusionResult {
                loss_db: loss.min(PortalAcousticState::FALLBACK_BLOCKED_LOSS_DB * 2.0),
                budget_exhausted: false,
            }
        } else {
            OcclusionResult::CLEAR
        }
    }
}

/// Checks whether an interaction from `eye` facing `forward` reaches `target` within `max_reach_m`,
/// `min_facing_dot`, and without a blocking collider in between (`logic/02.1`).
pub fn interaction_reach_clear(
    scene: &QueryScene,
    eye: Vec3,
    forward: Vec3,
    target: Vec3,
    max_reach_m: f32,
    min_facing_dot: f32,
    filter: QueryFilter,
) -> Result<bool, PhysicsError> {
    if !eye.is_finite()
        || !forward.is_finite()
        || !target.is_finite()
        || !max_reach_m.is_finite()
        || max_reach_m <= 0.0
        || !min_facing_dot.is_finite()
    {
        return Err(PhysicsError::InvalidInput);
    }
    let delta = target - eye;
    let dist_sq = delta.length_squared();
    if dist_sq > max_reach_m * max_reach_m {
        return Ok(false);
    }
    let dist = dist_sq.sqrt();
    if dist <= 1e-5 {
        return Ok(true);
    }
    let dir = delta / dist;
    let fwd = forward.normalize_or_zero();
    if fwd == Vec3::ZERO || fwd.dot(dir) < min_facing_dot {
        return Ok(false);
    }
    let hit = scene.raycast(eye, dir, (dist - CONTACT_MARGIN).max(0.0), filter)?;
    Ok(hit.is_none())
}
