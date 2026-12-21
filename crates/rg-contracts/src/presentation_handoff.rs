//! Audio & Input → Rendering / HUD / Profiler handoff contracts (`docs/logic/01-rendering.md` §01.4).

use crate::id::{ActorId, CueKey, EventId, GrantRevision, RegionId, SubtitleKey};
use crate::input_handoff::ActionId;
use crate::time::Tick;

/// Optional directional cue allowed on captions.
///
/// Never populated with an angle for coarse-region or hidden events (`docs/logic/03-audio.md` §03.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CaptionDirection {
    /// No direction permitted (dialogue, UI, or hidden-precision rule).
    None,
    /// Horizontal angle in radians relative to listener forward (`0` = ahead, `+pi/2` = right, `-pi/2` = left).
    HorizontalAngleRad(f32),
    /// Nondirectional coarse region label only.
    RegionOnly(RegionId),
}

/// Authorized subtitle / caption cue emitted even when audio output is muted.
#[derive(Debug, Clone, PartialEq)]
pub struct CaptionCue {
    /// Source event identifier.
    pub event_id: EventId,
    /// Deduplication key (matches audio voice lifetime).
    pub cue_key: CueKey,
    /// Localization key.
    pub subtitle_key: SubtitleKey,
    /// Resolved text (optional fallback when localization table provided).
    pub text: Option<String>,
    /// Optional speaker identifier.
    pub speaker: Option<ActorId>,
    /// Higher value survives busy caption queues (hazards & speech > ambient).
    pub priority: u8,
    /// Authorized direction hint.
    pub direction: CaptionDirection,
    /// Tick at which this caption expires.
    pub expires_at_tick: Tick,
    /// Source actor generation (cleared immediately on revocation).
    pub source_gen: u32,
    /// Disclosure grant revision (a newer revocation removes this caption immediately, no fade).
    pub grant_revision: GrantRevision,
}

/// Telemetry snapshot for Profiler / Tools / HUD (`docs/systems/11-tools.md`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AudioStatusSnapshot {
    /// Number of active mixing voices.
    pub active_voices: u32,
    /// Number of looping voices currently virtualized (clock advancing silently).
    pub virtualized_voices: u32,
    /// Cumulative voices stolen/dropped due to voice cap.
    pub dropped_voices: u64,
    /// Cumulative output buffer underruns filled with silence.
    pub underruns: u64,
    /// Total decoded PCM memory resident across sound banks (bytes).
    pub decoded_bank_bytes: usize,
    /// Total streaming buffer bytes allocated.
    pub stream_buffer_bytes: usize,
    /// Recent peak output level in linear amplitude `[0.0, 1.0+]`.
    pub peak_linear: f32,
    /// `true` when browser autoplay policy requires a user gesture to unlock output.
    pub awaiting_user_gesture: bool,
    /// Output stream sample rate in Hz.
    pub sample_rate: u32,
    /// Current playback generation (bumped on checkpoint restore).
    pub playback_gen: u32,
}

/// Widget shape kind exposed so Rendering draws the exact hit targets that Input tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchControlKind {
    /// Virtual movement thumbstick.
    VirtualStick,
    /// Drag-to-look surface.
    LookDragRegion,
    /// Discrete button mapped to an action.
    Button(ActionId),
}

/// Logical safe-area rectangle shared between `rg-input` hit-testing and `rg-render` HUD drawing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TouchControlRect {
    /// Left X in logical safe-area coordinates.
    pub x: f32,
    /// Top Y in logical safe-area coordinates.
    pub y: f32,
    /// Width in logical units.
    pub width: f32,
    /// Height in logical units.
    pub height: f32,
}

impl TouchControlRect {
    /// Tests whether a logical safe-area point lies inside this rect (inclusive top-left).
    #[inline]
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && py >= self.y && px < self.x + self.width && py < self.y + self.height
    }

    /// Center point of the rect.
    #[inline]
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.width * 0.5, self.y + self.height * 0.5)
    }
}

/// Snapshot of one touch widget for HUD rendering.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TouchControlLayoutSnapshot {
    /// Stable widget identifier.
    pub widget_id: u16,
    /// Widget kind and mapped action.
    pub kind: TouchControlKind,
    /// Exact logical rectangle used for hit testing.
    pub rect: TouchControlRect,
    /// Whether at least one touch contact currently owns this widget.
    pub is_active: bool,
    /// Normalized knob offset `[-1, 1]` for virtual sticks.
    pub stick_offset: (f32, f32),
}
