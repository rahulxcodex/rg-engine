use crate::{
    AlphaMode, AuthorizedView, CameraFrame, Draw, DrawHistory, DrawLists, Format, MAX_OBSCURANTS,
    MAX_POINT_LIGHTS, Material, MaterialId, MeshId, Pass, PointLight, Projection, RenderAssets,
    RenderError, Resource, Sun, Texture, Vertex, Viewport, order_passes,
};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3};
use std::{
    collections::BTreeMap,
    ops::Range,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use wgpu::util::DeviceExt;

use crate::lighting::{CLUSTER_CAPACITY, cluster_lights};

const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

#[derive(Debug, Clone, Copy)]
pub struct RenderSettings {
    pub lighting: LightingMode,
    pub render_scale: f32,
    pub shadow_size: u32,
    pub shadow_cascades: u8,
    pub exposure: f32,
    pub bloom: f32,
    pub reference_height: u32,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum LightingMode {
    #[default]
    PerObject,
    Clustered,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            lighting: LightingMode::PerObject,
            render_scale: 1.0,
            shadow_size: 1024,
            shadow_cascades: 1,
            exposure: 1.0,
            bloom: 0.1,
            reference_height: 720,
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct FrameStats {
    pub visible: usize,
    pub draw_calls: usize,
    pub shadow_casters: usize,
    pub dropped_point_lights: usize,
    pub cluster_overflow: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct Output<'a> {
    pub view: &'a wgpu::TextureView,
    pub width: u32,
    pub height: u32,
}

pub fn graphics_instance() -> wgpu::Instance {
    wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: if cfg!(target_arch = "wasm32") {
            wgpu::Backends::BROWSER_WEBGPU
        } else if cfg!(target_os = "windows") {
            wgpu::Backends::DX12
        } else {
            wgpu::Backends::VULKAN | wgpu::Backends::METAL
        },
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    })
}

pub async fn request_device(
    instance: &wgpu::Instance,
    surface: Option<&wgpu::Surface<'_>>,
    software: bool,
) -> Result<(wgpu::Adapter, wgpu::Device, wgpu::Queue), RenderError> {
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            force_fallback_adapter: software,
            compatible_surface: surface,
        })
        .await
        .map_err(|_| RenderError::Adapter)?;
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("RG Engine device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            ..Default::default()
        })
        .await
        .map_err(|e| RenderError::Device(e.to_string()))?;
    Ok((adapter, device, queue))
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GpuLight {
    position_range: [f32; 4],
    intensity: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SceneUniform {
    view_projection: [[f32; 4]; 4],
    shadow_projection: [[[f32; 4]; 4]; 2],
    eye: [f32; 4],
    sun_direction: [f32; 4],
    sun_intensity: [f32; 4],
    ambient: [f32; 4],
    forward: [f32; 4],
    lighting_params: [f32; 4],
    shadow_params: [f32; 4],
    points: [GpuLight; MAX_POINT_LIGHTS],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PostUniform {
    inverse_view_projection: [[f32; 4]; 4],
    eye: [f32; 4],
    settings: [f32; 4],
    lens: [f32; 4],
    output_size: [f32; 4],
    spheres: [[f32; 4]; MAX_OBSCURANTS],
    densities: [[f32; 4]; MAX_OBSCURANTS],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct InstanceData {
    model: [[f32; 4]; 4],
    lights: [u32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct MaterialUniform {
    base: [f32; 4],
    emissive: [f32; 4],
    surface: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct HudVertex {
    position: [f32; 2],
    color: [f32; 4],
}

const VERTEX: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32x4];
const INSTANCE: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Uint32x4];
const HUD: [wgpu::VertexAttribute; 2] = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4];

struct GpuMesh {
    vertex: wgpu::Buffer,
    index: wgpu::Buffer,
    indices: u32,
}

struct Targets {
    width: u32,
    height: u32,
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
}

struct ShadowTargets {
    array: wgpu::TextureView,
    layers: Vec<wgpu::TextureView>,
}

impl ShadowTargets {
    fn new(device: &wgpu::Device, size: u32, count: u8) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("directional shadow layers"),
            size: wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: u32::from(count),
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let array = texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        let layers = (0..u32::from(count))
            .map(|layer| {
                texture.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D2),
                    base_array_layer: layer,
                    array_layer_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();
        Self { array, layers }
    }
}

struct Pipelines {
    shadow_layout: wgpu::BindGroupLayout,
    world_layout: wgpu::BindGroupLayout,
    material_layout: wgpu::BindGroupLayout,
    post_layout: wgpu::BindGroupLayout,
    shadow: wgpu::RenderPipeline,
    opaque: wgpu::RenderPipeline,
    blend: wgpu::RenderPipeline,
    post: wgpu::RenderPipeline,
    hud: wgpu::RenderPipeline,
}

pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    output_format: wgpu::TextureFormat,
    assets: Arc<RenderAssets>,
    settings: RenderSettings,
    pipelines: Pipelines,
    meshes: BTreeMap<MeshId, GpuMesh>,
    materials: BTreeMap<MaterialId, wgpu::BindGroup>,
    shadow: ShadowTargets,
    shadow_sampler: wgpu::Sampler,
    post_sampler: wgpu::Sampler,
    empty_clusters: wgpu::Buffer,
    targets: Option<Targets>,
    optic_targets: Option<Targets>,
    history: DrawHistory,
    optic_history: DrawHistory,
    lost: Arc<AtomicBool>,
    frame_pending: Arc<AtomicBool>,
}

impl Renderer {
    /// Create all mandatory pipelines and assets before admitting a rendered view.
    pub async fn new(
        device: wgpu::Device,
        queue: wgpu::Queue,
        output_format: wgpu::TextureFormat,
        assets: Arc<RenderAssets>,
        settings: RenderSettings,
    ) -> Result<Self, RenderError> {
        validate_settings(&device, settings)?;
        validate_graph()?;
        let max_size = device.limits().max_texture_dimension_2d;
        if assets
            .materials
            .values()
            .flat_map(|material| [&material.base_map, &material.normal_map])
            .filter_map(Option::as_ref)
            .any(|texture| texture.width > max_size || texture.height > max_size)
        {
            return Err(RenderError::Invalid(
                "material texture exceeds the device size limit",
            ));
        }
        let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let pipelines = Pipelines::new(&device, output_format);
        let meshes = assets
            .meshes
            .iter()
            .map(|(&id, mesh)| {
                (
                    id,
                    GpuMesh {
                        vertex: buffer(
                            &device,
                            "mesh vertices",
                            wgpu::BufferUsages::VERTEX,
                            &mesh.vertices,
                        ),
                        index: buffer(
                            &device,
                            "mesh indices",
                            wgpu::BufferUsages::INDEX,
                            &mesh.indices,
                        ),
                        indices: mesh.indices.len() as u32,
                    },
                )
            })
            .collect();
        let material_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("material sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            anisotropy_clamp: 8,
            ..Default::default()
        });
        let white = upload_texture(&device, &queue, None, true);
        let neutral = upload_texture(&device, &queue, None, false);
        let materials = assets
            .materials
            .iter()
            .map(|(&id, material)| {
                (
                    id,
                    material_group(
                        &device,
                        &queue,
                        &pipelines.material_layout,
                        &material_sampler,
                        &white,
                        &neutral,
                        material,
                    ),
                )
            })
            .collect();
        let shadow = ShadowTargets::new(&device, settings.shadow_size, settings.shadow_cascades);
        let empty_clusters = buffer(
            &device,
            "unused cluster binding",
            wgpu::BufferUsages::STORAGE,
            &[[u32::MAX; CLUSTER_CAPACITY]],
        );
        let post_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("HDR reconstruction"),
            min_filter: wgpu::FilterMode::Linear,
            mag_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow comparison"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        if let Some(error) = validation.pop().await {
            return Err(RenderError::Device(error.to_string()));
        }
        let lost = Arc::new(AtomicBool::new(false));
        let notification = lost.clone();
        device.set_device_lost_callback(move |_, _| notification.store(true, Ordering::Release));
        Ok(Self {
            device,
            queue,
            output_format,
            assets,
            settings,
            pipelines,
            meshes,
            materials,
            shadow,
            shadow_sampler,
            post_sampler,
            empty_clusters,
            targets: None,
            optic_targets: None,
            history: DrawHistory::default(),
            optic_history: DrawHistory::default(),
            lost,
            frame_pending: Arc::new(AtomicBool::new(false)),
        })
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }
    pub fn device_lost(&self) -> bool {
        self.lost.load(Ordering::Acquire)
    }

    pub(crate) fn frame_pending(&self) -> bool {
        let _ = self.device.poll(wgpu::PollType::Poll);
        self.frame_pending.load(Ordering::Acquire)
    }

    /// Rebuild all GPU resources from the pinned CPU asset descriptions on a new device.
    pub async fn rebuild(
        &self,
        device: wgpu::Device,
        queue: wgpu::Queue,
        output_format: wgpu::TextureFormat,
    ) -> Result<Self, RenderError> {
        Self::new(
            device,
            queue,
            output_format,
            self.assets.clone(),
            self.settings,
        )
        .await
    }

    pub fn set_settings(&mut self, settings: RenderSettings) -> Result<(), RenderError> {
        validate_settings(&self.device, settings)?;
        if settings.shadow_size != self.settings.shadow_size
            || settings.shadow_cascades != self.settings.shadow_cascades
        {
            self.shadow =
                ShadowTargets::new(&self.device, settings.shadow_size, settings.shadow_cascades);
        }
        self.settings = settings;
        Ok(())
    }

    pub fn render(
        &mut self,
        output: Output<'_>,
        previous: Option<&AuthorizedView>,
        current: &AuthorizedView,
        alpha: f32,
    ) -> Result<FrameStats, RenderError> {
        if self.device_lost() {
            return Err(RenderError::DeviceLost);
        }
        if output.width == 0 || output.height == 0 {
            self.targets = None;
            self.optic_targets = None;
            self.history = DrawHistory::default();
            self.optic_history = DrawHistory::default();
            return Ok(FrameStats::default());
        }
        let limit = self.device.limits().max_texture_dimension_2d;
        if output.width > limit || output.height > limit {
            return Err(RenderError::Invalid("output exceeds the device size limit"));
        }
        let draws = self.history.collect(
            &self.assets,
            previous,
            current,
            alpha,
            output.width,
            output.height,
            self.settings.reference_height,
        )?;
        let viewport = draws.camera.viewport;
        let width = scaled(viewport.width, self.settings.render_scale);
        let height = scaled(viewport.height, self.settings.render_scale);
        resize_targets(&self.device, &mut self.targets, width, height);

        let optic = if let Some(lens) = current.contents().optic {
            let center = Vec2::new(
                viewport.x as f32 + viewport.width as f32 * 0.5,
                viewport.y as f32 + viewport.height as f32 * 0.5,
            );
            if lens.center.distance(center) > 0.5 {
                return Err(RenderError::Invalid("optic must share the main aim center"));
            }
            let mut contents = current.contents().clone();
            let Projection::Perspective { vertical_fov, .. } = contents.camera.projection else {
                return Err(RenderError::Invalid("optic requires a perspective camera"));
            };
            contents.camera.projection = Projection::Perspective {
                vertical_fov,
                magnification: lens.magnification,
            };
            contents.optic = None;
            let secondary = AuthorizedView::publish(current.identity(), contents)?;
            let draws = self.optic_history.collect(
                &self.assets,
                previous,
                &secondary,
                alpha,
                output.width,
                output.height,
                self.settings.reference_height,
            )?;
            resize_targets(
                &self.device,
                &mut self.optic_targets,
                (width / 2).max(1),
                (height / 2).max(1),
            );
            Some((draws, [lens.center.x, lens.center.y, lens.radius, 1.0]))
        } else {
            self.optic_targets = None;
            self.optic_history = DrawHistory::default();
            None
        };

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("RG frame"),
            });
        let lights = select_lights(
            &current.contents().lights,
            draws.camera.camera.pose.position(),
        );
        let mut stats = self.encode_scene(
            &mut encoder,
            current,
            &draws,
            &lights,
            self.targets.as_ref().unwrap(),
            [0.0; 4],
            output.view,
            true,
        )?;
        if let Some((optic, lens)) = optic {
            let second = self.encode_scene(
                &mut encoder,
                current,
                &optic,
                &lights,
                self.optic_targets.as_ref().unwrap(),
                lens,
                output.view,
                false,
            )?;
            stats.draw_calls += second.draw_calls;
            stats.cluster_overflow += second.cluster_overflow;
        }
        stats.dropped_point_lights = current.contents().lights.len().saturating_sub(lights.len());
        stats.draw_calls += usize::from(self.encode_hud(&mut encoder, output, viewport, current));
        self.frame_pending.store(true, Ordering::Release);
        self.queue.submit([encoder.finish()]);
        let done = self.frame_pending.clone();
        self.queue
            .on_submitted_work_done(move || done.store(false, Ordering::Release));
        Ok(stats)
    }

    #[allow(clippy::too_many_arguments)]
    fn encode_scene(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        view: &AuthorizedView,
        lists: &DrawLists,
        lights: &[PointLight],
        targets: &Targets,
        lens: [f32; 4],
        output: &wgpu::TextureView,
        clear: bool,
    ) -> Result<FrameStats, RenderError> {
        let world = view.contents();
        let clustered = self.settings.lighting == LightingMode::Clustered;
        let clusters = clustered.then(|| cluster_lights(lists.camera, lights));
        let cluster_buffer = clusters.as_ref().map(|grid| {
            buffer(
                &self.device,
                "forward light indices",
                wgpu::BufferUsages::STORAGE,
                &grid.indices,
            )
        });
        let range = world.sun.shadow_range.min(lists.camera.camera.far).max(0.5);
        let split = if self.settings.shadow_cascades == 2 {
            range * 0.42
        } else {
            range
        };
        let shadow_projection = [split, range].map(|span| {
            fit_sun(lists.camera, world.sun, span, self.settings.shadow_size).to_cols_array_2d()
        });
        let mut frame = SceneUniform {
            view_projection: lists.camera.view_projection.to_cols_array_2d(),
            shadow_projection,
            eye: lists.camera.camera.pose.position().extend(1.0).to_array(),
            sun_direction: world.sun.direction.normalize().extend(0.0).to_array(),
            sun_intensity: world.sun.intensity.extend(0.0).to_array(),
            ambient: world.ambient.extend(f32::from(clustered)).to_array(),
            forward: lists.camera.camera.center_ray().1.extend(0.0).to_array(),
            lighting_params: [
                targets.width as f32,
                targets.height as f32,
                lists.camera.camera.near,
                lists.camera.camera.far,
            ],
            shadow_params: [split, range, f32::from(self.settings.shadow_cascades), 0.0],
            points: [GpuLight::zeroed(); MAX_POINT_LIGHTS],
        };
        for (index, light) in lights.iter().enumerate() {
            frame.points[index] = GpuLight {
                position_range: light.position.extend(light.range).to_array(),
                intensity: light.intensity.extend(0.0).to_array(),
            };
        }
        let uniform = buffer(
            &self.device,
            "view uniform",
            wgpu::BufferUsages::UNIFORM,
            &[frame],
        );
        let world_group = bind(
            &self.device,
            &self.pipelines.world_layout,
            &[
                uniform.as_entire_binding(),
                wgpu::BindingResource::TextureView(&self.shadow.array),
                wgpu::BindingResource::Sampler(&self.shadow_sampler),
                cluster_buffer
                    .as_ref()
                    .unwrap_or(&self.empty_clusters)
                    .as_entire_binding(),
            ],
        );
        let mut instances = Vec::new();
        let shadow = batches(&lists.shadows, &mut instances, lights, true, false)?;
        let opaque = batches(&lists.opaque, &mut instances, lights, true, !clustered)?;
        let blend = batches(&lists.blend, &mut instances, lights, false, !clustered)?;
        let instance_data = if instances.is_empty() {
            vec![InstanceData::zeroed()]
        } else {
            instances
        };
        let instance_buffer = buffer(
            &self.device,
            "frame instances",
            wgpu::BufferUsages::VERTEX,
            &instance_data,
        );
        let active_cascades =
            (self.settings.shadow_cascades as usize).min(self.shadow.layers.len());
        for (index, layer) in self.shadow.layers.iter().take(active_cascades).enumerate() {
            // The main view already carries the first cascade's index.
            let next_uniform;
            let cascade_uniform = if index == 0 {
                &uniform
            } else {
                frame.shadow_params[3] = index as f32;
                next_uniform = buffer(
                    &self.device,
                    "cascade uniform",
                    wgpu::BufferUsages::UNIFORM,
                    &[frame],
                );
                &next_uniform
            };
            let sun_group = bind(
                &self.device,
                &self.pipelines.shadow_layout,
                &[cascade_uniform.as_entire_binding()],
            );
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("sun shadow cascade"),
                color_attachments: &[],
                depth_stencil_attachment: Some(depth_attachment(layer, true)),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipelines.shadow);
            pass.set_bind_group(0, &sun_group, &[]);
            self.draw(&mut pass, &instance_buffer, &shadow);
        }
        {
            let colors = [Some(color_attachment(
                &targets.color,
                wgpu::LoadOp::Clear(wgpu::Color {
                    r: 0.042,
                    g: 0.07,
                    b: 0.105,
                    a: 1.0,
                }),
            ))];
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("opaque and transparency"),
                color_attachments: &colors,
                depth_stencil_attachment: Some(depth_attachment(&targets.depth, true)),
                ..Default::default()
            });
            pass.set_bind_group(0, &world_group, &[]);
            pass.set_pipeline(&self.pipelines.opaque);
            self.draw(&mut pass, &instance_buffer, &opaque);
            pass.set_pipeline(&self.pipelines.blend);
            self.draw(&mut pass, &instance_buffer, &blend);
        }

        let ortho = matches!(
            lists.camera.camera.projection,
            Projection::Orthographic { .. }
        );
        let mut post = PostUniform {
            inverse_view_projection: lists.camera.inverse_view_projection.to_cols_array_2d(),
            eye: lists
                .camera
                .camera
                .pose
                .position()
                .extend(f32::from(ortho))
                .to_array(),
            lens,
            output_size: [
                lists.camera.viewport.width as f32,
                lists.camera.viewport.height as f32,
                0.0,
                0.0,
            ],
            settings: [
                self.settings.exposure,
                self.settings.bloom,
                f32::from(!self.output_format.is_srgb()),
                world.smoke.len() as f32,
            ],
            spheres: [[0.0; 4]; MAX_OBSCURANTS],
            densities: [[0.0; 4]; MAX_OBSCURANTS],
        };
        for (index, smoke) in world.smoke.iter().enumerate() {
            post.spheres[index] = smoke.center().extend(smoke.radius()).to_array();
            post.densities[index][0] = smoke.density();
        }
        let post_buffer = buffer(
            &self.device,
            "post uniform",
            wgpu::BufferUsages::UNIFORM,
            &[post],
        );
        let group = bind(
            &self.device,
            &self.pipelines.post_layout,
            &[
                post_buffer.as_entire_binding(),
                wgpu::BindingResource::TextureView(&targets.color),
                wgpu::BindingResource::TextureView(&targets.depth),
                wgpu::BindingResource::Sampler(&self.post_sampler),
            ],
        );
        let load = if clear {
            wgpu::LoadOp::Clear(wgpu::Color::BLACK)
        } else {
            wgpu::LoadOp::Load
        };
        let colors = [Some(color_attachment(output, load))];
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("smoke, anti-aliasing, bloom and tone mapping"),
            color_attachments: &colors,
            ..Default::default()
        });
        let viewport = lists.camera.viewport;
        pass.set_viewport(
            viewport.x as f32,
            viewport.y as f32,
            viewport.width as f32,
            viewport.height as f32,
            0.0,
            1.0,
        );
        pass.set_pipeline(&self.pipelines.post);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
        Ok(FrameStats {
            visible: lists.visible,
            draw_calls: shadow.len() * self.shadow.layers.len() + opaque.len() + blend.len() + 1,
            shadow_casters: lists.shadows.len(),
            dropped_point_lights: 0,
            cluster_overflow: clusters.as_ref().map_or(0, |grid| grid.overflow),
        })
    }

    fn draw(&self, pass: &mut wgpu::RenderPass<'_>, instances: &wgpu::Buffer, batches: &[Batch]) {
        pass.set_vertex_buffer(1, instances.slice(..));
        for entry in batches {
            let mesh = &self.meshes[&entry.mesh];
            pass.set_bind_group(1, &self.materials[&entry.material], &[]);
            pass.set_vertex_buffer(0, mesh.vertex.slice(..));
            pass.set_index_buffer(mesh.index.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..mesh.indices, 0, entry.range.clone());
        }
    }

    fn encode_hud(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        output: Output<'_>,
        viewport: Viewport,
        view: &AuthorizedView,
    ) -> bool {
        let mut vertices = Vec::new();
        for quad in &view.contents().hud {
            let Some(rect) = quad
                .rect
                .intersect(viewport)
                .and_then(|r| r.intersect(quad.clip.unwrap_or(viewport)))
            else {
                continue;
            };
            let x = |value| 2.0 * value as f32 / output.width as f32 - 1.0;
            let y = |value| 1.0 - 2.0 * value as f32 / output.height as f32;
            let [left, right] = [x(rect.x), x(rect.right())];
            let [top, bottom] = [y(rect.y), y(rect.bottom())];
            let alpha = quad.color.w.clamp(0.0, 1.0);
            let linear_premul = quad.color.truncate() * alpha;
            let rgb = if self.output_format.is_srgb() {
                linear_premul
            } else {
                linear_premul.map(linear_to_srgb)
            };
            let color = rgb.extend(alpha).to_array();
            for position in [
                [left, top],
                [left, bottom],
                [right, top],
                [right, top],
                [left, bottom],
                [right, bottom],
            ] {
                vertices.push(HudVertex { position, color });
            }
        }
        if vertices.is_empty() {
            return false;
        }
        let buffer = buffer(
            &self.device,
            "HUD vertices",
            wgpu::BufferUsages::VERTEX,
            &vertices,
        );
        let colors = [Some(color_attachment(output.view, wgpu::LoadOp::Load))];
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("full resolution HUD"),
            color_attachments: &colors,
            ..Default::default()
        });
        pass.set_pipeline(&self.pipelines.hud);
        pass.set_vertex_buffer(0, buffer.slice(..));
        pass.draw(0..vertices.len() as u32, 0..1);
        true
    }
}

