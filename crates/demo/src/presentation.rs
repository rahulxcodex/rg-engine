use crate::{RoomFrame, look, room_blocks};
use glam::{Vec2, Vec3, Vec4};
use rg_core::{EntityId, Obscurant, Pose};
use rg_render::{
    AlphaMode, AuthorizedView, Camera, FrameIdentity, HudQuad, Instance, Lens, Material,
    MaterialId, Mesh, MeshId, PointLight, Projection, RenderAssets, RenderError, Sun, Texture,
    ViewContents, Viewport,
};

const BOX: MeshId = MeshId(1);

pub fn room_assets() -> Result<RenderAssets, RenderError> {
    let mut assets = RenderAssets::default();
    assets.insert_mesh(BOX, Mesh::unit_cube())?;
    for (id, rgb, roughness, metallic) in [
        (1, [0.22, 0.29, 0.31], 0.83, 0.32),
        (2, [0.11, 0.18, 0.21], 0.68, 0.43),
        (3, [0.33, 0.41, 0.43], 0.72, 0.24),
        (4, [0.115, 0.18, 0.20], 0.53, 0.62),
        (5, [0.041, 0.065, 0.075], 0.56, 0.40),
        (6, [0.30, 0.18, 0.105], 0.56, 0.60),
        (7, [0.12, 0.43, 0.44], 0.39, 0.15),
        (8, [0.63, 0.29, 0.06], 0.51, 0.38),
        (9, [0.09, 0.28, 0.30], 0.24, 0.12),
    ] {
        let base = if id == 9 { 0.36 } else { 1.0 };
        let (base_map, normal_map) = if matches!(id, 1 | 2 | 3 | 6) {
            let (albedo, normals) = panel_maps(id)?;
            (Some(albedo), Some(normals))
        } else {
            (None, None)
        };
        let emissive = match id {
            7 => Vec3::new(0.25, 1.7, 1.9),
            8 => Vec3::new(1.85, 0.47, 0.035),
            _ => Vec3::ZERO,
        };
        assets.insert_material(
            MaterialId(id),
            Material {
                base_color: Vec3::from_array(rgb).extend(base),
                roughness,
                metallic,
                base_map,
                normal_map,
                emissive,
                alpha: if id == 9 {
                    AlphaMode::Blend
                } else {
                    AlphaMode::Opaque
                },
                ..Default::default()
            },
        )?;
    }
    Ok(assets)
}

// Bake the sheet edges, fasteners and edge darkening once, outside the render loop.
// The floor, wall and shutter have different aspect ratios on the unit cube.
fn panel_maps(material: u32) -> Result<(Texture, Texture), RenderError> {
    let (cols, rows) = match material {
        1 | 2 => (8, 6),
        3 => (3, 4),
        _ => (2, 3),
    };
    let width = cols * 128;
    let height = rows * 128;
    let mut base = Vec::with_capacity((width * height * 4) as usize);
    let mut normals = Vec::with_capacity(base.capacity());
    for y in 0..height {
        for x in 0..width {
            let u = x % 128;
            let v = y % 128;
            let dx = u.min(127 - u);
            let dy = v.min(127 - v);
            let edge = dx.min(dy);
            let bolt = (dx as i32 - 9).pow(2) + (dy as i32 - 9).pow(2);
            let grain = ((x * 37 + y * 73) ^ (x * y * 13)) % 9;
            let tint = (x / 128 * 17 + y / 128 * 7) % 13;
            let mut c = match (edge, bolt) {
                (0..=1, _) | (_, 0..=8) => 100,
                (2..=3, _) | (_, 9..=14) => 254,
                _ => 228 + grain + tint,
            };
            if material == 3 {
                // Recessed kick plate and ventilation slots on the lower wall.
                let h = height - y;
                if h < 100 {
                    c = c * 2 / 3;
                    if (30..68).contains(&h) && dx > 20 && u % 8 < 4 {
                        c /= 2;
                    }
                }
                c = c * (72 + h.min(28)) / 100;
            }
            if material == 6 && (26..47).contains(&(height - y)) && (x + y) % 32 < 16 {
                c /= 3;
            }
            let rim = if (2..=4).contains(&edge) { 50 } else { 0 };
            let nx = if dx == edge {
                if u < 64 { 128 - rim } else { 128 + rim }
            } else {
                128
            };
            let ny = if dy == edge {
                if v < 64 { 128 - rim } else { 128 + rim }
            } else {
                128
            };
            base.extend([c as u8, c as u8, c as u8, 255]);
            normals.extend([nx, ny, 255, 255]);
        }
    }
    Ok((
        Texture::new(width, height, base)?,
        Texture::new(width, height, normals)?,
    ))
}

