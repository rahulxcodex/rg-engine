//! Plan-vector tests covering docs/logic/02-physics.md.

use glam::{Quat, Vec2, Vec3};
use rg_core::{AcousticOccluder, EntityId, Pose, SurfaceId, TICK_HZ};
use rg_physics::{
    BlockPolicy, BodyImpulseQueue, Character, ColliderKey, ColliderShape, FixtureMoveRequest,
    GroundSegment, Layers, Mobility, MotionIntent, MotorSettings, QueryFilter, QueryScene,
    QuerySceneAcousticOccluder, SceneCollider, SensorTracker, SimultaneousFixtureArbiter,
    StrideTracker, interaction_reach_clear,
};

const FLOOR: SurfaceId = SurfaceId(1);
const WALL: SurfaceId = SurfaceId(2);

fn solid_box(
    serial: u64,
    pos: Vec3,
    half: Vec3,
    mobility: Mobility,
    surface: SurfaceId,
) -> (ColliderKey, SceneCollider) {
    let key = ColliderKey::new(EntityId::new(1, serial), 0);
    let mut col = SceneCollider::solid(
        ColliderShape::cuboid(half).unwrap(),
        Pose::at(pos).unwrap(),
        surface,
    );
    col.mobility = mobility;
    (key, col)
}

#[test]
fn steep_slope_cannot_be_climbed_by_horizontal_push() {
    let mut scene = QueryScene::from_colliders([solid_box(
        1,
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(20.0, 0.5, 20.0),
        Mobility::Static,
        FLOOR,
    )])
    .unwrap();
    let key = ColliderKey::new(EntityId::new(1, 2), 0);
    let col = SceneCollider::solid(
        ColliderShape::cuboid(Vec3::new(3.0, 0.1, 4.0)).unwrap(),
        Pose::new(
            Vec3::new(0.0, 1.0, -2.5),
            Quat::from_rotation_x(65.0f32.to_radians()),
        )
        .unwrap(),
        WALL,
    );
    scene.insert(key, col).unwrap();

    let mut actor = Character::spawn(
        EntityId::new(1, 10),
        Vec3::new(0.0, 0.005, 0.5),
        MotorSettings::default(),
        &scene,
    )
    .unwrap();
    let start_y = actor.feet().y;
    for _ in 0..60 {
        actor
            .tick(
                &scene,
                MotionIntent {
                    movement: Vec2::Y,
                    sprint: true,
                    sprint_allowed: true,
                    ..Default::default()
                },
            )
            .unwrap();
    }
    assert!(
        actor.feet().y <= start_y + 0.05,
        "actor climbed steep slope to y={}",
        actor.feet().y
    );
}

#[test]
fn ledge_departure_has_no_takeoff_impulse() {
    let scene = QueryScene::from_colliders([solid_box(
        1,
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(2.0, 0.5, 2.0),
        Mobility::Static,
        FLOOR,
    )])
    .unwrap();
    let mut actor = Character::spawn(
        EntityId::new(1, 10),
        Vec3::new(0.0, 0.005, -1.6),
        MotorSettings::default(),
        &scene,
    )
    .unwrap();
    let mut max_vy = 0.0f32;
    let mut went_airborne = false;
    for _ in 0..30 {
        let rep = actor
            .tick(
                &scene,
                MotionIntent {
                    movement: Vec2::Y,
                    ..Default::default()
                },
            )
            .unwrap();
        if actor.support().is_none() {
            went_airborne = true;
            max_vy = max_vy.max(actor.velocity().y);
            assert!(!rep.jumped);
        }
    }
    assert!(went_airborne);
    assert!(
        max_vy <= 1e-4,
        "expected no takeoff impulse, got vy={max_vy}"
    );
}

