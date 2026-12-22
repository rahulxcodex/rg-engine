//! Bounded, presentation-only cloth. It reads collision and cannot register blockers.
use crate::{CONTACT_MARGIN, ColliderShape, PhysicsError, QueryFilter, QueryScene};
use glam::Vec3;
use rg_core::{Pose, TICK_SECONDS};

#[derive(Debug, Clone, Copy)]
pub struct ClothLink {
    pub a: usize,
    pub b: usize,
    pub length: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct ClothSettings {
    pub gravity: Vec3,
    pub damping: f32,
    pub point_radius: f32,
    pub solver_iterations: u8,
}

pub struct CosmeticCloth {
    locations: Vec<Vec3>,
    previous: Vec<Vec3>,
    pins: Vec<usize>,
    links: Vec<ClothLink>,
    point: ColliderShape,
    settings: ClothSettings,
}

impl CosmeticCloth {
    pub fn new(
        positions: Vec<Vec3>,
        mut pins: Vec<usize>,
        links: Vec<ClothLink>,
        settings: ClothSettings,
    ) -> Result<Self, PhysicsError> {
        if positions.is_empty()
            || positions.iter().any(|point| !point.is_finite())
            || !settings.gravity.is_finite()
            || !(0.0..=1.0).contains(&settings.damping)
            || !(1..=16).contains(&settings.solver_iterations)
            || pins.iter().any(|&pin| pin >= positions.len())
            || links.iter().any(|link| {
                link.a == link.b
                    || link.a >= positions.len()
                    || link.b >= positions.len()
                    || !link.length.is_finite()
                    || link.length <= 0.0
            })
        {
            return Err(PhysicsError::InvalidInput);
        }
        pins.sort_unstable();
        if pins.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(PhysicsError::InvalidInput);
        }
        Ok(Self {
            previous: positions.clone(),
            locations: positions,
            pins,
            links,
            settings,
            point: ColliderShape::ball(settings.point_radius)?,
        })
    }

    pub fn locations(&self) -> &[Vec3] {
        &self.locations
    }

    pub fn reset(&mut self, positions: &[Vec3]) -> Result<(), PhysicsError> {
        if positions.len() != self.locations.len()
            || positions.iter().any(|point| !point.is_finite())
        {
            return Err(PhysicsError::InvalidInput);
        }
        self.locations.copy_from_slice(positions);
        self.previous.copy_from_slice(positions);
        Ok(())
    }

    /// Supply pin targets in ascending point-index order. Run in a disposable presentation world.
    pub fn tick(
        &mut self,
        anchors: &[Vec3],
        scene: &QueryScene,
        filter: QueryFilter,
    ) -> Result<(), PhysicsError> {
        self.tick_with_pressure_fallback(anchors, scene, filter, false)
    }

    /// Advances cloth simulation, or snaps to a skinned rest/anchor fallback when `skinned_fallback`
    /// is enabled under device pressure (`docs/logic/02.3`).
    pub fn tick_with_pressure_fallback(
        &mut self,
        anchors: &[Vec3],
        scene: &QueryScene,
        filter: QueryFilter,
        skinned_fallback: bool,
    ) -> Result<(), PhysicsError> {
        if anchors.len() != self.pins.len() || anchors.iter().any(|point| !point.is_finite()) {
            return Err(PhysicsError::InvalidInput);
        }
        if skinned_fallback {
            for (&pin, &target) in self.pins.iter().zip(anchors) {
                self.locations[pin] = target;
                self.previous[pin] = target;
            }
            for index in 0..self.locations.len() {
                if self.pins.binary_search(&index).is_err() {
                    self.previous[index] = self.locations[index];
                }
            }
            return Ok(());
        }
        let is_pin = |index| self.pins.binary_search(&index).is_ok();
        let mut next = self.locations.clone();
        for (index, position) in next.iter_mut().enumerate() {
            if !is_pin(index) {
                *position += (*position - self.previous[index]) * self.settings.damping
                    + self.settings.gravity * (TICK_SECONDS * TICK_SECONDS);
            }
        }
        for (&pin, &target) in self.pins.iter().zip(anchors) {
            next[pin] = target;
        }
        for _ in 0..self.settings.solver_iterations {
            for &ClothLink { a, b, length } in &self.links {
                let wa = f32::from(!is_pin(a));
                let wb = f32::from(!is_pin(b));
                let delta = next[b] - next[a];
                let distance = delta.length();
                if wa + wb == 0.0 || distance <= f32::EPSILON {
                    continue;
                }
                let correction = delta * ((distance - length) / (distance * (wa + wb)));
                next[a] += correction * wa;
                next[b] -= correction * wb;
            }
        }
        for (index, position) in next.iter_mut().enumerate() {
            if is_pin(index) {
                continue;
            }
            let from = self.locations[index];
            let delta = *position - from;
            let start = Pose::at(from).ok_or(PhysicsError::InvalidInput)?;
            if let Some(hit) = scene
                .sweep_group(&self.point, start, delta, filter, false)?
                .first()
            {
                *position =
                    from + delta.normalize_or_zero() * (hit.distance - CONTACT_MARGIN).max(0.0);
            }
            let at = Pose::at(*position).ok_or(PhysicsError::InvalidInput)?;
            if let Some(hit) = scene.penetrations(&self.point, at, filter)?.first() {
                *position += hit.normal * (hit.depth + CONTACT_MARGIN);
            }
        }
        self.previous.copy_from_slice(&self.locations);
        self.locations = next;
        Ok(())
    }
}
