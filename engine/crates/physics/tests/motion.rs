use glam::{Quat, Vec2, Vec3};
use rg_core::{EntityId, Pose};
use rg_physics::*;

fn key(n: u64, part: u16) -> ColliderKey {
    ColliderKey::new(EntityId::new(3, n), part)
}
fn at(v: Vec3) -> Pose {
    Pose::at(v).unwrap()
}
fn solid(center: Vec3, half: Vec3) -> SceneCollider {
    SceneCollider::solid(
        ColliderShape::cuboid(half).unwrap(),
        at(center),
        SurfaceId(1),
    )
}
fn base() -> QueryScene {
    QueryScene::from_colliders([(
        key(1, 0),
        solid(Vec3::new(0.0, -0.5, 0.0), Vec3::new(15.0, 0.5, 15.0)),
    )])
    .unwrap()
}
fn actor(scene: &QueryScene, feet: Vec3) -> Character {
    Character::spawn(key(99, 0).owner, feet, MotorSettings::default(), scene).unwrap()
}
fn walk() -> MotionIntent {
    MotionIntent {
        movement: Vec2::Y,
        ..Default::default()
    }
}

#[test]
fn spawn_at_floor_contact_has_support_before_first_move() {
    for size in [10.0, 15.0] {
        let scene = QueryScene::from_colliders([(
            key(1, 0),
            solid(Vec3::new(0.0, -0.5, 0.0), Vec3::new(size, 0.5, size)),
        )])
        .unwrap();
        let mut player = actor(&scene, Vec3::ZERO);
        assert!(player.support().is_some());
        for _ in 0..60 {
            assert!(player.tick(&scene, walk()).unwrap().walking_distance() > 0.0);
        }
        assert!(player.feet().z < -2.0);
        let suspended = actor(&scene, Vec3::Y);
        assert_eq!(suspended.feet(), Vec3::Y);
        assert!(suspended.support().is_none());
    }
}

#[test]
fn doorway_clips_real_stride_and_holds_position() {
    let mut scene = base();
    let mut player = actor(&scene, Vec3::new(0.0, 0.005, 3.0));
    for _ in 0..30 {
        player.tick(&scene, walk()).unwrap();
    }
    let z = player.feet().z;
    scene
        .insert(
            key(2, 0),
            solid(Vec3::new(0.0, 1.0, z - 0.371), Vec3::new(3.0, 1.0, 0.05)),
        )
        .unwrap();
    let first = player.tick(&scene, walk()).unwrap();
    assert!(
        (first.walking_distance() - 0.02).abs() < 0.0005,
        "{first:?}"
    );
    let hold = player.tick(&scene, walk()).unwrap();
    assert!(hold.walking_distance() < 0.0001, "{hold:?}");
}

#[test]
fn lift_carry_is_not_walking_and_ceiling_blocks_the_fixture() {
    let mut scene = base();
    let lift = key(2, 0);
    let mut fixture = solid(Vec3::new(0.0, 0.1, 0.0), Vec3::new(2.0, 0.1, 2.0));
    fixture.mobility = Mobility::Moving;
    scene.insert(lift, fixture).unwrap();
    let mut player = actor(&scene, Vec3::new(0.0, 0.21, 0.0));
    for i in 1..=20 {
        let outcome = scene
            .move_fixture(
                lift,
                at(Vec3::new(0.0, 0.1 + i as f32 * 0.1, 0.0)),
                &[&player],
                BlockPolicy::Stop,
            )
            .unwrap();
        assert!(!outcome.blocked, "step {i}");
        let carried = player.tick(&scene, MotionIntent::default()).unwrap();
        assert!((carried.carried.y - 0.1).abs() < 1e-4);
        assert_eq!(carried.walking_distance(), 0.0);
    }
    assert!((player.feet().y - 2.201).abs() < 0.003);
    scene
        .insert(
            key(3, 0),
            solid(Vec3::new(0.0, 4.35, 0.0), Vec3::new(2.0, 0.25, 2.0)),
        )
        .unwrap();
    let outcome = scene
        .move_fixture(
            lift,
            at(Vec3::new(0.0, 2.4, 0.0)),
            &[&player],
            BlockPolicy::Stop,
        )
        .unwrap();
    assert!(outcome.blocked);
    player.tick(&scene, MotionIntent::default()).unwrap();
    assert!(player.feet().y + player.height() <= 4.101);
}

