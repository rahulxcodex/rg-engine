//! Multitouch virtual controls, contact-ID locking, safe-area layout, and HUD snapshots.

use std::collections::BTreeMap;

use glam::Vec2;
use rg_core::{ActionId, TouchControlKind, TouchControlLayoutSnapshot, TouchControlRect};

use crate::device::{DisplayRotation, SafeInsets, TouchPhase};

/// Authored touch widget descriptor normalized inside the safe-area rectangle `[0, 1]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TouchWidgetDef {
    /// Stable widget identifier.
    pub widget_id: u16,
    /// Kind (virtual stick, look drag region, or discrete action button).
    pub kind: TouchControlKind,
    /// Normalized anchor X in `[0, 1]` inside the safe area (mirrored when left-handed).
    pub norm_x: f32,
    /// Normalized anchor Y in `[0, 1]` inside the safe area.
    pub norm_y: f32,
    /// Base logical width before `button_scale`.
    pub width: f32,
    /// Base logical height before `button_scale`.
    pub height: f32,
    /// Hit-testing priority (higher wins overlapping hits).
    pub priority: i8,
}

#[derive(Debug, Clone, Copy)]
struct ActiveContact {
    widget_id: u16,
    last_x: f32,
    last_y: f32,
}

/// Output produced by handling a single multitouch event.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TouchOutput {
    /// No state transition visible to gameplay.
    None,
    /// Virtual movement stick updated to normalized offset (`+X` right, `+Y` up/forward).
    StickMoved(Vec2),
    /// Look drag region delta in logical pixels (never multiplied by `dt`).
    LookDragged {
        /// Horizontal drag delta in logical pixels (`+` right).
        dx: f32,
        /// Vertical drag delta in logical pixels (`+` down).
        dy: f32,
    },
    /// Discrete button transitioned to pressed (first owning finger).
    ButtonPressed {
        /// Logical action bound to the button.
        action: ActionId,
        /// Widget identifier.
        widget_id: u16,
    },
    /// Discrete button released normally (last owning finger lifted).
    ButtonReleased {
        /// Logical action bound to the button.
        action: ActionId,
        /// Widget identifier.
        widget_id: u16,
    },
    /// Discrete button forcibly canceled by OS interruption, duplicate start, rotation, or profile flip.
    ButtonCanceled {
        /// Logical action bound to the button.
        action: ActionId,
        /// Widget identifier.
        widget_id: u16,
    },
}

/// Stateful multitouch controller with strict per-`contact_id` ownership locking and
/// deterministic `BTreeMap` contact tracking.
#[derive(Debug, Clone)]
pub struct TouchController {
    defs: Vec<TouchWidgetDef>,
    computed_rects: Vec<(TouchWidgetDef, TouchControlRect)>,
    contacts: BTreeMap<u64, ActiveContact>,
    scale_factor: f32,
    viewport_w_px: f32,
    viewport_h_px: f32,
    safe_insets: SafeInsets,
    rotation: DisplayRotation,
    left_handed: bool,
    button_scale: f32,
    stick_offset: Vec2,
}

impl Default for TouchController {
    fn default() -> Self {
        Self::default_fps_layout()
    }
}

