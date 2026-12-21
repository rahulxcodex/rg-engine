//! Deterministic fixed-tick input pipeline for RG Engine.
//!
//! Converts timestamped raw platform events (keyboard, mouse, gamepad, multitouch, gyroscope)
//! into validated, quantized [`rg_core::TickCommand`]s suitable for local prediction, replay,
//! and authoritative server ingestion.
//!
//! # Mapping to `rg-physics`
//!
//! `rg-input` intentionally does not depend on `rg-physics`. In host/demo crates, convert a
//! [`rg_core::TickCommand`] into `rg_physics::MotionIntent` directly:
//!
//! ```ignore
//! let intent = rg_physics::MotionIntent {
//!     movement: cmd.move_vec(),
//!     yaw: cmd.aim_angles_rad().0,
//!     crouch: cmd.is_held(rg_core::ActionId::Crouch),
//!     sprint: cmd.is_held(rg_core::ActionId::Sprint),
//!     sprint_allowed: gameplay_allows_sprint,
//!     jump_pressed: cmd.was_pressed(rg_core::ActionId::Jump),
//! };
//! ```

#![forbid(unsafe_code)]

pub mod adapter;
pub mod bindings;
pub mod device;
pub mod mapper;
pub mod receiver;
pub mod replay;
pub mod touch;
pub mod wire;

pub use adapter::{
    AndroidMotionAction, AndroidMotionEvent, BotIntentInput, WebGamepadDiffer, WebGamepadSnapshot,
};
pub use bindings::{
    ActivationMode, BindingEntry, BindingMap, InputContext, InputProfile, PhysicalControl,
    ProfileError, RemapConflict, RemapConflictResolution, RemapError, ResponseCurve,
};
pub use device::{
    DeviceId, DisplayRotation, GamepadAxis, GamepadButton, InputEventQueue, KeyCode, MouseButton,
    RawInputEvent, SafeInsets, TimestampedEvent, TouchPhase,
};
pub use mapper::{
    AimAssistConfig, AimAssistTarget, GyroCalibrator, InputMapper, InputMapperConfig,
    PlaylistInputPolicy,
};
pub use receiver::{
    CommandRejectReason, FinalizedReceipt, ReceiverConfig, SeatCommandStats, ServerCommandReceiver,
};
pub use replay::{
    InputBuffer, InputReplayPlayer, InputReplayRecorder, RecordedInputFrame, ReplayHeader,
};
pub use touch::{TouchController, TouchOutput, TouchWidgetDef};
pub use wire::{
    AIM_ASSIST_BYTES, BUNDLE_HEADER_BYTES, COMMAND_BASE_BYTES, EDGE_BYTES, InputBundle,
    MAX_BUNDLE_BYTES, MAX_COMMANDS_PER_BUNDLE, RENDERED_VIEW_TICK_BYTES, WIRE_VERSION, WireError,
    decode_input_bundle, encode_input_bundle, encoded_bundle_len, encoded_command_len, seq_ge,
    seq_gt, seq_le,
};
