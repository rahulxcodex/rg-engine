# Second Bell dialogue reconciliation

Tested on Linux x86-64 on branch `feat/dialogue-reconciliation-audit` (based on `c7ee592`). The generated [inventory](Second-Bell-Field-Inventory.md#dialogue-reconciliation), [audio audit](../data/p1_audio_reconciliation.json), [live checklist](Dialogue-Reconciliation-Checklist.md), and [full inventory audit](Second-Bell-Full-Audit.md) retain the per-take and section-by-section accounting. The frozen 1,461-row recording manifest and approval fields are unchanged.

| Voice selection | Unique IDs |
|---|---:|
| Static route, dispatch, board and inline matches | 546 |
| Additional matches from conditional queue, follower, contact and restitution fixtures | 292 |
| Held voices | 0 |
| **Total** | **838** |

All 7 alternative score tracks (`music_*`) remain intentionally held pending human audition and Choir final silence rules.

## Changes implemented

- **Unmatched field labels (14 → 0 spoken unmatched):** Separated all 14 silent HUD status strings out of spoken `line`/`altLine` into explicit `hud`/`altHud` fields across `opening.json`, `data/phase3/route.json`, `phase4-stops.json`, `phase5-stops.json`, `phase8-stops.json`, and `phase10-stops.json`. This also fixes Rust's headless `opening::script()`, which previously split `" · "` status banners as fake speaker dialogue lines. Runtime cues use `enqueueHud()` (`silent: true`) and log `stopReason: "silent_hud"` in `soundscape.js`.
- **Remaining recordings by script and speaker (133 held → 0 held):**
  - **126 companion follower takes:** Parameterized `issue()` and `follow()` in `people-p06.js` with `followers` (19 identities: `Inez` default on West Road plus all 18 other contacts) so every follower speaks its exact recorded `vo_follower_<name>_1434..14310` takes for orders, blocked, down, and recovery.
  - **2 Saye contact takes:** Added `contactDialogue()` in `field-dialogue.js` per `Second-Bell-Campaign.md:142` (`vo_common_lev_142_0`, `vo_contact_saye_1421`, `vo_contact_saye_1423`) and wired `valley.js` contact interactions through it.
  - **5 property / restitution takes:** Added `propertyDialogue()` in `field-dialogue.js` per `Second-Bell-Campaign.md:144` (`vo_property_resident_144_0`, `vo_common_lev_144_1`, `vo_common_lev_144_2`, `vo_property_resident_144_3`, `vo_property_resident_144_4`), preserving `witnessBlocked: false`.
- **Effects for event review (486 review → 616/616 manifest effects + 2 B03 supplements routed):**
  - Added `effect-events.js` as the single deterministic event-to-effect routing table for all **616** manifest effects (`inf_*`: 150, `gear_*`: 84, `step_*`: 45, `van_*/pickup_*`: 12, `ui_*`: 11, `s11_cup_*`: 6, `amb_*`: 8, `sfx_*`: 6, `r01–r09`: 9, `b01–b10`: 30, named field effects: 255) plus the **2** B03 Usher cane tap supplements (`cane_tap_wood`, `cane_tap_tile`).
  - Integrated `playEvent()` and expanded `soundUrl()` in `soundscape.js` so all 9 footstep surfaces (`asphalt`, `gravel`, `soil`, `mud`, `wood`, `metal`, `water`, `glass`, `tile`) and both B03 cane taps resolve to real `.ogg` files. Fixed `valley.js` indoor `tile` footsteps (previously 404ing to `./pkg/tile-0.wav`) and 5th step variant (`% 4` → `stepEffect()`).

## Reproduction and evidence

| Check | Observation |
|---|---|
| `node qa/campaign-coverage.mjs` | 160 beats, 24 jobs, **838/838** voices mapped, **0** held, **14** silent HUD banners separated, **0** unreviewed effects |
| `python3 qa/audit_p1_audio.py` and `node qa/p1-audio-verify.mjs` | **1,461/1,461** accounted (`used: 1454`, `variant: 0`, `intentionally_held: 7` alt music). **42/42** FFmpeg speaker samples within loudness/true-peak limits. M22 delta = **6.000 s**. B03 `cane_tap_wood` (`-22.95 LUFS`, `-1.54 dBTP`) and `cane_tap_tile` (`-22.15 LUFS`, `-1.64 dBTP`) measured |
| `npm test` (includes `qa/dialogue.test.mjs`, `qa/effect-events.test.mjs`, `boss-production-checks.test.mjs`, `performance-checks.test.mjs`) | **146 / 146** passed (`0` failed), Phase 03/04 verifications passed, `LEDGER VALIDATION OK` |
| `DIALOGUE_EVIDENCE=qa/dialogue-playback.json python3 qa/dialogue-browser.py` | Chrome `158.0.8127.36` decoded **1,456** OGG files (838 voices + 616 effects + 2 B03 cane taps) and verified private M30 resume/mute, `silent_hud`, `vo_follower_saye_1434`, `vo_property_resident_144_0`, and `cane_tap_tile` playback traces |
| `cargo test --locked -p second-bell --no-fail-fast` | **236 / 236** passed (`0` failed) across all 28 integration test suites including `districts_ab` and `districts_cde` |
| `qa/phase1-field.mjs`, `qa/rail-port.mjs`, `qa/phase4-5-field.mjs`, `qa/phase6-7-field.mjs`, `qa/phase8-9-field.mjs`, `qa/phase10-field.mjs` | **6 / 6** passed against freshly compiled WASM `pkg/second_bell.js` + `pkg/second_bell_bg.wasm` |
| `node qa/p1-verify.mjs` & `python3 qa/validate_side_stories_glbs.py` | **ALL P1 KPIS PASS** (`20/20` cast, `10/10` infected, `72/72` roster, `1461/1461` audio) and **24 / 24** side story GLBs validated |

These tests verify deterministic routing, schema/manifest integrity, FFmpeg loudness/true-peak measurements, `ogginfo` Vorbis validation, materialized LFS GLBs, WASM field hosts, and real browser OGG decoding. Subjective human listening approval and offline Electron packaging remain separate manual QA steps.
