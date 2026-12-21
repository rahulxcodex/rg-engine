//! Multitouch virtual controls, contact-ID ownership locking, safe-area layout,
//! left-handed mirroring, and shared hit-rect snapshots (`docs/logic/04-input.md` §04.1).

use std::collections::HashMap;

use rg_contracts::{
    ActionId, TouchControlKind, TouchControlLayoutSnapshot, TouchControlRect, Vec2,
};

use crate::device::{DisplayRotation, SafeInsets, TouchPhase};

/// Authored touch widget descriptor normalized inside the safe-area rectangle `[0, 1]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TouchWidgetDef {
    /// Stable widget identifier.
    pub widget_id: u16,
    /// Kind (stick, look drag, discrete button).
    pub kind: TouchControlKind,
    /// Normalized anchor X `[0, 1]` inside safe area (mirrored automatically when left-handed).
    pub norm_x: f32,
    /// Normalized anchor Y `[0, 1]` inside safe area.
    pub norm_y: f32,
    /// Base width in logical units.
    pub width: f32,
    /// Base height in logical units.
    pub height: f32,
    /// Hit priority (higher wins overlapping hits).
    pub priority: i8,
}

#[derive(Debug, Clone, Copy)]
struct ActiveContact {
    widget_id: u16,
    start_x: f32,
    start_y: f32,
    last_x: f32,
    last_y: f32,
}

/// Output emitted from processing a single [`TouchPhase`] event.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TouchOutput {
    /// No gameplay change (e.g., missed hit region).
    None,
    /// Virtual stick moved to normalized offset `[-1, 1]` (clamped to unit disk).
    StickMoved(Vec2),
    /// Look drag region delta in logical pixels (never multiplied by `dt`).
    LookDragged {
        /// Horizontal drag delta (px).
        dx: f32,
        /// Vertical drag delta (px).
        dy: f32,
    },
    /// Discrete button pressed.
    ButtonPressed {
        /// Mapped logical action.
        action: ActionId,
        /// Owning widget ID.
        widget_id: u16,
    },
    /// Discrete button released normally.
    ButtonReleased {
        /// Mapped logical action.
        action: ActionId,
        /// Owning widget ID.
        widget_id: u16,
    },
    /// Discrete button forcibly canceled by OS interruption or rotation.
    ButtonCanceled {
        /// Mapped logical action.
        action: ActionId,
        /// Owning widget ID.
        widget_id: u16,
    },
}

/// Stateful multitouch controller enforcing per-contact ownership locking.
///
/// A finger that begins on the movement stick keeps owning that stick until lifted
/// or canceled — even if it drags across the look region! Lifting finger 1 never reassigns
/// finger 2 (aim) or finger 3 (fire).
#[derive(Debug, Clone)]
pub struct TouchController {
    defs: Vec<TouchWidgetDef>,
    computed_rects: Vec<(TouchWidgetDef, TouchControlRect)>,
    contacts: HashMap<u64, ActiveContact>,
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
    /// Creates a standard mobile FPS touch preset (left move stick, right drag look, thumb action buttons).
    pub fn default_fps_layout() -> Self {
        let defs = vec![
            TouchWidgetDef {
                widget_id: 1,
                kind: TouchControlKind::VirtualStick,
                norm_x: 0.16,
                norm_y: 0.72,
                width: 150.0,
                height: 150.0,
                priority: 10,
            },
            TouchWidgetDef {
                widget_id: 2,
                kind: TouchControlKind::LookDragRegion,
                norm_x: 0.72,
                norm_y: 0.50,
                width: 500.0,
                height: 400.0,
                priority: 1,
            },
            TouchWidgetDef {
                widget_id: 3,
                kind: TouchControlKind::Button(ActionId::Fire),
                norm_x: 0.84,
                norm_y: 0.68,
                width: 84.0,
                height: 84.0,
                priority: 20,
            },
            TouchWidgetDef {
                widget_id: 4,
                kind: TouchControlKind::Button(ActionId::Aim),
                norm_x: 0.90,
                norm_y: 0.48,
                width: 68.0,
                height: 68.0,
                priority: 20,
            },
            TouchWidgetDef {
                widget_id: 5,
                kind: TouchControlKind::Button(ActionId::Jump),
                norm_x: 0.74,
                norm_y: 0.78,
                width: 64.0,
                height: 64.0,
                priority: 20,
            },
            TouchWidgetDef {
                widget_id: 6,
                kind: TouchControlKind::Button(ActionId::Reload),
                norm_x: 0.74,
                norm_y: 0.56,
                width: 58.0,
                height: 58.0,
                priority: 20,
            },
            TouchWidgetDef {
                widget_id: 7,
                kind: TouchControlKind::Button(ActionId::Crouch),
                norm_x: 0.84,
                norm_y: 0.86,
                width: 58.0,
                height: 58.0,
                priority: 20,
            },
            TouchWidgetDef {
                widget_id: 8,
                kind: TouchControlKind::Button(ActionId::Interact),
                norm_x: 0.64,
                norm_y: 0.44,
                width: 64.0,
                height: 64.0,
                priority: 20,
            },
        ];
        let mut ctrl = Self {
            defs,
            computed_rects: Vec::new(),
            contacts: HashMap::new(),
            scale_factor: 2.0,
            viewport_w_px: 1920.0,
            viewport_h_px: 1080.0,
            safe_insets: SafeInsets::default(),
            rotation: DisplayRotation::Deg0,
            left_handed: false,
            button_scale: 1.0,
            stick_offset: Vec2::ZERO,
        };
        ctrl.rebuild_layout();
        ctrl
    }

