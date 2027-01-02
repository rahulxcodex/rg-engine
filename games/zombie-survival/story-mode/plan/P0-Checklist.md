# Second Bell — P0 Completion Checklist & KPI Ledger

Tracked against [Second-Bell-Completion.md](Second-Bell-Completion.md), [Second-Bell-Field-Inventory.md](Second-Bell-Field-Inventory.md), and [Second-Bell-Campaign.md](Second-Bell-Campaign.md).
Evidence report: [P0-Verification-Report.md](P0-Verification-Report.md).

Legend: `[ ]` Pending · `[~]` Automated/partial (manual review noted) · `[x]` Verified with automated evidence

---

## 0. Toolchain & Baseline

- [x] Install `git-lfs` (3.4.1), `blender` (4.0.2), `ffmpeg` (6.1.1)
- [x] Install `wasm32-unknown-unknown` target and `wasm-bindgen-cli` 0.2.130 (matching `Cargo.lock`)
- [x] Pull Git LFS binary assets (`blender/exports/**/*.glb`, `games/zombie-survival/story-mode/assets/**`)
- [x] Run `prepare_campaign.py` and build WASM + JS bundle into `pkg/`
- [x] Confirm baseline `cargo test --locked -p second-bell` passes (**220/220**, 0 failed)
- [x] Confirm baseline `npm test` passes (**123/123**, Phase 03/04 verify, ledger validation OK)
- [x] Confirm baseline `qa/campaign-integration.mjs` passes (10/10 boss rigs/clips, 46 layout waves, 8 directors)

---

## 1. P0 · Architecture & Anti-Shortcut Enforcement (Rust + JS)

- [x] Add deterministic 60 Hz active field-task state machine ([p0-field-engine.js](../p0-field-engine.js)) wired live into `valley.js` frame loop for **Phases 4–10** (43 sustained tasks, no 1-press bypass)
- [x] Add deterministic 60 Hz boss encounter controller ([boss-encounters.js](../boss-encounters.js)) for **B01–B10** with telegraph timers, audio/visual tells, fail hints (attempt 2 diagram, attempt 3 slower tells), phase checkpoints, and non-damage + evasion + defeat resolutions
- [x] Extend [rail-port-stage.js](../rail-port-stage.js) to stream and drive **all 10 boss rigs (B01–B10)** in-world with synced clip playback, graceful clip fallbacks (`B05`, `B07`, `B08`), and B08 gantry waypoint positioning
- [x] Harden Rust [src/phase10/mod.rs](../src/phase10/mod.rs) and [src/browser.rs](../src/browser.rs) (`dock_cable_load` 1→2→3, `choir_gantry_waypoints`, `boss_encounter_checkpoint`, `boss_fail_hint` for all 10 bosses `B01`–`B10`, `BigInt` tick binding verified in WASM)
- [x] Fix **M39 (`choir_boss`) traversal**: add D4 → D2 → D1 gantry sequence waypoints shared between Rust and JS, preserving prior gates on missed timing
- [x] Wire live boss encounters, sustained tasks, `phase10_dock_cable_load`, `boss_encounter_checkpoint`, and `boss_fail_hint` cleanly in [valley.js](../valley.js) (zero direct boss shortcuts remain)

---

## 2. P0 · Make the Authored Actions Playable (160 Beats / 40 Missions)

### Phase 1 (M01–M04) — Regression & Verification
- [x] M01: dispatch transition (4080 ticks), civilian handoffs, same case through shutter, pharmacy fallback, car horn memory, R01 Knock
- [x] M02: grounded cable through 3 windows, listening points, west/garden/east speakers, Deni attic rescue, local loop isolation
- [x] M03: trolley push across awning gap, tin sorting vs Nara haggle, freezer bait vs glass shutter, food/ledger outcomes
- [x] M04: kettle/transformer, attic boards vs laundry drop, resident escort past breaker, both power feeds at I3 + changed windows/exits

### Phase 2 (M05–M08) — Regression & Verification
- [x] M05: synchronized pipe double-tap, vibration-line accessibility, loose gutter + R02, token wiring
- [x] M06: coach wheel stencil, carriage crawl/window (`via` verified), dual brakes, coach movement/missed-jump tug recovery, Bo positioning
- [x] M07: carbon roster impressions, 48-tag match, courier shadowing / dropped route punch vs forged lunch chit, Saye call
- [x] M08: perch & points timing, B01 both solutions (cage containment & 240 dmg harness break), supplies & shuttle after reload

### Phase 3 (M09–M12) — Regression & Verification
- [x] M09: flooded rail survey, skiff wake & boarding, reed net vs market stairs, shelter roof match
- [x] M10: guard persuasion vs skylight path, cabin hatch light, bilge bubbles, R03 drawer, transfer book aligned to glass
- [x] M11: three high-water marks (post1–3), float key lock wall vs eel racks, tide dial vs stairs recovery, lock hand confession
- [x] M12: exposed mud crossing, pontoon sections & chain/walkway, B02 + book retrieval after failed swim, road bridge span, S08 before/after departure

