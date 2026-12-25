use crate::{Camera, CameraFrame, RenderError, Viewport};
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Mat4, Vec2, Vec3, Vec4};
use rg_core::{Aabb, Bvh, EntityId, Obscurant, Pose};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_POINT_LIGHTS: usize = 64;
pub const MAX_OBSCURANTS: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct MeshId(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct MaterialId(pub u32);

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub tangent: [f32; 4],
}

#[derive(Debug, Clone)]
pub struct Mesh {
    pub(crate) vertices: Vec<Vertex>,
    pub(crate) indices: Vec<u32>,
    pub(crate) bounds: Aabb,
}

impl Mesh {
    pub fn new(vertices: Vec<Vertex>, indices: Vec<u32>) -> Result<Self, RenderError> {
        if vertices.len() < 3
            || indices.is_empty()
            || !indices.len().is_multiple_of(3)
            || indices.len() > u32::MAX as usize
            || indices.iter().any(|&i| i as usize >= vertices.len())
        {
            return Err(RenderError::Invalid("mesh indices"));
        }
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for vertex in &vertices {
            let p = Vec3::from_array(vertex.position);
            let n = Vec3::from_array(vertex.normal);
            let t = Vec4::from_array(vertex.tangent);
            if !p.is_finite()
                || !n.is_normalized()
                || !t.truncate().is_normalized()
                || n.dot(t.truncate()).abs() > 0.01
                || (t.w.abs() - 1.0).abs() > 0.01
                || !Vec2::from_array(vertex.uv).is_finite()
                || !t.is_finite()
            {
                return Err(RenderError::Invalid("vertex basis"));
            }
            min = min.min(p);
            max = max.max(p);
        }
        Ok(Self {
            vertices,
            indices,
            bounds: Aabb::new(min, max).unwrap(),
        })
    }

    pub fn unit_cube() -> Self {
        let mut vertices = Vec::with_capacity(24);
        let mut indices = Vec::with_capacity(36);
        for (normal, right) in [
            (Vec3::Z, Vec3::X),
            (Vec3::NEG_Z, Vec3::NEG_X),
            (Vec3::X, Vec3::NEG_Z),
            (Vec3::NEG_X, Vec3::Z),
            (Vec3::Y, Vec3::X),
            (Vec3::NEG_Y, Vec3::X),
        ] {
            let up = normal.cross(right);
            let base = vertices.len() as u32;
            for (u, v) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                vertices.push(Vertex {
                    position: (normal * 0.5 + right * (u - 0.5) + up * (v - 0.5)).to_array(),
                    normal: normal.to_array(),
                    tangent: right.extend(-1.0).to_array(),
                    uv: [u, 1.0 - v],
                });
            }
            indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }
        Self::new(vertices, indices).unwrap()
    }

    pub fn bounds(&self) -> Aabb {
        self.bounds
    }
}

#[derive(Debug, Clone)]
pub struct Texture {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgba8: Vec<u8>,
}