fn validate_settings(device: &wgpu::Device, settings: RenderSettings) -> Result<(), RenderError> {
    if !(0.25..=1.0).contains(&settings.render_scale)
        || !(0.05..=16.0).contains(&settings.exposure)
        || !(0.0..=0.5).contains(&settings.bloom)
        || !settings.shadow_size.is_power_of_two()
        || !(1..=2).contains(&settings.shadow_cascades)
        || settings.shadow_size > device.limits().max_texture_dimension_2d
        || settings.reference_height == 0
    {
        return Err(RenderError::Invalid("quality settings"));
    }
    Ok(())
}

fn validate_graph() -> Result<(), RenderError> {
    const SHADOW: Resource = Resource {
        key: "sun",
        format: Format::Depth,
    };
    const DEPTH: Resource = Resource {
        key: "scene depth",
        format: Format::Depth,
    };
    const OPAQUE: Resource = Resource {
        key: "opaque color",
        format: Format::LinearHdr,
    };
    const COMPOSITE: Resource = Resource {
        key: "transparent composite",
        format: Format::LinearHdr,
    };
    const MAPPED: Resource = Resource {
        key: "tone mapped",
        format: Format::Output,
    };
    const SCREEN: Resource = Resource {
        key: "screen",
        format: Format::Output,
    };
    let order = order_passes(
        &[],
        &[
            Pass {
                key: "shadow",
                reads: &[],
                writes: &[SHADOW],
            },
            Pass {
                key: "opaque",
                reads: &[SHADOW],
                writes: &[DEPTH, OPAQUE],
            },
            Pass {
                key: "blend",
                reads: &[DEPTH, OPAQUE],
                writes: &[COMPOSITE],
            },
            Pass {
                key: "post",
                reads: &[DEPTH, COMPOSITE],
                writes: &[MAPPED],
            },
            Pass {
                key: "hud",
                reads: &[MAPPED],
                writes: &[SCREEN],
            },
        ],
    )?;
    if order != ["shadow", "opaque", "blend", "post", "hud"] {
        return Err(RenderError::Invalid("unsupported frame pass order"));
    }
    Ok(())
}

