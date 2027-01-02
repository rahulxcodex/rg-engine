# Second Bell — Boss Production Checks Checklist

Tracked against [`Second-Bell-Field-Inventory.md`](Second-Bell-Field-Inventory.md) (`## Boss production checks`) and [`07-Infected-and-bosses.md`](master/07-Infected-and-bosses.md).

Evidence report: [`Boss-Production-Checks-Report.md`](Boss-Production-Checks-Report.md).

Legend: `[ ]` Pending · `[x]` Implemented & verified

---

## 0. Toolchain & Real Boss Asset Audit

- [x] Install `git-lfs` (`3.4.1`), `blender` (`4.0.2`), `ffmpeg` (`6.1.1`), `python3-pil`, `python3-numpy`, and `zstd`
- [x] Create feature branch `feat/boss-production-checks` from `main` (`014d7ac`)
- [x] Pull all 10 `blender/exports/p5_boss_*.glb` rigs (22–34 MB real GLBs) and `blender/masters/p5_bosses_10_master.blend` (267 MB) via Git LFS
- [x] Run `qa/audit_boss_production_checks.py` (GLB structural, bone, clip delta, material, texture, grounding audit + Blender 4.0.2 import check for 10/10 bosses) -> `data/boss_production_audit.json`
- [x] Check `.blend` master header version (`BLENDER17-01v050`, zstd-compressed Blender 5.0 header) and record transparently in report

---

## 1. Audio & Live Binding Modules

- [x] Synthesize & verify B03 cane tap recordings against **wood** (`cane_tap_wood.ogg`, centroid `523.8 Hz`) and **tile** (`cane_tap_tile.ogg`, centroid `2007.1 Hz`) in `assets/audio/second-bell/staging/` (48 kHz mono Vorbis, identical cane exciter transient, distinct resonant surfaces)
- [x] Implement `performance-bosses.js` with full specs, `worldToLocal()` model-space `bone.attach()` rigs/props, articulated animations, phase/weakpoint/recovery/containment state swaps, `inspect()` telemetry, and `dispose()` for all 10 bosses (`B01`–`B10`)
- [x] Wire `performance-bosses.js` into `rail-port-stage.js` (binding live `enc` phase/tell/recovery/resolution state, B03 wood/tile surface cues, and clean disposal)
- [x] Update `boss-encounters.js` with `audioTellAlt: 'cane_tap_tile'` for B03

---

## 2. Per-Boss Production Checks Matrix (10 / 10)

| Boss | Name | Beat / Anchor | Required Source Work & Live Performance | Source GLB & Blender 4.0.2 | Live Binding | Phases / Recovery / No-Damage | WebGL Visual Check |
|---|---|---|---|---|---|---|---|
| `B01` | The Conductor | M08 · K4 | Navy half cape, torn cap visor, punch jaw, hinged lantern arc, 2 independent shoulder plates, checking-air post-containment | [x] | [x] | [x] | [x] |
| `B10` | The Wax Keeper | S08 · L3 | Wax-dripped smock, raised vermilion sleeve, broad rectangular stamp, pocket watch, desk-contact & missed-stamp clips, red rectangles on blank paper | [x] | [x] | [x] | [x] |
| `B02` | Net Mother | M12 · L2 | Waterlogged ochre skirt, asymmetric cork collar, gray float cords, 3 separately weighted float chains, bubble sweep, missed grip, slack-net drift | [x] | [x] | [x] | [x] |
| `B03` | The Usher | M16 · F4 | Plum tails, ticket-white gloves, dragging velvet braid, rigged cane tip, 2 rope buckles, cane tap recorded on wood & tile | [x] | [x] | [x] | [x] |
| `B09` | White Dog | S15 · E3 | Rescuer on all fours, lime dust on square frame, empty leash, 2 shiny clasps, separate harness pickup, bare human palm before rush | [x] | [x] | [x] | [x] |
| `B04` | The Rigger | M20 · A3 | Oversized chalk hood, 1 hanging boot, orange hoist hook, separate line attachment above spine, 4 s suspended recovery, loose-chain pass | [x] | [x] | [x] | [x] |
| `B05` | The Bathers | M24 · C3 | 3 swimmer instances w/ distinct cap stripes & torn lane numbers, separate rise curves & lane ropes, heads below water until ripple | [x] | [x] | [x] | [x] |
| `B06` | The Apron | M28 · H3 | Charred leather skirt of independently swinging plates, 2 bright rivet groups, 1 dragging shoe, cooled dark surface swap per curtain | [x] | [x] | [x] | [x] |
| `B07` | The Coupled | M32 · K1 | 2 bodies w/ unequal coats & opposite limp cycles, 1 deforming safety line pinned to 2 waist shackles, 3rd midpoint rigged to hook at capture | [x] | [x] | [x] | [x] |
| `B08` | The Choir | M39 · D4–D1 | Gantry & crowd instances, split cone, needle, shutters, loose tape, plug, synced tension & white bars, live horn mouth visible from high path | [x] | [x] | [x] | [x] |

---

## 3. Verification, Visual Inspection & Git Delivery

- [x] Run `qa/boss-production-checks.test.mjs` against all 10 real GLBs (`4/4` pass: audit, B03 wood/tile OGGs, live bindings + state swaps + disposal, phases/recovery/no-damage routes)
- [x] Run `qa/boss_production_render.py` in headless Chromium WebGL, capture contact sheets (`boss_sheet_1.png` + `boss_sheet_2.png`, 20 frames / 0 page errors)
- [x] Visually inspect every rendered contact sheet via `view_file`, fix grounding, `worldToLocal()` prop attachment, B01 hand swap, B05 centering, B07 exact coats, B08 dial needle pivot, B09 quadruped height, B04 open-front hood, B10 tailored apron, and B03 cane tip, and re-render to confirm fixes
- [x] Run `npm test` (`142/142` pass + Phase 03/04 + ledger validation OK)
- [x] Tick all 10 items in `plan/Second-Bell-Field-Inventory.md` and write `plan/Boss-Production-Checks-Report.md`
- [x] Commit cleanly on `feat/boss-production-checks`, push to GitHub, and merge into `main`