impl TouchController {
    /// Creates a mobile FPS touch layout whose buttons and stick do not overlap at
    /// landscape (`640×360`, `960×540`, `1920×1080`) or portrait (`360×640`) sizes up to `1.5×` scale.
    pub fn default_fps_layout() -> Self {
        let defs = vec![
            TouchWidgetDef {
                widget_id: 1,
                kind: TouchControlKind::VirtualStick,
                norm_x: 0.14,
                norm_y: 0.78,
                width: 112.0,
                height: 112.0,
                priority: 10,
            },
            TouchWidgetDef {
                widget_id: 2,
                kind: TouchControlKind::LookDragRegion,
                norm_x: 0.72,
                norm_y: 0.50,
                width: 0.55,
                height: 0.90,
                priority: 0,
            },
            TouchWidgetDef {
                widget_id: 3,
                kind: TouchControlKind::Button(ActionId::Fire),
                norm_x: 0.89,
                norm_y: 0.76,
                width: 52.0,
                height: 52.0,
                priority: 20,
            },
            TouchWidgetDef {
                widget_id: 4,
                kind: TouchControlKind::Button(ActionId::Aim),
                norm_x: 0.70,
                norm_y: 0.50,
                width: 44.0,
                height: 44.0,
                priority: 20,
            },
            TouchWidgetDef {
                widget_id: 5,
                kind: TouchControlKind::Button(ActionId::Jump),
                norm_x: 0.89,
                norm_y: 0.45,
                width: 44.0,
                height: 44.0,
                priority: 20,
            },
            TouchWidgetDef {
                widget_id: 6,
                kind: TouchControlKind::Button(ActionId::Reload),
                norm_x: 0.68,
                norm_y: 0.80,
                width: 44.0,
                height: 44.0,
                priority: 20,
            },
            TouchWidgetDef {
                widget_id: 7,
                kind: TouchControlKind::Button(ActionId::Crouch),
                norm_x: 0.48,
                norm_y: 0.82,
                width: 44.0,
                height: 44.0,
                priority: 20,
            },
        ];
        Self::with_defs(defs)
    }

    /// Creates a touch controller from custom widget definitions.
    pub fn with_defs(defs: Vec<TouchWidgetDef>) -> Self {
        let mut ctrl = Self {
            defs,
            computed_rects: Vec::new(),
            contacts: BTreeMap::new(),
            scale_factor: 1.0,
            viewport_w_px: 1280.0,
            viewport_h_px: 720.0,
            safe_insets: SafeInsets::default(),
            rotation: DisplayRotation::Deg0,
            left_handed: false,
            button_scale: 1.0,
            stick_offset: Vec2::ZERO,
        };
        ctrl.recompute_rects();
        ctrl
    }

    /// Returns the active display rotation.
    pub const fn rotation(&self) -> DisplayRotation {
        self.rotation
    }

    /// Returns the current normalized virtual stick offset (`+X` right, `+Y` up/forward).
    pub const fn stick_offset(&self) -> Vec2 {
        self.stick_offset
    }

    /// Returns the number of currently tracked contacts.
    pub fn active_contact_count(&self) -> usize {
        self.contacts.len()
    }

    /// Updates viewport size, DPI scale, cutout insets, and rotation.
    ///
    /// Cancels all active contacts into `out` before recomputing widget rectangles.
    pub fn set_viewport_into(
        &mut self,
        width_px: f32,
        height_px: f32,
        scale_factor: f32,
        safe_insets: SafeInsets,
        rotation: DisplayRotation,
        out: &mut Vec<TouchOutput>,
    ) {
        self.cancel_all_into(out);
        self.viewport_w_px = if width_px.is_finite() && width_px >= 1.0 {
            width_px
        } else {
            1280.0
        };
        self.viewport_h_px = if height_px.is_finite() && height_px >= 1.0 {
            height_px
        } else {
            720.0
        };
        self.scale_factor = if scale_factor.is_finite() && scale_factor >= 0.5 {
            scale_factor
        } else {
            1.0
        };
        self.safe_insets = safe_insets.sanitized();
        self.rotation = rotation;
        self.recompute_rects();
    }

    /// Updates viewport dimensions and returns any canceled touch outputs.
    pub fn set_viewport(
        &mut self,
        width_px: f32,
        height_px: f32,
        scale_factor: f32,
        safe_insets: SafeInsets,
        rotation: DisplayRotation,
    ) -> Vec<TouchOutput> {
        let mut out = Vec::new();
        self.set_viewport_into(
            width_px,
            height_px,
            scale_factor,
            safe_insets,
            rotation,
            &mut out,
        );
        out
    }

