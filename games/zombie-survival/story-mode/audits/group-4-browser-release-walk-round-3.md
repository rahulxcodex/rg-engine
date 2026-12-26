# Atlas Phase 3 — Group 4 (Browser & Release Walk) Audit — Round 3

- **Auditor:** Independent fresh-context Round 3 Auditor (did not author the implementation)
- **Repository:** `/home/antigravity/rahulxcodex/rg-engine`
- **Branch:** `atlas3/systems`
- **Spec:** `Second-Bell-Equipment-Atlas.md` — Phase 3 "Release walk" (lines 748–754)
- **Scope:** `src/browser.rs`, `index.html`, `room.js`, `tests/atlas_systems.rs` (`release_walk_four_points`), boundary verification (`src/valley/`, `tests/phase2_phase3.rs`), and CLI verification gates.
- **Verdict:** **FAIL**

---

## Summary Table

| # | Audit Item | Score | Status | Key Evidence / Gap |
|---|---|---:|:---:|---|
| 1 | Browser adapter (`src/browser.rs`) — core, systems & sync | 9.0 / 10 | PASS | All 7 Phase 3 groups wired; `weather_rain` → `world.rain` sync; `horn` → `wildlife.react_to_horn()` sync when battery connected; `frag_collect` routes atomically through `Room::discover`; `water_m11` / `water_c3_drain` call `wildlife.sync_water`. Minor: `step("horn")` sets `f.horn = true` even on `FlatClick`; unreachable `"weather_rain"` arm inside `match`. |
| 2 | Browser UI (`index.html`, `room.js`) — controls, a11y & refresh | 8.5 / 10 | PASS | Valid semantic HTML, `aria-live="polite"`, keyboard remap, gamepad polling, IndexedDB 2-gen transactional save/restore, 7 Phase 3 `<details>` panels; `node --check` passes. Minor: `drawSystems()` is not refreshed after main `step("horn")` until another systems action or restore. Live browser runtime unverified (`wasm-bindgen` absent; `pkg/` missing). |
| 3 | Release Walk Point 1 — rain, weapons/readers, mid-crowd save | 8.5 / 10 | PASS | Headless test covers rain ON, all powers unused, 12 weapons + P15 fire modes, horn → walker `Investigate`, save/restore preserving rain & `Investigate`, and 3 readers (`KNOCK`, `HUSH`, `RECOIL`). Minor gap: does not test both feeds or firing each weapon/reader inside the rain arena loop. |
| 4 | Release Walk Point 2 — interdistrict links, recovery, wet zones | 9.0 / 10 | PASS | All 18 cross-district links verified closed pre-unlock and open post-M01..M40 (bidirectional where marked); all 3 drivables recover from `wedged = true`; dry save → all 5 water sites maintain `dry_bypass_available`, `ladder_safe_at_current_level`, and `plug_legible_reduced_particles`. Gap: headless invariants only (no 3D submerged spawn check). |
| 5 | Release Walk Point 3 — detail parity, 72 homes, 9 shards pre-M38 | 9.0 / 10 | PASS | Compares normal vs reduced-motion cues for all 9 fragments; opens all 72 unique `HOMES` twice; revisits all 9 recesses post-M11/M18/M24/M39; verifies `MAX_FACETS` (8) and `EmptyRecess`; confirms all 12 district walking loops open pre-M38. Gap: no 3D LOD geometry comparison. |
| 6 | Release Walk Point 4 — departures, 42 km² profiling & export audit | 6.5 / 10 | **FAIL** | Headless test verifies 3 independent departure archives & double-depart rejection, `VALLEY_TARGET_TRAVERSABLE_KM2 == 42.0`, atlas counts (12 districts, 17 fleet), and `ValleyWorldState` round-trip. **Honest gaps:** does not validate departures against actual seats/water/power; cannot perform 3D profiling (crowded yard / wet hotel / misty crest frame time, memory, reachable area) or lighting/collision/captions/rights export audits in this offline headless crate. |
| 7 | Repo hygiene, untouched boundaries & automated gates | 9.5 / 10 | PASS | `src/valley/` and `tests/phase2_phase3.rs` untouched (`git diff --stat` empty). `cargo fmt`, `cargo clippy -D warnings`, `cargo test` (52/52), `cargo check --target wasm32-unknown-unknown`, and `node --check` all exit 0. Minor: 3 pre-existing Cargo manifest warnings; `wasm-bindgen` CLI absent. |

- **Average Score:** `60.0 / 7 = 8.57 / 10` (threshold: `>= 9.0`)
- **Lowest Item:** `6.5 / 10` (threshold: every item `>= 8.0`)
- **Hard Fails:** None in compiled/tested headless code; Point 4 3D profiling/export audit and live browser runtime execution are **out of reach of this offline headless environment**.

---

## Verification Command Results

