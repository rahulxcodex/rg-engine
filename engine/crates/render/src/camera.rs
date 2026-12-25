use crate::RenderError;
use glam::{Mat4, Vec2, Vec3, Vec4};
use rg_core::{Aabb, EntityId, Pose};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Projection {
    Perspective {
        vertical_fov: f32,
        magnification: f32,
    },
    Orthographic {
        height: f32,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct Camera {
    pub id: EntityId,
    pub revision: u64,
    pub pose: Pose,
    pub projection: Projection,
    pub near: f32,
    pub far: f32,
    pub aspect_cap: f32,
}

impl Camera {
    pub fn frame(self, width: u32, height: u32) -> Result<CameraFrame, RenderError> {
        if width == 0
            || height == 0
            || !self.near.is_finite()
            || !self.far.is_finite()
            || self.near <= 0.0
            || self.far <= self.near
            || self.far - self.near < 1e-4
            || !self.aspect_cap.is_finite()
            || self.aspect_cap < 1.0
        {
            return Err(RenderError::Invalid("camera range or viewport"));
        }
        let capped_width =
            ((height as f64 * self.aspect_cap as f64).floor() as u32).clamp(1, width);
        let viewport = Viewport {
            x: (width - capped_width) / 2,
            y: 0,
            width: capped_width,
            height,
        };
        let aspect = viewport.width as f32 / viewport.height as f32;
        let (projection, projection_scale) = match self.projection {
            Projection::Perspective {
                vertical_fov,
                magnification,
            } if vertical_fov.is_finite()
                && (0.01..3.12).contains(&vertical_fov)
                && magnification.is_finite()
                && (1.0..=128.0).contains(&magnification) =>
            {
                let half_tan = (vertical_fov * 0.5).tan() / magnification;
                (
                    Mat4::perspective_rh(2.0 * half_tan.atan(), aspect, self.near, self.far),
                    half_tan.recip(),
                )
            }
            Projection::Orthographic { height } if height.is_finite() && height > 0.0 => {
                let half = height * 0.5;
                (
                    Mat4::orthographic_rh(
                        -half * aspect,
                        half * aspect,
                        -half,
                        half,
                        self.near,
                        self.far,
                    ),
                    2.0 / height,
                )
            }
            _ => return Err(RenderError::Invalid("projection")),
        };
        let view =
            Mat4::from_rotation_translation(self.pose.rotation(), self.pose.position()).inverse();
        let view_projection = projection * view;
        let inverse_view_projection = view_projection.inverse();
        if !inverse_view_projection.is_finite() {
            return Err(RenderError::Invalid("camera matrix"));
        }

        Ok(CameraFrame {
            camera: self,
            viewport,
            view,
            view_projection,
            inverse_view_projection,
            projection_scale,
        })
    }

    pub fn center_ray(self) -> (Vec3, Vec3) {
        (self.pose.position(), self.pose.rotation() * Vec3::NEG_Z)
    }

    /// Builds an orthographic mapping from a safe screen viewport into logical UI units `(0..w, 0..h)`
    /// (`logic/01.1`).
    pub fn orthographic_safe_viewport(
        safe: Viewport,
        logical_width: f32,
        logical_height: f32,
        near: f32,
        far: f32,
    ) -> Result<Mat4, RenderError> {
        if safe.width == 0
            || safe.height == 0
            || !logical_width.is_finite()
            || !logical_height.is_finite()
            || logical_width <= 0.0
            || logical_height <= 0.0
            || !near.is_finite()
            || !far.is_finite()
            || far <= near
        {
            return Err(RenderError::Invalid("orthographic safe viewport"));
        }
        Ok(Mat4::orthographic_rh(
            0.0,
            logical_width,
            logical_height,
            0.0,
            near,
            far,
        ))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CameraRequest {
    pub camera: Camera,
    pub priority: i16,
    pub expires_after: Option<u64>,
}

/// Requests are already authorized by the view producer. Expiration excludes the given tick.
pub fn choose_camera(requests: &[CameraRequest], tick: u64) -> Option<Camera> {
    requests
        .iter()
        .filter(|r| r.expires_after.is_none_or(|end| tick < end))
        .min_by_key(|r| (std::cmp::Reverse(r.priority), r.camera.id))
        .map(|r| r.camera)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Viewport {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Viewport {
    pub fn right(self) -> u32 {
        self.x.saturating_add(self.width)
    }
    pub fn bottom(self) -> u32 {
        self.y.saturating_add(self.height)
    }

    pub fn intersect(self, other: Self) -> Option<Self> {
        let x = self.x.max(other.x);
        let y = self.y.max(other.y);
        let width = self.right().min(other.right()).saturating_sub(x);
        let height = self.bottom().min(other.bottom()).saturating_sub(y);
        (width != 0 && height != 0).then_some(Self {
            x,
            y,
            width,
            height,
        })
    }

    pub fn contains(self, point: Vec2) -> bool {
        point.x >= self.x as f32
            && point.x < self.right() as f32
            && point.y >= self.y as f32
            && point.y < self.bottom() as f32
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CameraFrame {
    pub camera: Camera,
    pub viewport: Viewport,
    pub view: Mat4,
    pub view_projection: Mat4,
    pub inverse_view_projection: Mat4,
    projection_scale: f32,
}

impl CameraFrame {
    pub fn depth(self, point: Vec3) -> f32 {
        -self.view.transform_point3(point).z
    }

    pub fn projected_diameter(self, bounds: Aabb, reference_height: u32) -> f32 {
        let radius = bounds.half_extents().length();
        let denominator = match self.camera.projection {
            Projection::Perspective { .. } => {
                let d = self.depth(bounds.center());
                if d <= self.camera.near + radius {
                    return f32::INFINITY;
                }
                d
            }
            Projection::Orthographic { .. } => 1.0,
        };
        reference_height as f32 * radius * self.projection_scale / denominator
    }

    pub fn frustum(self) -> Frustum {
        Frustum::from_matrix(self.view_projection)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Frustum([Vec4; 6]);

impl Frustum {
    pub fn from_matrix(matrix: Mat4) -> Self {
        let rows = matrix.transpose().to_cols_array_2d().map(Vec4::from_array);
        let [x, y, z, w] = rows;
        Self([w + x, w - x, w + y, w - y, z, w - z])
    }

    pub fn intersects(self, bounds: Aabb) -> bool {
        self.0
            .iter()
            .all(|p| p.dot(bounds.positive_vertex(p.truncate()).extend(1.0)) >= 0.0)
    }
}
