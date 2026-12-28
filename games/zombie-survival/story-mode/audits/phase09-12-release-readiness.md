# Phases 09–12 · Vehicles, survival, UI, accessibility, platform & release readiness

**UNVERIFIED** against the 9/10 release target. Implemented deterministic 60 Hz Rust modules, browser JS mirrors, integration test suites, and QA ledger tracking for all 56 items across Phases 09 (`095`–`103`, `114`–`124`), 10 (`125`–`136`), 11 (`137`–`150`), and 12 (`151`–`160`).

## Deliverables

- **Phase 09 Rust:** [`src/systems/vehicles_survival_p09.rs`](../src/systems/vehicles_survival_p09.rs) (`#![forbid(unsafe_code)]`, zero new dependencies)
- **Phase 09 Browser:** [`vehicles-p09.js`](../vehicles-p09.js)
- **Phase 09 Tests:** [`tests/vehicles_survival_p09.rs`](../tests/vehicles_survival_p09.rs) (20 tests covering `095`–`103` and `114`–`124`)
- **Phase 10 Rust:** [`src/systems/ui_a11y_p10.rs`](../src/systems/ui_a11y_p10.rs)
- **Phase 10 Browser:** [`ui-a11y-p10.js`](../ui-a11y-p10.js)
- **Phase 10 Tests:** [`tests/ui_a11y_p10.rs`](../tests/ui_a11y_p10.rs) (11 tests covering `125`–`136`)
- **Phase 11 Rust:** [`src/systems/platform_p11.rs`](../src/systems/platform_p11.rs)
- **Phase 11 Tests:** [`tests/platform_p11.rs`](../tests/platform_p11.rs) (7 tests covering `137`–`148`)
- **Phase 12 Tests:** [`tests/release_p12.rs`](../tests/release_p12.rs) (5 integrated route, interruption, recovery, accessibility, and stress tests)
- **Node QA Suite:** [`qa/phase09_12.test.mjs`](../qa/phase09_12.test.mjs)

## Reproduction

From `games/zombie-survival/story-mode/`:

```sh
cargo test --locked -p second-bell --test vehicles_survival_p09 --test ui_a11y_p10 --test platform_p11 --test release_p12
node --test qa/phase09_12.test.mjs qa/validate_ledger.test.mjs
node qa/validate_ledger.mjs
```

## Remaining External Verification (Cannot Be Fabricated)

- **Reference hardware benchmarks:** Ryzen 5 5600 / RTX 3060 High and GTX 1660 Super Low (`1920×1080`, 180 s × 3 runs, 2-hour soak).
- **Toolchain in this environment:** `wasm-bindgen` and `blender` were not installed, so WASM bundling and Blender GLB validation were not re-run in this session.
- **Human & second-machine gates:** Five-person blind usability/accessibility/audio reviews (`126`, `127`, `158`), independent second-tester reproduction, and second clean-machine release build (`151`, `160`).

All 56 new ledger records remain honestly marked `UNVERIFIED` pending those external checks.