### Phase 4 (M13–M16) — Sustained Field Mechanics
- [x] M13: convoy lamp socket, spoiled forms trail, press stop/restart wired to live listener noise (38 → 0) & persistent negative + R04 drum, clean strip
- [x] M14: overhead trunk cable, Min access / umbrella lift, 3 real exchange calls (`Mill` → `Exchange` → `Ridge`) with dropped-call resume, live Ana call hold
- [x] M15: hotel lobby, absent guests' key/ledger pairing, both tray/crate routes (dumbwaiter vs dining room confiscation receipt), 49th tag placement
- [x] M16: hall chair sightlines, dual manifest read, B03 Usher live encounter (rail stagger, mics, catches / buckles), bent tray, 24-name roll call, published/sealed record

### Phase 5 (M17–M20) — Sustained Field Mechanics
- [x] M17: spoil camp, survey mirror beam alignment (`±0.14 rad`) & R05 glint, sleeping route past breathers + scree handrail retreat, boot chalk
- [x] M18: basket/cradle balance with filled baskets, both landings, 3 sump pump pulses (`channel` → `nest` → `door`), return arrows + Ana call
- [x] M19: hand radio to Kim, airflow/stripe/soup-tin gallery climb, extractor fan crossing window, physical token halves & grille exchange (24 dinner count)
- [x] M20: miner tool roll, moving freight lift rethread, B04 Rigger live encounter, roof ladder lock & ridge muster continuity

### Phase 6 (M21–M24) — Sustained Field Mechanics
- [x] M21: meal tray, R06 short-caster chair vs service cabin, survey lens view, place weight on chair (toolbox/sandbag) & expose recorder, lead-in tape
- [x] M22: escort Sal, trash carousel (3 dated strips), splice order (`date-1`, `date-2`, `date-3`) + 360-tick / 6-second comparison check, VOICE A/B
- [x] M23: firebreak car crossing, both flood gauge elevation readings, infirmary cold boxes via viable route / dumbwaiter, flood overlay map
- [x] M24: submerged hotel upper floor, broken balconies plans, drain pool & B05 Bathers live encounter, upright model town revealing dam cable

### Phase 7 (M25–M28) — Sustained Field Mechanics
- [x] M25: pressure flags count, slack counterweight crossing & R07 housing, both bypass gate routes (local wheel vs 2 quiet remote gates), backup bus test
- [x] M26: portable meter, penstock steps vs swaying basket descent, warehouse row lighting exposing Shadow & chime strap sever, stolen winding
- [x] M27: shared soup meal, 3 punched timecards & tool cage, track workers through both cooling routes (smoke vs cold conveyor), brake assignment (CREW A/B)
- [x] M28: crane lockout & chalk coupling, casting pit chain swings / catch rail recovery, B06 Apron live encounter, coupling delivery & stolen call sign

### Phase 8 (M29–M32) — Sustained Field Mechanics
- [x] M29: supervised call, balcony receiver scuff & R08, intercepted order / carbon order linked to seat-17 tag, TAG A/B
- [x] M30: convene baths council, dry meeting space (clear steam + folding walls), testimony with alarm lamp watch (`resolveSeatConflict`), seal transfer (CHAIR A/B)
- [x] M31: pair guides drill, bedding cart shop lane vs stalled buses, scout crossing twice & pull decoy cart, number 48 beds
- [x] M32: inspect coupling under train, slow trial run wheel scrapes, B07 Coupled live encounter branching locks/noise/runner count on CREW, departure clock & washout

### Phase 9 (M33–M36) — Sustained Field Mechanics
- [x] M33: altered street loaded before speech, empty stretcher return, PA off & lantern marks crossing, carry volunteer casualty, cold-cabinet bandages & hooded lamp
- [x] M34: cut all 3 snags, fill bed alcoves with quarry-lift crates, divert patrol around heat outlet & check fresh-air flaps, steward shelter layout (STEWARD A/B)
- [x] M35: lookout echo test, telephone forest quiet gap, aim 3 horns (`[0,45,90] ±10°`, aligned horns filtered) & preserve R09 return path, master switch override
- [x] M36: scout order (SCOUT A/B), bed sheet line for group 1, route 3 distinct groups of 8, retain all 24 through reload & punch token

### Phase 10 (M37–M40) — Sustained Field Mechanics
- [x] M37: upper cable landing, ballast drums, slipping car, return catch & spare drum repeat, manual fallback descent, certificate board review (LINE/BRAKE/WITNESS)
- [x] M38: elected authority, valve hall white vs repainted service isolation, play answers in order (Bo → Ana → Inez → Lev), muster plan preview, protected return save / Keep searching
- [x] M39: relay master loop & pause breath, bowl-call interruption (M35 diversion), B08 Choir live encounter traversing D4 → D2 → D1, manual disconnect / semaphore fallback
- [x] M40: chalkboard readback, departure review/cancel/stamp (3 branches, 72 unique people), 3 independent cable loads (load 1 blackout, load 2 return hesitation, load 3 Ana/arrival bell), 60-second clinic timeline (5 segments, sliver quiet, no prompts at 57–60s)