#[test]
fn step_accepts_open_headroom_but_standing_requires_clearance() {
    let mut scene = base();
    scene
        .insert(
            key(2, 0),
            solid(Vec3::new(0.0, 0.145, -1.0), Vec3::new(2.0, 0.145, 0.6)),
        )
        .unwrap();
    let mut player = actor(&scene, Vec3::new(0.0, 0.001, 0.3));
    for _ in 0..30 {
        player.tick(&scene, walk()).unwrap();
    }
    assert!(player.feet().y > 0.28, "{:?}", player.feet());
    let mut player = actor(&scene, Vec3::new(0.0, 0.001, 0.3));
    scene
        .insert(
            key(3, 0),
            solid(Vec3::new(0.0, 2.14, -0.73), Vec3::new(2.0, 0.24, 0.7)),
        )
        .unwrap();
    for _ in 0..30 {
        player.tick(&scene, walk()).unwrap();
    }
    assert!(player.feet().y < 0.02, "{:?}", player.feet());
    for _ in 0..32 {
        player
            .tick(
                &scene,
                MotionIntent {
                    crouch: true,
                    ..walk()
                },
            )
            .unwrap();
    }
    player.tick(&scene, MotionIntent::default()).unwrap();
    assert_eq!(player.stance(), Stance::Crouched);
    assert!(player.feet().y > 0.28);
}

