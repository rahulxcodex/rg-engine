# Audio & Input Integration Guide

This note has been superseded by **[`docs/audio-input-implementation.md`](../audio-input-implementation.md)** after consolidating the earlier prototype crates onto `rg-core` (`crates/core`), `crates/input`, and `crates/audio` (with a 1-line `pub use rg_core::SurfaceId;` re-export in `crates/physics/src/query_scene.rs`).

## Quick pointer

- `crates/core/src/lib.rs` — shared IDs, `TickCommand`, `DisclosureOracle`, `CaptionCue`, `TouchControlLayoutSnapshot`, `AudioListenerState`, `PortalAcousticState`, `AcousticOccluder`, `AudioStatusSnapshot`, `PlatformLifecycleEvent`.
- `crates/input/` — converts platform events to `rg_core::TickCommand`, computes read-only `preview_look_delta()`, and exposes `touch.snapshot()` / `snapshot_into()` for HUD layout matching.
- `crates/audio/` — adapts `rg_physics::MotionReport` via `motion_step_from_ground_segments`, consumes `AudioListenerState::from_pose(camera.pose, room)`, and drives `cpal` (`render_interleaved_f32`) or Web Audio `AudioWorklet` (`render_planar_f32`) via `AudioEngine::new_realtime`.

See [`docs/audio-input-implementation.md`](../audio-input-implementation.md) for exact adapter snippets and honest verification limits (offline shims only; `rg-physics`, `rg-render`, and `rg-demo` await an online `cargo test --locked --workspace --all-features` run).
