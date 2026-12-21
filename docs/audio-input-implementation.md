# Audio and input implementation notes

This document describes the hardened `rg-input` and `rg-audio` crates rebuilt directly on `rg-core` (Rust edition `2024`, `glam`, `thiserror`, deterministic `BTreeMap`/`BTreeSet`/`VecDeque` collections). It mirrors the structure and verification honesty of [rendering-physics-implementation.md](rendering-physics-implementation.md).

## Crate layout

| Crate | Path | Responsibility | Safety posture |
|---|---|---|---|
| `rg-core` (extended) | `crates/core/src/lib.rs` | Shared IDs (`SurfaceId`, `RoomId`, `PortalId`, `RegionId`, `SoundBankId`, `SubtitleKey`, `TeamId`, `SeatId`, `GrantRevision`, `ConnectionGen`), `ActionInstanceId`/`ActionOrigin`/`EventId`/`CueKey`, `StateDigest`, `DisclosureOracle`/`TeamDisclosureRule`, `CaptionCue`, `ActionId`/`TickCommand`, `TouchControlRect`/`TouchControlLayoutSnapshot`, `AudioListenerState`, `PortalAcousticState`, `AcousticOccluder`, `AudioStatusSnapshot`, `PlatformLifecycleEvent`. | Inherits workspace defaults; no `unsafe` added. |
| `rg-physics` (1-line change) | `crates/physics/src/query_scene.rs` | Replaces its local `SurfaceId` tuple struct with `pub use rg_core::SurfaceId;` so physics and audio share one canonical surface ID type without changing `rg_physics::SurfaceId`. | Unchanged. |
| `rg-input` | `crates/input/` | Cross-platform raw event queue, bindings & context stack, multitouch controller, gyro calibrator, look preview, 273-byte max wire codec, authoritative `ServerCommandReceiver`, replay buffer, and Android/Web/Bot adapters. | `#![forbid(unsafe_code)]`, `missing_docs = "warn"`, `unreachable_pub = "warn"`, `unused_must_use = "deny"`. |
| `rg-audio` | `crates/audio/` | `StepAccumulator`, portal Dijkstra propagation & AI hearing, disclosure-first `CaptionQueue`, lock-free SPSC rings, WAV PCM/float decoding & sinc resampling, spatial DSP (`BinauralPanner`, `EarlyReflections`, `DiffuseReverb`, `PeakLimiter`), real-time `AudioMixer`, `AudioEngine`, and pull callback bridges. | `#![deny(unsafe_code)]` (encapsulated `unsafe` only in `spsc.rs`'s `CommandRingInner<T>`), same crate lints. |

The earlier standalone prototype crates were removed during consolidation into `rg-core`, `crates/input`, and `crates/audio`. `Cargo.toml` lists all six active workspace members (`core`, `physics`, `render`, `demo`, `input`, `audio`), and `Cargo.lock` resolves `rg-input` and `rg-audio` against `glam`, `rg-core`, and `thiserror 2.0.21`.

## Audit defects fixed

### `rg-core` and `rg-input`

- **Signed minimum & validation overflow (`crates/core/src/lib.rs`, `crates/input/src/wire.rs`).** Quantized range checks avoid `.abs()` on `i32::MIN` and `i16::MIN`, preventing debug panic / wraparound bypasses; wire decoding strictly rejects oversized packets, trailing bytes, reserved bits, non-canonical zero aim assist, invalid enums, and non-monotonic sequences/ticks.
- **RFC-1982 sequence wraparound (`crates/input/src/wire.rs`, `crates/input/src/receiver.rs`).** `seq_gt`, `seq_ge`, and `seq_le` use `(a.wrapping_sub(b) as i32) > 0` with half-range ambiguity returning `false` in both directions.
- **Trigger unsuppression (`crates/input/src/mapper.rs`).** `GamepadAxis::LeftTrigger | RightTrigger` always calls `clear_suppressed_control(control)` when `v <= release_t` even if `!was_down`, so releasing a trigger after a context switch never swallows the next pull (while spurious `Released` edges remain guarded by `if was_down`).
- **Missing-input aim preservation (`crates/input/src/receiver.rs`).** `SeatQueue` tracks `last_aim_q: (i32, i16)` updated on non-substituted finalized commands and reuses it on substitutions instead of snapping avatar facing to `(0, 0)`.
- **Display-rotated gyroscope axes (`crates/input/src/device.rs`, `crates/input/src/mapper.rs`).** Fixes `DisplayRotation::Deg90` (`(cx, -cy)`) and `DisplayRotation::Deg270` (`(-cx, cy)`) alongside `Deg0` and `Deg180`, with bias calibration, outlier clamping, and resume-gap rejection.
- **Disconnect, warp, and wire-reject hygiene (`crates/input/src/mapper.rs`, `crates/input/src/device.rs`, `crates/input/src/receiver.rs`).** Tracks `touch_device: Option<DeviceId>` so `cancel_device` cancels active touch contacts/stick/look accumulators on disconnect; warp-sample eviction keys on the evicted owner `(ev.seat, ev.device_id)`; wire-decode failures bump `stats.rejected` only when the 16-byte header matches session epoch, registered seat, and `connection_gen`.

### `rg-audio`

- **Zero-allocation real-time path (`crates/audio/src/mixer.rs`, `crates/audio/src/backend.rs`, `crates/audio/src/spsc.rs`).** Pre-allocates `voice_pool` (with `BinauralPanner` delay lines), bounded `virtual_pool`, `stream_pool` (with scratch buffers), and `scheduled_queue`; unboxes `AudioCommand::Play`; uses fixed `[Option<u64>; 32]` duck tokens; and chunks `AudioRenderCallback::render_planar_f32` through a fixed `planar_scratch` without `resize()`.
- **Off-RT GC return ring (`crates/audio/src/mixer.rs`, `crates/audio/src/backend.rs`).** `MixerReturnQueues` ships finished clips/streams and duck-token completions off the audio callback thread to `AudioEngine::poll_gc_and_completions()`.
- **SPSC overflow & cache alignment (`crates/audio/src/spsc.rs`).** Uses 128-byte cache-line padding (`CachePadded`), checked `checked_next_power_of_two()` bounds returning `Option`, zero-length `Release` skip, and `flush_epoch`/`flush_target` seek flush on `SampleRing`.
- **Revocation, secret reverb, and same-gen re-reveal (`crates/audio/src/mixer.rs`, `crates/audio/src/engine.rs`).** Routes secret sources to an isolated `secret_reverb`, flushes shared `reverb` and the 1 ms `PeakLimiter` lookahead on `RevokeSource`, and distinguishes full-gen revocations (`GrantRevision(0)`) from revision-scoped revocations so legitimate same-gen re-reveals (`gen == max_revoked_gen && rev >= min_allowed_revision`) are no longer permanently locked out. `CaptionQueue::push` enforces `redacted_for` and descending priority sorting/capping.
- **WAV decoding & resampling (`crates/audio/src/bank.rs`).** Replaces unchecked byte math with `checked_add`, rejects `0xFFFE` extensible headers / inconsistent `block_align` & `byte_rate` / unaligned `data` / non-forward `smpl` loops, and scales sinc `half_taps` with downsampling ratio with loop-safe wrapping.
- **Portal hearing & occlusion (`crates/audio/src/hearing.rs`, `crates/audio/src/engine.rs`).** `PortalGraph` caches position-independent `(portal_loss_db, intermediate_dist_m, entry_portal_pos, exit_portal_pos)`, uses real inter-portal Euclidean distances and weighted Dijkstra cost, rejects `unreachable` paths, applies cross-room `trace_path_occlusion_db`, enforces unified `MIN_REF_RADIUS_M = 0.1` and `dist >= max_range_m`, uses `direct_gain_mult = 10^(-loss_db/20)`, and deterministically quantizes `approx_position`.
- **Causal `BinauralPanner` tap (`crates/audio/src/dsp.rs`).** Adds a `+1.0` sample causal base delay (`delayed = delay_samples.max(0.0) + 1.0`, reserving `len - 5` for `max_delay`) so near-center pans (`0.0 < delay < 1.0`) never wrap `i0` into the oldest pre-overwrite ring slot. Also adds NaN/Inf/denormal sanitization, flat-magnitude Schroeder `AllPassFilter`, Freeverb `0.015` comb scaling, and relative-snapping `OnePoleSmoother`.
- **Secondary layer stops, route-change mirroring, and edge-triggered underruns (`crates/audio/src/engine.rs`, `crates/audio/src/mixer.rs`).** `same_cue_group` stops/rejects secondary layers alongside primary cues in `reject_prediction` and `skip_dialogue_line`; `AudioEngine` stores and mirrors `bus_gains`, `master_gain`, and `headphone_spatialization` inside `handle_route_change` and `rebuild_realtime_callback`; `StreamSlot::starved` increments `underruns` once per starvation transition instead of once per sample.
- **Step emission, sample clock, and clamps (`crates/audio/src/occurrence.rs`, `crates/audio/src/mixer.rs`).** Handles zero-length arriving-segment boundary attribution, `MAX_CROSSINGS_PER_SEGMENT = 16`, stance-aware `max_range_m`, explicit touchdown point for `Landing`, working `fractional_sample_carry` in `SampleClockAnchor`, clamped `sample_rate >= 4_000`, oldest-tie voice stealing, and per-control-block virtual loop resurrection/advance.

## Integration hooks (`rg-demo` / `rg-render` / `rg-physics`)

Both `rg-input` and `rg-audio` depend only on `rg-core`, `glam`, and `thiserror`. Host crates (`rg-demo` or a future `rg-world`) bridge them to `rg-physics` and `rg-render` with small adapters:

### `rg-core::TickCommand` -> `rg_physics::MotionIntent`

```rust
let intent = rg_physics::MotionIntent {
    movement: cmd.move_vec(),
    yaw: cmd.aim_angles_rad().0,
    crouch: cmd.is_held(rg_core::ActionId::Crouch),
    sprint: cmd.is_held(rg_core::ActionId::Sprint),
    sprint_allowed: gameplay_allows_sprint,
    jump_pressed: cmd.was_pressed(rg_core::ActionId::Jump),
};
```

For rendering between fixed ticks, add `input_mapper.preview_look_delta()` (computed read-only from unconsumed queued events, never storing stale pre-scaled deltas). For touch HUD rendering, draw directly from `input_mapper.touch.snapshot()` (`Vec<TouchControlLayoutSnapshot>`, or `snapshot_into` to reuse a buffer).

### `rg_physics::MotionReport` -> `motion_step_from_ground_segments`

`rg_physics::MotionReport` exposes `ground_segments: Vec<GroundSegment>`, `carried`, `landing_speed: Option<f32>`, `sweep_residual`, and `jumped`. Convert the segments and pass host-owned context (`tick`, `actor`, `actor_gen`, `gait`, mapped `rg_audio::Stance`, `grounded_before`, `grounded_after`):

```rust
let segs: Vec<(glam::Vec3, glam::Vec3, rg_core::SurfaceId)> = report
    .ground_segments
    .iter()
    .map(|s| (s.from, s.to, s.surface))
    .collect();
let step = rg_audio::motion_step_from_ground_segments(
    tick,
    actor,
    actor_gen,
    gait,
    audio_stance, // note: rg_physics::Stance has {Standing, Crouched}; rg_audio::Stance adds Prone
    grounded_before,
    grounded_after,
    report.landing_speed,
    &segs,
);
let events = audio_engine.process_motion(&step, team, room, region);
```

Note that `motion_step_from_ground_segments` marks `is_teleport = false` and `counts_toward_stride = true` on every segment; hosts carrying actors via lifts or teleporting them should construct `MotionSegment` directly and set those flags explicitly.

### `rg_render::Camera::pose` -> `AudioListenerState`

```rust
let listener = rg_core::AudioListenerState::from_pose(camera.pose, listener_room);
audio_engine.set_listener(listener.into(), listener_room);
```

`AudioListenerState::world_to_listener_audio` maps right-handed world offsets (`-Z` forward) into audio listener space `(+right, +up, +ahead)`.

### Captions and touch layout HUD

- Read `audio_engine.captions.active()` (each `CaptionCue` is already redacted via `CaptionCue::redacted_for` and sorted by descending priority before capping).
- Read `input_mapper.touch.snapshot()` / `snapshot_into(&mut buf)` for safe-area logical HUD bounds matching hit-testing identically.
- Read `audio_engine.status()` (`AudioStatusSnapshot`, including `output_latency_ms` and `stream_buffer_bytes`) for diagnostics.

### Native `cpal` and Web Audio `AudioWorklet` callback hooks

```rust
// Create once off-RT:
let (mut audio_engine, mut render_cb) =
    rg_audio::AudioEngine::new_realtime(config, 256).expect("power-of-two capacity");

// Native interleaved stereo callback (e.g. cpal output stream):
//   render_cb.render_interleaved_f32(out_interleaved);

// Browser planar stereo callback (e.g. AudioWorklet process()):
//   render_cb.render_planar_f32(left_channel, right_channel);

// Periodic main-thread maintenance (drops retired clips/streams off-RT):
//   audio_engine.poll_gc_and_completions();
```

## Verification and limits

- **Offline environment restriction:** `crates.io` returned HTTP 403 inside this VM during this work. As a result, `rg-core`, `rg-input`, and `rg-audio` were compiled and tested offline via scratch `glam` and `thiserror` shims using `rustc --edition 2024 -D warnings`, `clippy-driver -D warnings`, and `rustdoc -D warnings`. They have **not** yet been built or verified via `cargo test --locked --workspace --all-features` against real crates.io packages.
- **Offline test counts (from merged working tree):**
  - `rg-core`: 11/11 unit tests passed.
  - `rg-input`: 12/12 `input_acceptance` integration tests passed.
  - `rg-audio`: 13/13 tests passed (1/1 unit test `dsp::tests::allpass_has_flat_magnitude_response`, 12/12 `audio_acceptance` integration tests).
- **Not recompiled in this VM:** `rg-physics`, `rg-render`, and `rg-demo` were **not** recompiled here after replacing `rg_physics::SurfaceId` with `pub use rg_core::SurfaceId;` (because their crates.io deps are unavailable offline). `rg_core::SurfaceId` derives a strict superset (`Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash`) and `rg-physics` already depends on `rg-core`, so compilation must still be verified in an online environment with `cargo test --locked --workspace --all-features`.
- **Remaining non-blocking audit follow-ups & shipping gaps:**
  - Host platform bindings remain future work: `cpal` device streams, Web Audio `AudioWorklet` / `wasm-bindgen` glue, `winit` desktop input wiring, Android `GameActivity` sensors/touch glue, and `rg-demo` integration.
  - Audio content/codec gaps: compressed codecs (Opus, Vorbis, AAC), disk streaming, and `SoundBankRegistry` LRU eviction / claim ref-counting are not implemented yet.
  - Minor audio follow-ups noted in the second audit: `reverb_contributors` is a 64-entry ring (can evict secret tails under heavy firefight churn), `Public`-audience Watchdog cues gated by `TeamDisclosureRule` with `is_secret = false` still route to shared `reverb`, `unlock_after_gesture` re-emits loop `Play` without deduping already-playing loops or resuming offset, captions emit before `portal.unreachable` / `max_range_m` checks, and `mix_stream_sample` uses nearest-neighbor resampling.
  - Serialization (`serde`) persistence for bindings/replays/checkpoints, Miri/TSan checks, and a custom RT allocation-counter harness have not been run.
