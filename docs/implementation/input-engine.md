# Input & Command Engine (`rg-input`)

This note has been superseded by **[`docs/audio-input-implementation.md`](../audio-input-implementation.md)** after consolidating the earlier prototype crates onto `rg-core` (`crates/core`), `crates/input`, and `crates/audio`.

- **Crate path:** `crates/input/` (`rg-input`, Rust edition `2024`, `#![forbid(unsafe_code)]`)
- **Modules:** `adapter`, `bindings`, `device`, `mapper`, `receiver`, `replay`, `touch`, `wire`
- **Status:** Hardened against the swarm audit (no `.abs()` on `i32::MIN`/`i16::MIN`, RFC-1982 wraparound, trigger unsuppression on release after context switch, `last_aim_q` preservation on substitution, `Deg90`/`Deg270` gyro axes, touch disconnect cancellation, owner-keyed warp eviction, epoch/gen-gated wire-reject stats).
- **Verification note:** Verified offline via scratch `glam`/`thiserror` shims (`12/12` `input_acceptance` tests). Not yet run via `cargo test --locked --workspace --all-features` (crates.io HTTP 403 in VM); `winit`, Android `GameActivity`, `wasm-bindgen`, and `serde` persistence remain future work.

See [`docs/audio-input-implementation.md`](../audio-input-implementation.md) for architecture details, audit fixes, integration hooks, and full limitations.
