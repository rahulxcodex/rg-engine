# Second Bell Side Story Production Audit (`S01`–`S24`)

Tracks implementation and verification evidence for every item under `## Side story production checks` in [`Second-Bell-Field-Inventory.md`](Second-Bell-Field-Inventory.md) (`120/120` checkboxes checked). Checklist: [`Side-Stories-Checklist.md`](Side-Stories-Checklist.md).

## Deliverables

- **Blender 4.0.2 Hero Prop Pipeline:**
  - `games/zombie-survival/blender/scripts/side_stories_textures.py` — 23 bespoke PIL textures (pharmacy label, visor portrait, checked sleeve, date wheel, blue-ink census, brass governor plate, signal flags, red wax seal, winding tags, pay packet, charcoal cloakroom ticket, chipped limestone tile, pawprint slab, vernier stripes, twin bird-mark waveforms, guest book map, eight-mark ballast scale, dirty/clean spillway windows, scratched speech cylinder).
  - `games/zombie-survival/blender/scripts/side_stories_props.py` — builds all 24 editable multi-part hero props (`s01.blend`..`s24.blend`) with named animatable child meshes and exports self-contained glTF 2.0 `.glb` files (embedded textures, Y-up, applied transforms) to `games/zombie-survival/blender/exports/side_stories/` and `games/zombie-survival/story-mode/data/props/`.
  - `games/zombie-survival/blender/scripts/stitch_sheets.py` — produces 6 labeled Cycles CPU contact sheets (`batch1_s01_s04.png`..`batch6_s21_s24.png`).
  - **Visual Inspection Fixes Applied:**
    - `S01`: Seated pharmacy label flush, recessed fridge gasket + vents, spaced ice trays.
    - `S02`: Fixed checked-sleeve UV mapping, built picket garden gate with rails & brass latch.
    - `S03`: Grounded floating cart bar with twin iron stanchions, replaced sideways cylinder UV with flat planar date-wheel dial inside tin rim.
    - `S04`: Rebuilt solid slab frame as open 4-leg slatted bakery rack; added leather spine & brass clasp.
    - `S07`: Added horizontal eel-net cross ropes connecting both brass rings and twin scale posts.
    - `S08`: Fitted red wax seal face cleanly inside circular wax rim.
    - `S09`, `S11`, `S12`, `S18`, `S21`, `S22`, `S24`: Grounded crane hook block, green shade stem, curtain rod posts, key board pegs, annex roof struts, pulley post, and spindle uprights.
    - `S24`: Fixed horn/shutter coaxial alignment after visual inspection revealed brass cone clipping the iron shutter disc.
- **GLB Validation (`qa/validate_side_stories_glbs.py`):** **24/24 passed**, 0 errors, 0 negative scales, 0 missing materials, exact SHA-256 parity between `blender/exports/side_stories/` and `story-mode/data/props/`.
- **Deterministic 60 Hz Field Tasks (`side-stories-field.js`):** Wired into both Phase 1–3 (`jobControls`) and Phase 4–7 (`isJob`) in `valley.js` so no side story task can be bypassed with a single press. Includes start, multi-step physical sequence, interruption/recovery, offer defer/resume, and branch-exclusive prop animation directives (`resolveSideStoryPropState`).
- **Live Three.js GLB Staging (`side-stories-staging.js`):** Wired into `valley-render.js` frame loop to stream `data/props/s01.glb`..`s24.glb` on proximity (with lightweight fallback geometry) and animate frost retreat, spinning key, shivering shutters, translucent census sheet, pointer arm, net weights, wax seal/ribbon, bell cup 5 half-stroke, curtain hooks, snow caps, hanging guest book, test rope sway, window wipes, speech cylinder spin, and interrupt lamp dim while showing only the chosen A/B visual close.
- **Rust State & Rewards:** `src/systems/opening.rs` now records non-duplicating physical prop & branch tokens (`S01:A`..`S08:B`) alongside `Favor` and `SideOutcome`. `stage-desktop.sh` now copies `data/props/*.glb` into Electron bundles.

## Verification Results

- `python3 games/zombie-survival/story-mode/qa/validate_side_stories_glbs.py`: **24/24 passed** (`0` failed).
- `npm ci --no-audit --no-fund && npm test` (includes `qa/side-stories.test.mjs`): **128/128 passed**, Phase 03/04 verification passed, ledger validation OK.
- `cargo clippy --locked -p second-bell --all-targets -- -D warnings`: **0 warnings** (`EXIT 0`).
- `cargo test --locked -p second-bell --test side_stories_production`: **4/4 passed** (all 24 jobs × A, B, defer/resume, late A, late B, single Favor award, zero duplicate cert capacity, exact 10 tickets per duplicate, all 8 valid cert-pair combinations, M38 freeze, downstream phase checks).
- Full `cargo test --locked -p second-bell --no-fail-fast`: All side-story, mission-handoff, phase 1–10, opening, travel, physics, vehicles, and world suites passed. Note: `districts_ab` and `districts_cde` remain pre-existing Git LFS pointer failures in this VM (unrelated to side stories; full repo LFS objects were not fetched to avoid multi-GB download).
- Git LFS rules added to `.gitattributes` for `games/zombie-survival/blender/masters/side_stories/*.blend`, `exports/side_stories/*.glb`, `renders/side_stories/*.png`, and `story-mode/data/props/*.glb`.
- **Not run in this session:** Full WASM `build.sh` rebuild, Electron desktop packaging run, and live Chromium WebGL valley screenshot capture (GLB visual verification was performed via Cycles CPU renders in Blender 4.0.2).