fn instance(serial: u64, transform: Pose, scale: Vec3, material: u32) -> Instance {
    Instance {
        id: EntityId::new(1, serial),
        discontinuity: 0,
        transform,
        scale,
        mesh: BOX,
        lods: Vec::new(),
        material: MaterialId(material),
        cast_shadow: !matches!(material, 5 | 7 | 8 | 9),
        blend_layer: 0,
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ViewOptions {
    pub zoom: bool,
    pub optic: bool,
    pub smoke: bool,
    pub immediate_look: Option<Vec2>,
}

pub fn room_view(
    frame: RoomFrame,
    width: u32,
    height: u32,
    options: ViewOptions,
) -> Result<AuthorizedView, RenderError> {
    // Each redraw needs both interpolants. Build the fixed scenery only once.
    static SCENERY: std::sync::OnceLock<Vec<Instance>> = std::sync::OnceLock::new();
    let scenery = SCENERY.get_or_init(|| {
        let mut instances: Vec<_> = room_blocks()
            .iter()
            // Panel maps supply the floor joints.
            .filter(|block| block.material != 5)
            .map(|&block| {
                instance(
                    block.serial,
                    super::block_pose(block),
                    block.size,
                    block.material,
                )
            })
            .collect();
        for (i, z) in [2.75, -0.52, -4.5, -7.02].into_iter().enumerate() {
            instances.push(instance(
                600 + i as u64,
                Pose::at(Vec3::new(0.0, 5.33, z)).unwrap(),
                Vec3::new(3.15, 0.11, 0.18),
                if i < 2 { 7 } else { 8 },
            ));
        }
        // Flush tread markers and recessed light housings are visual details only.
        for (i, z) in [0.15, -0.58, -1.29].into_iter().enumerate() {
            instances.push(instance(
                610 + i as u64,
                Pose::at(Vec3::new(-3.2, 0.2 * (i + 1) as f32 - 0.034, z + 0.378)).unwrap(),
                Vec3::new(1.34, 0.018, 0.006),
                7,
            ));
        }
        for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
            for (j, (width, depth, material)) in
                [(0.26, 0.09, 5), (0.066, 0.105, if i == 0 { 7 } else { 8 })]
                    .into_iter()
                    .enumerate()
            {
                instances.push(instance(
                    620 + (i * 2 + j) as u64,
                    Pose::at(Vec3::new(side * 3.1, 2.58, -1.83 + depth * 0.5)).unwrap(),
                    Vec3::new(width, if j == 0 { 2.6 } else { 2.25 }, depth),
                    material,
                ));
            }
        }
        instances
    });
    let mut instances = Vec::with_capacity(scenery.len() + 15);
    instances.extend_from_slice(scenery);
    instances.extend([
        instance(2, frame.door, Vec3::new(2.46, 2.72, 0.18), 6),
        instance(3, frame.lift, Vec3::new(2.40, 0.20, 1.64), 6),
    ]);
    // A pair of moving jamb lights shows actual clearance even when the
    // door reverses. Static end stops retain the original guide strips.
    let gap = frame.door.position().y - super::DOOR_CLOSED_Y;
    let travel = super::DOOR_OPEN_Y - super::DOOR_CLOSED_Y;
    if gap > 0.0 && gap < travel {
        for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
            instances.push(instance(
                520 + i as u64,
                Pose::at(Vec3::new(side * 1.29, gap + 0.12, -1.60)).unwrap(),
                Vec3::new(0.14, 0.08, 0.025),
                7,
            ));
        }
    }
    for (i, sign) in [-1.0f32, 1.0].into_iter().enumerate() {
        instances.push(instance(
            510 + i as u64,
            Pose::at(frame.door.point(Vec3::new(sign * 0.93, 0.04, 0.117))).unwrap(),
            Vec3::new(0.058, 0.38, 0.025),
            8,
        ));
    }
    #[cfg(feature = "dynamics")]
    instances.push(instance(4, frame.crate_pose, Vec3::splat(0.84), 6));
    let angles = options
        .immediate_look
        .unwrap_or(Vec2::new(frame.yaw, frame.pitch));
    let camera = Camera {
        id: EntityId::new(1, 900),
        revision: 0,
        pose: Pose::new(frame.eye, look(angles.x, angles.y))
            .ok_or(RenderError::Invalid("camera pose"))?,
        near: 0.045,
        far: 70.0,
        aspect_cap: 2.0,
        projection: Projection::Perspective {
            vertical_fov: 68_f32.to_radians(),
            magnification: if options.zoom && !options.optic {
                2.0
            } else {
                1.0
            },
        },
    };
    let center = Vec2::new(width as f32, height as f32) * 0.5;
    let x = width / 2;
    let y = height / 2;
    let bright = if frame.checkpoint {
        Vec4::new(0.47, 1.0, 0.72, 0.91)
    } else {
        Vec4::new(0.78, 0.93, 0.93, 0.86)
    };
    let hud = [(-7, 0, 5, 1), (3, 0, 5, 1), (0, -7, 1, 5), (0, 3, 1, 5)]
        .into_iter()
        .enumerate()
        .map(|(i, (dx, dy, width, height))| HudQuad {
            id: i as u64,
            layer: 0,
            sibling: i as u32,
            rect: Viewport {
                x: x.saturating_add_signed(dx),
                y: y.saturating_add_signed(dy),
                width,
                height,
            },
            clip: None,
            color: bright,
        })
        .collect();
    let optic = (options.zoom && options.optic && height > 0 && width > 0).then_some(Lens {
        center,
        radius: width.min(height) as f32 * 0.25,
        magnification: 3.0,
    });
    let lights = [
        ([0.0, 3.9, 2.7], [20.0, 34.0, 40.0], 9.0),
        ([-2.3, 2.8, -0.95], [4.0, 11.0, 14.0], 7.0),
        ([2.3, 2.4, -0.9], [16.0, 7.5, 2.8], 6.5),
        ([0.0, 3.6, -5.0], [33.0, 16.0, 5.0], 9.0),
        ([0.0, 1.95, -7.05], [5.0, 10.0, 12.0], 5.5),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (position, intensity, range))| PointLight {
        id: EntityId::new(1, 700 + i as u64),
        position: Vec3::from_array(position),
        intensity: Vec3::from_array(intensity),
        priority: 0,
        range,
    })
    .collect();
    let smoke = if options.smoke {
        vec![Obscurant::sphere(Vec3::new(0.0, 1.34, -4.3), 1.35, 1.65).unwrap()]
    } else {
        Vec::new()
    };
    AuthorizedView::publish(
        FrameIdentity {
            tick: frame.tick,
            epoch: 1,
            audience: 0,
            disclosure_revision: 0,
        },
        ViewContents {
            camera,
            instances,
            lights,
            sun: Sun {
                direction: Vec3::new(-0.42, 0.85, 0.26),
                intensity: Vec3::new(0.9, 1.02, 1.18),
                shadow_range: 13.0,
            },
            ambient: Vec3::new(0.23, 0.26, 0.32),
            smoke,
            hud,
            optic,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Input, Room};

    #[test]
    fn clearance_lights_track_motion_and_invalid_look_is_rejected() {
        let mut room = Room::new().unwrap();
        let view = |frame| room_view(frame, 640, 360, ViewOptions::default()).unwrap();
        let closed = view(room.frames().1);
        room.tick(Input {
            toggle_door: true,
            ..Default::default()
        })
        .unwrap();
        let moving = view(room.frames().1);
        assert_eq!(
            moving.contents().instances.len(),
            closed.contents().instances.len() + 2
        );
        let bad = ViewOptions {
            immediate_look: Some(Vec2::NAN),
            ..Default::default()
        };
        assert!(room_view(room.frames().1, 640, 360, bad).is_err());
        room.tick(Input {
            toggle_door: true,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(
            view(room.frames().1).contents().instances.len(),
            closed.contents().instances.len()
        );
    }
}