fn color_attachment(
    view: &wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
) -> wgpu::RenderPassColorAttachment<'_> {
    wgpu::RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
            load,
            store: wgpu::StoreOp::Store,
        },
    }
}

fn depth_attachment(
    view: &wgpu::TextureView,
    write: bool,
) -> wgpu::RenderPassDepthStencilAttachment<'_> {
    wgpu::RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(wgpu::Operations {
            load: if write {
                wgpu::LoadOp::Clear(1.0)
            } else {
                wgpu::LoadOp::Load
            },
            store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
    }
}

fn fit_sun(camera: CameraFrame, sun: Sun, span: f32, size: u32) -> Mat4 {
    let direction = sun.direction.normalize();
    let (_, forward) = camera.camera.center_ray();
    let center = camera.camera.pose.position() + forward * span * 0.35;
    let up = if direction.dot(Vec3::Y).abs() > 0.95 {
        Vec3::Z
    } else {
        Vec3::Y
    };
    let light = Mat4::look_at_rh(direction * span * 2.0, Vec3::ZERO, up);
    let local = light.transform_point3(center);
    let texel = 2.0 * span / size as f32;
    let x = (local.x / texel).round() * texel;
    let y = (local.y / texel).round() * texel;
    let z = -local.z;
    Mat4::orthographic_rh(
        x - span,
        x + span,
        y - span,
        y + span,
        z - span * 2.0,
        z + span * 2.0,
    ) * light
}

