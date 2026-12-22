//! Shared spatial conventions and fixed-step scheduling for RG Engine.
#![forbid(unsafe_code)]

use glam::{Quat, Vec2, Vec3};
use std::time::Duration;

pub const TICK_HZ: u32 = 60;
pub const TICK_SECONDS: f32 = 1.0 / TICK_HZ as f32;
const SECOND: u128 = 1_000_000_000;

/// An identity scoped to a world epoch. Serials must never be reused within that epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityId {
    pub epoch: u64,
    pub serial: u64,
}

impl EntityId {
    pub const fn new(epoch: u64, serial: u64) -> Self {
        Self { epoch, serial }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    position: Vec3,
    rotation: Quat,
}

impl Pose {
    pub const IDENTITY: Self = Self {
        position: Vec3::ZERO,
        rotation: Quat::IDENTITY,
    };

    pub fn new(position: Vec3, rotation: Quat) -> Option<Self> {
        let length = rotation.length_squared();
        if !position.is_finite() || !length.is_finite() || length < 1e-12 {
            return None;
        }
        Some(Self {
            position,
            rotation: rotation.normalize(),
        })
    }

    pub fn at(position: Vec3) -> Option<Self> {
        Self::new(position, Quat::IDENTITY)
    }

    pub fn position(self) -> Vec3 {
        self.position
    }
    pub fn rotation(self) -> Quat {
        self.rotation
    }
    pub fn point(self, local: Vec3) -> Vec3 {
        self.position + self.rotation * local
    }
    pub fn local_point(self, world: Vec3) -> Vec3 {
        self.rotation.conjugate() * (world - self.position)
    }

    /// Returns the inverse rigid transform so `pose.mul(pose.inverse())` equals `Pose::IDENTITY`.
    pub fn inverse(self) -> Self {
        let inv_rot = self.rotation.conjugate().normalize();
        Self {
            position: inv_rot * (-self.position),
            rotation: inv_rot,
        }
    }

    /// Composes `self` followed by `child` in `self`'s local frame (`self * child`).
    #[allow(clippy::should_implement_trait)]
    pub fn mul(self, child: Self) -> Self {
        Self {
            position: self.position + self.rotation * child.position,
            rotation: (self.rotation * child.rotation).normalize(),
        }
    }

    pub fn interpolate(self, next: Self, fraction: f32) -> Self {
        let t = if fraction.is_finite() {
            fraction.clamp(0.0, 1.0)
        } else {
            1.0
        };
        Self {
            position: self.position.lerp(next.position, t),
            rotation: self.rotation.slerp(next.rotation, t).normalize(),
        }
    }
}

/// Canonical deterministic ordering key for simultaneous world work (`docs/logic/00-world.md` §00.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorldOrderKey {
    /// Declared priority (lower values execute earlier).
    pub priority: i32,
    /// Stable actor/owner entity ID.
    pub actor_id: EntityId,
    /// Per-command or per-owner action ordinal.
    pub action_ordinal: u32,
    /// Optional target entity ID (zeroed when untargeted).
    pub target_id: EntityId,
    /// Sub-index within an action (e.g. burst shot or pellet index).
    pub sub_index: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    min: Vec3,
    max: Vec3,
}

impl Aabb {
    pub fn new(min: Vec3, max: Vec3) -> Option<Self> {
        (min.is_finite() && max.is_finite() && min.cmple(max).all()).then_some(Self { min, max })
    }

    pub fn min(self) -> Vec3 {
        self.min
    }
    pub fn max(self) -> Vec3 {
        self.max
    }
    pub fn center(self) -> Vec3 {
        self.min * 0.5 + self.max * 0.5
    }
    pub fn half_extents(self) -> Vec3 {
        self.max * 0.5 - self.min * 0.5
    }
    /// Returns the total surface area of the box (used by SAH BVH construction).
    pub fn surface_area(self) -> f32 {
        let ext = (self.max - self.min).max(Vec3::ZERO);
        2.0 * (ext.x * ext.y + ext.y * ext.z + ext.z * ext.x)
    }
    pub fn union(self, other: Self) -> Self {
        Self {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }

    pub fn intersects(self, other: Self) -> bool {
        self.min.cmple(other.max).all() && other.min.cmple(self.max).all()
    }

    /// Intersects a ray (`origin + dir * t`, `t in [0, max_t]`) using the slab method.
    /// Returns the entry distance `t` if hit, or `None` on miss or non-finite input.
    pub fn ray_intersect_t(self, origin: Vec3, dir: Vec3, max_t: f32) -> Option<f32> {
        if !origin.is_finite() || !dir.is_finite() || !max_t.is_finite() || max_t < 0.0 {
            return None;
        }
        let mut tmin = 0.0_f32;
        let mut tmax = max_t;
        for axis in 0..3 {
            let o = origin[axis];
            let d = dir[axis];
            let bmin = self.min[axis];
            let bmax = self.max[axis];
            if d.abs() <= 1e-12 {
                if o < bmin || o > bmax {
                    return None;
                }
            } else {
                let inv = 1.0 / d;
                let mut t1 = (bmin - o) * inv;
                let mut t2 = (bmax - o) * inv;
                if t1 > t2 {
                    std::mem::swap(&mut t1, &mut t2);
                }
                tmin = tmin.max(t1);
                tmax = tmax.min(t2);
                if tmin > tmax {
                    return None;
                }
            }
        }
        Some(tmin)
    }

    pub fn translated(self, delta: Vec3) -> Option<Self> {
        Self::new(self.min + delta, self.max + delta)
    }

    pub fn positive_vertex(self, normal: Vec3) -> Vec3 {
        Vec3::select(normal.cmpge(Vec3::ZERO), self.max, self.min)
    }
}

const BVH_LEAF_CAPACITY: usize = 4;
const BVH_SAH_BINS: usize = 12;

#[derive(Debug, Clone, Copy)]
struct BvhNode {
    bounds: Aabb,
    /// For leaves: starting index in `leaves`. For branches: left child index (`right = left + 1`).
    left_or_first: u32,
    /// Non-zero for leaves (count of entries in `leaves`); zero for internal branches.
    leaf_count: u32,
}

#[derive(Debug, Clone, Copy)]
struct SahBin {
    bounds: Option<Aabb>,
    count: usize,
}

impl SahBin {
    const EMPTY: Self = Self {
        bounds: None,
        count: 0,
    };

    fn include(&mut self, b: Aabb) {
        self.bounds = Some(match self.bounds {
            Some(existing) => existing.union(b),
            None => b,
        });
        self.count += 1;
    }

    fn merge(self, other: Self) -> Self {
        match (self.bounds, other.bounds) {
            (Some(a), Some(b)) => Self {
                bounds: Some(a.union(b)),
                count: self.count + other.count,
            },
            (Some(_), None) => self,
            (None, Some(_)) => other,
            (None, None) => Self::EMPTY,
        }
    }
}

/// A deterministic flat linear BVH built with a 12-bin Surface Area Heuristic (SAH)
/// and bucketed leaves. Refit updates bounds bottom-up while preserving leaf membership.
#[derive(Debug, Clone)]
pub struct Bvh<K> {
    nodes: Vec<BvhNode>,
    leaves: Vec<(K, Aabb)>,
}

impl<K: Copy + Ord> Default for Bvh<K> {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            leaves: Vec::new(),
        }
    }
}

impl<K: Copy + Ord> Bvh<K> {
    /// Builds a flat SAH-optimized BVH from `(key, bounds)` pairs.
    pub fn build(mut entries: Vec<(K, Aabb)>) -> Self {
        if entries.is_empty() {
            return Self::default();
        }
        // Canonical initial order guarantees deterministic SAH ties across callers.
        entries.sort_unstable_by_key(|a| a.0);
        let mut nodes = Vec::with_capacity(entries.len().max(1) * 2);
        nodes.push(BvhNode {
            bounds: entries[0].1,
            left_or_first: 0,
            leaf_count: 0,
        });
        let len = entries.len();
        Self::build_range(&mut nodes, &mut entries, 0, 0, len);
        Self {
            nodes,
            leaves: entries,
        }
    }

    fn build_range(
        nodes: &mut Vec<BvhNode>,
        entries: &mut [(K, Aabb)],
        node_idx: usize,
        start: usize,
        count: usize,
    ) {
        let slice = &mut entries[start..start + count];
        let bounds = slice
            .iter()
            .map(|e| e.1)
            .reduce(Aabb::union)
            .expect("non-empty BVH node");
        nodes[node_idx].bounds = bounds;

        if count <= BVH_LEAF_CAPACITY {
            nodes[node_idx].left_or_first = start as u32;
            nodes[node_idx].leaf_count = count as u32;
            return;
        }

        let mut centroid_min = slice[0].1.center();
        let mut centroid_max = centroid_min;
        for &(_, b) in &slice[1..] {
            let c = b.center();
            centroid_min = centroid_min.min(c);
            centroid_max = centroid_max.max(c);
        }
        let parent_area = bounds.surface_area().max(1e-12);
        let mut best_cost = f32::INFINITY;
        let mut best_axis = 0usize;
        let mut best_split_pos = 0.0_f32;
        let mut found_split = false;

        for axis in 0..3 {
            let extent = centroid_max[axis] - centroid_min[axis];
            if !extent.is_finite() || extent <= 1e-9 {
                continue;
            }
            let mut bins = [SahBin::EMPTY; BVH_SAH_BINS];
            let scale = BVH_SAH_BINS as f32 / extent;
            for &(_, b) in slice.iter() {
                let idx = (((b.center()[axis] - centroid_min[axis]) * scale) as isize)
                    .clamp(0, (BVH_SAH_BINS - 1) as isize) as usize;
                bins[idx].include(b);
            }
            let mut left_prefix = [SahBin::EMPTY; BVH_SAH_BINS - 1];
            let mut acc = SahBin::EMPTY;
            for i in 0..(BVH_SAH_BINS - 1) {
                acc = acc.merge(bins[i]);
                left_prefix[i] = acc;
            }
            let mut right_acc = SahBin::EMPTY;
            for i in (1..BVH_SAH_BINS).rev() {
                right_acc = right_acc.merge(bins[i]);
                let left = left_prefix[i - 1];
                if left.count == 0 || right_acc.count == 0 {
                    continue;
                }
                let la = left.bounds.map_or(0.0, Aabb::surface_area);
                let ra = right_acc.bounds.map_or(0.0, Aabb::surface_area);
                let cost =
                    1.0 + (la * left.count as f32 + ra * right_acc.count as f32) / parent_area;
                if cost < best_cost {
                    best_cost = cost;
                    best_axis = axis;
                    best_split_pos = centroid_min[axis] + (i as f32 / BVH_SAH_BINS as f32) * extent;
                    found_split = true;
                }
            }
        }

        let mid = if found_split {
            let mut i = 0usize;
            let mut j = slice.len();
            while i < j {
                if slice[i].1.center()[best_axis] < best_split_pos {
                    i += 1;
                } else {
                    j -= 1;
                    slice.swap(i, j);
                }
            }
            if i == 0 || i == slice.len() {
                Self::median_partition(slice, best_axis)
            } else {
                // Keep each partition canonically ordered for deterministic leaf visitation.
                slice[..i].sort_unstable_by_key(|a| a.0);
                slice[i..].sort_unstable_by_key(|a| a.0);
                i
            }
        } else {
            let ext = bounds.half_extents();
            let axis = if ext.x >= ext.y && ext.x >= ext.z {
                0
            } else if ext.y >= ext.z {
                1
            } else {
                2
            };
            Self::median_partition(slice, axis)
        };

        let left_idx = nodes.len();
        nodes.push(BvhNode {
            bounds,
            left_or_first: 0,
            leaf_count: 0,
        });
        nodes.push(BvhNode {
            bounds,
            left_or_first: 0,
            leaf_count: 0,
        });
        nodes[node_idx].left_or_first = left_idx as u32;
        nodes[node_idx].leaf_count = 0;

        Self::build_range(nodes, entries, left_idx, start, mid);
        Self::build_range(nodes, entries, left_idx + 1, start + mid, count - mid);
    }