#[test]
fn thin_wall_catches_fast_projectile_identically_across_30_60_120_fps() {
    let scene = QueryScene::from_colliders([solid_box(
        1,
        Vec3::new(0.0, 1.0, -5.0),
        Vec3::new(4.0, 4.0, 0.02),
        Mobility::Static,
        WALL,
    )])
    .unwrap();
    let run = |_render_fps: u32| -> Option<u64> {
        let speed_per_tick = 180.0 / TICK_HZ as f32;
        let mut z = 0.0f32;
        for tick in 0..10u64 {
            let from = Vec3::new(0.0, 1.0, z);
            if scene
                .raycast(
                    from,
                    Vec3::NEG_Z,
                    speed_per_tick,
                    QueryFilter::new(Layers::COVER),
                )
                .unwrap()
                .is_some()
            {
                return Some(tick);
            }
            z -= speed_per_tick;
        }
        None
    };
    let t30 = run(30);
    assert_eq!(t30, Some(1));
    assert_eq!(run(60), t30);
    assert_eq!(run(120), t30);
}

#[test]
fn acoustic_occluder_reach_arbiter_impulse_queue_and_sensor_unload() {
    let (wall, wall_col) = solid_box(
        1,
        Vec3::new(0.0, 1.0, -2.0),
        Vec3::new(2.0, 2.0, 0.1),
        Mobility::Moving,
        WALL,
    );
    let mut scene = QueryScene::from_colliders([(wall, wall_col)]).unwrap();
    let occluder = QuerySceneAcousticOccluder::new(&scene, QueryFilter::new(Layers::COVER), 10.0)
        .with_surface_loss(WALL, 15.0);
    let res = occluder.trace_occlusion_loss_db(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 1.0, -4.0));
    assert!(!res.budget_exhausted);
    assert!((res.loss_db - 15.0).abs() < 1e-4);

    assert!(
        !interaction_reach_clear(
            &scene,
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::NEG_Z,
            Vec3::new(0.0, 1.0, -3.0),
            4.0,
            0.5,
            QueryFilter::new(Layers::COVER),
        )
        .unwrap()
    );

    let moves = SimultaneousFixtureArbiter::resolve(
        &mut scene,
        vec![FixtureMoveRequest {
            key: wall,
            target: Pose::at(Vec3::new(3.0, 1.0, -2.0)).unwrap(),
            policy: BlockPolicy::Stop,
        }],
        &[],
    )
    .unwrap();
    assert_eq!(moves.len(), 1);
    assert!(!moves[0].1.blocked);

    assert!(
        interaction_reach_clear(
            &scene,
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::NEG_Z,
            Vec3::new(0.0, 1.0, -3.0),
            4.0,
            0.5,
            QueryFilter::new(Layers::COVER),
        )
        .unwrap()
    );

    let mut impulses = BodyImpulseQueue::new(10.0).unwrap();
    impulses
        .enqueue(EntityId::new(1, 5), wall, Vec3::new(100.0, 0.0, 0.0))
        .unwrap();
    let drained = impulses.drain();
    assert_eq!(drained.len(), 1);
    assert!((drained[0].1.length() - 10.0).abs() < 1e-4);

    let mut tracker = StrideTracker::new(1.0).unwrap();
    tracker.add(GroundSegment {
        from: Vec3::ZERO,
        to: Vec3::new(0.5, 0.0, 0.0),
        surface: FLOOR,
    });
    assert!((tracker.phase_fraction() - 0.5).abs() < 1e-4);
    tracker.set_spacing_preserving_phase(2.0).unwrap();
    assert!((tracker.remainder() - 1.0).abs() < 1e-4);

    let mut sensors = SensorTracker::default();
    let old_owner = EntityId::new(1, 50);
    let sensor_key = ColliderKey::new(old_owner, 0);
    let mut scol = SceneCollider::solid(
        ColliderShape::cuboid(Vec3::ONE).unwrap(),
        Pose::IDENTITY,
        FLOOR,
    );
    scol.sensor = true;
    scol.layers = Layers::SENSOR;
    scol.mask = Layers::ACTOR;
    scene.insert(sensor_key, scol).unwrap();
    let _ = sensors.update(&scene).unwrap();
    sensors.unload_entity(old_owner);
    scene.remove(sensor_key).unwrap();
    assert!(sensors.update(&scene).unwrap().is_empty());
}
