# Audit Report — Group 4: Browser & Release Walk (Round 1)

- **Repository:** `/home/antigravity/rahulxcodex/rg-engine`
- **Branch:** `atlas3/systems`
- **Spec:** `Second-Bell-Equipment-Atlas.md` lines 748–754 ("Release walk")
- **Auditor:** Independent fresh-context auditor (read-only on source/tests/config)
- **Date:** 2026-12-26
- **Verdict:** **FAIL** (average **6.0 / 10**, 4 items below 8)

## Summary Table

| Item | Score | Status | Notes |
| --- | :---: | :---: | --- |
| Release walk 1 (I1–I4 rain, feeds, P15, guns, readers, crowd-edge save) | 4 / 10 | FAIL | Only rain + horn + save/restore smoke check; missing both-feeds/P15-alone matrix, all 12 guns, 3 readers, and active crowd crossing arena edge. |
| Release walk 2 (Interdistrict links both ways, vehicle recovery, wet zones) | 6 / 10 | FAIL | Covers bidirectional routing after unlock and hatchback recovery; missing pre-change traversal and dry-save wet-zone re-entry / submerged-spawn assertion. |
| Release walk 3 (Detail compare, homes x2, 9 recesses, 8 facets, M38 detour) | 5 / 10 | FAIL | Covers 9 empty recesses after machine changes and 8-facet cap; missing high/low detail comparison, opening every household twice, and pre-M38 detour check. |
| Release walk 4 (3 departures, profiling, 42 km², export audit) | 3 / 10 | FAIL | Only checks constant `42.0` and `ValleyWorldState` JSON round-trip; missing 3 departures, profiling, measured area/frame time/memory, and export audits. |
| Browser reachability (`browser.rs`, `index.html`, `room.js`) | 8 / 10 | PASS* | All 7 Phase 3 groups wired and `wasm32-unknown-unknown` compiles; **live browser execution NOT verified** (`wasm-bindgen`/`wasm-pack` absent, `pkg/` missing). Minor wiring splits noted. |
| CI cleanliness & guardrails | 10 / 10 | PASS | `fmt`, `clippy -D warnings`, `test` (51/51), `wasm32` check all exit 0; `src/valley/` and `tests/phase2_phase3.rs` untouched. |
| **Average** | **6.0 / 10** | **FAIL** | Requires every item >= 8, average >= 9.0, zero hard fails. |

## Verification Commands Run

| Command | Result |
| --- | --- |
| `git status && git branch --show-current` | Branch `atlas3/systems`; modified files limited to `index.html`, `room.js`, `src/browser.rs`, `src/systems/*`; untracked `tests/atlas_systems.rs`. |
| `git diff --stat HEAD -- games/zombie-survival/story-mode/src/valley/ games/zombie-survival/story-mode/tests/phase2_phase3.rs` | Empty (neither modified nor deleted/weakened). |
| `cargo fmt --all -- --check` | Exit 0 (no formatting diffs). |
| `cargo clippy --locked -p second-bell --all-targets -- -D warnings` | Exit 0 (zero clippy warnings; only pre-existing workspace manifest lints). |
| `cargo test --locked -p second-bell` | Exit 0 (51 passed, 0 failed: `atlas_systems` 8, `engine_integration` 6, `phase1_atlas` 7, `phase2_phase3` 14, `room` 13, `valley_integration` 3). |
| `cargo check --locked -p second-bell --target wasm32-unknown-unknown` | Exit 0. |
| `node --check games/zombie-survival/story-mode/room.js` | Exit 0 (`JS syntax OK`). |
| `which wasm-bindgen wasm-pack` / `ls games/zombie-survival/story-mode/pkg` | Neither binary installed; `pkg/` directory does not exist. |

## Browser Verification Scope (Explicit)

- **Tested live in browser:** **None.** `wasm-bindgen` / `wasm-pack` are not installed in this environment and `games/zombie-survival/story-mode/pkg/` has not been built, so `index.html` + `room.js` cannot load `./pkg/second_bell.js` here.
- **Verified statically / by compiler:** `cargo check --locked -p second-bell --target wasm32-unknown-unknown`, `node --check games/zombie-survival/story-mode/room.js`, and manual code inspection of `src/browser.rs`, `index.html`, `room.js`, and `src/systems/mod.rs`.

## Detailed Findings

### Release Walk Point 1 — 4 / 10
Spec (line 750): *"Test I1–I4 in rain with both feeds, the P15 alone and all powers unused. Repeat with every gun and the three readers. Save while a crowd crosses the arena edge."*
- **Evidence present:** `tests/atlas_systems.rs` (`release_walk_four_points`, lines 400–411) sets `room.world.rain = true`, ticks once with `horn: true`, checkpoints, restores, and asserts `restored.world.rain`.
- **Gaps:**
  - Does not test both feeds vs. P15 alone.
  - Does not loop over all 12 ranged weapons or the 3 resonance readers.
  - Does not explicitly verify all powers unused across the loop.
  - Does not simulate a crowd crossing the arena edge during save/restore.
  - Does not exercise I1–I4 anchors as a group.

### Release Walk Point 2 — 6 / 10
Spec (line 751): *"Travel all interdistrict links in both directions before and after each change. Recover a stranded vehicle, re-enter every wet zone from a dry save and confirm no submerged spawns."*
- **Evidence present:** `tests/atlas_systems.rs` (lines 413–438) unlocks every cross-district edge via `unlock_mission_links`, verifies forward and reverse routing for all bidirectional edges through `valley_bridge::build_valley_navigation()`, and recovers a wedged hatchback to `"I1"`.
- **Gaps:**
  - Does not test link traversal **before** each mission/state change (only after unlocking all edges).
  - Does not re-enter every wet zone (`IFPuddles`, `LDelta`, `E4Sump`, `CLakeAndPool`, `DSpillway`) from a dry checkpoint/save or assert no submerged spawns inside `release_walk_four_points`.
  - Only checks recovery for `Hatchback` (default `VehicleState`), not the other 2 drivable vehicle kinds.

