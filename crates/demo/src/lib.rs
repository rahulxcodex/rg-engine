//! Original reference room and deterministic headless fixture.
use glam::{Quat, Vec2, Vec3};
use rg_core::{EntityId, EventId, FixedClock, Pose, SystemId, TICK_SECONDS};
use rg_physics::{
    BlockPolicy, CONTACT_MARGIN, Character, ColliderKey, ColliderShape, Layers, Mobility,
    MotionIntent, MotorSettings, OverlapEvent, OverlapPhase, PhysicsError, QueryFilter,
    QueryHistory, QueryScene, SceneCollider, SensorTracker, SurfaceId,
};
use rg_world::scene::{Object, ObjectId, Scene};
use rg_world::script::{FlagId, Node, Script, ScriptRunner, Trigger};
use std::time::Duration;

/// Bounded edge counts shared by the desktop and WebAssembly frame loops.
/// Each simulation tick consumes at most one press per action.
#[derive(Default)]
pub struct PendingPresses([u8; 3]);

impl PendingPresses {
    /// Accumulate jump, door and lift counts between simulation ticks.
    pub fn enqueue(&mut self, counts: [u8; 3]) {
        for (pending, count) in self.0.iter_mut().zip(counts) {
            *pending = pending.saturating_add(count);
        }
    }

    /// Drain one simulation tick in jump, door, lift order.
    pub fn take_tick(&mut self) -> [bool; 3] {
        let pressed = self.0.map(|count| count > 0);
        self.0 = self.0.map(|count| count.saturating_sub(1));
        pressed
    }

    /// Discard pending input on pause or focus loss.
    pub fn clear(&mut self) {
        self.0 = [0; 3];
    }
}

mod bot;
pub use bot::bot_replay;

#[cfg(feature = "graphics")]
pub mod presentation;
#[cfg(all(feature = "graphics", target_arch = "wasm32"))]
mod web;

const ACTOR: ColliderKey = key(1);
const DOOR: ColliderKey = key(2);
const CEILING_Y: f32 = 5.45;
// Stop below the ceiling instead of attempting a blocked sweep every open tick.
const DOOR_OPEN_Y: f32 = CEILING_Y - DOOR_HALF_HEIGHT - 2.0 * CONTACT_MARGIN;
const DOOR_HALF_HEIGHT: f32 = 1.36;
// Keep the closed door beyond the sweep margin so the floor cannot trigger reopening.
const DOOR_CLOSED_Y: f32 = DOOR_HALF_HEIGHT + 2.0 * CONTACT_MARGIN;
const LIFT: ColliderKey = key(3);
#[cfg(feature = "dynamics")]
const CRATE: ColliderKey = key(4);
const SENSOR: ColliderKey = key(5);
const CHECKPOINT_FLAG: FlagId = FlagId(1);

const fn key(serial: u64) -> ColliderKey {
    ColliderKey::new(EntityId::new(1, serial), 0)
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Input {
    pub movement: Vec2,
    pub yaw: f32,
    pub pitch: f32,
    pub crouch: bool,
    pub sprint: bool,
    pub jump: bool,
    pub toggle_door: bool,
    pub toggle_lift: bool,
}

#[derive(Debug, Clone, Copy)]
struct Block {
    serial: u64,
    center: Vec3,
    size: Vec3,
    rotation: Quat,
    surface: u16,
    #[cfg_attr(not(feature = "graphics"), allow(dead_code))]
    material: u32,
    solid: bool,
}

fn block(
    serial: u64,
    center: [f32; 3],
    size: [f32; 3],
    surface: u16,
    material: u32,
    solid: bool,
) -> Block {
    Block {
        serial,
        center: Vec3::from_array(center),
        size: Vec3::from_array(size),
        rotation: Quat::IDENTITY,
        surface,
        material,
        solid,
    }
}

fn room_blocks() -> &'static [Block] {
    static BLOCKS: std::sync::OnceLock<Vec<Block>> = std::sync::OnceLock::new();
    BLOCKS.get_or_init(build_room_blocks)
}

