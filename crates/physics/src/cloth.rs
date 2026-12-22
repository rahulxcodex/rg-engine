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

/// Analytic capsule collider for fast cloth-vs-character/limb collision without full BVH sweeps.
#[derive(Debug, Clone, Copy)]
pub struct ClothCapsule {
    /// Start endpoint in world space.
    pub a: Vec3,
    /// End endpoint in world space.
    pub b: Vec3,
    /// Capsule radius in meters.
    pub radius: f32,
}

impl ClothCapsule {
    /// Pushes a particle outside the capsule along the shortest separating axis.
    pub fn resolve(&self, position: &mut Vec3, point_radius: f32) {
        let ab = self.b - self.a;
        let len_sq = ab.length_squared();
        let t = if len_sq <= 1e-10 {
            0.0
        } else {
            ((*position - self.a).dot(ab) / len_sq).clamp(0.0, 1.0)
        };
        let closest = self.a + ab * t;
        let diff = *position - closest;
        let dist_sq = diff.length_squared();
        let min_dist = self.radius + point_radius;
        if dist_sq < min_dist * min_dist {
            let dir = if dist_sq > 1e-10 {
                diff / dist_sq.sqrt()
            } else {
                Vec3::Y
            };
            *position = closest + dir * (min_dist + CONTACT_MARGIN);
        }
    }
}

pub struct CosmeticCloth {
    locations: Vec<Vec3>,
    previous: Vec<Vec3>,
    pins: Vec<usize>,
    pin_mask: Vec<bool>,
    inv_mass: Vec<f32>,
    links: Vec<ClothLink>,
    lambdas: Vec<f32>,
    compliance: f32,
    wind: Vec3,
    max_step_distance: f32,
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
        let mut pin_mask = vec![false; positions.len()];
        let mut inv_mass = vec![1.0_f32; positions.len()];
        for &p in &pins {
            pin_mask[p] = true;
            inv_mass[p] = 0.0;
        }
        let lambdas = vec![0.0_f32; links.len()];
        Ok(Self {
            previous: positions.clone(),
            locations: positions,
            pins,
            pin_mask,
            inv_mass,
            links,
            lambdas,
            compliance: 0.0,
            wind: Vec3::ZERO,
            max_step_distance: 2.0,
            settings,
            point: ColliderShape::ball(settings.point_radius)?,
        })
    }

    /// Configures XPBD distance compliance (`0.0` = inextensible, higher = softer stretch).
    pub fn set_compliance(&mut self, compliance: f32) {
        if compliance.is_finite() && compliance >= 0.0 {
            self.compliance = compliance;
        }
    }

    /// Sets uniform wind acceleration in m/s².
    pub fn set_wind(&mut self, wind: Vec3) {
        if wind.is_finite() {
            self.wind = wind;
        }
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
        self.lambdas.fill(0.0);
        Ok(())
    }

    /// Supply pin targets in ascending point-index order. Run in a disposable presentation world.
    pub fn tick(
        &mut self,
        anchors: &[Vec3],
        scene: &QueryScene,
        filter: QueryFilter,
    ) -> Result<(), PhysicsError> {
        self.tick_with_capsules_and_fallback(anchors, scene, filter, &[], false)
    }

    /// XPBD tick accepting optional analytic body capsules alongside world scene collision.
    pub fn tick_with_capsules(
        &mut self,
        anchors: &[Vec3],
        scene: &QueryScene,
        filter: QueryFilter,
        capsules: &[ClothCapsule],
    ) -> Result<(), PhysicsError> {
        self.tick_with_capsules_and_fallback(anchors, scene, filter, capsules, false)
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
        self.tick_with_capsules_and_fallback(anchors, scene, filter, &[], skinned_fallback)
    }

    /// Advances XPBD cloth with optional analytic body capsules and device-pressure skinned fallback.
    pub fn tick_with_capsules_and_fallback(
        &mut self,
        anchors: &[Vec3],
        scene: &QueryScene,
        filter: QueryFilter,
        capsules: &[ClothCapsule],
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
                if !self.pin_mask[index] {
                    self.previous[index] = self.locations[index];
                }
            }
            return Ok(());
        }
        let dt_sq = TICK_SECONDS * TICK_SECONDS;
        let alpha_tilde = self.compliance / dt_sq;
        let mut next = self.locations.clone();
        let accel = self.settings.gravity + self.wind;

        for (index, position) in next.iter_mut().enumerate() {
            if !self.pin_mask[index] {
                let vel =
                    (*position - self.previous[index]).clamp_length_max(self.max_step_distance);
                *position += vel * self.settings.damping + accel * dt_sq;
            }
        }
        for (&pin, &target) in self.pins.iter().zip(anchors) {
            next[pin] = target;
        }
        self.lambdas.fill(0.0);

        for _ in 0..self.settings.solver_iterations {
            for (link_idx, &ClothLink { a, b, length }) in self.links.iter().enumerate() {
                let wa = self.inv_mass[a];
                let wb = self.inv_mass[b];
                let w_sum = wa + wb;
                if w_sum == 0.0 {
                    continue;
                }
                let delta = next[b] - next[a];
                let distance = delta.length();
                if distance <= f32::EPSILON {
                    continue;
                }
                let c = distance - length;
                let d_lambda = -(c + alpha_tilde * self.lambdas[link_idx]) / (w_sum + alpha_tilde);
                self.lambdas[link_idx] += d_lambda;
                let grad = delta / distance;
                next[a] -= grad * (wa * d_lambda);
                next[b] += grad * (wb * d_lambda);
            }
            for (index, position) in next.iter_mut().enumerate() {
                if self.pin_mask[index] {
                    continue;
                }
                for cap in capsules {
                    cap.resolve(position, self.settings.point_radius);
                }
            }
        }

        // Single swept world-scene collision resolve after XPBD iterations (avoids O(iter * N) sweeps),
        // followed by one projection pass to keep pinned edges taut.
        for (index, position) in next.iter_mut().enumerate() {
            if self.pin_mask[index] {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Layers;

    #[test]
    fn xpbd_cloth_obeys_capsule_and_wind_without_pin_drift() {
        let pos = vec![Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, 1.5, 0.0)];
        let links = vec![ClothLink {
            a: 0,
            b: 1,
            length: 0.5,
        }];
        let mut cloth = CosmeticCloth::new(
            pos,
            vec![0],
            links,
            ClothSettings {
                gravity: Vec3::new(0.0, -9.81, 0.0),
                damping: 0.98,
                point_radius: 0.05,
                solver_iterations: 4,
            },
        )
        .unwrap();
        cloth.set_wind(Vec3::new(4.0, 0.0, 0.0));
        cloth.set_compliance(0.001);
        let scene = QueryScene::default();
        let cap = ClothCapsule {
            a: Vec3::new(0.0, 1.4, -0.5),
            b: Vec3::new(0.0, 1.4, 0.5),
            radius: 0.15,
        };
        for _ in 0..20 {
            cloth
                .tick_with_capsules(
                    &[Vec3::new(0.0, 2.0, 0.0)],
                    &scene,
                    QueryFilter::new(Layers::ALL),
                    &[cap],
                )
                .unwrap();
        }
        assert_eq!(cloth.locations()[0], Vec3::new(0.0, 2.0, 0.0));
        assert!(cloth.locations()[1].x > 0.0);
    }
}
