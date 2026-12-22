//! Raw timestamped device events and bounded overflow-safe input queue.

use std::cmp::Ordering;
use std::collections::{BTreeSet, VecDeque};

use rg_core::SeatId;

/// Logical identifier for a physical device attached to a seat.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceId(pub u32);

/// Physical keyboard key codes using layout-independent scan semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum KeyCode {
    /// Physical W position (forward).
    KeyW,
    /// Physical A position (left).
    KeyA,
    /// Physical S position (backward).
    KeyS,
    /// Physical D position (right).
    KeyD,
    /// E key.
    KeyE,
    /// R key.
    KeyR,
    /// F key.
    KeyF,
    /// G key.
    KeyG,
    /// Q key.
    KeyQ,
    /// C key.
    KeyC,
    /// V key.
    KeyV,
    /// B key.
    KeyB,
    /// Z key.
    KeyZ,
    /// X key.
    KeyX,
    /// Digit 0 key.
    Digit0,
    /// Digit 1 key.
    Digit1,
    /// Digit 2 key.
    Digit2,
    /// Digit 3 key.
    Digit3,
    /// Digit 4 key.
    Digit4,
    /// Digit 5 key.
    Digit5,
    /// Digit 6 key.
    Digit6,
    /// Digit 7 key.
    Digit7,
    /// Digit 8 key.
    Digit8,
    /// Digit 9 key.
    Digit9,
    /// Function key F1.
    F1,
    /// Function key F2.
    F2,
    /// Function key F3.
    F3,
    /// Function key F4.
    F4,
    /// Function key F5.
    F5,
    /// Function key F6.
    F6,
    /// Function key F7.
    F7,
    /// Function key F8.
    F8,
    /// Function key F9.
    F9,
    /// Function key F10.
    F10,
    /// Function key F11.
    F11,
    /// Function key F12.
    F12,
    /// Space bar.
    Space,
    /// Left Shift.
    ShiftLeft,
    /// Right Shift.
    ShiftRight,
    /// Left Control.
    ControlLeft,
    /// Right Control.
    ControlRight,
    /// Left Alt / Option.
    AltLeft,
    /// Right Alt / AltGr.
    AltRight,
    /// Tab.
    Tab,
    /// Escape.
    Escape,
    /// Enter / Return.
    Enter,
    /// Backspace.
    Backspace,
    /// Forward Delete.
    Delete,
    /// Arrow Up.
    ArrowUp,
    /// Arrow Down.
    ArrowDown,
    /// Arrow Left.
    ArrowLeft,
    /// Arrow Right.
    ArrowRight,
    /// Extensible platform scan code.
    Scan(u32),
}

/// Mouse buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MouseButton {
    /// Primary (left) mouse button.
    Left,
    /// Secondary (right) mouse button.
    Right,
    /// Middle mouse button / wheel click.
    Middle,
    /// Browser/side back button.
    Back,
    /// Browser/side forward button.
    Forward,
    /// Additional indexed button.
    Other(u8),
}

/// Standard gamepad digital buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GamepadButton {
    /// Lower face button (A / Cross).
    South,
    /// Right face button (B / Circle).
    East,
    /// Left face button (X / Square).
    West,
    /// Top face button (Y / Triangle).
    North,
    /// Left shoulder bumper.
    LeftBumper,
    /// Right shoulder bumper.
    RightBumper,
    /// Left stick click.
    LeftThumb,
    /// Right stick click.
    RightThumb,
    /// Start / Options / Menu.
    Start,
    /// Select / Back / Share.
    Select,
    /// D-Pad up.
    DPadUp,
    /// D-Pad down.
    DPadDown,
    /// D-Pad left.
    DPadLeft,
    /// D-Pad right.
    DPadRight,
}

/// Standard gamepad analog axes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GamepadAxis {
    /// Left stick horizontal (`-1.0` left, `+1.0` right).
    LeftStickX,
    /// Left stick vertical (`-1.0` down, `+1.0` up/forward).
    LeftStickY,
    /// Right stick horizontal (`-1.0` left, `+1.0` right).
    RightStickX,
    /// Right stick vertical (`-1.0` down, `+1.0` up).
    RightStickY,
    /// Left trigger `[0.0, 1.0]`.
    LeftTrigger,
    /// Right trigger `[0.0, 1.0]`.
    RightTrigger,
}