pub fn select_lights(lights: &[PointLight], eye: Vec3) -> Vec<PointLight> {
    let mut ranked = lights.to_vec();
    ranked.sort_unstable_by(|a, b| {
        let score = |light: &PointLight| {
            let d2 = light.position.distance_squared(eye);
            let r2 = (light.range * light.range).max(1e-6);
            let ratio = (d2 / r2).min(1.0);
            let cutoff = (1.0 - ratio * ratio).max(0.0);
            let range_factor = if d2 <= r2 {
                0.2 + 0.8 * cutoff * cutoff
            } else {
                (r2 / (d2 + 1e-4)) * 0.05
            };
            light.intensity.max_element() * range_factor / (d2 + 1.0)
        };
        b.priority
            .cmp(&a.priority)
            .then(score(b).total_cmp(&score(a)))
            .then(a.id.cmp(&b.id))
    });
    ranked.truncate(MAX_POINT_LIGHTS);
    ranked
}

fn light_indices(lights: &[PointLight], draw: Draw) -> [u32; 4] {
    let mut candidates: Vec<_> = lights
        .iter()
        .enumerate()
        .filter_map(|(index, light)| {
            let distance = (light.position.distance(draw.center) - draw.radius).max(0.0);
            (distance < light.range).then_some((
                index,
                light.priority,
                light.intensity.max_element() / (1.0 + distance * distance),
                light.id,
            ))
        })
        .collect();
    candidates.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(b.2.total_cmp(&a.2)).then(a.3.cmp(&b.3)));
    let mut out = [u32::MAX; 4];
    for (slot, (index, ..)) in out.iter_mut().zip(candidates) {
        *slot = index as u32;
    }
    out
}

