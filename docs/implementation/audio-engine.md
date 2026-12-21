# RG Engine — Audio & Acoustic Hearing Engine (`rg-audio`)

*Implemented by **Gemini** for direct integration with RG Engine's Rendering & Physics subsystems (owned by ChatGPT).*

- **Crate:** [`crates/rg-audio`](../../crates/rg-audio/Cargo.toml)
- **Specs implemented:** [`docs/systems/03-audio.md`](../systems/03-audio.md), [`docs/logic/03-audio.md`](../logic/03-audio.md), [`docs/logic/00-world.md` §00.5](../logic/00-world.md), [`docs/logic/10-assets.md` §10.2](../logic/10-assets.md), [`docs/logic/17-watchdog.md` §17.3](../logic/17-watchdog.md)
- **External dependencies:** None beyond [`rg-contracts`](../../crates/rg-contracts/Cargo.toml) (zero C/ALSA headers required for default builds, headless servers, or WASM core compilation).

---

## 1. Architecture: Authority vs. Presentation Split

`rg-audio` separates headless simulation logic from real-time PCM rendering so dedicated Linux servers run **zero audio devices, zero sound banks, and zero DSP**:

| Side | Modules | Runs on | Responsibilities |
|---|---|---|---|
| **Authority (headless)** | `occurrence`, `hearing` | Dedicated Linux server, local host, offline story | Stride footstep clock, multi-layer cue emission, disclosure-first gating, portal Dijkstra propagation, inverse-square dB attenuation, quantized AI `HearingStimulus`. |
| **Presentation (real-time)** | `spsc`, `bank`, `dsp`, `mixer`, `engine`, `backend`, `synth` | Android, Browser WASM, Windows/Linux client | Lock-free SPSC rings, RIFF/WAVE + `smpl` loop decoding, windowed-sinc resampling, non-repeating shuffle bags, buses, ducking, virtualization, spatial DSP, peak limiter, captions, recovery. |

---

## 2. Implemented Subsystems & Algorithms

### 2.1 `occurrence.rs` — Exact Stride Clock & Occurrence Emitter
- Stores `phase_fraction` as a fraction of one stride `[0.0, 1.0)` so gait transitions (`Walk` ↔ `Sprint` ↔ `CrouchWalk`) preserve progress.
- Processes physics `GroundSegment`s in exact order, interpolating crossing coordinates, alternating `Foot::Left` / `Foot::Right`, and excluding passive lift carry, airborne travel, and teleports.
- Resets stride phase on teleport or actor generation change (`actor_gen`).
- Emits separate `Landing` events when transitioning from airborne to grounded above `landing_threshold_mps`.
- Reproduces exact doc test vectors:
  - `0.90` accumulated + `6 cm` stone + `7 cm` metal → crosses `4 cm` into metal → **1 metal step**, `0.03` remainder.
  - Doorway trace (`0.98` + `2 cm` open → 1 step, `0.00`; next tick blocked `0 cm` → 0 steps).

### 2.2 `hearing.rs` — Disclosure-First Portal Dijkstra & AI Hearing
- **Disclosure runs FIRST** (`DisclosureOracle::authorize`):
  - `Hidden` → dropped immediately (no sound, no stimulus, no caption, no reverb tail).
  - `CoarseRegion` → nondirectional `HearingStimulus` (`region_only = true`, `approx_position = None`), preventing exact distance/pan leaks.
  - `Exact` → computes inverse-square attenuation `L(d) = L_ref - 20 * log10(max(d, r_ref) / r_ref)`.
- **Portal graph (`PortalGraph`):** Dijkstra with nonnegative transmission losses, dynamic door interpolation (`open_fraction`), bounded `max_visited_rooms` budget (conservative blocked fallback on exhaustion), and cache keyed by `(room_a, room_b, graph_revision)`.
- **Strict mute/volume isolation:** Muting local output or running headlessly produces identical AI `HearingStimulus` results.

### 2.3 `spsc.rs` — Lock-Free Real-Time Rings
- `SampleRingProducer` / `SampleRingConsumer`: **100% safe Rust (`#![deny(unsafe_code)]`)** using `AtomicU32` bit-cast `f32`, cache-line-aligned (`#[repr(align(64))]`) head/tail indices, and `Acquire`/`Release` ordering.
- `CommandProducer<T>` / `CommandConsumer<T>`: bounded, pre-allocated, cache-line-aligned SPSC queue for `AudioCommand` dispatch with documented soundness invariants and clean `Drop`.

### 2.4 `bank.rs` — Assets, Resampling, Shuffle Bags & Streaming
- Full **RIFF/WAVE** decoder & PCM16 encoder supporting 8/16/24/32-bit PCM, 32-bit IEEE float, and `smpl` loop-point chunks with strict safety bounds (`MAX_DECODED_SAMPLES_PER_CLIP`, finiteness, loop range checks).
- **16-tap Blackman-windowed sinc resampler** (`resample_sinc`) scaling loop points accurately (e.g., 44.1 kHz → 48 kHz).
- **`ShuffleBag`** backed by an isolated cosmetic SplitMix64 PRNG guaranteeing no consecutive repeat across bag boundaries when variation count ≥ 2.
- **`SoundBankRegistry`** with requested → fallback locale chain (missing optional speech keeps captions active).
- **`StreamingAudioSource`** fed on worker threads into a lock-free `SampleRing` with frame-accurate seeking.