/// Lifecycle phase of a single multitouch contact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TouchPhase {
    /// Finger touched down.
    Started,
    /// Finger moved.
    Moved,
    /// Finger lifted normally.
    Ended,
    /// OS or gesture arbiter canceled contact.
    Canceled,
}

/// Display rotation relative to natural portrait orientation (counter-clockwise).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DisplayRotation {
    /// Natural orientation (0 degrees).
    #[default]
    Deg0,
    /// Rotated 90 degrees counter-clockwise.
    Deg90,
    /// Rotated 180 degrees.
    Deg180,
    /// Rotated 270 degrees counter-clockwise.
    Deg270,
}

/// Safe-area cutout insets expressed in physical pixels.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct SafeInsets {
    /// Left inset in physical pixels.
    pub left_px: f32,
    /// Right inset in physical pixels.
    pub right_px: f32,
    /// Top inset in physical pixels.
    pub top_px: f32,
    /// Bottom inset in physical pixels.
    pub bottom_px: f32,
}

impl SafeInsets {
    /// Clamps negative or non-finite insets to `0.0`.
    pub fn sanitized(self) -> Self {
        let clean = |v: f32| if v.is_finite() && v > 0.0 { v } else { 0.0 };
        Self {
            left_px: clean(self.left_px),
            right_px: clean(self.right_px),
            top_px: clean(self.top_px),
            bottom_px: clean(self.bottom_px),
        }
    }
}

/// Raw platform input event prior to context routing and action mapping.
#[derive(Debug, Clone, PartialEq)]
pub enum RawInputEvent {
    /// Physical keyboard key transition.
    Key {
        /// Physical key code.
        key: KeyCode,
        /// `true` on press, `false` on release.
        pressed: bool,
    },
    /// Committed Unicode character for future text/editor input fields.
    TextInput(char),
    /// Committed IME composition string for future text/editor input fields.
    ImeCommit(String),
    /// Mouse button transition.
    MouseButton {
        /// Button code.
        button: MouseButton,
        /// `true` on press, `false` on release.
        pressed: bool,
    },
    /// Relative mouse motion delta (`+dx` right, `+dy` down).
    MouseMotion {
        /// Horizontal delta in device units.
        dx: f32,
        /// Vertical delta in device units.
        dy: f32,
    },
    /// Mouse scroll wheel delta.
    MouseWheel {
        /// Horizontal scroll delta.
        dx: f32,
        /// Vertical scroll delta (`+` up).
        dy: f32,
    },
    /// Browser or desktop pointer-lock state transition.
    PointerLockChanged {
        /// `true` when pointer lock is acquired.
        locked: bool,
    },
    /// Gamepad digital button transition.
    GamepadButton {
        /// Button code.
        button: GamepadButton,
        /// `true` on press, `false` on release.
        pressed: bool,
    },
    /// Gamepad analog axis reading.
    GamepadAxis {
        /// Axis identifier.
        axis: GamepadAxis,
        /// Raw axis value (`-1..=1` for sticks, `0..=1` for triggers).
        value: f32,
    },
    /// Multitouch contact event tracked by persistent `contact_id`.
    Touch {
        /// Persistent finger identifier until `Ended` or `Canceled`.
        contact_id: u64,
        /// Contact phase.
        phase: TouchPhase,
        /// Screen X in physical pixels.
        x_px: f32,
        /// Screen Y in physical pixels.
        y_px: f32,
    },
    /// Gyroscope angular velocity reading in device coordinates (rad/s).
    Gyroscope {
        /// Angular velocity around device `+X` axis (rad/s).
        wx: f32,
        /// Angular velocity around device `+Y` axis (rad/s).
        wy: f32,
        /// Angular velocity around device `+Z` axis (rad/s).
        wz: f32,
        /// Elapsed sample duration in nanoseconds.
        sample_dt_ns: u64,
    },
    /// Gyroscope permission or hardware availability change.
    GyroAvailabilityChanged {
        /// `true` if gyroscope samples are available and permitted.
        available: bool,
    },
    /// Physical device disconnected or unplugged.
    DeviceDisconnected,
    /// Application or browser tab focus change.
    FocusChanged {
        /// `true` when window/activity holds focus.
        focused: bool,
    },
    /// Browser tab suspended or mobile activity backgrounded.
    Suspended,
    /// Viewport dimensions, DPI scale, cutout insets, or rotation changed.
    ViewportChanged {
        /// Viewport width in physical pixels.
        width_px: f32,
        /// Viewport height in physical pixels.
        height_px: f32,
        /// Logical pixel density (`>= 1.0` normally).
        scale_factor: f32,
        /// Cutout / safe-area insets in physical pixels.
        safe_insets: SafeInsets,
        /// Display rotation.
        rotation: DisplayRotation,
    },
}

