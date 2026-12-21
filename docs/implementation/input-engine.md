# RG Engine — Input & Command Engine (`rg-input`)

*Implemented by **Gemini** for direct integration with RG Engine's Rendering & Physics subsystems (owned by ChatGPT).*

- **Crate:** [`crates/rg-input`](../../crates/rg-input/Cargo.toml)
- **Specs implemented:** [`docs/systems/04-input.md`](../systems/04-input.md), [`docs/logic/04-input.md`](../logic/04-input.md), [`docs/logic/09-multiplayer.md` §09.2–09.3](../logic/09-multiplayer.md)
- **External dependencies:** None beyond [`rg-contracts`](../../crates/rg-contracts/Cargo.toml) (zero OS/SDK headers required for default builds, headless servers, or WASM core compilation).

---

## 1. Module Breakdown

| Module | Purpose |
|---|---|
| `device` | `RawInputEvent`, layout-independent `KeyCode`, `MouseButton`, `GamepadButton`, `GamepadAxis`, `TouchPhase`, `DisplayRotation`, `SafeInsets`, `TimestampedEvent`, and bounded overflow-safe `InputEventQueue`. |
| `bindings` | Descending-priority `InputContext` stack (`Gameplay < Dialogue < EditorCapture < ModalMenu < SystemPrompt`), multi-binding `BindingMap`, conflict detection (`Reject`/`Swap`/`UnbindExisting`), mandatory `MenuCancel` protection, `ResponseCurve`, and accessibility `InputProfile`. |
| `touch` | `TouchController` with persistent `contact_id` ownership locking, safe-area logical conversion, virtual thumbstick clamping, drag look, left-handed mirroring, button scaling, rotation rebuild/cancel, and shared `TouchControlLayoutSnapshot` hit rects for Rendering. |
| `mapper` | Full `InputMapper` pipeline: half-open tick windows `[t_start, t_end)`, exact subinterval stick angular-rate integration, one-time mouse/drag consumption, pointer-lock synthetic warp discard, gyro bias calibration + gap rejection, active-source sets, toggle/hold/tap-or-hold modes, fractional look residual carry, live look-preview retirement, playlist fairness policy & capped aim-assist recording, and synthetic `ActionEdgeKind::Canceled` edges. |
| `wire` | Deterministic little-endian binary `InputBundle` codec with header consistency validation, strict range/enum/ordering checks, and redundant command overlap well under the **273-byte** average datagram budget (`docs/logic/09-multiplayer.md` §09.2). |
| `receiver` | Authoritative `ServerCommandReceiver`: per-seat `ConnectionGen` validation, epoch check, bounded future-lead check, per-tick bundle rate limiting, out-of-order reorder buffer, dedup by sequence/tick, missing-input substitution (holds movement up to 2 ticks, clears fire/look/edges, emits synthetic `Canceled` for lost holds, immediate neutral on disconnect), and `FinalizedReceipt` acknowledgments. |
| `replay` | `InputReplayRecorder` & `InputReplayPlayer` with deterministic 64-bit `StateDigest` verification across 30/60/120 render FPS and headless hosts. |
| `adapter` | Zero-dep translators for `AndroidMotionEvent`, `WebGamepadSnapshot` (W3C standard mapping with Y inversion), and `BotIntentInput` (producing identical `TickCommand`s for AI bots). |

---

## 2. Critical Invariants Enforced

