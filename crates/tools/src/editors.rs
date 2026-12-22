//! Multi-editor dispatch, reverse-dependency invalidation, terrain sculpting, particle caps,
//! UI focus/anchor/touch checks, shader node DAG checks, and stale bake-job rejection
//! (`docs/logic/11.2`).

use crate::project::{ComponentKind, FieldValue, ObjectId, ProjectDocument};
use rg_core::Aabb;
use rg_infra::hash::Sha256Digest;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Specialized editor domain (`docs/logic/11.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EditorKind {
    /// Level blockout, bounds, portals, spawns, checkpoints.
    Level,
    /// Scene hierarchy, inspector, prefab overrides.
    SceneInspector,
    /// PBR material channels and target memory.
    Material,
    /// Typed shader node graph.
    Shader,
    /// Rig, clips, markers, grips.
    Animation,
    /// Heightfield sculpting, smoothing, seams.
    Terrain,
    /// Fractional emission, swept bounds, authoritative smoke invariance.
    Particles,
    /// Anchors, shaped text overflow, focus graph, touch targets.
    Ui,
    /// Script graphs, story branches, quest rules.
    GameplayStory,
    /// Navigation tiles, clearance, AI observation overlays.
    AiNav,
}

/// Severity of an editor diagnostic (`11.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DiagnosticSeverity {
    /// Informational note.
    Info,
    /// Review warning (does not block export unless escalated).
    Warning,
    /// Export-blocking error.
    Error,
}

/// Actionable diagnostic linked to the affected object (`docs/logic/11.2`, `11.4`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// Severity level.
    pub severity: DiagnosticSeverity,
    /// Owning editor domain.
    pub editor: EditorKind,
    /// Affected object ID (`focus_target` focuses the UI camera on this object).
    pub object_id: Option<ObjectId>,
    /// Stable rule code.
    pub rule_id: String,
    /// Measured value description.
    pub measured: String,
    /// Expected bound description.
    pub expected: String,
    /// Plain-language explanation.
    pub message: String,
}

/// Dirty bake artifacts computed on an edit (`docs/logic/11.2`).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DirtyArtifacts {
    /// Editors impacted by the edit.
    pub editors: BTreeSet<EditorKind>,
    /// Grid tile coordinates `(tx, tz)` needing collision/nav rebake.
    pub dirty_tiles: BTreeSet<(i32, i32)>,
    /// Whether acoustic portal reachability must recompute.
    pub dirty_portals: bool,
    /// Whether lighting probes require rebake.
    pub dirty_probes: bool,
    /// Whether sightlines require revalidation.
    pub dirty_sightlines: bool,
}

/// Tags async bake jobs with `(project_revision, tile_input_hash)` so late results after Undo
/// or subsequent edits are deterministically rejected (`docs/logic/11.2`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BakeJobToken {
    /// Tile identifier.
    pub tile: (i32, i32),
    /// Project revision when submitted.
    pub project_revision: u64,
    /// Input hash of the tile geometry at submission.
    pub tile_input_hash: Sha256Digest,
}

/// Tracks active bake submissions and rejects stale results.
#[derive(Debug, Default)]
pub struct BakeJobTracker {
    latest_hash: BTreeMap<(i32, i32), (u64, Sha256Digest)>,
    /// Count of rejected late/stale bake completions.
    pub rejected_stale: u64,
}

impl BakeJobTracker {
    /// Records the latest expected `(project_revision, tile_input_hash)` for `tile`.
    pub fn register_latest(&mut self, token: BakeJobToken) {
        self.latest_hash
            .insert(token.tile, (token.project_revision, token.tile_input_hash));
    }

    /// Returns `true` iff `token` matches the current project revision AND latest tile hash.
    pub fn accept_result(&mut self, token: &BakeJobToken, current_project_rev: u64) -> bool {
        let valid = token.project_revision == current_project_rev
            && self
                .latest_hash
                .get(&token.tile)
                .is_some_and(|&(r, h)| r == token.project_revision && h == token.tile_input_hash);
        if !valid {
            self.rejected_stale = self.rejected_stale.saturating_add(1);
        }
        valid
    }
}

