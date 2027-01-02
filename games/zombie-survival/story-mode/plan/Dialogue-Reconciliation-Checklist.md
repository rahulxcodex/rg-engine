# Second Bell — Dialogue Reconciliation & Full Inventory Audit Checklist

Live checklist tracking implementation and audit of [`Second-Bell-Field-Inventory.md`](Second-Bell-Field-Inventory.md).

## 1. Environment & Toolchain
- [x] Install Node dependencies (`npm ci` — `three`, `esbuild`)
- [x] Install `ffmpeg` / `ffprobe` (`ffmpeg 6.1.1`) for loudness & true-peak audits
- [x] Verify Python 3.12, Playwright, and `/usr/bin/google-chrome` (`158.0.8127.36`) availability
- [x] Verify Rust toolchain (`cargo 1.100.1`)
- [x] Create feature branch `feat/dialogue-reconciliation-audit`
- [x] Document Git LFS state (`git-lfs` unavailable in VM; 24 `data/props/*.glb` and 28 `../blender/exports/**/*.glb` are LFS pointers; all 1,461 `assets/audio/second-bell/staging/*.ogg` + 2 B03 cane tap OGGs are materialized on disk)

## 2. Full Inventory Audit (`Second-Bell-Field-Inventory.md`)
- [x] Verify campaign table: 160 mission beats (`M01A`–`M40D`) + 24 side jobs (`S01`–`S24`) — all `matched == labelled` after HUD separation
- [x] Audit `## Mission handoffs` (40/40 checked; verified via `mission_handoffs`, `phase1_campaign`–`phase10_campaign`, `opening`, `travel`)
- [x] Audit `## Side story production checks` (120/120 checked; verified via `side-stories.test.mjs`, `side_stories_production.rs`; LFS note recorded for `data/props/*.glb`)
- [x] Audit `## Performance checks` (30/30 checked; verified via `data/performance_checks_audit.json`; LFS note recorded for `performance-checks.test.mjs`)
- [x] Audit `## Boss production checks` (10/10 checked; verified via `data/boss_production_audit.json`, B03 cane audio; LFS note recorded for `boss-production-checks.test.mjs`)
- [x] Identify & route extra B03 OGG files outside frozen `manifest.tsv` (`cane_tap_wood.ogg`, `cane_tap_tile.ogg`)

## 3. Unmatched Field Labels (14 items)
- [x] Move all 14 silent HUD status strings out of spoken `line`/`altLine` into explicit `hud`/`altHud` fields across:
  - [x] `opening.json` (`M01A/slide`, `M01D/badge`, `M02D/loop`, `M03D/meal`, `M04D/laundry`)
  - [x] `data/phase3/route.json` (`M10A/guard` alt)
  - [x] `phase4-stops.json` (`M13C/press_wheel` alt, `M15C/tag_crate`, `M16C/usher_boss` alt)
  - [x] `phase5-stops.json` (`M17C/sleepers_trail` alt, `M18B/cradle_ride` alt, `M20C/rigger_boss` alt)
  - [x] `phase8-stops.json` (`M29C/play_intercepted_order` alt)
  - [x] `phase10-stops.json` (`M38D/muster_plan_commit` alt)
- [x] Update runtime (`field-dialogue.js`, `valley.js`, `people-p06.js`, `soundscape.js`) so `hud`/`altHud` render silently (`silent: true`, `stopReason: 'silent_hud'`) and never enter speech playback or Rust `opening::script()`
- [x] Update `qa/campaign-coverage.mjs` so 160/160 beats & 24/24 jobs achieve 0 unmatched spoken labels while explicitly listing all 14 verified silent HUD banners

## 4. Remaining Recordings by Script and Speaker (133 held voices)
- [x] Parameterize `people-p06.js` companion escort (`Inez` default on West Road + all 18 other contacts: `Ana`, `Saye`, `Bo`, `Min`, `Deni`, `Nara`, `Rafi`, `Ota`, `Bela`, `Kim`, `Sal`, `Pavel`, `Mira`, `Yara`, `Vik`, `Eda`, `Yun`, `Tavi`) → **126 follower takes**
- [x] Wire Saye contact defer/return lines (`vo_contact_saye_1421`, `vo_contact_saye_1423`) via `contactDialogue()` per `Second-Bell-Campaign.md:142` → **2 Saye contact takes**
- [x] Implement private goods / restitution state & dialogue (`propertyDialogue()`) per `Second-Bell-Campaign.md:144` → **5 property/restitution takes** (`vo_property_resident_144_0`, `vo_common_lev_144_1`, `vo_common_lev_144_2`, `vo_property_resident_144_3`, `vo_property_resident_144_4`)
- [x] Verify **838 / 838** voice takes matched with exact speaker, text, take ID, and branch (`0` held)