### 2.5 `dsp.rs` — Zero-Allocation Real-Time DSP
- `OnePoleSmoother`: eliminates clicks and zipper noise on gain, bus, ducking, and door occlusion transitions.
- `BiquadLowPass`: Direct Form I Butterworth LPF (Audio EQ Cookbook) with denormal protection.
- `EqualPowerPanner`: exact energy-preserving stereo gains (`L² + R² == 1.0`).
- `BinauralPanner`: headphone spatializer combining Woodworth ITD fractional delay, ILD head-shadow LPF, and front-back pinna darkening.
- `EarlyReflections` + `DiffuseReverb`: 4-tap early echoes + 4 parallel damped combs & 2 series allpasses per ear (Freeverb prime topology scaled by sample rate, feedback clamped `<= 0.94`, denormal-safe, smoothed room presets: `OUTDOOR`, `SMALL_ROOM`, `WORKSHOP`, `HALL`).
- `PeakLimiter`: instant-attack, smooth-release stereo peak limiter (`-0.5 dBFS` default ceiling).

### 2.6 `mixer.rs` — Voices, Buses, Deduplication & Clock Anchoring
- **7 independent buses:** `World`, `Local`, `Speech`, `Communication`, `Ambience`, `Music`, `Ui`.
- **Reserved priority capacity:** protects `VoiceClass::Hazard` (fuse warnings!) and `VoiceClass::Speech` even when distant bursts saturate `max_voices`.
- **Loop virtualization:** evicted looping sounds retain their exact logical sample playhead (advanced zero-alloc via `HashMap::retain` in `render_block`).
- **Cue deduplication (`CueLedger`):** predicted and confirmed events share `CueKey`; confirmation consumes prediction silently so shots never double-play; rejection fades sustained predictions (`RejectPrediction`).
- **Music ducking tokens:** speech acquires a token; `skip_dialogue_line` releases only its own token and clears its subtitle immediately.
- **Tick-to-sample anchoring (`SampleClockAnchor`):** exact `800.0` frames per 60 Hz tick at 48 kHz with fractional carry for arbitrary rates.
- **Immediate revocation (`RevokeSource`):** cuts live voices, localized tails, and captions belonging to a revoked actor/generation with zero fade leak.

### 2.7 `engine.rs`, `backend.rs`, & `synth.rs`
- `AudioEngine` orchestrates steps, hearing, banks, mixer, captions (emitted **even when muted**), browser autoplay gesture unlock (`mark_autoplay_blocked` / `unlock_after_gesture`), Android route changes (`handle_route_change`), and checkpoint generation reset (`restore_checkpoint`).
- `RealTimePullBridge::create` yields `(CommandProducer<AudioCommand>, AudioRenderCallback)` with:
  - `render_interleaved_f32(&mut [f32])` — drop-in for **`cpal`** output callbacks (Android/Windows/Linux).
  - `render_planar_f32(&mut [f32], &mut [f32])` — drop-in for **Web Audio `AudioWorklet`** WASM quantum processing.
- `HeadlessAudioBackend` (server) & `OfflineRenderBackend` (deterministic CI/WAV capture).
- `synth` provides dry procedural test generators (`concrete_footstep`, `metal_footstep`, `dry_gunshot_transient`, `fuse_warning_beep`, `sine_clip`, `looping_tone`).

---

## 3. Platform Glue Snippets (When Adding External SDK Crates)

`crates.io` is not reachable from the current sandbox environment, so `cpal` and `web-sys` are **intentionally not added** to `Cargo.toml` yet so workspace builds/tests stay 100% green offline. Drop-in wiring:

```rust
// Native (cpal) — Android / Windows / Linux:
let (cmd_tx, mut render_cb) = RealTimePullBridge::create(AudioMixerConfig::default(), 256);
let stream = device.build_output_stream(
    &config,
    move |data: &mut [f32], _| render_cb.render_interleaved_f32(data),
    err_fn,
    None,
)?;
```

```rust
// Browser (Web Audio AudioWorklet via wasm-bindgen):
// Inside AudioWorkletProcessor::process(inputs, outputs):
render_cb.render_planar_f32(out_left, out_right);
// Call engine.unlock_after_gesture(current_tick) inside the first pointer/key gesture handler.
```

---

## 4. Verification Summary

All 11 integration/acceptance tests in [`crates/rg-audio/tests/audio_acceptance.rs`](../../crates/rg-audio/tests/audio_acceptance.rs) pass with zero warnings under `cargo clippy --workspace --all-targets -- -D warnings`:
- Exact stone → metal stride boundary (`0.90 + 0.06 + 0.07` → metal step, `0.03` remainder)
- Worked doorway trace (`0.98 + 0.02`, blocked tick, `2 m` passive lift carry, landing impact)
- `70 dB @ 1 m` → `10 m` → `50 dB` − `15 dB` closed door → rejected (`35 < 40 dB`); open door → heard (`+10 dB` margin)
- Portal Dijkstra budget exhaustion fallback
- Watchdog secrecy: hidden blocked, coarse nondirectional, immediate revocation, muted/unmuted AI hearing parity, captions emitted when muted
- Prediction/confirmation dedup & rejection fade-out
- Reserved hazard slots surviving busy mixes + virtualized loop playhead clock advancement
- Music ducking, dialogue skip token release, exact `800` frames/tick anchor, autoplay block/unlock, checkpoint restore
- WAV PCM16 + `smpl` loop round-trip, corrupt/NaN rejection, 44.1→48 kHz sinc resampling, `ShuffleBag` zero back-to-back repeats
- DSP invariants (`L²+R²=1`, biquad LPF attenuation, binaural ILD, bounded stable reverb, peak limiter ceiling), streaming feeder, CPAL + planar bridge rendering
- Multithreaded SPSC concurrency stress test (40,000 samples + 10,000 commands, exact FIFO order)
