//! Viewport coordinate conversion, navigation-vs-manipulation capture priority,
//! BVH ray picking, drift-free gizmo dragging, and deterministic grid snapping
//! (`docs/logic/11.1`).

use crate::ToolError;
use crate::project::ObjectId;
use glam::{Mat4, Vec3};
use rg_core::{Aabb, Bvh};
use rg_infra::math::CanonicalTransform;

/// Viewport / safe-area conversion parameters (`docs/logic/11.1`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenToRayParams {
    /// Viewport logical origin `(x, y)` inside the safe area.
    pub viewport_xy: [f32; 2],
    /// Viewport logical size `(width, height)`.
    pub viewport_wh: [f32; 2],
    /// Display density multiplier.
    pub pixel_density: f32,
    /// Orientation in degrees (0, 90, 180, 270).
    pub orientation_deg: u16,
    /// Inverse view-projection matrix mapping NDC `[x, y in -1..1, z in 0..1]` to world space.
    pub inverse_view_projection: Mat4,
}

/// Converts a physical screen pointer point into a world-space `(origin, unit_direction)` ray.
/// Rejects zero viewports, out-of-viewport pointers, and singular matrices.
pub fn screen_to_world_ray(
    params: &ScreenToRayParams,
    physical_xy: [f32; 2],
) -> Result<(Vec3, Vec3), ToolError> {
    if !params.pixel_density.is_finite()
        || params.pixel_density <= 0.0
        || params.viewport_wh[0] <= 0.0
        || params.viewport_wh[1] <= 0.0
        || !params.inverse_view_projection.is_finite()
    {
        return Err(ToolError::Invalid(
            "invalid viewport or camera matrix".into(),
        ));
    }
    let lx = physical_xy[0] / params.pixel_density - params.viewport_xy[0];
    let ly = physical_xy[1] / params.pixel_density - params.viewport_xy[1];
    if lx < 0.0 || ly < 0.0 || lx > params.viewport_wh[0] || ly > params.viewport_wh[1] {
        return Err(ToolError::Invalid("pointer outside active viewport".into()));
    }
    let u = lx / params.viewport_wh[0];
    let v = ly / params.viewport_wh[1];
    let (rx, ry) = match params.orientation_deg % 360 {
        90 => (v, 1.0 - u),
        180 => (1.0 - u, 1.0 - v),
        270 => (1.0 - v, u),
        _ => (u, v),
    };
    let ndc_x = rx * 2.0 - 1.0;
    let ndc_y = 1.0 - ry * 2.0;
    let near_p = params
        .inverse_view_projection
        .project_point3(Vec3::new(ndc_x, ndc_y, 0.0));
    let far_p = params
        .inverse_view_projection
        .project_point3(Vec3::new(ndc_x, ndc_y, 1.0));
    let dir = (far_p - near_p)
        .try_normalize()
        .ok_or_else(|| ToolError::Invalid("degenerate ray direction".into()))?;
    Ok((near_p, dir))
}

/// Active gesture ownership arbiter ensuring handles/panels beat scene picking and
/// multi-finger orbit never places an object (`docs/logic/11.1`).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum GestureMode {
    /// Idle; eligible to begin a new gesture.
    #[default]
    Idle,
    /// Panel UI owns the pointer stream.
    UiPanel,
    /// Gizmo handle owns manipulation.
    GizmoHandle,
    /// Two-finger camera orbit / zoom owns navigation.
    OrbitNavigation,
    /// Scene placement/pick owns the single pointer.
    ScenePick,
}

/// Input target priority arbiter for touch and desktop viewports.
#[derive(Debug, Default, Clone, Copy)]
pub struct GestureCapture {
    mode: GestureMode,
    active_pointers: u32,
}

impl GestureCapture {
    /// Arbitrates gesture start with priority: UI panel > Gizmo handle > Orbit (2+ touches) > Scene pick.
    pub fn begin_pointer(
        &mut self,
        over_panel: bool,
        over_gizmo: bool,
        pointer_count: u32,
    ) -> GestureMode {
        self.active_pointers = pointer_count;
        if pointer_count >= 2 && !matches!(self.mode, GestureMode::UiPanel) {
            self.mode = GestureMode::OrbitNavigation;
            return self.mode;
        }
        if self.mode == GestureMode::Idle {
            self.mode = if over_panel {
                GestureMode::UiPanel
            } else if over_gizmo {
                GestureMode::GizmoHandle
            } else {
                GestureMode::ScenePick
            };
        }
        self.mode
    }