### Release Walk Point 3 — 5 / 10
Spec (line 752): *"Compare high and low detail at each clue. Open every household twice. Revisit all nine shard recesses after changing a machine state. Confirm eight facets maximum, no repeated rewards and no inaccessible detour before M38."*
- **Evidence present:** `tests/atlas_systems.rs` (lines 440–457) verifies `HOMES.len() == 72` with valid `HomeCondition`, collects R01–R09, triggers machine state changes (`complete_m11_lock`, `complete_m18_pump`, `trigger_m24_spill_warning`, `complete_m39_still_lamps`), verifies `facets_earned == MAX_FACETS` (8), and asserts every recess returns `CollectOutcome::EmptyRecess`.
- **Gaps:**
  - Does not compare high vs. low detail at each clue (fragments/secrets).
  - Does not simulate opening every household twice (only checks `HOMES.len() == 72` and `HomeCondition` enum matching).
  - Does not assert no inaccessible detour before M38.

### Release Walk Point 4 — 3 / 10
Spec (line 753): *"Run the three departures against actual seats, water and power. Profile the crowded yard, wet hotel and misty crest separately. Record reachable area, frame time and memory before accepting the 42 km² target. Audit lighting, collision, captions and rights on every chosen export."*
- **Evidence present:** `tests/atlas_systems.rs` (lines 459–465) asserts `VALLEY_TARGET_TRAVERSABLE_KM2 == 42.0` and round-trips `ValleyWorldState` via `to_bytes()` / `from_bytes()`.
- **Gaps:**
  - Does not execute/validate the 3 departures against seat, water, and power budgets.
  - Does not record profiling data (frame time, memory) for the crowded yard, wet hotel, and misty crest.
  - Does not compute/record measured reachable area against the 42 km² target.
  - Does not audit lighting, collision, captions, or rights on chosen exports.

### Browser Reachability — 8 / 10
- **Strengths:**
  - `src/browser.rs` exposes `systems_action(&mut self, action: &str, arg: &str)` and `systems_view(&self)` on `#[wasm_bindgen] pub struct Clinic`.
  - All 7 Phase 3 domains are represented in `index.html` (`#atlas3`), `room.js`, and `src/browser.rs`: terrain & elevations, water & weather, wildlife (5 actors), fleet & West Road hatchback, fragments R01–R09, PA/secrets/easter eggs, and all 3 minigames (`Two taps`, `Short line`, `Float test`).
  - `room.js` calls `drawSystems()` after actions, on init, and after IndexedDB restore (`room.js:173`).
  - `index.html` uses semantic `<details>`/`<summary>` panels and `aria-live="polite"` cue output (`#sys-cue`).
  - `src/systems/mod.rs` initializes all 12 districts' PA nodes and 3 drivable vehicles in `ValleyWorldState::new()`, and validates schema, fragment rewards, and streaming sector invariants on `from_bytes()`.
- **Minor issues to note:**
  1. `room.js` lines 99–103 only render buttons for district `I` secret, `K` egg, and `A` egg (though `browser.rs` accepts all district codes `A..L`).
  2. `weather_rain` in `browser.rs` toggles `v.water_weather.cosmetic_rain`, separate from `self.0.world.rain`.
  3. `wild_horn` calls `v.wildlife.react_to_horn()` separately from `step("horn")`, which sets `f.horn = true` and presses `west_road_car.press_horn()` without updating wildlife.
  4. `ft_run` in `browser.rs` unconditionally forces `v.float_test.untimed_mode = true`.
  5. Live browser execution could not be performed without `wasm-bindgen` / `pkg/`.

### CI Cleanliness & Guardrails — 10 / 10
- All required Rust checks pass cleanly with exit code 0.
- `games/zombie-survival/story-mode/src/valley/` is completely untouched.
- `games/zombie-survival/story-mode/tests/phase2_phase3.rs` is completely untouched and all 14 tests pass.

## Exact Fixes Needed to Pass

1. **Release walk 1 (`tests/atlas_systems.rs`):** Expand to test I1–I4 in rain across both feeds, P15 alone, powers unused, every ranged weapon (12) and the 3 resonance readers, and save/restore while a walker/crowd actively crosses the arena edge.
2. **Release walk 2 (`tests/atlas_systems.rs`):** Verify interdistrict links both **before** and **after** each mission/change; recover all 3 drivable vehicle types when stranded; serialize a dry state, re-enter all 5 wet zones, and assert no submerged spawns.
3. **Release walk 3 (`tests/atlas_systems.rs`):** Add high/low detail clue comparison check (preserving chalk/dropped items/clues across detail modes), simulate opening each of the 72 households twice without duplicate reward/state corruption, and assert no inaccessible detour before M38.
4. **Release walk 4 (`tests/atlas_systems.rs` + audit notes):** Add explicit checks or documented/measured fixtures for the 3 departures (seats, water, power), frame-time/memory/area measurements (or explicit blocker report if 3D scene/renderer is outside this crate), and lighting/collision/caption/rights export audit notes.
5. **Browser polish (optional/recommended):**
   - Sync `weather_rain` with `world.rain` (or clearly document separation in UI) and let `step("horn")` notify `wildlife.react_to_horn()`.
   - Add district selector or buttons for all 12 secrets/eggs in `room.js`, and allow toggling timed vs. untimed mode for `Float test`.
   - When `wasm-bindgen` is available, build `pkg/` and run a real browser smoke pass against `index.html`.
