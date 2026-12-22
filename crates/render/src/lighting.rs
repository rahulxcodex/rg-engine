//! CPU-built forward light clusters. Shading selects a tile and logarithmic depth slice.
use crate::{CameraFrame, PointLight, Projection};

pub(crate) const CLUSTER_X: usize = 12;
pub(crate) const CLUSTER_Y: usize = 8;
pub(crate) const CLUSTER_Z: usize = 12;
pub(crate) const CLUSTER_CAPACITY: usize = 8;

pub(crate) struct Clusters {
    pub indices: Vec<[u32; CLUSTER_CAPACITY]>,
    pub overflow: usize,
}

pub(crate) fn cluster_lights(camera: CameraFrame, lights: &[PointLight]) -> Clusters {
    let near = camera.camera.near;
    let far = camera.camera.far;
    let projection = camera.view_projection * camera.view.inverse();
    let perspective = matches!(camera.camera.projection, Projection::Perspective { .. });
    let lights: Vec<_> = lights
        .iter()
        .map(|&light| (light, camera.view.transform_point3(light.position)))
        .collect();
    let mut indices = Vec::with_capacity(CLUSTER_X * CLUSTER_Y * CLUSTER_Z);
    let mut overflow = 0;

    for z in 0..CLUSTER_Z {
        let depth = |slice| near * (far / near).powf(slice as f32 / CLUSTER_Z as f32);
        let depths = [depth(z), depth(z + 1)];
        for y in 0..CLUSTER_Y {
            let row = |tile| 1.0 - 2.0 * tile as f32 / CLUSTER_Y as f32;
            for x in 0..CLUSTER_X {
                let col = |tile| 2.0 * tile as f32 / CLUSTER_X as f32 - 1.0;
                let mut min = glam::Vec3::splat(f32::INFINITY);
                let mut max = glam::Vec3::splat(f32::NEG_INFINITY);
                for d in depths {
                    let scale = if perspective { d } else { 1.0 };
                    for ny in [row(y), row(y + 1)] {
                        for nx in [col(x), col(x + 1)] {
                            let p = glam::Vec3::new(
                                nx * scale / projection.x_axis.x,
                                ny * scale / projection.y_axis.y,
                                -d,
                            );
                            min = min.min(p);
                            max = max.max(p);
                        }
                    }
                }
                let mut ranked = Vec::new();
                for (index, &(light, position)) in lights.iter().enumerate() {
                    let distance_sq = position.distance_squared(position.clamp(min, max));
                    let range_sq = (light.range * light.range).max(1e-6);
                    if distance_sq <= range_sq {
                        let ratio = distance_sq / range_sq;
                        let cutoff = (1.0 - ratio * ratio).max(0.0);
                        let attenuation = cutoff * cutoff / distance_sq.max(0.05);
                        let strength = light.intensity.max_element() * attenuation;
                        ranked.push((index, light.priority, strength, light.id));
                    }
                }
                ranked.sort_unstable_by(|a, b| {
                    b.1.cmp(&a.1).then(b.2.total_cmp(&a.2)).then(a.3.cmp(&b.3))
                });
                overflow += ranked.len().saturating_sub(CLUSTER_CAPACITY);
                let mut members = [u32::MAX; CLUSTER_CAPACITY];
                for (slot, (index, ..)) in members.iter_mut().zip(ranked) {
                    *slot = index as u32;
                }
                indices.push(members);
            }
        }
    }

    Clusters { indices, overflow }
}
