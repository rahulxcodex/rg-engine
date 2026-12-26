# Atlas Phase 2 Audit Report — Round 1

- **Repository / Branch:** `rahulxcodex/rg-engine` · `atlas2/valley` (base commit `5a25213`, plus 4 modified files & 1 untracked test file in working tree)
- **Scope:** Phase 2 — "Assemble the valley, roads and lived-in districts" (`games/zombie-survival/story-mode/plan/Second-Bell-Equipment-Atlas.md`, `plan/master/Districts.csv`, `plan/master/Locations.csv`, `plan/master/Homes.csv`)
- **Mode:** Independent read-only audit (no source/test/config files modified)
- **Average Score:** **9.19 / 10** (`(9.5 + 9.5 + 9.5 + 9.5 + 9.5 + 9.5 + 8.5 + 8.0) / 8 = 73.5 / 8`)
- **Verdict:** **PASS** (every item ≥ 8.0, average ≥ 9.0, zero hard fails)

---

## Verification Commands

| # | Command | Exit | Result |
|---|---------|------|--------|
| 1 | `cargo fmt --all -- --check` | `0` | Clean formatting |
| 2 | `cargo clippy --locked -p second-bell --all-targets -- -D warnings` | `0` | Zero clippy warnings (3 pre-existing cargo manifest warnings only) |
| 3 | `cargo test --locked -p second-bell --test atlas_valley -- --nocapture` | `0` | `6 passed; 0 failed; 0 ignored` |
| 4 | `cargo test --locked -p second-bell --no-fail-fast` | `0` | `49 passed; 0 failed; 0 ignored` (lib: 0, `atlas_valley`: 6, `engine_integration`: 6, `phase1_atlas`: 7, `phase2_phase3`: 14, `room`: 13, `valley_integration`: 3, doc-tests: 0) |
| 5 | `cargo check --locked -p second-bell --target wasm32-unknown-unknown` | `0` | Clean wasm32 check |

---

## Item-by-Item Scorecard

| # | Area | Score | Summary |
|---|------|-------|---------|
| 1 | Valley geometry & Sector 07 alignment | **9.5 / 10** | Exact 8×6 km, 48/6/42 km², clinic doors Z=36/46, bidirectional Sector 07 transform |
| 2 | Districts A–L (12), landmarks (48), outposts (12) | **9.5 / 10** | 0 mismatches vs `Districts.csv` (12/12) and `Locations.csv` (48/48); 12/12 outposts valid |
| 3 | Cross-district routes (18), powerless return, shortcuts & reverse circuits | **9.5 / 10** | 18/18 edges bidirectional & wired in `rg_world::ai::Navigation`; 12/12 reverse circuits + 1–3 shortcuts |
| 4 | Travel methods (6 modes, zero-fuel, guards, M06/M12/M32/M37) | **9.5 / 10** | All 6 modes, fuel invariant, pursuit/escort/pinned guards, stop/mission gates |
| 5 | Sector streaming (32×24, 250 m, 3×3 + 2 preview, pins, `SavedCrowd`) | **9.5 / 10** | 768 sectors, velocity preview, 3 pin reasons enforced, crowd persistence |
| 6 | 72 enterable homes (`Homes.csv`) & Deni's Cottage I4 prototype | **9.5 / 10** | 0 mismatches vs `Homes.csv` (72/72); 1/3/2 per district; clearance checks; I4 9 rooms / 5 choices / tableau |
| 7 | Measured first-9-sectors telemetry (`ValleyMetrics`) | **8.5 / 10** | Real CPU/memory metrics printed & asserted; 3D nav-mesh area & GPU frame time not yet measured |
| 8 | Walkable gray-box browser view (`browser.rs`, `room.js`, `index.html`) | **8.0 / 10** | wasm32 compiles cleanly; live click-through blocked (no `wasm-bindgen` CLI); `#valley-grid` missing `white-space: pre` |

---

## Detailed Findings & Evidence

