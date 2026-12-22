//! Uniform-disk pellet spread RNG, eye-to-muzzle obstruction check, melee hit deduplication,
//! and world-owned throwable lifecycle with bounce/restitution/friction (`docs/logic/14.3`, `14.4`).

use glam::Vec3;
use rg_core::EntityId;
use rg_infra::time::{DeterministicRng, RngStreamKind};
use std::collections::BTreeSet;

/// Samples one deterministic pellet direction on a uniform disk inside `cone_tan` (`14.3`):
/// radius = `sqrt(u1) * cone_tan`, azimuth = `2 * pi * u2`.
pub fn sample_pellet_direction(
    aim_dir: Vec3,
    cone_tan: f32,
    run_seed: u64,
    actor: EntityId,
    shot_occurrence: u64,
    pellet_index: u16,
) -> Vec3 {
    let fwd = aim_dir.try_normalize().unwrap_or(Vec3::NEG_Z);
    if cone_tan <= 0.0 || !cone_tan.is_finite() {
        return fwd;
    }
    let key = shot_occurrence.wrapping_mul(65_537) ^ u64::from(pellet_index);
    let mut rng = DeterministicRng::derive(run_seed, RngStreamKind::Spread, actor, key);
    let r = rng.next_f32().sqrt() * cone_tan;
    let theta = rng.next_f32() * std::f32::consts::TAU;
    let ref_up = if fwd.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let right = fwd.cross(ref_up).normalize();
    let up = right.cross(fwd).normalize();
    (fwd + right * (r * theta.cos()) + up * (r * theta.sin())).normalize()
}

/// Per-swing deduplicated melee hit tracker (`docs/logic/14.4`).
#[derive(Debug, Default)]
pub struct MeleeSwingTracker {
    hit_targets: BTreeSet<EntityId>,
}

impl MeleeSwingTracker {
    /// Registers a target hit if not already struck during this swing.
    pub fn record_hit(&mut self, target: EntityId) -> bool {
        self.hit_targets.insert(target)
    }

    /// Resets for the next swing.
    pub fn reset(&mut self) {
        self.hit_targets.clear();
    }
}

/// Throwable payload type (`docs/logic/14.4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThrowableKind {
    /// Radial damage requiring clear path.
    Frag,
    /// Shared optical-depth obscuration volume.
    Smoke,
    /// Range/unobstructed-view flash effect.
    Flash,
}

/// World-owned throwable lifecycle surviving thrower death (`docs/logic/14.4`).
#[derive(Debug, Clone)]
pub struct ActiveThrowable {
    /// Unique detonation/occurrence ID.
    pub occurrence_id: u64,
    /// Attributed owner (kept even if owner dies after release).
    pub owner: EntityId,
    /// Kind of throwable payload.
    pub kind: ThrowableKind,
    /// Current position in meters.
    pub position: Vec3,
    /// Current velocity in m/s.
    pub velocity: Vec3,
    /// Tick when fuse expires.
    pub detonate_at_tick: u64,
    /// Whether detonation already fired (guarantees exactly-once even when impact == fuse).
    pub detonated: bool,
    /// Restitution factor on bounce.
    pub restitution: f32,
    /// Tangential friction factor on bounce.
    pub friction: f32,
}

impl ActiveThrowable {
    /// Advances ballistic velocity under gravity and bounces off a contact normal if provided.
    /// Returns `true` exactly once on detonation tick.
    pub fn step(
        &mut self,
        tick: u64,
        dt_sec: f32,
        gravity: f32,
        impact_normal: Option<Vec3>,
    ) -> bool {
        if self.detonated {
            return false;
        }
        self.velocity.y -= gravity * dt_sec;
        if let Some(n_raw) = impact_normal
            && let Some(n) = n_raw.try_normalize()
        {
            let vn = self.velocity.dot(n);
            if vn < 0.0 {
                let normal_part = n * vn;
                let tangent_part = self.velocity - normal_part;
                self.velocity = tangent_part * (1.0 - self.friction.clamp(0.0, 1.0))
                    - normal_part * self.restitution.clamp(0.0, 1.0);
                if self.velocity.length() < 0.25 {
                    self.velocity = Vec3::ZERO;
                }
            }
        }
        self.position += self.velocity * dt_sec;
        if tick >= self.detonate_at_tick {
            self.detonated = true;
            return true;
        }
        false
    }
}

