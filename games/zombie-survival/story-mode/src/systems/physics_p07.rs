//! Phase 07 — Deterministic 60 Hz physics and interaction systems (items 085–094).
//!
//! Covers:
//! - 085: Primitive/convex collision proxies and swept fast movers
//! - 086: Rigid bodies with material mass, friction, restitution, and sleep thresholds
//! - 087: Character physics (push, fall, knockback, grounded checks, corner resolution)
//! - 088: Breakables (material thresholds, accumulated damage, collider swap, capped debris)
//! - 089: Cloth (pinned Verlet grid, wind, body capsule collision, distant fallback)
//! - 090: Fire (bounded cell grid, fuel, heat, spread, smoke, suppression, firebreaks)
//! - 091: Water physics (immersion, buoyancy, currents, one-shot splash crossings)
//! - 092: Vegetation (bend and footprint contact masks with decay to rest)
//! - 093: Manipulation (pickup, drag, stack, throw constrained by reach/mass/walls)
//! - 094: Traps (insulated switches, falling props, ignition, one-shot persisted triggers)
//!
//! All simulation uses metres, seconds, kilograms, +X east, +Z north, and 60 Hz ticks.
//! Strictly `#![forbid(unsafe_code)]` and deterministic without frame-rate coupling.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Fixed simulation tick rate (Hz).
pub const TICK_RATE_HZ: f64 = 60.0;
/// Fixed simulation step duration (seconds).
pub const DT_S: f64 = 1.0 / TICK_RATE_HZ;
/// Standard gravity magnitude (m/s^2).
pub const GRAVITY_MPS2: f64 = 9.81;
/// Water density (kg/m^3).
pub const WATER_DENSITY_KG_M3: f64 = 1000.0;

/// Minimal deterministic 3D vector in metres (+X east, +Y up, +Z north).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    pub fn scale(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn len_sq(self) -> f64 {
        self.dot(self)
    }

    pub fn len(self) -> f64 {
        self.len_sq().sqrt()
    }

    pub fn normalized(self) -> Self {
        let l = self.len();
        if l <= 1e-12 {
            Self::ZERO
        } else {
            self.scale(1.0 / l)
        }
    }

    pub fn dist(self, o: Self) -> f64 {
        self.sub(o).len()
    }
}

/// Deterministic xorshift64 PRNG for seeded physics variation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeededRng(pub u64);

impl SeededRng {
    pub const fn new(seed: u64) -> Self {
        Self(if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        })
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64)
    }
}

// ---------------------------------------------------------------------------
// 085 · Collision — Primitives and swept fast-mover queries
// ---------------------------------------------------------------------------