| Command | Result | Notes |
|---|---|---|
| `git status -sb && git diff --stat -- games/zombie-survival/story-mode/src/valley/ games/zombie-survival/story-mode/tests/phase2_phase3.rs` | PASS (exit 0) | No changes in `src/valley/` or `tests/phase2_phase3.rs`. Modified files are limited to `index.html`, `room.js`, `src/browser.rs`, `src/systems/*.rs`; untracked: `audits/`, `tests/atlas_systems.rs`. |
| `cargo fmt --all -- --check` | PASS (exit 0) | Clean formatting, no output. |
| `cargo clippy --locked -p second-bell --all-targets -- -D warnings` | PASS (exit 0) | Zero code warnings. Only 3 pre-existing manifest warnings (`workspace.package.authors`, `[lints]` inheritance on `second-bell` and `rg-abilities`). |
| `cargo test --locked -p second-bell` | PASS (exit 0) | 52 passed, 0 failed: `atlas_systems` (9), `engine_integration` (6), `phase1_atlas` (7), `phase2_phase3` (14), `room` (13), `valley_integration` (3). |
| `cargo check --locked -p second-bell --target wasm32-unknown-unknown` | PASS (exit 0) | Compiles cleanly for `wasm32-unknown-unknown` (same 3 manifest warnings). |
| `node --check games/zombie-survival/story-mode/room.js` | PASS (exit 0) | Valid JS syntax. |
| `which wasm-bindgen` | ABSENT | `wasm-bindgen` CLI not installed; `games/zombie-survival/story-mode/pkg/` does not exist. |

---

## Detailed Code Observations

### `games/zombie-survival/story-mode/src/browser.rs`
- **Horn → wildlife sync (lines 84–93):** Calls `r.valley.wildlife.react_to_horn()` when `press_horn()` is not `FlatClick`. *Minor note:* `f.horn = true` is set unconditionally before checking `press_horn()`, so `Room::tick` still processes a room horn event when the battery is disconnected.
- **Rain sync (lines 170–183):** `weather_rain` updates both `self.0.world.rain` and `self.0.valley.water_weather.cosmetic_rain`, returning `"Cosmetic rain ON"` / `"Cosmetic rain OFF"`. *Minor cleanup note:* `"weather_rain" => unreachable!()` remains on line 198 inside the `match`.
- **Water → wildlife sync (lines 203–216):** `water_m11` and `water_c3_drain` both invoke `v.wildlife.sync_water(&v.water_weather)`.
- **Atomic fragment collection (lines 326–345):** `frag_collect` routes through `self.0.discover(u32::from(idx))`, keeping `valley.fragments`, `progress.sites`, and `progress.ledger` synchronized.

### `games/zombie-survival/story-mode/index.html` & `room.js`
- Semantic HTML with `aria-live="polite"` on both `#cue` and `#sys-cue`.
- All 7 Phase 3 systems panels (`p3-terrain`, `p3-water`, `p3-wildlife`, `p3-fleet`, `p3-fragments`, `p3-secrets`, `p3-games`) are wired and refreshed by `drawSystems()` on startup, on every systems button / Short line board click, and on checkpoint restore.
- *Minor note:* Triggering `horn` via the primary `#controls` button (`room.step('horn')`) mutates `valley.wildlife`, but `frame()` only calls `draw()`, not `drawSystems()`, so `#sys-wildlife` stays stale until a systems action or restore occurs.
- `room.js` imports `./pkg/second_bell.js`, which is absent in this environment because `wasm-bindgen` is not installed. Therefore live browser runtime behavior is **unverified**.

### `games/zombie-survival/story-mode/tests/atlas_systems.rs` (`release_walk_four_points`, lines 424–597)
- Solid headless coverage for Points 1–3 and the state-serialization/slot portion of Point 4.
- Clearly bounded by headless crate scope:
  - **Point 1** does not test "both feeds" or firing every weapon/reader inside the rain arena loop.
  - **Point 2** tests `SiteStatus` invariants from a dry save rather than 3D spawn placement coordinates.
  - **Point 3** compares text/motion cue flags rather than rendered 3D high/low LODs.
  - **Point 4** verifies 3 independent departure archives and `42.0` km² target constant, but does **not** check departures against actual seats/water/power, and does **not** (and cannot) profile the crowded yard, wet hotel, and misty crest in a 3D renderer (frame time, memory, reachable area, lighting, collision, captions, or export rights).

---

## Final Verdict

**FAIL** — Average score **8.57 / 10** (< 9.0) and Item 6 (Release Walk Point 4) scores **6.5 / 10** (< 8.0).

This is **not** a code-quality failure in the headless crate: all formatting, clippy, unit/integration tests, wasm32 check, JS syntax check, and boundary checks pass cleanly. The FAIL verdict strictly reflects the unmet requirements of Atlas Phase 3 Release Walk Point 4 (actual seats/water/power departure checks, 3D frame-time/memory/reachable-area profiling, and lighting/collision/captions/rights export audits) and the absence of `wasm-bindgen` for live browser runtime verification.

### Recommended Next Steps
1. For headless crate sign-off: add a departure seat/water/power check in `release_walk_four_points`, gate `f.horn = true` behind a connected battery in `browser.rs`, and call `drawSystems()` after `step("horn")` if wildlife state changes.
2. For full Group 4 PASS: run `wasm-bindgen` to verify live browser execution of `index.html` + `room.js`, and execute Release Walk Point 4's 3D profiling and export audits inside the full 3D renderer build.
