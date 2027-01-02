# Second Bell — Full Field Inventory Audit

Section-by-section audit of [`Second-Bell-Field-Inventory.md`](Second-Bell-Field-Inventory.md) performed on branch `feat/dialogue-reconciliation-audit` (based on `c7ee592`).

## Executive Summary

| Inventory Section | Items | Checklist State | Verification Status | Notes |
|---|---:|---|---|---|
| Campaign table (`M01A`–`M40D`, `S01`–`S24`) | 160 beats + 24 jobs | Complete | **PASS** | Every beat and side job has `matched == labelled` spoken turns (`0` unmatched spoken labels) |
| `## Mission handoffs` (`M01`–`M40`) | 40 | 40 / 40 `[x]` | **PASS** | Verified by `cargo test` (`mission_handoffs`: 3/3, `phase1_campaign`–`phase10_campaign`, `opening`: 1/1, `travel`: 2/2) |
| `## Side story production checks` (`S01`–`S24`) | 120 | 120 / 120 `[x]` | **PASS (LFS caveat)** | Logic verified (`side_stories_production`: 4/4, `side-stories.test.mjs`: 4/4). `data/props/s01..s24.glb` are 130–131 B Git LFS pointers in this VM (`git-lfs` unavailable) |
| `## Performance checks` (`CAST_*`, `WITNESS_*`, `INF01`–`INF10`) | 30 | 30 / 30 `[x]` | **PASS (LFS caveat)** | Audit JSON `data/performance_checks_audit.json` intact. Live GLB test in `performance-checks.test.mjs` hits Git LFS pointers in `../blender/exports/` |
| `## Boss production checks` (`B01`–`B10`) | 10 | 10 / 10 `[x]` | **PASS (LFS caveat)** | `data/boss_production_audit.json` intact; `cane_tap_wood.ogg` & `cane_tap_tile.ogg` verified on disk and decoded in Chrome. Live GLB test hits Git LFS pointers |
| `## Dialogue reconciliation` — unmatched labels | 14 | 14 / 14 `[x]` | **PASS** | All 14 silent HUD banners moved from `line`/`altLine` to explicit `hud`/`altHud` (`stopReason: "silent_hud"`). Fixed Rust `opening::script()` fake-speaker parsing |
| `## Dialogue reconciliation` — remaining voices | 133 → 0 held | **838 / 838** mapped | **PASS** | Wired 126 companion follower takes, 2 Saye contact lines, and 5 property/restitution lines; 0 held voices remain |
| `## Dialogue reconciliation` — effects review | 486 → 0 unreviewed | **616 / 616** + 2 B03 | **PASS** | All 616 manifest effects + `cane_tap_wood`/`cane_tap_tile` routed via `effect-events.js`, verified against `manifest.tsv`, and decoded in Chrome `158.0.8127.36` |

## Detailed Findings & Bugs Fixed

1. **Fake-speaker bug in Rust `opening::script()` (`src/systems/opening.rs:419-426`):** Because `slide`, `badge`, `loop`, `meal`, and `laundry` stored `" · "` HUD status lines inside `line`, headless `opening::script()` previously emitted `"Intake 09"`, `"Pocket receiver acquired"`, `"Repair lesson received"`, `"Pantry open"`, and `"M04 complete"` as character speakers. Moving all 14 silent banners to `hud`/`altHud` fixes both Rust and JS.
2. **Broken indoor `tile` footsteps & missing 5th step variant (`valley.js:2063-2064`, `soundscape.js:5`):** `valley.js` passed `'tile-0'..'tile-3'` to `soundUrl()`, which only matched `asphalt|gravel`, causing indoor tile footsteps to 404 to `./pkg/tile-0.wav` and never playing `step_asphalt_5` / `step_gravel_5`. Switching `soundUrl()` to all 9 surfaces and `valley.js` to `stepEffect(surface, take++)` resolves every surface (`45/45` step OGGs).
3. **Unregistered B03 cane tap supplements:** `cane_tap_wood.ogg` (`7,154 B`, `0.65 s`, `-22.95 LUFS`, `-1.54 dBTP`) and `cane_tap_tile.ogg` (`6,192 B`, `0.65 s`, `-22.15 LUFS`, `-1.64 dBTP`) were added in `05ac942` outside `manifest.tsv`. Both are now resolved in `soundUrl()`, routed in `effect-events.js`, measured in `data/p1_audio_reconciliation.json`, and decoded in Chrome (`1,456` total OGGs).
4. **Companion voice hardcoding (`people-p06.js`):** `issue()` and `follow()` previously hardcoded `'Inez'`, leaving 126 recorded follower takes unused. Both now accept an optional companion identity (defaulting to `'Inez'` on West Road) across all 19 recorded contacts.
5. **Unwired Saye contact & private-goods dialogue (`field-dialogue.js`):** Implemented `contactDialogue()` (Campaign L142) and `propertyDialogue()` (Campaign L144, keeping `witnessBlocked: false`) covering all 7 remaining takes.
6. **Hardcoded effect summary count:** `qa/campaign-coverage.mjs` now dynamically tallies effect categories (`inf_*`: 150, `gear_*`: 84, `step_*`: 45, `van_*/pickup_*`: 12, `ui_*`: 11, `s11_cup_*`: 6, `amb_*`: 8, `sfx_*`: 6, `r01–r09`: 9, `b01–b10`: 30, named: 255; total `616`).

## Audio Verification Summary

- **Manifest integrity (`qa/campaign-audio.test.mjs`):** `1,461 / 1,461` staged `.ogg` files present and matching SHA-256 hashes.
- **Loudness & true peak (`qa/audit_p1_audio.py`, `ffmpeg 6.1.1`):** `0` manifest LUFS violations, `0` peak violations, `42/42` speaker samples within `-20..-16 LUFS` and `<= -1.0 dBTP`.
- **M22 tape pair:** Full `9.000 s` (`-18.37 LUFS`, `-1.40 dBTP`) vs cut `3.000 s` (`-17.99 LUFS`, `-4.26 dBTP`), exact delta **`6.000 s`**.
- **Alternative music tracks (`intentionally_held`):** 7 tracks (`music_*`) preserved pending human audition and Choir final silence rules.
- **Browser decoding (`qa/dialogue-browser.py`):** Google Chrome `158.0.8127.36` decoded **1,456 / 1,456** `.ogg` files with 0 HTTP/page errors.

## Transparent Environment Notes

- **Git LFS unavailable in VM:** `git-lfs` is not installed, so 24 `data/props/*.glb` and 28 `../blender/exports/**/*.glb` remain LFS pointers on disk (causing the 2 expected failures in `npm test` — `boss-production-checks.test.mjs` and `performance-checks.test.mjs` — and the 2 expected failures in `cargo test` — `districts_ab::fleet_equipment_readiness_and_json_layout_export` and `districts_cde::cde_vehicles_equipment_glbs_and_json_export`).
- **WASM `pkg/` not built:** The 6 Node field suites (`qa/phase*-field.mjs`, `qa/rail-port.mjs`) require `pkg/second_bell.js` (not pre-built in this checkout).
- **Blender masters:** As noted in `Performance-Checks-Report.md` and `Boss-Production-Checks-Report.md`, the `.blend` master files carry a Blender 5.0 header; no `.blend` re-export was needed for dialogue/effect reconciliation.