/// Computes dirty level tiles from the union of `old_bounds` and `new_bounds`, expanded by
/// `agent_radius_m + bake_margin_m`, plus adjoining seam neighbors (`docs/logic/11.2`).
pub fn compute_dirty_level_tiles(
    old_bounds: Aabb,
    new_bounds: Aabb,
    agent_radius_m: f32,
    bake_margin_m: f32,
    tile_size_m: f32,
) -> DirtyArtifacts {
    let union = old_bounds.union(new_bounds);
    let pad = (agent_radius_m.max(0.0) + bake_margin_m.max(0.0)).max(0.0);
    let ts = tile_size_m.max(0.5);
    let min_tx = ((union.min().x - pad) / ts).floor() as i32;
    let max_tx = ((union.max().x + pad) / ts).floor() as i32;
    let min_tz = ((union.min().z - pad) / ts).floor() as i32;
    let max_tz = ((union.max().z + pad) / ts).floor() as i32;

    let mut dirty_tiles = BTreeSet::new();
    for tx in (min_tx - 1)..=(max_tx + 1) {
        for tz in (min_tz - 1)..=(max_tz + 1) {
            dirty_tiles.insert((tx, tz));
        }
    }
    let mut editors = BTreeSet::new();
    editors.insert(EditorKind::Level);
    editors.insert(EditorKind::AiNav);
    DirtyArtifacts {
        editors,
        dirty_tiles,
        dirty_portals: true,
        dirty_probes: true,
        dirty_sightlines: true,
    }
}

/// Validates level geometry (flags checkpoints overlapping solid colliders — `11.2`, `11.4`)
/// and scene hierarchy (flags parent cycles, unresolved `ObjRef` fields).
/// Superseded diagnostics clear automatically because validation rebuilds the full report.
pub fn validate_project_editors(doc: &ProjectDocument) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    let mut solids: Vec<(ObjectId, Aabb)> = Vec::new();
    let mut checkpoints: Vec<(ObjectId, Aabb)> = Vec::new();

    for (&id, obj) in &doc.objects {
        // Scene hierarchy cycle check.
        if let Err(err) = doc.world_matrix(id) {
            diags.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                editor: EditorKind::SceneInspector,
                object_id: Some(id),
                rule_id: "scene.parent_cycle".into(),
                measured: err.to_string(),
                expected: "acyclic hierarchy".into(),
                message: format!("Object '{}' participates in a hierarchy cycle", obj.name),
            });
        }
        // Unresolved required ObjRef check.
        for (&comp, fields) in &obj.components {
            for (fk, fv) in fields {
                if let FieldValue::ObjRef(target) = fv
                    && !doc.objects.contains_key(target)
                {
                    diags.push(Diagnostic {
                        severity: DiagnosticSeverity::Error,
                        editor: EditorKind::SceneInspector,
                        object_id: Some(id),
                        rule_id: "scene.unresolved_ref".into(),
                        measured: format!("missing ObjectId({})", target.0),
                        expected: "existing object".into(),
                        message: format!("Field '{fk}' on {:?} references deleted/missing object", comp),
                    });
                }
            }
        }
        let half = obj.local_half_extents();
        let world_aabb = if let Ok(mat) = doc.world_matrix(id) {
            let mut min = glam::Vec3::splat(f32::INFINITY);
            let mut max = glam::Vec3::splat(f32::NEG_INFINITY);
            for sx in [-1.0f32, 1.0] {
                for sy in [-1.0f32, 1.0] {
                    for sz in [-1.0f32, 1.0] {
                        let corner = glam::Vec3::new(half.x * sx, half.y * sy, half.z * sz);
                        let p = mat.transform_point3(corner);
                        min = min.min(p);
                        max = max.max(p);
                    }
                }
            }
            Aabb::new(min, max)
        } else {
            let center = obj.local_transform.translation;
            Aabb::new(center - half, center + half)
        };
        if let Some(aabb) = world_aabb {
            if obj.components.contains_key(&ComponentKind::Collider) {
                let is_solid = match obj.field(ComponentKind::Collider, "solid") {
                    Some(FieldValue::Bool(b)) => *b,
                    _ => true,
                };
                if is_solid {
                    solids.push((id, aabb));
                }
            }
            if obj.components.contains_key(&ComponentKind::Checkpoint) {
                checkpoints.push((id, aabb));
            }
        }
    }

    // Broadphase solid colliders with SAH BVH so large maps scale past O(C * S).
    let solid_map: BTreeMap<ObjectId, Aabb> = solids.iter().copied().collect();
    let bvh = rg_core::Bvh::build(solids);
    for (cp_id, cp_box) in &checkpoints {
        let mut hits = Vec::new();
        bvh.visit(
            |node_box| node_box.intersects(*cp_box),
            |wall_id| {
                if wall_id != *cp_id
                    && let Some(&wall_box) = solid_map.get(&wall_id)
                    && cp_box.intersects(wall_box)
                {
                    hits.push(wall_id);
                }
            },
        );
        hits.sort_unstable();
        for wall_id in hits {
            diags.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                editor: EditorKind::Level,
                object_id: Some(*cp_id),
                rule_id: "level.checkpoint_overlap".into(),
                measured: format!("overlaps solid object {}", wall_id.0),
                expected: "disjoint clear volume".into(),
                message: format!(
                    "Checkpoint {} overlaps solid collider {}",
                    cp_id.0, wall_id.0
                ),
            });
        }
    }
    diags
}