fn build_room_blocks() -> Vec<Block> {
    let mut blocks = vec![
        block(10, [0.0, -0.15, 1.25], [10.0, 0.3, 6.5], 1, 1, true),
        block(11, [0.0, -0.15, -5.25], [10.0, 0.3, 6.5], 2, 2, true),
        block(12, [-5.05, 2.75, -2.0], [0.2, 5.5, 13.0], 1, 3, true),
        block(13, [5.05, 2.75, -2.0], [0.2, 5.5, 13.0], 1, 3, true),
        block(14, [0.0, 2.75, -8.55], [10.0, 5.5, 0.2], 1, 3, true),
        block(15, [0.0, 2.75, 4.55], [10.0, 5.5, 0.2], 1, 3, true),
        block(
            16,
            [0.0, CEILING_Y + 0.1, -2.0],
            [10.0, 0.2, 13.0],
            1,
            2,
            true,
        ),
        block(17, [-3.12, 2.75, -2.0], [3.76, 5.5, 0.34], 1, 3, true),
        block(18, [3.12, 2.75, -2.0], [3.76, 5.5, 0.34], 1, 3, true),
        block(19, [0.0, 0.65, -7.25], [1.55, 1.3, 0.65], 2, 4, true),
        block(20, [0.0, 1.7, -7.34], [1.12, 0.68, 0.22], 2, 7, false),
        block(21, [-3.2, 0.1, 0.15], [1.6, 0.2, 0.75], 2, 4, true),
        block(22, [-3.2, 0.2, -0.58], [1.6, 0.4, 0.75], 2, 4, true),
        block(23, [-3.2, 0.3, -1.29], [1.6, 0.6, 0.75], 2, 4, true),
        block(24, [2.8, 0.56, 1.7], [1.7, 0.12, 2.8], 2, 4, true),
        block(25, [3.25, 1.5, -6.75], [2.4, 0.15, 1.8], 2, 4, true),
        block(26, [-3.35, 1.55, -7.35], [1.5, 2.2, 0.06], 2, 9, false),
        block(27, [0.0, 3.24, -1.76], [2.7, 0.19, 0.09], 2, 4, false),
        block(28, [0.0, 3.23, -1.70], [1.0, 0.064, 0.02], 2, 7, false),
    ];
    if let Some(ramp) = blocks.iter_mut().find(|b| b.serial == 24) {
        ramp.rotation = Quat::from_rotation_x(25_f32.to_radians());
    }
    for i in 0..10 {
        let x = -4.5 + i as f32;
        for z in [1.4, -5.3] {
            let serial = 100 + blocks.len() as u64;
            blocks.push(block(
                serial,
                [x, 0.002, z],
                [0.012, 0.004, 6.0],
                0,
                5,
                false,
            ));
        }
    }
    for (index, z) in [2.8, 0.25, -4.5, -7.0].into_iter().enumerate() {
        for side in [-1.0f32, 1.0] {
            let serial = 200 + blocks.len() as u64;
            blocks.push(block(
                serial,
                [4.925 * side, 1.6, z],
                [0.032, 2.7, 2.0],
                0,
                4,
                false,
            ));
            blocks.push(block(
                serial + 1,
                [4.90 * side, 2.64, z],
                [0.02, 0.046, 1.35],
                0,
                if index < 2 { 7 } else { 8 },
                false,
            ));
        }
    }
    for side in [-1.0f32, 1.0] {
        let serial = 400 + blocks.len() as u64;
        blocks.push(block(
            serial,
            [side * 1.28, 1.58, -1.74],
            [0.16, 3.2, 0.20],
            0,
            4,
            false,
        ));
        blocks.push(block(
            serial + 1,
            [side * 1.29, 1.60, -1.63],
            [0.048, 2.30, 0.024],
            0,
            8,
            false,
        ));
        blocks.push(block(
            serial + 2,
            [side * 0.74, 0.006, -0.20],
            [0.045, 0.009, 2.0],
            0,
            8,
            false,
        ));
    }
    blocks
}

fn block_pose(block: Block) -> Pose {
    Pose::new(block.center, block.rotation).unwrap()
}

#[derive(Debug, Clone, Copy)]
pub struct RoomFrame {
    pub tick: u64,
    pub feet: Vec3,
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub door: Pose,
    pub lift: Pose,
    #[cfg(feature = "dynamics")]
    pub crate_pose: Pose,
    pub checkpoint: bool,
}

pub struct Room {
    pub scene: QueryScene,
    pub character: Character,
    tick: u64,
    door_open: bool,
    lift_up: bool,
    sensors: SensorTracker,
    world: Scene,
    checkpoint_rule: ScriptRunner,
    history: QueryHistory,
    last: RoomFrame,
    previous: RoomFrame,
    walking: f32,
    events: Vec<OverlapEvent>,
    #[cfg(feature = "dynamics")]
    dynamics: rg_physics::Dynamics,
}