struct Batch {
    material: MaterialId,
    mesh: MeshId,
    range: Range<u32>,
}

fn batches(
    draws: &[Draw],
    data: &mut Vec<InstanceData>,
    lights: &[PointLight],
    merge: bool,
    compute_lights: bool,
) -> Result<Vec<Batch>, RenderError> {
    let mut result: Vec<Batch> = Vec::new();
    for &draw in draws {
        let index =
            u32::try_from(data.len()).map_err(|_| RenderError::Invalid("too many instances"))?;
        let end = index
            .checked_add(1)
            .ok_or(RenderError::Invalid("too many instances"))?;
        data.push(InstanceData {
            model: draw.model.to_cols_array_2d(),
            lights: if compute_lights {
                light_indices(lights, draw)
            } else {
                [u32::MAX; 4]
            },
        });
        if let Some(batch) = result
            .last_mut()
            .filter(|batch| merge && batch.material == draw.material && batch.mesh == draw.mesh)
        {
            batch.range.end = end;
        } else {
            result.push(Batch {
                material: draw.material,
                mesh: draw.mesh,
                range: index..end,
            });
        }
    }
    Ok(result)
}

fn scaled(value: u32, factor: f32) -> u32 {
    (value as f32 * factor).round().max(1.0) as u32
}

