//! Contexts, multi-binding action maps, conflict-safe remapping, and accessibility profiles.

use std::collections::BTreeMap;

use rg_core::ActionId;
use thiserror::Error;

use crate::device::{GamepadAxis, GamepadButton, KeyCode, MouseButton};

/// Descending-priority input ownership contexts.
///
/// Higher numeric value wins routing precedence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum InputContext {
    /// Active play (movement, aiming, weapons, abilities, interaction).
    Gameplay = 0,
    /// Active conversation (allows look and choice navigation while suppressing combat/walk).
    Dialogue = 1,
    /// Active editor viewport capture and fly/move manipulation.
    EditorCapture = 2,
    /// Modal menus (pause, inventory, settings).
    ModalMenu = 3,
    /// OS/platform prompt or permission request (highest priority).
    SystemPrompt = 4,
}

impl InputContext {
    /// Returns whether this context permits `action` by default.
    pub const fn owns_action(self, action: ActionId) -> bool {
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PhysicalControl {
    /// Keyboard scan code.
    Key(KeyCode),
    /// Mouse button.
    Mouse(MouseButton),
    /// Gamepad digital button.
    GamepadButton(GamepadButton),
    /// Gamepad analog trigger interpreted digitally with hysteresis.
    GamepadTrigger(GamepadAxis),
    /// Touch control widget mapped by widget ID.
    TouchWidget(u16),
}

/// Digital activation rule for an action binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActivationMode {
    /// Standard press, hold, and release.
    Press,
    /// Fires only after holding for at least `threshold_ticks` fixed ticks.
    Hold {
        /// Tick threshold (`0` activates immediately on press).
        threshold_ticks: u32,
    },
    /// Toggles active state on each rising edge.
    Toggle,
    /// Emits a tap (`Pressed` + `Released`) if released before `hold_ticks`, else becomes a hold.
    TapOrHold {
        /// Hold promotion threshold (`0` promotes immediately on press without tapping).
        hold_ticks: u32,
    },
}

/// Response curve applied after radial stick dead-zone rescaling.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum ResponseCurve {
    /// Linear response `t`.
    #[default]
    Linear,
    /// Quadratic fine-aim response `t^2`.
    Quadratic,
    /// Generalized power curve `t^exp` (non-finite or non-positive exponents sanitize to `1.0`).
    Power(f32),
}

impl ResponseCurve {
    /// Evaluates the curve for normalized input magnitude `t` in `[0.0, 1.0]`.
    pub fn apply(self, t: f32) -> f32 {
        if !t.is_finite() {
            return 0.0;
        }
        let x = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => x,
            Self::Quadratic => x * x,
            Self::Power(exp) => {
                let p = if exp.is_finite() && exp > 0.0 {
                    exp.clamp(0.1, 8.0)
                } else {
                    1.0
                };
                x.powf(p)
            }
        }
    }
}

/// Single action binding entry supporting primary and secondary slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BindingEntry {
    /// Owning context.
    pub context: InputContext,
    /// Logical action triggered.
    pub action: ActionId,
    /// Bound physical control.
    pub control: PhysicalControl,
    /// Activation rule.
    pub mode: ActivationMode,
    /// `true` for the primary slot, `false` for secondary.
    pub is_primary: bool,
}

/// Collision descriptor returned when remapping overlaps an existing action in the same context.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RemapConflict {
    /// Context where the collision occurred.
    pub context: InputContext,
    /// Action already bound to `control`.
    pub existing_action: ActionId,
    /// Colliding physical control.
    pub control: PhysicalControl,
}

/// Conflict resolution strategy passed to [`BindingMap::remap`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RemapConflictResolution {
    /// Reject the remap without mutating existing bindings.
    Reject,
    /// Remove all conflicting bindings (unless doing so would unbind the last `MenuCancel`).
    UnbindExisting,
    /// Swap the previous control of the target slot onto the single conflicting entry.
    Swap,
}

/// Errors returned by [`BindingMap::remap`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum RemapError {
    /// Target context does not own the requested action.
    #[error("action is not owned by the target input context")]
    ActionNotOwnedByContext,
    /// Control already belongs to another action in the same context.
    #[error("control collides with existing action binding")]
    Conflict(RemapConflict),
    /// Multiple distinct actions collide on the requested control, making swap ambiguous.
    #[error("swap is ambiguous across multiple conflicting bindings")]
    AmbiguousSwap,
    /// Remapping would duplicate a control already assigned to another slot of the same action.
    #[error("control is already bound to another slot of the same action")]
    DuplicateBindingForAction,
    /// Operation would leave `MenuCancel` completely unreachable in the context.
    #[error("MenuCancel must retain at least one binding in the context")]
    CancelMustRemainBound,
}

