# Second Bell — Full Field Inventory Audit

Section-by-section audit of [`Second-Bell-Field-Inventory.md`](Second-Bell-Field-Inventory.md) performed on branch `feat/dialogue-reconciliation-audit` (based on `c7ee592`).

## Executive Summary

| Inventory Section | Items | Checklist State | Verification Status | Notes |
|---|---:|---|---|---|
| Campaign table (`M01A`–`M40D`, `S01`–`S24`) | 160 beats + 24 jobs | Complete | **PASS** | Every beat and side job has `matched == labelled` spoken turns (`0` unmatched spoken labels) |
| `## Mission handoffs` (`M01`–`M40`) | 40 | 40 / 40 `[x]` | **PASS** | Verified by `cargo test` (`mission_handoffs`: 3/3, `phase1_campaign`–`phase10_campaign`, `opening`: 1/1, `travel`: 2/2) |
| `## Side story production checks` (`S01`–`S24`) | 120 | 120 / 120 `[x]` | **PASS** | Logic verified (`side_stories_production`: 4/4, `side-stories.test.mjs`: 4/4) and all **24 / 24** materialized `data/props/s01..s24.glb` pass `validate_side_stories_glbs.py` |
| `## Performance checks` (`CAST_*`, `WITNESS_*`, `INF01`–`INF10`) | 30 | 30 / 30 `[x]` | **PASS** | `data/performance_checks_audit.json` intact and live GLB test (`performance-checks.test.mjs`) passes against materialized LFS GLBs |
| `## Boss production checks` (`B01`–`B10`) | 10 | 10 / 10 `[x]` | **PASS** | `data/boss_production_audit.json` intact, `cane_tap_wood.ogg`/`cane_tap_tile.ogg` verified via `ffmpeg` + `ogginfo` + Chrome, and `boss-production-checks.test.mjs` passes against materialized LFS GLBs |
| `## Dialogue reconciliation` — unmatched labels | 14 | 14 / 14 `[x]` | **PASS** | All 14 silent HUD banners moved from `line`/`altLine` to explicit `hud`/`altHud` (`stopReason: "silent_hud"`). Fixed Rust `opening::script()` fake-speaker parsing |
| `## Dialogue reconciliation` — remaining voices | 133 → 0 held | **838 / 838** mapped | **PASS** | Wired 126 companion follower takes, 2 Saye contact lines, and 5 property/restitution lines; 0 held voices remain |
| `## Dialogue reconciliation` — effects review | 486 → 0 unreviewed | **616 / 616** + 2 B03 | **PASS** | All 616 manifest effects + `cane_tap_wood`/`cane_tap_tile` routed via `effect-events.js`, verified against `manifest.tsv`, and decoded in Chrome `158.0.8127.36` |

## Detailed Findings & Bugs Fixed