1. **Short tap preservation:** Press at `4 ms` + release at `9 ms` produces `[Pressed, Released]`, `held = false`, `press_count == 1` in one 60 Hz command; subsequent catch-up ticks emit zero repeats.
2. **Half-open tick windowing:** Events stamped exactly at `t_end` stay queued for the next tick window.
3. **Distance vs. rate separation:** Mouse motion and touch drag are consumed once (never multiplied by `dt`). Right-stick and gyroscope rates integrate strictly across their active subintervals (`90°/s` for 2 × 60 Hz ticks = `3.0°`).
4. **No double-applied look preview:** `pending_look_preview_rad()` exposes unconsumed local look motion before the next tick; `build_next_tick_command()` retires the consumed delta atomically.
5. **Cancellation vs. release:** Focus loss, device disconnect, rotation, pointer unlock, context push/pop, and server packet-loss substitution emit `ActionEdgeKind::Canceled`, never `Released`, preventing accidental firing of charged throws/shots.
6. **Residual carry:** Sub-step micro mouse motions accumulate in `yaw_residual` / `pitch_residual` across ticks instead of rounding down to zero forever.
7. **Contact locking:** Thumb 1 starting on the virtual stick keeps owning that stick even if dragged across the look region; lifting finger 1 never reassigns fingers 2 or 3.
8. **Shared HUD rectangles:** `touch.layout_snapshots()` returns exact logical safe-area rectangles so ChatGPT's 2D renderer draws controls at the exact same bounds hit-tested by `rg-input`.
9. **Aim assist off by default:** `PlaylistInputPolicy::default()` disables aim assistance; when enabled by a playlist, adjustments are capped and recorded transparently in `TickCommand::aim_assist`.

---

## 3. Platform Integration Examples

- **Desktop (`winit`)**: map `WindowEvent::KeyboardInput` (passing `event.repeat` to `is_os_repeat`), `DeviceEvent::MouseMotion` (raw delta), `CursorGrabMode::Locked` transitions (`PointerLockChanged`), and `Focused` (`FocusChanged`) straight into `mapper.push_event(monotonic_ns, device_id, raw_event)`.
- **Android (`GameActivity`)**: convert each pointer sample to `AndroidMotionEvent` → `.into()` → `RawInputEvent::Touch`, forward `Sensor::TYPE_GYROSCOPE` readings to `RawInputEvent::Gyroscope`, and push cutout/orientation updates via `RawInputEvent::ViewportChanged`.
- **Browser (`wasm-bindgen` / `web-sys`)**: request pointer lock inside a user gesture, emit `PointerLockChanged`, convert `TouchEvent`s by `Touch.identifier`, map `navigator.getGamepads()` via `WebGamepadSnapshot`, and emit `Suspended` on `visibilitychange` hidden.
- **AI Bots (`rg-ai`)**: construct `BotIntentInput` and call `.into_tick_command(epoch, seat, seq, tick)` so bots pass through the exact same movement/action validation path as humans.

---

## 4. Verification Summary

All 14 integration/acceptance tests in [`crates/rg-input/tests/input_acceptance.rs`](../../crates/rg-input/tests/input_acceptance.rs) pass with zero warnings under `cargo clippy --workspace --all-targets -- -D warnings`:
- Short tap between frames (`4 ms → 9 ms`) + catch-up ticks
- Half-open tick boundary routing (`t == t_end` → next tick)
- `12`-unit mouse drag = `1.2°` once + `90°/s` stick × 2 ticks = `3.0°` + preview retirement
- Identical `StateDigest` across 30, 60, and 120 render FPS
- Radial dead-zone formula (`r = 0.6, d = 0.2 → 0.5`) + trigger hysteresis
- Dual bindings active-source set, OS repeat ignore, diagonal unit-disk clamp, micro-look residual carry
- Dialogue context push/pop, synthetic `Canceled`, pointer-lock synthetic warp discard, focus loss
- 3 simultaneous touches with contact ownership lock + rotation rebuild/cancel
- Gyro bias calibration, axis rotation, and resume-gap rejection
- Binding conflict detection, `Swap`, mandatory `MenuCancel` protection, per-zoom sensitivity (1×–8×)
- Playlist aim-assist off by default & capped/recorded when enabled
- Wire codec round-trip well under 273 bytes + malformed/header-mismatch rejection + replay player
- Android/Web/Bot adapter translation tests
- `ServerCommandReceiver` epoch/conn-gen/future-lead/dup rejection, 2-tick hold then neutral fallback, synthetic `Canceled`, disconnect neutralization, and `FinalizedReceipt`