impl Room {
    pub fn new() -> Result<Self, PhysicsError> {
        let blocks = room_blocks();
        let mut statics = Vec::new();
        for &b in blocks.iter().filter(|b| b.solid) {
            let shape = ColliderShape::cuboid(b.size * 0.5)?;
            statics.push((
                key(b.serial),
                SceneCollider::solid(shape, block_pose(b), SurfaceId(b.surface)),
            ));
        }
        let door = pose(Vec3::new(0.0, DOOR_CLOSED_Y, -2.0));
        let lift = pose(Vec3::new(3.25, 0.10, -5.05));
        for (key, half, pose, surface) in [
            (DOOR, Vec3::new(1.23, DOOR_HALF_HEIGHT, 0.09), door, 2),
            (LIFT, Vec3::new(1.20, 0.1, 0.82), lift, 2),
        ] {
            let mut collider =
                SceneCollider::solid(ColliderShape::cuboid(half)?, pose, SurfaceId(surface));
            collider.mobility = Mobility::Moving;
            statics.push((key, collider));
        }
        let sensor_object = ObjectId(SENSOR.owner.serial);
        let world = Scene::stage(
            SENSOR.owner.epoch,
            [
                Object {
                    id: ObjectId(0),
                    parent: None,
                    local_pose: pose(Vec3::new(0.0, 0.0, -3.1)),
                    enabled: true,
                },
                Object {
                    id: sensor_object,
                    parent: Some(ObjectId(0)),
                    local_pose: pose(Vec3::new(0.0, 0.95, 0.0)),
                    enabled: true,
                },
            ],
        )
        .map_err(|_| PhysicsError::InvalidInput)?;
        let sensor_pose = world
            .get(SENSOR.owner)
            .ok_or(PhysicsError::MissingCollider(SENSOR))?
            .world_pose();
        let checkpoint_rule = ScriptRunner::new(
            Script::new(
                0,
                vec![
                    Node::SetFlag {
                        flag: CHECKPOINT_FLAG,
                        value: true,
                        next: 1,
                    },
                    Node::End,
                ],
            )
            .map_err(|_| PhysicsError::InvalidInput)?,
        );
        statics.push((
            SENSOR,
            SceneCollider {
                shape: ColliderShape::cuboid(Vec3::new(1.12, 0.95, 0.26))?,
                pose: sensor_pose,
                layers: Layers::SENSOR,
                mask: Layers::ACTOR,
                surface: SurfaceId(0),
                mobility: Mobility::Static,
                sensor: true,
            },
        ));
        let mut scene = QueryScene::from_colliders(statics)?;
        let character = Character::spawn(
            ACTOR.owner,
            Vec3::new(0.0, 0.01, 3.4),
            MotorSettings::default(),
            &scene,
        )?;
        publish_actor(&mut scene, &character)?;
        let mut sensors = SensorTracker::default();
        sensors.set_continuous(SENSOR, true);
        sensors.update(&scene)?;
        let mut history = QueryHistory::new(12);
        history.record(0, &scene)?;
        #[cfg(feature = "dynamics")]
        let (dynamics, crate_pose) = {
            let crate_pose = pose(Vec3::new(-2.45, 2.0, -5.8));
            let mut dynamics = rg_physics::Dynamics::new(-9.81 * Vec3::Y)?;
            dynamics.spawn(
                &mut scene,
                CRATE,
                SceneCollider::solid(
                    ColliderShape::cuboid(Vec3::splat(0.42))?,
                    crate_pose,
                    SurfaceId(2),
                ),
                12.0,
                rg_physics::BodyMaterial::default(),
                true,
            )?;
            (dynamics, crate_pose)
        };
        let frame = RoomFrame {
            tick: 0,
            feet: character.feet(),
            eye: character.eye(&scene)?,
            yaw: 0.0,
            pitch: 0.0,
            door,
            lift,
            checkpoint: false,
            #[cfg(feature = "dynamics")]
            crate_pose,
        };
        Ok(Self {
            scene,
            character,
            tick: 0,
            door_open: false,
            lift_up: false,
            sensors,
            world,
            checkpoint_rule,
            history,
            last: frame,
            previous: frame,
            walking: 0.0,
            events: Vec::new(),
            #[cfg(feature = "dynamics")]
            dynamics,
        })
    }

