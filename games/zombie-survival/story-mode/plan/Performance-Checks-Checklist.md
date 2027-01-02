# Second Bell — Performance Checks Checklist

Tracked against [`Second-Bell-Field-Inventory.md`](Second-Bell-Field-Inventory.md) (`## Performance checks`) and [`Second-Bell-Completion.md`](Second-Bell-Completion.md) (`### P1 · Character, prop and animation production`).

Evidence report: [`Performance-Checks-Report.md`](Performance-Checks-Report.md).

Legend: `[ ]` Pending · `[x]` Implemented & verified

---

## 0. Setup & Real Asset Audit

- [x] Create feature branch `feat/performance-checks` from `main` (`765e104`)
- [x] Install `git-lfs` (`3.4.1`), `blender` (`4.0.2`), `ffmpeg` (`6.1.1`), `python3-pil` (`13.0.0`), `python3-numpy`, and `zstd`
- [x] Pull all 10 `blender/exports/p5_inf*.glb` infected rigs (12–34 MB real GLBs), `blender/masters/p5_infected_10_master.blend` (201 MB), and `p6_art20_*.glb`
- [x] Confirm all 21 `blender/exports/phase04/P4_*.glb` rigs are present on disk (11–20 MB real GLBs)
- [x] Run `qa/audit_performance_checks.py` to separately audit **source rig**, **exported clips** (durations, channel counts, non-zero keyframe deltas), **materials/meshes**, **grounding**, and **height** for all 30 models into `data/performance_checks_audit.json` (`20/20` cast + `10/10` infected PASS)
- [x] Import all 30 GLBs in headless **Blender 4.0.2** (`BLENDER_30_PASS: {"cast": "20/20", "infected": "10/10"}`, 53 bones each, 3 P4 clips / 11 P5 clips)

---

## 1. Live Binding Modules & Engine Integration

- [x] Implement `performance-cast.js` with full specs, model-space `bone.attach()` props/sockets, gesture choreography, lighting profiles (`daylight`, `low_light`, `close_conversation`), LOD fallback (Min Roe translucent→opaque lens), model-space flexion helpers (Ana seated), and `inspect()` telemetry for all **20 named bodies** (`CAST_*` 9 + `WITNESS_*` 11)
- [x] Implement `performance-infected.js` with full specs, model-space `bone.attach()` props/bones (incl. INF05 3-bone hem, INF09 severable brass chime strap, INF07 breathing collar wake sequence, INF04 model-space one-knee drop, INF10 crouch/elbows/reflective patch), tell/miss/recovery choreography, and `inspect()` telemetry for all **10 infected archetypes** (`INF01`–`INF10`)
- [x] Upgrade `district-cast.js` to bind `CAST_Lev_Orra` + all 19 other named bodies via `performance-cast.js`, blend `_Idle` / `_Walk` / `_Talk_Gesture`, pass conversation/traversal/low-light states, and cleanly dispose resources on unload
- [x] Upgrade `body-p05.js` to auto-bind and animate all 10 infected archetypes via `performance-infected.js` (plus `updateMatrixWorld(true)` before foot-plant anchor read)
- [x] Wire `castEnv` (low-light, low-detail LOD, traversal/conversation mode, PA/admission/rescue flags) from `valley-render.js` into `districtCast`

---

## 2. Per-Model Performance Checks Matrix (30 / 30)

### Named Cast (`CAST_*` 9 + `WITNESS_*` 11)