    fn median_partition(slice: &mut [(K, Aabb)], axis: usize) -> usize {
        slice.sort_unstable_by(|(a, ab), (b, bb)| {
            ab.center()[axis]
                .total_cmp(&bb.center()[axis])
                .then(a.cmp(b))
        });
        slice.len() / 2
    }

    /// Returns the number of entries stored in the BVH.
    pub fn len(&self) -> usize {
        self.leaves.len()
    }

    /// Returns `true` if the BVH contains no entries.
    pub fn is_empty(&self) -> bool {
        self.leaves.is_empty()
    }

    /// Returns the root bounding box enclosing all entries, or `None` when empty.
    pub fn bounds(&self) -> Option<Aabb> {
        self.nodes.first().map(|n| n.bounds)
    }

    /// Visits every leaf whose node bounds and leaf bounds satisfy `filter`.
    pub fn visit(&self, filter: impl Fn(Aabb) -> bool, mut leaf: impl FnMut(K)) {
        self.visit_with_bounds(filter, |key, _| leaf(key));
    }

    /// Visits every matching leaf along with its stored `Aabb`, avoiding duplicate bounds lookups.
    pub fn visit_with_bounds(&self, filter: impl Fn(Aabb) -> bool, mut leaf: impl FnMut(K, Aabb)) {
        if self.nodes.is_empty() {
            return;
        }
        let mut stack = [0u32; 64];
        let mut overflow = Vec::new();
        let mut sp = 1usize;
        stack[0] = 0;
        while sp > 0 || !overflow.is_empty() {
            let idx = if let Some(v) = overflow.pop() {
                v as usize
            } else {
                sp -= 1;
                stack[sp] as usize
            };
            let node = self.nodes[idx];
            if !filter(node.bounds) {
                continue;
            }
            if node.leaf_count > 0 {
                let first = node.left_or_first as usize;
                let end = first + node.leaf_count as usize;
                for &(key, bounds) in &self.leaves[first..end] {
                    if filter(bounds) {
                        leaf(key, bounds);
                    }
                }
            } else {
                let left = node.left_or_first;
                let right = left + 1;
                if sp + 2 <= stack.len() {
                    stack[sp] = right;
                    stack[sp + 1] = left;
                    sp += 2;
                } else {
                    overflow.push(right);
                    overflow.push(left);
                }
            }
        }
    }

    /// Visits every leaf intersecting a set of inward-facing frustum planes (`normal.dot(p) + d >= 0`).
    pub fn frustum_query(&self, planes: &[glam::Vec4], leaf: impl FnMut(K, Aabb)) {
        self.visit_with_bounds(
            |b| {
                planes.iter().all(|p| {
                    let n = p.truncate();
                    n.dot(b.positive_vertex(n)) + p.w >= 0.0
                })
            },
            leaf,
        );
    }

    /// Front-to-back slab raycast returning the nearest leaf hit `(key, t)` confirmed by `hit_leaf`.
    /// Breaks exact distance ties deterministically by `K`.
    pub fn raycast_nearest(
        &self,
        origin: Vec3,
        dir: Vec3,
        max_t: f32,
        mut hit_leaf: impl FnMut(K, Aabb, f32) -> Option<f32>,
    ) -> Option<(K, f32)> {
        if self.nodes.is_empty() || !origin.is_finite() || !dir.is_finite() || !max_t.is_finite() {
            return None;
        }
        let mut best: Option<(K, f32)> = None;
        let mut best_t = max_t;
        let mut stack: Vec<(u32, f32)> = Vec::with_capacity(32);
        if let Some(root_t) = self.nodes[0].bounds.ray_intersect_t(origin, dir, best_t) {
            stack.push((0, root_t));
        }
        while let Some((idx, node_t)) = stack.pop() {
            if node_t > best_t {
                continue;
            }
            let node = self.nodes[idx as usize];
            if node.leaf_count > 0 {
                let first = node.left_or_first as usize;
                let end = first + node.leaf_count as usize;
                for &(key, bounds) in &self.leaves[first..end] {
                    if bounds.ray_intersect_t(origin, dir, best_t).is_some()
                        && let Some(t) = hit_leaf(key, bounds, best_t)
                        && t.is_finite()
                        && t >= 0.0
                        && t <= best_t
                    {
                        let better = match best {
                            None => true,
                            Some((bk, bt)) => t < bt || (t == bt && key < bk),
                        };
                        if better {
                            best = Some((key, t));
                            best_t = t;
                        }
                    }
                }
            } else {
                let left = node.left_or_first;
                let right = left + 1;
                let tl = self.nodes[left as usize]
                    .bounds
                    .ray_intersect_t(origin, dir, best_t);
                let tr = self.nodes[right as usize]
                    .bounds
                    .ray_intersect_t(origin, dir, best_t);
                match (tl, tr) {
                    (Some(a), Some(b)) if a <= b => {
                        stack.push((right, b));
                        stack.push((left, a));
                    }
                    (Some(a), Some(b)) => {
                        stack.push((left, a));
                        stack.push((right, b));
                    }
                    (Some(a), None) => stack.push((left, a)),
                    (None, Some(b)) => stack.push((right, b)),
                    (None, None) => {}
                }
            }
        }
        best
    }