    pub fn tick(&mut self, input: Input) -> Result<(), PhysicsError> {
        if !input.movement.is_finite()
            || !input.movement.length_squared().is_finite()
            || !input.yaw.is_finite()
            || !input.pitch.is_finite()
        {
            return Err(PhysicsError::InvalidInput);
        }
        let next = self.tick.checked_add(1).ok_or(PhysicsError::InvalidInput)?;
        self.door_open ^= input.toggle_door;
        self.lift_up ^= input.toggle_lift;
        let door_goal = if self.door_open {
            DOOR_OPEN_Y
        } else {
            DOOR_CLOSED_Y
        };
        let lift_goal = if self.lift_up { 1.40 } else { 0.10 };
        let target_door = move_y(self.last.door, door_goal, 3.0);
        let target_lift = move_y(self.last.lift, lift_goal, 1.2);
        let door =
            self.scene
                .move_fixture(DOOR, target_door, &[&self.character], BlockPolicy::Reopen)?;
        if door.reopen && !self.door_open {
            self.door_open = true;
        }
        let lift =
            self.scene
                .move_fixture(LIFT, target_lift, &[&self.character], BlockPolicy::Stop)?;
        #[cfg(feature = "dynamics")]
        self.dynamics.tick(&mut self.scene)?;
        let report = self.character.tick(
            &self.scene,
            MotionIntent {
                movement: input.movement,
                yaw: input.yaw,
                crouch: input.crouch,
                sprint: input.sprint,
                sprint_allowed: true,
                jump_pressed: input.jump,
            },
        )?;
        self.walking += report.walking_distance();
        publish_actor(&mut self.scene, &self.character)?;
        self.events = self.sensors.update(&self.scene)?;
        let crossed = self.events.iter().any(|event| {
            event.pair.sensor == SENSOR.owner
                && event.pair.other == ACTOR.owner
                && event.phase == OverlapPhase::Enter
        });
        let trigger = crossed.then_some(Trigger {
            owner: SENSOR.owner,
            fact: EventId {
                epoch: self.world.epoch(),
                tick: next,
                system: SystemId::Physics,
                order: 0,
            },
        });
        let dispatch = self
            .checkpoint_rule
            .advance(next, &self.world, trigger.as_slice())
            .map_err(|_| PhysicsError::InvalidInput)?;
        let checkpoint = self.last.checkpoint
            || dispatch.requests.iter().any(|request| {
                request.trigger.owner == SENSOR.owner
                    && request.flag == CHECKPOINT_FLAG
                    && request.value
            });
        self.history.record(next, &self.scene)?;
        self.previous = self.last;
        self.last = RoomFrame {
            tick: next,
            feet: self.character.feet(),
            eye: self.character.eye(&self.scene)?,
            yaw: input.yaw,
            pitch: input.pitch.clamp(-1.52, 1.52),
            door: door.pose,
            lift: lift.pose,
            checkpoint,
            #[cfg(feature = "dynamics")]
            crate_pose: self
                .dynamics
                .state(CRATE)
                .ok_or(PhysicsError::MissingCollider(CRATE))?
                .pose,
        };
        self.tick = next;
        Ok(())
    }

    pub fn frames(&self) -> (RoomFrame, RoomFrame) {
        (self.previous, self.last)
    }
    pub fn history(&self) -> &QueryHistory {
        &self.history
    }
    pub fn walking_distance(&self) -> f32 {
        self.walking
    }
    pub fn events(&self) -> &[OverlapEvent] {
        &self.events
    }

    pub fn aim(&self) -> Result<Option<rg_physics::Hit>, PhysicsError> {
        self.scene.raycast(
            self.last.eye,
            look(self.last.yaw, self.last.pitch) * Vec3::NEG_Z,
            60.0,
            QueryFilter::new(Layers::COVER.union(Layers::HURT)).excluding(ACTOR.owner),
        )
    }
}

fn publish_actor(scene: &mut QueryScene, actor: &Character) -> Result<(), PhysicsError> {
    let prism = actor.capsule_pose();
    if let Some(current) = scene.get(ACTOR) {
        let resize = (current.shape.bounds_height(current.pose)? - actor.height()).abs() > 1e-4;
        if resize {
            scene.update_shape(ACTOR, actor.capsule().clone())?;
        }
        return scene.set_pose(ACTOR, prism);
    }
    scene.insert(
        ACTOR,
        SceneCollider {
            shape: actor.capsule().clone(),
            pose: prism,
            layers: Layers::ACTOR.union(Layers::HURT),
            mask: Layers::ALL,
            surface: SurfaceId(0),
            mobility: Mobility::Moving,
            sensor: false,
        },
    )
}

fn pose(position: Vec3) -> Pose {
    Pose::at(position).unwrap()
}

fn move_y(start: Pose, goal: f32, speed: f32) -> Pose {
    let offset = (goal - start.position().y).clamp(-speed * TICK_SECONDS, speed * TICK_SECONDS);
    pose(start.position() + Vec3::Y * offset)
}