/// Errors returned when validating or updating [`InputProfile`] parameters.
#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum ProfileError {
    /// Trigger thresholds are out of `(0.0, 1.0]` or do not satisfy `press > release`.
    #[error("trigger press threshold must exceed release threshold within (0, 1]")]
    InvalidTriggerThresholds,
    /// Sensitivity or scale parameter is non-finite or out of valid bounds.
    #[error("profile parameter is non-finite or out of range")]
    InvalidParameter,
}

/// Multi-context action binding table using deterministic insertion order.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    pub const fn empty() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Returns the factory default RG Engine bindings with zero intra-context collisions.
    pub fn default_rg_bindings() -> Self {
        let mut entries = Vec::with_capacity(64);
        let mut push = |context, action, control, mode, is_primary| {
            entries.push(BindingEntry {
                context,
                action,
                control,
                mode,
                is_primary,
            });
        };

        // Gameplay (KBM + Gamepad).
        let g = InputContext::Gameplay;
        let press = ActivationMode::Press;
        push(
            g,
            ActionId::Jump,
            PhysicalControl::Key(KeyCode::Space),
            press,
            true,
        );
        push(
            g,
            ActionId::Jump,
            PhysicalControl::GamepadButton(GamepadButton::South),
            press,
            false,
        );
        push(
            g,
            ActionId::Crouch,
            PhysicalControl::Key(KeyCode::ControlLeft),
            press,
            true,
        );
        push(
            g,
            ActionId::Crouch,
            PhysicalControl::Key(KeyCode::KeyC),
            press,
            false,
        );
        push(
            g,
            ActionId::Crouch,
            PhysicalControl::GamepadButton(GamepadButton::East),
            press,
            false,
        );
        push(
            g,
            ActionId::Sprint,
            PhysicalControl::Key(KeyCode::ShiftLeft),
            press,
            true,
        );
        push(
            g,
            ActionId::Sprint,
            PhysicalControl::GamepadButton(GamepadButton::LeftThumb),
            press,
            false,
        );
        push(
            g,
            ActionId::Fire,
            PhysicalControl::Mouse(MouseButton::Left),
            press,
            true,
        );
        push(
            g,
            ActionId::Fire,
            PhysicalControl::GamepadTrigger(GamepadAxis::RightTrigger),
            press,
            false,
        );
        push(
            g,
            ActionId::Aim,
            PhysicalControl::Mouse(MouseButton::Right),
            press,
            true,
        );
        push(
            g,
            ActionId::Aim,
            PhysicalControl::GamepadTrigger(GamepadAxis::LeftTrigger),
            press,
            false,
        );
        push(
            g,
            ActionId::Reload,
            PhysicalControl::Key(KeyCode::KeyR),
            press,
            true,
        );
        push(
            g,
            ActionId::Reload,
            PhysicalControl::GamepadButton(GamepadButton::West),
            press,
            false,
        );
        push(
            g,
            ActionId::Interact,
            PhysicalControl::Key(KeyCode::KeyE),
            press,
            true,
        );
        push(
            g,
            ActionId::Melee,
            PhysicalControl::Key(KeyCode::KeyF),
            press,
            true,
        );
        push(
            g,
            ActionId::Melee,
            PhysicalControl::GamepadButton(GamepadButton::RightThumb),
            press,
            false,
        );
        push(
            g,
            ActionId::Throw,
            PhysicalControl::Key(KeyCode::KeyG),
            press,
            true,
        );
        push(
            g,
            ActionId::Throw,
            PhysicalControl::GamepadButton(GamepadButton::RightBumper),
            press,
            false,
        );
        push(
            g,
            ActionId::AbilityPrimary,
            PhysicalControl::Key(KeyCode::KeyQ),
            press,
            true,
        );
        push(
            g,
            ActionId::AbilityPrimary,
            PhysicalControl::GamepadButton(GamepadButton::LeftBumper),
            press,
            false,
        );
        push(
            g,
            ActionId::AbilitySecondary,
            PhysicalControl::Key(KeyCode::KeyV),
            press,
            true,
        );
        push(
            g,
            ActionId::WeaponNext,
            PhysicalControl::Key(KeyCode::KeyX),
            press,
            true,
        );
        push(
            g,
            ActionId::WeaponNext,
            PhysicalControl::GamepadButton(GamepadButton::North),
            press,
            false,
        );
        push(
            g,
            ActionId::WeaponPrev,
            PhysicalControl::Key(KeyCode::KeyZ),
            press,
            true,
        );
        push(
            g,
            ActionId::FireModeToggle,
            PhysicalControl::Key(KeyCode::KeyB),
            press,
            true,
        );
        push(
            g,
            ActionId::FireModeToggle,
            PhysicalControl::GamepadButton(GamepadButton::DPadUp),
            press,
            false,
        );
        push(
            g,
            ActionId::WeaponSlot1,
            PhysicalControl::Key(KeyCode::Digit1),
            press,
            true,
        );
        push(
            g,
            ActionId::WeaponSlot2,
            PhysicalControl::Key(KeyCode::Digit2),
            press,
            true,
        );
        push(
            g,
            ActionId::WeaponSlot3,
            PhysicalControl::Key(KeyCode::Digit3),
            press,
            true,
        );
        push(
            g,
            ActionId::WeaponSlot4,
            PhysicalControl::Key(KeyCode::Digit4),
            press,
            true,
        );
        push(
            g,
            ActionId::Scoreboard,
            PhysicalControl::Key(KeyCode::Tab),
            press,
            true,
        );
        push(
            g,
            ActionId::Scoreboard,
            PhysicalControl::GamepadButton(GamepadButton::Select),
            press,
            false,
        );
        push(
            g,
            ActionId::Pause,
            PhysicalControl::Key(KeyCode::Escape),
            press,
            true,
        );
        push(
            g,
            ActionId::Pause,
            PhysicalControl::GamepadButton(GamepadButton::Start),
            press,
            false,
        );
        push(
            g,
            ActionId::Ping,
            PhysicalControl::Mouse(MouseButton::Middle),
            press,
            true,
        );
        push(
            g,
            ActionId::Ping,
            PhysicalControl::GamepadButton(GamepadButton::DPadDown),
            press,
            false,
        );
        push(
            g,
            ActionId::PushToTalk,
            PhysicalControl::Key(KeyCode::AltLeft),
            press,
            true,
        );

        // Dialogue (`Escape` maps solely to `MenuCancel`; `Start` handles `Pause`).
        let d = InputContext::Dialogue;
        push(
            d,
            ActionId::DialogueSelect,
            PhysicalControl::Key(KeyCode::KeyE),
            press,
            true,
        );
        push(
            d,
            ActionId::MenuConfirm,
            PhysicalControl::Key(KeyCode::Enter),
            press,
            true,
        );
        push(
            d,
            ActionId::MenuConfirm,
            PhysicalControl::GamepadButton(GamepadButton::South),
            press,
            false,
        );
        push(
            d,
            ActionId::MenuCancel,
            PhysicalControl::Key(KeyCode::Escape),
            press,
            true,
        );
        push(
            d,
            ActionId::MenuCancel,
            PhysicalControl::GamepadButton(GamepadButton::East),
            press,
            false,
        );
        push(
            d,
            ActionId::Pause,
            PhysicalControl::GamepadButton(GamepadButton::Start),
            press,
            true,
        );
        push(
            d,
            ActionId::MenuUp,
            PhysicalControl::Key(KeyCode::ArrowUp),
            press,
            true,
        );
        push(
            d,
            ActionId::MenuUp,
            PhysicalControl::GamepadButton(GamepadButton::DPadUp),
            press,
            false,
        );
        push(
            d,
            ActionId::MenuDown,
            PhysicalControl::Key(KeyCode::ArrowDown),
            press,
            true,
        );
        push(
            d,
            ActionId::MenuDown,
            PhysicalControl::GamepadButton(GamepadButton::DPadDown),
            press,
            false,
        );

        // EditorCapture (WASD/Arrows drive `Move` directly in the mapper; no unowned Menu* entries).
        let e = InputContext::EditorCapture;
        push(
            e,
            ActionId::MenuConfirm,
            PhysicalControl::Key(KeyCode::Enter),
            press,
            true,
        );
        push(
            e,
            ActionId::MenuConfirm,
            PhysicalControl::GamepadButton(GamepadButton::South),
            press,
            false,
        );
        push(
            e,
            ActionId::MenuCancel,
            PhysicalControl::Key(KeyCode::Escape),
            press,
            true,
        );
        push(
            e,
            ActionId::MenuCancel,
            PhysicalControl::GamepadButton(GamepadButton::East),
            press,
            false,
        );
        push(
            e,
            ActionId::Pause,
            PhysicalControl::GamepadButton(GamepadButton::Start),
            press,
            true,
        );

        // ModalMenu & SystemPrompt (`Escape` maps solely to `MenuCancel`; full D-Pad navigation).
        for m in [InputContext::ModalMenu, InputContext::SystemPrompt] {
            push(
                m,
                ActionId::MenuConfirm,
                PhysicalControl::Key(KeyCode::Enter),
                press,
                true,
            );
            push(
                m,
                ActionId::MenuConfirm,
                PhysicalControl::GamepadButton(GamepadButton::South),
                press,
                false,
            );
            push(
                m,
                ActionId::MenuCancel,
                PhysicalControl::Key(KeyCode::Escape),
                press,
                true,
            );
            push(
                m,
                ActionId::MenuCancel,
                PhysicalControl::GamepadButton(GamepadButton::East),
                press,
                false,
            );
            push(
                m,
                ActionId::Pause,
                PhysicalControl::GamepadButton(GamepadButton::Start),
                press,
                true,
            );
            push(
                m,
                ActionId::MenuUp,
                PhysicalControl::Key(KeyCode::ArrowUp),
                press,
                true,
            );
            push(
                m,
                ActionId::MenuUp,
                PhysicalControl::GamepadButton(GamepadButton::DPadUp),
                press,
                false,
            );
            push(
                m,
                ActionId::MenuDown,
                PhysicalControl::Key(KeyCode::ArrowDown),
                press,
                true,
            );
            push(
                m,
                ActionId::MenuDown,
                PhysicalControl::GamepadButton(GamepadButton::DPadDown),
                press,
                false,
            );
            push(
                m,
                ActionId::MenuLeft,
                PhysicalControl::Key(KeyCode::ArrowLeft),
                press,
                true,
            );
            push(
                m,
                ActionId::MenuLeft,
                PhysicalControl::GamepadButton(GamepadButton::DPadLeft),
                press,
                false,
            );
            push(
                m,
                ActionId::MenuRight,
                PhysicalControl::Key(KeyCode::ArrowRight),
                press,
                true,
            );
            push(
                m,
                ActionId::MenuRight,
                PhysicalControl::GamepadButton(GamepadButton::DPadRight),
                press,
                false,
            );
        }

        Self { entries }
    }

    /// Returns a slice of all configured binding entries.
    pub fn entries(&self) -> &[BindingEntry] {
        &self.entries
    }

    /// Inserts or replaces a custom binding entry without running conflict policy (useful in tests/presets).
    pub fn set_entry(&mut self, entry: BindingEntry) {
        if let Some(existing) = self.entries.iter_mut().find(|e| {
            e.context == entry.context
                && e.action == entry.action
                && e.is_primary == entry.is_primary
                && e.control == entry.control
        }) {
            *existing = entry;
        } else {
            self.entries.push(entry);
        }
    }

    /// Iterates zero-allocation over all bindings matching `(context, control)`.
    pub fn entries_for_control(
        &self,
        context: InputContext,
        control: PhysicalControl,
    ) -> impl Iterator<Item = &BindingEntry> {
        self.entries
            .iter()
            .filter(move |e| e.context == context && e.control == control)
    }

    /// Resolves the effective [`ActivationMode`] for a `(context, action, control)` tuple,
    /// applying profile toggle accessibility overrides consistently across devices including touch.
    pub fn effective_mode(
        &self,
        context: InputContext,
        action: ActionId,
        control: PhysicalControl,
        profile: &InputProfile,
    ) -> ActivationMode {
        if (action == ActionId::Aim && profile.aim_toggle)
            || (action == ActionId::Crouch && profile.crouch_toggle)
            || (action == ActionId::Sprint && profile.sprint_toggle)
        {
            return ActivationMode::Toggle;
        }
        self.entries
            .iter()
            .find(|e| e.context == context && e.action == action && e.control == control)
            .map_or(ActivationMode::Press, |e| e.mode)
    }

    /// Returns all collisions when binding `control` to `action` inside `context`.
    pub fn detect_all_conflicts(
        &self,
        context: InputContext,
        action: ActionId,
        control: PhysicalControl,
    ) -> Vec<RemapConflict> {
        self.entries
            .iter()
            .filter(|e| e.context == context && e.control == control && e.action != action)
            .map(|e| RemapConflict {
                context,
                existing_action: e.action,
                control,
            })
            .collect()
    }

    /// Returns the first collision (if any) when binding `control` to `action` inside `context`.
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

    /// Remaps an action's primary or secondary control inside `context`, checking ownership,
    /// same-action duplicate slots, multi-action collisions, and mandatory `MenuCancel` reachability.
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

        // Prevent collapsing two distinct slots of the same action onto one physical control.
        let duplicate_other_slot = self.entries.iter().any(|e| {
            e.context == context
                && e.action == action
                && e.is_primary != is_primary
                && e.control == new_control
        });
        if duplicate_other_slot {
            return Err(RemapError::DuplicateBindingForAction);
        }

        let prev_control = self
            .entries
            .iter()
            .find(|e| e.context == context && e.action == action && e.is_primary == is_primary)
            .map(|e| e.control);

        let conflicts = self.detect_all_conflicts(context, action, new_control);
        if !conflicts.is_empty() {
            match resolution {
                RemapConflictResolution::Reject => return Err(RemapError::Conflict(conflicts[0])),
                RemapConflictResolution::UnbindExisting => {
                    if conflicts
                        .iter()
                        .any(|c| c.existing_action == ActionId::MenuCancel)
                    {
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
                        !(e.context == context && e.action != action && e.control == new_control)
                    });
                }
                RemapConflictResolution::Swap => {
                    if conflicts.len() > 1 {
                        return Err(RemapError::AmbiguousSwap);
                    }
                    let conflict = conflicts[0];
                    if let Some(old) = prev_control {
                        if action == ActionId::MenuCancel
                            && old != new_control
                            && self
                                .entries
                                .iter()
                                .filter(|e| {
                                    e.context == context && e.action == ActionId::MenuCancel
                                })
                                .count()
                                == 0
                        {
                            return Err(RemapError::CancelMustRemainBound);
                        }
                        let old_already_on_other = self.entries.iter().any(|e| {
                            e.context == context
                                && e.action == conflict.existing_action
                                && e.control == old
                        });
                        if old_already_on_other {
                            return Err(RemapError::DuplicateBindingForAction);
                        }
                        for e in &mut self.entries {
                            if e.context == context
                                && e.action == conflict.existing_action
                                && e.control == new_control
                            {
                                e.control = old;
                            }
                        }
                    } else {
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

    /// Restores factory default bindings.
    pub fn restore_defaults(&mut self) {
        *self = Self::default_rg_bindings();
    }
}

/// Per-profile preferences and accessibility settings using deterministic maps.
#[derive(Debug, Clone)]
pub struct InputProfile {
    /// Action bindings.
    pub bindings: BindingMap,
    /// Mouse radians per raw unit (default `0.1°/unit`).
    pub mouse_rad_per_unit: f32,
    /// Touch drag radians per logical pixel (default `0.15°/px`).
    pub touch_rad_per_px: f32,
    /// Maximum stick turn speed in rad/s at full deflection (default `90°/s`).
    pub stick_turn_speed_rad_per_sec: f32,
    /// Gyroscope scale multiplier (default `1.0`).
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
    /// Analog trigger digital press threshold (`> trigger_release_threshold`).
    pub trigger_press_threshold: f32,
    /// Analog trigger digital release threshold (hysteresis).
    pub trigger_release_threshold: f32,
    /// Toggle aim instead of hold (applies across keyboard, mouse, gamepad, and touch).
    pub aim_toggle: bool,
    /// Toggle crouch instead of hold.
    pub crouch_toggle: bool,
    /// Toggle sprint instead of hold.
    pub sprint_toggle: bool,
    /// Mirror touch layout for left-handed play.
    pub left_handed_touch: bool,
    /// Touch button scale multiplier (`0.75..=1.5`).
    pub touch_button_scale: f32,
    /// Per-zoom sensitivity multipliers keyed by `magnification * 100` (e.g. `400` = 4×).
    pub zoom_sensitivity: BTreeMap<u16, f32>,
}

impl Default for InputProfile {
    fn default() -> Self {
        let mut zoom = BTreeMap::new();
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
    const DEFAULT_MOUSE_RAD_PER_UNIT: f32 = 0.001_745_329_2;
    const DEFAULT_TOUCH_RAD_PER_PX: f32 = 0.002_617_994;
    const DEFAULT_STICK_SPEED: f32 = 1.570_796_4;

    /// Validates trigger hysteresis and sensitivity fields.
    pub fn validate(&self) -> Result<(), ProfileError> {
        if !self.trigger_press_threshold.is_finite()
            || !self.trigger_release_threshold.is_finite()
            || self.trigger_release_threshold < 0.0
            || self.trigger_press_threshold > 1.0
            || self.trigger_press_threshold <= self.trigger_release_threshold
        {
            return Err(ProfileError::InvalidTriggerThresholds);
        }
        if !self.mouse_rad_per_unit.is_finite()
            || self.mouse_rad_per_unit <= 0.0
            || !self.touch_rad_per_px.is_finite()
            || self.touch_rad_per_px <= 0.0
            || !self.stick_turn_speed_rad_per_sec.is_finite()
            || self.stick_turn_speed_rad_per_sec <= 0.0
            || !self.gyro_sensitivity.is_finite()
            || self.gyro_sensitivity < 0.0
            || !self.stick_deadzone.is_finite()
            || !(0.0..=0.9).contains(&self.stick_deadzone)
            || !self.touch_button_scale.is_finite()
            || !(0.75..=1.5).contains(&self.touch_button_scale)
        {
            return Err(ProfileError::InvalidParameter);
        }
        Ok(())
    }

    /// Updates trigger thresholds while enforcing `0.0 <= release < press <= 1.0`.
    pub fn set_trigger_thresholds(&mut self, press: f32, release: f32) -> Result<(), ProfileError> {
        if !press.is_finite()
            || !release.is_finite()
            || release < 0.0
            || press > 1.0
            || press <= release
        {
            return Err(ProfileError::InvalidTriggerThresholds);
        }
        self.trigger_press_threshold = press;
        self.trigger_release_threshold = release;
        Ok(())
    }

    /// Returns finite positive mouse radians per unit (falling back to default if corrupted).
    pub fn effective_mouse_rad_per_unit(&self) -> f32 {
        if self.mouse_rad_per_unit.is_finite() && self.mouse_rad_per_unit > 0.0 {
            self.mouse_rad_per_unit
        } else {
            Self::DEFAULT_MOUSE_RAD_PER_UNIT
        }
    }

    /// Returns finite positive touch radians per logical pixel.
    pub fn effective_touch_rad_per_px(&self) -> f32 {
        if self.touch_rad_per_px.is_finite() && self.touch_rad_per_px > 0.0 {
            self.touch_rad_per_px
        } else {
            Self::DEFAULT_TOUCH_RAD_PER_PX
        }
    }

    /// Returns finite positive stick turn speed in rad/s.
    pub fn effective_stick_turn_speed(&self) -> f32 {
        if self.stick_turn_speed_rad_per_sec.is_finite() && self.stick_turn_speed_rad_per_sec > 0.0
        {
            self.stick_turn_speed_rad_per_sec
        } else {
            Self::DEFAULT_STICK_SPEED
        }
    }

    /// Returns finite non-negative gyro sensitivity multiplier.
    pub fn effective_gyro_sensitivity(&self) -> f32 {
        if self.gyro_sensitivity.is_finite() && self.gyro_sensitivity >= 0.0 {
            self.gyro_sensitivity
        } else {
            1.0
        }
    }

    /// Returns sanitized `(press, release)` trigger thresholds guaranteed to satisfy `press > release`.
    pub fn effective_trigger_thresholds(&self) -> (f32, f32) {
        if self.trigger_press_threshold.is_finite()
            && self.trigger_release_threshold.is_finite()
            && self.trigger_release_threshold >= 0.0
            && self.trigger_press_threshold <= 1.0
            && self.trigger_press_threshold > self.trigger_release_threshold
        {
            (self.trigger_press_threshold, self.trigger_release_threshold)
        } else {
            (0.55, 0.35)
        }
    }

    /// Returns finite clamped touch button scale in `[0.75, 1.5]`.
    pub fn effective_touch_button_scale(&self) -> f32 {
        if self.touch_button_scale.is_finite() {
            self.touch_button_scale.clamp(0.75, 1.5)
        } else {
            1.0
        }
    }

    /// Returns sanitized sensitivity scale for `magnification` (interpolated in log space
    /// between custom knots when not an exact hit; defaults to `1 / magnification`).
    pub fn sensitivity_for_zoom(&self, magnification: f32) -> f32 {
        if !magnification.is_finite() || magnification <= 1.0 {
            return 1.0;
        }
        let key = (magnification * 100.0).round().clamp(1.0, u16::MAX as f32) as u16;
        if let Some(&v) = self.zoom_sensitivity.get(&key)
            && v.is_finite()
            && v > 0.0
        {
            return v.clamp(0.01, 10.0);
        }
        if let (Some((&k0, &v0)), Some((&k1, &v1))) = (
            self.zoom_sensitivity.range(..key).next_back(),
            self.zoom_sensitivity.range(key..).next(),
        ) && k1 > k0
            && v0.is_finite()
            && v1.is_finite()
            && v0 > 0.0
            && v1 > 0.0
        {
            let lm = magnification.ln();
            let l0 = (k0 as f32 / 100.0).ln();
            let l1 = (k1 as f32 / 100.0).ln();
            let t = ((lm - l0) / (l1 - l0).max(1e-6)).clamp(0.0, 1.0);
            return (v0 + (v1 - v0) * t).clamp(0.01, 10.0);
        }
        (1.0 / magnification).clamp(0.05, 1.0)
    }

    /// Rescales a 2D analog stick reading using radial dead zone `d` and response curve.
    ///
    /// Example: `r = 0.6`, `d = 0.2`, linear curve yields magnitude `0.5`.
    pub fn apply_stick_deadzone(&self, raw_x: f32, raw_y: f32) -> (f32, f32) {
        if !raw_x.is_finite() || !raw_y.is_finite() {
            return (0.0, 0.0);
        }
        let d = if self.stick_deadzone.is_finite() {
            self.stick_deadzone.clamp(0.0, 0.9)
        } else {
            0.2
        };
        let r = (raw_x * raw_x + raw_y * raw_y).sqrt();
        if r <= d || r <= 1e-6 || !r.is_finite() {
            return (0.0, 0.0);
        }
        let clamped_frac = ((r - d) / (1.0 - d)).clamp(0.0, 1.0);
        let curved = self.stick_curve.apply(clamped_frac).clamp(0.0, 1.0);
        let scale = curved / r;
        (raw_x * scale, raw_y * scale)
    }
}

/// Advanced per-stick configuration supporting axial + radial inner/outer deadzones,
/// anti-deadzone floor, cubic Hermite S-curve, and dual-zone outer turn boost.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StickConfig {
    /// Axial deadzone suppressing drift near X/Y axes (`[0.0, 0.5]`).
    pub axial_deadzone: f32,
    /// Inner radial deadzone (`[0.0, 0.9]`).
    pub inner_deadzone: f32,
    /// Outer radial saturation radius (`(inner_deadzone, 1.0]`).
    pub outer_deadzone: f32,
    /// Minimum non-zero output after leaving deadzone (`[0.0, 0.4]`).
    pub anti_deadzone: f32,
    /// Optional cubic S-curve blend in `[0.0, 1.0]`.
    pub s_curve_blend: f32,
    /// Extra turn multiplier applied above `dual_zone_threshold` (`>= 1.0`).
    pub dual_zone_boost: f32,
    /// Normalized deflection where dual-zone boost starts (`[0.5, 0.99]`).
    pub dual_zone_threshold: f32,
}

impl Default for StickConfig {
    fn default() -> Self {
        Self {
            axial_deadzone: 0.0,
            inner_deadzone: 0.2,
            outer_deadzone: 1.0,
            anti_deadzone: 0.0,
            s_curve_blend: 0.0,
            dual_zone_boost: 1.0,
            dual_zone_threshold: 0.85,
        }
    }
}

impl StickConfig {
    /// Applies axial/radial/outer deadzones, anti-deadzone, S-curve, and dual-zone shaping.
    pub fn shape(&self, raw_x: f32, raw_y: f32) -> (f32, f32) {
        if !raw_x.is_finite() || !raw_y.is_finite() {
            return (0.0, 0.0);
        }
        let ax = self.axial_deadzone.clamp(0.0, 0.5);
        let x = if raw_x.abs() <= ax {
            0.0
        } else {
            (raw_x.abs() - ax) / (1.0 - ax)
        }
        .copysign(raw_x);
        let y = if raw_y.abs() <= ax {
            0.0
        } else {
            (raw_y.abs() - ax) / (1.0 - ax)
        }
        .copysign(raw_y);
        let r = (x * x + y * y).sqrt();
        let inner = self.inner_deadzone.clamp(0.0, 0.9);
        let outer = self.outer_deadzone.clamp(inner + 0.05, 1.0);
        if r <= inner || r <= 1e-6 || !r.is_finite() {
            return (0.0, 0.0);
        }
        let mut t = ((r - inner) / (outer - inner)).clamp(0.0, 1.0);
        let s_blend = self.s_curve_blend.clamp(0.0, 1.0);
        let s_curve = t * t * (3.0 - 2.0 * t);
        t = t + (s_curve - t) * s_blend;
        let anti = self.anti_deadzone.clamp(0.0, 0.4);
        let mut out_mag = anti + (1.0 - anti) * t;
        let thr = self.dual_zone_threshold.clamp(0.5, 0.99);
        if t > thr && self.dual_zone_boost > 1.0 {
            let f = (t - thr) / (1.0 - thr);
            out_mag *= 1.0 + (self.dual_zone_boost - 1.0) * f;
        }
        let scale = out_mag / r;
        (x * scale, y * scale)
    }
}

/// Adaptive 1€ (One Euro) low-pass filter suppressing stationary gyro jitter while
/// keeping high-velocity flicks nearly lag-free.
#[derive(Debug, Clone, Copy)]
pub struct OneEuroFilter {
    min_cutoff_hz: f32,
    beta: f32,
    d_cutoff_hz: f32,
    prev_x: Option<f32>,
    prev_dx: f32,
}

impl OneEuroFilter {
    /// Creates a 1€ filter with minimum cutoff (Hz), speed slope `beta`, and derivative cutoff.
    pub fn new(min_cutoff_hz: f32, beta: f32, d_cutoff_hz: f32) -> Self {
        Self {
            min_cutoff_hz: min_cutoff_hz.max(0.01),
            beta: beta.max(0.0),
            d_cutoff_hz: d_cutoff_hz.max(0.01),
            prev_x: None,
            prev_dx: 0.0,
        }
    }

    fn alpha(cutoff: f32, dt: f32) -> f32 {
        let tau = 1.0 / (2.0 * core::f32::consts::PI * cutoff.max(0.01));
        1.0 / (1.0 + tau / dt.max(1e-5))
    }

    /// Filters a new scalar measurement over step `dt_sec`.
    pub fn filter(&mut self, value: f32, dt_sec: f32) -> f32 {
        if !value.is_finite() || !dt_sec.is_finite() || dt_sec <= 0.0 {
            return self.prev_x.unwrap_or(0.0);
        }
        let Some(prev) = self.prev_x else {
            self.prev_x = Some(value);
            self.prev_dx = 0.0;
            return value;
        };
        let dx = (value - prev) / dt_sec;
        let a_d = Self::alpha(self.d_cutoff_hz, dt_sec);
        let edx = self.prev_dx + a_d * (dx - self.prev_dx);
        self.prev_dx = edx;
        let cutoff = self.min_cutoff_hz + self.beta * edx.abs();
        let a = Self::alpha(cutoff, dt_sec);
        let filtered = prev + a * (value - prev);
        self.prev_x = Some(filtered);
        filtered
    }
}

/// Fixed-tick input action buffer enabling responsive jump/reload/attack queuing.
#[derive(Debug, Default, Clone)]
pub struct ActionBuffer {
    pending: BTreeMap<ActionId, u64>,
}

impl ActionBuffer {
    /// Queues `action` with inclusive-start expiry `now_tick + window_ticks` (exclusive end).
    pub fn push(&mut self, action: ActionId, now_tick: u64, window_ticks: u64) {
        let expires = now_tick.saturating_add(window_ticks.max(1));
        self.pending
            .entry(action)
            .and_modify(|e| *e = (*e).max(expires))
            .or_insert(expires);
    }

    /// Consumes `action` if still unexpired at `now_tick`.
    pub fn consume(&mut self, action: ActionId, now_tick: u64) -> bool {
        if let Some(&exp) = self.pending.get(&action) {
            self.pending.remove(&action);
            return now_tick < exp;
        }
        false
    }

    /// Drops all expired buffered actions at `now_tick`.
    pub fn prune(&mut self, now_tick: u64) {
        self.pending.retain(|_, &mut exp| now_tick < exp);
    }
}