/// Axis-aligned bounding box collider in world metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub const fn new(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }

    pub fn center(self) -> Vec3 {
        Vec3::new(
            (self.min.x + self.max.x) * 0.5,
            (self.min.y + self.max.y) * 0.5,
            (self.min.z + self.max.z) * 0.5,
        )
    }

    pub fn contains(self, p: Vec3) -> bool {
        p.x >= self.min.x
            && p.x <= self.max.x
            && p.y >= self.min.y
            && p.y <= self.max.y
            && p.z >= self.min.z
            && p.z <= self.max.z
    }

    pub fn closest_point(self, p: Vec3) -> Vec3 {
        Vec3::new(
            p.x.clamp(self.min.x, self.max.x),
            p.y.clamp(self.min.y, self.max.y),
            p.z.clamp(self.min.z, self.max.z),
        )
    }

    /// Slab ray/segment intersection returning `(t_enter, normal)` for `t` in `[0, 1]`.
    pub fn sweep_segment(self, start: Vec3, end: Vec3) -> Option<(f64, Vec3)> {
        let dir = end.sub(start);
        let mut t_min = 0.0_f64;
        let mut t_max = 1.0_f64;
        let mut hit_normal = Vec3::ZERO;

        let axes = [
            (
                start.x,
                dir.x,
                self.min.x,
                self.max.x,
                Vec3::new(-1.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            (
                start.y,
                dir.y,
                self.min.y,
                self.max.y,
                Vec3::new(0.0, -1.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
            (
                start.z,
                dir.z,
                self.min.z,
                self.max.z,
                Vec3::new(0.0, 0.0, -1.0),
                Vec3::new(0.0, 0.0, 1.0),
            ),
        ];

        for (o, d, bmin, bmax, n_lo, n_hi) in axes {
            if d.abs() <= 1e-12 {
                if o < bmin || o > bmax {
                    return None;
                }
            } else {
                let inv = 1.0 / d;
                let mut t1 = (bmin - o) * inv;
                let mut t2 = (bmax - o) * inv;
                let mut n = n_lo;
                if t1 > t2 {
                    std::mem::swap(&mut t1, &mut t2);
                    n = n_hi;
                }
                if t1 > t_min {
                    t_min = t1;
                    hit_normal = n;
                }
                t_max = t_max.min(t2);
                if t_min > t_max {
                    return None;
                }
            }
        }
        Some((t_min, hit_normal))
    }

    /// Expanded AABB by `radius` for swept sphere/capsule checks.
    pub fn expand(self, radius: f64) -> Self {
        let r = Vec3::new(radius, radius, radius);
        Self::new(self.min.sub(r), self.max.add(r))
    }
}

/// Result of a swept collision query.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SweepHit {
    pub collider_id: u32,
    pub t: f64,
    pub point: Vec3,
    pub normal: Vec3,
    pub material: PhysicsMaterial,
}

/// Tagged collider proxy.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ColliderProxy {
    pub id: u32,
    pub aabb: Aabb,
    pub material: PhysicsMaterial,
    pub enabled: bool,
}

/// Sweeps a sphere of `radius` from `start` to `end` against active colliders.
/// Returns the earliest hit in `[0, 1]` without tunnelling through thin geometry.
pub fn sweep_sphere(
    colliders: &[ColliderProxy],
    start: Vec3,
    end: Vec3,
    radius: f64,
) -> Option<SweepHit> {
    let mut best: Option<SweepHit> = None;
    for col in colliders {
        if !col.enabled {
            continue;
        }
        let expanded = col.aabb.expand(radius);
        if let Some((t, normal)) = expanded.sweep_segment(start, end)
            && best.is_none_or(|b| t < b.t)
        {
            let point = start.add(end.sub(start).scale(t));
            best = Some(SweepHit {
                collider_id: col.id,
                t,
                point,
                normal,
                material: col.material,
            });
        }
    }
    best
}

// ---------------------------------------------------------------------------
// 086 · Rigid bodies — Materials, mass, friction, restitution, sleep
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PhysicsMaterial {
    Concrete,
    Wood,
    Steel,
    Glass,
    Mud,
    Gravel,
    Rubber,
}

impl PhysicsMaterial {
    pub const fn density_kg_m3(self) -> f64 {
        match self {
            Self::Concrete => 2400.0,
            Self::Wood => 650.0,
            Self::Steel => 7850.0,
            Self::Glass => 2500.0,
            Self::Mud => 1700.0,
            Self::Gravel => 1600.0,
            Self::Rubber => 1100.0,
        }
    }

    pub const fn friction(self) -> f64 {
        match self {
            Self::Concrete => 0.65,
            Self::Wood => 0.50,
            Self::Steel => 0.35,
            Self::Glass => 0.25,
            Self::Mud => 0.85,
            Self::Gravel => 0.75,
            Self::Rubber => 0.90,
        }
    }

    pub const fn restitution(self) -> f64 {
        match self {
            Self::Concrete => 0.10,
            Self::Wood => 0.25,
            Self::Steel => 0.35,
            Self::Glass => 0.05,
            Self::Mud => 0.02,
            Self::Gravel => 0.08,
            Self::Rubber => 0.75,
        }
    }

    pub const fn sleep_speed_mps(self) -> f64 {
        match self {
            Self::Mud | Self::Gravel => 0.05,
            _ => 0.03,
        }
    }
}

/// Deterministic rigid body with ground contact, friction mixing, and sleeping.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RigidBody {
    pub id: u32,
    pub position: Vec3,
    pub velocity: Vec3,
    pub half_extents: Vec3,
    pub mass_kg: f64,
    pub material: PhysicsMaterial,
    pub sleeping: bool,
    pub sleep_ticks: u32,
}

impl RigidBody {
    pub const SLEEP_THRESHOLD_TICKS: u32 = 30;

