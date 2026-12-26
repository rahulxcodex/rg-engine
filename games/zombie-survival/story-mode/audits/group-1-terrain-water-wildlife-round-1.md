# Atlas Phase 3 Audit — Group 1: Terrain, Water & Weather, Wildlife (Round 1)

- **Repository:** `/home/antigravity/rahulxcodex/rg-engine`
- **Branch:** `atlas3/systems` (`5a25213`)
- **Role:** Independent fresh-context auditor (read-only on source/test/config files)
- **Spec Reference:** `Second-Bell-Equipment-Atlas.md` lines 620–655 ("Terrain pass from ridge to delta", "Water and weather", "Wildlife and road life")
- **Overall Verdict:** **PASS** (all items ≥ 8, average **9.0 / 10.0**, zero hard fails)

## Verification Commands Run

| Command | Exit | Result |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | Clean (no formatting diffs) |
| `cargo clippy --locked -p second-bell --all-targets -- -D warnings` | 0 | Clean (no rustc/clippy warnings; 3 pre-existing Cargo manifest lint warnings in `Cargo.toml`, `games/zombie-survival/story-mode/Cargo.toml`, and `engine/crates/abilities/Cargo.toml`) |
| `cargo test --locked -p second-bell --test atlas_systems -- terrain water_weather wildlife` | 0 | `3 passed; 0 failed; 0 ignored; 5 filtered out` |

Test output:
```text
running 3 tests
test wildlife_behaviors_and_water_sync ... ok
test water_weather_sites_safety_and_persistence ... ok
test terrain_heightfield_assets_roads_and_grades ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 5 filtered out; finished in 0.00s
```

## Summary Score Table

| # | Audit Item | Score | Hard Fail | Key Evidence |
|---|---|---:|:---:|---|
| 1 | Terrain — Elevation datum, district elevations & heightfield | 9 / 10 | No | `terrain.rs:10, 166-281`; all 12 districts & key anchors match spec |
| 2 | Terrain — Flora, rocks, road modules, rail gauge & grass contract | 9 / 10 | No | `terrain.rs:16-25, 45-163`; 11 assets, widths, 1.435 m gauge, 5 grass invariants |
| 3 | Terrain — Grade checks & cross-district reporting | 9 / 10 | No | `terrain.rs:284-327`; `< 10%` check, `INFINITY` guard, all 18 links evaluated |
| 4 | Water & weather — Five sites, depth classification & silent cues | 9 / 10 | No | `water_weather.rs:8-57, 98-139`; dry/shin/waist/swim, puddles capped at shin |
| 5 | Water & weather — State transitions, looks & spill persistence | 9 / 10 | No | `water_weather.rs:61-75, 153-326`; 4 G01 looks, spill independent of cosmetic rain |
| 6 | Wildlife — Five actors, perches & safety invariants | 9 / 10 | No | `wildlife.rs:20-73`; 5 actors, 3 crow perches, no prompt steal/active-cue spawn |
| 7 | Wildlife — Story/water reactions & cue guards | 9 / 10 | No | `wildlife.rs:109-187`; `sync_water`, horn, cup-rhythm ignore, skiff dart |
| 8 | Browser reachability (`browser.rs`, `index.html`, `room.js`) | 9 / 10 | No | `browser.rs:170-243, 462-486`; `index.html:43-51`; `room.js:78-89, 116-119` |
| 9 | Tests & CI verification | 9 / 10 | No | `tests/atlas_systems.rs:42-188`; 3/3 passed, 0 ignored |

**Average:** `81 / 9 = 9.0 / 10.0`

## Hard-Fail Checklist

- **CI failing (`fmt` / `clippy` / `test`):** No — all three exited 0.
- **Missing spec item (district, site, actor, or contract):** No — all 12 districts, 11 terrain asset specs, 5 water sites, 4 weather looks, 5 wildlife actors, and 3 crow perches are implemented.
- **Skipped or weakened test:** No — 0 ignored tests; assertions test concrete invariants.
- **Crash or soft lock:** No — guarded against `horizontal_m <= 0.0` (`terrain.rs:285`), IDW zero distance (`terrain.rs:268`), `e4_pump_stage` clamped to `3` (`water_weather.rs:201`), `crows_airborne` clamped to `3` (`wildlife.rs:172`), and `#[serde(default)]` on added `WildlifeState` fields (`wildlife.rs:96-106`).

## Detailed Findings

### 1. Terrain pass from ridge to delta (`games/zombie-survival/story-mode/src/systems/terrain.rs`)
- **Datum & elevations (`lines 10, 166-254`):** L2 = 0 m, I +18, J +15, K +9, H +32, F +45..+72 (F1=45, F2=54, F3=63, F4=72), G +40..+66 (G1=40, G2=49, G3=57, G4=66), E +52..+120 (E1/E2=120, E3=86, E4=52), A +160..+225 (A1=160, A2=190, A3=225, A4=205), B +210, C +152, D +166. Matches spec verbatim.
- **Continuous heightfield (`lines 259-281`):** Inverse-distance weighting across all 48 district walking-loop anchors, exact at anchors (`dist < 1e-6`).
  - *Minor note:* Stepped spillway channel and E4 drainage tunnel cut are not explicitly carved into `elevation_at`.
