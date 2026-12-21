use glam::{Quat, Vec2, Vec3};
use rg_core::{Aabb, EntityId, Pose};
use rg_render::*;

fn camera() -> Camera {
    Camera {
        id: EntityId::new(1, 1),
        revision: 0,
        pose: Pose::new(Vec3::new(1.0, 2.0, 3.0), Quat::from_rotation_y(0.25)).unwrap(),
        projection: Projection::Perspective {
            vertical_fov: 90_f32.to_radians(),
            magnification: 1.0,
        },
        near: 0.1,
        far: 100.0,
        aspect_cap: 2.0,
    }
}

#[test]
fn lens_preserves_the_aim_ray_at_every_tested_aspect() {
    let original = camera();
    let (eye, direction) = original.center_ray();
    for (width, height) in [(1280, 720), (2600, 800), (360, 640)] {
        for magnification in [1.0, 2.0, 4.0, 8.0] {
            let zoom = Camera {
                projection: Projection::Perspective {
                    vertical_fov: 90_f32.to_radians(),
                    magnification,
                },
                ..original
            };
            let frame = zoom.frame(width, height).unwrap();
            let pin = frame.view_projection.project_point3(eye + 15.0 * direction);
            assert!(Vec2::new(pin.x, pin.y).length() < 1e-5);
            assert!(frame.viewport.width <= height * 2);
            let near = frame.view_projection.project_point3(eye + 0.1 * direction);
            let far = frame
                .view_projection
                .project_point3(eye + 100.0 * direction);
            assert!(near.z.abs() < 1e-4 && (far.z - 1.0).abs() < 1e-5);
        }
    }
}

#[test]
fn frustum_retains_near_intersections() {
    let mut original = camera();
    original.pose = Pose::IDENTITY;
    let frame = original.frame(1280, 720).unwrap();
    let aabb = |z: f32| {
        Aabb::new(
            Vec3::new(-0.05, -0.05, z - 0.09),
            Vec3::new(0.05, 0.05, z + 0.09),
        )
        .unwrap()
    };
    assert!(frame.frustum().intersects(aabb(-0.1)));
    assert!(!frame.frustum().intersects(aabb(1.0)));
}

#[test]
fn graph_rejects_cycles_missing_and_incompatible_producers() {
    const A: Resource = Resource {
        key: "a",
        format: Format::Output,
    };
    const B: Resource = Resource {
        key: "b",
        format: Format::Output,
    };
    const DEPTH_A: Resource = Resource {
        key: "a",
        format: Format::Depth,
    };
    let first = Pass {
        key: "first",
        reads: &[A],
        writes: &[B],
    };
    let second = Pass {
        key: "second",
        reads: &[B],
        writes: &[A],
    };
    assert!(order_passes(&[], &[second, first]).is_err());
    assert!(order_passes(&[], &[first]).is_err());
    assert!(order_passes(&[DEPTH_A], &[first]).is_err());
    assert_eq!(order_passes(&[A], &[first]).unwrap(), ["first"]);
}

#[test]
fn camera_request_expires_at_the_end_tick() {
    let active = camera();
    let script = Camera {
        id: EntityId::new(1, 2),
        ..active
    };
    let entries = [
        CameraRequest {
            camera: active,
            priority: 0,
            expires_after: None,
        },
        CameraRequest {
            camera: script,
            priority: 1,
            expires_after: Some(15),
        },
    ];
    assert_eq!(choose_camera(&entries, 14).unwrap().id, script.id);
    assert_eq!(choose_camera(&entries, 15).unwrap().id, active.id);
}