    /// Applies handedness and button scale updates, canceling active contacts into `out` before
    /// flipping layout so held sticks never snap across the screen.
    pub fn apply_profile_into(
        &mut self,
        left_handed: bool,
        button_scale: f32,
        out: &mut Vec<TouchOutput>,
    ) {
        let scale = if button_scale.is_finite() {
            button_scale.clamp(0.75, 1.5)
        } else {
            1.0
        };
        if left_handed != self.left_handed || (scale - self.button_scale).abs() > f32::EPSILON {
            self.cancel_all_into(out);
            self.left_handed = left_handed;
            self.button_scale = scale;
            self.recompute_rects();
        }
    }

    /// Applies handedness and button scale updates, returning any canceled outputs.
    pub fn apply_profile(&mut self, left_handed: bool, button_scale: f32) -> Vec<TouchOutput> {
        let mut out = Vec::new();
        self.apply_profile_into(left_handed, button_scale, &mut out);
        out
    }

    /// Cancels all tracked contacts cleanly into `out`, deduplicating multi-finger button cancels.
    pub fn cancel_all_into(&mut self, out: &mut Vec<TouchOutput>) {
        if self.contacts.is_empty() && self.stick_offset == Vec2::ZERO {
            return;
        }
        let mut canceled_widgets = Vec::new();
        let mut had_stick = false;
        while let Some((_id, contact)) = self.contacts.pop_first() {
            if let Some((def, _)) = self.find_widget(contact.widget_id) {
                match def.kind {
                    TouchControlKind::VirtualStick => {
                        had_stick = true;
                    }
                    TouchControlKind::Button(action) => {
                        if !canceled_widgets.contains(&def.widget_id) {
                            canceled_widgets.push(def.widget_id);
                            out.push(TouchOutput::ButtonCanceled {
                                action,
                                widget_id: def.widget_id,
                            });
                        }
                    }
                    TouchControlKind::LookDragRegion => {}
                }
            }
        }
        if had_stick || self.stick_offset != Vec2::ZERO {
            self.stick_offset = Vec2::ZERO;
            out.push(TouchOutput::StickMoved(Vec2::ZERO));
        }
    }

    /// Cancels all tracked contacts and returns synthesized outputs.
    pub fn cancel_all(&mut self) -> Vec<TouchOutput> {
        let mut out = Vec::new();
        self.cancel_all_into(&mut out);
        out
    }

    /// Processes a single touch event in physical pixels, pushing 0, 1, or 2 outputs into `out`
    /// (2 when a duplicate `Started` cancels the prior contact before pressing a new widget).
    pub fn handle_touch_into(
        &mut self,
        contact_id: u64,
        phase: TouchPhase,
        x_px: f32,
        y_px: f32,
        out: &mut Vec<TouchOutput>,
    ) {
        if !x_px.is_finite() || !y_px.is_finite() {
            return;
        }
        let (lx, ly) = self.to_safe_logical(x_px, y_px);

        match phase {
            TouchPhase::Started => {
                // Duplicate Started with an existing contact_id cancels its previous ownership first.
                if let Some(prev) = self.contacts.remove(&contact_id) {
                    self.emit_release_or_cancel(prev.widget_id, true, out);
                }
                if let Some((def, rect)) = self.hit_test(lx, ly) {
                    self.contacts.insert(
                        contact_id,
                        ActiveContact {
                            widget_id: def.widget_id,
                            last_x: lx,
                            last_y: ly,
                        },
                    );
                    match def.kind {
                        TouchControlKind::VirtualStick => {
                            let offset = stick_offset_in_rect(rect, lx, ly);
                            self.stick_offset = offset;
                            out.push(TouchOutput::StickMoved(offset));
                        }
                        TouchControlKind::LookDragRegion => {}
                        TouchControlKind::Button(action) => {
                            let already_owned = self
                                .contacts
                                .iter()
                                .any(|(&id, c)| id != contact_id && c.widget_id == def.widget_id);
                            if !already_owned {
                                out.push(TouchOutput::ButtonPressed {
                                    action,
                                    widget_id: def.widget_id,
                                });
                            }
                        }
                    }
                }
            }
            TouchPhase::Moved => {
                let Some(contact) = self.contacts.get_mut(&contact_id) else {
                    return;
                };
                let dx = lx - contact.last_x;
                let dy = ly - contact.last_y;
                contact.last_x = lx;
                contact.last_y = ly;
                let wid = contact.widget_id;
                if let Some((def, rect)) = self.find_widget(wid) {
                    match def.kind {
                        TouchControlKind::VirtualStick => {
                            let offset = stick_offset_in_rect(rect, lx, ly);
                            self.stick_offset = offset;
                            out.push(TouchOutput::StickMoved(offset));
                        }
                        TouchControlKind::LookDragRegion => {
                            if dx.is_finite() && dy.is_finite() && (dx != 0.0 || dy != 0.0) {
                                out.push(TouchOutput::LookDragged { dx, dy });
                            }
                        }
                        TouchControlKind::Button(_) => {}
                    }
                }
            }
            TouchPhase::Ended | TouchPhase::Canceled => {
                let Some(removed) = self.contacts.remove(&contact_id) else {
                    return;
                };
                self.emit_release_or_cancel(removed.widget_id, phase == TouchPhase::Canceled, out);
            }
        }
    }

