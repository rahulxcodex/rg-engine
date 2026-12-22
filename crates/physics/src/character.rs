use crate::{
    CONTACT_MARGIN, ColliderKey, ColliderShape, Hit, Layers, Mobility, PhysicsError, QueryFilter,
    QueryScene, SurfaceId,
};
use glam::{Quat, Vec2, Vec3};
use rg_core::{EntityId, Pose, TICK_SECONDS};

const EPSILON: f32 = 1e-5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stance {
    Standing,
    Crouched,
}

#[derive(Debug, Clone, Copy)]
pub struct MotorSettings {
    pub radius: f32,
    pub standing_height: f32,
    pub crouching_height: f32,
    pub walk_speed: f32,
    pub sprint_speed: f32,
    pub crouch_speed: f32,
    pub ground_acceleration: f32,
    pub air_acceleration: f32,
    pub friction: f32,
    pub gravity: f32,
    pub jump_height: f32,
    pub max_slope: f32,
    pub step_height: f32,
    pub ground_probe: f32,
    pub sweep_limit: u8,
}

impl Default for MotorSettings {
    fn default() -> Self {
        Self {
            radius: 0.3,
            standing_height: 1.8,
            crouching_height: 1.1,
            walk_speed: 3.0,
            sprint_speed: 5.5,
            crouch_speed: 1.7,
            ground_acceleration: 24.0,
            air_acceleration: 6.0,
            friction: 20.0,
            gravity: 9.81,
            jump_height: 0.8,
            max_slope: 45_f32.to_radians(),
            step_height: 0.30,
            ground_probe: 0.09,
            sweep_limit: 4,
        }
    }
}

impl MotorSettings {
    fn validate(self) -> Result<(), PhysicsError> {
        let values = [
            self.radius,
            self.standing_height,
            self.crouching_height,
            self.walk_speed,
            self.sprint_speed,
            self.crouch_speed,
            self.ground_acceleration,
            self.air_acceleration,
            self.friction,
            self.gravity,
            self.jump_height,
            self.max_slope,
            self.step_height,
            self.ground_probe,
        ];
        if values.into_iter().any(|v| !v.is_finite() || v < 0.0)
            || self.gravity <= 0.0
            || self.radius <= CONTACT_MARGIN
            || self.crouching_height < 2.0 * self.radius
            || self.standing_height < self.crouching_height
            || self.max_slope >= std::f32::consts::FRAC_PI_2
            || self.ground_probe <= CONTACT_MARGIN
            || !(1..=16).contains(&self.sweep_limit)
        {
            return Err(PhysicsError::InvalidInput);
        }
        Ok(())
    }