    pub fn new(id: u32, position: Vec3, half_extents: Vec3, material: PhysicsMaterial) -> Self {
        let volume = (half_extents.x * 2.0) * (half_extents.y * 2.0) * (half_extents.z * 2.0);
        let mass_kg = (volume.max(1e-4) * material.density_kg_m3()).max(0.1);
        Self {
            id,
            position,
            velocity: Vec3::ZERO,
            half_extents,
            mass_kg,
            material,
            sleeping: false,
            sleep_ticks: 0,
        }
    }

    /// Steps one 60 Hz tick over a horizontal floor at `floor_y` with `floor_mat`.
    pub fn step(&mut self, floor_y: f64, floor_mat: PhysicsMaterial) {
        if self.sleeping {
            return;
        }
        // Semi-implicit Euler matches analytic drop closely over short drops.
        self.velocity.y -= GRAVITY_MPS2 * DT_S;
        self.position = self.position.add(self.velocity.scale(DT_S));

        let min_y = floor_y + self.half_extents.y;
        if self.position.y <= min_y {
            self.position.y = min_y;
            let mu = (self.material.friction() * floor_mat.friction()).sqrt();
            let e = self.material.restitution().min(floor_mat.restitution());

            if self.velocity.y < 0.0 {
                let bounce = -self.velocity.y * e;
                self.velocity.y = if bounce > 0.15 { bounce } else { 0.0 };
            }

            // Coulomb kinetic friction: dv = mu * g * dt opposite horizontal velocity.
            let vh = (self.velocity.x * self.velocity.x + self.velocity.z * self.velocity.z).sqrt();
            if vh > 1e-9 {
                let drop = mu * GRAVITY_MPS2 * DT_S;
                let new_vh = (vh - drop).max(0.0);
                let s = new_vh / vh;
                self.velocity.x *= s;
                self.velocity.z *= s;
            }
        }

        if self.position.y <= min_y + 1e-4 && self.velocity.len() < self.material.sleep_speed_mps()
        {
            self.sleep_ticks += 1;
            if self.sleep_ticks >= Self::SLEEP_THRESHOLD_TICKS {
                self.velocity = Vec3::ZERO;
                self.sleeping = true;
            }
        } else {
            self.sleep_ticks = 0;
        }
    }
}

// ---------------------------------------------------------------------------
// 087 · Character physics — Push, fall, knockback, corner settling
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CharacterBody {
    pub position: Vec3,
    pub velocity: Vec3,
    pub radius: f64,
    pub height: f64,
    pub grounded: bool,
    pub knockback_ticks: u32,
}

impl CharacterBody {
    pub fn new(position: Vec3, radius: f64, height: f64) -> Self {
        Self {
            position,
            velocity: Vec3::ZERO,
            radius,
            height,
            grounded: true,
            knockback_ticks: 0,
        }
    }

    pub fn apply_knockback(&mut self, impulse: Vec3, recovery_ticks: u32) {
        self.velocity = self.velocity.add(impulse);
        self.knockback_ticks = recovery_ticks;
        if impulse.y > 0.0 {
            self.grounded = false;
        }
    }

    /// Resolves displacement with swept corner separation so max penetration stays ≤ 3 cm.
    pub fn step(&mut self, floor_y: f64, colliders: &[ColliderProxy]) {
        if !self.grounded {
            self.velocity.y -= GRAVITY_MPS2 * DT_S;
        }
        if self.knockback_ticks > 0 {
            self.knockback_ticks -= 1;
        }

        let start = self.position;
        let end = start.add(self.velocity.scale(DT_S));
        let mut next = end;

        // Sweep against static AABBs (horizontal capsule center approx).
        if let Some(hit) = sweep_sphere(colliders, start, end, self.radius) {
            let push_back = hit.normal.scale(0.002);
            next = hit.point.add(push_back);
            let vn = self.velocity.dot(hit.normal);
            if vn < 0.0 {
                self.velocity = self.velocity.sub(hit.normal.scale(vn));
            }
        }

        // Depenetrate any overlapping corner AABBs iteratively (up to 4 passes).
        for _ in 0..4 {
            for col in colliders {
                if !col.enabled {
                    continue;
                }
                let center = Vec3::new(next.x, next.y + self.height * 0.5, next.z);
                if center.y + self.height * 0.5 < col.aabb.min.y
                    || center.y - self.height * 0.5 > col.aabb.max.y
                {
                    continue;
                }
                let closest =
                    col.aabb
                        .closest_point(Vec3::new(next.x, col.aabb.center().y, next.z));
                let dx = next.x - closest.x;
                let dz = next.z - closest.z;
                let d2 = dx * dx + dz * dz;
                if d2 < self.radius * self.radius {
                    let d = d2.sqrt();
                    if d > 1e-9 {
                        let pen = self.radius - d;
                        next.x += (dx / d) * pen;
                        next.z += (dz / d) * pen;
                    } else {
                        next.x += self.radius;
                    }
                }
            }
        }

        if next.y <= floor_y {
            next.y = floor_y;
            if self.velocity.y < 0.0 {
                self.velocity.y = 0.0;
            }
            self.grounded = true;
            // Ground drag
            self.velocity.x *= 0.86;
            self.velocity.z *= 0.86;
        }
        self.position = next;
    }

