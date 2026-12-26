# Audit Report — Group 4: Browser & Release Walk (Round 2)

- **Repository:** `/home/antigravity/rahulxcodex/rg-engine`
- **Branch:** `atlas3/systems`
- **Spec:** `Second-Bell-Equipment-Atlas.md` lines 748–754 ("Release walk")
- **Auditor:** Independent fresh-context Round 2 auditor (read-only on source/tests/config)
- **Date:** 2026-12-26
- **Verdict:** **FAIL** (average **7.2 / 10**, 3 items below 8; up from Round 1 average **6.0 / 10**)

## Summary Table

| Item | Round 1 | Round 2 | Status | Notes |
| --- | :---: | :---: | :---: | --- |
| Release walk 1 (I1–I4 rain, feeds, P15, guns, readers, crowd-edge save) | 4 / 10 | **6 / 10** | FAIL | Checks rain + horn + save/restore + `WEAPONS.len() == 12` fire-mode presence + `P15` + `[KNOCK, HUSH, RECOIL]` + `walkers.len() >= 4`; still does not run both-feeds vs. P15-alone matrix, actually fire/cycle all 12 guns & 3 readers, verify all powers unused, or move a crowd across the arena edge during save. |
| Release walk 2 (Interdistrict links both ways, vehicle recovery, wet zones) | 6 / 10 | **8 / 10** | PASS | Checks all 18 cross-district links locked **before** unlock and open both ways **after** unlock, recovers wedged hatchback to `"I1"`, and clones dry→wet state checking `e4_top_ladder_usable()` and `c_roof_routes_dry()`. Minor gaps: not per-mission-change, only Hatchback recovered, does not re-enter all 5 wet zones from a serialized dry save. |
| Release walk 3 (Detail compare, homes x2, 9 recesses, 8 facets, M38 detour) | 5 / 10 | **6 / 10** | FAIL | Checks 72 `HOMES` twice (metadata only), collects R01–R09, runs machine state changes, confirms `MAX_FACETS` (8) and `EmptyRecess`, and asserts `any(unlock_mission < 38)`. Missing high/low detail comparison at each clue, stateful household reopen checks, and proof of no inaccessible detour before M38. |
| Release walk 4 (3 departures, profiling, 42 km², export audit) | 3 / 10 | **5 / 10** | FAIL | Exercises `room.departure()` archive/freeze + rejects second departure, asserts `42.0` target, counts, and deterministic `ValleyWorldState` round-trip. Missing 3 distinct departures against seat/water/power budgets; 3D runtime profiling (frame time/memory/reachable area) and export audits (lighting/collision/captions/rights) cannot run without a 3D runtime/exporter. |
| Browser reachability (`browser.rs`, `index.html`, `room.js`) | 8 / 10 | **8 / 10** | PASS* | All 7 Phase 3 domains wired with `#sys-district` (`A..L`) selector, atomic `Room::discover` for `frag_collect`, deterministic PA cooling in `Room::tick`, `wasm32` check & `node --check` pass. **Live browser execution NOT verified** (`wasm-bindgen` absent, `pkg/` not built). Minor splits remain (`weather_rain` vs `world.rain`, `step("horn")` vs `wild_horn`, forced `untimed_mode`). |
| CI cleanliness & guardrails | 10 / 10 | **10 / 10** | PASS | `fmt`, `clippy -D warnings`, `test` (53/53), `wasm32` check, and `node --check` all exit 0; `src/valley/` and `tests/phase2_phase3.rs` untouched. |
| **Average** | **6.0 / 10** | **7.2 / 10** | **FAIL** | Requires every item >= 8, average >= 9.0, and zero hard fails. |

## Verification Commands Run

| Command | Result |
| --- | --- |
| `git status && git branch --show-current` | Branch `atlas3/systems`; modified files: `index.html`, `room.js`, `src/browser.rs`, `src/systems/*`; untracked: `tests/atlas_systems.rs`, `audits/`. |
| `git diff --stat -- games/zombie-survival/story-mode/src/valley/ games/zombie-survival/story-mode/tests/phase2_phase3.rs` | Empty (both completely untouched). |
| `cargo fmt --all -- --check` | Exit 0 (no formatting diffs). |
| `cargo clippy --locked -p second-bell --all-targets -- -D warnings` | Exit 0 (zero clippy warnings; only pre-existing workspace/manifest warnings). |
| `cargo test --locked -p second-bell` | Exit 0 (53 passed, 0 failed: `atlas_systems` 9, `engine_integration` 6, `phase1_atlas` 7, `phase2_phase3` 14, `room` 13, `valley_integration` 3). |
| `cargo check --locked -p second-bell --target wasm32-unknown-unknown` | Exit 0. |
| `node --check games/zombie-survival/story-mode/room.js` | Exit 0. |
| `which wasm-bindgen` | Not found (`pkg/` not built in this VM). |