/// Terrain heightfield tile supporting radial brush sculpting, snapshot smoothing,
/// and layer weight normalization (`docs/logic/11.2`).
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainTile {
    /// Grid side length (`width == height`).
    pub size: usize,
    /// Height samples in meters (`size * size`).
    pub heights: Vec<f32>,
    /// Paint layer weights per cell (`[layer0, layer1, layer2, layer3]`, normalized to 1.0).
    pub layers: Vec<[f32; 4]>,
}

impl TerrainTile {
    /// Creates a flat terrain tile at `base_height`.
    pub fn flat(size: usize, base_height: f32) -> Self {
        let s = size.max(2);
        Self {
            size: s,
            heights: vec![base_height; s * s],
            layers: vec![[1.0, 0.0, 0.0, 0.0]; s * s],
        }
    }

    /// Applies a radial falloff brush around `(cx, cz)`.
    pub fn apply_radial_brush(&mut self, cx: f32, cz: f32, radius: f32, delta_h: f32) {
        if !radius.is_finite() || radius <= 0.0 || !delta_h.is_finite() {
            return;
        }
        for z in 0..self.size {
            for x in 0..self.size {
                let d = ((x as f32 - cx).powi(2) + (z as f32 - cz).powi(2)).sqrt();
                if d < radius {
                    let w = 1.0 - d / radius;
                    self.heights[z * self.size + x] += delta_h * w;
                }
            }
        }
    }

    /// Smooths heights reading strictly from an unchanged neighborhood snapshot (`11.2`).
    pub fn smooth_from_snapshot(&mut self, strength: f32) {
        let s = strength.clamp(0.0, 1.0);
        let snap = self.heights.clone();
        for z in 1..self.size - 1 {
            for x in 1..self.size - 1 {
                let avg = (snap[(z - 1) * self.size + x]
                    + snap[(z + 1) * self.size + x]
                    + snap[z * self.size + (x - 1)]
                    + snap[z * self.size + (x + 1)]
                    + snap[z * self.size + x])
                    / 5.0;
                let idx = z * self.size + x;
                self.heights[idx] = snap[idx] + (avg - snap[idx]) * s;
            }
        }
    }

    /// Normalizes all painted layer weights so each cell sums to `1.0`.
    pub fn normalize_layers(&mut self) {
        for w in &mut self.layers {
            let sum: f32 = w.iter().map(|v| v.max(0.0)).sum();
            if sum > 1e-6 {
                for c in w.iter_mut() {
                    *c = c.max(0.0) / sum;
                }
            } else {
                *w = [1.0, 0.0, 0.0, 0.0];
            }
        }
    }

    /// Checks shared border samples match identically with an eastern neighbor tile (`11.2`).
    pub fn seam_matches_east(&self, east: &Self, tol: f32) -> bool {
        if self.size != east.size {
            return false;
        }
        (0..self.size).all(|z| {
            (self.heights[z * self.size + (self.size - 1)] - east.heights[z * east.size]).abs() <= tol
        })
    }
}

/// Particle emitter editor validator enforcing live caps and authoritative smoke invariance (`11.2`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleEmitterSpec {
    /// Emission rate in particles per second.
    pub rate_per_sec: f32,
    /// Particle lifetime in seconds.
    pub lifetime_sec: f32,
    /// Maximum burst count.
    pub burst_count: u32,
    /// Configured live particle cap.
    pub configured_cap: u32,
    /// Whether this emitter drives authoritative smoke occlusion.
    pub authoritative_smoke: bool,
    /// Low-tier smoke radius multiplier (`1.0` required for authoritative smoke!).
    pub low_tier_radius_scale: f32,
}