impl Texture {
    pub fn new(width: u32, height: u32, rgba8: Vec<u8>) -> Result<Self, RenderError> {
        if width == 0
            || height == 0
            || u64::from(width)
                .checked_mul(u64::from(height))
                .and_then(|area| area.checked_mul(4))
                != Some(rgba8.len() as u64)
        {
            return Err(RenderError::Invalid("texture dimensions"));
        }
        Ok(Self {
            width,
            height,
            rgba8,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AlphaMode {
    Opaque,
    Mask(f32),
    Blend,
}

#[derive(Debug, Clone)]
pub struct Material {
    pub base_color: Vec4,
    pub metallic: f32,
    pub roughness: f32,
    pub emissive: Vec3,
    pub alpha: AlphaMode,
    pub base_map: Option<Texture>,
    pub normal_map: Option<Texture>,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            base_color: Vec4::ONE,
            metallic: 0.0,
            roughness: 0.65,
            emissive: Vec3::ZERO,
            alpha: AlphaMode::Opaque,
            base_map: None,
            normal_map: None,
        }
    }
}

impl Material {
    pub(crate) fn validate(&self) -> Result<(), RenderError> {
        if !self.base_color.is_finite()
            || self.base_color.min_element() < 0.0
            || self.base_color.max_element() > 1.0
            || !(0.0..=1.0).contains(&self.metallic)
            || !(0.0..=1.0).contains(&self.roughness)
            || !self.emissive.is_finite()
            || self.emissive.min_element() < 0.0
            || matches!(self.alpha, AlphaMode::Mask(cutoff) if !(0.0..=1.0).contains(&cutoff))
        {
            return Err(RenderError::Invalid("material properties"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default)]
pub struct RenderAssets {
    pub(crate) meshes: BTreeMap<MeshId, Mesh>,
    pub(crate) materials: BTreeMap<MaterialId, Material>,
}

impl RenderAssets {
    pub fn insert_mesh(&mut self, id: MeshId, mesh: Mesh) -> Result<(), RenderError> {
        if self.meshes.contains_key(&id) {
            return Err(RenderError::Invalid("duplicate mesh ID"));
        }
        self.meshes.insert(id, mesh);
        Ok(())
    }

    pub fn insert_material(
        &mut self,
        id: MaterialId,
        material: Material,
    ) -> Result<(), RenderError> {
        material.validate()?;
        if self.materials.contains_key(&id) {
            return Err(RenderError::Invalid("duplicate material ID"));
        }
        self.materials.insert(id, material);
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lod {
    pub mesh: MeshId,
    pub down_px: f32,
    pub up_px: f32,
}

#[derive(Debug, Clone)]
pub struct Instance {
    pub id: EntityId,
    pub discontinuity: u64,
    pub transform: Pose,
    pub scale: Vec3,
    pub mesh: MeshId,
    pub lods: Vec<Lod>,
    pub material: MaterialId,
    pub cast_shadow: bool,
    pub blend_layer: i16,
}

#[derive(Debug, Clone, Copy)]
pub struct PointLight {
    pub id: EntityId,
    pub position: Vec3,
    pub range: f32,
    pub intensity: Vec3,
    pub priority: i16,
}

#[derive(Debug, Clone, Copy)]
pub struct Sun {
    /// Direction from a surface toward the light.
    pub direction: Vec3,
    pub intensity: Vec3,
    pub shadow_range: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct HudQuad {
    pub id: u64,
    pub layer: i16,
    pub sibling: u32,
    pub rect: Viewport,
    pub clip: Option<Viewport>,
    pub color: Vec4,
}

#[derive(Debug, Clone, Copy)]
pub struct Lens {
    /// Output-space circular optic contained inside the safe viewport.
    pub center: Vec2,
    pub radius: f32,
    pub magnification: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct FrameIdentity {
    pub tick: u64,
    pub epoch: u64,
    pub audience: u64,
    pub disclosure_revision: u64,
}

#[derive(Debug, Clone)]
pub struct ViewContents {
    pub camera: Camera,
    pub instances: Vec<Instance>,
    pub lights: Vec<PointLight>,
    pub sun: Sun,
    pub ambient: Vec3,
    pub smoke: Vec<Obscurant>,
    pub hud: Vec<HudQuad>,
    pub optic: Option<Lens>,
}

#[derive(Debug, Clone)]
pub struct AuthorizedView {
    identity: FrameIdentity,
    contents: ViewContents,
}

impl AuthorizedView {
    /// The producer supplies only authorized records. Publication takes ownership of them.
    pub fn publish(identity: FrameIdentity, mut view: ViewContents) -> Result<Self, RenderError> {
        if view.camera.id.epoch != identity.epoch
            || view.instances.iter().any(|x| x.id.epoch != identity.epoch)
            || view.lights.iter().any(|x| x.id.epoch != identity.epoch)
        {
            return Err(RenderError::Invalid("view epoch"));
        }
        view.instances.sort_unstable_by_key(|object| object.id);
        if view.instances.windows(2).any(|w| w[0].id == w[1].id) {
            return Err(RenderError::Invalid("duplicate instance ID"));
        }
        for object in &view.instances {
            if !object.scale.is_finite()
                || object.scale.min_element() < 1e-5
                || object.scale.max_element() > 1e5
                || object.lods.iter().any(|lod| {
                    !lod.down_px.is_finite()
                        || !lod.up_px.is_finite()
                        || lod.down_px <= 0.0
                        || lod.up_px <= lod.down_px
                })
                || object.lods.windows(2).any(|w| w[0].down_px <= w[1].up_px)
            {
                return Err(RenderError::Invalid("instance scale or LOD thresholds"));
            }
        }
        if view.smoke.len() > MAX_OBSCURANTS {
            return Err(RenderError::Invalid("too many required obscurants"));
        }
        view.lights.sort_unstable_by_key(|light| light.id);
        if view.lights.windows(2).any(|w| w[0].id == w[1].id)
            || view.lights.iter().any(|light| {
                !light.position.is_finite()
                    || light.range <= 0.0
                    || !light.range.is_finite()
                    || !valid_light(light.intensity)
            })
            || !valid_light(view.ambient)
            || !valid_light(view.sun.intensity)
            || view.sun.direction.try_normalize().is_none()
            || !view.sun.shadow_range.is_finite()
            || view.sun.shadow_range <= 0.0
        {
            return Err(RenderError::Invalid("light properties"));
        }
        view.hud
            .sort_by_key(|quad| (quad.layer, quad.sibling, quad.id));
        let mut hud_ids = BTreeSet::new();
        if view.hud.iter().any(|quad| !hud_ids.insert(quad.id)) {
            return Err(RenderError::Invalid("duplicate HUD quad ID"));
        }
        if view.hud.iter().any(|quad| {
            !quad.color.is_finite()
                || quad.color.min_element() < 0.0
                || quad.color.max_element() > 1.0
        }) {
            return Err(RenderError::Invalid("HUD color"));
        }
        if view.optic.is_some_and(|lens| {
            !lens.center.is_finite()
                || lens.radius <= 0.0
                || !lens.radius.is_finite()
                || !lens.magnification.is_finite()
                || !(1.0..=128.0).contains(&lens.magnification)
        }) {
            return Err(RenderError::Invalid("optic properties"));
        }
        Ok(Self {
            identity,
            contents: view,
        })
    }

    pub fn identity(&self) -> FrameIdentity {
        self.identity
    }
    pub fn contents(&self) -> &ViewContents {
        &self.contents
    }

    pub fn hit_hud(&self, viewport: Viewport, point: Vec2) -> Option<u64> {
        self.contents.hud.iter().rev().find_map(|quad| {
            quad.rect
                .intersect(viewport)?
                .intersect(quad.clip.unwrap_or(viewport))?
                .contains(point)
                .then_some(quad.id)
        })
    }
}

fn valid_light(value: Vec3) -> bool {
    value.is_finite() && value.min_element() >= 0.0
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Draw {
    pub id: EntityId,
    pub model: Mat4,
    pub mesh: MeshId,
    pub material: MaterialId,
    pub depth: f32,
    pub blend_layer: i16,
    pub center: Vec3,
    pub radius: f32,
}

#[derive(Default)]
pub(crate) struct DrawHistory {
    levels: BTreeMap<EntityId, (MeshId, u64, Vec<Lod>, usize)>,
    previous: Option<(FrameIdentity, EntityId, u64)>,
}

pub(crate) struct DrawLists {
    pub camera: CameraFrame,
    pub opaque: Vec<Draw>,
    pub blend: Vec<Draw>,
    pub shadows: Vec<Draw>,
    pub visible: usize,
}

impl DrawHistory {
    #[allow(clippy::too_many_arguments)]
    pub fn collect(
        &mut self,
        assets: &RenderAssets,
        previous: Option<&AuthorizedView>,
        view: &AuthorizedView,
        alpha: f32,
        width: u32,
        height: u32,
        reference_height: u32,
    ) -> Result<DrawLists, RenderError> {
        let contents = view.contents();
        let identity = view.identity();
        let current = contents.camera;
        if let Some((last, id, revision)) = self.previous {
            if last.epoch == identity.epoch
                && last.audience == identity.audience
                && (last.tick > identity.tick
                    || last.disclosure_revision > identity.disclosure_revision)
            {
                return Err(RenderError::Invalid("stale authorized view"));
            }
            if last.epoch != identity.epoch
                || last.audience != identity.audience
                || last.disclosure_revision != identity.disclosure_revision
                || id != current.id
                || revision != current.revision
            {
                self.levels.clear();
            }
        }
        self.previous = Some((identity, current.id, current.revision));
        let previous = previous.filter(|old| {
            let old_id = old.identity();
            old_id.epoch == identity.epoch
                && old_id.audience == identity.audience
                && old_id.disclosure_revision == identity.disclosure_revision
                && old_id.tick < identity.tick
                && old.contents.camera.id == current.id
                && old.contents.camera.revision == current.revision
        });
        let camera = Camera {
            pose: previous.map_or(current.pose, |v| {
                v.contents.camera.pose.interpolate(current.pose, alpha)
            }),
            ..current
        };
        let camera = camera.frame(width, height)?;
        let mut records = Vec::with_capacity(contents.instances.len());
        let mut retained = BTreeSet::new();
        for object in &contents.instances {
            let previous = previous
                .and_then(|old| {
                    old.contents
                        .instances
                        .binary_search_by_key(&object.id, |other| other.id)
                        .ok()
                        .map(|index| &old.contents.instances[index])
                })
                .filter(|old| old.discontinuity == object.discontinuity);
            let pose = previous.map_or(object.transform, |old| {
                old.transform.interpolate(object.transform, alpha)
            });
            let model = Mat4::from_scale_rotation_translation(
                object.scale,
                pose.rotation(),
                pose.position(),
            );
            let mesh = assets
                .meshes
                .get(&object.mesh)
                .ok_or_else(|| RenderError::Missing(format!("mesh {}", object.mesh.0)))?;
            let bounds = object.lods.iter().fold(mesh.bounds, |bounds, lod| {
                assets
                    .meshes
                    .get(&lod.mesh)
                    .map_or(bounds, |m| bounds.union(m.bounds))
            });
            let material = assets
                .materials
                .get(&object.material)
                .ok_or_else(|| RenderError::Missing(format!("material {}", object.material.0)))?;
            let current_bounds = transform_bounds(model, bounds)?;
            let swept_bounds = if let Some(old) = previous {
                let extent =
                    bounds.min().abs().max(bounds.max().abs()) * old.scale.max(object.scale);
                let radius = Vec3::splat(extent.length());
                Aabb::new(
                    old.transform.position().min(object.transform.position()) - radius,
                    old.transform.position().max(object.transform.position()) + radius,
                )
                .ok_or(RenderError::Invalid("swept instance bounds"))?
            } else {
                current_bounds
            };
            let px = camera.projected_diameter(current_bounds, reference_height);
            let state = self.levels.entry(object.id).or_insert((
                object.mesh,
                object.discontinuity,
                object.lods.clone(),
                0,
            ));
            if state.0 != object.mesh || state.1 != object.discontinuity || state.2 != object.lods {
                *state = (object.mesh, object.discontinuity, object.lods.clone(), 0);
            }
            while state.3 > 0 && px > object.lods[state.3 - 1].up_px {
                state.3 -= 1;
            }
            while state.3 < object.lods.len() && px < object.lods[state.3].down_px {
                state.3 += 1;
            }
            retained.insert(object.id);
            let selected_mesh = state
                .3
                .checked_sub(1)
                .and_then(|idx| {
                    (0..=idx)
                        .rev()
                        .map(|i| object.lods[i].mesh)
                        .find(|m| assets.meshes.contains_key(m))
                })
                .unwrap_or(object.mesh);
            let draw = Draw {
                id: object.id,
                model,
                mesh: selected_mesh,
                material: object.material,
                depth: camera.depth(current_bounds.center()),
                blend_layer: object.blend_layer,
                center: current_bounds.center(),
                radius: current_bounds.half_extents().length(),
            };
            records.push((
                swept_bounds,
                draw,
                material.alpha == AlphaMode::Blend,
                object.cast_shadow,
            ));
        }
        self.levels.retain(|id, _| retained.contains(id));
        let bvh = Bvh::build(
            records
                .iter()
                .enumerate()
                .map(|(index, record)| (index, record.0))
                .collect(),
        );
        let frustum = camera.frustum();
        let mut opaque = Vec::new();
        let mut blend = Vec::new();
        bvh.visit(
            |bounds| frustum.intersects(bounds),
            |i| {
                let (_, draw, transparent, _) = records[i];
                if transparent {
                    blend.push(draw);
                } else {
                    opaque.push(draw);
                }
            },
        );
        let mut shadows: Vec<_> = records
            .iter()
            .filter_map(|&(_, draw, blend, shadow)| (shadow && !blend).then_some(draw))
            .collect();
        opaque.sort_unstable_by_key(|draw| {
            (
                draw.material,
                draw.mesh,
                (draw.depth * 0.25) as i32,
                draw.id,
            )
        });
        shadows.sort_unstable_by_key(|draw| (draw.material, draw.mesh, draw.id));
        blend.sort_unstable_by(|a, b| {
            a.blend_layer
                .cmp(&b.blend_layer)
                .then(b.depth.total_cmp(&a.depth))
                .then(a.id.cmp(&b.id))
        });
        let visible = opaque.len() + blend.len();
        Ok(DrawLists {
            camera,
            opaque,
            blend,
            shadows,
            visible,
        })
    }
}

fn transform_bounds(model: Mat4, bounds: Aabb) -> Result<Aabb, RenderError> {
    let center = model.transform_point3(bounds.center());
    let basis = Mat3::from_mat4(model);
    let extent = Mat3::from_cols(basis.x_axis.abs(), basis.y_axis.abs(), basis.z_axis.abs())
        * bounds.half_extents();
    Aabb::new(center - extent, center + extent).ok_or(RenderError::Invalid("instance bounds"))
}

/// Conservative hierarchical-Z max-depth occlusion grid (`logic/01.2`).
///
/// Missing tiles, camera cuts, or door openings invalidate the grid so objects are treated as
/// visible until retested.
#[derive(Debug, Clone)]
pub struct HiZBuffer {
    width: usize,
    height: usize,
    depth: Vec<f32>,
    valid: bool,
    revision: u64,
}

// Unknown coverage cannot establish occlusion, even at mip level zero.
fn conservative_depth(value: f32) -> f32 {
    if (0.0..=1.0).contains(&value) {
        value
    } else {
        1.0
    }
}

impl HiZBuffer {
    /// Creates an empty (invalidated) Hi-Z tile grid.
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width: width.max(1),
            height: height.max(1),
            depth: vec![1.0; width.max(1) * height.max(1)],
            valid: false,
            revision: 0,
        }
    }

    /// Invalidates all tiles (call on camera cuts, door state changes, or device loss).
    pub fn invalidate(&mut self) {
        self.depth.fill(1.0);
        self.valid = false;
        self.revision = self.revision.saturating_add(1);
    }

    /// Builds conservative max-depth tiles from an opaque depth buffer of size `width * height`.
    pub fn build(&mut self, opaque_depth: &[f32]) -> Result<(), RenderError> {
        if opaque_depth.len() != self.width * self.height {
            self.invalidate();
            return Err(RenderError::Invalid("Hi-Z depth buffer length mismatch"));
        }
        for (dst, &src) in self.depth.iter_mut().zip(opaque_depth) {
            *dst = conservative_depth(src);
        }
        self.valid = true;
        self.revision = self.revision.saturating_add(1);
        Ok(())
    }

    /// Returns `true` only if the candidate is strictly behind every covering tile plus `bias`.
    pub fn is_occluded(
        &self,
        min_x: usize,
        min_y: usize,
        max_x: usize,
        max_y: usize,
        nearest_depth: f32,
        bias: f32,
    ) -> bool {
        if !self.valid
            || !(0.0..=1.0).contains(&nearest_depth)
            || !bias.is_finite()
            || max_x >= self.width
            || max_y >= self.height
            || min_x > max_x
            || min_y > max_y
        {
            return false;
        }
        let mut max_covering = 0.0f32;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                max_covering = max_covering.max(self.depth[y * self.width + x]);
            }
        }
        nearest_depth > max_covering + bias.max(0.0)
    }

    /// Current invalidation/build revision.
    pub fn revision(&self) -> u64 {
        self.revision
    }
}

/// Top-down anchor specification relative to a parent HUD rectangle (`logic/01.4`).
#[derive(Debug, Clone, Copy)]
pub struct HudAnchor {
    pub min: Vec2,
    pub max: Vec2,
    pub offset_min: Vec2,
    pub offset_max: Vec2,
}

impl HudAnchor {
    /// Resolves this anchor inside `parent` and intersects it with `parent_clip`.
    pub fn resolve(self, parent: Viewport, parent_clip: Viewport) -> Option<Viewport> {
        let px = parent.x as f32;
        let py = parent.y as f32;
        let pw = parent.width as f32;
        let ph = parent.height as f32;
        let x0 = (px + pw * self.min.x + self.offset_min.x).max(0.0);
        let y0 = (py + ph * self.min.y + self.offset_min.y).max(0.0);
        let x1 = (px + pw * self.max.x + self.offset_max.x).max(x0);
        let y1 = (py + ph * self.max.y + self.offset_max.y).max(y0);
        let rect = Viewport {
            x: x0.floor() as u32,
            y: y0.floor() as u32,
            width: (x1 - x0).floor() as u32,
            height: (y1 - y0).floor() as u32,
        };
        rect.intersect(parent_clip)
    }
}

/// Authorized HUD marker supporting immediate revocation clearing (`logic/01.4`).
#[derive(Debug, Clone, PartialEq)]
pub struct HudMarker {
    pub id: u64,
    pub entity: EntityId,
    pub grant_revision: u64,
    pub label: String,
    pub high_contrast_shape: &'static str,
    pub fade_alpha: f32,
    pub direction_arrow: Option<f32>,
    pub tooltip: Option<String>,
    pub is_prediction: bool,
}

/// Removes any revoked marker (including fade, direction arrow, and tooltip) immediately (`logic/01.4`).
pub fn apply_marker_revocations(
    markers: &mut Vec<HudMarker>,
    revoked_entity: EntityId,
    min_allowed_rev: u64,
) {
    markers.retain(|m| !(m.entity == revoked_entity && m.grant_revision < min_allowed_rev));
}

/// Clamps a HUD resource bar fraction into `[0, 1]`, omitting absent resources (`logic/01.4`).
pub fn clamp_resource_bar(current: f32, max: f32) -> Option<f32> {
    if !current.is_finite() || !max.is_finite() || max <= 0.0 {
        return None;
    }
    Some((current / max).clamp(0.0, 1.0))
}

/// Visual comfort options that never alter authoritative geometry, timing, or disclosure (`logic/01.4`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AccessibilityOptions {
    pub reduced_motion: bool,
    pub high_contrast: bool,
}

impl AccessibilityOptions {
    /// Returns camera shake/bob scale (`0.0` when reduced motion is active).
    pub fn camera_decoration_scale(self) -> f32 {
        if self.reduced_motion { 0.0 } else { 1.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(tick: u64, revision: u64, mesh: Option<Instance>) -> AuthorizedView {
        AuthorizedView::publish(
            FrameIdentity {
                tick,
                epoch: 1,
                audience: 1,
                disclosure_revision: revision,
            },
            ViewContents {
                camera: Camera {
                    id: EntityId::new(1, 2),
                    revision: 0,
                    pose: Pose::IDENTITY,
                    projection: crate::Projection::Perspective {
                        vertical_fov: std::f32::consts::FRAC_PI_2,
                        magnification: 1.0,
                    },
                    near: 0.1,
                    far: 100.0,
                    aspect_cap: 2.0,
                },
                instances: mesh.into_iter().collect(),
                lights: Vec::new(),
                sun: Sun {
                    direction: Vec3::Y,
                    intensity: Vec3::ONE,
                    shadow_range: 10.0,
                },
                ambient: Vec3::ZERO,
                smoke: Vec::new(),
                hud: Vec::new(),
                optic: None,
            },
        )
        .unwrap()
    }

    #[test]
    fn lod_hysteresis_and_revocation_use_current_authorization() {
        let mut assets = RenderAssets::default();
        for mesh in [MeshId(0), MeshId(1)] {
            assets.insert_mesh(mesh, Mesh::unit_cube()).unwrap();
        }
        assets
            .insert_material(MaterialId(0), Material::default())
            .unwrap();
        let object = |z| Instance {
            id: EntityId::new(1, 3),
            discontinuity: 0,
            transform: Pose::at(Vec3::new(0.0, 0.0, z)).unwrap(),
            scale: Vec3::ONE,
            mesh: MeshId(0),
            lods: vec![Lod {
                mesh: MeshId(1),
                down_px: 40.0,
                up_px: 48.0,
            }],
            material: MaterialId(0),
            cast_shadow: true,
            blend_layer: 0,
        };
        let mut history = DrawHistory::default();
        let near = frame(1, 0, Some(object(-10.0)));
        let far = frame(2, 0, Some(object(-20.0)));
        let middle = frame(3, 0, Some(object(-14.7)));
        let hidden = frame(4, 1, None);
        let collect = |history: &mut DrawHistory, previous, current| {
            history
                .collect(&assets, previous, current, 1.0, 960, 540, 720)
                .unwrap()
        };
        assert_eq!(collect(&mut history, None, &near).opaque[0].mesh, MeshId(0));
        assert_eq!(collect(&mut history, None, &far).opaque[0].mesh, MeshId(1));
        assert_eq!(
            collect(&mut history, None, &middle).opaque[0].mesh,
            MeshId(1)
        );
        let hidden_lists = collect(&mut history, Some(&middle), &hidden);
        assert!(hidden_lists.opaque.is_empty() && hidden_lists.shadows.is_empty());
        assert!(
            history
                .collect(&assets, None, &middle, 1.0, 960, 540, 720)
                .is_err()
        );
    }

    #[test]
    fn unknown_depth_never_hides_visible_geometry() {
        let mut buffer = HiZBuffer::new(3, 1);
        for bad in [f32::NAN, f32::NEG_INFINITY, -0.1, 1.1] {
            let depth = [0.2, 0.3, bad];
            buffer.build(&depth).unwrap();
            let pyramid = HiZPyramid::build(3, 1, &depth);
            assert!(pyramid.is_occluded(0, 0, 1, 0, 0.7));
            for x in [0, 2] {
                assert!(!pyramid.is_occluded(x, 0, 2, 0, 0.7));
                assert!(!buffer.is_occluded(x, 0, 2, 0, 0.7, 0.0));
            }
        }
        assert!(!HiZPyramid::build(usize::MAX, 2, &[]).is_occluded(0, 0, 0, 0, 0.9));
        buffer.build(&[0.1; 3]).unwrap();
        assert!(!buffer.is_occluded(0, 0, 3, 0, 0.7, 0.0));
        assert!(buffer.build(&[]).is_err());
        assert!(!buffer.is_occluded(0, 0, 0, 0, 0.7, 0.0));
    }

    #[test]
    fn hiz_pyramid_max_reduction_occludes_only_strictly_behind_tiles() {
        let mut hiz = HiZPyramid::build(4, 4, &[0.5; 16]);
        assert!(hiz.is_occluded(0, 0, 3, 3, 0.7));
        assert!(!hiz.is_occluded(0, 0, 3, 3, 0.4));
        hiz.invalidate();
        assert!(!hiz.is_occluded(0, 0, 3, 3, 0.99));
    }
}

/// Hierarchical max-depth pyramid (`docs/logic/01-rendering.md` §01.2) for conservative
/// software/readback occlusion testing with ordinary `[0, 1]` depth.
#[derive(Debug, Clone)]
pub struct HiZPyramid {
    mips: Vec<(usize, usize, Vec<f32>)>,
    valid: bool,
}

impl HiZPyramid {
    /// Builds a max-depth mip chain from opaque scene depth `[0.0, 1.0]`.
    pub fn build(width: usize, height: usize, depth: &[f32]) -> Self {
        if width == 0
            || height == 0
            || width
                .checked_mul(height)
                .is_none_or(|len| len > depth.len())
        {
            return Self {
                mips: Vec::new(),
                valid: false,
            };
        }
        let mut mips = vec![(
            width,
            height,
            depth[..width * height]
                .iter()
                .copied()
                .map(conservative_depth)
                .collect::<Vec<_>>(),
        )];
        while let Some(&(w, h, ref prev)) = mips.last() {
            if w <= 1 && h <= 1 {
                break;
            }
            let nw = w.div_ceil(2);
            let nh = h.div_ceil(2);
            let mut next = vec![0.0_f32; nw * nh];
            for y in 0..nh {
                for x in 0..nw {
                    let mut m = 0.0_f32;
                    for dy in 0..2 {
                        for dx in 0..2 {
                            let sx = (x * 2 + dx).min(w - 1);
                            let sy = (y * 2 + dy).min(h - 1);
                            m = m.max(prev[sy * w + sx]);
                        }
                    }
                    next[y * nw + x] = m;
                }
            }
            mips.push((nw, nh, next));
        }
        Self { mips, valid: true }
    }

    /// Invalidates cached occlusion results (must be called on camera cuts or door openings).
    pub fn invalidate(&mut self) {
        self.valid = false;
    }

    /// Conservatively returns `true` only when `nearest_depth` lies strictly behind the
    /// coarsest covering mip tile with bias. Returns `false` when invalidated or missing.
    pub fn is_occluded(
        &self,
        min_x: usize,
        min_y: usize,
        max_x: usize,
        max_y: usize,
        nearest_depth: f32,
    ) -> bool {
        if !self.valid || self.mips.is_empty() || !(0.0..=1.0).contains(&nearest_depth) {
            return false;
        }
        let (w0, h0, _) = self.mips[0];
        if min_x > max_x || min_y > max_y || max_x >= w0 || max_y >= h0 {
            return false;
        }
        let span = (max_x - min_x + 1).max(max_y - min_y + 1);
        let level = (usize::BITS - span.leading_zeros()).saturating_sub(1) as usize;
        let level = level.min(self.mips.len() - 1);
        let (wl, hl, ref data) = self.mips[level];
        let x0 = (min_x >> level).min(wl - 1);
        let x1 = (max_x >> level).min(wl - 1);
        let y0 = (min_y >> level).min(hl - 1);
        let y1 = (max_y >> level).min(hl - 1);
        let mut furthest_occluder = 0.0_f32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                furthest_occluder = furthest_occluder.max(data[y * wl + x]);
            }
        }
        nearest_depth > furthest_occluder + 1e-4
    }
}