    /// Correct the continuous takeoff speed for the fixed semi-implicit integration.
    fn jump_speed(self) -> f32 {
        if self.jump_height == 0.0 {
            return 0.0;
        }
        let gravity_step = self.gravity * TICK_SECONDS;
        let continuous = (2.0 * self.gravity * self.jump_height).sqrt();
        let steps = (continuous / gravity_step).round().max(1.0);
        self.jump_height / (steps * TICK_SECONDS) + gravity_step * (steps + 1.0) * 0.5
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct MotionIntent {
    /// X is strafe right. Y is forward along local negative Z.
    pub movement: Vec2,
    pub yaw: f32,
    pub crouch: bool,
    pub sprint: bool,
    /// Gameplay may deny sprint for an action without changing stance.
    pub sprint_allowed: bool,
    /// A newly admitted edge for this tick.
    pub jump_pressed: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Support {
    pub collider: ColliderKey,
    pub surface: SurfaceId,
    pub normal: Vec3,
    local_point: Vec3,
    world_point: Vec3,
}

#[derive(Debug, Clone, Copy)]
pub struct GroundSegment {
    pub from: Vec3,
    pub to: Vec3,
    pub surface: SurfaceId,
}

impl GroundSegment {
    pub fn distance(self) -> f32 {
        self.from.distance(self.to)
    }
}

#[derive(Debug, Default, Clone)]
pub struct MotionReport {
    pub ground_segments: Vec<GroundSegment>,
    pub carried: Vec3,
    pub landing_speed: Option<f32>,
    pub sweep_residual: Vec3,
    pub jumped: bool,
}

impl MotionReport {
    pub fn walking_distance(&self) -> f32 {
        self.ground_segments.iter().map(|s| s.distance()).sum()
    }
}

#[derive(Debug, Clone)]
pub struct Character {
    id: EntityId,
    feet: Vec3,
    velocity: Vec3,
    stance: Stance,
    support: Option<Support>,
    step_face: Option<(ColliderKey, Vec3)>,
    settings: MotorSettings,
    standing: ColliderShape,
    crouching: ColliderShape,
}

impl Character {
    pub fn spawn(
        id: EntityId,
        feet: Vec3,
        settings: MotorSettings,
        scene: &QueryScene,
    ) -> Result<Self, PhysicsError> {
        settings.validate()?;
        let mut state = Self {
            id,
            feet,
            velocity: Vec3::ZERO,
            stance: Stance::Standing,
            support: None,
            step_face: None,
            settings,
            standing: ColliderShape::capsule(settings.radius, settings.standing_height)?,
            crouching: ColliderShape::capsule(settings.radius, settings.crouching_height)?,
        };
        state.feet = state.separate(scene, feet)?;
        state.probe_ground(scene, settings.ground_probe)?;
        if state.support.is_none() {
            // A perfectly tangent floor can be treated as initial overlap by a shape cast.
            // Recheck from a free pose one contact margin above the authored spawn.
            let start = state.feet;
            let rise = Vec3::Y * CONTACT_MARGIN;
            if scene
                .sweep_group(
                    state.capsule(),
                    state.at(start)?,
                    rise,
                    state.filter(),
                    false,
                )?
                .is_empty()
            {
                state.feet += rise;
                state.probe_ground(scene, 2.0 * CONTACT_MARGIN)?;
                if state.support.is_none() {
                    state.feet = start;
                }
            }
        }
        Ok(state)
    }

    pub fn id(&self) -> EntityId {
        self.id
    }
    pub fn feet(&self) -> Vec3 {
        self.feet
    }
    pub fn velocity(&self) -> Vec3 {
        self.velocity
    }
    pub fn stance(&self) -> Stance {
        self.stance
    }
    pub fn support(&self) -> Option<Support> {
        self.support
    }
    pub fn height(&self) -> f32 {
        match self.stance {
            Stance::Standing => self.settings.standing_height,
            Stance::Crouched => self.settings.crouching_height,
        }
    }

    pub fn capsule(&self) -> &ColliderShape {
        match self.stance {
            Stance::Standing => &self.standing,
            Stance::Crouched => &self.crouching,
        }
    }

    pub fn capsule_pose(&self) -> Pose {
        self.at(self.feet).expect("validated character pose")
    }

    pub fn eye(&self, scene: &QueryScene) -> Result<Vec3, PhysicsError> {
        let height = self.height();
        let middle = self.feet + Vec3::Y * (height * 0.5);
        let offset = Vec3::Y * (height * 0.5 - 0.12);
        let ball = ColliderShape::ball(0.075)?;
        let hits = scene.sweep_group(&ball, at(middle)?, offset, self.filter(), false)?;
        Ok(middle + offset * safe_fraction(offset, &hits))
    }

    /// Runs only the motion phase. On failure it preserves the prior committed state.
    pub fn tick(
        &mut self,
        scene: &QueryScene,
        intent: MotionIntent,
    ) -> Result<MotionReport, PhysicsError> {
        if !intent.movement.is_finite()
            || !intent.movement.length_squared().is_finite()
            || !intent.yaw.is_finite()
        {
            return Err(PhysicsError::InvalidInput);
        }
        let mut next = self.clone();
        let result = next.advance(scene, intent)?;
        *self = next;
        Ok(result)
    }

    fn advance(
        &mut self,
        scene: &QueryScene,
        intent: MotionIntent,
    ) -> Result<MotionReport, PhysicsError> {
        let mut report = MotionReport::default();
        if let Some(support) = self.support {
            if let Some(block) = scene.get(support.collider) {
                let carry = block.pose.point(support.local_point) - support.world_point;
                if carry.length_squared() > EPSILON * EPSILON {
                    let slide = self.slide(self.feet, carry, scene, Some(support.collider))?;
                    report.carried = slide.end - self.feet;
                    self.feet = slide.end;
                }
            } else {
                self.support = None;
            }
        }

        self.feet = self.separate(scene, self.feet)?;
        if intent.crouch {
            self.stance = Stance::Crouched;
        } else if self.stance == Stance::Crouched {
            let standing_at = at(self.feet + Vec3::Y * (self.settings.standing_height * 0.5))?;
            if scene
                .penetrations(&self.standing, standing_at, self.filter())?
                .is_empty()
            {
                self.stance = Stance::Standing;
            }
        }

        let previous_support = self.support;
        if previous_support.is_some() {
            self.probe_ground(scene, self.settings.ground_probe)?;
        }
        let start_support = self.support;
        let speed = match self.stance {
            Stance::Crouched => self.settings.crouch_speed,
            Stance::Standing if intent.sprint && intent.sprint_allowed => {
                self.settings.sprint_speed
            }
            Stance::Standing => self.settings.walk_speed,
        };
        let movement = intent.movement.clamp_length_max(1.0);
        let wish = Quat::from_rotation_y(intent.yaw) * Vec3::new(movement.x, 0.0, -movement.y);
        let along = |v: Vec3, up: Vec3| (v - up * v.dot(up)).normalize_or_zero() * v.length();
        let horizontal = Vec3::new(self.velocity.x, 0.0, self.velocity.z);
        if let Some(support) = start_support {
            let old = self.velocity - support.normal * self.velocity.dot(support.normal);
            let target = along(wish * speed, support.normal);
            let rate = if movement == Vec2::ZERO {
                self.settings.friction
            } else {
                self.settings.ground_acceleration
            };
            self.velocity = approach(old, target, rate * TICK_SECONDS);
            if intent.jump_pressed && self.settings.jump_height > 0.0 {
                self.velocity.y = self.settings.jump_speed();
                self.support = None;
                report.jumped = true;
            }
        } else {
            let horizontal = approach(
                horizontal,
                wish * speed,
                self.settings.air_acceleration * TICK_SECONDS,
            );
            self.velocity.x = horizontal.x;
            self.velocity.z = horizontal.z;
        }
        let grounded_motion = self.support;
        if grounded_motion.is_none() {
            self.velocity.y -= self.settings.gravity * TICK_SECONDS;
        }
        let falling_speed = (-self.velocity.y).max(0.0);
        let request = self.velocity * TICK_SECONDS;
        let start = self.feet;
        let mut travel = self.slide(start, request, scene, None)?;

        let planar = Vec3::new(request.x, 0.0, request.z);
        let mut stepped = false;
        if grounded_motion.is_some()
            && travel.wall
            && planar.length_squared() > EPSILON * EPSILON
            && let Some((step, landing)) = self.try_step(scene, start, planar, &travel)?
        {
            travel = step;
            self.step_face = Some((landing.collider, planar.normalize()));
            stepped = true;
            report.ground_segments.push(GroundSegment {
                from: start,
                to: travel.end,
                surface: landing.surface,
            });
        }
        self.feet = travel.end;
        self.velocity = clip(self.velocity, &travel.planes);
        report.sweep_residual = travel.residual;

        if !report.jumped && (grounded_motion.is_some() || self.velocity.y <= EPSILON) {
            // An airborne actor probes only the contact margin. It must travel to the floor.
            let distance = if grounded_motion.is_some() {
                self.settings.ground_probe
            } else {
                CONTACT_MARGIN * 3.0
            };
            self.probe_ground(scene, distance)?;
            if self.support.is_some() && grounded_motion.is_none() && falling_speed > EPSILON {
                report.landing_speed = Some(falling_speed);
            }
        } else {
            self.support = None;
        }

        if let Some(support) = grounded_motion
            && !stepped
        {
            for (from, to) in travel.segments {
                // Clip the stride to the last supported point when walking over an edge.
                let end = if self
                    .ground_hit(scene, to, self.settings.ground_probe)?
                    .is_some()
                {
                    to
                } else {
                    let mut low = 0.0;
                    let mut high = 1.0;
                    for _ in 0..8 {
                        let middle = (low + high) * 0.5;
                        if self
                            .ground_hit(scene, from.lerp(to, middle), self.settings.ground_probe)?
                            .is_some()
                        {
                            low = middle;
                        } else {
                            high = middle;
                        }
                    }
                    from.lerp(to, low)
                };
                if end.distance_squared(from) > EPSILON * EPSILON {
                    report.ground_segments.push(GroundSegment {
                        from,
                        to: end,
                        surface: support.surface,
                    });
                }
            }
        }

        Ok(report)
    }

    fn filter(&self) -> QueryFilter {
        QueryFilter {
            source: Layers::ACTOR,
            ..QueryFilter::new(Layers::SOLID.union(Layers::ACTOR)).excluding(self.id)
        }
    }

    fn at(&self, feet: Vec3) -> Result<Pose, PhysicsError> {
        at(feet + Vec3::Y * (self.height() * 0.5))
    }

    fn separate(&self, scene: &QueryScene, mut feet: Vec3) -> Result<Vec3, PhysicsError> {
        let start = feet;
        for _ in 0..4 {
            let hits = scene.penetrations(self.capsule(), self.at(feet)?, self.filter())?;
            let Some(hit) = hits.first() else {
                return Ok(feet);
            };
            feet += hit.normal * (hit.depth + CONTACT_MARGIN);
            if feet.distance(start) > self.settings.radius * 0.5 {
                return Err(PhysicsError::Blocked(hit.collider));
            }
        }
        if let Some(hit) = scene
            .penetrations(self.capsule(), self.at(feet)?, self.filter())?
            .first()
        {
            return Err(PhysicsError::Blocked(hit.collider));
        }
        Ok(feet)
    }

    fn ground_hit(
        &self,
        scene: &QueryScene,
        feet: Vec3,
        distance: f32,
    ) -> Result<Option<Hit>, PhysicsError> {
        let hits = scene.sweep_group(
            self.capsule(),
            self.at(feet)?,
            -Vec3::Y * distance,
            self.filter(),
            false,
        )?;
        Ok(hits
            .into_iter()
            .find(|h| h.normal.y >= self.settings.max_slope.cos()))
    }

    fn probe_ground(&mut self, scene: &QueryScene, distance: f32) -> Result<(), PhysicsError> {
        self.support = None;
        let mut hit = self.ground_hit(scene, self.feet, distance)?;
        if hit.is_none()
            && let Some((key, direction)) = self.step_face
        {
            hit = self.step_contact(scene, self.feet, distance, direction, Some(key))?;
        } else {
            self.step_face = None;
        }
        if let Some(hit) = hit {
            let adjustment = CONTACT_MARGIN - hit.distance;
            if adjustment <= 0.0
                || scene
                    .sweep_group(
                        self.capsule(),
                        self.at(self.feet)?,
                        Vec3::Y * adjustment,
                        self.filter(),
                        false,
                    )?
                    .is_empty()
            {
                self.feet.y += adjustment;
            }
            if let Some(collider) = scene.get(hit.collider) {
                self.support = Some(Support {
                    collider: hit.collider,
                    surface: hit.surface,
                    normal: hit.normal,
                    local_point: collider.pose.local_point(hit.point),
                    world_point: hit.point,
                });
            }
            if self.velocity.y < 0.0 && self.velocity.dot(hit.normal) < 0.0 {
                self.velocity -= hit.normal * self.velocity.dot(hit.normal);
            }
        }
        if self.support.is_none() {
            self.step_face = None;
        }
        Ok(())
    }

    fn try_step(
        &self,
        scene: &QueryScene,
        start: Vec3,
        planar: Vec3,
        slide: &Travel,
    ) -> Result<Option<(Travel, Hit)>, PhysicsError> {
        let up = Vec3::Y * (self.settings.step_height + CONTACT_MARGIN * 2.0);
        let rise_hits =
            scene.sweep_group(self.capsule(), self.at(start)?, up, self.filter(), false)?;
        if !rise_hits.is_empty() {
            return Ok(None);
        }
        let mut forward = self.slide(start + up, planar, scene, None)?;
        let down = up.y + self.settings.ground_probe;
        let direction = planar.normalize();
        let Some(landing) = self.step_contact(scene, forward.end, down, direction, None)? else {
            return Ok(None);
        };
        forward.end.y -= (landing.distance - CONTACT_MARGIN).max(0.0);
        let rise = forward.end.y - start.y;
        if rise <= CONTACT_MARGIN
            || landing.point.y - start.y > self.settings.step_height + CONTACT_MARGIN
            || (forward.end - slide.end).dot(direction) <= CONTACT_MARGIN
        {
            return Ok(None);
        }
        Ok(Some((forward, landing)))
    }

    /// A capsule meets a stair's leading edge before its center reaches the tread.
    /// Verify an adjacent walkable top before treating the curved edge as support.
    fn step_contact(
        &self,
        scene: &QueryScene,
        feet: Vec3,
        distance: f32,
        direction: Vec3,
        expected: Option<ColliderKey>,
    ) -> Result<Option<Hit>, PhysicsError> {
        let hits = scene.sweep_group(
            self.capsule(),
            self.at(feet)?,
            -Vec3::Y * distance,
            self.filter(),
            false,
        )?;
        for mut hit in hits {
            if expected.is_some_and(|key| key != hit.collider) || hit.normal.y <= EPSILON {
                continue;
            }
            if hit.normal.y >= self.settings.max_slope.cos() {
                return Ok(Some(hit));
            }
            let origin = hit.point + Vec3::Y * 0.025 + direction * (CONTACT_MARGIN * 4.0);
            if let Some(top) = scene.raycast(origin, Vec3::NEG_Y, 0.045, self.filter())?
                && top.collider == hit.collider
                && top.normal.y >= self.settings.max_slope.cos()
            {
                hit.normal = top.normal;
                hit.point = top.point;
                return Ok(Some(hit));
            }
        }
        Ok(None)
    }

    fn slide(
        &self,
        start: Vec3,
        delta: Vec3,
        scene: &QueryScene,
        exclude: Option<ColliderKey>,
    ) -> Result<Travel, PhysicsError> {
        let mut result = Travel {
            end: start,
            residual: delta,
            ..Default::default()
        };
        let mut filter = self.filter();
        if let Some(key) = exclude {
            filter.exclude_collider = Some(key);
        }
        for _ in 0..self.settings.sweep_limit {
            if result.residual.length_squared() <= EPSILON * EPSILON {
                result.residual = Vec3::ZERO;
                break;
            }
            let hits = scene.sweep_group(
                self.capsule(),
                self.at(result.end)?,
                result.residual,
                filter,
                false,
            )?;
            let mut fraction = safe_fraction(result.residual, &hits);
            if !hits.is_empty() && fraction * result.residual.length() < CONTACT_MARGIN * 0.5 {
                fraction = 0.0;
            }
            let from = result.end;
            result.end += result.residual * fraction;
            if result.end != from {
                result.segments.push((from, result.end));
            }
            let remainder = result.residual * (1.0 - fraction);
            let count = result.planes.len();
            let mut hit_steep = false;
            for hit in hits {
                let mut normal = hit.normal;
                if normal.y < self.settings.max_slope.cos() && normal.y > EPSILON {
                    result.wall = true;
                    hit_steep = true;
                    // A steep wall cannot turn level or ramp-assisted input into ascending motion.
                    if remainder.y >= -EPSILON {
                        normal = Vec3::new(normal.x, 0.0, normal.z).normalize_or_zero();
                    }
                } else if normal.y.abs() <= EPSILON {
                    result.wall = true;
                }
                if normal != Vec3::ZERO && result.planes.iter().all(|p| p.dot(normal) < 0.999) {
                    result.planes.push(normal);
                }
            }
            result.residual = clip(remainder, &result.planes);
            if hit_steep {
                let max_y = remainder.y.max(0.0);
                if result.residual.y > max_y {
                    result.residual.y = max_y;
                }
            }
            if fraction <= EPSILON && count == result.planes.len() {
                break;
            }
        }
        Ok(result)
    }
}

#[derive(Default)]
struct Travel {
    end: Vec3,
    residual: Vec3,
    planes: Vec<Vec3>,
    segments: Vec<(Vec3, Vec3)>,
    wall: bool,
}

fn at(position: Vec3) -> Result<Pose, PhysicsError> {
    Pose::at(position).ok_or(PhysicsError::InvalidInput)
}

fn approach(current: Vec3, target: Vec3, limit: f32) -> Vec3 {
    current + (target - current).clamp_length_max(limit)
}

fn safe_fraction(delta: Vec3, hits: &[Hit]) -> f32 {
    if let Some(distance) = hits.iter().map(|hit| hit.distance).min_by(f32::total_cmp) {
        return ((distance - CONTACT_MARGIN) / delta.length()).clamp(0.0, 1.0);
    }
    1.0
}

fn clip(velocity: Vec3, planes: &[Vec3]) -> Vec3 {
    let legal = |v: Vec3| planes.iter().all(|normal| v.dot(*normal) >= -EPSILON);
    if legal(velocity) {
        return velocity;
    }
    let mut best = Vec3::ZERO;
    for (i, &a) in planes.iter().enumerate() {
        let face = velocity - a * velocity.dot(a).min(0.0);
        if legal(face) && face.distance_squared(velocity) < best.distance_squared(velocity) {
            best = face;
        }
        for &b in &planes[..i] {
            let edge = a.cross(b).normalize_or_zero();
            let line = edge * velocity.dot(edge);
            if legal(line) && line.distance_squared(velocity) < best.distance_squared(velocity) {
                best = line;
            }
        }
    }
    best
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockPolicy {
    Stop,
    Reopen,
}

#[derive(Debug, Clone, Copy)]
pub struct KinematicMove {
    pub pose: Pose,
    pub blocked: bool,
    /// Select the authored open target next tick.
    pub reopen: bool,
}

impl QueryScene {
    /// Move one fixture in the caller's deterministic order before motor ticks.
    /// Other actors can be supplied as scene colliders and riders are checked for clean carry.
    pub fn move_fixture(
        &mut self,
        key: ColliderKey,
        target: Pose,
        riders: &[&Character],
        policy: BlockPolicy,
    ) -> Result<KinematicMove, PhysicsError> {
        let collider = self.get(key).ok_or(PhysicsError::MissingCollider(key))?;
        if collider.mobility != Mobility::Moving || collider.sensor {
            return Err(PhysicsError::InvalidInput);
        }
        let start = collider.pose;
        let delta = target.position() - start.position();
        let filter = QueryFilter::new(Layers::SOLID.union(Layers::ACTOR)).excluding(key.owner);
        let include = |other: ColliderKey| {
            !riders.iter().any(|rider| {
                other.owner == rider.id && rider.support.is_some_and(|s| s.collider == key)
            })
        };
        let translation =
            start.rotation() == target.rotation() || start.rotation() == -target.rotation();
        let mut fraction = if translation {
            let contacts =
                self.sweep_group_where(&collider.shape, start, delta, filter, false, include)?;
            safe_fraction(delta, &contacts)
        } else {
            self.rotation_fraction(&collider.shape, start, target, filter, include)?
        };
        for rider in riders {
            let Some(support) = rider.support.filter(|s| s.collider == key) else {
                continue;
            };
            let proposed = start
                .interpolate(target, fraction)
                .point(support.local_point)
                - support.world_point;
            let carry_hits = self.sweep_group(
                rider.capsule(),
                rider.capsule_pose(),
                proposed,
                QueryFilter {
                    exclude_collider: Some(key),
                    ..rider.filter()
                },
                false,
            )?;
            fraction *= safe_fraction(proposed, &carry_hits);
        }
        let blocked = fraction < 1.0 - EPSILON;
        let pose = start.interpolate(target, fraction);
        self.set_pose(key, pose)?;
        Ok(KinematicMove {
            pose,
            blocked,
            reopen: blocked && policy == BlockPolicy::Reopen,
        })
    }
}

/// Ground travel to the next footstep. Teleports, depenetration and carry are absent
/// from the input segments by construction.
#[derive(Debug)]
pub struct StrideTracker {
    spacing: f32,
    remainder: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct StrideCrossing {
    pub position: Vec3,
    pub surface: SurfaceId,
}

impl StrideTracker {
    pub fn new(spacing: f32) -> Result<Self, PhysicsError> {
        if !spacing.is_finite() || spacing <= CONTACT_MARGIN {
            return Err(PhysicsError::InvalidInput);
        }
        Ok(Self {
            spacing,
            remainder: 0.0,
        })
    }

    pub fn remainder(&self) -> f32 {
        self.remainder
    }

    /// Current stride progress as a fraction in `[0, 1)` so gait changes preserve phase (`logic/03.1`).
    pub fn phase_fraction(&self) -> f32 {
        (self.remainder / self.spacing).clamp(0.0, 1.0)
    }

    /// Resets stride spacing while preserving the current fractional phase.
    pub fn set_spacing_preserving_phase(&mut self, spacing: f32) -> Result<(), PhysicsError> {
        if !spacing.is_finite() || spacing <= CONTACT_MARGIN {
            return Err(PhysicsError::InvalidInput);
        }
        let phase = self.phase_fraction();
        self.spacing = spacing;
        self.remainder = phase * spacing;
        Ok(())
    }

    pub fn reset(&mut self) {
        self.remainder = 0.0;
    }

    pub fn add(&mut self, segment: GroundSegment) -> Vec<StrideCrossing> {
        let length = segment.distance();
        if !length.is_finite() || length <= EPSILON {
            return Vec::new();
        }
        let mut crossings = Vec::new();
        let mut distance = self.spacing - self.remainder;
        while distance <= length + EPSILON {
            crossings.push(StrideCrossing {
                position: segment.from.lerp(segment.to, (distance / length).min(1.0)),
                surface: segment.surface,
            });
            distance += self.spacing;
            if crossings.len() >= 128 {
                break;
            }
        }
        self.remainder = (self.remainder + length).rem_euclid(self.spacing);
        if self.spacing - self.remainder <= EPSILON {
            self.remainder = 0.0;
        }
        crossings
    }
}

/// Request to advance one kinematic fixture (door/lift/platform) inside [`SimultaneousFixtureArbiter`].
#[derive(Debug, Clone)]
pub struct FixtureMoveRequest {
    pub key: ColliderKey,
    pub target: Pose,
    pub policy: BlockPolicy,
}

/// Resolves simultaneous kinematic fixture moves in deterministic `ColliderKey` order
/// against already accepted poses (`logic/02.2`).
#[derive(Debug, Default)]
pub struct SimultaneousFixtureArbiter;

impl SimultaneousFixtureArbiter {
    pub fn resolve(
        scene: &mut QueryScene,
        mut requests: Vec<FixtureMoveRequest>,
        riders: &[&Character],
    ) -> Result<Vec<(ColliderKey, KinematicMove)>, PhysicsError> {
        requests.sort_unstable_by_key(|r| r.key);
        let mut results = Vec::with_capacity(requests.len());
        for req in requests {
            let outcome = scene.move_fixture(req.key, req.target, riders, req.policy)?;
            results.push((req.key, outcome));
        }
        Ok(results)
    }
}

/// Contact-keyed bounded impulse queue allowing characters to push dynamic crates
/// on the next rigid-body step (`logic/02.3`).
#[derive(Debug, Default)]
pub struct BodyImpulseQueue {
    queued: std::collections::BTreeMap<(rg_core::EntityId, ColliderKey), Vec3>,
    max_magnitude: f32,
}

impl BodyImpulseQueue {
    pub fn new(max_magnitude: f32) -> Result<Self, PhysicsError> {
        if !max_magnitude.is_finite() || max_magnitude <= 0.0 {
            return Err(PhysicsError::InvalidInput);
        }
        Ok(Self {
            queued: std::collections::BTreeMap::new(),
            max_magnitude,
        })
    }

    /// Queues a bounded impulse keyed by `(actor, target_collider)` so duplicate contacts merge deterministically.
    pub fn enqueue(
        &mut self,
        actor: rg_core::EntityId,
        target: ColliderKey,
        impulse: Vec3,
    ) -> Result<(), PhysicsError> {
        if !impulse.is_finite() {
            return Err(PhysicsError::InvalidInput);
        }
        let mag = impulse.length();
        let clamped = if mag > self.max_magnitude {
            impulse * (self.max_magnitude / mag)
        } else {
            impulse
        };
        let entry = self.queued.entry((actor, target)).or_insert(Vec3::ZERO);
        *entry = clamped;
        Ok(())
    }

    /// Drains all queued impulses sorted by `(actor, target)`.
    pub fn drain(&mut self) -> Vec<((rg_core::EntityId, ColliderKey), Vec3)> {
        std::mem::take(&mut self.queued).into_iter().collect()
    }
}