    /// Returns whether scene placement is permitted right now (never during orbit/panel/gizmo).
    pub const fn allow_scene_placement(&self) -> bool {
        matches!(self.mode, GestureMode::ScenePick) && self.active_pointers == 1
    }

    /// Ends gesture ownership when all pointers lift or cancel.
    pub fn end_pointer(&mut self, remaining_pointers: u32) {
        self.active_pointers = remaining_pointers;
        if remaining_pointers == 0 {
            self.mode = GestureMode::Idle;
        }
    }
}

/// Deterministic ray-AABB intersection distance (`>= 0.0`).
fn ray_aabb(origin: Vec3, dir: Vec3, aabb: Aabb) -> Option<f32> {
    if !origin.is_finite() || !dir.is_finite() {
        return None;
    }
    let mut tmin = 0.0f32;
    let mut tmax = f32::INFINITY;
    for i in 0..3 {
        let d = dir[i];
        let o = origin[i];
        if d.abs() < 1e-8 {
            if o < aabb.min()[i] || o > aabb.max()[i] {
                return None;
            }
        } else {
            let inv = 1.0 / d;
            let mut t1 = (aabb.min()[i] - o) * inv;
            let mut t2 = (aabb.max()[i] - o) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    (tmax >= 0.0 && tmin.is_finite()).then_some(tmin)
}

/// Picks the nearest selectable object in a [`Bvh<ObjectId>`] with deterministic ID tie-breaking.
pub fn pick_scene_bvh(
    bvh: &Bvh<ObjectId>,
    bounds_of: impl Fn(ObjectId) -> Option<Aabb>,
    origin: Vec3,
    dir: Vec3,
    tie_eps_m: f32,
) -> Option<(ObjectId, f32)> {
    let unit_dir = dir.try_normalize()?;
    let mut best: Option<(ObjectId, f32)> = None;
    bvh.visit(
        |aabb| ray_aabb(origin, unit_dir, aabb).is_some(),
        |id| {
            if let Some(aabb) = bounds_of(id)
                && let Some(t) = ray_aabb(origin, unit_dir, aabb)
            {
                let replace = match best {
                    None => true,
                    Some((bid, bt)) => {
                        if (t - bt).abs() <= tie_eps_m {
                            id < bid
                        } else {
                            t < bt
                        }
                    }
                };
                if replace {
                    best = Some((id, t));
                }
            }
        },
    );
    best
}

/// Snaps `value` to `step` using deterministic round-half-away-from-zero tie breaking (`11.1`).
pub fn snap_to_grid(value: f32, step: f32) -> f32 {
    if !value.is_finite() || !step.is_finite() || step <= 0.0 {
        return value;
    }
    let ratio = f64::from(value) / f64::from(step);
    let snapped = if ratio >= 0.0 {
        (ratio + 0.5).floor()
    } else {
        (ratio - 0.5).ceil()
    };
    (snapped * f64::from(step)) as f32
}

/// Gizmo drag constraint mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GizmoConstraint {
    /// Translate along one unit axis.
    TranslateAxis(Vec3),
    /// Translate inside a plane defined by its unit normal.
    TranslatePlane(Vec3),
}

/// Drift-free manipulation session that snapshots original poses and always recomputes
/// offsets from the original pose (`docs/logic/11.1`).
#[derive(Debug, Clone)]
pub struct DragSession {
    /// Base project revision captured at drag start.
    pub base_revision: u64,
    /// Original transform snapshot.
    pub original: CanonicalTransform,
    /// Last accepted preview transform (retained on nearly parallel rays).
    pub last_valid: CanonicalTransform,
    /// Constraint axis or plane.
    pub constraint: GizmoConstraint,
    /// Initial anchor point captured on drag start.
    anchor: Vec3,
    /// Grid step in meters (`0.0` disables snapping).
    pub grid_step_m: f32,
}

impl DragSession {
    /// Begins a drag session from `original`, returning `None` if ray is nearly parallel to constraint.
    pub fn begin(
        base_revision: u64,
        original: CanonicalTransform,
        constraint: GizmoConstraint,
        ray_origin: Vec3,
        ray_dir: Vec3,
        grid_step_m: f32,
    ) -> Option<Self> {
        let anchor = intersect_constraint(original.translation, constraint, ray_origin, ray_dir)?;
        Some(Self {
            base_revision,
            original,
            last_valid: original,
            constraint,
            anchor,
            grid_step_m,
        })
    }

    /// Updates preview transform strictly from `original` (zero accumulated drift).
    /// Retains `last_valid` if ray becomes nearly parallel.
    pub fn update(&mut self, ray_origin: Vec3, ray_dir: Vec3) -> CanonicalTransform {
        if let Some(hit) = intersect_constraint(
            self.original.translation,
            self.constraint,
            ray_origin,
            ray_dir,
        ) {
            let raw_delta = hit - self.anchor;
            let snapped_delta = if self.grid_step_m > 0.0 {
                Vec3::new(
                    snap_to_grid(raw_delta.x, self.grid_step_m),
                    snap_to_grid(raw_delta.y, self.grid_step_m),
                    snap_to_grid(raw_delta.z, self.grid_step_m),
                )
            } else {
                raw_delta
            };
            let pos = self.original.translation + snapped_delta;
            if let Ok(t) = CanonicalTransform::new(pos, self.original.rotation, self.original.scale)
            {
                self.last_valid = t;
            }
        }
        self.last_valid
    }

    /// Cancels drag and restores the original snapshot.
    pub const fn cancel(self) -> CanonicalTransform {
        self.original
    }
}

fn intersect_constraint(
    origin_pt: Vec3,
    constraint: GizmoConstraint,
    ray_o: Vec3,
    ray_d: Vec3,
) -> Option<Vec3> {
    let rd = ray_d.try_normalize()?;
    match constraint {
        GizmoConstraint::TranslatePlane(normal) => {
            let n = normal.try_normalize()?;
            let denom = rd.dot(n);
            if denom.abs() < 1e-4 {
                return None; // Nearly parallel ray rejected.
            }
            let t = (origin_pt - ray_o).dot(n) / denom;
            (t.is_finite() && t >= 0.0).then_some(ray_o + rd * t)
        }
        GizmoConstraint::TranslateAxis(axis) => {
            let a = axis.try_normalize()?;
            let b = a.dot(rd);
            let denom = 1.0 - b * b;
            if denom.abs() < 1e-4 {
                return None; // Ray nearly parallel to axis rejected.
            }
            let w0 = origin_pt - ray_o;
            let d = a.dot(w0);
            let e = rd.dot(w0);
            let s = (b * e - d) / denom;
            let pt = origin_pt + a * s;
            pt.is_finite().then_some(pt)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orbit_blocks_placement_and_drag_recomputes_without_drift() {
        let mut cap = GestureCapture::default();
        assert_eq!(
            cap.begin_pointer(false, false, 2),
            GestureMode::OrbitNavigation
        );
        assert!(!cap.allow_scene_placement());
        cap.end_pointer(0);
        assert_eq!(cap.begin_pointer(false, true, 1), GestureMode::GizmoHandle);
        assert!(!cap.allow_scene_placement());

        let orig = CanonicalTransform::IDENTITY;
        let mut drag = DragSession::begin(
            1,
            orig,
            GizmoConstraint::TranslatePlane(Vec3::Y),
            Vec3::new(0.0, 5.0, 0.0),
            Vec3::NEG_Y,
            0.5,
        )
        .unwrap();
        // Repeated small moves never drift; nearly parallel ray retains last valid.
        let p1 = drag.update(Vec3::new(1.3, 5.0, 0.0), Vec3::NEG_Y);
        assert!((p1.translation.x - 1.5).abs() < 1e-5);
        let p_parallel = drag.update(Vec3::new(50.0, 5.0, 0.0), Vec3::X);
        assert_eq!(p_parallel.translation, p1.translation);
        assert_eq!(drag.cancel().translation, Vec3::ZERO);
    }

    #[test]
    fn grid_snap_uses_half_away_from_zero() {
        assert_eq!(snap_to_grid(0.25, 0.5), 0.5);
        assert_eq!(snap_to_grid(-0.25, 0.5), -0.5);
    }
}
