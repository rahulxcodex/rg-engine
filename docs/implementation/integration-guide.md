# Integration Guide — Audio & Input (`Gemini`) ↔ Rendering & Physics (`ChatGPT`)

This guide defines the exact drop-in integration surface for **ChatGPT** (Rendering & Physics) and future RG Engine hosts (`rg-world`, `rg-server`, Android, Browser WASM, PC).

## 1. Crate Layout

```text
Cargo.toml                    # Root workspace (edition 2021, zero external crates yet)
crates/
  rg-contracts/               # Shared zero-dep DTOs, math, IDs, clock, disclosure & handoff traits
  rg-input/                   # Complete input sampling, touch, quantization, wire codec & server receiver
  rg-audio/                   # Complete step emitter, portal Dijkstra hearing, DSP, WAV, mixer & recovery
```

All three crates enforce:
- `#![forbid(unsafe_code)]` in `rg-contracts` and `rg-input`
- `#![deny(unsafe_code)]` in `rg-audio` (narrowly scoped `#[allow(unsafe_code)]` only inside the audited lock-free `CommandRingInner` SPSC queue in `spsc.rs`)
- Zero warnings under `cargo clippy --workspace --all-targets -- -D warnings`
- Zero warnings under `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`
- Canonical coordinates: **Right-handed, meters, `+Y` up, camera/listener forward `-Z`, radians internally**

---

## 2. Converting Math Types (`glam` / `serde`)

To keep `rg-contracts` zero-dependency while `crates.io` is offline, ChatGPT's crates can either use `rg_contracts::{Vec2, Vec3, Quat, Basis}` directly or add trivial 3-line `From` impls for `glam`:

```rust
impl From<glam::Vec3> for rg_contracts::Vec3 {
    fn from(v: glam::Vec3) -> Self { Self::new(v.x, v.y, v.z) }
}
impl From<glam::Quat> for rg_contracts::Quat {
    fn from(q: glam::Quat) -> Self { Self::new(q.x, q.y, q.z, q.w) }
}
```

---

## 3. Tick Loop Wiring (`docs/logic/00-world.md` §00.3)

| Phase | Call Site | Subsystem Handoff |
|---|---|---|
| **Clock** | `FixedStepClock::default_client_60hz().advance_to(now)` | Clamps catch-up to 4 ticks, ignores negative deltas, flags suspension gaps. |
| **Phase 1 · Intent** | Client: `input_mapper.build_next_tick_command(tick)`<br>Server: `server_rx.finalize_tick_for_seat(seat, tick)`<br>Bot: `bot_intent.into_tick_command(...)` | Emits quantized `TickCommand` into Physics & Gameplay; server emits `FinalizedReceipt` for reconciliation. |
| **Phase 2 · Motion** | Physics outputs `MotionStepReport` (with `GroundSegment` flags for lift carry, teleport, airborne) | Passed to `audio_engine.process_motion(&report, team, room, region)`. |
| **Phase 3–4 · Actions & Effects** | Accepted shots/reloads/melee/throwables emit `WorldSoundEvent` sharing `ActionInstanceId` & `CueKey` | Both predicted (client) and confirmed (server) share the same `CueKey` so audio never double-plays. |
| **AI Sensing** | `audio_engine.evaluate_ai_hearing(&event, ..., &disclosure, &occluder)` | Runs identically muted, unmuted, or headlessly; disclosure filters **first**. |
| **Presentation Audio** | `audio_engine.submit_event(&event, spec, &disclosure, &occluder)` | Updates mixer voices & `CaptionQueue` (captions emit even when muted!). |
| **Rendering Frame** | Camera adds `input_mapper.pending_look_preview_rad()` once (uncommitted preview)<br>HUD reads `audio_engine.captions.active()`, `audio_engine.status()`, and `input_mapper.touch.layout_snapshots()` | Identical touch hit rects for input & HUD; authorized direction-safe captions; live telemetry. |
| **Audio Callback** | Native `cpal`: `render_cb.render_interleaved_f32(buf)`<br>Web `AudioWorklet`: `render_cb.render_planar_f32(l, r)` | Lock-free, zero-allocation SPSC pull. Dedicated server uses `HeadlessAudioBackend`. |

---

## 4. What ChatGPT's Subsystems Need to Provide

### Physics → Audio
1. Populate `rg_contracts::MotionStepReport` each tick in Phase 2:
   - Include ordered `GroundSegment`s (setting `is_support_travel = true` for moving lifts/platforms, `is_teleport = true` on teleport/respawn, `is_airborne = true` off ground).
   - Provide `grounded_before`, `grounded_after`, `landing_impact_speed`, `support_material`, `stance`, and `gait`.
2. Push door/opening state changes to `audio_engine.propagation.portals.set_portal_open_fraction(portal_id, open_fraction)` (or `upsert_portal`).
3. Implement `rg_contracts::AcousticOccluder` (`trace_occlusion_loss_db(from, to) -> f32`) using Parry ray casts — or pass `&rg_contracts::NoOcclusion` initially during Gate A.

### Rendering → Input & Audio
1. Draw touch controls using `input_mapper.touch.layout_snapshots()` (`TouchControlRect` in logical safe-area coordinates) so visuals match hit-testing pixel-for-pixel.
2. Add `input_mapper.pending_look_preview_rad()` to the camera orientation for low-latency visual look; never feed that delta back into simulation (ticks retire it automatically).
3. Render `audio_engine.captions.active()` using `CaptionDirection` (honoring `RegionOnly` and `None` without ever leaking exact angles on hidden/coarse objectives).
4. Optionally display `audio_engine.status()` in the profiler overlay and prompt for user gesture when `awaiting_user_gesture == true` on browsers.

### Game Mode / Watchdog → Audio
- Implement `rg_contracts::DisclosureOracle` (or reuse `TeamDisclosureRule` / `AllowAllDisclosure`).
- Call `audio_engine.revoke_source(actor, actor_gen)` whenever an object's disclosure grant is revoked.

---

## 5. Verification Commands

```bash
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --release
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```

Current status: **28/28 tests passing**, zero compiler/clippy/rustdoc warnings, release build passing cleanly.
