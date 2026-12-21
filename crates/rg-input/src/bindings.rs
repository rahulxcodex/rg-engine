//! Contexts, multi-binding action maps, remapping validation, and accessibility profile
//! (`docs/systems/04-input.md`, `docs/logic/04-input.md` §04.2).

use std::collections::HashMap;

use rg_contracts::ActionId;

use crate::device::{GamepadAxis, GamepadButton, KeyCode, MouseButton};

/// Descending-priority input ownership contexts (`docs/logic/04-input.md` §04.2).
///
/// Higher numeric value wins routing precedence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum InputContext {
    /// Active play (movement, aiming, weapons, abilities, interaction).
    Gameplay = 0,
    /// Active conversation (e.g., allows `Look` and choice selection while suppressing walking/firing).
    Dialogue = 1,
    /// Active editor viewport capture / manipulation.
    EditorCapture = 2,
    /// Modal menus (pause, inventory, settings).
    ModalMenu = 3,
    /// OS/platform prompt or permission request (highest priority).
    SystemPrompt = 4,
}

impl InputContext {
    /// Returns whether this context permits the given action by default.
    pub fn owns_action(self, action: ActionId) -> bool {
        match self {
            Self::Gameplay => !matches!(
                action,
                ActionId::MenuConfirm
                    | ActionId::MenuCancel
                    | ActionId::MenuUp
                    | ActionId::MenuDown
                    | ActionId::MenuLeft
                    | ActionId::MenuRight
                    | ActionId::DialogueSelect
            ),
            Self::Dialogue => matches!(
                action,
                ActionId::Look
                    | ActionId::DialogueSelect
                    | ActionId::MenuConfirm
                    | ActionId::MenuCancel
                    | ActionId::MenuUp
                    | ActionId::MenuDown
                    | ActionId::Pause
            ),
            Self::EditorCapture => matches!(
                action,
                ActionId::Move
                    | ActionId::Look
                    | ActionId::MenuConfirm
                    | ActionId::MenuCancel
                    | ActionId::Pause
            ),
            Self::ModalMenu | Self::SystemPrompt => matches!(
                action,
                ActionId::MenuConfirm
                    | ActionId::MenuCancel
                    | ActionId::MenuUp
                    | ActionId::MenuDown
                    | ActionId::MenuLeft
                    | ActionId::MenuRight
                    | ActionId::Pause
            ),
        }
    }
}

/// Physical control that can be bound to a logical [`ActionId`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PhysicalControl {
    /// Keyboard scan code.
    Key(KeyCode),
    /// Mouse button.
    Mouse(MouseButton),
    /// Gamepad digital button.
    GamepadButton(GamepadButton),
    /// Gamepad analog trigger interpreted digitally with press/release hysteresis.
    GamepadTrigger(GamepadAxis),
    /// Touch control widget mapped directly by ID/action.
    TouchWidget(u16),
}

/// Digital activation rule for an action (`docs/logic/04-input.md` §04.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivationMode {
    /// Standard press/release/hold.
    Press,
    /// Requires holding for at least `threshold_ticks` before activating.
    Hold {
        /// Tick threshold.
        threshold_ticks: u32,
    },
    /// Toggle state on each rising edge.
    Toggle,
    /// Distinguishes short tap (emitted on release before threshold) from hold (consumes tap).
    TapOrHold {
        /// Tick threshold where hold takes over and consumes the tap.
        hold_ticks: u32,
    },
}

/// Single action binding entry (supports primary + secondary bindings naturally).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BindingEntry {
    /// Owning context.
    pub context: InputContext,
    /// Logical action triggered.
    pub action: ActionId,
    /// Bound physical control.
    pub control: PhysicalControl,
    /// Activation mode.
    pub mode: ActivationMode,
    /// `true` if this is the primary slot, `false` if secondary.
    pub is_primary: bool,
}

/// Conflict detected when attempting to remap a control inside a context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemapConflict {
    /// Context where the collision occurred.
    pub context: InputContext,
    /// Action that already uses this control.
    pub existing_action: ActionId,
    /// Colliding physical control.
    pub control: PhysicalControl,
}