pub fn look(yaw: f32, pitch: f32) -> Quat {
    Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Replay {
    pub tick: u64,
    pub feet: Vec3,
    pub walking_distance: f32,
    pub checkpoint: bool,
}

pub fn replay(render_rate: u32) -> Result<Replay, PhysicsError> {
    run_replay(render_rate, |room| {
        Ok(Input {
            movement: Vec2::Y,
            toggle_door: room.tick == 145,
            ..Default::default()
        })
    })
}

fn run_replay(
    render_rate: u32,
    mut input: impl FnMut(&Room) -> Result<Input, PhysicsError>,
) -> Result<Replay, PhysicsError> {
    // The fixed clock runs at most four ticks per redraw. Limit synthetic
    // frames to one per nanosecond and avoid overflowing frame arithmetic.
    if !(15..=1_000_000_000).contains(&render_rate) {
        return Err(PhysicsError::InvalidInput);
    }
    let mut room = Room::new()?;
    let mut clock = FixedClock::default();
    for frame in 0..u64::from(render_rate) * 6 {
        let time = |frame: u64| (frame * 1_000_000_000).div_ceil(u64::from(render_rate));
        let frame = clock.advance(Duration::from_nanos(time(frame + 1) - time(frame)));
        for _ in 0..frame.ticks {
            room.tick(input(&room)?)?;
        }
    }
    Ok(Replay {
        tick: room.tick,
        feet: room.character.feet(),
        walking_distance: room.walking_distance(),
        checkpoint: room.last.checkpoint,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bursts_survive_zero_tick_frames_and_clear_on_pause() {
        let mut pending = PendingPresses::default();
        pending.enqueue([1, 1, 0]);
        pending.enqueue([0, 1, 1]);
        assert_eq!(pending.take_tick(), [true, true, true]);
        assert_eq!(pending.take_tick(), [false, true, false]);
        assert_eq!(pending.take_tick(), [false; 3]);
        pending.enqueue([255; 3]);
        pending.enqueue([1; 3]);
        assert_eq!(pending.take_tick(), [true; 3]);
        pending.clear();
        assert_eq!(pending.take_tick(), [false; 3]);
    }

    #[test]
    fn replay_rejects_impossible_rates_and_covers_fractional_periods() {
        for rate in [0, 14, u32::MAX] {
            assert!(replay(rate).is_err());
        }
        let reference = replay(60).unwrap();
        for rate in [15, 59, 144] {
            assert_eq!(replay(rate).unwrap(), reference);
        }
    }

    #[test]
    fn opening_the_door_exposes_the_same_center_ray() {
        let mut room = Room::new().unwrap();
        let closed = room.aim().unwrap().unwrap();
        assert_eq!(closed.collider, DOOR);
        for tick in 0..62 {
            room.tick(Input {
                toggle_door: tick == 0,
                ..Default::default()
            })
            .unwrap();
        }
        assert_eq!(room.frames().1.door.position().y, DOOR_OPEN_Y);
        let open = room.aim().unwrap().unwrap();
        assert_ne!(open.collider, DOOR);
        assert!(open.distance > closed.distance + 4.0);
        assert_eq!(room.walking_distance(), 0.0);
    }

    #[test]
    fn the_door_can_close_without_hitting_the_floor() {
        for close_tick in [1, 62] {
            let mut room = Room::new().unwrap();
            for tick in 0..(close_tick + 62) {
                room.tick(Input {
                    toggle_door: tick == 0 || tick == close_tick,
                    ..Default::default()
                })
                .unwrap();
            }
            assert_eq!(room.aim().unwrap().unwrap().collider, DOOR);
            assert!(!room.door_open);
        }
    }

    #[test]
    fn bot_investigates_and_crosses_the_physics_sensor() {
        let baseline = bot_replay(60).unwrap();
        assert_eq!(baseline.tick, 360);
        assert!(baseline.checkpoint);
        assert!((-4.5..=-4.2).contains(&baseline.feet.z));
        assert_eq!(baseline, bot_replay(30).unwrap());
        assert_eq!(baseline, bot_replay(120).unwrap());
    }

    #[test]
    fn room_clears_door_and_crosses_checkpoint_at_every_cadence() {
        let baseline = replay(60).unwrap();
        assert_eq!(baseline.tick, 360);
        assert!(baseline.checkpoint);
        assert!(baseline.feet.z < -5.0);
        assert_eq!(baseline, replay(30).unwrap());
        assert_eq!(baseline, replay(120).unwrap());
    }
}
