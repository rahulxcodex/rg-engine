# Atlas Phase 3 — Group 2 Audit (Fleet Dispatch & Impact Trail) — Round 2

- **Branch**: `atlas3/systems`
- **Role**: Independent Round 2 Auditor (read-only on source/test/config files)
- **Spec**: `Second-Bell-Equipment-Atlas.md` lines 656–716 ("Fleet dispatch", "The impact trail")
- **Verdict**: **PASS** (Average **9.3 / 10**, min **9 / 10**, **0** hard fails)

## Verification Commands

| Command | Result |
|---|---|
| `cargo test --locked -p second-bell --test atlas_systems -- fleet fragments room_discover` | PASS (`3 passed; 0 failed; 6 filtered out`, 0.00s) |
| `cargo check --locked -p second-bell --target wasm32-unknown-unknown` | PASS (exit 0, 0.07s; only pre-existing workspace manifest lint warnings) |
| `node --check games/zombie-survival/story-mode/room.js` | PASS (exit 0, no output) |

## Round 1 Hard Fail Check

**Previous hard fail**: Out-of-order `frag_collect` in `browser.rs` mutated `valley.fragments` directly, desyncing it from `progress.sites` and `progress.ledger` (causing `Room::restore` to reject valid checkpoints).

**Round 2 status**: **ELIMINATED**.
- `games/zombie-survival/story-mode/src/browser.rs:319-338` validates `1..=9`, checks `self.0.valley.fragments.is_empty_recess(idx)`, and routes collection atomically through `self.0.discover(u32::from(idx))`.
- `games/zombie-survival/story-mode/src/build.rs:232-248` enforces `!p.frozen`, `(1..=9).contains(&id)`, `id != 1 && !p.sites.contains(&1)`, and `p.sites.insert(id)` **before** calling `self.valley.fragments.collect(id as u8)` and `p.ledger.grant(id, FACET, u32::from(id != 1))`.
- `games/zombie-survival/story-mode/src/save.rs:60` enforces `valley.fragments == rebuilt.fragments` on schema 2 restore.
- `games/zombie-survival/story-mode/src/systems/mod.rs:71-77` replays `FragmentHuntState::collect` inside `ValleyWorldState::validate()` to reject tampered fragment rewards.
- `games/zombie-survival/story-mode/tests/atlas_systems.rs:399-410` (`room_discover_keeps_ledger_and_fragments_synced`) verifies that out-of-order `room.discover(2)` before R01 returns `false` without mutating `valley.fragments`, and that `discover(1)` + `discover(2)` round-trips cleanly through `checkpoint`/`restore` with `facets_earned == 1`.
- Repo-wide grep confirms `self.valley.fragments.collect(...)` is only called from `Room::discover` in `build.rs` (plus replay validation in `systems/mod.rs`).

## Item-by-Item Scorecard