/// Resolution choice offered to the user when remapping collides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemapConflictResolution {
    /// Reject the remap without mutating bindings.
    Reject,
    /// Swap the colliding binding to the requesting action's previous control.
    Swap,
    /// Unbind the conflicting action and assign the control to the requesting action.
    UnbindExisting,
}

/// Errors produced during binding remaps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemapError {
    /// A collision occurred and policy was `Reject`.
    Conflict(RemapConflict),
    /// Remap would leave `MenuCancel` unbound (violates accessibility rule).
    CancelMustRemainBound,
    /// Action is not owned by the target context.
    ActionNotOwnedByContext,
}

/// Stick response curve applied after radial dead-zone rescaling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ResponseCurve {
    /// Linear output `x`.
    Linear,
    /// Power curve `x^exponent` (e.g., `2.0` gives finer small aiming adjustments).
    Power {
        /// Exponent (`>= 0.5`).
        exponent: f32,
    },
}

impl ResponseCurve {
    /// Evaluates the curve for normalized input magnitude `t` in `[0.0, 1.0]`.
    #[inline]
    pub fn apply(self, t: f32) -> f32 {
        let clamped = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => clamped,
            Self::Power { exponent } => {
                let exp = if exponent.is_finite() {
                    exponent.max(0.5)
                } else {
                    1.0
                };
                clamped.powf(exp)
            }
        }
    }
}

/// Remappable multi-binding map supporting collision checks and safe defaults restoration.
#[derive(Debug, Clone)]
pub struct BindingMap {
    entries: Vec<BindingEntry>,
}

impl Default for BindingMap {
    fn default() -> Self {
        Self::default_rg_bindings()
    }
}