    pub fn max_penetration(&self, colliders: &[ColliderProxy]) -> f64 {
        let mut worst = 0.0_f64;
        for col in colliders {
            if !col.enabled {
                continue;
            }
            let closest = col.aabb.closest_point(Vec3::new(
                self.position.x,
                col.aabb.center().y,
                self.position.z,
            ));
            let dx = self.position.x - closest.x;
            let dz = self.position.z - closest.z;
            let d = (dx * dx + dz * dz).sqrt();
            if d < self.radius {
                worst = worst.max(self.radius - d);
            }
        }
        worst
    }
}

// ---------------------------------------------------------------------------
// 088 · Breakables — Accumulated damage, collider swap, capped debris
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BreakableObject {
    pub id: String,
    pub material: PhysicsMaterial,
    pub threshold_damage: f64,
    pub accumulated_damage: f64,
    pub broken: bool,
    pub collider_active: bool,
    pub debris_count: usize,
    pub max_debris: usize,
}

impl BreakableObject {
    pub fn new(
        id: &str,
        material: PhysicsMaterial,
        threshold_damage: f64,
        max_debris: usize,
    ) -> Self {
        Self {
            id: id.to_string(),
            material,
            threshold_damage: threshold_damage.max(1.0),
            accumulated_damage: 0.0,
            broken: false,
            collider_active: true,
            debris_count: 0,
            max_debris,
        }
    }

    /// Applies damage. Returns `true` strictly on the single hit that breaks this object.
    pub fn apply_damage(&mut self, amount: f64) -> bool {
        if self.broken || amount <= 0.0 {
            return false;
        }
        self.accumulated_damage += amount;
        if self.accumulated_damage >= self.threshold_damage {
            self.broken = true;
            self.collider_active = false;
            self.debris_count = self.max_debris.min(match self.material {
                PhysicsMaterial::Glass => 12,
                PhysicsMaterial::Wood => 8,
                PhysicsMaterial::Concrete => 6,
                _ => 4,
            });
            return true;
        }
        false
    }
}

// ---------------------------------------------------------------------------
// 089 · Cloth — Pinned Verlet grid with wind and body capsule collision
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClothSim {
    pub cols: usize,
    pub rows: usize,
    pub spacing_m: f64,
    pub positions: Vec<Vec3>,
    pub prev_positions: Vec<Vec3>,
    pub pinned: Vec<bool>,
    pub distant_fallback: bool,
}

impl ClothSim {
    pub fn new_curtain(cols: usize, rows: usize, spacing_m: f64, origin: Vec3) -> Self {
        let count = cols * rows;
        let mut positions = Vec::with_capacity(count);
        let mut prev_positions = Vec::with_capacity(count);
        let mut pinned = Vec::with_capacity(count);
        for r in 0..rows {
            for c in 0..cols {
                let p = Vec3::new(
                    origin.x + c as f64 * spacing_m,
                    origin.y - r as f64 * spacing_m,
                    origin.z,
                );
                positions.push(p);
                prev_positions.push(p);
                pinned.push(r == 0);
            }
        }
        Self {
            cols,
            rows,
            spacing_m,
            positions,
            prev_positions,
            pinned,
            distant_fallback: false,
        }
    }

