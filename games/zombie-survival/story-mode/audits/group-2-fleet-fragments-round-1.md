# Atlas Phase 3 Audit — Group 2: Fleet Dispatch & Impact Trail (Round 1)

- **Repo / Branch:** `/home/antigravity/rahulxcodex/rg-engine` (`atlas3/systems`)
- **Spec:** `Second-Bell-Equipment-Atlas.md` lines 656–716 ("Fleet dispatch" & "The impact trail")
- **Auditor:** Independent fresh-context audit (read-only on all source/test/config files)
- **Overall Average:** **8.81 / 10** (70.5 / 8)
- **Minimum Item Score:** **6.5 / 10** (Item 7)
- **Hard Fails:** **1** (out-of-order fragment collection desync / lost ledger facets in browser path)
- **Verdict:** **FAIL**

---

## Verification Commands Run

### 1. Unit / integration tests
```bash
cargo test --locked -p second-bell --test atlas_systems -- fleet fragments
```
- **Exit code:** `0` (warnings only: unused `authors` in workspace `Cargo.toml`, missing `[lints]` inheritance in `second-bell` and `rg-abilities`)
- **Output:**
  ```
  running 2 tests
  test fragments_cues_order_independence_and_max_facets ... ok
  test fleet_physics_interactions_and_registry ... ok

  test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.00s
  ```

### 2. WASM32 compilation check
```bash
cargo check --locked -p second-bell --target wasm32-unknown-unknown
```
- **Exit code:** `0` (same manifest warnings only)
- **Output:**
  ```
  Checking second-bell v0.1.0 (/home/antigravity/rahulxcodex/rg-engine/games/zombie-survival/story-mode)
  Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.72s
  ```

---

## Summary Table

| # | Audit Item | Score | Status | Key Evidence |
|---|---|---|---|---|
| 1 | Fleet assignments, plates, maritime/rail craft & D opposite landing | 8.5 | PASS | `fleet.rs:71-202, 205-207` |
| 2 | West Road hatchback interactions & battery exclusivity | 9.0 | PASS | `fleet.rs:205, 270-291, 420-474, 548-563` |
| 3 | Fleet rules, driving physics & safety invariants | 9.5 | PASS | `fleet.rs:29-60, 249-266, 389-417, 477-545, 566-583` |
| 4 | Interaction language (1.8 m, tap/hold, noise preview) | 8.5 | PASS | `fleet.rs:209-245` |
| 5 | Fragment master specs & R01–R09 table parity | 10.0 | PASS | `fragments.rs:10-40, 58-167` |
| 6 | Fragment cues, order-independence, max 8 facets & empty recess | 9.5 | PASS | `fragments.rs:195-263`; `systems/mod.rs:71-77` |
| 7 | Browser reachability & `Room` integration | 6.5 | **FAIL** | `browser.rs:245-322, 449-504`; `build.rs:232-248` |
| 8 | Tests & wasm32 verification | 9.0 | PASS | `atlas_systems.rs:190-294`; both commands exit `0` |

---

## Detailed Findings

### Item 1 — Fleet assignments, plates, maritime/rail craft & D opposite landing: **8.5 / 10**
- **Matches spec:**
  - `FLEET_ASSIGNMENTS` (`fleet.rs:71-174`) assigns all 10 land vehicles + rail coach (K2), rail service cart (I–J–K spur, anchored K2), crossing signals (K4), rowable skiff (L1), pontoon mooring (L2), grounded tug (L3), and C4 suspended basket (C4, `C4_BASKET_SIZE_M = (3.6, 2.4)` at `fleet.rs:207`).
  - `FLEET_PLATES` (`fleet.rs:177-188`) gives each of the 10 land vehicles a readable home-tied plate (`KV-I1-01` .. `KV-B2-09`, `KV-K1-WRK`).
  - K1 stripped wreck is `drivable: false` (`fleet.rs:127-131`, verified by `FleetRegistry::is_drivable_asset` at `fleet.rs:615-620`).
  - `D_OPPOSITE_LANDING` (`fleet.rs:198-202`) has `has_hut: true`, `has_return_bell: true`, `numbered_lamps: 8`.
- **Minor gaps:**
  - Spec mentions a broken bridge vista beyond K4 and a second stranded coach (`Atlas:660`); neither is represented in `FLEET_ASSIGNMENTS`.
  - Parked utility van duplicate at I4, survey pickup duplicate at E2, and 4x pontoon mooring repetition at L2 are recorded only in `notes` strings rather than distinct placement entries.