1. **Fake-speaker bug in Rust `opening::script()` (`src/systems/opening.rs:419-426`):** Because `slide`, `badge`, `loop`, `meal`, and `laundry` stored `" · "` HUD status lines inside `line`, headless `opening::script()` previously emitted `"Intake 09"`, `"Pocket receiver acquired"`, `"Repair lesson received"`, `"Pantry open"`, and `"M04 complete"` as character speakers. Moving all 14 silent banners to `hud`/`altHud` fixes both Rust and JS.
2. **Broken indoor `tile` footsteps & missing 5th step variant (`valley.js:2063-2064`, `soundscape.js:5`):** `valley.js` passed `'tile-0'..'tile-3'` to `soundUrl()`, which only matched `asphalt|gravel`, causing indoor tile footsteps to 404 to `./pkg/tile-0.wav` and never playing `step_asphalt_5` / `step_gravel_5`. Switching `soundUrl()` to all 9 surfaces and `valley.js` to `stepEffect(surface, take++)` resolves every surface (`45/45` step OGGs).
3. **Unregistered B03 cane tap supplements:** `cane_tap_wood.ogg` (`7,154 B`, `0.65 s`, `-22.95 LUFS`, `-1.54 dBTP`) and `cane_tap_tile.ogg` (`6,192 B`, `0.65 s`, `-22.15 LUFS`, `-1.64 dBTP`) were added in `05ac942` outside `manifest.tsv`. Both are now resolved in `soundUrl()`, routed in `effect-events.js`, measured in `data/p1_audio_reconciliation.json`, verified via `ogginfo`, and decoded in Chrome (`1,456` total OGGs).
4. **Companion voice hardcoding (`people-p06.js`):** `issue()` and `follow()` previously hardcoded `'Inez'`, leaving 126 recorded follower takes unused. Both now accept an optional companion identity (defaulting to `'Inez'` on West Road) across all 19 recorded contacts.
5. **Unwired Saye contact & private-goods dialogue (`field-dialogue.js`):** Implemented `contactDialogue()` (Campaign L142) and `propertyDialogue()` (Campaign L144, keeping `witnessBlocked: false`) covering all 7 remaining takes.
6. **Hardcoded effect summary count:** `qa/campaign-coverage.mjs` now dynamically tallies effect categories (`inf_*`: 150, `gear_*`: 84, `step_*`: 45, `van_*/pickup_*`: 12, `ui_*`: 11, `s11_cup_*`: 6, `amb_*`: 8, `sfx_*`: 6, `r01–r09`: 9, `b01–b10`: 30, named: 255; total `616`).

## Full Toolchain & Verification Summary

- **Installed VM tools:** `git-lfs 3.4.1`, `Blender 4.0.2`, `Krita 5.2.2`, `vorbis-tools 1.4.2`, `ffmpeg 6.1.1`, `python3-pil`, `python3-numpy`, `python3-scipy`, Python packages (`numpy`, `scipy`, `soundfile`, `pyloudnorm`, `pygltflib`, `trimesh`), Rust `wasm32-unknown-unknown`, `wasm-bindgen 0.2.130`.
- **LFS & WASM build:** All **344 / 344** `.glb`/`.gltf` LFS assets pulled; `pkg/second_bell.js`, `pkg/second_bell_bg.wasm` (2.7 MB), `pkg/valley-render.js` (1.2 MB), `pkg/catalog.glb` (44 MB), `pkg/campaign.json`, `pkg/routes.json`, `pkg/opening_cast_sockets.json`, and cast/environment GLBs built cleanly.
- **Test suites (100% pass):**
  - `npm test`: **146 / 146** passed (+ Phase 03/04 verifications + `LEDGER VALIDATION OK`).
  - `cargo test --locked -p second-bell --no-fail-fast`: **236 / 236** passed across all 28 suites (including `districts_ab` and `districts_cde`).
  - 6 WASM Node field suites (`phase1-field`, `rail-port`, `phase4-5-field`, `phase6-7-field`, `phase8-9-field`, `phase10-field`): **6 / 6** passed.
  - `node qa/p1-verify.mjs`: **ALL P1 KPIS PASS**.
  - `python3 qa/validate_side_stories_glbs.py`: **24 / 24** passed.
  - `node qa/campaign-coverage.mjs`: `160` beats, `24` jobs, **838/838** voices mapped, `0` held, `14` silent HUD separated, `0` unreviewed effects.
  - `python3 qa/audit_p1_audio.py` & `node qa/p1-audio-verify.mjs`: `1,461/1,461` accounted (`used: 1454`, `variant: 0`, `intentionally_held: 7` alt music), `42/42` FFmpeg speaker samples OK, M22 delta **`6.000 s`**.
  - `qa/dialogue-browser.py`: Chrome `158.0.8127.36` decoded **1,456 / 1,456** `.ogg` files with `0` HTTP/page errors.
- **Remaining note:** Blender `.blend` master source files carry a Blender 5.0 header (`BLENDER17-01v050`), while Blender 4.0.2 verified and exported the runtime GLBs cleanly. Subjective human listening approval and offline Electron packaging remain separate manual steps.