#[test]
fn jump_reaches_discrete_apex_and_reports_landing() {
    let scene = base();
    let mut player = actor(&scene, Vec3::ZERO);
    let start = player.feet().y;
    let result = player
        .tick(
            &scene,
            MotionIntent {
                jump_pressed: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(result.jumped);
    let mut apex = player.feet().y;
    let mut landed = 0;
    for _ in 0..100 {
        let step = player.tick(&scene, MotionIntent::default()).unwrap();
        apex = apex.max(player.feet().y);
        landed += usize::from(step.landing_speed.is_some());
    }
    assert!(
        (apex - start - MotorSettings::default().jump_height).abs() < 0.004,
        "{apex}"
    );
    assert_eq!(landed, 1);
}

#[test]
fn sweep_and_history_resolve_thin_cover_before_hurt_proxy() {
    let hurt = key(1, 0);
    let cover = key(2, 0);
    let mut h = solid(Vec3::new(0.0, 1.0, -2.0), Vec3::new(2.0, 2.0, 0.005));
    h.layers = Layers::HURT;
    let mut c = h.clone();
    c.layers = Layers::SOLID.union(Layers::COVER);
    let mut scene = QueryScene::from_colliders([(hurt, h), (cover, c)]).unwrap();
    let filter = QueryFilter::new(Layers::COVER.union(Layers::HURT));
    let start = Vec3::Y;
    let hit = scene
        .raycast(start, Vec3::NEG_Z, 20.0, filter)
        .unwrap()
        .unwrap();
    assert_eq!(hit.collider, cover);
    let hit = scene
        .sweep(
            &ColliderShape::ball(0.08).unwrap(),
            at(start),
            Vec3::NEG_Z * 25.0,
            filter,
        )
        .unwrap()
        .unwrap();
    assert_eq!(hit.collider, cover);
    assert!((hit.distance - 1.915).abs() < 0.002);
    let mut history = QueryHistory::new(2);
    history.record(6, &scene).unwrap();
    scene.remove(cover);
    history.record(7, &scene).unwrap();
    assert_eq!(
        history
            .at(6)
            .unwrap()
            .raycast(start, Vec3::NEG_Z, 20.0, filter)
            .unwrap()
            .unwrap()
            .collider,
        cover
    );
    assert_eq!(
        history
            .at(7)
            .unwrap()
            .raycast(start, Vec3::NEG_Z, 20.0, filter)
            .unwrap()
            .unwrap()
            .collider,
        hurt
    );
    history.record(8, &scene).unwrap();
    assert!(history.at(6).is_none());
    assert!(history.record(8, &scene).is_err());
}

#[test]
fn static_mesh_and_rotating_fixture_use_geometry_queries() {
    let mut scene = QueryScene::default();
    let mesh = ColliderShape::triangle_mesh(
        &[
            Vec3::new(-3.0, 0.0, 0.0),
            Vec3::new(3.0, 0.0, 0.0),
            Vec3::new(0.0, 3.0, 0.0),
        ],
        vec![[0, 1, 2]],
    )
    .unwrap();
    scene
        .insert(
            key(1, 0),
            SceneCollider::solid(mesh, Pose::IDENTITY, SurfaceId(5)),
        )
        .unwrap();
    let hit = scene
        .raycast(
            Vec3::new(0.0, 1.0, 3.0),
            Vec3::NEG_Z,
            8.0,
            QueryFilter::new(Layers::SIGHT),
        )
        .unwrap()
        .unwrap();
    assert_eq!(hit.surface, SurfaceId(5));
    assert_eq!(hit.distance, 3.0);
    let ball = ColliderShape::ball(0.1).unwrap();
    let hit = scene
        .sweep(
            &ball,
            at(Vec3::new(0.0, 1.0, 3.0)),
            Vec3::NEG_Z * 7.0,
            QueryFilter::new(Layers::SOLID),
        )
        .unwrap()
        .unwrap();
    assert!((hit.distance - 2.9).abs() < 0.002);
    scene.remove(key(1, 0));
    let mut door = solid(Vec3::Y, Vec3::new(1.2, 0.4, 0.03));
    door.mobility = Mobility::Moving;
    scene.insert(key(2, 0), door).unwrap();
    scene
        .insert(
            key(3, 0),
            solid(Vec3::new(0.65, 1.0, -0.66), Vec3::splat(0.07)),
        )
        .unwrap();
    let finish = Pose::new(Vec3::Y, Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)).unwrap();
    let result = scene
        .move_fixture(key(2, 0), finish, &[], BlockPolicy::Reopen)
        .unwrap();
    assert!(result.blocked && result.reopen, "{result:?}");
}

#[test]
fn sensor_deduplicates_children_and_reports_continuous_crossings() {
    let sensor = key(1, 0);
    let child_a = key(2, 0);
    let child_b = key(2, 1);
    let mut trigger = solid(Vec3::ZERO, Vec3::splat(0.5));
    trigger.layers = Layers::SENSOR;
    trigger.sensor = true;
    let cargo = solid(Vec3::ZERO, Vec3::splat(0.1));
    let mut scene = QueryScene::from_colliders([
        (sensor, trigger),
        (child_a, cargo.clone()),
        (child_b, cargo),
    ])
    .unwrap();
    let mut tracker = SensorTracker::default();
    tracker.set_continuous(sensor, true);
    assert_eq!(
        tracker
            .update(&scene)
            .unwrap()
            .iter()
            .map(|e| e.phase)
            .collect::<Vec<_>>(),
        [OverlapPhase::Enter]
    );
    scene.remove(child_b);
    assert_eq!(tracker.update(&scene).unwrap()[0].phase, OverlapPhase::Stay);
    scene.set_pose(child_a, at(-4.0 * Vec3::X)).unwrap();
    assert_eq!(tracker.update(&scene).unwrap()[0].phase, OverlapPhase::Exit);
    scene.set_pose(child_a, at(4.0 * Vec3::X)).unwrap();
    let crossing = tracker.update(&scene).unwrap();
    assert_eq!(
        crossing.iter().map(|e| e.phase).collect::<Vec<_>>(),
        [OverlapPhase::Enter, OverlapPhase::Exit]
    );
    assert!(crossing[0].time < crossing[1].time);
}

#[cfg(feature = "dynamics")]
#[test]
fn rigid_body_sleeps_wakes_and_consumes_force_once() {
    let mut scene = base();
    let body = key(2, 0);
    let mut dynamics = Dynamics::new(-9.81 * Vec3::Y).unwrap();
    dynamics
        .spawn(
            &mut scene,
            body,
            solid(Vec3::new(0.0, 1.2, 0.0), Vec3::splat(0.2)),
            2.0,
            BodyMaterial::default(),
            true,
        )
        .unwrap();
    for _ in 0..300 {
        dynamics.tick(&mut scene).unwrap();
    }
    let settled = dynamics.state(body).unwrap();
    assert!(settled.sleeping, "{settled:?}");
    assert!(settled.pose.position().y > 0.19);
    scene.remove(key(1, 0));
    dynamics.tick(&mut scene).unwrap();
    assert!(!dynamics.state(body).unwrap().sleeping);
    dynamics
        .add_force(body, Vec3::X * 120.0, Vec3::ZERO)
        .unwrap();
    dynamics.tick(&mut scene).unwrap();
    let first = dynamics.state(body).unwrap().linear_velocity.x;
    dynamics.tick(&mut scene).unwrap();
    let second = dynamics.state(body).unwrap().linear_velocity.x;
    assert!(
        (first - 1.0).abs() < 0.02 && (second - first).abs() < 1e-4,
        "{first} {second}"
    );
}

#[test]
fn strides_use_only_published_ground_segments() {
    let mut tracker = StrideTracker::new(1.0).unwrap();
    let segment = |from, to| GroundSegment {
        from: Vec3::X * from,
        to: Vec3::X * to,
        surface: SurfaceId(7),
    };
    assert!(tracker.add(segment(0.0, 0.98)).is_empty());
    let crossings = tracker.add(segment(0.98, 1.0));
    assert_eq!(crossings.len(), 1);
    assert_eq!(crossings[0].surface, SurfaceId(7));
    assert_eq!(tracker.remainder(), 0.0);
}

#[test]
fn cosmetic_cloth_keeps_pins_and_link_length() {
    let mut cloth = CosmeticCloth::new(
        vec![Vec3::Y * 2.0, Vec3::Y],
        vec![0],
        vec![ClothLink {
            a: 0,
            b: 1,
            length: 1.0,
        }],
        ClothSettings {
            gravity: Vec3::NEG_Y * 9.81,
            damping: 0.92,
            point_radius: 0.03,
            solver_iterations: 4,
        },
    )
    .unwrap();
    let scene = base();
    for _ in 0..30 {
        cloth
            .tick(&[Vec3::Y * 2.0], &scene, QueryFilter::new(Layers::SOLID))
            .unwrap();
    }
    assert_eq!(cloth.locations()[0], Vec3::Y * 2.0);
    assert!((cloth.locations()[1].distance(cloth.locations()[0]) - 1.0).abs() < 1e-5);
    cloth.reset(&[Vec3::Y * 6.0, Vec3::Y * 5.0]).unwrap();
    assert_eq!(cloth.locations()[1], Vec3::Y * 5.0);
}

#[test]
fn history_sampling_respects_continuity_and_tick_boundaries() {
    let collider = key(1, 0);
    let mut scene =
        QueryScene::from_colliders([(collider, solid(-Vec3::Z, Vec3::splat(0.2)))]).unwrap();
    let mut history = QueryHistory::new(3);
    history.record(4, &scene).unwrap();
    scene.set_pose(collider, at(-5.0 * Vec3::Z)).unwrap();
    history.record(5, &scene).unwrap();
    let sample = |alpha, continuous| {
        history
            .sample(4, alpha, |_| continuous)
            .unwrap()
            .unwrap()
            .get(collider)
            .unwrap()
            .pose
            .position()
            .z
    };
    assert_eq!(sample(0.5, true), -3.0);
    assert_eq!(sample(0.5, false), -1.0);
    assert_eq!(sample(1.0, false), -5.0);
    assert!(history.sample(5, 0.5, |_| true).unwrap().is_none());
    assert_eq!(scene.get(collider).unwrap().pose.position().z, -5.0);
}