impl RawInputEvent {
    /// Returns `true` if this event is a replaceable continuous sample safe to evict under overflow.
    /// Trigger axis zero/release samples are protected so Fire/Aim never stick held.
    fn is_replaceable(&self) -> bool {
        match self {
            Self::MouseMotion { .. }
            | Self::MouseWheel { .. }
            | Self::Gyroscope { .. }
            | Self::Touch {
                phase: TouchPhase::Moved,
                ..
            } => true,
            Self::GamepadAxis { axis, value, .. } => {
                !matches!(axis, GamepadAxis::LeftTrigger | GamepadAxis::RightTrigger)
                    || *value > 0.05
            }
            _ => false,
        }
    }
}

/// Raw event enriched with monotonic timestamp, tie-break counter, ownership, and focus generation.
#[derive(Debug, Clone, PartialEq)]
pub struct TimestampedEvent {
    /// Monotonic timestamp in nanoseconds.
    pub monotonic_ns: u64,
    /// Strictly increasing local ordering counter breaking equal-timestamp ties.
    pub local_counter: u64,
    /// Target player seat.
    pub seat: SeatId,
    /// Originating device.
    pub device_id: DeviceId,
    /// Focus generation active at capture time.
    pub focus_gen: u32,
    /// Raw event payload.
    pub event: RawInputEvent,
    /// Prevents merging a post-pointer-lock warp sample with subsequent real deltas.
    no_coalesce: bool,
}

impl TimestampedEvent {
    /// Canonical deterministic ordering: `(monotonic_ns, local_counter)`.
    pub fn cmp_order(&self, other: &Self) -> Ordering {
        self.monotonic_ns
            .cmp(&other.monotonic_ns)
            .then_with(|| self.local_counter.cmp(&other.local_counter))
    }
}

/// Bounded input queue that coalesces matching relative `MouseMotion` (never across pointer-lock
/// warp boundaries), evicts the oldest replaceable continuous sample under overflow before dropping
/// edges, and flags hold cancellation whenever a non-replaceable event is dropped.
#[derive(Debug)]
pub struct InputEventQueue {
    max_capacity: usize,
    next_counter: u64,
    events: VecDeque<TimestampedEvent>,
    warp_barrier: BTreeSet<(SeatId, DeviceId)>,
    /// Total events discarded (evicted replaceable samples or dropped incoming events).
    pub overflow_dropped: u64,
    /// Sticky flag signaling the mapper to cancel held controls after a non-replaceable drop.
    pub overflow_cancel_pending: bool,
}

impl InputEventQueue {
    /// Creates a bounded queue with the given capacity (minimum 16).
    pub fn new(max_capacity: usize) -> Self {
        let cap = max_capacity.max(16);
        Self {
            max_capacity: cap,
            next_counter: 0,
            events: VecDeque::with_capacity(cap.min(256)),
            warp_barrier: BTreeSet::new(),
            overflow_dropped: 0,
            overflow_cancel_pending: false,
        }
    }

    /// Allocates the next strictly increasing ordering counter to interleave external events
    /// (such as timestamped context switches) with queued raw events.
    pub fn allocate_order_counter(&mut self) -> u64 {
        let c = self.next_counter;
        self.next_counter = self.next_counter.saturating_add(1);
        c
    }