/// Physical projectile parameters for drag, gravity drop, material penetration, and ricochet (`14.3`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BallisticProfile {
    /// Gravity acceleration magnitude in m/s².
    pub gravity: f32,
    /// Linear aerodynamic drag coefficient (`1/s`).
    pub drag: f32,
    /// Remaining penetration budget (arbitrary material thickness units).
    pub penetration_power: f32,
    /// Maximum grazing angle (radians) from surface tangent eligible for ricochet.
    pub ricochet_max_angle_rad: f32,
    /// Energy retention multiplier on ricochet (`[0, 1]`).
    pub ricochet_retention: f32,
}

/// Live ballistic projectile stepped deterministically in world space (`14.3`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActiveProjectile {
    /// Current position (meters).
    pub position: Vec3,
    /// Current velocity (m/s).
    pub velocity: Vec3,
    /// Remaining penetration power.
    pub remaining_penetration: f32,
    /// Remaining lifetime ticks.
    pub ticks_left: u32,
    /// Whether the projectile is still active.
    pub alive: bool,
}

impl ActiveProjectile {
    /// Integrates one fixed step with semi-implicit Euler + exponential drag.
    /// Returns the swept `(prev_pos, next_pos)` segment to test against geometry.
    pub fn step(&mut self, profile: BallisticProfile, dt_sec: f32) -> (Vec3, Vec3) {
        let prev = self.position;
        if !self.alive || self.ticks_left == 0 || !dt_sec.is_finite() || dt_sec <= 0.0 {
            self.alive = false;
            return (prev, prev);
        }
        self.ticks_left -= 1;
        let damp = (-profile.drag.max(0.0) * dt_sec).exp();
        self.velocity *= damp;
        self.velocity.y -= profile.gravity * dt_sec;
        self.position += self.velocity * dt_sec;
        if self.ticks_left == 0 {
            self.alive = false;
        }
        (prev, self.position)
    }

    /// Resolves surface impact: ricochets on shallow grazing angles, penetrates if budget suffices,
    /// otherwise stops the projectile.
    pub fn resolve_impact(
        &mut self,
        profile: BallisticProfile,
        normal: Vec3,
        material_resistance: f32,
    ) -> &'static str {
        let Some(n) = normal.try_normalize() else {
            self.alive = false;
            return "stop";
        };
        let speed = self.velocity.length();
        if speed > 1e-4 {
            let dir = self.velocity / speed;
            let graze = (-dir.dot(n)).clamp(0.0, 1.0).asin();
            if graze <= profile.ricochet_max_angle_rad {
                let refl = dir - n * (2.0 * dir.dot(n));
                self.velocity = refl * (speed * profile.ricochet_retention.clamp(0.0, 1.0));
                return "ricochet";
            }
        }
        if self.remaining_penetration >= material_resistance && material_resistance >= 0.0 {
            self.remaining_penetration -= material_resistance;
            let atten =
                (1.0 - (material_resistance / profile.penetration_power.max(1e-3))).clamp(0.2, 1.0);
            self.velocity *= atten;
            return "penetrate";
        }
        self.alive = false;
        "stop"
    }
}