## Verified at Engine/Data/Test Level vs. Requires Full 3D Runtime / Browser Tooling

- **Verified in this VM (engine/data/test/static):**
  - Rust compilation (native + `wasm32-unknown-unknown`), formatting, clippy `-D warnings`, and all 53 integration tests.
  - `room.js` syntax via `node --check`.
  - Complete static wiring of all 7 Phase 3 domains in `src/browser.rs`, `index.html`, and `room.js`, including the new district selector (`A`–`L`).
  - Atomic `Room::discover` routing for `frag_collect` and deterministic PA cooling via `Room::tick`.
  - `room.departure()` archive/freeze semantics and deterministic `ValleyWorldState` binary round-trip.
  - Locked-before / open-after bidirectional routing for all 18 interdistrict links via `valley_bridge`.
- **Not runnable in this VM (requires missing tooling or full 3D runtime):**
  - **Live browser execution:** `wasm-bindgen` is absent and `games/zombie-survival/story-mode/pkg/` does not exist, so `index.html` + `room.js` cannot load `./pkg/second_bell.js` here.
  - **3D runtime profiling (Release walk 4):** Separate profiling of crowded yard, wet hotel, and misty crest for frame time, memory, and measured reachable area against the 42 km² target requires a live 3D scene/renderer runtime.
  - **Export audits (Release walk 4):** Visual/content audits of lighting, collision, captions, and rights on every chosen export require the actual exported assets and renderer.

## Detailed Findings

### Release Walk 1 — 6 / 10 (FAIL)
Spec (line 750): *"Test I1–I4 in rain with both feeds, the P15 alone and all powers unused. Repeat with every gun and the three readers. Save while a crowd crosses the arena edge."*
- **Evidence:** `tests/atlas_systems.rs:429-451` enables `room.world.rain = true`, verifies `WEAPONS.len() == 12` and each has `second_bell_fire_mode(w.id).is_some()`, checks `second_bell_fire_mode("P15").is_some()`, asserts `[KNOCK, HUSH, RECOIL] == [1, 2, 3]`, ticks with `horn: true`, saves/restores checkpoint, and asserts `restored.world.rain` and `restored.world.walkers.len() >= 4`.
- **Gaps:**
  - Presence checks (`is_some()` and constant array equality) do not actually exercise firing/switching every gun or using the three resonance readers.
  - Does not run the matrix of both feeds vs. P15 alone vs. all powers unused.
  - Does not simulate a crowd crossing the arena edge during save/restore.

### Release Walk 2 — 8 / 10 (PASS)
Spec (line 751): *"Travel all interdistrict links in both directions before and after each change. Recover a stranded vehicle, re-enter every wet zone from a dry save and confirm no submerged spawns."*
- **Evidence:** `tests/atlas_systems.rs:453-495` checks all 18 cross-district links return `None` before unlock, unlocks them via `unlock_mission_links`, verifies forward and reverse routing for all bidirectional edges, recovers a wedged hatchback to `"I1"`, and transitions a cloned `dry_world` to `wet_world` asserting `e4_top_ladder_usable()` and `c_roof_routes_dry()`.
- **Remaining minor gaps:**
  - Does not re-check routing between each individual mission change (only all-locked vs. all-unlocked).
  - Does not test recovery for the other two drivable vehicle kinds.
  - Does not serialize/restore a dry checkpoint and re-enter all 5 wet zones (`IFPuddles`, `LDelta`, `E4Sump`, `CLakeAndPool`, `DSpillway`) with explicit no-submerged-spawn assertions.