    /// Creates a custom touch layout.
    pub fn with_widgets(defs: Vec<TouchWidgetDef>) -> Self {
        let mut ctrl = Self::default_fps_layout();
        ctrl.defs = defs;
        ctrl.rebuild_layout();
        ctrl
    }

    /// Applies profile preferences (`left_handed_touch` and `touch_button_scale`) and rebuilds rects.
    pub fn apply_profile(&mut self, left_handed: bool, button_scale: f32) {
        self.left_handed = left_handed;
        self.button_scale = button_scale.clamp(0.75, 1.5);
        self.rebuild_layout();
    }

    /// Rebuilds safe-area anchors on viewport/rotation change and returns canceled actions
    /// for all previously active touch contacts (`docs/logic/04-input.md` §04.1).
    pub fn update_viewport(
        &mut self,
        width_px: f32,
        height_px: f32,
        scale_factor: f32,
        safe_insets: SafeInsets,
        rotation: DisplayRotation,
    ) -> Vec<(ActionId, u16)> {
        self.viewport_w_px = width_px.max(1.0);
        self.viewport_h_px = height_px.max(1.0);
        self.scale_factor = scale_factor.max(0.5);
        self.safe_insets = safe_insets;
        self.rotation = rotation;
        let canceled = self.cancel_all_contacts();
        self.rebuild_layout();
        canceled
    }

    /// Cancels all active touch contacts and returns discrete buttons that must emit `Canceled`.
    pub fn cancel_all_contacts(&mut self) -> Vec<(ActionId, u16)> {
        let widget_ids: Vec<u16> = self.contacts.drain().map(|(_, c)| c.widget_id).collect();
        let mut canceled_buttons = Vec::new();
        for widget_id in widget_ids {
            if let Some(TouchControlKind::Button(action)) = self.widget_kind(widget_id) {
                canceled_buttons.push((action, widget_id));
            }
        }
        self.stick_offset = Vec2::ZERO;
        canceled_buttons
    }

    /// Current display rotation (used by gyroscope axis mapping).
    #[inline]
    pub const fn rotation(&self) -> DisplayRotation {
        self.rotation
    }

    /// Converts physical pixel coordinates into logical safe-area coordinates.
    pub fn px_to_safe_logical(&self, x_px: f32, y_px: f32) -> (f32, f32) {
        let x = (x_px - self.safe_insets.left) / self.scale_factor;
        let y = (y_px - self.safe_insets.top) / self.scale_factor;
        (x, y)
    }

    /// Logical safe-area `(width, height)`.
    pub fn safe_logical_size(&self) -> (f32, f32) {
        let w = (self.viewport_w_px - self.safe_insets.left - self.safe_insets.right).max(1.0)
            / self.scale_factor;
        let h = (self.viewport_h_px - self.safe_insets.top - self.safe_insets.bottom).max(1.0)
            / self.scale_factor;
        (w, h)
    }

    fn rebuild_layout(&mut self) {
        let (safe_w, safe_h) = self.safe_logical_size();
        self.computed_rects.clear();
        for &def in &self.defs {
            let nx = if self.left_handed {
                1.0 - def.norm_x
            } else {
                def.norm_x
            };
            let s = match def.kind {
                TouchControlKind::LookDragRegion => 1.0,
                _ => self.button_scale,
            };
            let w = (def.width * s).min(safe_w);
            let h = (def.height * s).min(safe_h);
            let cx = nx * safe_w;
            let cy = def.norm_y * safe_h;
            let x = (cx - w * 0.5).clamp(0.0, (safe_w - w).max(0.0));
            let y = (cy - h * 0.5).clamp(0.0, (safe_h - h).max(0.0));
            self.computed_rects
                .push((def, TouchControlRect { x, y, width: w, height: h }));
        }
        // Highest priority first for top-most hit testing.
        self.computed_rects
            .sort_by(|a, b| b.0.priority.cmp(&a.0.priority).then_with(|| a.0.widget_id.cmp(&b.0.widget_id)));
    }

    fn widget_kind(&self, widget_id: u16) -> Option<TouchControlKind> {
        self.computed_rects
            .iter()
            .find(|(d, _)| d.widget_id == widget_id)
            .map(|(d, _)| d.kind)
    }

    fn widget_rect(&self, widget_id: u16) -> Option<TouchControlRect> {
        self.computed_rects
            .iter()
            .find(|(d, _)| d.widget_id == widget_id)
            .map(|(_, r)| *r)
    }

