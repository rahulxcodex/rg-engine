//! Plan-vector tests covering docs/logic/01-rendering.md.

use glam::{Vec2, Vec3};
use rg_core::{EntityId, Pose};
use rg_render::{
    AccessibilityOptions, AuthorizedView, Camera, Format, FrameIdentity, HiZBuffer, HudAnchor,
    HudMarker, HudQuad, Material, MaterialId, Mesh, MeshId, Pass, PointLight, Projection,
    RenderAssets, Resource, Sun, ViewContents, Viewport, apply_marker_revocations,
    clamp_resource_bar, compute_transient_lifetimes, select_lights,
};

fn empty_view(epoch: u64, hud: Vec<HudQuad>, lights: Vec<PointLight>) -> ViewContents {
    ViewContents {
        camera: Camera {
            id: EntityId::new(epoch, 1),
            revision: 0,
            pose: Pose::IDENTITY,
            projection: Projection::Perspective {
                vertical_fov: 90.0f32.to_radians(),
                magnification: 1.0,
            },
            near: 0.1,
            far: 100.0,
            aspect_cap: 16.0 / 9.0,
        },
        instances: Vec::new(),
        lights,
        sun: Sun {
            direction: Vec3::new(0.3, 1.0, 0.2),
            intensity: Vec3::ONE,
            shadow_range: 20.0,
        },
        ambient: Vec3::splat(0.2),
        smoke: Vec::new(),
        hud,
        optic: None,
    }
}

#[test]
fn hiz_buffer_invalidates_after_door_opens_and_never_reuses_stale_negative() {
    let mut hiz = HiZBuffer::new(2, 2);
    // Before build, nothing is occluded.
    assert!(!hiz.is_occluded(0, 0, 1, 1, 0.9, 0.01));
    // Closed door writes depth 0.3 across tile.
    hiz.build(&[0.3, 0.3, 0.3, 0.3]).unwrap();
    assert!(hiz.is_occluded(0, 0, 1, 1, 0.5, 0.01));
    // Door opens -> invalidate -> target immediately visible again.
    hiz.invalidate();
    assert!(!hiz.is_occluded(0, 0, 1, 1, 0.5, 0.01));
}

#[test]
fn duplicate_hud_id_rejected_and_marker_revocation_clears_immediately() {
    let quad = |id| HudQuad {
        id,
        layer: 0,
        sibling: 0,
        rect: Viewport {
            x: 0,
            y: 0,
            width: 10,
            height: 10,
        },
        clip: None,
        color: glam::Vec4::ONE,
    };
    let id = FrameIdentity {
        epoch: 1,
        tick: 1,
        audience: 0,
        disclosure_revision: 0,
    };
    assert!(AuthorizedView::publish(id, empty_view(1, vec![quad(7), quad(7)], vec![])).is_err());

    let mut separated = quad(7);
    separated.layer = 1;
    assert!(
        AuthorizedView::publish(id, empty_view(1, vec![quad(7), quad(8), separated], vec![]),)
            .is_err()
    );

    let mut markers = vec![HudMarker {
        id: 1,
        entity: EntityId::new(1, 9),
        grant_revision: 3,
        label: "target".into(),
        high_contrast_shape: "diamond",
        fade_alpha: 0.9,
        direction_arrow: Some(1.2),
        tooltip: Some("seen".into()),
        is_prediction: false,
    }];
    apply_marker_revocations(&mut markers, EntityId::new(1, 9), 4);
    assert!(markers.is_empty());

    assert_eq!(clamp_resource_bar(150.0, 100.0), Some(1.0));
    assert_eq!(clamp_resource_bar(50.0, 0.0), None);
    let acc = AccessibilityOptions {
        reduced_motion: true,
        high_contrast: true,
    };
    assert_eq!(acc.camera_decoration_scale(), 0.0);
}

#[test]
fn orthographic_safe_viewport_and_hud_anchor_nested_clip() {
    let safe = Viewport {
        x: 40,
        y: 20,
        width: 800,
        height: 400,
    };
    let mat = Camera::orthographic_safe_viewport(safe, 1280.0, 720.0, 0.0, 10.0).unwrap();
    assert!(mat.is_finite());

    let anchor = HudAnchor {
        min: Vec2::new(0.5, 0.0),
        max: Vec2::new(1.0, 0.5),
        offset_min: Vec2::ZERO,
        offset_max: Vec2::ZERO,
    };
    let clip = Viewport {
        x: 0,
        y: 0,
        width: 600,
        height: 100,
    };
    let resolved = anchor.resolve(safe, clip).unwrap();
    assert_eq!(
        resolved,
        Viewport {
            x: 440,
            y: 20,
            width: 160,
            height: 80
        }
    );
}