impl BindingMap {
    /// Creates an empty binding map.
    pub fn empty() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Standard RG Engine cross-platform defaults (PC keyboard/mouse + Gamepad).
    pub fn default_rg_bindings() -> Self {
        let mut entries = Vec::with_capacity(48);
        let mut add = |context, action, control, mode, is_primary| {
            entries.push(BindingEntry {
                context,
                action,
                control,
                mode,
                is_primary,
            });
        };

        // Gameplay — PC
        add(InputContext::Gameplay, ActionId::Jump, PhysicalControl::Key(KeyCode::Space), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::Crouch, PhysicalControl::Key(KeyCode::ControlLeft), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::Crouch, PhysicalControl::Key(KeyCode::KeyC), ActivationMode::Press, false);
        add(InputContext::Gameplay, ActionId::Sprint, PhysicalControl::Key(KeyCode::ShiftLeft), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::Fire, PhysicalControl::Mouse(MouseButton::Left), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::Aim, PhysicalControl::Mouse(MouseButton::Right), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::Reload, PhysicalControl::Key(KeyCode::KeyR), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::Interact, PhysicalControl::Key(KeyCode::KeyE), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::Melee, PhysicalControl::Key(KeyCode::KeyV), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::Throw, PhysicalControl::Key(KeyCode::KeyG), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::AbilityPrimary, PhysicalControl::Key(KeyCode::KeyQ), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::AbilitySecondary, PhysicalControl::Key(KeyCode::KeyF), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::FireModeToggle, PhysicalControl::Key(KeyCode::KeyB), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::WeaponSlot1, PhysicalControl::Key(KeyCode::Digit1), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::WeaponSlot2, PhysicalControl::Key(KeyCode::Digit2), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::WeaponSlot3, PhysicalControl::Key(KeyCode::Digit3), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::WeaponSlot4, PhysicalControl::Key(KeyCode::Digit4), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::Scoreboard, PhysicalControl::Key(KeyCode::Tab), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::Pause, PhysicalControl::Key(KeyCode::Escape), ActivationMode::Press, true);
        add(InputContext::Gameplay, ActionId::Ping, PhysicalControl::Mouse(MouseButton::Middle), ActivationMode::Press, true);

        // Gameplay — Gamepad
        add(InputContext::Gameplay, ActionId::Jump, PhysicalControl::GamepadButton(GamepadButton::South), ActivationMode::Press, false);
        add(InputContext::Gameplay, ActionId::Interact, PhysicalControl::GamepadButton(GamepadButton::West), ActivationMode::Press, false);
        add(InputContext::Gameplay, ActionId::Reload, PhysicalControl::GamepadButton(GamepadButton::North), ActivationMode::Press, false);
        add(InputContext::Gameplay, ActionId::Crouch, PhysicalControl::GamepadButton(GamepadButton::East), ActivationMode::Press, false);
        add(InputContext::Gameplay, ActionId::Sprint, PhysicalControl::GamepadButton(GamepadButton::LeftThumb), ActivationMode::Press, false);
        add(InputContext::Gameplay, ActionId::Melee, PhysicalControl::GamepadButton(GamepadButton::RightThumb), ActivationMode::Press, false);
        add(InputContext::Gameplay, ActionId::Aim, PhysicalControl::GamepadTrigger(GamepadAxis::LeftTrigger), ActivationMode::Press, false);
        add(InputContext::Gameplay, ActionId::Fire, PhysicalControl::GamepadTrigger(GamepadAxis::RightTrigger), ActivationMode::Press, false);
        add(InputContext::Gameplay, ActionId::Throw, PhysicalControl::GamepadButton(GamepadButton::RightBumper), ActivationMode::Press, false);
        add(InputContext::Gameplay, ActionId::AbilityPrimary, PhysicalControl::GamepadButton(GamepadButton::LeftBumper), ActivationMode::Press, false);
        add(InputContext::Gameplay, ActionId::Pause, PhysicalControl::GamepadButton(GamepadButton::Start), ActivationMode::Press, false);

        // Dialogue
        add(InputContext::Dialogue, ActionId::DialogueSelect, PhysicalControl::Key(KeyCode::KeyE), ActivationMode::Press, true);
        add(InputContext::Dialogue, ActionId::MenuConfirm, PhysicalControl::Key(KeyCode::Enter), ActivationMode::Press, true);
        add(InputContext::Dialogue, ActionId::MenuConfirm, PhysicalControl::GamepadButton(GamepadButton::South), ActivationMode::Press, false);
        add(InputContext::Dialogue, ActionId::MenuCancel, PhysicalControl::Key(KeyCode::Escape), ActivationMode::Press, true);
        add(InputContext::Dialogue, ActionId::MenuCancel, PhysicalControl::GamepadButton(GamepadButton::East), ActivationMode::Press, false);
        add(InputContext::Dialogue, ActionId::MenuUp, PhysicalControl::Key(KeyCode::ArrowUp), ActivationMode::Press, true);
        add(InputContext::Dialogue, ActionId::MenuDown, PhysicalControl::Key(KeyCode::ArrowDown), ActivationMode::Press, true);
        add(InputContext::Dialogue, ActionId::MenuUp, PhysicalControl::GamepadButton(GamepadButton::DPadUp), ActivationMode::Press, false);
        add(InputContext::Dialogue, ActionId::MenuDown, PhysicalControl::GamepadButton(GamepadButton::DPadDown), ActivationMode::Press, false);

        // ModalMenu & SystemPrompt (guarantee reachable Cancel!)
        for ctx in [InputContext::ModalMenu, InputContext::SystemPrompt, InputContext::EditorCapture] {
            add(ctx, ActionId::MenuConfirm, PhysicalControl::Key(KeyCode::Enter), ActivationMode::Press, true);
            add(ctx, ActionId::MenuConfirm, PhysicalControl::GamepadButton(GamepadButton::South), ActivationMode::Press, false);
            add(ctx, ActionId::MenuCancel, PhysicalControl::Key(KeyCode::Escape), ActivationMode::Press, true);
            add(ctx, ActionId::MenuCancel, PhysicalControl::GamepadButton(GamepadButton::East), ActivationMode::Press, false);
            add(ctx, ActionId::MenuUp, PhysicalControl::Key(KeyCode::ArrowUp), ActivationMode::Press, true);
            add(ctx, ActionId::MenuDown, PhysicalControl::Key(KeyCode::ArrowDown), ActivationMode::Press, true);
            add(ctx, ActionId::MenuLeft, PhysicalControl::Key(KeyCode::ArrowLeft), ActivationMode::Press, true);
            add(ctx, ActionId::MenuRight, PhysicalControl::Key(KeyCode::ArrowRight), ActivationMode::Press, true);
            add(ctx, ActionId::Pause, PhysicalControl::Key(KeyCode::Escape), ActivationMode::Press, false);
        }

        Self { entries }
    }

