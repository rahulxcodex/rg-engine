//! Phase 10 · Player interface and accessibility (`125`–`136`).
//!
//! Deterministic contracts for menu stack, HUD prioritisation, stable inventory selection,
//! surveyed map transforms & discovery fog, versioned settings with 15 s rollback, pause
//! gating, monotonic loading state, prompt selection with occlusion/hysteresis, attack
//! direction quadrants, controller dead zones & reconnect parity, WCAG contrast/accessibility,
//! and typography expansion budgeting.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

// ============================================================================
// 125 · Main menu screen stack & overwrite confirmation
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MenuScreen {
    Main,
    NewGameConfirm,
    Settings,
    InGame,
    Paused,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuStack {
    pub stack: Vec<MenuScreen>,
    pub existing_slot_occupied: bool,
    pub debug_panels_visible: bool,
}

impl MenuStack {
    pub fn release_main(existing_slot_occupied: bool) -> Self {
        Self {
            stack: vec![MenuScreen::Main],
            existing_slot_occupied,
            debug_panels_visible: false,
        }
    }

    pub fn current(&self) -> MenuScreen {
        self.stack.last().copied().unwrap_or(MenuScreen::Main)
    }

    pub fn request_new_game(&mut self) -> MenuScreen {
        if self.existing_slot_occupied {
            self.stack.push(MenuScreen::NewGameConfirm);
        } else {
            self.stack.push(MenuScreen::InGame);
        }
        self.current()
    }

    pub fn cancel_overwrite(&mut self) {
        if self.current() == MenuScreen::NewGameConfirm {
            self.stack.pop();
        }
    }

    pub fn confirm_overwrite(&mut self) {
        if self.current() == MenuScreen::NewGameConfirm {
            self.stack.pop();
            self.stack.push(MenuScreen::InGame);
        }
    }
}

// ============================================================================
// 126 · Priority HUD widget visibility
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudInputs {
    pub health_pct: u8,
    pub ammo_in_mag: u16,
    pub danger_active: bool,
    pub interaction_available: bool,
    pub inventory_open: bool,
    pub recently_changed_ticks: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudVisibility {
    pub show_health: bool,
    pub show_ammo: bool,
    pub show_danger: bool,
    pub show_prompt: bool,
    pub collapse_inactive: bool,
}

pub fn compute_hud_visibility(inp: HudInputs) -> HudVisibility {
    let active = inp.danger_active || inp.recently_changed_ticks > 0 || inp.inventory_open;
    HudVisibility {
        show_health: inp.health_pct < 100 || active,
        show_ammo: inp.danger_active || inp.recently_changed_ticks > 0 || inp.ammo_in_mag == 0,
        show_danger: inp.danger_active,
        show_prompt: inp.interaction_available,
        collapse_inactive: !active,
    }
}

// ============================================================================
// 127 · Inventory UI focus stability across sort
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiItemRow {
    pub item_id: String,
    pub label: String,
    pub weight_g: u32,
}

pub fn sort_rows_preserving_focus(
    rows: &mut [UiItemRow],
    selected_item_id: Option<&str>,
    by_weight: bool,
) -> Option<usize> {
    if by_weight {
        rows.sort_by(|a, b| {
            a.weight_g
                .cmp(&b.weight_g)
                .then_with(|| a.item_id.cmp(&b.item_id))
        });
    } else {
        rows.sort_by(|a, b| {
            a.label
                .cmp(&b.label)
                .then_with(|| a.item_id.cmp(&b.item_id))
        });
    }
    selected_item_id.and_then(|id| rows.iter().position(|r| r.item_id == id))
}

// ============================================================================
// 128 · Surveyed map transform & fog of discovery
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapViewport {
    pub center_x_m: f64,
    pub center_z_m: f64,
    pub zoom_px_per_m: f64,
    pub width_px: f64,
    pub height_px: f64,
}

impl MapViewport {
    pub fn world_to_screen(&self, x_m: f64, z_m: f64) -> (f64, f64) {
        let sx = (x_m - self.center_x_m) * self.zoom_px_per_m + self.width_px * 0.5;
        let sy = (self.center_z_m - z_m) * self.zoom_px_per_m + self.height_px * 0.5;
        (sx, sy)
    }

    pub fn screen_to_world(&self, sx: f64, sy: f64) -> (f64, f64) {
        let x_m = (sx - self.width_px * 0.5) / self.zoom_px_per_m + self.center_x_m;
        let z_m = self.center_z_m - (sy - self.height_px * 0.5) / self.zoom_px_per_m;
        (x_m, z_m)
    }
}

#[derive(Clone, Debug, Default)]
pub struct DiscoveryFog {
    discovered_ids: BTreeSet<String>,
}

impl DiscoveryFog {
    pub fn discover(&mut self, anchor_id: &str) {
        self.discovered_ids.insert(anchor_id.to_string());
    }

    pub fn is_visible(&self, anchor_id: &str) -> bool {
        self.discovered_ids.contains(anchor_id)
    }
}

// ============================================================================
// 129 · Settings persistence & 15 s display rollback
// ============================================================================

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameSettings {
    pub schema: u32,
    pub quality_preset: String,
    pub width: u32,
    pub height: u32,
    pub ui_scale_pct: u16,
    pub master_volume: u8,
    pub subtitles_enabled: bool,
    pub subtitle_scale_pct: u16,
    pub reduced_motion: bool,
    pub greyscale_warnings: bool,
    pub bindings: BTreeMap<String, String>,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            schema: 1,
            quality_preset: "high".into(),
            width: 1920,
            height: 1080,
            ui_scale_pct: 100,
            master_volume: 80,
            subtitles_enabled: true,
            subtitle_scale_pct: 100,
            reduced_motion: false,
            greyscale_warnings: true,
            bindings: BTreeMap::from([
                ("interact".into(), "E".into()),
                ("reload".into(), "R".into()),
                ("pause".into(), "P".into()),
            ]),
        }
    }
}