- **Assets, road modules & grass (`lines 16-25, 45-163`):** All 11 `TERRAIN_ASSETS` specs preserve fire-stair views (`preserves_fire_stair_views: true`). Widths match spec (6 m two-way asphalt + 1 m shoulders each = 8 m, 3.5 m service lane, 2 m footpath, 4 m bridge panel, 1.435 m rail gauge). `GRASS_INTERACTION` encodes all 5 required flags plus `WalkerFoot_Collider`.
- **Grades (`lines 284-327`):** `is_vehicle_grade_legal` checks `< 10.0%`; `cross_district_grade_reports()` evaluates all 18 edges from `valley::routes::all_cross_district_edges()`.

### 2. Water and weather (`games/zombie-survival/story-mode/src/systems/water_weather.rs`)
- **Depth classification (`lines 8-57`):** `Dry` (≤ 0.05 m), `Shin` (≤ 0.45 m), `Waist` (≤ 1.15 m), `Swim` (> 1.15 m). `must_holster()` only on `Swim`. `from_puddle_meters()` caps puddles at `Shin`. Captions cover all depths silently.
- **Five sites (`lines 98-139`):** `IFPuddles`, `LDelta`, `E4Sump`, `CLakeAndPool`, `DSpillway` all have `has_dry_bypass: true`, layer/motion specs, safety/persistence notes, and silent cues.
- **Weather looks & spill independence (`lines 61-75, 249-263`):** `Overcast`, `Dusk`, `Blackout`, `ColdMorning`; `set_cosmetic_weather()` never alters `spill_stage`.
- **Transitions (`lines 190-257`):** F3 steam vent, M11 lock (`1.4 → 0.0 m`), E4 pump (`0 → 1 → 2 → 3`), C3 hotel pool drain (never drains Lake Vela), M24 spill warning, M39 lamps off / spill stilled.
  - *Minor note:* `site_status()` sets `dry_bypass_available`, `ladder_safe_at_current_level`, and `plug_legible_reduced_particles` to literal `true`, and invariant getters (`e4_top_ladder_usable`, `c_roof_routes_dry`, `d_intake_fenced`, `lake_vela_filled`) always return `true`.

### 3. Wildlife and road life (`games/zombie-survival/story-mode/src/systems/wildlife.rs`)
- **Five actors & perches (`lines 20-73`):** `RescueDog_E1`, `ValleyDeer_B04`, `CarrionCrow` (perches `K2`, `H1`, `F4`), `RiverEel_L4`, `RiverTrout`. All enforce `can_steal_prompt: false` and `can_spawn_in_active_cue: false`.
  - *Minor note:* P8 ANIM clip names / G07 fallback metadata are not represented on `WildlifeSpec`.
- **Reactions & sync (`lines 109-187`):** `sync_water()` updates `c3_pool_drained` and `l_tide_low`. `may_spawn(active_cue)` returns `!active_cue`. `react_to_noise(true)` ignores cup rhythm; non-cup noise lifts crows `0 → 1 → 2 → 3`. `react_to_skiff()` checks `!c3_pool_drained`.

### 4. Browser Reachability (`src/browser.rs`, `index.html`, `room.js`)
- **Terrain:** `browser.rs:462-467`, `index.html:43`, `room.js:116-117`. Datum, rail gauge, steep link count, and all 12 district elevation ranges displayed.
  - *Minor note:* Read-only summary; `TERRAIN_ASSETS`, `GRASS_INTERACTION`, and `RoadModuleKind` are not exposed in `systems_view()`.
- **Water & weather:** `browser.rs:170-217, 468-478`, `index.html:44-47`, `room.js:78-84, 118`. Interactive buttons for all 4 looks, rain toggle, F3 vent, M11 lock (with `wildlife.sync_water`), E4 pump step, C3 drain (with `wildlife.sync_water`), M24 warning, and M39 lamps.
  - *Minor note:* `trigger_spill_release()` and `site_status()` are not wired to the browser UI; unknown `weather_look` arg silently defaults to `Overcast`.
- **Wildlife:** `browser.rs:219-243, 479-486`, `index.html:48-51`, `room.js:86-89, 119`. Interactive buttons for horn, noise, cup rhythm, S15 dog, and skiff toggle.
  - *Minor note:* `dog_heard_at_e3`, `m35_started`, and `settle_crows()` lack browser buttons, and `room.js:119` omits `s.wildlife.trout_darting` even though `browser.rs:485` returns it.

### 5. Non-Blocking Polish Suggestions
1. In `tests/atlas_systems.rs`, add assertions for `may_spawn(true/false)`, `m35_started`, `dog_with_kim()`, midpoint `elevation_at` continuity, and a specific steep cross-district link report.
2. In `room.js:119`, display `trout_darting`, and optionally expose browser controls for `trigger_spill_release`, `dog_heard_at_e3`, `m35_started`, and `settle_crows`.
3. Optionally include `TERRAIN_ASSETS`, `GRASS_INTERACTION`, and `site_status()` in `browser.rs:systems_view()`, and document P8 animation/G07 fallback clip names in `WildlifeSpec`.
4. Resolve the 3 pre-existing Cargo manifest lint warnings in a separate repo-hygiene pass.