#[test]
fn range_aware_select_lights_keeps_in_range_over_distant_bright_light() {
    let mut lights = Vec::new();
    // 1 bright distant light completely out of range.
    lights.push(PointLight {
        id: EntityId::new(1, 999),
        position: Vec3::new(0.0, 0.0, -5.0),
        intensity: Vec3::splat(1000.0),
        range: 0.5,
        priority: 0,
    });
    // MAX_POINT_LIGHTS moderate lights in range around the eye.
    for i in 0..rg_render::MAX_POINT_LIGHTS {
        lights.push(PointLight {
            id: EntityId::new(1, i as u64 + 1),
            position: Vec3::new((i % 8) as f32 * 0.25, 0.0, -1.0 - (i / 8) as f32 * 0.25),
            intensity: Vec3::splat(10.0),
            range: 10.0,
            priority: 0,
        });
    }
    let selected = select_lights(&lights, Vec3::ZERO);
    assert_eq!(selected.len(), rg_render::MAX_POINT_LIGHTS);
    assert!(selected.iter().all(|l| l.id != EntityId::new(1, 999)));
}

#[test]
fn select_lights_retains_distant_light_when_under_cap() {
    let lights = [
        PointLight {
            id: EntityId::new(1, 1),
            position: Vec3::new(0.0, 1.0, 0.0),
            intensity: Vec3::splat(5.0),
            range: 4.0,
            priority: 0,
        },
        PointLight {
            id: EntityId::new(1, 2),
            position: Vec3::new(0.0, 1.0, -50.0),
            intensity: Vec3::splat(8.0),
            range: 2.0,
            priority: 0,
        },
    ];
    let selected = select_lights(&lights, Vec3::ZERO);
    assert_eq!(selected.len(), 2);
    assert!(selected.iter().any(|l| l.id == EntityId::new(1, 2)));
}

#[test]
fn frame_graph_transient_lifetimes_allow_non_overlapping_aliasing() {
    let depth = Resource {
        key: "depth",
        format: Format::Depth,
    };
    let hdr_a = Resource {
        key: "hdr_a",
        format: Format::LinearHdr,
    };
    let hdr_b = Resource {
        key: "hdr_b",
        format: Format::LinearHdr,
    };
    let out = Resource {
        key: "out",
        format: Format::Output,
    };
    let history = Resource {
        key: "history",
        format: Format::LinearHdr,
    };

    static DEPTH_W: [Resource; 1] = [Resource {
        key: "depth",
        format: Format::Depth,
    }];
    static HDR_A_W: [Resource; 1] = [Resource {
        key: "hdr_a",
        format: Format::LinearHdr,
    }];
    static HDR_A_R: [Resource; 1] = [Resource {
        key: "hdr_a",
        format: Format::LinearHdr,
    }];
    static HDR_B_W: [Resource; 1] = [Resource {
        key: "hdr_b",
        format: Format::LinearHdr,
    }];
    static HIST_R: [Resource; 2] = [
        Resource {
            key: "hdr_b",
            format: Format::LinearHdr,
        },
        Resource {
            key: "history",
            format: Format::LinearHdr,
        },
    ];
    static OUT_W: [Resource; 1] = [Resource {
        key: "out",
        format: Format::Output,
    }];
    let _ = (depth, hdr_a, hdr_b, out);

    let passes = [
        Pass {
            key: "0_zpre",
            reads: &[],
            writes: &DEPTH_W,
        },
        Pass {
            key: "1_opaque",
            reads: &DEPTH_W,
            writes: &HDR_A_W,
        },
        Pass {
            key: "2_temp",
            reads: &HDR_A_R,
            writes: &HDR_B_W,
        },
        Pass {
            key: "3_post",
            reads: &HIST_R,
            writes: &OUT_W,
        },
    ];
    let lts = compute_transient_lifetimes(&[history], &passes).unwrap();
    assert!(!lts.iter().any(|l| l.key == "history"));
    let _ = (
        Mesh::unit_cube(),
        Material::default(),
        RenderAssets::default(),
        MeshId(0),
        MaterialId(0),
    );
    let lt_a = lts.iter().find(|l| l.key == "hdr_a").unwrap();
    let lt_b = lts.iter().find(|l| l.key == "hdr_b").unwrap();
    // hdr_a ends at pass 2 and hdr_b starts at pass 2, so they overlap on pass 2.
    assert!(!lt_a.can_alias_with(lt_b));
}