### Item 2 — West Road hatchback interactions & battery exclusivity: **9.0 / 10**
- **Matches spec:**
  - `WEST_ROAD_HATCHBACK_LOCAL_XZ = (-59.5, 21.0)` (`fleet.rs:205`).
  - Visor photo (`take_visor_photo()`, `fleet.rs:448-455`) is one-shot; glove box (`open_glovebox()`, `fleet.rs:458-461`) marks `duty_card_read = true`.
  - Battery exclusivity (`BatteryLocation::InCar` / `InShutteredPa` / `InInventory`, `fleet.rs:270-274`): `move_battery_to_pa()` (`fleet.rs:420-430`) disables headlights, hazards, and wipers; `press_horn()` (`fleet.rs:439-445`) returns `HornOutcome::FlatClick` when battery is not in car.
  - `pry_rear_hatch()` (`fleet.rs:548-552`) carries `20` m noise and breaks the lock so `cargo_secured()` (`fleet.rs:536-538`) returns `false`.
  - `break_side_glass(pane_id)` (`fleet.rs:555-558`) uses `BTreeSet::insert` so no repeated smash reward.
  - `roll_downhill()` (`fleet.rs:561-563`) persists `rolled_downhill_to_stop = true`.
- **Minor gaps:**
  - `hazards_on` and `wipers_on` exist as fields (`fleet.rs:325-327`) and clear on battery removal, but have no toggle methods yet; radio call playback is not modeled.

### Item 3 — Fleet rules, driving physics & safety invariants: **9.5 / 10**
- **Matches spec:**
  - `DRIVABLE_STATS` (`fleet.rs:29-60`) matches the spec table exactly:
    - Hatchback (I1): 12 units @ 1.0/km, 12 km range, 50 km/h, 4 slots, no bench.
    - Utility Van (H1): 16 units @ 2.0/km, 8 km range, 42 km/h, 10 slots, `portable_bench: true`.
    - Service Pickup (E1): 15 units @ 1.5/km, 10 km range, 45 km/h, 6 slots, no bench.
  - `RoadSurface::stopping_distance_factor()` (`fleet.rs:258-265`): Dry `1.0`, Wet `1.3`, Mud `1.8`, Flooded `2.2`.
  - `try_start()` (`fleet.rs:477-494`) distinguishes `MissingKey`, `DeadBattery`, `MissingBelt`, `EmptyTank`, and `EngineOverheated`.
  - `set_reverse()` (`fleet.rs:517-519`) requires battery for `reverse_lamps_on`.
  - `engine_smoking()` (`fleet.rs:522-524`) warns at `>= 75.0` heat before failure at `>= 100.0`.
  - `apply_collision()` (`fleet.rs:577-582`) trades speed for damage and heat and forces `destroyed_by_explosion = false`.
  - `safe_exit()` (`fleet.rs:566-574`) falls back to `"other_front_seat"` then `"roof_hatch"`.
  - `recover_to_turnout()` (`fleet.rs:541-545`) clears `wedged` and returns `last_turnout`.
  - `fast_travel_allowed(pinned)` (`fleet.rs:415-417`) returns `!pinned`.
  - Cargo capacity enforced in `store_cargo()` (`fleet.rs:527-533`).
- **Minor note:** `VehicleState::default()` initializes `fuel_units: 6.0` (half tank), while `VehicleState::from_kind(DrivableKind::Hatchback)` sets `12.0` (full tank). Intentional/reasonable, worth keeping consistent if both represent the West Road hatchback.

### Item 4 — Interaction language: **8.5 / 10**
- `INTERACTION_RANGE_M = 1.8` (`fleet.rs:209`).
- `VEHICLE_INTERACTION_VERBS` (`fleet.rs:220-245`) defines 4 verbs (`Door`, `Cab`, `Hood`, `Rear hatch`) with `tap_action`, `hold_alternative`, and `noise_preview_m`.

### Item 5 — Fragment master specs & R01–R09 table parity: **10.0 / 10**
- `SHARD_MASTER` (`fragments.rs:31-40`) matches spec: 35.0 mm wedge, 4.0 mm wrist splinter, smooth bowl face, raw silver seam, journal-only numeral groove, empty socket decal, paper rubbing.
- `FRAGMENT_SITES` (`fragments.rs:58-167`) matches every row of the spec table (`Atlas:705-715`) for ID, `first_lead_mission`, `anchor`, `site`, `clue`, `action`, `return_route`, `grants_knock`, and `grants_facets`.
  - R01 (M01, I1, Intake tray): `grants_knock: true`, `grants_facets: 0`, grants `charge_set: Some(100)`.
  - R02–R09: each `grants_knock: false`, `grants_facets: 1`.

### Item 6 — Fragment cues, order-independence, max 8 facets & empty recess: **9.5 / 10**
- `FragmentHuntState::collect()` (`fragments.rs:206-228`) is genuinely order-independent across `1..=9`.
- `MAX_FACETS = 8` (`fragments.rs:16`) enforced by `site.grants_facets.min(MAX_FACETS - self.facets_earned)` (`fragments.rs:221`).
- Revisit returns `CollectOutcome::EmptyRecess` (`fragments.rs:210-212`).
- `cue_for()` (`fragments.rs:236-257`) enforces `DIRECTION_CUE_RANGE_M = 8.0`, `PROP_HINT_DELAY_S = 30`, `INSPECT_REACH_M = 1.8`, `steady_wedge_reduced_motion`, suppresses direction/vibration/hint cues when empty, and sets caption to `"Empty recess"`.
- `damaged_holder_exposes_recess()` (`fragments.rs:260-262`) returns `true` for all `1..=9`.
- `ValleyWorldState::validate()` (`systems/mod.rs:71-77`) recomputes `FragmentHuntState` from `collected` so tampered saves cannot inflate facets or duplicate rewards.