/// Validates particle emitter bounds and computes steady-state fractional peak count.
pub fn validate_particle_emitter(spec: &ParticleEmitterSpec) -> Result<u32, Diagnostic> {
    if !spec.rate_per_sec.is_finite()
        || !spec.lifetime_sec.is_finite()
        || spec.rate_per_sec < 0.0
        || spec.lifetime_sec <= 0.0
    {
        return Err(Diagnostic {
            severity: DiagnosticSeverity::Error,
            editor: EditorKind::Particles,
            object_id: None,
            rule_id: "particles.invalid_rate".into(),
            measured: format!("rate={}, life={}", spec.rate_per_sec, spec.lifetime_sec),
            expected: "rate >= 0, life > 0".into(),
            message: "Particle rate/lifetime must be finite and valid".into(),
        });
    }
    if spec.authoritative_smoke && (spec.low_tier_radius_scale - 1.0).abs() > 1e-4 {
        return Err(Diagnostic {
            severity: DiagnosticSeverity::Error,
            editor: EditorKind::Particles,
            object_id: None,
            rule_id: "particles.smoke_quality_drift".into(),
            measured: format!("low_tier_radius_scale={}", spec.low_tier_radius_scale),
            expected: "1.0".into(),
            message: "Quality variant must never change authoritative smoke coverage".into(),
        });
    }
    let peak = (spec.rate_per_sec * spec.lifetime_sec).ceil() as u64 + u64::from(spec.burst_count);
    if peak > u64::from(spec.configured_cap) {
        return Err(Diagnostic {
            severity: DiagnosticSeverity::Error,
            editor: EditorKind::Particles,
            object_id: None,
            rule_id: "particles.unbounded_emission".into(),
            measured: format!("peak {peak}"),
            expected: format!("<= cap {}", spec.configured_cap),
            message: "Emission peak exceeds configured particle cap".into(),
        });
    }
    Ok(peak as u32)
}

/// UI control node for anchor, touch target, and focus-graph reachability validation (`11.2`).
#[derive(Debug, Clone, PartialEq)]
pub struct UiControlSpec {
    /// Control identifier.
    pub id: String,
    /// Minimum touch width/height in logical pixels (`>= 44` recommended for mobile).
    pub size_logical: [f32; 2],
    /// Whether this control is the default focused node.
    pub is_default_focus: bool,
    /// Whether this control is the Cancel action (must be reachable!).
    pub is_cancel: bool,
    /// Whether mandatory text fits without clipping.
    pub text_clips: bool,
    /// Focusable neighbors reachable by controller/keyboard navigation.
    pub focus_neighbors: Vec<String>,
}