    /// Recomputes leaf and branch bounds bottom-up without changing leaf membership.
    pub fn refit(&mut self, bounds_of: impl Fn(K) -> Aabb) {
        if self.nodes.is_empty() {
            return;
        }
        // Children are always allocated strictly after their parent in `build_range`,
        // so reverse linear order is a valid bottom-up post-order pass.
        for idx in (0..self.nodes.len()).rev() {
            let node = self.nodes[idx];
            if node.leaf_count > 0 {
                let first = node.left_or_first as usize;
                let end = first + node.leaf_count as usize;
                let mut acc = bounds_of(self.leaves[first].0);
                self.leaves[first].1 = acc;
                for leaf in &mut self.leaves[first + 1..end] {
                    let b = bounds_of(leaf.0);
                    leaf.1 = b;
                    acc = acc.union(b);
                }
                self.nodes[idx].bounds = acc;
            } else {
                let left = self.nodes[node.left_or_first as usize].bounds;
                let right = self.nodes[(node.left_or_first + 1) as usize].bounds;
                self.nodes[idx].bounds = left.union(right);
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameStep {
    pub ticks: u32,
    pub alpha: f32,
    pub paused: bool,
}

/// Offline client clock. The host advances authoritative ticks directly.
#[derive(Debug, Default)]
pub struct FixedClock {
    debt: u128,
}

impl FixedClock {
    pub fn advance(&mut self, delta: Duration) -> FrameStep {
        if delta >= Duration::from_millis(500) {
            self.debt = 0;
            return FrameStep {
                ticks: 0,
                alpha: 1.0,
                paused: true,
            };
        }
        self.debt += delta.as_nanos() * u128::from(TICK_HZ);
        let ticks = (self.debt / SECOND).min(4);
        self.debt -= ticks * SECOND;
        FrameStep {
            ticks: ticks as u32,
            alpha: (self.debt as f64 / SECOND as f64).min(1.0) as f32,
            paused: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Obscurant {
    center: Vec3,
    radius: f32,
    density: f32,
}

impl Obscurant {
    pub fn sphere(center: Vec3, radius: f32, density: f32) -> Option<Self> {
        (center.is_finite()
            && radius.is_finite()
            && radius > 0.0
            && density.is_finite()
            && density >= 0.0)
            .then_some(Self {
                center,
                radius,
                density,
            })
    }

    pub fn center(self) -> Vec3 {
        self.center
    }
    pub fn radius(self) -> f32 {
        self.radius
    }
    pub fn density(self) -> f32 {
        self.density
    }

    /// Computes optical depth through this sphere using `f64` chord geometry for
    /// stability at large world coordinates. Non-finite endpoints fail closed (`f32::INFINITY`).
    pub fn optical_depth(self, from: Vec3, to: Vec3) -> f32 {
        self.optical_depth_checked(from, to)
            .unwrap_or(f32::INFINITY)
    }

    /// Checked variant returning `None` when either endpoint is non-finite.
    pub fn optical_depth_checked(self, from: Vec3, to: Vec3) -> Option<f32> {
        if !from.is_finite() || !to.is_finite() {
            return None;
        }
        let fx = f64::from(from.x);
        let fy = f64::from(from.y);
        let fz = f64::from(from.z);
        let sx = f64::from(to.x) - fx;
        let sy = f64::from(to.y) - fy;
        let sz = f64::from(to.z) - fz;
        let len_sq = sx * sx + sy * sy + sz * sz;
        if len_sq <= 1e-18 {
            return Some(0.0);
        }
        let length = len_sq.sqrt();
        let dx = sx / length;
        let dy = sy / length;
        let dz = sz / length;
        let px = f64::from(self.center.x) - fx;
        let py = f64::from(self.center.y) - fy;
        let pz = f64::from(self.center.z) - fz;
        let axis = px * dx + py * dy + pz * dz;
        let rx = px - dx * axis;
        let ry = py - dy * axis;
        let rz = pz - dz * axis;
        let r = f64::from(self.radius);
        let discriminant = r * r - (rx * rx + ry * ry + rz * rz);
        if discriminant <= 0.0 {
            return Some(0.0);
        }
        let half = discriminant.sqrt();
        let chord = ((axis + half).min(length) - (axis - half).max(0.0)).max(0.0);
        Some((chord * f64::from(self.density)) as f32)
    }
}

pub fn transmission(volumes: &[Obscurant], from: Vec3, to: Vec3) -> f32 {
    if !from.is_finite() || !to.is_finite() {
        return 0.0;
    }
    (-volumes
        .iter()
        .map(|v| v.optical_depth(from, to))
        .sum::<f32>())
    .exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_clock_distributes_ticks_at_every_cadence() {
        for fps in [30, 60, 120] {
            let mut clock = FixedClock::default();
            let mut ticks = 0;
            for frame in 0..fps {
                let delta = SECOND * (frame + 1) / fps - SECOND * frame / fps;
                ticks += clock.advance(Duration::from_nanos(delta as u64)).ticks;
            }
            assert_eq!(ticks, 60);
        }
        let mut clock = FixedClock::default();
        assert_eq!(clock.advance(Duration::from_millis(200)).ticks, 4);
        assert_eq!(clock.advance(Duration::ZERO).ticks, 4);
        assert!(clock.advance(Duration::from_secs(1)).paused);
        assert_eq!(clock.advance(Duration::ZERO).ticks, 0);
    }

    #[test]
    fn overlapping_smoke_adds_optical_depth() {
        let a = Obscurant::sphere(Vec3::ZERO, 1.0, 0.2).unwrap();
        let b = Obscurant::sphere(Vec3::ZERO, 1.0, 0.3).unwrap();
        assert!(
            (transmission(&[a, b], -2.0 * Vec3::X, 2.0 * Vec3::X) - (-1.0f32).exp()).abs() < 1e-6
        );
        assert_eq!(transmission(&[a], Vec3::X, 2.0 * Vec3::X), 1.0);
    }
}

/// Physical surface material identifier shared by physics queries, decals, and audio footsteps.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SurfaceId(pub u16);

/// Acoustic room identifier.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RoomId(pub u32);

/// Acoustic portal connecting two rooms (doorway, window, corridor opening).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PortalId(pub u32);

/// Coarse spatial disclosure region identifier (used for nondirectional hints).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RegionId(pub u32);

/// Sound bank asset identifier.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SoundBankId(pub u32);

/// Stable subtitle / caption key for localization lookup.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SubtitleKey(pub u64);

/// Team identifier for ownership and disclosure policy checks.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TeamId(pub u16);

/// Player seat identifier for command ownership and per-seat disclosure checks.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SeatId(pub u16);

/// Monotonic revision for secret disclosure grants and revocations.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GrantRevision(pub u64);

/// Monotonic generation bumped whenever a client connection resets or reconnects.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ConnectionGen(pub u32);

/// Owning subsystem identifier for committed events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum SystemId {
    Input = 1,
    Physics = 2,
    Equipment = 3,
    Effects = 4,
    Modes = 5,
    Story = 6,
    Audio = 7,
    Scripting = 8,
    Ai = 9,
    Navigation = 10,
    Scenes = 11,
    Network = 12,
    Animation = 13,
}

impl SystemId {
    /// Decodes a `SystemId` from its stable wire tag.
    pub const fn from_wire(v: u8) -> Option<Self> {
        Some(match v {
            1 => Self::Input,
            2 => Self::Physics,
            3 => Self::Equipment,
            4 => Self::Effects,
            5 => Self::Modes,
            6 => Self::Story,
            7 => Self::Audio,
            8 => Self::Scripting,
            9 => Self::Ai,
            10 => Self::Navigation,
            11 => Self::Scenes,
            12 => Self::Network,
            13 => Self::Animation,
            _ => return None,
        })
    }
}

/// Compact 16-byte ASCII BCP-47-style locale tag (lowercase normalized, no silent truncation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocaleId {
    bytes: [u8; 16],
    len: u8,
}

impl Default for LocaleId {
    fn default() -> Self {
        Self::EN
    }
}

impl LocaleId {
    /// Default English locale tag (`"en"`).
    pub const EN: Self = Self {
        bytes: [b'e', b'n', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        len: 2,
    };

    /// Parses an ASCII BCP-47-style tag up to 16 bytes (alphanumeric subtags separated by single `-`).
    /// Returns `None` for empty, oversized, non-ASCII, or malformed tags so UTF-8 is never split.
    pub fn try_from_tag(tag: &str) -> Option<Self> {
        let raw = tag.as_bytes();
        if raw.is_empty() || raw.len() > 16 {
            return None;
        }
        let mut bytes = [0u8; 16];
        let mut prev_hyphen = true;
        for (i, &b) in raw.iter().enumerate() {
            if b == b'-' {
                if prev_hyphen || i + 1 == raw.len() {
                    return None;
                }
                bytes[i] = b'-';
                prev_hyphen = true;
            } else if b.is_ascii_alphanumeric() {
                bytes[i] = b.to_ascii_lowercase();
                prev_hyphen = false;
            } else {
                return None;
            }
        }
        Some(Self {
            bytes,
            len: raw.len() as u8,
        })
    }

    /// Returns the normalized lowercase ASCII tag.
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..usize::from(self.len)]).unwrap_or("en")
    }
}

impl std::fmt::Display for LocaleId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Discriminates player command-initiated actions from system-initiated actions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActionOrigin {
    Command { seat: SeatId, seq: u32 },
    System { seq: u32 },
}

/// Actor-scoped action instance identity preventing cross-actor and command/system collisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActionInstanceId {
    pub epoch: u64,
    pub actor: EntityId,
    pub actor_gen: u32,
    pub origin: ActionOrigin,
    pub ordinal: u32,
}

/// Committed event identity scoped to epoch, tick, producing subsystem, and deterministic order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventId {
    pub epoch: u64,
    pub tick: u64,
    pub system: SystemId,
    pub order: u32,
}

/// Deduplication key shared by audio voices and caption cues across prediction and reconciliation.
///
/// When `event` is `Some`, the cue is keyed by that committed [`EventId`] and never collides with
/// action-keyed cues (`event: None`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CueKey {
    pub action: ActionInstanceId,
    pub event: Option<EventId>,
    pub kind: u16,
    pub stage: u16,
    pub occurrence: u32,
    pub layer: u16,
    pub sub_index: u16,
}

impl CueKey {
    /// Builds a cue key for a specific actor action stage, occurrence, layer, and sub-element.
    pub const fn for_action(
        action: ActionInstanceId,
        kind: u16,
        stage: u16,
        occurrence: u32,
        layer: u16,
        sub_index: u16,
    ) -> Self {
        Self {
            action,
            event: None,
            kind,
            stage,
            occurrence,
            layer,
            sub_index,
        }
    }

    /// Builds a cue key anchored directly to a committed world event.
    pub const fn for_event(event: EventId, kind: u16, layer: u16) -> Self {
        Self {
            action: ActionInstanceId {
                epoch: event.epoch,
                actor: EntityId::new(event.epoch, 0),
                actor_gen: 0,
                origin: ActionOrigin::System { seq: event.order },
                ordinal: 0,
            },
            event: Some(event),
            kind,
            stage: 0,
            occurrence: 0,
            layer,
            sub_index: 0,
        }
    }

    /// Returns a copy with an updated `sub_index` (for multi-pellet or layered sub-cues).
    pub const fn with_sub_index(mut self, sub_index: u16) -> Self {
        self.sub_index = sub_index;
        self
    }
}

/// Deterministic little-endian FNV-1a 64-bit streaming digest for replay and command checkpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateDigest {
    state: u64,
}

impl Default for StateDigest {
    fn default() -> Self {
        Self::new()
    }
}

impl StateDigest {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0100_0000_01b3;

    pub const fn new() -> Self {
        Self {
            state: Self::OFFSET_BASIS,
        }
    }

    pub fn write_u8(&mut self, v: u8) {
        self.state ^= u64::from(v);
        self.state = self.state.wrapping_mul(Self::PRIME);
    }

    pub fn write_bool(&mut self, v: bool) {
        self.write_u8(u8::from(v));
    }

    pub fn write_u16(&mut self, v: u16) {
        self.write_bytes(&v.to_le_bytes());
    }

    pub fn write_i16(&mut self, v: i16) {
        self.write_bytes(&v.to_le_bytes());
    }

    pub fn write_u32(&mut self, v: u32) {
        self.write_bytes(&v.to_le_bytes());
    }

    pub fn write_i32(&mut self, v: i32) {
        self.write_bytes(&v.to_le_bytes());
    }

    pub fn write_u64(&mut self, v: u64) {
        self.write_bytes(&v.to_le_bytes());
    }

    pub fn write_i64(&mut self, v: i64) {
        self.write_bytes(&v.to_le_bytes());
    }

    pub fn write_u128(&mut self, v: u128) {
        self.write_bytes(&v.to_le_bytes());
    }

    /// Mixes raw IEEE-754 bit representation (little-endian). Sign of zero and NaN payloads are preserved.
    pub fn write_f32_bits(&mut self, v: f32) {
        self.write_u32(v.to_bits());
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u8(b);
        }
    }

    /// Mixes a little-endian `u64` byte length prefix followed by `bytes` to prevent concatenation ambiguity.
    pub fn write_bytes_len_prefixed(&mut self, bytes: &[u8]) {
        self.write_u64(bytes.len() as u64);
        self.write_bytes(bytes);
    }

    pub const fn finish(&self) -> u64 {
        self.state
    }
}

/// Fast deterministic 64-bit word-mixing digest with strong avalanche (SplitMix64/wy-style)
/// for large checkpoints and high-throughput owner digests.
/// Existing replay vectors use [`StateDigest`] (FNV-1a) unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkedDigest64 {
    state: u64,
    bytes: u64,
}

impl Default for ChunkedDigest64 {
    fn default() -> Self {
        Self::new()
    }
}

impl ChunkedDigest64 {
    const SEED: u64 = 0x243f_6a88_85a3_08d3;

    /// Creates a new digest seeded deterministically.
    pub const fn new() -> Self {
        Self {
            state: Self::SEED,
            bytes: 0,
        }
    }

    /// Mixes a single 64-bit word with SplitMix64 finalization avalanche.
    #[inline]
    fn mix_u64(&mut self, word: u64, byte_len: u64) {
        let mut z = self.state ^ word.wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        self.state = z ^ (z >> 31);
        self.bytes = self.bytes.wrapping_add(byte_len);
    }

    /// Writes a byte slice in 8-byte little-endian chunks with length finalization.
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        let (chunks, rem) = bytes.as_chunks::<8>();
        for chunk in chunks {
            let word = u64::from_le_bytes(*chunk);
            self.mix_u64(word, 8);
        }
        if !rem.is_empty() {
            let mut tail = [0u8; 8];
            tail[..rem.len()].copy_from_slice(rem);
            self.mix_u64(u64::from_le_bytes(tail), rem.len() as u64);
        }
    }

    /// Writes a `u64` in little-endian order.
    pub fn write_u64(&mut self, v: u64) {
        self.mix_u64(v, 8);
    }

    /// Writes an IEEE-754 `f64` bit pattern.
    pub fn write_f64_bits(&mut self, v: f64) {
        self.mix_u64(v.to_bits(), 8);
    }

    /// Writes an IEEE-754 `f32` bit pattern.
    pub fn write_f32_bits(&mut self, v: f32) {
        self.mix_u64(u64::from(v.to_bits()), 4);
    }

    /// Writes an [`EntityId`].
    pub fn write_entity_id(&mut self, id: EntityId) {
        self.mix_u64(id.epoch, 8);
        self.mix_u64(id.serial, 8);
    }

    /// Writes a [`Pose`] in canonical field order.
    pub fn write_pose(&mut self, pose: Pose) {
        let p = pose.position();
        let r = pose.rotation();
        self.write_f32_bits(p.x);
        self.write_f32_bits(p.y);
        self.write_f32_bits(p.z);
        self.write_f32_bits(r.x);
        self.write_f32_bits(r.y);
        self.write_f32_bits(r.z);
        self.write_f32_bits(r.w);
    }

    /// Writes an [`Aabb`] in canonical min/max order.
    pub fn write_aabb(&mut self, aabb: Aabb) {
        let min = aabb.min();
        let max = aabb.max();
        for c in [min.x, min.y, min.z, max.x, max.y, max.z] {
            self.write_f32_bits(c);
        }
    }

    /// Finalizes the digest including total byte count.
    pub const fn finish(&self) -> u64 {
        let mut z = self.state ^ self.bytes;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

/// Permitted spatial precision when disclosing an event to a specific listener.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DisclosureLevel {
    Hidden,
    CoarseRegion { region: RegionId },
    Exact { position: Vec3 },
    ListenerLocal,
}