| Model | Brief Highlight | Source Rig | Exported Clips | Live Binding | Conv / Trav / Low Light | Render Check |
|---|---|---|---|---|---|---|
| `CAST_Lev_Orra` | 179 · sliver, badge clip, split cuff, two taps, swallow | [x] | [x] | [x] | [x] | [x] |
| `CAST_Ana_Orra` | 173 · orange ear cups, half-token from collar, sit after admission | [x] | [x] | [x] | [x] | [x] |
| `CAST_Inez_Tal` | 161 · paper clip, cuff pinch/cup push/cold box, first names | [x] | [x] | [x] | [x] | [x] |
| `CAST_Oren_Saye` | 183 · plum tie, smooth tie, two-hand seal press/release | [x] | [x] | [x] | [x] | [x] |
| `CAST_Bo_Ender` | 168 · cut glove thumb, brass buttons, brake check, punch/count | [x] | [x] | [x] | [x] | [x] |
| `CAST_Min_Roe` | 166 · translucent blue lenses + opaque fallback, 2 pencils, unplug | [x] | [x] | [x] | [x] | [x] |
| `CAST_Deni_Vale` | 175 · copper-stitched cap, tip head, slack wire, rub crown | [x] | [x] | [x] | [x] | [x] |
| `CAST_Nara_Pham` | 171 · flour crescents, orange apron, spoon tap, bowl flip | [x] | [x] | [x] | [x] | [x] |
| `CAST_Rafi_Pell` | 181 · fogged lens, slate notebook, slope draw, knee lock | [x] | [x] | [x] | [x] | [x] |
| `WITNESS_Ota_Fen` | 177 · cork cap, rope thumb loop, double check, oar brace | [x] | [x] | [x] | [x] | [x] |
| `WITNESS_Bela_Ilyan` | 174 · soot collar, fold winding rag, copper saint upright | [x] | [x] | [x] | [x] | [x] |
| `WITNESS_Kim_Quill` | 163 · lemon vest, notched graph pad, sketch, whistle/crouch | [x] | [x] | [x] | [x] | [x] |
| `WITNESS_Sal_Mendel` | 180 · amber headphones, upright reel, hover red key | [x] | [x] | [x] | [x] | [x] |
| `WITNESS_Pavel_Din` | 169 · date ink left hand, retract stamp, slot statement | [x] | [x] | [x] | [x] | [x] |
| `WITNESS_Mira_Kale` | 176 · wrist-looped flags, wheezing laugh, still palms stop | [x] | [x] | [x] | [x] | [x] |
| `WITNESS_Yara_Severn` | 178 · black choir collar, brace packet, wax edge to light | [x] | [x] | [x] | [x] | [x] |
| `WITNESS_Vik_Leto` | 172 · rolled coveralls, dented blue tin, count envelopes, cup | [x] | [x] | [x] | [x] | [x] |
| `WITNESS_Eda_Noll` | 158 · hotel key braid, look shoes first, upside-down number | [x] | [x] | [x] | [x] | [x] |
| `WITNESS_Yun_Bale` | 167 · split yellow knee tape, two sticks, sight, mark load | [x] | [x] | [x] | [x] | [x] |
| `WITNESS_Tavi_Moss` | 164 · broad mittens, flag scarf, pin curtain, tuck bed, draft | [x] | [x] | [x] | [x] | [x] |

### Infected Archetypes (`INF01`–`INF10`)

| Model | Kind | Source Rig | Exported Clips (11) | Live Tell Binding | Low Light & Collapse | Render Check |
|---|---|---|---|---|---|---|
| `INF01` | Walker | [x] | [x] | [x] | [x] | [x] |
| `INF02` | Runner | [x] | [x] | [x] | [x] | [x] |
| `INF03` | Breaker | [x] | [x] | [x] | [x] | [x] |
| `INF04` | Brute | [x] | [x] | [x] | [x] | [x] |
| `INF05` | Wader | [x] | [x] | [x] | [x] | [x] |
| `INF06` | Listener | [x] | [x] | [x] | [x] | [x] |
| `INF07` | Sleeper | [x] | [x] | [x] | [x] | [x] |
| `INF08` | Clinger | [x] | [x] | [x] | [x] | [x] |
| `INF09` | BellCarrier | [x] | [x] | [x] | [x] | [x] |
| `INF10` | Shadow | [x] | [x] | [x] | [x] | [x] |

---

## 3. Verification, Visual Capture & Git Delivery

- [x] Run `qa/performance-checks.test.mjs` against all 30 real parsed `P4_*.glb` and `p5_inf*.glb` scenes (`4/4` pass, 0 failures)
- [x] Capture and visually inspect headless Chromium WebGL contact sheets (`cast_modes_sheet.png` + `infected_tells_sheet.png`) — caught and fixed prop offset/scale via model-space `bone.attach()`, SkeletonUtils cloning, Ana seated leg flexion, and Brute one-knee drop flexion
- [x] Run `npm test` (`138/138` pass + Phase 03/04 + ledger validation OK)
- [x] Write `plan/Performance-Checks-Report.md` and check off all 30 items in `plan/Second-Bell-Field-Inventory.md`
- [x] Commit cleanly on `feat/performance-checks`, push to GitHub, and merge into `main`
