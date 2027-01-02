# Second Bell — Side Story Production Checklist (S01–S24)

Tracked against [`Second-Bell-Field-Inventory.md`](Second-Bell-Field-Inventory.md) (`## Side story production checks`) and [`Second-Bell-Completion.md`](Second-Bell-Completion.md).

Legend: `[ ]` Pending · `[x]` Implemented & verified (never checked until code/asset/test/visual check passed).

---

## 0. Toolchain & Workspace Setup
- [x] Install `git-lfs` (`3.4.1`) and initialize hooks (`git lfs install`)
- [x] Install `blender` (`4.0.2`) and confirm headless `CYCLES` CPU + glTF export
- [x] Create feature branch `feat/side-stories-production` from `main`

---

## 1. Blender Hero Props, GLB Export & Visual Quality Inspection

Script: `games/zombie-survival/blender/scripts/side_stories_props.py`  
Masters: `games/zombie-survival/blender/masters/side_stories/*.blend`  
Exports: `games/zombie-survival/blender/exports/side_stories/s01.glb`..`s24.glb` (+ staged copies in `games/zombie-survival/story-mode/data/props/`)  
Visual renders: `games/zombie-survival/blender/renders/side_stories/`

### Batch 1 — Act 1 (`S01`–`S04`)
- [x] `S01` G03 resin medicine jar w/ blue pharmacy lid + 2 shallow frost ice trays + laundry fridge
- [x] `S02` Visor portrait photo + checked sleeve under skylight frame + spinning key on nail + garden gate
- [x] `S03` Three linked shivering shutter handles + good tin w/ shallow date wheel + cart handles
- [x] `S04` Wet translucent census sheet on slatted bakery rack + blue ink runoff tray + dry folio
- [x] Visual inspection of `batch1_s01_s04.png` contact sheet (geometry, grounding, materials, readability — fixed floating cart bar, circular date wheel, checked sleeve UV, picket gate, slatted rack)

### Batch 2 — Act 2 (`S05`–`S08`)
- [x] `S05` Twin stop lines (five fingers apart) + trolley pointer arm + stamped governor plate & coach latch
- [x] `S06` Luggage case w/ white shoe + two folded signal flags (high/low pair) + silhouette post
- [x] `S07` Slack eel net between two brass rings + submerged weights on fish scale post + coiled lifeline
- [x] `S08` Red wax witness seal w/ mast shadow + brass collar chain + dock ribbon & stamp pad
- [x] Visual inspection of `batch2_s05_s08.png` contact sheet (added S07 horizontal net cords & fitted S08 wax seal face inside round rim)

### Batch 3 — Act 3 (`S09`–`S12`)
- [x] `S09` Three winding coils w/ cutout-varied tags + 8 cm carved limewood saint + spool/crane hook
- [x] `S10` Shallow tin w/ twelve folded packet edges + movable lid + work lamp & folded thermal coat
- [x] `S11` Staggered strip of six bell cups (dead cup 5 half-stroke tilted) + green shade + cracked latch
- [x] `S12` Broken vent w/ paired envelopes + curtain on three overhead hooks + two facing chairs
- [x] Visual inspection of `batch3_s09_s12.png` contact sheet

### Batch 4 — Act 4 (`S13`–`S16`)
- [x] `S13` Cloakroom ticket w/ charcoal profile + hearing aid in collar fold + loop control panel
- [x] `S14` Shallow dish w/ dissolving false border + chipped stone tile + sealed declaration folio
- [x] `S15` Staggered pawprint plaques (clawed vs square) + flat rescue harness + kennel latch post
- [x] `S16` Misaligned range poles (yellow/black caps + sliding vernier) + ballast witness block
- [x] Visual inspection of `batch4_s13_s16.png` contact sheet

### Batch 5 — Act 5 (`S17`–`S20`)
- [x] `S17` Twelve left work boots around lamp hooks + stitch-color right boots + folded stretcher cloth
- [x] `S18` Bunk frames w/ pinned salvage flags + red-thread clinic key & white-ribbon communal key
- [x] `S19` Three stepped snow caps over copper return conductor + ski tow wheel + storm pennant post
- [x] `S20` Minute tape strip under glass + two waveform cards w/ bird marks + hunter's map pocket
- [x] Visual inspection of `batch5_s17_s20.png` contact sheet

### Batch 6 — Finale (`S21`–`S24`)
- [x] `S21` Hanging guest book by ribbon w/ hinged lining + tilted annex roof + luminous sheets
- [x] `S22` Eight-mark ballast dock scale w/ scuffed cases + separate roller axle rack & test rope
- [x] `S23` Three spillway window panes framing red stripe + far-gate silhouette & reflective tape
- [x] `S24` Scratched speech cylinder + crank missing wooden grip + horn w/ shutter & interrupt lamp
- [x] Visual inspection of `batch6_s21_s24.png` contact sheet (fixed S24 horn/shutter coaxial alignment — zero clipping)