/// Validates UI focus reachability (default -> Cancel), touch target sizes, and clipping (`11.2`).
pub fn validate_ui_screen(controls: &[UiControlSpec], min_touch_px: f32) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    let map: BTreeMap<&str, &UiControlSpec> = controls.iter().map(|c| (c.id.as_str(), c)).collect();
    let mut default_id = None;
    let mut cancel_ids = BTreeSet::new();

    for c in controls {
        if c.is_default_focus {
            default_id = Some(c.id.as_str());
        }
        if c.is_cancel {
            cancel_ids.insert(c.id.as_str());
        }
        if c.text_clips {
            diags.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                editor: EditorKind::Ui,
                object_id: None,
                rule_id: "ui.text_clipped".into(),
                measured: c.id.clone(),
                expected: "unclipped mandatory text".into(),
                message: format!("UI control '{}' clips mandatory text", c.id),
            });
        }
        if c.size_logical[0] < min_touch_px || c.size_logical[1] < min_touch_px {
            diags.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                editor: EditorKind::Ui,
                object_id: None,
                rule_id: "ui.touch_target_small".into(),
                measured: format!("{}x{}", c.size_logical[0], c.size_logical[1]),
                expected: format!(">={min_touch_px}x{min_touch_px}"),
                message: format!("UI control '{}' is smaller than safe touch target", c.id),
            });
        }
    }

    if let Some(start) = default_id {
        let mut visited = BTreeSet::new();
        let mut q = VecDeque::new();
        visited.insert(start);
        q.push_back(start);
        while let Some(cur) = q.pop_front() {
            if let Some(ctrl) = map.get(cur) {
                for n in &ctrl.focus_neighbors {
                    if map.contains_key(n.as_str()) && visited.insert(n.as_str()) {
                        q.push_back(n.as_str());
                    }
                }
            }
        }
        for cancel in cancel_ids {
            if !visited.contains(cancel) {
                diags.push(Diagnostic {
                    severity: DiagnosticSeverity::Error,
                    editor: EditorKind::Ui,
                    object_id: None,
                    rule_id: "ui.unreachable_cancel".into(),
                    measured: cancel.to_string(),
                    expected: "reachable from default focus".into(),
                    message: format!("Cancel control '{cancel}' is unreachable from default focus '{start}'"),
                });
            }
        }
    } else if !cancel_ids.is_empty() {
        diags.push(Diagnostic {
            severity: DiagnosticSeverity::Error,
            editor: EditorKind::Ui,
            object_id: None,
            rule_id: "ui.missing_default_focus".into(),
            measured: "none".into(),
            expected: "one default focused control".into(),
            message: "UI screen with Cancel control has no default focused control".into(),
        });
    }
    diags
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::ProjectObject;
    use glam::Vec3;
    use rg_infra::hash::sha256;
    use rg_infra::platform::TargetPlatform;

    #[test]
    fn doorway_over_checkpoint_reports_and_clears_after_move() {
        let mut doc = ProjectDocument::new("test", "entry", TargetPlatform::AndroidArm64);
        let mut wall = ProjectObject::new(ObjectId(1), "wall", Vec3::new(0.0, 1.0, 0.0));
        wall.set_field(ComponentKind::Collider, "half_extents", FieldValue::Vec3([0.5, 1.0, 0.5]));
        wall.set_field(ComponentKind::Collider, "solid", FieldValue::Bool(true));
        let mut cp = ProjectObject::new(ObjectId(2), "cp", Vec3::new(0.2, 1.0, 0.0));
        cp.set_field(ComponentKind::Checkpoint, "active", FieldValue::Bool(true));
        doc.objects.insert(ObjectId(1), wall);
        doc.objects.insert(ObjectId(2), cp);

        let d1 = validate_project_editors(&doc);
        assert!(d1.iter().any(|d| d.rule_id == "level.checkpoint_overlap" && d.object_id == Some(ObjectId(2))));

        // Move checkpoint clear -> error disappears.
        doc.objects.get_mut(&ObjectId(2)).unwrap().local_transform.translation = Vec3::new(5.0, 1.0, 0.0);
        let d2 = validate_project_editors(&doc);
        assert!(d2.is_empty());
    }

    #[test]
    fn bake_tracker_rejects_late_result_after_undo() {
        let mut tracker = BakeJobTracker::default();
        let tok = BakeJobToken {
            tile: (0, 0),
            project_revision: 5,
            tile_input_hash: sha256(b"t5"),
        };
        tracker.register_latest(tok.clone());
        assert!(tracker.accept_result(&tok, 5));
        assert!(!tracker.accept_result(&tok, 4));
        assert_eq!(tracker.rejected_stale, 1);
    }

    #[test]
    fn ui_and_particle_validators_catch_unreachable_cancel_and_smoke_drift() {
        let ui = vec![
            UiControlSpec {
                id: "play".into(),
                size_logical: [100.0, 48.0],
                is_default_focus: true,
                is_cancel: false,
                text_clips: false,
                focus_neighbors: vec![],
            },
            UiControlSpec {
                id: "cancel".into(),
                size_logical: [20.0, 20.0],
                is_default_focus: false,
                is_cancel: true,
                text_clips: true,
                focus_neighbors: vec![],
            },
        ];
        let diags = validate_ui_screen(&ui, 44.0);
        assert!(diags.iter().any(|d| d.rule_id == "ui.unreachable_cancel"));
        assert!(diags.iter().any(|d| d.rule_id == "ui.touch_target_small"));
        assert!(diags.iter().any(|d| d.rule_id == "ui.text_clipped"));

        assert!(
            validate_particle_emitter(&ParticleEmitterSpec {
                rate_per_sec: 10.0,
                lifetime_sec: 2.0,
                burst_count: 5,
                configured_cap: 30,
                authoritative_smoke: true,
                low_tier_radius_scale: 0.5,
            })
            .is_err()
        );
    }
}