### Release Walk 3 — 6 / 10 (FAIL)
Spec (line 752): *"Compare high and low detail at each clue. Open every household twice. Revisit all nine shard recesses after changing a machine state. Confirm eight facets maximum, no repeated rewards and no inaccessible detour before M38."*
- **Evidence:** `tests/atlas_systems.rs:497-521` loops over all 72 `HOMES` twice asserting valid `HomeCondition` and non-empty `id`, collects R01–R09, triggers machine state changes (`complete_m11_lock`, `complete_m18_pump`, `trigger_m24_spill_warning`, `complete_m39_still_lamps`), verifies `facets_earned == MAX_FACETS` (8) and `EmptyRecess` on revisit, and checks `all_cross_district_edges().any(|e| e.unlock_mission < 38)`.
- **Gaps:**
  - Missing high vs. low detail comparison at each clue.
  - Iterating static `HOMES` metadata twice is not a stateful double-open / no-duplicate-reward test.
  - `any(|e| e.unlock_mission < 38)` only proves one pre-M38 link exists, not that no detour is inaccessible before M38.

### Release Walk 4 — 5 / 10 (FAIL)
Spec (line 753): *"Run the three departures against actual seats, water and power. Profile the crowded yard, wet hotel and misty crest separately. Record reachable area, frame time and memory before accepting the 42 km² target. Audit lighting, collision, captions and rights on every chosen export."*
- **Evidence:** `tests/atlas_systems.rs:523-534` calls `room.departure()`, confirms the pre-departure archive restores and a second `departure()` errors, asserts `VALLEY_TARGET_TRAVERSABLE_KM2 == 42.0`, `DISTRICTS.len() == 12`, `FLEET_ASSIGNMENTS.len() == 17`, and verifies `ValleyWorldState` binary round-trip counts (`pa_nodes == 48`, `vehicles == 3`, `facets == MAX_FACETS`).
- **Gaps:**
  - Does not run the three distinct departures against actual seats, water, and power budgets.
  - Frame time, memory, measured reachable area (vs. the 42 km² constant), and export lighting/collision/caption/rights audits are unmeasured/unperformed in this crate.

### Browser Reachability — 8 / 10 (PASS*)
- **Improvements verified in Round 2:**
  - `room.js:100-116` now includes a `#sys-district` dropdown covering all 12 districts (`A`–`L`) for PA trigger, secret solve/collect, reward card inspection, and easter egg stepping.
  - `src/browser.rs:319-338` routes `frag_collect` atomically through `self.0.discover(u32::from(idx))` so `valley.fragments`, `progress.sites`, and `progress.ledger` cannot desync.
  - `src/lib.rs:182` cools all PA nodes deterministically inside `Room::tick`.
  - `tests/atlas_systems.rs:399-421` (`room_discover_keeps_ledger_and_fragments_synced`) verifies both invariants.
- **Minor remaining issues:**
  - Live browser execution could not run (`wasm-bindgen` absent; `pkg/` missing).
  - `weather_rain` (`browser.rs:181`) toggles `v.water_weather.cosmetic_rain` independently of `self.0.world.rain`.
  - `step("horn")` (`browser.rs:84-90`) does not notify `v.wildlife.react_to_horn()`.
  - `ft_run` (`browser.rs:442-457`) unconditionally sets `v.float_test.untimed_mode = true`.

### CI Cleanliness & Guardrails — 10 / 10 (PASS)
- All required formatting, lint, test, `wasm32`, and JS syntax checks pass with exit code 0.
- `games/zombie-survival/story-mode/src/valley/` and `games/zombie-survival/story-mode/tests/phase2_phase3.rs` remain completely untouched.

## Exact Fixes Needed to Pass

1. **Release walk 1 (`tests/atlas_systems.rs`):** Exercise the actual matrix in rain: both feeds vs. P15 alone vs. powers unused; equip/fire/reload across all 12 ranged weapons and query the 3 resonance readers; simulate a walker crossing the arena edge during checkpoint save/restore.
2. **Release walk 3 (`tests/atlas_systems.rs`):** Add clue-level high/low detail comparison checks (verifying cues/chalk/items remain legible in low detail), stateful double-open verification across all 72 homes if applicable, and a pre-M38 detour reachability assertion against the mission-unlocked route graph.
3. **Release walk 4 (`tests/atlas_systems.rs` + release docs):** Model/test the three distinct departures against actual seats, water, and power budgets. Document the 3D runtime profiling blocker explicitly (or supply measured frame time, memory, reachable area, and export lighting/collision/caption/rights audit logs once the 3D runtime and asset exports are run).
4. **Browser polish (recommended):** Sync `weather_rain` with `world.rain` (or label the separation clearly), notify `wildlife.react_to_horn()` from `step("horn")`, expose a timed/untimed toggle for `Float test`, and run a live browser smoke pass once `wasm-bindgen` is installed.