/// Explicit audience restriction attached to an emitted event before oracle rules run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AudiencePolicy {
    Public,
    TeamOnly(TeamId),
    OwnerOnly(SeatId),
}

/// Authorization result returned by a [`DisclosureOracle`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DisclosureDecision {
    pub level: DisclosureLevel,
    pub grant_revision: GrantRevision,
}

/// Authoritative secrecy policy hook evaluated before audio or caption emission.
pub trait DisclosureOracle {
    #[allow(clippy::too_many_arguments)]
    fn authorize(
        &self,
        source_team: Option<TeamId>,
        source_owner: Option<SeatId>,
        audience: AudiencePolicy,
        world_pos: Vec3,
        coarse_region: Option<RegionId>,
        listener_seat: SeatId,
        listener_team: Option<TeamId>,
    ) -> DisclosureDecision;
}

/// Non-secret scene oracle that rejects non-finite positions and honors `AudiencePolicy`.
#[derive(Debug, Default, Clone, Copy)]
pub struct AllowAllDisclosure {
    pub revision: GrantRevision,
}

impl DisclosureOracle for AllowAllDisclosure {
    fn authorize(
        &self,
        _source_team: Option<TeamId>,
        _source_owner: Option<SeatId>,
        audience: AudiencePolicy,
        world_pos: Vec3,
        _coarse_region: Option<RegionId>,
        listener_seat: SeatId,
        listener_team: Option<TeamId>,
    ) -> DisclosureDecision {
        let allowed = world_pos.is_finite()
            && match audience {
                AudiencePolicy::Public => true,
                AudiencePolicy::TeamOnly(team) => listener_team == Some(team),
                AudiencePolicy::OwnerOnly(seat) => listener_seat == seat,
            };
        DisclosureDecision {
            level: if allowed {
                DisclosureLevel::Exact {
                    position: world_pos,
                }
            } else {
                DisclosureLevel::Hidden
            },
            grant_revision: self.revision,
        }
    }
}

/// Watchdog-style disclosure rule scoped exclusively to `owner_team`.
///
/// Strictly enforces `audience`, rejects non-finite positions, leaves events belonging to other
/// teams or neutral world sources governed solely by `audience`, and never leaks caller-supplied
/// `coarse_region` when `self.hint_region` is `None`.
#[derive(Debug, Clone, Copy)]
pub struct TeamDisclosureRule {
    pub owner_team: TeamId,
    pub exact_revealed_to_enemies: bool,
    pub hint_region: Option<RegionId>,
    pub revision: GrantRevision,
}

impl DisclosureOracle for TeamDisclosureRule {
    fn authorize(
        &self,
        source_team: Option<TeamId>,
        source_owner: Option<SeatId>,
        audience: AudiencePolicy,
        world_pos: Vec3,
        _coarse_region: Option<RegionId>,
        listener_seat: SeatId,
        listener_team: Option<TeamId>,
    ) -> DisclosureDecision {
        if !world_pos.is_finite() {
            return DisclosureDecision {
                level: DisclosureLevel::Hidden,
                grant_revision: self.revision,
            };
        }

        let audience_allowed = match audience {
            AudiencePolicy::Public => true,
            AudiencePolicy::TeamOnly(team) => listener_team == Some(team),
            AudiencePolicy::OwnerOnly(seat) => listener_seat == seat,
        };
        if !audience_allowed {
            return DisclosureDecision {
                level: DisclosureLevel::Hidden,
                grant_revision: self.revision,
            };
        }

        let is_owner_team_secret = source_team == Some(self.owner_team);
        let level = if !is_owner_team_secret
            || listener_team == Some(self.owner_team)
            || source_owner == Some(listener_seat)
            || matches!(audience, AudiencePolicy::OwnerOnly(_))
            || self.exact_revealed_to_enemies
        {
            DisclosureLevel::Exact {
                position: world_pos,
            }
        } else if let Some(region) = self.hint_region {
            DisclosureLevel::CoarseRegion { region }
        } else {
            DisclosureLevel::Hidden
        };

        DisclosureDecision {
            level,
            grant_revision: self.revision,
        }
    }
}

/// Optional directional cue allowed on captions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CaptionDirection {
    /// No direction permitted (dialogue, UI, listener-local, or hidden precision).
    None,
    /// Horizontal angle in radians relative to listener forward (`0.0` = ahead, `+PI/2` = right, `-PI/2` = left).
    /// Opposite sign to right-handed `+Y` yaw where positive yaw turns left.
    HorizontalAngleRad(f32),
    /// Nondirectional coarse region label only.
    RegionOnly(RegionId),
}

/// Caption category allowing players to toggle dialogue vs SFX independently.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CaptionCategory {
    Dialogue,
    #[default]
    Sfx,
    Hazard,
    Ui,
}

/// Authorized subtitle / caption cue emitted even when audio output is muted.
///
/// Active over the half-open tick interval `[start_tick, expires_at_tick)`.
#[derive(Debug, Clone, PartialEq)]
pub struct CaptionCue {
    pub event_id: EventId,
    pub cue_key: CueKey,
    pub subtitle_key: SubtitleKey,
    pub text: Option<String>,
    pub speaker: Option<EntityId>,
    pub category: CaptionCategory,
    pub is_prediction: bool,
    pub locale: LocaleId,
    pub priority: u8,
    pub direction: CaptionDirection,
    /// Exclusive expiration tick (`active` iff `tick < expires_at_tick`).
    pub expires_at_tick: u64,
    pub source_gen: u32,
    pub grant_revision: GrantRevision,
}

impl CaptionCue {
    /// Redacts speaker identity and directional precision to match the authorized disclosure level.
    /// Returns `None` when `level` is [`DisclosureLevel::Hidden`].
    pub fn redacted_for(mut self, level: DisclosureLevel) -> Option<Self> {
        match level {
            DisclosureLevel::Hidden => None,
            DisclosureLevel::CoarseRegion { region } => {
                self.speaker = None;
                self.direction = CaptionDirection::RegionOnly(region);
                Some(self)
            }
            DisclosureLevel::ListenerLocal => {
                self.direction = CaptionDirection::None;
                Some(self)
            }
            DisclosureLevel::Exact { .. } => {
                if let CaptionDirection::HorizontalAngleRad(angle) = self.direction
                    && !angle.is_finite()
                {
                    self.direction = CaptionDirection::None;
                }
                Some(self)
            }
        }
    }

    /// Returns `true` while `tick` lies before the exclusive `expires_at_tick` boundary.
    pub const fn is_active_at(&self, tick: u64) -> bool {
        tick < self.expires_at_tick
    }
}

/// Canonical logical actions shared across keyboard, mouse, controller, touch, and bots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u16)]
pub enum ActionId {
    Move = 0,
    Look = 1,
    Jump = 2,
    Crouch = 3,
    Sprint = 4,
    Fire = 5,
    Aim = 6,
    Reload = 7,
    Interact = 8,
    Melee = 9,
    Throw = 10,
    AbilityPrimary = 11,
    AbilitySecondary = 12,
    WeaponNext = 13,
    WeaponPrev = 14,
    FireModeToggle = 15,
    /// Built-in weapon slots 1..=4 (additional slots map to `Custom`).
    WeaponSlot1 = 16,
    WeaponSlot2 = 17,
    WeaponSlot3 = 18,
    WeaponSlot4 = 19,
    Scoreboard = 20,
    Pause = 21,
    MenuConfirm = 22,
    MenuCancel = 23,
    DialogueSelect = 24,
    Ping = 25,
    PushToTalk = 26,
    MenuUp = 27,
    MenuDown = 28,
    MenuLeft = 29,
    MenuRight = 30,
    /// Project-defined digital action (`0..=32` fit in `held_mask: u64` and wire bytes `31..=63`).
    Custom(u8),
}

impl ActionId {
    /// Returns the bit index inside `held_mask: u64`, or `None` for continuous or `Custom(33..=255)`.
    pub const fn bit_index(self) -> Option<u32> {
        let raw = match self {
            Self::Move | Self::Look => return None,
            Self::Jump => 2,
            Self::Crouch => 3,
            Self::Sprint => 4,
            Self::Fire => 5,
            Self::Aim => 6,
            Self::Reload => 7,
            Self::Interact => 8,
            Self::Melee => 9,
            Self::Throw => 10,
            Self::AbilityPrimary => 11,
            Self::AbilitySecondary => 12,
            Self::WeaponNext => 13,
            Self::WeaponPrev => 14,
            Self::FireModeToggle => 15,
            Self::WeaponSlot1 => 16,
            Self::WeaponSlot2 => 17,
            Self::WeaponSlot3 => 18,
            Self::WeaponSlot4 => 19,
            Self::Scoreboard => 20,
            Self::Pause => 21,
            Self::MenuConfirm => 22,
            Self::MenuCancel => 23,
            Self::DialogueSelect => 24,
            Self::Ping => 25,
            Self::PushToTalk => 26,
            Self::MenuUp => 27,
            Self::MenuDown => 28,
            Self::MenuLeft => 29,
            Self::MenuRight => 30,
            Self::Custom(idx) => {
                if idx <= 32 {
                    31 + idx as u32
                } else {
                    return None;
                }
            }
        };
        Some(raw)
    }

    /// Lossless compact wire encoding (`0..=63`). Returns `None` for unencodable `Custom(33..=255)`.
    pub const fn try_to_wire(&self) -> Option<u8> {
        Some(match *self {
            Self::Move => 0,
            Self::Look => 1,
            Self::Jump => 2,
            Self::Crouch => 3,
            Self::Sprint => 4,
            Self::Fire => 5,
            Self::Aim => 6,
            Self::Reload => 7,
            Self::Interact => 8,
            Self::Melee => 9,
            Self::Throw => 10,
            Self::AbilityPrimary => 11,
            Self::AbilitySecondary => 12,
            Self::WeaponNext => 13,
            Self::WeaponPrev => 14,
            Self::FireModeToggle => 15,
            Self::WeaponSlot1 => 16,
            Self::WeaponSlot2 => 17,
            Self::WeaponSlot3 => 18,
            Self::WeaponSlot4 => 19,
            Self::Scoreboard => 20,
            Self::Pause => 21,
            Self::MenuConfirm => 22,
            Self::MenuCancel => 23,
            Self::DialogueSelect => 24,
            Self::Ping => 25,
            Self::PushToTalk => 26,
            Self::MenuUp => 27,
            Self::MenuDown => 28,
            Self::MenuLeft => 29,
            Self::MenuRight => 30,
            Self::Custom(idx) if idx <= 32 => 31 + idx,
            Self::Custom(_) => return None,
        })
    }

