//! Canonical input sampling, normalization, context routing, multitouch layout,
//! quantization, wire serialization, and authoritative command reception for **RG Engine**.
//!
//! Directly implements `docs/systems/04-input.md`, `docs/logic/04-input.md`, and
//! the input pipeline portions of `docs/logic/09-multiplayer.md`.
//!
//! *Authored by Gemini. Zero external dependencies beyond `rg-contracts`.*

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
    AndroidMotionAction, AndroidMotionEvent, BotIntentInput, WebGamepadSnapshot,
};
pub use bindings::{
    ActivationMode, BindingEntry, BindingMap, InputContext, InputProfile, PhysicalControl,
    RemapConflict, RemapConflictResolution, RemapError, ResponseCurve,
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
    CommandRejectReason, CommandValidationError, FinalizedReceipt, ReceiverConfig,
    SeatCommandStats, ServerCommandReceiver,
};
pub use replay::{InputReplayPlayer, InputReplayRecorder, RecordedInputFrame};
pub use touch::{TouchController, TouchWidgetDef};
pub use wire::{decode_input_bundle, encode_input_bundle, InputBundle, WireError};