- [x] GLB validation pass on all 24 exported `.glb` files (24/24 passed, 0 issues, exact SHA-256 parity with `data/props/`)

---

## 2. Side Story Field Tasks & Live 3D Staging (`S01`–`S24`)
- [x] Implement deterministic 60 Hz multi-step field-task engine (`side-stories-field.js`) covering all 24 side stories (start, physical steps, recovery, A/B, defer/resume)
- [x] Wire `side-stories-field.js` into `valley.js` so side jobs require their authored physical tasks (no single-press bypass)
- [x] Implement live Three.js prop loader & animated staging (`side-stories-staging.js`) for all 24 side stories (`s01.glb`–`s24.glb` with procedural fallback, frost/shutter/sheet/bell/curtain/snow/wipe/cylinder animations, and A/B-only close visuals)
- [x] Wire `side-stories-staging.js` into `valley-render.js`

---

## 3. Rust State, Downstream Effects & Rewards (`S01`–`S24`)
- [x] Enrich `src/systems/opening.rs` side-job grants/choices (`S01`–`S08`) preserving legacy saves
- [x] Audit & verify downstream mission consequences across `M12`, `M15`, `M16`, `M20`, `M27`, `M28`, `M29`, `M30`, `M31`, `M32`, `M33`, `M34`, `M35`, `M36`, `M37`, `M39` for A, B, LateTurnIn(A/B), and Skipped/Unstarted
- [x] Add comprehensive Rust integration test suite `tests/side_stories_production.rs` verifying all 24 jobs (A, B, defer/resume, skipped, late A, late B, single Favor award, zero duplicate cert capacity, exact 10 tickets per duplicate, all 8 valid cert combos, M38 freeze)

---

## 4. Per-Job Completion Matrix (`S01`–`S24` × 5 Inventory Checks)

| Job | Field scene | Prop & staging (Blender + 3D) | Choice A + downstream | Choice B + downstream | Absent fallback |
|---|---|---|---|---|---|
| S01 (Inez → M33) | [x] | [x] | [x] | [x] | [x] |
| S02 (Deni → M33) | [x] | [x] | [x] | [x] | [x] |
| S03 (Nara → M31) | [x] | [x] | [x] | [x] | [x] |
| S04 (Pavel → M15) | [x] | [x] | [x] | [x] | [x] |
| S05 (Bo → M32, BRAKE) | [x] | [x] | [x] | [x] | [x] |
| S06 (Mira → M32) | [x] | [x] | [x] | [x] | [x] |
| S07 (Ota → M12) | [x] | [x] | [x] | [x] | [x] |
| S08 (Yara → M36, WITNESS, B10) | [x] | [x] | [x] | [x] | [x] |
| S09 (Bela → M28, LINE) | [x] | [x] | [x] | [x] | [x] |
| S10 (Vik → M27) | [x] | [x] | [x] | [x] | [x] |
| S11 (Min → M29) | [x] | [x] | [x] | [x] | [x] |
| S12 (Eda → M30) | [x] | [x] | [x] | [x] | [x] |
| S13 (Sal → M16) | [x] | [x] | [x] | [x] | [x] |
| S14 (Pavel → M30, WITNESS) | [x] | [x] | [x] | [x] | [x] |
| S15 (Kim → M20, B09) | [x] | [x] | [x] | [x] | [x] |
| S16 (Yun → M34, BRAKE) | [x] | [x] | [x] | [x] | [x] |
| S17 (Ana → M36) | [x] | [x] | [x] | [x] | [x] |
| S18 (Tavi → M34) | [x] | [x] | [x] | [x] | [x] |
| S19 (Deni → M35, LINE) | [x] | [x] | [x] | [x] | [x] |
| S20 (Sal → M35) | [x] | [x] | [x] | [x] | [x] |
| S21 (Eda → M36) | [x] | [x] | [x] | [x] | [x] |
| S22 (Rafi → M37) | [x] | [x] | [x] | [x] | [x] |
| S23 (Mira → M39) | [x] | [x] | [x] | [x] | [x] |
| S24 (Inez → M39) | [x] | [x] | [x] | [x] | [x] |

---

## 5. Verification, Audit & GitHub Merge
- [x] Run `qa/side-stories.test.mjs` and full `npm test` (128/128 pass)
- [x] Run `cargo fmt -p second-bell`, `cargo clippy --locked -p second-bell --all-targets -- -D warnings` (0 warnings), `cargo test --locked -p second-bell`
- [x] Update `plan/Second-Bell-Field-Inventory.md` checkboxes (S01–S24, 120/120) and write `plan/Side-Stories-Audit.md`
- [x] Commit all changes on `feat/side-stories-production`, merge into `main`, push to GitHub `origin/main`