    /// Decodes an `ActionId` from wire byte `0..=63`.
    pub const fn from_wire(v: u8) -> Option<Self> {
        Some(match v {
            0 => Self::Move,
            1 => Self::Look,
            2 => Self::Jump,
            3 => Self::Crouch,
            4 => Self::Sprint,
            5 => Self::Fire,
            6 => Self::Aim,
            7 => Self::Reload,
            8 => Self::Interact,
            9 => Self::Melee,
            10 => Self::Throw,
            11 => Self::AbilityPrimary,
            12 => Self::AbilitySecondary,
            13 => Self::WeaponNext,
            14 => Self::WeaponPrev,
            15 => Self::FireModeToggle,
            16 => Self::WeaponSlot1,
            17 => Self::WeaponSlot2,
            18 => Self::WeaponSlot3,
            19 => Self::WeaponSlot4,
            20 => Self::Scoreboard,
            21 => Self::Pause,
            22 => Self::MenuConfirm,
            23 => Self::MenuCancel,
            24 => Self::DialogueSelect,
            25 => Self::Ping,
            26 => Self::PushToTalk,
            27 => Self::MenuUp,
            28 => Self::MenuDown,
            29 => Self::MenuLeft,
            30 => Self::MenuRight,
            31..=63 => Self::Custom(v - 31),
            _ => return None,
        })
    }
}

/// Recorded input device category for fairness and telemetry policies.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum InputCategory {
    #[default]
    KeyboardMouse = 0,
    Gamepad = 1,
    Touch = 2,
    TouchGyro = 3,
    Bot = 4,
    NeutralFallback = 5,
}

impl InputCategory {
    pub const fn from_wire(v: u8) -> Option<Self> {
        Some(match v {
            0 => Self::KeyboardMouse,
            1 => Self::Gamepad,
            2 => Self::Touch,
            3 => Self::TouchGyro,
            4 => Self::Bot,
            5 => Self::NeutralFallback,
            _ => return None,
        })
    }
}

/// Discrete action edge kind distinguishing deliberate releases from synthetic cancellations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ActionEdgeKind {
    Pressed = 0,
    Released = 1,
    Canceled = 2,
}

impl ActionEdgeKind {
    pub const fn from_wire(v: u8) -> Option<Self> {
        Some(match v {
            0 => Self::Pressed,
            1 => Self::Released,
            2 => Self::Canceled,
            _ => return None,
        })
    }
}

/// Ordered edge event captured within one fixed-tick window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ActionEdge {
    pub action: ActionId,
    pub kind: ActionEdgeKind,
    pub subtick_offset_ns: u32,
    pub order: u16,
}

/// Bounded aim-assistance correction recorded inside a command under an explicit policy.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AimAssistAdjustment {
    pub yaw_q: i32,
    pub pitch_q: i16,
}

/// Shared quantization constants for client prediction, replay, and server validation.
pub mod quant {
    pub const MOVE_SCALE: f64 = 32_767.0;
    pub const MIN_MOVE_Q: i16 = -32_767;
    pub const MAX_MOVE_Q: i16 = 32_767;
    /// Look angles quantized at 10,000 steps per radian (~0.00573 deg/step).
    pub const ANGLE_STEPS_PER_RAD: f64 = 10_000.0;
    /// Maximum allowed look delta per tick (~31.4 rad = 1800 deg/tick sanity bound).
    pub const MAX_LOOK_DELTA_Q: i32 = 314_159;
    /// Wrapped yaw bounds in `[-pi, pi)` quantized steps.
    pub const MIN_AIM_YAW_Q: i32 = -31_416;
    pub const MAX_AIM_YAW_Q: i32 = 31_415;
    /// Clamped pitch bounds in `[-pi/2, pi/2]` quantized steps.
    pub const MIN_AIM_PITCH_Q: i16 = -15_708;
    pub const MAX_AIM_PITCH_Q: i16 = 15_708;
    /// Maximum recorded aim-assist delta per tick.
    pub const MAX_AIM_ASSIST_YAW_Q: i32 = 5_000;
    pub const MAX_AIM_ASSIST_PITCH_Q: i16 = 5_000;
    pub const MAX_EDGES_PER_TICK: usize = 16;
    /// Upper bound on subtick offset in nanoseconds for one `TICK_HZ` tick window (rounded up).
    pub const MAX_SUBTICK_OFFSET_NS: u32 = 1_000_000_000u64.div_ceil(crate::TICK_HZ as u64) as u32;
}

/// Validation failure returned by [`TickCommand::validate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandValidationError {
    MoveOutOfRange,
    LookDeltaOutOfRange,
    AimAngleOutOfRange,
    AimAssistOutOfRange,
    TooManyEdges,
    InvalidEdgeAction,
    SubtickOutOfRange,
}

/// Deterministic fixed-tick player command shared across input, physics, replay, and networking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TickCommand {
    pub session_epoch: u64,
    pub connection_gen: ConnectionGen,
    pub focus_gen: u32,
    pub seat: SeatId,
    pub sequence: u32,
    pub intended_tick: u64,
    pub rendered_view_tick: Option<u64>,
    pub category: InputCategory,
    pub move_x_q: i16,
    pub move_y_q: i16,
    pub look_yaw_delta_q: i32,
    pub look_pitch_delta_q: i32,
    pub aim_yaw_q: i32,
    pub aim_pitch_q: i16,
    pub edges: Vec<ActionEdge>,
    pub edges_truncated: bool,
    pub held_mask: u64,
    pub aim_assist: AimAssistAdjustment,
    pub is_substituted: bool,
}

impl Default for TickCommand {
    fn default() -> Self {
        Self::neutral(0, ConnectionGen(0), 0, SeatId(0), 0, 0)
    }
}

impl TickCommand {
    /// Constructs a zeroed neutral command for the supplied session identity and tick.
    pub fn neutral(
        session_epoch: u64,
        connection_gen: ConnectionGen,
        focus_gen: u32,
        seat: SeatId,
        sequence: u32,
        intended_tick: u64,
    ) -> Self {
        Self {
            session_epoch,
            connection_gen,
            focus_gen,
            seat,
            sequence,
            intended_tick,
            rendered_view_tick: None,
            category: InputCategory::NeutralFallback,
            move_x_q: 0,
            move_y_q: 0,
            look_yaw_delta_q: 0,
            look_pitch_delta_q: 0,
            aim_yaw_q: 0,
            aim_pitch_q: 0,
            edges: Vec::new(),
            edges_truncated: false,
            held_mask: 0,
            aim_assist: AimAssistAdjustment::default(),
            is_substituted: false,
        }
    }

    /// Validates all quantized ranges, edge count, wire encodability, and subtick offsets without `.abs()`.
    pub fn validate(&self) -> Result<(), CommandValidationError> {
        if !(quant::MIN_MOVE_Q..=quant::MAX_MOVE_Q).contains(&self.move_x_q)
            || !(quant::MIN_MOVE_Q..=quant::MAX_MOVE_Q).contains(&self.move_y_q)
        {
            return Err(CommandValidationError::MoveOutOfRange);
        }
        if !(-quant::MAX_LOOK_DELTA_Q..=quant::MAX_LOOK_DELTA_Q).contains(&self.look_yaw_delta_q)
            || !(-quant::MAX_LOOK_DELTA_Q..=quant::MAX_LOOK_DELTA_Q)
                .contains(&self.look_pitch_delta_q)
        {
            return Err(CommandValidationError::LookDeltaOutOfRange);
        }
        if !(quant::MIN_AIM_YAW_Q..=quant::MAX_AIM_YAW_Q).contains(&self.aim_yaw_q)
            || !(quant::MIN_AIM_PITCH_Q..=quant::MAX_AIM_PITCH_Q).contains(&self.aim_pitch_q)
        {
            return Err(CommandValidationError::AimAngleOutOfRange);
        }
        if !(-quant::MAX_AIM_ASSIST_YAW_Q..=quant::MAX_AIM_ASSIST_YAW_Q)
            .contains(&self.aim_assist.yaw_q)
            || !(-quant::MAX_AIM_ASSIST_PITCH_Q..=quant::MAX_AIM_ASSIST_PITCH_Q)
                .contains(&self.aim_assist.pitch_q)
        {
            return Err(CommandValidationError::AimAssistOutOfRange);
        }
        if self.edges.len() > quant::MAX_EDGES_PER_TICK {
            return Err(CommandValidationError::TooManyEdges);
        }
        for edge in &self.edges {
            if edge.action.try_to_wire().is_none() {
                return Err(CommandValidationError::InvalidEdgeAction);
            }
            if edge.subtick_offset_ns > quant::MAX_SUBTICK_OFFSET_NS {
                return Err(CommandValidationError::SubtickOutOfRange);
            }
        }
        Ok(())
    }

    /// Decodes movement into a unit-disk-clamped `Vec2` (`+X` right, `+Y` forward along `-Z`).
    pub fn move_vec(&self) -> Vec2 {
        let x = self.move_x_q.max(quant::MIN_MOVE_Q) as f32 / quant::MOVE_SCALE as f32;
        let y = self.move_y_q.max(quant::MIN_MOVE_Q) as f32 / quant::MOVE_SCALE as f32;
        let v = Vec2::new(x, y);
        let len_sq = v.length_squared();
        if len_sq > 1.0 { v / len_sq.sqrt() } else { v }
    }

    /// Decodes quantized look delta `(yaw_rad, pitch_rad)`.
    pub fn look_delta_rad(&self) -> (f32, f32) {
        (
            (f64::from(self.look_yaw_delta_q) / quant::ANGLE_STEPS_PER_RAD) as f32,
            (f64::from(self.look_pitch_delta_q) / quant::ANGLE_STEPS_PER_RAD) as f32,
        )
    }

    /// Decodes quantized absolute aim angles `(yaw_rad, pitch_rad)`.
    pub fn aim_angles_rad(&self) -> (f32, f32) {
        (
            (f64::from(self.aim_yaw_q) / quant::ANGLE_STEPS_PER_RAD) as f32,
            (f64::from(self.aim_pitch_q) / quant::ANGLE_STEPS_PER_RAD) as f32,
        )
    }

    pub const fn is_held(&self, action: ActionId) -> bool {
        match action.bit_index() {
            Some(bit) => (self.held_mask & (1u64 << bit)) != 0,
            None => false,
        }
    }

    pub fn press_count(&self, action: ActionId) -> usize {
        self.edges
            .iter()
            .filter(|e| e.action == action && e.kind == ActionEdgeKind::Pressed)
            .count()
    }

    pub fn was_pressed(&self, action: ActionId) -> bool {
        self.press_count(action) > 0
    }

    pub fn was_released(&self, action: ActionId) -> bool {
        self.edges
            .iter()
            .any(|e| e.action == action && e.kind == ActionEdgeKind::Released)
    }