## 5. Effects for Event Review (486 effects + 2 B03 cane taps)
- [x] Create `effect-events.js` with deterministic, campaign-accurate event-to-effect routing covering all **616 / 616** manifest effects + **2 / 2** B03 supplements:
  - [x] 150 `inf_*` infected vocalization variants (10 archetypes × 5 actions × 3 takes)
  - [x] 84 `gear_*` weapon attack/reload/cycle/empty/seat/room/valley cues (12 weapons × 7 events)
  - [x] 45 `step_*` surface footstep variants (9 surfaces × 5 steps — also fixed `valley.js` tile footsteps & 5th step!)
  - [x] 12 `van_*` / `pickup_*` vehicle engine state machine cues
  - [x] 11 `ui_*` interface feedback cues
  - [x] 6 `s11_cup_*` bell cup sequence cues
  - [x] 8 `amb_*`, 6 `sfx_*`, 9 `r01–r09`, 30 `b01–b10` cues
  - [x] 255 named field/world/weather/crowd/wildlife/transport/rail/dam/tool/consumable/signal effects
  - [x] 2 B03 cane tap cues (`cane_tap_wood`, `cane_tap_tile`)
- [x] Integrate `effect-events.js` with `soundscape.js` (`playEvent()`, `soundUrl()`) and `valley.js` (`stepEffect()`)
- [x] Verify every effect ID against `manifest.tsv` metadata (duration, loop flag, channel count, OGG existence) and playback trace tests (`qa/effect-events.test.mjs`)

## 6. Verification & QA
- [x] Install `git-lfs 3.4.1`, `Blender 4.0.2`, `Krita 5.2.2`, `vorbis-tools 1.4.2`, `python3-pil`, `python3-numpy`, `python3-scipy`, `numpy`/`scipy`/`soundfile`/`pyloudnorm`/`pygltflib`/`trimesh`, `wasm32-unknown-unknown`, and `wasm-bindgen 0.2.130`
- [x] Pull all **344 / 344** `.glb`/`.gltf` Git LFS assets (`0` LFS pointers remaining)
- [x] Build complete WASM & campaign `pkg/` bundle (`pkg/second_bell.js`, `pkg/second_bell_bg.wasm`, `pkg/valley-render.js`, `pkg/catalog.glb`, `pkg/campaign.json`, `pkg/routes.json`, `pkg/opening_cast_sockets.json`)
- [x] Run `node qa/campaign-coverage.mjs` (`160` beats, `24` jobs, `838/838` voices, `0` held, `14` silent HUD, `0` unreviewed effects)
- [x] Run `python3 qa/audit_p1_audio.py` and `node qa/p1-audio-verify.mjs` (`1,461/1,461`, `used: 1454`, `variant: 0`, `intentionally_held: 7` alt music tracks, `42/42` FFmpeg samples, `M22 delta = 6.0s`)
- [x] Run `npm test` (**`146 / 146`** passed, `0` failed, Phase 03/04 verification passed, `LEDGER VALIDATION OK`)
- [x] Run `DIALOGUE_EVIDENCE=qa/dialogue-playback.json python3 qa/dialogue-browser.py` (`Chrome 158.0.8127.36`, `1,456` OGG files decoded, silent HUD, Saye follower, property restitution, and `cane_tap_tile` verified)
- [x] Run all **6 / 6** WASM Node field suites (`phase1-field`, `rail-port`, `phase4-5-field`, `phase6-7-field`, `phase8-9-field`, `phase10-field` — ALL PASS)
- [x] Run `node qa/p1-verify.mjs` (**ALL P1 KPIS PASS**)
- [x] Run `python3 qa/validate_side_stories_glbs.py` (**`24 / 24`** passed, `0` failed)
- [x] Run `ogginfo` on `cane_tap_tile.ogg` (Vorbis mono 48 kHz, 96 kb/s)
- [x] Run full Rust tests (`cargo test --locked -p second-bell --no-fail-fast`: **`236 / 236`** passed, `0` failed)

## 7. Documentation & Delivery
- [x] Update `plan/Dialogue-Reconciliation.md`, `plan/P1-Verification-Report.md`, and `plan/Second-Bell-Full-Audit.md`
- [x] Commit all changes cleanly on `feat/full-wasm-lfs-verification`, push to GitHub, and merge into `main`