### Item 7 — Browser reachability & `Room` integration: **6.5 / 10 (FAIL)**
- **UI wiring verified:**
  - `index.html:52-59` exposes `<details id="p3-fleet">` and `<details id="p3-fragments">`.
  - `room.js:91-97, 120-122` wires 9 fleet buttons (`car_key`, `car_battery`, `car_start`, `car_pry`, `car_glass`, `car_drive`, `car_collision`, `car_roll`, `car_recover`) and 9 fragment buttons (`R01`–`R09` -> `frag_collect`).
  - `browser.rs:245-322, 449-504` handles those actions and serializes state cleanly.
- **BUG / HARD FAIL — Out-of-order fragment collection desyncs `Room::progress` from `Room::valley.fragments`:**
  - In `src/browser.rs:303-310`:
    ```rust
    let outcome = self.0.valley.fragments.collect(idx);
    match outcome {
        systems::fragments::CollectOutcome::Collected { ... } => {
            let _ = self.0.discover(u32::from(idx));
            ...
        }
    ```
  - In `src/build.rs:232-242`:
    ```rust
    pub fn discover(&mut self, id: Id) -> bool {
        let p = &mut self.progress;
        if p.frozen
            || !(1..=9).contains(&id)
            || id != 1 && !p.sites.contains(&1)
            || !p.sites.insert(id)
        {
            return false;
        }
        self.valley.fragments.collect(id as u8);
        p.ledger.grant(id, FACET, u32::from(id != 1));
    ```
  - **Reproduction:** In the browser UI, click `R02` before `R01`:
    1. `self.0.valley.fragments.collect(2)` succeeds, marks R02 `EMPTY`, and increments `valley.fragments.facets_earned` to `1`.
    2. `self.0.discover(2)` returns `false` because `!p.sites.contains(&1)`, and the return value is discarded (`let _ = ...`).
    3. `self.0.progress.sites` and `self.0.progress.ledger` **do not** record R02 or grant its facet.
    4. Even after the player later collects `R01`, clicking `R02` again returns `CollectOutcome::EmptyRecess`, so `self.0.discover(2)` is never called again. The facet is permanently lost from the main progression ledger (`Room::progress.ledger`) while `valley.fragments` shows R02 collected.
- **Minor browser gap:** Only `west_road_car` is interactive in the browser UI; visor photo, glovebox/duty card, headlights, reverse lamps, cargo storage, and switching between the 3 `fleet.vehicles` are not yet wired.

### Item 8 — Tests & wasm32 verification: **9.0 / 10**
- `atlas_systems.rs:190-294` thoroughly exercises fleet stats/physics/interactions and fragment cues/order-independence/max-facets/revisit.
- No skipped or ignored tests (`0 ignored`).
- WASM32 build passes cleanly.
- Missing coverage: no test verifies `Room::discover()` / `browser.rs` `frag_collect` out-of-order synchronization.

---

## Hard-Fail Checklist

| Hard-fail condition | Result |
|---|---|
| CI failing (`cargo test` / `wasm32` check) | No (both exit `0`) |
| Missing required item | No |
| Skipped / weakened test | No (`0 ignored`) |
| Crash or soft lock / state desync | **YES** — `browser.rs:303-310` + `build.rs:236` permanently drops R02–R09 ledger facets if collected before R01 |
| Facets > 8 | No (`MAX_FACETS = 8` enforced and save-validated) |
| Repeated rewards | No (idempotent `BTreeSet` for fragments & broken windows; one-shot visor photo) |
| Instant car explosions | No (`destroyed_by_explosion = false`) |

---

## Exact Fixes Needed for PASS

1. **Fix out-of-order fragment sync between `browser.rs` and `build.rs` (required):**
   - Either:
     - Remove the `id != 1 && !p.sites.contains(&1)` guard in `src/build.rs:236` (if order-independent discovery is intended across the full `Room`, matching the Atlas spec: *"Keep location IDs independent of collection order"*), **and** in `src/browser.rs:303-310` call `self.0.discover(u32::from(idx))` as the single source of truth (or reconcile `progress.sites`/`ledger` with `valley.fragments`), **OR**
     - If `Room::discover()` intentionally requires R01 first for Phase 5 progression, enforce that same rule before mutating `self.0.valley.fragments` in `browser.rs:303` and return a clear message rather than marking the recess `EMPTY` and discarding `discover()`'s `false`.
2. **Add a regression test** covering collecting R02 before R01 (verifying both `valley.fragments` and `progress.sites` / `progress.ledger` remain consistent and facets never exceed `8` or get silently dropped).
3. *(Recommended, non-blocking for PASS)* Add optional controls/coverage for the remaining West Road hatchback interactions (visor photo, glovebox, headlights, hazards/wipers) and note/add entries for the broken bridge vista beyond K4 and second stranded coach in `FLEET_ASSIGNMENTS`.