    /// Processes a single raw touch event strictly keyed by `contact_id`.
    pub fn process_touch(
        &mut self,
        contact_id: u64,
        phase: TouchPhase,
        x_px: f32,
        y_px: f32,
    ) -> TouchOutput {
        if !x_px.is_finite() || !y_px.is_finite() {
            return TouchOutput::None;
        }
        let (lx, ly) = self.px_to_safe_logical(x_px, y_px);

        match phase {
            TouchPhase::Started => {
                // Hit-test highest-priority eligible widget.
                let hit = self
                    .computed_rects
                    .iter()
                    .find(|(_, rect)| rect.contains(lx, ly))
                    .map(|(def, _)| (def.widget_id, def.kind));

                let Some((widget_id, kind)) = hit else {
                    return TouchOutput::None;
                };

                self.contacts.insert(
                    contact_id,
                    ActiveContact {
                        widget_id,
                        start_x: lx,
                        start_y: ly,
                        last_x: lx,
                        last_y: ly,
                    },
                );

                match kind {
                    TouchControlKind::Button(action) => TouchOutput::ButtonPressed { action, widget_id },
                    TouchControlKind::VirtualStick => {
                        let off = self.compute_stick_offset(widget_id, lx, ly);
                        self.stick_offset = off;
                        TouchOutput::StickMoved(off)
                    }
                    TouchControlKind::LookDragRegion => TouchOutput::None,
                }
            }
            TouchPhase::Moved => {
                // Contact stays locked to its starting widget even if dragged over another!
                let Some(contact) = self.contacts.get_mut(&contact_id) else {
                    return TouchOutput::None;
                };
                let widget_id = contact.widget_id;
                let dx = lx - contact.last_x;
                let dy = ly - contact.last_y;
                contact.last_x = lx;
                contact.last_y = ly;
                let _ = (contact.start_x, contact.start_y);

                match self.widget_kind(widget_id) {
                    Some(TouchControlKind::VirtualStick) => {
                        let off = self.compute_stick_offset(widget_id, lx, ly);
                        self.stick_offset = off;
                        TouchOutput::StickMoved(off)
                    }
                    Some(TouchControlKind::LookDragRegion) => TouchOutput::LookDragged { dx, dy },
                    _ => TouchOutput::None,
                }
            }
            TouchPhase::Ended | TouchPhase::Canceled => {
                let Some(contact) = self.contacts.remove(&contact_id) else {
                    return TouchOutput::None;
                };
                let is_cancel = phase == TouchPhase::Canceled;
                match self.widget_kind(contact.widget_id) {
                    Some(TouchControlKind::VirtualStick) => {
                        // Only zero stick if no other contact owns the same stick widget.
                        let still_owned = self.contacts.values().any(|c| c.widget_id == contact.widget_id);
                        if !still_owned {
                            self.stick_offset = Vec2::ZERO;
                            TouchOutput::StickMoved(Vec2::ZERO)
                        } else {
                            TouchOutput::None
                        }
                    }
                    Some(TouchControlKind::Button(action)) => {
                        if is_cancel {
                            TouchOutput::ButtonCanceled {
                                action,
                                widget_id: contact.widget_id,
                            }
                        } else {
                            TouchOutput::ButtonReleased {
                                action,
                                widget_id: contact.widget_id,
                            }
                        }
                    }
                    _ => TouchOutput::None,
                }
            }
        }
    }

    fn compute_stick_offset(&self, widget_id: u16, lx: f32, ly: f32) -> Vec2 {
        let Some(rect) = self.widget_rect(widget_id) else {
            return Vec2::ZERO;
        };
        let (cx, cy) = rect.center();
        let radius = (rect.width.min(rect.height) * 0.5).max(1.0);
        // Up on screen (smaller Y) maps to positive forward (+Y movement axis).
        let raw = Vec2::new((lx - cx) / radius, (cy - ly) / radius);
        raw.clamp_unit_disk()
    }

    /// Returns exact widget rectangles and active states for Rendering HUD drawing
    /// (`docs/logic/01-rendering.md` §01.4: identical hit rectangles for input and display).
    pub fn layout_snapshots(&self) -> Vec<TouchControlLayoutSnapshot> {
        self.computed_rects
            .iter()
            .map(|(def, rect)| {
                let is_active = self.contacts.values().any(|c| c.widget_id == def.widget_id);
                let stick_offset = if matches!(def.kind, TouchControlKind::VirtualStick) {
                    (self.stick_offset.x, self.stick_offset.y)
                } else {
                    (0.0, 0.0)
                };
                TouchControlLayoutSnapshot {
                    widget_id: def.widget_id,
                    kind: def.kind,
                    rect: *rect,
                    is_active,
                    stick_offset,
                }
            })
            .collect()
    }

    /// Current active virtual stick offset (clamped unit disk).
    #[inline]
    pub const fn stick_offset(&self) -> Vec2 {
        self.stick_offset
    }

    /// Number of currently tracked touch fingers.
    #[inline]
    pub fn active_contact_count(&self) -> usize {
        self.contacts.len()
    }
}