    pub fn was_canceled(&self, action: ActionId) -> bool {
        self.edges
            .iter()
            .any(|e| e.action == action && e.kind == ActionEdgeKind::Canceled)
    }

    /// Mixes all command fields losslessly into `d` without wire-aliasing or count truncation.
    pub fn hash_into(&self, d: &mut StateDigest) {
        d.write_u64(self.session_epoch);
        d.write_u32(self.connection_gen.0);
        d.write_u32(self.focus_gen);
        d.write_u16(self.seat.0);
        d.write_u32(self.sequence);
        d.write_u64(self.intended_tick);
        match self.rendered_view_tick {
            Some(tick) => {
                d.write_bool(true);
                d.write_u64(tick);
            }
            None => d.write_bool(false),
        }
        d.write_u8(self.category as u8);
        d.write_i16(self.move_x_q);
        d.write_i16(self.move_y_q);
        d.write_i32(self.look_yaw_delta_q);
        d.write_i32(self.look_pitch_delta_q);
        d.write_i32(self.aim_yaw_q);
        d.write_i16(self.aim_pitch_q);
        d.write_u64(self.held_mask);
        d.write_i32(self.aim_assist.yaw_q);
        d.write_i16(self.aim_assist.pitch_q);
        d.write_bool(self.edges_truncated);
        d.write_bool(self.is_substituted);
        d.write_u64(self.edges.len() as u64);
        for edge in &self.edges {
            match edge.action.try_to_wire() {
                Some(wire) => {
                    d.write_u8(1);
                    d.write_u8(wire);
                }
                None => {
                    d.write_u8(0);
                    let raw = match edge.action {
                        ActionId::Custom(idx) => idx,
                        _ => unreachable!("all non-custom ActionId variants have wire encodings"),
                    };
                    d.write_u8(raw);
                }
            }
            d.write_u8(edge.kind as u8);
            d.write_u32(edge.subtick_offset_ns);
            d.write_u16(edge.order);
        }
    }
}

/// Touch widget kind shared between input hit-testing and HUD rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TouchControlKind {
    VirtualStick,
    LookDragRegion,
    Button(ActionId),
}

/// Rectangle in logical safe-area units (top-left origin, `+X` right, `+Y` down).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TouchControlRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl TouchControlRect {
    /// Overflow-safe half-open `[x, x + width) × [y, y + height)` containment test.
    pub fn contains(&self, px: f32, py: f32) -> bool {
        if !self.x.is_finite()
            || !self.y.is_finite()
            || !self.width.is_finite()
            || !self.height.is_finite()
            || self.width <= 0.0
            || self.height <= 0.0
            || !px.is_finite()
            || !py.is_finite()
        {
            return false;
        }
        let dx = f64::from(px) - f64::from(self.x);
        let dy = f64::from(py) - f64::from(self.y);
        dx >= 0.0 && dy >= 0.0 && dx < f64::from(self.width) && dy < f64::from(self.height)
    }

    /// Center point in logical safe-area units (computed in `f64` to avoid `x + width` overflow).
    pub fn center(&self) -> (f32, f32) {
        (
            (f64::from(self.x) + f64::from(self.width) * 0.5) as f32,
            (f64::from(self.y) + f64::from(self.height) * 0.5) as f32,
        )
    }
}

/// Snapshot of one touch widget for HUD rendering.
///
/// `rect` is expressed in logical safe-area units (`+X` right, `+Y` down from safe-area top-left).
/// `stick_offset` is normalized in `[-1.0, 1.0]` with `+X = right` and `+Y = up/forward`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TouchControlLayoutSnapshot {
    pub widget_id: u16,
    pub kind: TouchControlKind,
    pub rect: TouchControlRect,
    pub is_active: bool,
    pub stick_offset: (f32, f32),
}

/// Listener position, orientation, and current acoustic room shared between Camera and Audio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioListenerState {
    pub position: Vec3,
    pub rotation: Quat,
    pub room: RoomId,
}

impl AudioListenerState {
    /// Builds a listener state from a right-handed world [`Pose`] (`-Z` forward, `+Y` up, `+X` right).
    pub fn from_pose(pose: Pose, room: RoomId) -> Self {
        Self {
            position: pose.position(),
            rotation: pose.rotation(),
            room,
        }
    }

    /// Transforms a world-space offset `(source - listener)` into **audio listener space**:
    /// `(+right, +up, +ahead)`. This intentionally negates the world/camera local `-Z` forward axis
    /// so `z > 0` means in front of the listener; do not treat the returned vector as right-handed
    /// world space.
    pub fn world_to_listener_audio(&self, world_offset: Vec3) -> Vec3 {
        let len_sq = self.rotation.length_squared();
        let rot = if len_sq.is_finite() && len_sq >= 1e-12 {
            self.rotation.normalize()
        } else {
            Quat::IDENTITY
        };
        let local = rot.conjugate() * world_offset;
        Vec3::new(local.x, local.y, -local.z)
    }
}

/// Live acoustic transmission state of a doorway or room opening.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PortalAcousticState {
    pub portal: PortalId,
    pub room_a: RoomId,
    pub room_b: RoomId,
    pub position: Vec3,
    /// `0.0` = fully closed, `1.0` = fully open. Non-finite/NaN values fail-safe to `0.0` (closed).
    pub open_fraction: f32,
    /// Transmission loss in dB when fully closed (clamped `>= 0.0`; non-finite becomes `40.0` dB).
    pub closed_loss_db: f32,
    /// Transmission loss in dB when fully open (clamped `>= 0.0`; non-finite becomes `40.0` dB).
    pub open_loss_db: f32,
    pub portal_revision: u64,
}

impl PortalAcousticState {
    /// Conservative blocked attenuation in dB used when portal loss inputs are non-finite.
    pub const FALLBACK_BLOCKED_LOSS_DB: f32 = 40.0;

    /// Computes nonnegative finite transmission loss in dB with fail-safe handling for NaN/Inf inputs.
    pub fn current_loss_db(&self) -> f32 {
        let f = if self.open_fraction.is_finite() {
            self.open_fraction.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let closed = if self.closed_loss_db.is_finite() {
            self.closed_loss_db.max(0.0)
        } else {
            Self::FALLBACK_BLOCKED_LOSS_DB
        };
        let open = if self.open_loss_db.is_finite() {
            self.open_loss_db.max(0.0)
        } else {
            Self::FALLBACK_BLOCKED_LOSS_DB
        };
        let loss = closed + (open - closed) * f;
        if loss.is_finite() {
            loss.max(0.0)
        } else {
            Self::FALLBACK_BLOCKED_LOSS_DB
        }
    }
}

/// Direct-path occlusion result returned by an [`AcousticOccluder`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OcclusionResult {
    pub loss_db: f32,
    pub budget_exhausted: bool,
}

impl OcclusionResult {
    pub const CLEAR: Self = Self {
        loss_db: 0.0,
        budget_exhausted: false,
    };

    pub const BUDGET_EXHAUSTED: Self = Self {
        loss_db: PortalAcousticState::FALLBACK_BLOCKED_LOSS_DB,
        budget_exhausted: true,
    };
}

/// Bounded ray-query hook implemented by physics for direct-path acoustic occlusion.
pub trait AcousticOccluder {
    fn trace_occlusion_loss_db(&self, from: Vec3, to: Vec3) -> OcclusionResult;
}

/// Zero-occlusion stub for dry testing or portal-only propagation.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoOcclusion;

impl AcousticOccluder for NoOcclusion {
    fn trace_occlusion_loss_db(&self, _from: Vec3, _to: Vec3) -> OcclusionResult {
        OcclusionResult::CLEAR
    }
}

/// Cross-platform audio telemetry snapshot (fixed-width `u64` byte counters for native/WASM parity).
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct AudioStatusSnapshot {
    pub active_voices: u32,
    pub virtualized_voices: u32,
    pub dropped_voices: u64,
    pub underruns: u64,
    pub decoded_bank_bytes: u64,
    pub stream_buffer_bytes: u64,
    pub peak_linear: f32,
    pub output_latency_ms: f32,
    pub awaiting_user_gesture: bool,
    pub sample_rate: u32,
    pub playback_gen: u32,
}

/// Shared numeric tolerances across geometry, physics, rendering, and audio handoffs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NumericTolerances {
    pub position_eps: f32,
    pub unit_length_eps: f32,
    pub contact_margin: f32,
    pub tie_meters: f32,
    pub angle_eps_rad: f32,
}

impl Default for NumericTolerances {
    fn default() -> Self {
        Self {
            position_eps: 1e-5,
            unit_length_eps: 1e-6,
            contact_margin: 1e-3,
            tie_meters: 1e-5,
            angle_eps_rad: 1e-5,
        }
    }
}

/// Engine, project schema, and wire protocol version identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EngineVersions {
    pub engine_major: u16,
    pub engine_minor: u16,
    pub engine_patch: u16,
    pub project_schema: u32,
    pub protocol: u32,
}

impl Default for EngineVersions {
    fn default() -> Self {
        Self {
            engine_major: 0,
            engine_minor: 1,
            engine_patch: 0,
            project_schema: 1,
            protocol: 1,
        }
    }
}

/// Host lifecycle events routed to input, audio, and rendering recovery paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlatformLifecycleEvent {
    Suspend,
    Resume,
    FocusLost,
    FocusGained,
    Resize { width: u32, height: u32 },
    DeviceLost,
    AudioOutputLost,
    AudioOutputRestored,
    UserGestureUnlocked,
}

/// Stable authored object identity preserved across save, rename, and import (`logic/00.2`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AuthoredObjectKey {
    /// Owning project identifier.
    pub project: u64,
    /// Owning scene identifier within the project.
    pub scene: u64,
    /// Nested prefab instance path (empty for top-level scene objects).
    pub instance_path: Vec<u64>,
    /// Local object identifier within the scene or prefab template.
    pub local_object_id: u64,
}

/// Live object slot handle scoped to world generation, slot, and slot generation (`logic/00.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LiveHandle {
    /// Monotonic world generation (bumped on restore/reload).
    pub world_gen: u64,
    /// Slot index in the generational pool.
    pub slot: u32,
    /// Generation of that slot (bumped on reuse).
    pub slot_gen: u32,
}

impl LiveHandle {
    /// Returns true if `self` matches the expected `(world_gen, slot, slot_gen)` triple.
    pub const fn matches(self, world_gen: u64, slot: u32, slot_gen: u32) -> bool {
        self.world_gen == world_gen && self.slot == slot && self.slot_gen == slot_gen
    }
}

/// Stable reward/grant key that survives across world epochs (`logic/00.2`, `13.2`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GrantKey {
    /// Campaign/slot identifier.
    pub slot_id: u64,
    /// Mission, interaction, or rule identifier.
    pub source_id: u64,
    /// Reward identifier.
    pub reward_id: u64,
    /// Beneficiary seat or party identifier (`0` for shared party).
    pub beneficiary: u64,
    /// Optional iteration for explicitly repeatable grants (`None` for one-time).
    pub repeatable_iteration: Option<u32>,
}

