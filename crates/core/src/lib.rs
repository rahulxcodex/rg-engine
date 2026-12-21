//! Shared spatial conventions and fixed-step scheduling for RG Engine.
use glam::{Quat, Vec3};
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
    pub fn union(self, other: Self) -> Self {
        Self {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }

    pub fn intersects(self, other: Self) -> bool {
        self.min.cmple(other.max).all() && other.min.cmple(self.max).all()
    }

    pub fn translated(self, delta: Vec3) -> Option<Self> {
        Self::new(self.min + delta, self.max + delta)
    }

    pub fn positive_vertex(self, normal: Vec3) -> Vec3 {
        Vec3::select(normal.cmpge(Vec3::ZERO), self.max, self.min)
    }
}

#[derive(Debug, Clone)]
enum Node<K> {
    Leaf(K, Aabb),
    Branch(Aabb, Box<Node<K>>, Box<Node<K>>),
}

impl<K: Copy + Ord> Node<K> {
    fn build(entries: &mut [(K, Aabb)]) -> Self {
        if let [(id, bounds)] = entries {
            return Self::Leaf(*id, *bounds);
        }
        let bounds = entries
            .iter()
            .map(|entry| entry.1)
            .reduce(Aabb::union)
            .unwrap();
        let size = bounds.half_extents();
        let axis = if size.x >= size.y && size.x >= size.z {
            0
        } else if size.y >= size.z {
            1
        } else {
            2
        };
        entries.sort_unstable_by(|(a, ab), (b, bb)| {
            ab.center()[axis]
                .total_cmp(&bb.center()[axis])
                .then(a.cmp(b))
        });
        let (left, right) = entries.split_at_mut(entries.len() / 2);
        Self::Branch(
            bounds,
            Box::new(Self::build(left)),
            Box::new(Self::build(right)),
        )
    }

    fn visit(&self, filter: &impl Fn(Aabb) -> bool, leaf: &mut impl FnMut(K)) {
        match self {
            Self::Leaf(id, bounds) if filter(*bounds) => leaf(*id),
            Self::Branch(bounds, left, right) if filter(*bounds) => {
                left.visit(filter, leaf);
                right.visit(filter, leaf);
            }
            _ => {}
        }
    }

    fn refit(&mut self, bounds_of: &impl Fn(K) -> Aabb) -> Aabb {
        match self {
            Self::Leaf(id, bounds) => {
                *bounds = bounds_of(*id);
                *bounds
            }
            Self::Branch(bounds, left, right) => {
                *bounds = left.refit(bounds_of).union(right.refit(bounds_of));
                *bounds
            }
        }
    }
}

/// A deterministic median-split BVH. Refit changes bounds while preserving leaf membership.
#[derive(Debug, Clone)]
pub struct Bvh<K>(Option<Node<K>>);

impl<K: Copy + Ord> Default for Bvh<K> {
    fn default() -> Self {
        Self(None)
    }
}

impl<K: Copy + Ord> Bvh<K> {
    pub fn build(mut entries: Vec<(K, Aabb)>) -> Self {
        Self((!entries.is_empty()).then(|| Node::build(&mut entries)))
    }

    pub fn visit(&self, filter: impl Fn(Aabb) -> bool, mut leaf: impl FnMut(K)) {
        if let Some(node) = &self.0 {
            node.visit(&filter, &mut leaf);
        }
    }

    pub fn refit(&mut self, bounds_of: impl Fn(K) -> Aabb) {
        if let Some(node) = &mut self.0 {
            node.refit(&bounds_of);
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

    pub fn optical_depth(self, from: Vec3, to: Vec3) -> f32 {
        let segment = to - from;
        let length = segment.length();
        if length <= f32::EPSILON || !length.is_finite() {
            return 0.0;
        }
        let direction = segment / length;
        let delta = self.center - from;
        let axis = delta.dot(direction);
        let discriminant = self.radius * self.radius - (delta - direction * axis).length_squared();
        if discriminant <= 0.0 {
            return 0.0;
        }
        let half = discriminant.sqrt();
        ((axis + half).min(length) - (axis - half).max(0.0)).max(0.0) * self.density
    }
}

pub fn transmission(volumes: &[Obscurant], from: Vec3, to: Vec3) -> f32 {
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