    /// Convenience wrapper processing one touch event and returning the primary output.
    pub fn handle_touch(
        &mut self,
        contact_id: u64,
        phase: TouchPhase,
        x_px: f32,
        y_px: f32,
    ) -> TouchOutput {
        let mut out = Vec::new();
        self.handle_touch_into(contact_id, phase, x_px, y_px, &mut out);
        out.into_iter().next().unwrap_or(TouchOutput::None)
    }

    /// Writes a read-only HUD layout snapshot of all widgets in logical safe-area units into `out`.
    pub fn snapshot_into(&self, out: &mut Vec<TouchControlLayoutSnapshot>) {
        out.clear();
        for &(def, rect) in &self.computed_rects {
            let is_active = self.contacts.values().any(|c| c.widget_id == def.widget_id);
            let stick_offset = if matches!(def.kind, TouchControlKind::VirtualStick) {
                (self.stick_offset.x, self.stick_offset.y)
            } else {
                (0.0, 0.0)
            };
            out.push(TouchControlLayoutSnapshot {
                widget_id: def.widget_id,
                kind: def.kind,
                rect,
                is_active,
                stick_offset,
            });
        }
    }

    /// Returns a HUD layout snapshot of all touch widgets in logical safe-area units.
    pub fn snapshot(&self) -> Vec<TouchControlLayoutSnapshot> {
        let mut out = Vec::with_capacity(self.computed_rects.len());
        self.snapshot_into(&mut out);
        out
    }

    /// Converts physical pixels into logical safe-area coordinates.
    pub(crate) fn to_safe_logical(&self, x_px: f32, y_px: f32) -> (f32, f32) {
        let inv = 1.0 / self.scale_factor;
        (
            (x_px - self.safe_insets.left_px) * inv,
            (y_px - self.safe_insets.top_px) * inv,
        )
    }

    /// Returns the safe-area rectangle bounds used during `preview_look_drag` simulation.
    pub(crate) fn hit_test_kind(&self, x_px: f32, y_px: f32) -> Option<(u16, TouchControlKind)> {
        let (lx, ly) = self.to_safe_logical(x_px, y_px);
        self.hit_test(lx, ly).map(|(d, _)| (d.widget_id, d.kind))
    }

    /// Seeds a lightweight contact map for read-only look-drag preview simulation.
    pub(crate) fn seed_preview_contacts(&self) -> BTreeMap<u64, (u16, TouchControlKind, f32, f32)> {
        let mut map = BTreeMap::new();
        for (&id, c) in &self.contacts {
            if let Some((def, _)) = self.find_widget(c.widget_id) {
                map.insert(id, (c.widget_id, def.kind, c.last_x, c.last_y));
            }
        }
        map
    }