    /// Returns all binding entries.
    pub fn entries(&self) -> &[BindingEntry] {
        &self.entries
    }

    /// Finds matching `(ActionId, ActivationMode)` pairs for a physical control inside `context`.
    pub fn lookup(&self, context: InputContext, control: PhysicalControl) -> Vec<(ActionId, ActivationMode)> {
        self.entries
            .iter()
            .filter(|e| e.context == context && e.control == control)
            .map(|e| (e.action, e.mode))
            .collect()
    }

    /// Checks whether binding `control` to `action` inside `context` collides with another action.
    pub fn detect_conflict(
        &self,
        context: InputContext,
        action: ActionId,
        control: PhysicalControl,
    ) -> Option<RemapConflict> {
        self.entries
            .iter()
            .find(|e| e.context == context && e.control == control && e.action != action)
            .map(|e| RemapConflict {
                context,
                existing_action: e.action,
                control,
            })
    }

    /// Remaps an action's primary or secondary control in `context` with conflict resolution
    /// and mandatory `MenuCancel` reachability check (`docs/logic/04-input.md` §04.2).
    pub fn remap(
        &mut self,
        context: InputContext,
        action: ActionId,
        is_primary: bool,
        new_control: PhysicalControl,
        resolution: RemapConflictResolution,
    ) -> Result<(), RemapError> {
        if !context.owns_action(action) {
            return Err(RemapError::ActionNotOwnedByContext);
        }

        let prev_control = self
            .entries
            .iter()
            .find(|e| e.context == context && e.action == action && e.is_primary == is_primary)
            .map(|e| e.control);

        if let Some(conflict) = self.detect_conflict(context, action, new_control) {
            match resolution {
                RemapConflictResolution::Reject => return Err(RemapError::Conflict(conflict)),
                RemapConflictResolution::UnbindExisting => {
                    if conflict.existing_action == ActionId::MenuCancel {
                        let cancel_remaining = self
                            .entries
                            .iter()
                            .filter(|e| {
                                e.context == context
                                    && e.action == ActionId::MenuCancel
                                    && e.control != new_control
                            })
                            .count();
                        if cancel_remaining == 0 {
                            return Err(RemapError::CancelMustRemainBound);
                        }
                    }
                    self.entries.retain(|e| {
                        !(e.context == context
                            && e.action == conflict.existing_action
                            && e.control == new_control)
                    });
                }
                RemapConflictResolution::Swap => {
                    if let Some(old) = prev_control {
                        for e in &mut self.entries {
                            if e.context == context
                                && e.action == conflict.existing_action
                                && e.control == new_control
                            {
                                e.control = old;
                            }
                        }
                    } else if conflict.existing_action == ActionId::MenuCancel {
                        return Err(RemapError::CancelMustRemainBound);
                    } else {
                        self.entries.retain(|e| {
                            !(e.context == context
                                && e.action == conflict.existing_action
                                && e.control == new_control)
                        });
                    }
                }
            }
        }

        if let Some(existing) = self
            .entries
            .iter_mut()
            .find(|e| e.context == context && e.action == action && e.is_primary == is_primary)
        {
            existing.control = new_control;
        } else {
            self.entries.push(BindingEntry {
                context,
                action,
                control: new_control,
                mode: ActivationMode::Press,
                is_primary,
            });
        }

        Ok(())
    }

    /// Restores the factory default binding map.
    pub fn restore_defaults(&mut self) {
        *self = Self::default_rg_bindings();
    }
}