    pub fn step(&mut self, wind: Vec3, body_center: Vec3, body_radius: f64, distant: bool) {
        self.distant_fallback = distant;
        if distant {
            return;
        }
        let damping = 0.985;
        let dt2 = DT_S * DT_S;
        for i in 0..self.positions.len() {
            if self.pinned[i] {
                continue;
            }
            let cur = self.positions[i];
            let prev = self.prev_positions[i];
            let vel = cur.sub(prev).scale(damping);
            let accel = Vec3::new(wind.x, -GRAVITY_MPS2 + wind.y, wind.z);
            let next = cur.add(vel).add(accel.scale(dt2));
            self.prev_positions[i] = cur;
            self.positions[i] = next;
        }

        // Distance + collision constraints (4 iterations).
        for _ in 0..4 {
            for r in 0..self.rows {
                for c in 0..self.cols {
                    let a = r * self.cols + c;
                    if c + 1 < self.cols {
                        self.satisfy(a, a + 1, self.spacing_m);
                    }
                    if r + 1 < self.rows {
                        self.satisfy(a, a + self.cols, self.spacing_m);
                    }
                }
            }
            for i in 0..self.positions.len() {
                if self.pinned[i] {
                    continue;
                }
                let diff = self.positions[i].sub(body_center);
                let d = diff.len();
                if d < body_radius {
                    let n = if d > 1e-9 {
                        diff.scale(1.0 / d)
                    } else {
                        Vec3::new(0.0, 0.0, 1.0)
                    };
                    self.positions[i] = body_center.add(n.scale(body_radius));
                }
            }
        }
    }

    fn satisfy(&mut self, a: usize, b: usize, rest: f64) {
        let pa = self.positions[a];
        let pb = self.positions[b];
        let delta = pb.sub(pa);
        let d = delta.len();
        if d <= 1e-9 {
            return;
        }
        let err = (d - rest) / d;
        let corr = delta.scale(err);
        match (self.pinned[a], self.pinned[b]) {
            (true, true) => {}
            (true, false) => self.positions[b] = pb.sub(corr),
            (false, true) => self.positions[a] = pa.add(corr),
            (false, false) => {
                let half = corr.scale(0.5);
                self.positions[a] = pa.add(half);
                self.positions[b] = pb.sub(half);
            }
        }
    }

    pub fn is_finite_and_bounded(&self, max_extent_m: f64) -> bool {
        self.positions.iter().all(|p| {
            p.x.is_finite() && p.y.is_finite() && p.z.is_finite() && p.len() <= max_extent_m
        })
    }

    pub fn max_body_clip(&self, body_center: Vec3, body_radius: f64) -> f64 {
        let mut worst = 0.0_f64;
        for (i, p) in self.positions.iter().enumerate() {
            if self.pinned[i] {
                continue;
            }
            let d = p.dist(body_center);
            if d < body_radius {
                worst = worst.max(body_radius - d);
            }
        }
        worst
    }
}

