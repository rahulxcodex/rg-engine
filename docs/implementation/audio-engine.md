# Audio & Hearing Engine (`rg-audio`)

This note has been superseded by **[`docs/audio-input-implementation.md`](../audio-input-implementation.md)** after consolidating the earlier prototype crates onto `rg-core` (`crates/core`), `crates/input`, and `crates/audio`.

- **Crate path:** `crates/audio/` (`rg-audio`, Rust edition `2024`, `#![deny(unsafe_code)]`)
- **Modules:** `backend`, `bank`, `dsp`, `engine`, `hearing`, `mixer`, `occurrence`, `spsc`, `synth`
- **Status:** Hardened against the swarm audit (pre-allocated RT voice/stream/binaural pools, off-RT GC return ring, isolated `secret_reverb` + limiter flush + revision-scoped re-reveal, checked WAV decoding, position-independent `PortalGraph` cache, causal `BinauralPanner` tap, edge-triggered underruns).
- **Verification note:** Verified offline via scratch `glam`/`thiserror` shims (`13/13` tests). Not yet run via `cargo test --locked --workspace --all-features` (crates.io HTTP 403 in VM); `cpal`, Web Audio `AudioWorklet`, compressed codecs, and disk streaming remain future work.

See [`docs/audio-input-implementation.md`](../audio-input-implementation.md) for architecture details, audit fixes, integration hooks, and full limitations.