/// Committed fact produced once per cause (`logic/00.2`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommittedFact {
    /// Stable event identity `(epoch, tick, system, order)`.
    pub event_id: EventId,
    /// Cause action instance, if initiated by an action.
    pub cause: Option<ActionInstanceId>,
    /// Seats allowed to observe this fact (empty means unrestricted within `audience`).
    pub allowed_participants: Vec<SeatId>,
    /// Domain-specific scalar/tag payload value.
    pub value: i64,
    /// Disclosure policy controlling audience visibility.
    pub audience: AudiencePolicy,
    /// Disclosure revision active when emitted.
    pub disclosure_revision: GrantRevision,
    /// Optional durable grant key for cross-epoch rewards.
    pub grant_key: Option<GrantKey>,
}

/// Total order key for simultaneous simulation work (`logic/00.2`).
///
/// Hash-table iteration, worker completion, and draw order have no authority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkOrderKey {
    /// Lower numeric priority runs first.
    pub priority: u16,
    /// Stable simulation actor identifier.
    pub actor_id: u64,
    /// Initiating action ordinal.
    pub action_ordinal: u64,
    /// Target identifier (`0` when untargeted).
    pub target_id: u64,
    /// Sub-index (e.g., burst shot or pellet index).
    pub sub_index: u32,
}

/// Canonical six ordered phases of one 60 Hz world tick (`logic/00.3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum WorldTickPhase {
    /// Phase 1: intent, connections, timers, validation, dedup, bot intent.
    Intent = 1,
    /// Phase 2: supports, blockers, voluntary motion, bodies, spatial indices, hit proxies.
    Motion = 2,
    /// Phase 3: cancellations, surviving milestones, new requests, projectiles, proposals.
    Actions = 3,
    /// Phase 4: protection, damage, interrupts, permitted healing, terminal states.
    Effects = 4,
    /// Phase 5: objectives, scores, terminal predicates before timeout, choices, barrier.
    Rules = 5,
    /// Phase 6: history snapshot, replay record, checkpoint request, filtered publication.
    Publish = 6,
}

impl WorldTickPhase {
    /// Ordered sequence of all six tick phases.
    pub const ALL: [Self; 6] = [
        Self::Intent,
        Self::Motion,
        Self::Actions,
        Self::Effects,
        Self::Rules,
        Self::Publish,
    ];
}

/// Reference launch profile kinds checked by subtraction (`logic/00.1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LaunchProfileKind {
    /// Local world, actions, collision, presentation, selected equipment (no login/net/campaign/roles).
    SmallOfflineRoom,
    /// Local world, interactions, mission graph, durable local slot (no FPS package or net).
    OfflineStory,
    /// Headless or seat-connected session, game rules, selected FPS capabilities, disclosure policy.
    CompetitiveMatch,
    /// Session, campaign authority, shared slot (competitive scoring disabled).
    SharedStory,
}

/// Derives an isolated deterministic 64-bit random stream seed for `(run_seed, system, owner, occurrence)`.
///
/// Uses splitmix64 mixing so cosmetic streams never share state with gameplay streams (`logic/00.4`).
pub fn derive_stream_seed(run_seed: u64, system: SystemId, owner: u64, occurrence: u64) -> u64 {
    fn mix(mut x: u64) -> u64 {
        x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^ (x >> 31)
    }
    let s1 = mix(run_seed ^ ((system as u64).wrapping_mul(0x517c_c1b7_2722_0a95)));
    let s2 = mix(s1 ^ owner);
    mix(s2 ^ occurrence)
}

/// Compares two sorted owner-digest maps and returns the first differing `SystemId`, if any (`logic/00.4`).
pub fn first_digest_mismatch(
    expected: &std::collections::BTreeMap<SystemId, u64>,
    actual: &std::collections::BTreeMap<SystemId, u64>,
) -> Option<(SystemId, Option<u64>, Option<u64>)> {
    let mut keys = std::collections::BTreeSet::new();
    keys.extend(expected.keys().copied());
    keys.extend(actual.keys().copied());
    for key in keys {
        let e = expected.get(&key).copied();
        let a = actual.get(&key).copied();
        if e != a {
            return Some((key, e, a));
        }
    }
    None
}

#[cfg(test)]
mod contract_tests {
    use super::*;

    #[test]
    fn cue_keys_distinguish_actors_origins_and_events() {
        let a1 = ActionInstanceId {
            epoch: 1,
            actor: EntityId::new(1, 10),
            actor_gen: 1,
            origin: ActionOrigin::System { seq: 0 },
            ordinal: 1,
        };
        let a2 = ActionInstanceId {
            actor: EntityId::new(1, 11),
            ..a1
        };
        let a3 = ActionInstanceId {
            origin: ActionOrigin::Command {
                seat: SeatId(0),
                seq: 0,
            },
            ..a1
        };
        let ev = EventId {
            epoch: 1,
            tick: 12,
            system: SystemId::Physics,
            order: 0,
        };
        let k1 = CueKey::for_action(a1, 1, 0, 0, 0, 0);
        let k2 = CueKey::for_action(a2, 1, 0, 0, 0, 0);
        let k3 = CueKey::for_action(a3, 1, 0, 0, 0, 0);
        let ke = CueKey::for_event(ev, 1, 0);
        assert_ne!(k1, k2);
        assert_ne!(k1, k3);
        assert_ne!(k1, ke);
        assert_ne!(ke, ke.with_sub_index(1));
        assert_eq!(SystemId::from_wire(13), Some(SystemId::Animation));
        assert_eq!(SystemId::from_wire(0), None);
    }

    #[test]
    fn locale_id_validates_without_truncating_or_splitting_utf8() {
        let zh = LocaleId::try_from_tag("zh-Hant-TW").unwrap();
        assert_eq!(zh.as_str(), "zh-hant-tw");
        assert_eq!(zh.to_string(), "zh-hant-tw");
        assert!(LocaleId::try_from_tag("1234567890123456").is_some());
        assert!(LocaleId::try_from_tag("12345678901234567").is_none());
        assert!(LocaleId::try_from_tag("日本語").is_none());
        assert!(LocaleId::try_from_tag("").is_none());
        assert!(LocaleId::try_from_tag("-en").is_none());
        assert!(LocaleId::try_from_tag("en-").is_none());
        assert!(LocaleId::try_from_tag("en--US").is_none());
    }

    #[test]
    fn state_digest_matches_fnv1a_and_separates_prefixed_bytes() {
        let mut empty = StateDigest::new();
        assert_eq!(empty.finish(), 0xcbf2_9ce4_8422_2325);
        empty.write_bytes(b"a");
        assert_eq!(empty.finish(), 0xaf63_dc4c_8601_ec8c);

        let mut d1 = StateDigest::new();
        d1.write_bytes_len_prefixed(b"ab");
        d1.write_bytes_len_prefixed(b"c");
        let mut d2 = StateDigest::new();
        d2.write_bytes_len_prefixed(b"a");
        d2.write_bytes_len_prefixed(b"bc");
        assert_ne!(d1.finish(), d2.finish());

        let mut df = StateDigest::new();
        df.write_f32_bits(0.0);
        let mut df_neg = StateDigest::new();
        df_neg.write_f32_bits(-0.0);
        assert_ne!(df.finish(), df_neg.finish());
    }

    #[test]
    fn team_disclosure_rule_enforces_audience_source_team_and_hint_timer() {
        let owner_team = TeamId(1);
        let enemy_team = TeamId(2);
        let owner_seat = SeatId(10);
        let teammate = SeatId(11);
        let enemy = SeatId(20);
        let pos = Vec3::new(1.0, 2.0, 3.0);

        let hidden_rule = TeamDisclosureRule {
            owner_team,
            exact_revealed_to_enemies: false,
            hint_region: None,
            revision: GrantRevision(1),
        };
        let hint_rule = TeamDisclosureRule {
            hint_region: Some(RegionId(7)),
            revision: GrantRevision(2),
            ..hidden_rule
        };
        let revealed_rule = TeamDisclosureRule {
            exact_revealed_to_enemies: true,
            revision: GrantRevision(3),
            ..hidden_rule
        };

        // Never leak caller coarse_region before hint_region is set.
        assert_eq!(
            hidden_rule
                .authorize(
                    Some(owner_team),
                    Some(owner_seat),
                    AudiencePolicy::Public,
                    pos,
                    Some(RegionId(99)),
                    enemy,
                    Some(enemy_team),
                )
                .level,
            DisclosureLevel::Hidden
        );
        // Hint timer uses rule.hint_region, never caller coarse_region.
        assert_eq!(
            hint_rule
                .authorize(
                    Some(owner_team),
                    Some(owner_seat),
                    AudiencePolicy::Public,
                    pos,
                    Some(RegionId(99)),
                    enemy,
                    Some(enemy_team),
                )
                .level,
            DisclosureLevel::CoarseRegion {
                region: RegionId(7)
            }
        );
        // OwnerOnly never leaks to teammate or enemy even when revealed.
        assert_eq!(
            revealed_rule
                .authorize(
                    Some(owner_team),
                    Some(owner_seat),
                    AudiencePolicy::OwnerOnly(owner_seat),
                    pos,
                    Some(RegionId(99)),
                    teammate,
                    Some(owner_team),
                )
                .level,
            DisclosureLevel::Hidden
        );
        assert_eq!(
            revealed_rule
                .authorize(
                    Some(owner_team),
                    Some(owner_seat),
                    AudiencePolicy::OwnerOnly(owner_seat),
                    pos,
                    Some(RegionId(99)),
                    enemy,
                    Some(enemy_team),
                )
                .level,
            DisclosureLevel::Hidden
        );
        // TeamOnly(enemy_team) never leaks to owner_team.
        assert_eq!(
            revealed_rule
                .authorize(
                    Some(enemy_team),
                    Some(enemy),
                    AudiencePolicy::TeamOnly(enemy_team),
                    pos,
                    Some(RegionId(99)),
                    owner_seat,
                    Some(owner_team),
                )
                .level,
            DisclosureLevel::Hidden
        );
        // Ordinary public enemy event remains exact to everyone and is never overwritten by hint_region.
        assert_eq!(
            hint_rule
                .authorize(
                    Some(enemy_team),
                    Some(enemy),
                    AudiencePolicy::Public,
                    pos,
                    Some(RegionId(99)),
                    owner_seat,
                    Some(owner_team),
                )
                .level,
            DisclosureLevel::Exact { position: pos }
        );
        // Source owner always sees own exact event on public channel.
        assert_eq!(
            hidden_rule
                .authorize(
                    Some(owner_team),
                    Some(owner_seat),
                    AudiencePolicy::Public,
                    pos,
                    Some(RegionId(99)),
                    owner_seat,
                    None,
                )
                .level,
            DisclosureLevel::Exact { position: pos }
        );
        // Non-finite positions are always hidden.
        let nan_pos = Vec3::new(f32::NAN, 0.0, 0.0);
        assert_eq!(
            AllowAllDisclosure::default()
                .authorize(
                    None,
                    None,
                    AudiencePolicy::Public,
                    nan_pos,
                    None,
                    owner_seat,
                    Some(owner_team),
                )
                .level,
            DisclosureLevel::Hidden
        );
        assert_eq!(
            revealed_rule
                .authorize(
                    Some(owner_team),
                    Some(owner_seat),
                    AudiencePolicy::Public,
                    nan_pos,
                    None,
                    owner_seat,
                    Some(owner_team),
                )
                .level,
            DisclosureLevel::Hidden
        );
    }