    fn emit_release_or_cancel(
        &mut self,
        widget_id: u16,
        canceled: bool,
        out: &mut Vec<TouchOutput>,
    ) {
        let still_owned = self.contacts.values().any(|c| c.widget_id == widget_id);
        let Some((def, _)) = self.find_widget(widget_id) else {
            return;
        };
        match def.kind {
            TouchControlKind::VirtualStick => {
                if !still_owned {
                    self.stick_offset = Vec2::ZERO;
                    out.push(TouchOutput::StickMoved(Vec2::ZERO));
                }
            }
            TouchControlKind::Button(action) => {
                if !still_owned {
                    out.push(if canceled {
                        TouchOutput::ButtonCanceled { action, widget_id }
                    } else {
                        TouchOutput::ButtonReleased { action, widget_id }
                    });
                }
            }
            TouchControlKind::LookDragRegion => {}
        }
    }

    fn find_widget(&self, widget_id: u16) -> Option<(TouchWidgetDef, TouchControlRect)> {
        self.computed_rects
            .iter()
            .copied()
            .find(|(d, _)| d.widget_id == widget_id)
    }

    fn hit_test(&self, lx: f32, ly: f32) -> Option<(TouchWidgetDef, TouchControlRect)> {
        self.computed_rects
            .iter()
            .copied()
            .filter(|(_, rect)| rect.contains(lx, ly))
            .max_by(|(a, _), (b, _)| {
                a.priority
                    .cmp(&b.priority)
                    .then_with(|| a.widget_id.cmp(&b.widget_id))
            })
    }

    fn recompute_rects(&mut self) {
        let inv = 1.0 / self.scale_factor;
        let insets = self.safe_insets.sanitized();
        let safe_w = ((self.viewport_w_px - insets.left_px - insets.right_px) * inv).max(1.0);
        let safe_h = ((self.viewport_h_px - insets.top_px - insets.bottom_px) * inv).max(1.0);

        self.computed_rects.clear();
        self.computed_rects.reserve(self.defs.len());

        for &def in &self.defs {
            let norm_x = if def.norm_x.is_finite() {
                def.norm_x.clamp(0.0, 1.0)
            } else {
                0.5
            };
            let norm_y = if def.norm_y.is_finite() {
                def.norm_y.clamp(0.0, 1.0)
            } else {
                0.5
            };
            let mirrored_x = if self.left_handed {
                1.0 - norm_x
            } else {
                norm_x
            };
            let raw_w = if def.width.is_finite() && def.width > 0.0 {
                def.width
            } else {
                44.0
            };
            let raw_h = if def.height.is_finite() && def.height > 0.0 {
                def.height
            } else {
                44.0
            };

            let (w, h) = match def.kind {
                TouchControlKind::LookDragRegion => {
                    let wf = if raw_w <= 1.0 { raw_w * safe_w } else { raw_w };
                    let hf = if raw_h <= 1.0 { raw_h * safe_h } else { raw_h };
                    (wf.min(safe_w), hf.min(safe_h))
                }
                TouchControlKind::VirtualStick => {
                    let max_dim = (safe_w.min(safe_h) * 0.34).max(1.0);
                    (raw_w.min(max_dim), raw_h.min(max_dim))
                }
                TouchControlKind::Button(_) => {
                    let sw = (raw_w * self.button_scale).min(safe_w);
                    let sh = (raw_h * self.button_scale).min(safe_h);
                    (sw, sh)
                }
            };

            let cx = mirrored_x * safe_w;
            let cy = norm_y * safe_h;
            let x = (cx - w * 0.5).clamp(0.0, (safe_w - w).max(0.0));
            let y = (cy - h * 0.5).clamp(0.0, (safe_h - h).max(0.0));
            self.computed_rects.push((
                def,
                TouchControlRect {
                    x,
                    y,
                    width: w,
                    height: h,
                },
            ));
        }
    }
}

fn stick_offset_in_rect(rect: TouchControlRect, lx: f32, ly: f32) -> Vec2 {
    let (cx, cy) = rect.center();
    let rx = (rect.width * 0.5).max(1e-4);
    let ry = (rect.height * 0.5).max(1e-4);
    // Screen +Y is down; logical movement +Y is forward/up.
    let v = Vec2::new((lx - cx) / rx, (cy - ly) / ry);
    if !v.is_finite() {
        return Vec2::ZERO;
    }
    v.clamp_length_max(1.0)
}
