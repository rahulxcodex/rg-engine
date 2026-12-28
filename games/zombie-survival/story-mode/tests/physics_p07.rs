//! Phase 07 verification tests (items 085–094).

use second_bell::systems::physics_p07::{
    Aabb, BreakableObject, BuoyantBody, CharacterBody, ClothSim, ColliderProxy, DT_S, FireGrid,
    GRAVITY_MPS2, ManipulableItem, ManipulationState, PhysicsMaterial, RigidBody, Trap, TrapState,
    Vec3, VegetationPatch, sweep_sphere,
};

#[test]
fn p07_085_collision_100_probes_and_no_tunneling() {
    let wall = ColliderProxy {
        id: 1,
        aabb: Aabb::new(Vec3::new(5.0, 0.0, -5.0), Vec3::new(5.05, 4.0, 5.0)), // thin 5 cm wall
        material: PhysicsMaterial::Concrete,
        enabled: true,
    };
    let mut errors = Vec::with_capacity(100);
    for i in 0..100 {
        let z = -4.0 + (i as f64) * 0.08;
        let hit = sweep_sphere(
            &[wall],
            Vec3::new(0.0, 1.5, z),
            Vec3::new(20.0, 1.5, z),
            0.1,
        )
        .expect("fast mover must not tunnel through 5 cm wall");
        // Expected sphere center X at contact is wall.min.x - radius = 4.9.
        errors.push((hit.point.x - 4.9).abs());
    }
    errors.sort_by(|a, b| a.total_cmp(b));
    let p95 = errors[94];
    assert!(p95 <= 0.03, "p95 surface error {p95} m exceeded 3 cm");
}

#[test]
fn p07_086_rigid_body_drop_and_slide_within_5_pct() {
    // Analytic drop: h = 0.5 * g * t^2
    let mut box_drop = RigidBody::new(
        1,
        Vec3::new(0.0, 10.0, 0.0),
        Vec3::new(0.2, 0.2, 0.2),
        PhysicsMaterial::Steel,
    );
    let ticks = 60; // 1.0 s
    for _ in 0..ticks {
        box_drop.step(0.0, PhysicsMaterial::Concrete);
    }
    let expected_fall = 0.5 * GRAVITY_MPS2 * (ticks as f64 * DT_S).powi(2);
    let actual_fall = 10.0 - box_drop.position.y;
    let err_pct = (actual_fall - expected_fall).abs() / expected_fall;
    assert!(err_pct <= 0.05, "drop error {err_pct} > 5%");

    // Analytic slide: d = v0^2 / (2 * mu * g)
    let mut sled = RigidBody::new(
        2,
        Vec3::new(0.0, 0.2, 0.0),
        Vec3::new(0.2, 0.2, 0.2),
        PhysicsMaterial::Wood,
    );
    let v0 = 6.0;
    sled.velocity.x = v0;
    let mu = (PhysicsMaterial::Wood.friction() * PhysicsMaterial::Concrete.friction()).sqrt();
    for _ in 0..300 {
        sled.step(0.0, PhysicsMaterial::Concrete);
    }
    let expected_slide = (v0 * v0) / (2.0 * mu * GRAVITY_MPS2);
    let err_slide = (sled.position.x - expected_slide).abs() / expected_slide;
    assert!(err_slide <= 0.05, "slide error {err_slide} > 5%");
    assert!(sled.sleeping, "resting body must enter sleep state");
}

#[test]
fn p07_087_character_corner_impacts_settle_within_3_cm() {
    let corner = [
        ColliderProxy {
            id: 1,
            aabb: Aabb::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(2.0, 3.0, 4.0)),
            material: PhysicsMaterial::Concrete,
            enabled: true,
        },
        ColliderProxy {
            id: 2,
            aabb: Aabb::new(Vec3::new(-2.0, 0.0, 1.0), Vec3::new(2.0, 3.0, 2.0)),
            material: PhysicsMaterial::Concrete,
            enabled: true,
        },
    ];
    for trial in 0..30 {
        let mut ch = CharacterBody::new(Vec3::new(0.0, 0.0, 0.0), 0.35, 1.8);
        let speed = 6.0 + (trial as f64) * 0.25;
        ch.apply_knockback(Vec3::new(speed, 0.0, speed), 15);
        for _ in 0..90 {
            ch.step(0.0, &corner);
        }
        let pen = ch.max_penetration(&corner);
        assert!(pen <= 0.03, "trial {trial} penetration {pen} > 3 cm");
    }
}

#[test]
fn p07_088_breakables_threshold_and_single_break() {
    let mut pane = BreakableObject::new("clinic_win_1", PhysicsMaterial::Glass, 40.0, 12);
    assert!(!pane.apply_damage(15.0));
    assert!(!pane.broken);
    assert!(pane.collider_active);

    assert!(!pane.apply_damage(20.0)); // 35 < 40
    assert!(!pane.broken);

    assert!(pane.apply_damage(10.0)); // 45 >= 40 -> breaks once
    assert!(pane.broken);
    assert!(!pane.collider_active);
    assert!(pane.debris_count <= 12 && pane.debris_count > 0);

    // Subsequent hits must not re-break.
    assert!(!pane.apply_damage(100.0));
}