#[derive(Clone, Debug)]
pub struct DisplaySettingsGuard {
    pub committed: GameSettings,
    pub pending: Option<(GameSettings, u32)>,
}

impl DisplaySettingsGuard {
    pub fn new(committed: GameSettings) -> Self {
        Self {
            committed,
            pending: None,
        }
    }

    pub fn apply_pending(&mut self, next: GameSettings) {
        // 15 s at 60 Hz = 900 ticks.
        self.pending = Some((next, 900));
    }

    pub fn tick(&mut self) -> bool {
        let Some((next, ticks)) = self.pending.take() else {
            return false;
        };
        if ticks <= 1 {
            // Reverted automatically.
            return true;
        }
        self.pending = Some((next, ticks - 1));
        false
    }

    pub fn confirm(&mut self) {
        if let Some((next, _)) = self.pending.take() {
            self.committed = next;
        }
    }

    pub fn active(&self) -> &GameSettings {
        self.pending.as_ref().map_or(&self.committed, |(s, _)| s)
    }
}

// ============================================================================
// 130 · Pause gate
// ============================================================================

#[derive(Clone, Debug, Default)]
pub struct PauseController {
    pub paused: bool,
    pub audio_suspended: bool,
    pub gameplay_ticks: u64,
    pub held_inputs: BTreeSet<String>,
}

impl PauseController {
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        self.audio_suspended = paused;
        if paused {
            self.held_inputs.clear();
        }
    }

    pub fn step(&mut self) {
        if !self.paused {
            self.gameplay_ticks += 1;
        }
    }
}

// ============================================================================
// 131 · Monotonic loading progress with retry
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadingTracker {
    pub stage: String,
    pub bytes_loaded: u64,
    pub bytes_total: u64,
    pub error: Option<String>,
    pub retries: u32,
}

impl LoadingTracker {
    pub fn new(stage: &str, bytes_total: u64) -> Self {
        Self {
            stage: stage.into(),
            bytes_loaded: 0,
            bytes_total: bytes_total.max(1),
            error: None,
            retries: 0,
        }
    }