| # | Item | Score | Evidence & Notes |
|---|------|-------|------------------|
| 1 | Fleet asset assignments, home plates & opposite landing (`fleet.rs`) | 9/10 | 17 `FLEET_ASSIGNMENTS` covering I1 hatchback, H1 utility van, E1 pickup, J3 delivery van, F1 taxi, C2 ambulance, H3 flatbed, H1 salvage truck, B2 jeep, K1 stripped wreck (`drivable: false`), K2 rail coach/cart, K4 signals, L1 skiff, L2 pontoon mooring, L3 grounded tug, C4 suspended basket (`3.6 × 2.4 m`). 10 `FLEET_PLATES` (`KV-I1-01`..`KV-K1-WRK`). `D_OPPOSITE_LANDING` has hut, return bell, 8 numbered lamps. Minor: I4/E2 duplicates and 4x L2 mooring are noted in strings rather than separate rows. |
| 2 | West Road hatchback & focus points (`fleet.rs`) | 9/10 | `WEST_ROAD_HATCHBACK_LOCAL_XZ = (-59.5, 21.0)`. `take_visor_photo()` is one-shot; `open_glovebox()` sets `glovebox_open` + `duty_card_read`; `pry_rear_hatch()` returns `20` m noise and breaks `cargo_secured()`; `break_side_glass()` uses `BTreeSet` (one-shot per pane); `roll_downhill()` persists stop state. Minor: `door_open`/`hood_open`/`hazards_on`/`wipers_on` are state fields without dedicated toggle helpers. |
| 3 | Unscripted rescue & battery exclusivity (`fleet.rs`, `browser.rs`) | 9/10 | `BatteryLocation::{InCar, InShutteredPa, InInventory}` enforces exclusive power between car and PA/shutters. `move_battery_to_pa()` clears `headlights_on`/`hazards_on`/`wipers_on`. `press_horn()` yields `HornOutcome::FlatClick` without battery. `try_start()` distinguishes `MissingKey`, `DeadBattery`, `MissingBelt`, `EmptyTank`, `EngineOverheated`. |
| 4 | Drivable stats, physics & fleet rules (`fleet.rs`) | 9/10 | `DRIVABLE_STATS` matches spec table verbatim: Hatchback (I1, 12u, 1/km, 12 km, 50 km/h, 4 slots), UtilityVan (H1, 16u, 2/km, 8 km, 42 km/h, 10 slots, portable bench), ServicePickup (E1, 15u, 1.5/km, 10 km, 45 km/h, 6 slots). `RoadSurface` stopping factors (1.0/1.3/1.8/2.2), `drive_km()`, `engine_smoking()`, `apply_collision()` (`destroyed_by_explosion = false`), `safe_exit()`, `recover_to_turnout()`, `fast_travel_allowed(!pinned)`. Minor: `flat_tire_side` pull physics not yet simulated. |
| 5 | Interaction language (`fleet.rs`) | 9/10 | `INTERACTION_RANGE_M = 1.8`. `VEHICLE_INTERACTION_VERBS` covers `Door`, `Cab`, `Hood`, `Rear hatch` with tap action, hold alternative, and noise preview meters. |
| 6 | Fleet browser wiring (`browser.rs`, `room.js`, `index.html`) | 9/10 | Exposes 12 fleet controls (`car_key`, `car_visor`, `car_glovebox`, `car_headlights`, `car_battery`, `car_start`, `car_pry`, `car_glass`, `car_drive`, `car_collision`, `car_roll`, `car_recover`) plus `horn` step command and `#sys-fleet` readout. `node --check room.js` passes. |
| 7 | Shard master & cue specs (`fragments.rs`) | 10/10 | `SHARD_LENGTH_MM = 35.0`, `WRIST_SPLINTER_MM = 4.0`, `DIRECTION_CUE_RANGE_M = 8.0`, `PROP_HINT_DELAY_S = 30`, `INSPECT_REACH_M = 1.8`, `MAX_FACETS = 8`. `SHARD_MASTER` covers bowl face, silver seam, journal-only numeral groove, empty socket decal, paper rubbing. `cue_for()` supports direction cue, optional vibration, prop hint delay, inspect reach, reduced-motion steady wedge, and `"Empty recess"` revisit caption. `damaged_holder_exposes_recess()` holds for `1..=9`. |
| 8 | Impact trail sites R01–R09 (`fragments.rs`) | 10/10 | All 9 sites match spec table (mission lead, anchor, site, clue, action, return route, reward: R01 Knock + 100 charge / 0 facets; R02–R09 1 facet each). |
| 9 | Order-independent collection & max 8 facets (`fragments.rs`) | 9/10 | `FragmentHuntState::collect()` is order-independent (`BTreeSet<u8>`), caps facets at 8, grants R01 charge once, returns `EmptyRecess` on repeat. Tested in reverse order (`9..=1`). Note: `Room::discover` intentionally gates R02–R09 behind R01 to preserve the room progression contract. |
| 10 | Atomic `frag_collect` -> `Room::discover` sync (`browser.rs`, `build.rs`, `save.rs`, `atlas_systems.rs`) | 10/10 | Round 1 hard fail completely eliminated and covered by unit test, checkpoint validation, and `ValleyWorldState::validate()`. |

## Summary

- **Items scored**: 10
- **Minimum score**: 9 / 10 (requirement: >= 8)
- **Average score**: **9.3 / 10** (requirement: >= 9.0)
- **Hard fails**: 0
- **Verdict**: **PASS**