### 1. Valley geometry & Sector 07 alignment — **9.5 / 10**
- **Source:** [src/valley/mod.rs](file:///home/antigravity/rahulxcodex/rg-engine/games/zombie-survival/story-mode/src/valley/mod.rs#L13-L99)
  - `VALLEY_WIDTH_KM = 8.0`, `VALLEY_HEIGHT_KM = 6.0`, `VALLEY_TOTAL_AREA_KM2 = 48.0`, `VALLEY_RESERVED_AREA_KM2 = 6.0`, `VALLEY_TARGET_TRAVERSABLE_KM2 = 42.0`, `ALTERNATIVE_VALLEY_AREA_KM2 = 900.0`.
  - `SECTOR_07_SIDE_M = 160.0`, `SECTOR_07_AREA_KM2 = 0.0256`, `SECTOR_07_EQUIVALENT_COUNT = 1875`.
  - `SECTOR_07_CENTER_KM = (1.0, 1.0)`, `WEST_ROAD_SPAWN_KM = (0.944, 0.964)`, `SECTOR_07_PAD_KM = (1.0, 1.0)`, `WEST_ROAD_CLINIC_KM = (0.959, 0.959)`, `CLINIC_DOOR_LOCAL_Z_M = [36.0, 46.0]`.
  - `KmCoord::from_sector_07_local` adds `local_x_m / 1000.0` to `east` and subtracts `local_z_m / 1000.0` from `north`, matching the spec.
- **Tests:** `phase2_phase3::p2_01_valley_geometry_and_sector_07_alignment`, `atlas_valley::atlas_all_72_homes_offsets_exits_and_outpost_clearance` (L186–L200).
- **Gap (-0.5):** Traversable area (42 km²) is the planning target constant; actual reachable area on a 3D navigation mesh is not yet measured.

### 2. Districts A–L (12), landmarks (48 vs `Locations.csv`), outposts (12) — **9.5 / 10**
- **Source:** [src/valley/atlas.rs](file:///home/antigravity/rahulxcodex/rg-engine/games/zombie-survival/story-mode/src/valley/atlas.rs#L56-L981)
  - `DISTRICTS: [DistrictSpec; 12]` (L56–L213)
  - `LANDMARKS: [LandmarkSpec; 48]` (L220–L857)
  - `OUTPOSTS: [OutpostSpec; 12]` (L860–L981)
- **Independent CSV cross-check:**
  - `Districts.csv` vs `DISTRICTS` (ID, Name, Refuge): **12 checked, 0 mismatches**.
  - `Locations.csv` vs `LANDMARKS` (ID, East km, North km, Entry and alternate, Signature interaction, Find): **48 checked, 0 mismatches**.
- **Tests:** `atlas_valley::atlas_csv_crosscheck_districts_landmarks_and_homes`, `phase2_phase3::p2_02_and_p2_03_districts_landmarks_and_outposts`.
- **Gap (-0.5):** `atlas_valley.rs`'s CSV helper (`parse_simple_csv_ids`, L36–L46) only checks column 0 (IDs), not coordinates or descriptive columns.

### 3. Cross-district routes (18 edges), bidirectional powerless return, 1–3 shortcuts, 12 reverse district circuits — **9.5 / 10**
- **Source:**
  - [src/valley/routes.rs](file:///home/antigravity/rahulxcodex/rg-engine/games/zombie-survival/story-mode/src/valley/routes.rs#L28-L165) (`CROSS_DISTRICT_EDGES` 16 + `GROUP_6_EXTRA_EDGES` 2 = 18 via `all_cross_district_edges()`, L332–L334).
  - `all_edges_have_powerless_return()` (L342–L350) checks `bidirectional` and valid anchors/districts.
  - [src/valley_bridge.rs](file:///home/antigravity/rahulxcodex/rg-engine/games/zombie-survival/story-mode/src/valley_bridge.rs#L47-L131) wires all 48 anchors, walking loops (open), `1–3` shortcuts (closed until unlocked), and 18 cross-district edges (closed until mission unlock) into `rg_world::ai::Navigation`.
- **Tests:** `atlas_valley::atlas_all_12_district_circuits_reverse_and_shortcuts` (checks reverse `1→4→3→2→1` and bidirectional 2-hop `1–3` shortcut for all 12 districts), `atlas_valley::atlas_all_18_cross_district_edges_bidirectional_powerless_return` (checks all 18 edges both ways).
- **Note (-0.5):** Minor structural split (`CROSS_DISTRICT_EDGES: [RouteEdge; 16]` + `GROUP_6_EXTRA_EDGES: [RouteEdge; 2]`) rather than a single `[RouteEdge; 18]`.

### 4. Travel methods (6 modes, zero-fuel invariant, guards, rail cart M06/M12, scheduled M32) — **9.5 / 10**
- **Source:** [src/valley/routes.rs](file:///home/antigravity/rahulxcodex/rg-engine/games/zombie-survival/story-mode/src/valley/routes.rs#L169-L329)
  - 6 modes: `Foot`, `RailCart`, `ScheduledTransfer`, `Skiff`, `CableStaging`, `RoadVehicle`.
  - `works_without_fuel()` (L198–L200): `true` for all except `RoadVehicle`.
  - `request_transfer()` (L253–L324): blocks `active_pursuit`, `loaded_escort`, `player_pinned`, and invalid/non-finite distances.
  - `RailCart`: M06 unlocks `K2–J1–I2`, M12 extends to `L2` and `H1`.
  - `ScheduledTransfer`: M32 + both origin and destination must be visited refuges.
  - `Skiff`: `L1–L4` moorings; `CableStaging`: M37; `test_car_evacuation_ready` requires all 3 safety flags.
  - Scheduled/rail transfers return `dialogue_lines: 2`, `skippable_after_boarding: true`.
- **Tests:** `phase2_phase3::p2_04_cross_district_routes_and_travel_guards`, `atlas_valley::atlas_first_nine_sectors_performance_and_area_measurement` (L281–L289).
- **Note (-0.5):** `atlas_valley.rs` only asserts `works_without_fuel()` on 4 of the 6 modes (omits `ScheduledTransfer` and `CableStaging`), though the implementation is exact for all 6.

### 5. Sector streaming (32×24, 250 m, 3×3 live + 2 preview, pin guards, `SavedCrowd`) — **9.5 / 10**
- **Source:** [src/valley/streaming.rs](file:///home/antigravity/rahulxcodex/rg-engine/games/zombie-survival/story-mode/src/valley/streaming.rs#L9-L245)
  - `SECTOR_SIZE_M = 250.0`, `SECTOR_COLS = 32`, `SECTOR_ROWS = 24`, `TOTAL_SECTORS = 768`.
  - `compute_window()` (L97–L138): 3×3 live neighborhood + up to 2 preview sectors along normalized velocity vector.
  - `SectorPinReason` (`OccupiedVehicle`, `ActivePursuit`, `QuestMechanism`) enforced in `pin`/`update`/`try_unload`.
  - `SavedCrowd` (L61–L66): `count: u16`, `kind: String`, `destination: KmCoordKey`, `last_crossing_tick: u64`.
- **Tests:** `atlas_valley::atlas_denis_cottage_i4_and_crowd_streaming_persistence` (L224–L246), `phase2_phase3::p2_05_streaming_sectors_and_crowd_persistence`.
- **Note (-0.5):** `estimated_memory_bytes()` computes a structural estimate rather than allocator-tracked RSS.

### 6. 72 enterable homes (`Homes.csv` 72/72, 1/3/2 per district, clearance) & Deni's Cottage I4 prototype — **9.5 / 10**
- **Source:**
  - [src/valley/homes.rs](file:///home/antigravity/rahulxcodex/rg-engine/games/zombie-survival/story-mode/src/valley/homes.rs#L42-L981): `HOMES: [HomeSpec; 72]`, `clearance` constants (`SNAP_M = 0.25`, `CLEAR_OPENING_M = 1.1`, `CIRCULATION_M = 1.25`, `EXIT_TURN_M = 1.5`, `PLAYER_RADIUS_M = 0.43`, `EXITS_PER_OCCUPIED_FLOOR = 2`).
  - [src/valley/cottage.rs](file:///home/antigravity/rahulxcodex/rg-engine/games/zombie-survival/story-mode/src/valley/cottage.rs#L10-L175): `10.0 × 12.0 m`, 9 `CottageRoom` variants, 5 `CottageChoice` variants, `CottageState`, `final_tableau()`.
- **Independent CSV cross-check:** `Homes.csv` vs `HOMES` (id, near, household, evidence, interaction, archetype, condition, offset_dir, offset_m): **72 checked, 0 mismatches**.
- **Tests:** `atlas_valley::atlas_all_72_homes_offsets_exits_and_outpost_clearance` (verifies 1 Authored / 3 Adapted / 2 Damaged per district, ≥ 80 m parent anchor clearance, ≥ 10 m outpost clearance), `atlas_valley::atlas_denis_cottage_i4_and_crowd_streaming_persistence`, `phase2_phase3::p2_06_and_p2_08_all_72_homes_and_exit_checks`, `phase2_phase3::p2_07_denis_cottage_i4_prototype_and_tableau`.
- **Gap (-0.5):** Same as Item 2 — `atlas_valley.rs` only cross-checks column 0 IDs against `Homes.csv`.

### 7. Measured first-9-sectors performance & area telemetry (`ValleyMetrics`) — **8.5 / 10**
- **Actual measured output from `cargo test --locked -p second-bell --test atlas_valley -- --nocapture`:**
  ```
  VALLEY_METRICS live=9 preview=2 total_sectors=768 live_area_km2=0.5625 total_km2=48 target_traversable_km2=42 avg_update_ns=5248 mem_bytes=382
  ```
- **Source:** [src/valley/streaming.rs](file:///home/antigravity/rahulxcodex/rg-engine/games/zombie-survival/story-mode/src/valley/streaming.rs#L200-L245) (`StreamingWindow::measure_first_nine_sectors(1000)`).
- **Honest limitations (-1.5):**
  - `avg_update_ns=5248` (~5.25 µs) and `mem_bytes=382` measure the Rust `StreamingWindow` bookkeeping structure only — **not** rendered 3D GPU frame time or full sector asset memory.
  - `live_area_km2=0.5625` is `9 × 0.0625 km²` (geometric tile footprint), **not** actual reachable area on a 3D navigation mesh.

### 8. Walkable gray-box browser view (`browser.rs`, `room.js`, `index.html`) — **8.0 / 10**
- **Source (uncommitted diff on `atlas2/valley`):**
  - [src/browser.rs](file:///home/antigravity/rahulxcodex/rg-engine/games/zombie-survival/story-mode/src/browser.rs#L155-L205): `Clinic::valley_view(east_km, north_km, vx, vy)` returns valid JSON with district metadata, sector coords, live/preview sector lists, landmarks, homes, `cottage_rooms`, `live_area_km2`, `total_area_km2`.
  - [index.html](file:///home/antigravity/rahulxcodex/rg-engine/games/zombie-survival/story-mode/index.html#L36-L41): adds `#valley-panel`, `#valley-controls`, `#valley-grid`, `#valley-details`.
  - [room.js](file:///home/antigravity/rahulxcodex/rg-engine/games/zombie-survival/story-mode/room.js#L133-L163): adds N/S/E/W ±250 m buttons and renders a 5×5 sector grid (`[L]`, `[#]`, `[+]`, ` . `), landmarks, and homes.
- **Verified:** `cargo check --locked -p second-bell --target wasm32-unknown-unknown` exits `0`.
- **Issues / Honest limitations (-2.0):**
  1. `wasm-bindgen` CLI and `wasm-pack` are not installed in this environment (only `rustc`, `cargo`, and `wasm32-unknown-unknown` target), so the live browser click-through could **not** be run.
  2. `#valley-grid` in `index.html` line 39 is a `<div>` without `white-space: pre`, so `el('valley-grid').textContent = lines.join('\n')` in `room.js` line 151 collapses newlines and renders the 5×5 grid on a single line in HTML browsers.

---

## Non-Blocking Follow-Ups

1. Add `white-space:pre` to `#valley-grid` in `games/zombie-survival/story-mode/index.html` line 39 so the 5×5 ASCII map preserves line breaks.
2. Commit the 4 modified files (`index.html`, `room.js`, `src/browser.rs`, `src/valley/streaming.rs`) and untracked `tests/atlas_valley.rs` on `atlas2/valley`.
3. Install `wasm-bindgen` CLI and perform a live browser click-through of `#valley-panel`.
4. Expand `tests/atlas_valley.rs` CSV cross-check to compare all columns (coords, names, conditions, offsets) rather than column 0 IDs only.
5. Once valley 3D geometry & nav-mesh exist, replace/augment `ValleyMetrics` with true nav-mesh reachable area (vs 42 km² target) and rendered GPU frame-time telemetry.