/// Per-profile, per-device preferences and accessibility settings (`docs/systems/04-input.md`).
#[derive(Debug, Clone)]
pub struct InputProfile {
    /// Action bindings.
    pub bindings: BindingMap,
    /// Mouse radians per raw device unit (e.g., `0.0017453292` ≈ `0.1°` per unit).
    pub mouse_rad_per_unit: f32,
    /// Touch drag radians per logical pixel.
    pub touch_rad_per_px: f32,
    /// Maximum stick turn speed (rad/s) at full deflection.
    pub stick_turn_speed_rad_per_sec: f32,
    /// Gamepad gyro scale multiplier.
    pub gyro_sensitivity: f32,
    /// Enable gyroscope look when available.
    pub gyro_enabled: bool,
    /// Invert horizontal look axis.
    pub invert_x: bool,
    /// Invert vertical look axis.
    pub invert_y: bool,
    /// Radial dead zone for analog sticks (`[0.0, 0.9]`, default `0.2`).
    pub stick_deadzone: f32,
    /// Response curve for analog sticks.
    pub stick_curve: ResponseCurve,
    /// Trigger activation threshold (must exceed `trigger_release_threshold` to avoid chatter).
    pub trigger_press_threshold: f32,
    /// Trigger release threshold (hysteresis).
    pub trigger_release_threshold: f32,
    /// Toggle aim instead of hold.
    pub aim_toggle: bool,
    /// Toggle crouch instead of hold.
    pub crouch_toggle: bool,
    /// Toggle sprint instead of hold.
    pub sprint_toggle: bool,
    /// Mirror touch control layout for left-handed play.
    pub left_handed_touch: bool,
    /// Touch button scale multiplier (`0.75..=1.5`).
    pub touch_button_scale: f32,
    /// Per-zoom-step sensitivity multipliers keyed by magnification integer × 100 (e.g., `100` = 1×, `200` = 2×, `400` = 4×, `800` = 8×).
    pub zoom_sensitivity: HashMap<u16, f32>,
}

impl Default for InputProfile {
    fn default() -> Self {
        let mut zoom = HashMap::new();
        zoom.insert(100, 1.0);
        zoom.insert(200, 0.5);
        zoom.insert(400, 0.25);
        zoom.insert(800, 0.125);
        Self {
            bindings: BindingMap::default_rg_bindings(),
            mouse_rad_per_unit: (0.1_f64.to_radians()) as f32,
            touch_rad_per_px: (0.15_f64.to_radians()) as f32,
            stick_turn_speed_rad_per_sec: (90.0_f64.to_radians()) as f32,
            gyro_sensitivity: 1.0,
            gyro_enabled: false,
            invert_x: false,
            invert_y: false,
            stick_deadzone: 0.2,
            stick_curve: ResponseCurve::Linear,
            trigger_press_threshold: 0.55,
            trigger_release_threshold: 0.35,
            aim_toggle: false,
            crouch_toggle: false,
            sprint_toggle: false,
            left_handed_touch: false,
            touch_button_scale: 1.0,
            zoom_sensitivity: zoom,
        }
    }
}

impl InputProfile {
    /// Returns the sensitivity scale for the given optical magnification (defaults to `1 / mag`).
    pub fn sensitivity_for_zoom(&self, magnification: f32) -> f32 {
        if !magnification.is_finite() || magnification <= 1.0 {
            return 1.0;
        }
        let key = (magnification * 100.0).round() as u16;
        self.zoom_sensitivity
            .get(&key)
            .copied()
            .unwrap_or_else(|| (1.0 / magnification).clamp(0.05, 1.0))
    }

    /// Rescales a 2D analog stick reading using radial dead zone `d` and response curve:
    /// `(r - d) / (1 - d)` (`docs/logic/04-input.md` §04.1).
    ///
    /// Example: `r = 0.6`, `d = 0.2`, linear curve → output magnitude `0.5`.
    pub fn apply_stick_deadzone(&self, raw_x: f32, raw_y: f32) -> (f32, f32) {
        if !raw_x.is_finite() || !raw_y.is_finite() {
            return (0.0, 0.0);
        }
        let d = self.stick_deadzone.clamp(0.0, 0.9);
        let r = (raw_x * raw_x + raw_y * raw_y).sqrt();
        if r <= d || r <= 1e-6 {
            return (0.0, 0.0);
        }
        let clamped_frac = ((r - d) / (1.0 - d)).clamp(0.0, 1.0);
        let curved = self.stick_curve.apply(clamped_frac);
        let scale = curved / r;
        (raw_x * scale, raw_y * scale)
    }
}