    #[test]
    fn caption_redaction_strips_speaker_and_angle() {
        let ev = EventId {
            epoch: 1,
            tick: 5,
            system: SystemId::Audio,
            order: 1,
        };
        let cue = CaptionCue {
            event_id: ev,
            cue_key: CueKey::for_event(ev, 2, 0),
            subtitle_key: SubtitleKey(42),
            text: Some("step".to_string()),
            speaker: Some(EntityId::new(1, 9)),
            category: CaptionCategory::Sfx,
            is_prediction: false,
            locale: LocaleId::EN,
            priority: 3,
            direction: CaptionDirection::HorizontalAngleRad(0.5),
            expires_at_tick: 10,
            source_gen: 1,
            grant_revision: GrantRevision(2),
        };
        assert!(cue.is_active_at(9));
        assert!(!cue.is_active_at(10));
        assert!(cue.clone().redacted_for(DisclosureLevel::Hidden).is_none());
        let coarse = cue
            .clone()
            .redacted_for(DisclosureLevel::CoarseRegion {
                region: RegionId(4),
            })
            .unwrap();
        assert_eq!(coarse.speaker, None);
        assert_eq!(coarse.direction, CaptionDirection::RegionOnly(RegionId(4)));
        let local = cue
            .clone()
            .redacted_for(DisclosureLevel::ListenerLocal)
            .unwrap();
        assert_eq!(local.direction, CaptionDirection::None);
        let mut nan_dir = cue;
        nan_dir.direction = CaptionDirection::HorizontalAngleRad(f32::NAN);
        assert_eq!(
            nan_dir
                .redacted_for(DisclosureLevel::Exact {
                    position: Vec3::ZERO
                })
                .unwrap()
                .direction,
            CaptionDirection::None
        );
    }

    #[test]
    fn action_id_wire_is_bijective_and_rejects_unencodable_custom() {
        for v in 0..=63u8 {
            let action = ActionId::from_wire(v).unwrap();
            assert_eq!(action.try_to_wire(), Some(v));
        }
        assert_eq!(ActionId::from_wire(64), None);
        assert_eq!(ActionId::Custom(32).try_to_wire(), Some(63));
        assert_eq!(ActionId::Custom(32).bit_index(), Some(63));
        assert_eq!(ActionId::Custom(33).try_to_wire(), None);
        assert_eq!(ActionId::Custom(33).bit_index(), None);
        assert_eq!(ActionId::Custom(255).try_to_wire(), None);
    }

    #[test]
    fn tick_command_validate_handles_min_ints_and_hashes_all_fields() {
        let mut cmd = TickCommand::neutral(1, ConnectionGen(2), 3, SeatId(4), 5, 6);
        assert!(cmd.validate().is_ok());

        cmd.move_x_q = i16::MIN;
        assert_eq!(cmd.validate(), Err(CommandValidationError::MoveOutOfRange));
        cmd.move_x_q = 0;

        cmd.look_yaw_delta_q = i32::MIN;
        assert_eq!(
            cmd.validate(),
            Err(CommandValidationError::LookDeltaOutOfRange)
        );
        cmd.look_yaw_delta_q = 0;

        cmd.edges.push(ActionEdge {
            action: ActionId::Custom(33),
            kind: ActionEdgeKind::Pressed,
            subtick_offset_ns: 0,
            order: 0,
        });
        assert_eq!(
            cmd.validate(),
            Err(CommandValidationError::InvalidEdgeAction)
        );

        let mut d1 = StateDigest::new();
        cmd.hash_into(&mut d1);
        let mut cmd2 = cmd.clone();
        cmd2.edges[0].action = ActionId::Custom(34);
        let mut d2 = StateDigest::new();
        cmd2.hash_into(&mut d2);
        assert_ne!(d1.finish(), d2.finish());

        cmd2.edges[0].action = ActionId::Fire;
        cmd2.focus_gen = 99;
        let mut d3 = StateDigest::new();
        cmd2.hash_into(&mut d3);
        cmd2.rendered_view_tick = Some(4);
        let mut d4 = StateDigest::new();
        cmd2.hash_into(&mut d4);
        assert_ne!(d3.finish(), d4.finish());
    }

    #[test]
    fn touch_rect_is_half_open_and_overflow_safe() {
        let rect = TouchControlRect {
            x: 10.0,
            y: 20.0,
            width: 30.0,
            height: 40.0,
        };
        assert!(rect.contains(10.0, 20.0));
        assert!(!rect.contains(40.0, 20.0));
        assert!(!rect.contains(10.0, 60.0));
        assert_eq!(rect.center(), (25.0, 40.0));

        let extreme = TouchControlRect {
            x: f32::MAX,
            y: f32::MAX,
            width: f32::MAX,
            height: f32::MAX,
        };
        assert!(extreme.contains(f32::MAX, f32::MAX));
        assert!(!extreme.contains(f32::NAN, f32::MAX));
    }

    #[test]
    fn audio_listener_and_portal_loss_handle_axes_and_non_finite_values() {
        let listener = AudioListenerState::from_pose(Pose::IDENTITY, RoomId(1));
        assert_eq!(
            listener.world_to_listener_audio(Vec3::new(2.0, 3.0, -5.0)),
            Vec3::new(2.0, 3.0, 5.0)
        );
        let turned = AudioListenerState::from_pose(
            Pose::new(
                Vec3::ZERO,
                Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
            )
            .unwrap(),
            RoomId(1),
        );
        let ahead = turned.world_to_listener_audio(Vec3::new(-5.0, 0.0, 0.0));
        assert!((ahead - Vec3::new(0.0, 0.0, 5.0)).length() < 1e-5);

        let nan_open_inf_closed = PortalAcousticState {
            portal: PortalId(1),
            room_a: RoomId(1),
            room_b: RoomId(2),
            position: Vec3::ZERO,
            open_fraction: f32::NAN,
            closed_loss_db: f32::INFINITY,
            open_loss_db: 0.0,
            portal_revision: 1,
        };
        assert_eq!(
            nan_open_inf_closed.current_loss_db(),
            PortalAcousticState::FALLBACK_BLOCKED_LOSS_DB
        );

        let nan_closed = PortalAcousticState {
            open_fraction: 0.0,
            closed_loss_db: f32::NAN,
            ..nan_open_inf_closed
        };
        assert_eq!(
            nan_closed.current_loss_db(),
            PortalAcousticState::FALLBACK_BLOCKED_LOSS_DB
        );

        let neg_open = PortalAcousticState {
            open_fraction: 0.5,
            closed_loss_db: 20.0,
            open_loss_db: -10.0,
            ..nan_open_inf_closed
        };
        assert_eq!(neg_open.current_loss_db(), 10.0);

        assert_eq!(
            NoOcclusion.trace_occlusion_loss_db(Vec3::ZERO, Vec3::X),
            OcclusionResult::CLEAR
        );
    }

    #[test]
    fn sah_bvh_raycast_frustum_visit_with_bounds_and_refit() {
        let mut entries = Vec::new();
        for i in 0..32u32 {
            let x = (i % 8) as f32 * 3.0;
            let z = (i / 8) as f32 * 3.0;
            let b = Aabb::new(Vec3::new(x, 0.0, z), Vec3::new(x + 1.0, 2.0, z + 1.0)).unwrap();
            entries.push((i, b));
        }
        let mut bvh = Bvh::build(entries.clone());
        assert_eq!(bvh.len(), 32);
        assert!(!bvh.is_empty());
        assert!(bvh.bounds().is_some());

        // Ray along +X at y=1, z=0.5 should hit id=0 first at t=0.
        let hit = bvh.raycast_nearest(Vec3::new(-2.0, 1.0, 0.5), Vec3::X, 100.0, |_k, b, max_t| {
            b.ray_intersect_t(Vec3::new(-2.0, 1.0, 0.5), Vec3::X, max_t)
        });
        assert_eq!(hit, Some((0, 2.0)));

        // Visit with bounds returns exact AABBs.
        let mut count = 0usize;
        bvh.visit_with_bounds(
            |b| b.intersects(Aabb::new(Vec3::ZERO, Vec3::splat(4.0)).unwrap()),
            |k, b| {
                assert_eq!(b, entries[k as usize].1);
                count += 1;
            },
        );
        assert!(count >= 4);

        // Frustum with single plane x >= 10 keeps only items with max.x >= 10.
        let mut visible = Vec::new();
        bvh.frustum_query(&[glam::Vec4::new(1.0, 0.0, 0.0, -10.0)], |k, _| {
            visible.push(k);
        });
        assert!(
            visible
                .iter()
                .all(|&k| entries[k as usize].1.max().x >= 10.0)
        );
        assert!(!visible.is_empty());

        // Refit moves all boxes by +100 X.
        bvh.refit(|k| {
            entries[k as usize]
                .1
                .translated(Vec3::new(100.0, 0.0, 0.0))
                .unwrap()
        });
        assert!(bvh.bounds().unwrap().min().x >= 100.0);
    }

    #[test]
    fn pose_inverse_mul_and_obscurant_fail_closed_f64() {
        let p = Pose::new(
            Vec3::new(3.0, -2.0, 7.5),
            Quat::from_rotation_y(0.7) * Quat::from_rotation_x(-0.2),
        )
        .unwrap();
        let inv = p.inverse();
        let round = p.mul(inv);
        assert!(round.position().length() < 1e-4);
        assert!(round.rotation().dot(Quat::IDENTITY).abs() > 0.9999);

        let smoke = Obscurant::sphere(Vec3::new(10_000.0, 0.0, 0.0), 1.0, 0.5).unwrap();
        assert_eq!(
            smoke.optical_depth_checked(Vec3::new(f32::NAN, 0.0, 0.0), Vec3::ZERO),
            None
        );
        assert_eq!(
            smoke.optical_depth(Vec3::new(f32::NAN, 0.0, 0.0), Vec3::ZERO),
            f32::INFINITY
        );
        assert_eq!(
            transmission(&[smoke], Vec3::new(f32::INFINITY, 0.0, 0.0), Vec3::ZERO),
            0.0
        );
        let od = smoke.optical_depth(Vec3::new(9_995.0, 0.0, 0.0), Vec3::new(10_005.0, 0.0, 0.0));
        assert!((od - 1.0).abs() < 1e-4);

        let mut d1 = ChunkedDigest64::new();
        d1.write_pose(p);
        d1.write_entity_id(EntityId::new(1, 42));
        d1.write_f64_bits(1.5);
        let mut d2 = ChunkedDigest64::new();
        d2.write_pose(p);
        d2.write_entity_id(EntityId::new(1, 43));
        d2.write_f64_bits(1.5);
        assert_ne!(d1.finish(), d2.finish());
    }
}