#[test]
fn p07_089_cloth_60s_wind_sweep_stable_and_bounded() {
    let mut cloth = ClothSim::new_curtain(6, 6, 0.15, Vec3::new(0.0, 2.0, 0.0));
    let body = Vec3::new(0.35, 1.4, 0.0);
    let radius = 0.28;
    for t in 0..3600 {
        let gust = (t as f64 * 0.05).sin() * 2.5 + 3.0;
        cloth.step(Vec3::new(0.5, 0.0, gust), body, radius, false);
    }
    assert!(
        cloth.is_finite_and_bounded(10.0),
        "cloth exploded during 60s wind sweep"
    );
    assert!(
        cloth.max_body_clip(body, radius) <= 0.02,
        "cloth clipped body beyond 2 cm"
    );
}

#[test]
fn p07_090_fire_ten_seeded_burns_deterministic_and_firebreak_holds() {
    let run = |seed: u64| {
        let mut g = FireGrid::new(6, 3, 25.0);
        for y in 0..3 {
            g.set_firebreak(3, y);
        }
        g.ignite(0, 1);
        for _ in 0..240 {
            g.step(seed);
        }
        // Cells beyond the firebreak (x >= 4) must never burn.
        for y in 0..3 {
            for x in 4..6 {
                let c = g.cells[y * 6 + x];
                assert!(
                    !c.burning && !c.burned_out,
                    "fire crossed firebreak at ({x},{y})"
                );
            }
        }
        g.spread_order
    };
    let baseline = run(42);
    for _ in 0..9 {
        assert_eq!(run(42), baseline, "fire spread order diverged on same seed");
    }
}

#[test]
fn p07_091_water_buoyancy_equilibrium_and_single_splash() {
    let water_y = 2.0;
    let mut crate_body = BuoyantBody::new(4.0, 1.0, 500.0);
    for _ in 0..600 {
        crate_body.step(water_y);
    }
    let eq = crate_body.equilibrium_y(water_y);
    assert!(
        (crate_body.y - eq).abs() <= 0.05,
        "float height {} vs eq {} exceeded 5 cm",
        crate_body.y,
        eq
    );
    assert_eq!(
        crate_body.splash_count, 1,
        "expected exactly one splash on entry"
    );
}

#[test]
fn p07_092_vegetation_20_crossings_respond_and_recover() {
    let mut patch = VegetationPatch::new(Vec3::new(0.0, 0.0, 0.0), 1.0);
    for c in 0..20u64 {
        patch.step(c * 100, Vec3::new(0.0, 0.0, 0.0));
        assert!(
            patch.bend > 0.5,
            "vegetation must bend immediately on contact"
        );
        for t in 1..=90 {
            patch.step(c * 100 + t, Vec3::new(5.0, 0.0, 0.0));
        }
        assert_eq!(patch.bend, 0.0, "bend must fully decay to rest");
        assert_eq!(patch.footprint, 0.0, "footprint must fully decay to rest");
    }
}

#[test]
fn p07_093_manipulation_50_releases_atomic_and_no_wall_throw() {
    let wall = [ColliderProxy {
        id: 7,
        aabb: Aabb::new(Vec3::new(0.5, 0.0, -2.0), Vec3::new(0.7, 3.0, 2.0)),
        material: PhysicsMaterial::Concrete,
        enabled: true,
    }];
    let mut manip = ManipulationState::new(2.5, 25.0);
    manip.items.insert(
        10,
        ManipulableItem {
            id: 10,
            position: Vec3::new(0.2, 1.0, 0.0),
            velocity: Vec3::ZERO,
            mass_kg: 8.0,
            held: false,
        },
    );
    for _ in 0..50 {
        let p = Vec3::new(0.1, 1.0, 0.0);
        assert!(manip.pickup(10, p));
        assert!(!manip.pickup(10, p), "must not double-pickup");
        let released = manip.release(p, Vec3::new(1.0, 0.0, 0.0), 12.0, &wall);
        assert_eq!(released, Some(10));
        assert_eq!(manip.held_id, None);
        assert!(
            manip.items[&10].position.x <= 0.5,
            "item threw through wall"
        );
        manip.items.get_mut(&10).unwrap().position = Vec3::new(0.2, 1.0, 0.0);
    }
    assert_eq!(manip.items.len(), 1, "item count must remain invariant");
}

#[test]
fn p07_094_traps_armed_disarmed_reset_persist_before_effect() {
    let mut trap = Trap::new("wire_1");
    assert_eq!(trap.state, TrapState::Armed);
    assert!(trap.trigger());
    assert_eq!(trap.state, TrapState::Triggered);
    assert!(!trap.trigger(), "triggered trap must be one-shot");
    assert_eq!(trap.fire_count, 1);

    trap.reset();
    assert!(trap.disarm());
    assert!(!trap.trigger(), "disarmed trap must not fire");
    assert_eq!(trap.fire_count, 1);

    let json = serde_json::to_string(&trap).unwrap();
    let restored: Trap = serde_json::from_str(&json).unwrap();
    assert_eq!(restored, trap);
}