fn resize_targets(device: &wgpu::Device, targets: &mut Option<Targets>, width: u32, height: u32) {
    if targets
        .as_ref()
        .is_some_and(|t| (t.width, t.height) == (width, height))
    {
        return;
    }
    *targets = Some(Targets {
        width,
        height,
        color: render_texture(device, "linear scene color", width, height, HDR),
        depth: render_texture(device, "scene depth", width, height, DEPTH),
    });
}

fn render_texture(
    device: &wgpu::Device,
    label: &str,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

fn buffer<T: Pod>(
    device: &wgpu::Device,
    label: &str,
    usage: wgpu::BufferUsages,
    data: &[T],
) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents: bytemuck::cast_slice(data),
        usage,
    })
}

fn bind(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    resources: &[wgpu::BindingResource<'_>],
) -> wgpu::BindGroup {
    let entries: Vec<_> = resources
        .iter()
        .enumerate()
        .map(|(index, resource)| wgpu::BindGroupEntry {
            binding: index as u32,
            resource: resource.clone(),
        })
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &entries,
    })
}

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn downsample_rgba8(src: &[u8], w: u32, h: u32, srgb: bool) -> (u32, u32, Vec<u8>) {
    let nw = (w / 2).max(1);
    let nh = (h / 2).max(1);
    let mut dst = vec![0u8; (nw * nh * 4) as usize];
    for y in 0..nh {
        for x in 0..nw {
            let sx = (x * 2).min(w - 1);
            let sy = (y * 2).min(h - 1);
            let sx1 = (sx + 1).min(w - 1);
            let sy1 = (sy + 1).min(h - 1);
            let mut acc = [0.0f32; 4];
            for (px, py) in [(sx, sy), (sx1, sy), (sx, sy1), (sx1, sy1)] {
                let i = ((py * w + px) * 4) as usize;
                for c in 0..3 {
                    let v = f32::from(src[i + c]) / 255.0;
                    acc[c] += if srgb { srgb_to_linear(v) } else { v };
                }
                acc[3] += f32::from(src[i + 3]) / 255.0;
            }
            for v in &mut acc {
                *v *= 0.25;
            }
            let out = ((y * nw + x) * 4) as usize;
            if srgb {
                for c in 0..3 {
                    dst[out + c] = (linear_to_srgb(acc[c]).clamp(0.0, 1.0) * 255.0).round() as u8;
                }
            } else {
                // Re-normalize tangent-space normal maps to prevent specular flattening.
                let n = Vec3::new(acc[0] * 2.0 - 1.0, acc[1] * 2.0 - 1.0, acc[2] * 2.0 - 1.0);
                let u = n.try_normalize().unwrap_or(Vec3::Z);
                dst[out] = ((u.x * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
                dst[out + 1] = ((u.y * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
                dst[out + 2] = ((u.z * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
            }
            dst[out + 3] = (acc[3].clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
    (nw, nh, dst)
}

fn upload_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    source: Option<&Texture>,
    srgb: bool,
) -> wgpu::TextureView {
    let fallback = if srgb {
        [255, 255, 255, 255]
    } else {
        [128, 128, 255, 255]
    };
    let (width, height, bytes) = source.map_or((1, 1, &fallback[..]), |tex| {
        (tex.width, tex.height, tex.rgba8.as_slice())
    });
    let mip_level_count = 32 - width.max(height).leading_zeros();
    let size = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("material map"),
        size,
        mip_level_count,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: if srgb {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        },
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let mut mip_w = width;
    let mut mip_h = height;
    let mut level_owned: Option<Vec<u8>> = None;
    for level in 0..mip_level_count {
        let data = level_owned.as_deref().unwrap_or(bytes);
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: level,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(mip_w * 4),
                rows_per_image: Some(mip_h),
            },
            wgpu::Extent3d {
                width: mip_w,
                height: mip_h,
                depth_or_array_layers: 1,
            },
        );
        if level + 1 < mip_level_count {
            let (nw, nh, next) = downsample_rgba8(data, mip_w, mip_h, srgb);
            mip_w = nw;
            mip_h = nh;
            level_owned = Some(next);
        }
    }
    texture.create_view(&Default::default())
}

fn material_group(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    white: &wgpu::TextureView,
    neutral: &wgpu::TextureView,
    material: &Material,
) -> wgpu::BindGroup {
    let cutoff = match material.alpha {
        AlphaMode::Mask(threshold) => threshold,
        _ => -1.0,
    };
    let uniform = buffer(
        device,
        "material parameters",
        wgpu::BufferUsages::UNIFORM,
        &[MaterialUniform {
            base: material.base_color.to_array(),
            emissive: material
                .emissive
                .extend(f32::from(material.alpha == AlphaMode::Blend))
                .to_array(),
            surface: [
                material.roughness,
                material.metallic,
                cutoff,
                f32::from(material.normal_map.is_some()),
            ],
        }],
    );
    let base = material
        .base_map
        .as_ref()
        .map(|map| upload_texture(device, queue, Some(map), true));
    let normal = material
        .normal_map
        .as_ref()
        .map(|map| upload_texture(device, queue, Some(map), false));
    bind(
        device,
        layout,
        &[
            uniform.as_entire_binding(),
            wgpu::BindingResource::TextureView(base.as_ref().unwrap_or(white)),
            wgpu::BindingResource::TextureView(normal.as_ref().unwrap_or(neutral)),
            wgpu::BindingResource::Sampler(sampler),
        ],
    )
}

fn linear_to_srgb(value: f32) -> f32 {
    if value <= 0.0031308 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    }
}

impl Pipelines {
    fn new(device: &wgpu::Device, output: wgpu::TextureFormat) -> Self {
        use wgpu::{
            BindingType as Binding, SamplerBindingType as Sampler, ShaderStages as Stage,
            TextureSampleType as Sample,
        };
        let uniform = Binding::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        let texture = |sample_type| Binding::Texture {
            sample_type,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let shadow_layout = layout(device, &[(Stage::VERTEX, uniform)]);
        let world_layout = layout(
            device,
            &[
                (Stage::VERTEX_FRAGMENT, uniform),
                (
                    Stage::FRAGMENT,
                    Binding::Texture {
                        sample_type: Sample::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                ),
                (Stage::FRAGMENT, Binding::Sampler(Sampler::Comparison)),
                (
                    Stage::FRAGMENT,
                    Binding::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
            ],
        );
        let material_layout = layout(
            device,
            &[
                (Stage::FRAGMENT, uniform),
                (Stage::FRAGMENT, texture(Sample::Float { filterable: true })),
                (Stage::FRAGMENT, texture(Sample::Float { filterable: true })),
                (Stage::FRAGMENT, Binding::Sampler(Sampler::Filtering)),
            ],
        );
        let post_layout = layout(
            device,
            &[
                (Stage::FRAGMENT, uniform),
                (Stage::FRAGMENT, texture(Sample::Float { filterable: true })),
                (Stage::FRAGMENT, texture(Sample::Depth)),
                (Stage::FRAGMENT, Binding::Sampler(Sampler::Filtering)),
            ],
        );
        let world_shader = shader(
            device,
            "forward PBR and shadow",
            include_str!("shaders/world.wgsl"),
        );
        let post_shader = shader(device, "post-processing", include_str!("shaders/post.wgsl"));
        let hud_shader = shader(device, "HUD", include_str!("shaders/hud.wgsl"));
        let world_buffers = [
            wgpu::VertexBufferLayout {
                array_stride: size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &VERTEX,
            },
            wgpu::VertexBufferLayout {
                array_stride: size_of::<InstanceData>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &INSTANCE,
            },
        ];
        let depth = |write, bias| wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(write),
            depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: Default::default(),
            bias,
        };
        let color = |format, blend| {
            Some(wgpu::ColorTargetState {
                format,
                blend,
                write_mask: wgpu::ColorWrites::ALL,
            })
        };
        let premultiplied = Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
        let shadow = pipeline(
            device,
            &world_shader,
            &[&shadow_layout, &material_layout],
            "shadow_vertex",
            "shadow_fragment",
            &world_buffers,
            &[],
            Some(depth(
                true,
                wgpu::DepthBiasState {
                    constant: 2,
                    slope_scale: 1.5,
                    clamp: 0.0,
                },
            )),
            true,
        );
        let opaque = pipeline(
            device,
            &world_shader,
            &[&world_layout, &material_layout],
            "world_vertex",
            "world_fragment",
            &world_buffers,
            &[color(HDR, None)],
            Some(depth(true, Default::default())),
            true,
        );
        let blend = pipeline(
            device,
            &world_shader,
            &[&world_layout, &material_layout],
            "world_vertex",
            "world_fragment",
            &world_buffers,
            &[color(HDR, premultiplied)],
            Some(depth(false, Default::default())),
            true,
        );
        let post = pipeline(
            device,
            &post_shader,
            &[&post_layout],
            "fullscreen",
            "tone_map",
            &[],
            &[color(output, None)],
            None,
            false,
        );
        let hud_buffers = [wgpu::VertexBufferLayout {
            array_stride: size_of::<HudVertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &HUD,
        }];
        let hud = pipeline(
            device,
            &hud_shader,
            &[],
            "hud_vertex",
            "hud_fragment",
            &hud_buffers,
            &[color(output, premultiplied)],
            None,
            false,
        );
        Self {
            shadow_layout,
            world_layout,
            material_layout,
            post_layout,
            shadow,
            opaque,
            blend,
            post,
            hud,
        }
    }
}

fn layout(
    device: &wgpu::Device,
    bindings: &[(wgpu::ShaderStages, wgpu::BindingType)],
) -> wgpu::BindGroupLayout {
    let entries: Vec<_> = bindings
        .iter()
        .enumerate()
        .map(|(index, &(visibility, ty))| wgpu::BindGroupLayoutEntry {
            binding: index as u32,
            visibility,
            ty,
            count: None,
        })
        .collect();
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &entries,
    })
}

fn shader(device: &wgpu::Device, label: &str, source: &str) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    })
}

#[allow(clippy::too_many_arguments)]
fn pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    layouts: &[&wgpu::BindGroupLayout],
    vertex: &str,
    fragment: &str,
    buffers: &[wgpu::VertexBufferLayout<'_>],
    targets: &[Option<wgpu::ColorTargetState>],
    depth: Option<wgpu::DepthStencilState>,
    cull: bool,
) -> wgpu::RenderPipeline {
    let layouts: Vec<_> = layouts.iter().copied().map(Some).collect();
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(vertex),
        bind_group_layouts: &layouts,
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(fragment),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some(vertex),
            compilation_options: Default::default(),
            buffers,
        },
        primitive: wgpu::PrimitiveState {
            cull_mode: cull.then_some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: depth,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fragment),
            compilation_options: Default::default(),
            targets,
        }),
        multiview_mask: None,
        cache: None,
    })
}