    /// Enqueues a raw event, preserving deterministic ordering and warp-boundary isolation.
    ///
    /// Returns `false` if a non-finite or zero-delta `MouseMotion` is ignored, or if the queue was
    /// full of non-replaceable events and the incoming event had to be dropped.
    pub fn push(
        &mut self,
        monotonic_ns: u64,
        seat: SeatId,
        device_id: DeviceId,
        focus_gen: u32,
        event: RawInputEvent,
    ) -> bool {
        let mut no_coalesce = false;

        match &event {
            RawInputEvent::PointerLockChanged { locked } => {
                if *locked {
                    self.warp_barrier.insert((seat, device_id));
                } else {
                    self.warp_barrier.remove(&(seat, device_id));
                }
            }
            RawInputEvent::MouseMotion { dx, dy } => {
                if !dx.is_finite() || !dy.is_finite() || (*dx == 0.0 && *dy == 0.0) {
                    return false;
                }
                if self.warp_barrier.remove(&(seat, device_id)) {
                    // Keep the first non-zero sample after acquiring pointer lock separate so a
                    // same-timestamp OS warp never coalesces with subsequent real mouse motion.
                    no_coalesce = true;
                } else if let Some(back) = self.events.back_mut()
                    && !back.no_coalesce
                    && back.seat == seat
                    && back.device_id == device_id
                    && back.focus_gen == focus_gen
                    && back.monotonic_ns == monotonic_ns
                    && let RawInputEvent::MouseMotion { dx: bx, dy: by } = &mut back.event
                {
                    let nx = *bx + *dx;
                    let ny = *by + *dy;
                    if nx.is_finite() && ny.is_finite() {
                        *bx = nx;
                        *by = ny;
                        return true;
                    }
                    return false;
                }
            }
            RawInputEvent::MouseWheel { dx, dy } if !dx.is_finite() || !dy.is_finite() => {
                return false;
            }
            RawInputEvent::GamepadAxis { value, .. } if !value.is_finite() => {
                return false;
            }
            RawInputEvent::Touch { x_px, y_px, .. } if !x_px.is_finite() || !y_px.is_finite() => {
                return false;
            }
            RawInputEvent::Gyroscope { wx, wy, wz, .. }
                if !wx.is_finite() || !wy.is_finite() || !wz.is_finite() =>
            {
                return false;
            }
            _ => {}
        }

        if self.events.len() >= self.max_capacity {
            if let Some(evict_idx) = self.events.iter().position(|e| e.event.is_replaceable()) {
                let evicted = self.events.remove(evict_idx);
                self.overflow_dropped = self.overflow_dropped.saturating_add(1);
                if let Some(ev) = evicted
                    && ev.no_coalesce
                {
                    // Preserve warp-barrier semantics for the evicted sample's owner.
                    self.warp_barrier.insert((ev.seat, ev.device_id));
                }
            } else {
                self.overflow_dropped = self.overflow_dropped.saturating_add(1);
                self.overflow_cancel_pending = true;
                return false;
            }
        }

        let counter = self.allocate_order_counter();
        self.events.push_back(TimestampedEvent {
            monotonic_ns,
            local_counter: counter,
            seat,
            device_id,
            focus_gen,
            event,
            no_coalesce,
        });
        true
    }

    /// Returns a read-only iterator over queued events in storage order.
    pub fn iter(&self) -> impl Iterator<Item = &TimestampedEvent> {
        self.events.iter()
    }

    /// Drains all queued events strictly before `end_ns` (half-open interval `[..., end_ns)`).
    ///
    /// Events with `monotonic_ns == end_ns` remain queued for the next tick window.
    pub fn drain_before(&mut self, end_ns: u64, out: &mut Vec<TimestampedEvent>) {
        self.ensure_sorted();
        while let Some(front) = self.events.front() {
            if front.monotonic_ns < end_ns {
                if let Some(ev) = self.events.pop_front() {
                    out.push(ev);
                }
            } else {
                break;
            }
        }
    }

    /// Ensures queued events are ordered deterministically by `(monotonic_ns, local_counter)`.
    pub fn ensure_sorted(&mut self) {
        let needs_sort = self
            .events
            .iter()
            .zip(self.events.iter().skip(1))
            .any(|(a, b)| a.cmp_order(b) == Ordering::Greater);
        if needs_sort {
            let mut v: Vec<_> = self.events.drain(..).collect();
            v.sort_by(TimestampedEvent::cmp_order);
            self.events.extend(v);
        }
    }

    /// Returns and clears the sticky overflow hold-cancellation flag.
    pub fn take_overflow_cancel(&mut self) -> bool {
        let was = self.overflow_cancel_pending;
        self.overflow_cancel_pending = false;
        was
    }

    /// Number of queued events.
    #[inline]
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Returns `true` if no events are queued.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Clears all pending events and warp barriers.
    pub fn clear(&mut self) {
        self.events.clear();
        self.warp_barrier.clear();
    }
}