---

## 3. P0 · Replace Direct Boss Outcomes with Encounter Play (B01–B10)

- [x] Inspected all 10 P5 boss GLBs in headless Blender 4.0.2; extracted collision proxies & accurate clip inventory to [boss_collision_proxies.json](../data/boss_collision_proxies.json)
- [x] **B01 · The Conductor** (M08, K4) — `96` ticks (1.6 s) verified ±0 ticks, `contained`/`defeated`
- [x] **B02 · Net Mother** (M12, L2) — `78` ticks (1.3 s) verified ±0 ticks, `contained`/`defeated`
- [x] **B03 · The Usher** (M16, F4) — `60` ticks (1.0 s) verified ±0 ticks, `contained`/`evaded`/`defeated`
- [x] **B04 · The Rigger** (M20, A3) — `84` ticks (1.4 s) verified ±0 ticks, `contained`/`evaded`/`defeated`
- [x] **B05 · The Bathers** (M24, C3) — `90` ticks (1.5 s) verified ±0 ticks, `contained`/`evaded`/`defeated` (clip fallback for missing `Stagger`/`WeakPoint_Expose`)
- [x] **B06 · The Apron** (M28, H3) — `102` ticks (1.7 s) verified ±0 ticks, `contained`/`evaded`/`defeated`
- [x] **B07 · The Coupled** (M32, K1) — `72` ticks (1.2 s) verified ±0 ticks, `contained`/`evaded`/`defeated` (clip fallback for missing `Stagger`/`WeakPoint_Expose`)
- [x] **B08 · The Choir** (M39, D4 → D2 → D1) — `120` ticks (2.0 s) verified ±0 ticks, `contained`/`defeated`, prior gates preserved on miss (clip fallback for missing `Stagger`/`WeakPoint_Expose`)
- [x] **B09 · White Dog** (S15, E3) — `54` ticks (0.9 s) verified ±0 ticks, `contained`/`evaded`/`defeated`
- [x] **B10 · The Wax Keeper** (S08, L3) — `84` ticks (1.4 s) verified ±0 ticks, `contained`/`defeated`
- [x] All 10 permit non-damage solution, save kit/cache/objective per phase, show tell diagram on fail 2, offer slower tells on fail 3, zero ammo gates, zero duplicate practice rewards, zero full-district resets
- [x] Accessibility/edge matrix verified across all 10 (`60/60`: muted, no vibration, no powers, interrupted radio, injured escort, power loss)

---

## 4. Strict KPI Targets & Verification Evidence

| KPI | Target | Measured | Status |
|---|---|---|---|
| Authored main beats playable | `160 / 160` completions | `160 / 160` | [x] |
| Mission handoffs verified | `40 / 40` next-step or final handoffs | `40 / 40` | [x] |
| Side jobs verified (A/B + defer) | `24 / 24` jobs | `24 / 24` (via phase1/4-5/6-7 + coverage) | [x] |
| Bosses with live non-damage + phase-checkpoint play | `10 / 10` (B01–B10) | `10 / 10` | [x] |
| Boss tell interval accuracy | Within `±1` tick at 60 Hz | `±0` ticks across all 10 | [x] |
| Sustained tasks (no 1-press bypass) | All Phase 4–10 | `43 / 43` | [x] |
| Accessibility matrix (6 modes × 10 bosses) | `60 / 60` | `60 / 60` | [x] |
| Direct shortcut bypasses in `valley.js` | `0` unstepped boss/task shortcuts | `0` | [x] |
| Duplicate rewards / lost proofs | `0` across reloads & retries | `0` | [x] |
| Blocked approaches across all stops | `0` blocked approaches | `0` | [x] |
| Phase timing telemetry (3 fresh runs) | Active & travel logged vs scripted (flag >20% delta) | Active median 9.12 min / travel median 499.17 min (automated fixture; >20% delta vs 2,400 min scripted flagged honestly without artificial delays) | [x] |
| Native Rust tests (`cargo test --locked -p second-bell`) | 100% pass (0 failed) | `220 / 220` pass | [x] |
| JS test suite (`npm test`) | 100% pass (0 failed) | `123 / 123` pass + Phase 03/04 + ledger OK | [x] |
| Field QA suites (all 6) | 100% pass | `6 / 6` pass | [x] |
| `qa/campaign-integration.mjs` | 10/10 rigs/clips, 46 waves, 8 directors pass | PASS | [x] |
| `qa/campaign-coverage.mjs` | 160 beats, 2400 min, 24 jobs valid | `{ beats: 160, jobs: 24, mapped: 511, review: 327 }` | [x] |
| Live P0 verification report & before/after saves | Saved in `plan/P0-Verification-Report.md` | Saved + `p0-save-before.json` / `p0-save-after.json` | [x] |

---

## 5. Final Audit & Git Delivery

- [x] Re-run all Rust, JS, WASM, field, integration, and P0 tests after final edits
- [x] Re-audit every checklist row against strict KPIs and save `plan/P0-Verification-Report.md`
- [x] Commit all changes cleanly, push to GitHub, and merge into `main`