/// Predicts a deterministic preview arc for throwables using identical Euler integration as [`ActiveThrowable`].
pub fn predict_trajectory(
    origin: Vec3,
    initial_velocity: Vec3,
    gravity: f32,
    dt_sec: f32,
    steps: usize,
) -> Vec<Vec3> {
    let mut pos = origin;
    let mut vel = initial_velocity;
    let mut pts = Vec::with_capacity(steps.saturating_add(1));
    pts.push(pos);
    for _ in 0..steps {
        vel.y -= gravity * dt_sec;
        pos += vel * dt_sec;
        pts.push(pos);
    }
    pts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{reference_catalog, validate_catalog};
    use crate::state::{EquippedInstance, WeaponStage};

    #[test]
    fn catalog_has_24_firearms_plus_melee_throwables_and_scales_to_100() {
        let cat = reference_catalog();
        let firearms = cat
            .iter()
            .filter(|d| {
                !matches!(
                    d.family,
                    crate::catalog::WeaponFamily::Melee | crate::catalog::WeaponFamily::Throwable
                )
            })
            .count();
        assert_eq!(firearms, 24);
        validate_catalog(&cat, 4, 60).unwrap();

        let mut hundred = cat;
        for i in 0..76 {
            let mut copy = hundred[0].clone();
            copy.id = format!("SYN_{i}");
            hundred.push(copy);
        }
        validate_catalog(&hundred, 4, 60).unwrap();
    }

    #[test]
    fn a4_800_rpm_fires_14_shots_and_h1_per_shell_cancel_retains_one() {
        let cat = reference_catalog();
        let a4 = cat.iter().find(|d| d.id == "A4").unwrap();
        let mut inst = EquippedInstance::new(a4, 1, 60);
        let fired: Vec<u64> = (0..60)
            .filter(|&t| inst.tick(a4, t, false, true, false).is_some())
            .collect();
        assert_eq!(
            fired,
            vec![0, 5, 9, 14, 18, 23, 27, 32, 36, 41, 45, 50, 54, 59]
        );
        assert_eq!(inst.magazine, 16);

        // H1 per-shell: start 2 loaded, cap 5, reserve 2 -> full = 4/0; cancel after 1 shell = 3/1.
        let h1 = cat.iter().find(|d| d.id == "H1").unwrap();
        let mut sg = EquippedInstance::new(h1, 1, 60);
        sg.magazine = 2;
        sg.reserve = 2;
        assert!(sg.begin_reload(h1, 0));
        sg.tick(h1, 24, false, false, false);
        assert_eq!((sg.magazine, sg.reserve), (3, 1));
        sg.cancel_reload();
        assert_eq!(
            (sg.magazine, sg.reserve, sg.stage),
            (3, 1, WeaponStage::Ready)
        );

        sg.begin_reload(h1, 30);
        sg.tick(h1, 54, false, false, false);
        assert_eq!(
            (sg.magazine, sg.reserve, sg.stage),
            (4, 0, WeaponStage::Ready)
        );
    }

    #[test]
    fn throwable_survives_bounce_detonates_once_and_spread_is_deterministic() {
        let actor = EntityId::new(1, 2);
        let d1 = sample_pellet_direction(Vec3::NEG_Z, 0.05, 99, actor, 1, 3);
        let d2 = sample_pellet_direction(Vec3::NEG_Z, 0.05, 99, actor, 1, 3);
        assert_eq!(d1, d2);
        assert!(d1.is_normalized());

        let mut frag = ActiveThrowable {
            occurrence_id: 7,
            owner: actor,
            kind: ThrowableKind::Frag,
            position: Vec3::new(0.0, 2.0, 0.0),
            velocity: Vec3::new(0.0, -5.0, 0.0),
            detonate_at_tick: 2,
            detonated: false,
            restitution: 0.5,
            friction: 0.2,
        };
        assert!(!frag.step(1, 1.0 / 60.0, 9.81, Some(Vec3::Y)));
        assert!(frag.velocity.y > 0.0);
        assert!(frag.step(2, 1.0 / 60.0, 9.81, None));
        assert!(!frag.step(3, 1.0 / 60.0, 9.81, None));
    }

    #[test]
    fn charge_mode_fires_on_release_and_never_on_cancel() {
        let mut def = reference_catalog()
            .into_iter()
            .find(|d| d.id == "P1")
            .unwrap();
        def.fire_modes = vec![crate::catalog::FireMode::Charge { max_ticks: 10 }];
        let mut inst = EquippedInstance::new(&def, 1, 60);
        assert_eq!(inst.tick(&def, 0, true, true, false), None);
        assert_eq!(inst.tick(&def, 1, false, true, false), None);
        assert_eq!(inst.tick(&def, 2, false, false, false), Some(1));
        assert_eq!(inst.tick(&def, 3, false, false, false), None);

        // Cancel clears latch so subsequent release never fires.
        assert_eq!(inst.tick(&def, 10, true, true, false), None);
        assert_eq!(inst.tick(&def, 11, false, false, true), None);
        assert_eq!(inst.tick(&def, 12, false, false, false), None);
        assert_eq!(inst.tick(&def, 20, true, true, false), None);
        assert_eq!(inst.tick(&def, 49, false, false, false), Some(2));
        assert_eq!(inst.last_shot_charge_ticks, 10);
    }

    #[test]
    fn ballistic_drag_ricochet_penetration_and_trajectory_prediction() {
        let profile = BallisticProfile {
            gravity: 9.81,
            drag: 0.5,
            penetration_power: 10.0,
            ricochet_max_angle_rad: 0.25,
            ricochet_retention: 0.8,
        };
        let mut p = ActiveProjectile {
            position: Vec3::ZERO,
            velocity: Vec3::new(100.0, -5.0, 0.0),
            remaining_penetration: 10.0,
            ticks_left: 10,
            alive: true,
        };
        let (prev, next) = p.step(profile, 1.0 / 60.0);
        assert!(next.x > prev.x && p.velocity.x < 100.0);
        assert_eq!(p.resolve_impact(profile, Vec3::Y, 5.0), "ricochet");
        assert!(p.velocity.y > 0.0);
        p.velocity = Vec3::new(0.0, -50.0, 0.0);
        assert_eq!(p.resolve_impact(profile, Vec3::Y, 6.0), "penetrate");
        assert_eq!(p.resolve_impact(profile, Vec3::Y, 6.0), "stop");
        assert!(!p.alive);

        let arc = predict_trajectory(Vec3::ZERO, Vec3::new(5.0, 10.0, 0.0), 9.81, 1.0 / 60.0, 5);
        assert_eq!(arc.len(), 6);
        assert!(arc[5].x > arc[0].x);
    }

    #[test]
    fn selecting_automatic_requires_a_new_edge_and_reload_transfers_once() {
        let mut def = reference_catalog()
            .into_iter()
            .find(|d| d.id == "P1")
            .unwrap();
        def.fire_modes.push(crate::catalog::FireMode::Automatic);
        def.reload = crate::catalog::ReloadMode::Magazine {
            duration_ticks: 50,
            commit_tick: 5,
        };
        let mut weapon = EquippedInstance::new(&def, 1, 60);
        assert!(weapon.cycle_fire_mode(&def));
        assert_eq!(weapon.tick(&def, 1, false, true, false), None);
        assert_eq!(weapon.tick(&def, 3, true, true, false), Some(1));

        weapon.begin_draw(&def, 5);
        assert_eq!(weapon.tick(&def, 50, false, false, false), None);
        weapon.reserve = 1;
        weapon.magazine = def.mag_capacity - 2;
        assert!(weapon.begin_reload(&def, 60));
        weapon.tick(&def, 65, false, false, false);
        assert_eq!(weapon.magazine, def.mag_capacity - 1);
        weapon.reserve += 1;
        weapon.tick(&def, 66, false, false, false);
        assert_eq!((weapon.magazine, weapon.reserve), (def.mag_capacity - 1, 1));
    }
}