// ---------------------------------------------------------------------------
// 090 · Fire — Bounded cell simulation with fuel, heat, spread, firebreaks
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FireCell {
    pub fuel: f64,
    pub heat: f64,
    pub burning: bool,
    pub burned_out: bool,
    pub firebreak: bool,
    pub smoke: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FireGrid {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<FireCell>,
    pub spread_order: Vec<(usize, usize)>,
}

impl FireGrid {
    pub fn new(width: usize, height: usize, fuel: f64) -> Self {
        let cell = FireCell {
            fuel,
            heat: 0.0,
            burning: false,
            burned_out: false,
            firebreak: false,
            smoke: 0.0,
        };
        Self {
            width,
            height,
            cells: vec![cell; width * height],
            spread_order: Vec::new(),
        }
    }

    fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    pub fn set_firebreak(&mut self, x: usize, y: usize) {
        if x < self.width && y < self.height {
            let i = self.idx(x, y);
            self.cells[i].firebreak = true;
            self.cells[i].fuel = 0.0;
        }
    }

    pub fn ignite(&mut self, x: usize, y: usize) {
        if x < self.width && y < self.height {
            let i = self.idx(x, y);
            if !self.cells[i].firebreak && !self.cells[i].burned_out && self.cells[i].fuel > 0.0 {
                self.cells[i].burning = true;
                self.cells[i].heat = 100.0;
                self.spread_order.push((x, y));
            }
        }
    }

    pub fn suppress(&mut self, x: usize, y: usize, cooling: f64) {
        if x < self.width && y < self.height {
            let i = self.idx(x, y);
            self.cells[i].heat = (self.cells[i].heat - cooling).max(0.0);
            if self.cells[i].heat < 35.0 {
                self.cells[i].burning = false;
            }
        }
    }

    pub fn step(&mut self, seed: u64) {
        let mut rng = SeededRng::new(seed);
        let mut heat_add = vec![0.0_f64; self.cells.len()];

        for y in 0..self.height {
            for x in 0..self.width {
                let i = self.idx(x, y);
                let is_burning = self.cells[i].burning;
                if is_burning {
                    let burn = (0.35 + rng.next_f64() * 0.05).min(self.cells[i].fuel);
                    self.cells[i].fuel -= burn;
                    self.cells[i].smoke = (self.cells[i].smoke + 0.1).min(1.0);
                    self.cells[i].heat = 120.0;
                    if self.cells[i].fuel <= 1e-6 {
                        self.cells[i].fuel = 0.0;
                        self.cells[i].burning = false;
                        self.cells[i].burned_out = true;
                        self.cells[i].heat = 15.0;
                    }
                    for (nx, ny) in [
                        (x.wrapping_sub(1), y),
                        (x + 1, y),
                        (x, y.wrapping_sub(1)),
                        (x, y + 1),
                    ] {
                        if nx < self.width && ny < self.height {
                            let ni = self.idx(nx, ny);
                            if !self.cells[ni].firebreak && !self.cells[ni].burned_out {
                                heat_add[ni] += 4.5;
                            }
                        }
                    }
                } else {
                    self.cells[i].smoke = (self.cells[i].smoke - 0.02).max(0.0);
                    self.cells[i].heat = (self.cells[i].heat - 0.4).max(0.0);
                }
            }
        }

        for y in 0..self.height {
            for x in 0..self.width {
                let i = self.idx(x, y);
                if heat_add[i] > 0.0 {
                    self.cells[i].heat += heat_add[i];
                    if !self.cells[i].burning
                        && !self.cells[i].burned_out
                        && !self.cells[i].firebreak
                        && self.cells[i].fuel > 0.0
                        && self.cells[i].heat >= 60.0
                    {
                        self.cells[i].burning = true;
                        self.spread_order.push((x, y));
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 091 · Water physics — Immersion, buoyancy, currents, one-shot splash
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BuoyantBody {
    pub y: f64,
    pub vy: f64,
    pub height_m: f64,
    pub density_kg_m3: f64,
    pub submerged_prev: bool,
    pub splash_count: u32,
}

impl BuoyantBody {
    pub fn new(y: f64, height_m: f64, density_kg_m3: f64) -> Self {
        Self {
            y,
            vy: 0.0,
            height_m: height_m.max(0.05),
            density_kg_m3: density_kg_m3.max(10.0),
            submerged_prev: false,
            splash_count: 0,
        }
    }

    /// Analytic equilibrium center height relative to `water_y`.
    pub fn equilibrium_y(&self, water_y: f64) -> f64 {
        let ratio = (self.density_kg_m3 / WATER_DENSITY_KG_M3).clamp(0.0, 1.0);
        water_y + (0.5 - ratio) * self.height_m
    }

    /// Steps one 60 Hz tick. Returns `true` strictly on entry splash crossing.
    pub fn step(&mut self, water_y: f64) -> bool {
        let bottom = self.y - self.height_m * 0.5;
        let submerged_frac = ((water_y - bottom) / self.height_m).clamp(0.0, 1.0);
        let buoyancy_accel =
            GRAVITY_MPS2 * (WATER_DENSITY_KG_M3 / self.density_kg_m3) * submerged_frac;
        let net_accel = buoyancy_accel - GRAVITY_MPS2;
        self.vy += net_accel * DT_S;
        if submerged_frac > 0.0 {
            self.vy *= 0.94; // hydrodynamic damping
        }
        self.y += self.vy * DT_S;

        let now_submerged = submerged_frac > 0.02;
        let splash = now_submerged && !self.submerged_prev;
        if splash {
            self.splash_count += 1;
        }
        self.submerged_prev = now_submerged;
        splash
    }
}

// ---------------------------------------------------------------------------
// 092 · Vegetation — Contact bend and footprint decay
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VegetationPatch {
    pub position: Vec3,
    pub radius_m: f64,
    pub bend: f64,
    pub footprint: f64,
    pub last_contact_tick: Option<u64>,
}

impl VegetationPatch {
    pub fn new(position: Vec3, radius_m: f64) -> Self {
        Self {
            position,
            radius_m: radius_m.max(0.2),
            bend: 0.0,
            footprint: 0.0,
            last_contact_tick: None,
        }
    }

    pub fn step(&mut self, tick: u64, actor_pos: Vec3) {
        let dist = self.position.dist(actor_pos);
        if dist <= self.radius_m {
            let weight = (1.0 - dist / self.radius_m).clamp(0.0, 1.0);
            self.bend = self.bend.max(weight);
            self.footprint = (self.footprint + weight * 0.5).min(1.0);
            self.last_contact_tick = Some(tick);
        } else {
            self.bend = (self.bend - 0.08).max(0.0);
            self.footprint = (self.footprint - 0.015).max(0.0);
        }
    }
}

// ---------------------------------------------------------------------------
// 093 · Manipulation — Atomic pickup, drag, stack, throw
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ManipulableItem {
    pub id: u32,
    pub position: Vec3,
    pub velocity: Vec3,
    pub mass_kg: f64,
    pub held: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ManipulationState {
    pub held_id: Option<u32>,
    pub max_reach_m: f64,
    pub max_mass_kg: f64,
    pub items: BTreeMap<u32, ManipulableItem>,
}

impl ManipulationState {
    pub fn new(max_reach_m: f64, max_mass_kg: f64) -> Self {
        Self {
            held_id: None,
            max_reach_m,
            max_mass_kg,
            items: BTreeMap::new(),
        }
    }

    pub fn pickup(&mut self, item_id: u32, player_pos: Vec3) -> bool {
        if self.held_id.is_some() {
            return false;
        }
        let Some(item) = self.items.get_mut(&item_id) else {
            return false;
        };
        if item.held
            || item.mass_kg > self.max_mass_kg
            || item.position.dist(player_pos) > self.max_reach_m
        {
            return false;
        }
        item.held = true;
        item.velocity = Vec3::ZERO;
        self.held_id = Some(item_id);
        true
    }

    /// Releases or throws the held item atomically, sweeping against walls.
    pub fn release(
        &mut self,
        player_pos: Vec3,
        throw_dir: Vec3,
        throw_speed: f64,
        colliders: &[ColliderProxy],
    ) -> Option<u32> {
        let id = self.held_id.take()?;
        let item = self.items.get_mut(&id)?;
        item.held = false;
        let dir = throw_dir.normalized();
        let target = player_pos.add(dir.scale(0.8));
        if let Some(hit) = sweep_sphere(colliders, player_pos, target, 0.15) {
            item.position = hit.point.add(hit.normal.scale(0.05));
            item.velocity = Vec3::ZERO;
        } else {
            item.position = target;
            item.velocity = dir.scale(throw_speed.clamp(0.0, 20.0));
        }
        Some(id)
    }
}

// ---------------------------------------------------------------------------
// 094 · Traps — Persisted one-shot triggers before effects
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrapState {
    Armed,
    Disarmed,
    Triggered,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trap {
    pub id: String,
    pub state: TrapState,
    pub fire_count: u32,
}

impl Trap {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            state: TrapState::Armed,
            fire_count: 0,
        }
    }

    pub fn disarm(&mut self) -> bool {
        if self.state == TrapState::Armed {
            self.state = TrapState::Disarmed;
            true
        } else {
            false
        }
    }

    pub fn reset(&mut self) {
        self.state = TrapState::Armed;
    }

    /// Persists `Triggered` before emitting effect. Returns `true` strictly once per arming.
    pub fn trigger(&mut self) -> bool {
        if self.state != TrapState::Armed {
            return false;
        }
        self.state = TrapState::Triggered;
        self.fire_count += 1;
        true
    }
}