    pub fn advance(&mut self, loaded: u64) {
        self.bytes_loaded = self.bytes_loaded.max(loaded).min(self.bytes_total);
    }

    pub fn fail(&mut self, msg: &str) {
        self.error = Some(msg.into());
    }

    pub fn retry(&mut self) {
        self.error = None;
        self.retries += 1;
    }

    pub fn pct(&self) -> f64 {
        (self.bytes_loaded as f64 / self.bytes_total as f64) * 100.0
    }
}

// ============================================================================
// 132 · Interaction prompt selection (occlusion & hysteresis)
// ============================================================================

#[derive(Clone, Debug, PartialEq)]
pub struct PromptCandidate {
    pub id: String,
    pub distance_m: f64,
    pub priority: u8,
    pub occluded: bool,
    pub dot_forward: f64,
}

pub fn pick_prompt<'a>(
    candidates: &'a [PromptCandidate],
    current_id: Option<&str>,
    max_range_m: f64,
) -> Option<&'a PromptCandidate> {
    candidates
        .iter()
        .filter(|c| !c.occluded && c.distance_m <= max_range_m && c.dot_forward > 0.2)
        .max_by(|a, b| {
            let bonus_a = if current_id == Some(a.id.as_str()) {
                0.15
            } else {
                0.0
            };
            let bonus_b = if current_id == Some(b.id.as_str()) {
                0.15
            } else {
                0.0
            };
            let score_a =
                f64::from(a.priority) + a.dot_forward * 0.5 - a.distance_m * 0.1 + bonus_a;
            let score_b =
                f64::from(b.priority) + b.dot_forward * 0.5 - b.distance_m * 0.1 + bonus_b;
            score_a.total_cmp(&score_b)
        })
}

// ============================================================================
// 133 · Damage direction quadrants
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageQuadrant {
    Front,
    Right,
    Back,
    Left,
}

/// Computes attack quadrant relative to player yaw (0 = +Z north, +pi/2 = +X east).
pub fn damage_quadrant(player_yaw_rad: f64, dx: f64, dz: f64) -> DamageQuadrant {
    let angle = dx.atan2(dz) - player_yaw_rad;
    let norm = angle.sin().atan2(angle.cos());
    let deg = norm.to_degrees();
    if (-45.0..=45.0).contains(&deg) {
        DamageQuadrant::Front
    } else if (45.0..135.0).contains(&deg) {
        DamageQuadrant::Right
    } else if (-135.0..-45.0).contains(&deg) {
        DamageQuadrant::Left
    } else {
        DamageQuadrant::Back
    }
}

// ============================================================================
// 134 · Controller dead zone & reconnect safety
// ============================================================================

pub fn apply_deadzone(value: f64, deadzone: f64) -> f64 {
    let dz = deadzone.clamp(0.0, 0.5);
    let abs = value.abs();
    if abs <= dz {
        0.0
    } else {
        ((abs - dz) / (1.0 - dz)).clamp(0.0, 1.0) * value.signum()
    }
}

// ============================================================================
// 135 · Accessibility contrast & 136 · Text expansion budget
// ============================================================================

fn rel_luminance_channel(c: u8) -> f64 {
    let s = f64::from(c) / 255.0;
    if s <= 0.03928 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

pub fn relative_luminance(rgb: (u8, u8, u8)) -> f64 {
    0.2126 * rel_luminance_channel(rgb.0)
        + 0.7152 * rel_luminance_channel(rgb.1)
        + 0.0722 * rel_luminance_channel(rgb.2)
}

pub fn contrast_ratio(fg: (u8, u8, u8), bg: (u8, u8, u8)) -> f64 {
    let l1 = relative_luminance(fg);
    let l2 = relative_luminance(bg);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

pub fn fits_with_expansion(base_chars: usize, max_slot_chars: usize) -> bool {
    let expanded = (base_chars as f64 * 1.30).ceil() as usize;
    expanded <= max_slot_chars
}
