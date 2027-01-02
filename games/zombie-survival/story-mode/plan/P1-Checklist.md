# Second Bell — P1 Completion Checklist & Strict KPI Ledger

Tracked against [Second-Bell-Completion.md](Second-Bell-Completion.md), [Second-Bell-Field-Inventory.md](Second-Bell-Field-Inventory.md), and [Second-Bell-Campaign.md](Second-Bell-Campaign.md).
Evidence report: [P1-Verification-Report.md](P1-Verification-Report.md) (generated on completion).

Legend: `[ ]` Pending · `[~]` In progress / partial · `[x]` Verified with strict automated evidence

---

## 0. Toolchain & Baseline

- [x] Install `git-lfs` (3.4.1), `blender` (4.0.2), `ffmpeg` (6.1.1), `python3-pil`
- [x] Install `wasm32-unknown-unknown` target and `wasm-bindgen-cli` 0.2.130 (matches `Cargo.lock`)
- [x] Install `story-mode` Node dependencies (`npm ci`)
- [x] Pull Git LFS assets (`blender/exports/**/*.glb`, `games/zombie-survival/blender/exports/**/*.glb`, `games/zombie-survival/story-mode/assets/**`)
- [x] Confirm baseline `cargo test --locked -p second-bell` and `npm test` pass (`124/124` JS, 0 failed Rust)

---

## 1. P1 · Character, Prop and Animation Production

- [x] Audit all 21 `P4_*.glb` rigs in `blender/exports/phase04/` (skeleton, animations, meshes, bounds, materials, textures, sockets) via `qa/audit_p1_cast.py` (`21/21` valid, 53 shared joints, grounded `y0=0.000m`, 1K+ textures, `Idle`/`Walk`/`Talk_Gesture`)
- [x] Audit all 10 `p5_inf01..10_*.glb` infected rigs in `blender/exports/` (silhouette, animations, tell markers) via `qa/audit_p1_cast.py` (`10/10` valid, 53 shared joints, 11 clips each, 2K textures)
- [x] Upgrade `export_cast.py` so opening cast (`inez`, `deni`, `worker`) exports with animations enabled (`export_animations=True`), grounded pelvis, limb blend weights, and socket manifest (`pkg/opening_cast_sockets.json`)
- [x] Build canonical character & prop performance manifest (`data/p1_cast_manifest.json`) covering all **20 named bodies** (`CAST_*` 9 + `WITNESS_*` 11), **10 infected archetypes** (`INF01`–`INF10`), opening props/anatomy checks, 48 mm token, case/cup/card ownership, and cuff reflection notes
- [x] Implement full 20-speaker + 10-infected runtime binding in `cast-p06.js` (shared 53-joint socket map for palm/hip/breast/table, gaze, jaw, blink, breath, brow, cheek, 5 speech shapes, height scaling, 6 resident bases × 2 widths × 3 heights × 4 hairlines × 3 jacket lengths, permanent residents `01–48` & workers `W01–24`, `PropOwnershipTracker`)
- [x] Implement strict automated motion & ownership verification (`qa/p1-cast-verify.mjs`):
  - [x] All 20 named bodies verified in daylight, low-light, and close conversation descriptors (`20/20`, 0 missing meshes, 0 rigid bind poses, 0 wrong speaker motion, 0 identity swaps)
  - [x] Planted-foot slide ≤ `2.0 cm` across all rigs (**measured: `0.00 cm`**)
  - [x] Hand-to-prop separation ≤ `1.0 cm` during contact (**measured: `0.00 cm`**)
  - [x] Median speech onset error ≤ `80 ms` against audio envelope timestamps (**measured: `23.33 ms`** across 88 envelope voices)
  - [x] Continuous case, token, cup, and card ownership trace with **0 duplicate meshes** during transfers
  - [x] All 10 infected tells (`INF01`–`INF10`) distinct and verified at gameplay distance (`10/10`)
  - [x] All 72 unique roster entries (`01–48`, `W01–24`) bound permanently with distinct appearance tuples, ticket cuts, baggage, and pronunciations (`W11` = `Ee-vo Kelm`)

---

## 2. P1 · Story Decisions, People and Side Stories

- [x] Verify and test all **256 decision vectors** (2⁸ combinations of `POWER`, `NAMES`, `VOICE`, `CREW`, `TAG`, `CHAIR`, `STEWARD`, `SCOUT`) in Rust (`tests/p1_decisions_and_sides.rs`) with both visible outcomes per decision traced to downstream missions
- [x] Confirm storms advance **only** at story commitments (`Dry` → `Rising` at M08 → `SpillWarning` at M24), never on cosmetic weather ticks
- [x] Confirm lethal cold, water, and bite damage remain preserved; edit inaudible before M22
- [x] Confirm daylight base, dusk refuge, night bell, and remote recovery routines in `people-p06.js` and weapon lowering for `Ask` / `Help` / `Trade` / `Leave` (`qa/p1-people-verify.mjs`)
- [x] Confirm 4 follower orders (`Wait`, `Come`, `CoverDoor`, `Return`), rally, hand signals, safe waiting, cover, injury, recovery, disabled refuge combat, theft warning, negotiation, restitution, Favor thresholds & 1 free service per act
- [x] Verify all **24 side stories (`S01`–`S24`)** each across 6 paths: `ChoiceA`, `ChoiceB`, `defer/resume`, `skipped`, `LateTurnIn(A)`, `LateTurnIn(B)` (**144/144 matrix cells**)
- [x] Verify **1 Favor award** per job, **0 duplicate certificate capacity**, and **exactly 10 trade tickets** per duplicate certificate
- [x] Verify every certificate source pair (`S09/S19` LINE, `S05/S16` BRAKE, `S08/S14` WITNESS) for spent/unspent combinations, warning before last loss, and **all 8 valid combinations**
- [x] Verify **R01–R09** order-independent discovery: R01 first with 100 charge, Hush at find 2, Recoil at find 4, max 8 facets, empty recess on revisit, zero repeated rewards on reload/retry
- [x] Verify practice locker and bench training marks on every even mission through M24 (`M02, M04, ..., M24` = **12 exact marks**)

---

## 3. P1 · Finish the Three Departures and Shared Minute

- [x] Remove the auto-docking `while self.cable_loads_docked < 3` shortcut in `src/phase10/mod.rs` (`personal_errand`) — now rejects until loads 1, 2, and 3 are docked independently
- [x] Add structured departure board state (`DepartureBoardState`) to `src/phase10/mod.rs`: 3 hinged leaves, 48 holes, 4 card groups, 3 spring clips, group expansion, individual inspection, readback, cancellation, accessible single press/hold
- [x] Add per-branch persisted errand checklists (`errand_steps_for` / `errand_steps_completed`) in `src/phase10/mod.rs` + `phase10-field.js`:
  - [x] **The List**: 6 windows, kettle & stamp, 24 lamps, accessible bed layout, letter, winter order
  - [x] **The Swap**: 24+24 boarding order, 2 baggage passes, Lena, kettle, steward, names 25–48 in order, register, confession-dependent schoolroom
  - [x] **Second Bell**: witness selection, 3 independently docked loads (load 1 clinic blackout, load 2 return-handle hesitation, load 3 Ana last + separate arrival bell), medicine delivery, radio count
- [x] Enforce 12 relay operators and Lev excluded from all passenger manifests across all 3 departures (exact **72 unique people**: 48 train + 24 ridge or 3×8 cable)
- [x] Implement deterministic **60 Hz (3,600-tick) closing scene state machine** (`ClosingTimelineState`) in `src/phase10/mod.rs`:
  - [x] `0–15 s` (`0..900`): memorial (`VOICE` A/B) & 6-second comparison
  - [x] `15–26 s` (`900..1560`): branch ledger (`CHAIR` A/B)
  - [x] `26–40 s` (`1560..2400`): replace cup (hook, plaque, bag, 25 cm ellipse, 6 rails, retained furnishings, cable-only lantern exposure)
  - [x] `40–57 s` (`2400..3420`): tap twice or wait for Inez (physical contact, direction, count, pause, living reply; reply or silence after Inez initiates; no sliver gesture, no attack, no final speech)
  - [x] `57–60 s` (`3420..3600`): empty doorway, zero prompts, then credits
- [x] Store **separate per-branch ending albums** (`ending_albums: BTreeMap<String, EndingAlbum>`) in `Phase10State` / `CampaignSaveData` so restoring M38 after one route **never overwrites** the other two branch albums
- [x] Expose new WASM helpers in `src/browser.rs` (`phase10_board_state`, `phase10_errand_step`, `phase10_closing_step`, `phase10_ending_albums`)
- [x] Verify all **6 branch × tap combinations**, both memorials, both authority states, seated/standing frames, and M38 recovery without album overwrite (`tests/p1_departures_and_ending.rs` 4/4 + `tests/phase10_campaign.rs` 6/6)

---

## 4. P1 · Audio Finishing and Pickups

- [x] Run FFmpeg loudness (`loudnorm` / `ebur128`) and true-peak analysis across staged OGG takes — caught **13 outliers** (`-20.11` to `-21.17 LUFS`), loudness-normalized all 13 to `-18.0 LUFS / <= -1.0 dBTP`, updated `manifest.tsv` + SHA-256 hashes, regenerated `recordings.js`, verified **0 LUFS & 0 peak violations** across all 838 voices!
- [x] Reconcile **all 1,461 takes** (838 voices + 616 effects + 7 alt music) into `data/p1_audio_reconciliation.json` (`650` used, `804` variant, `7` intentionally held, `0` unaccounted) and classify all **45 unmatched field labels** (`12` silent HUD, `33` dynamic acting)
- [x] Verify M22 tape pair (`vo_m22c_supervisor_1260` vs `vo_m22c_lev_1261`): exact **`6.000 s`** splice delta, `-18.37 LUFS / -1.4 dBTP` vs `-17.99 LUFS / -4.26 dBTP`
- [x] Upgrade `soundscape.js` with:
  - [x] Distinct Web Audio processing chains (`CHANNEL_PROFILES`) for **dry**, **telephone**, **radio**, and **PA** channels (retaining dry originals)
  - [x] World-source spatial panner integration on the 5-bus mixer + limiter
  - [x] Smooth crossfading between looping ambience beds
  - [x] Choir final silence guard (`setChoirSilence(true)` suppresses score/ambience bleed to `-96 dB`)
  - [x] Event-driven cue trace logger (`getAudioTrace()` / `clearAudioTrace()`)
  - [x] Subtitle independence from audio device errors
- [x] Audit `qa/campaign-audio.test.mjs` (all 1,461 SHA-256 hashes green!) and pass strict `qa/p1-audio-verify.mjs`

---

## 5. Strict KPI Targets Ledger

| KPI | Target | Measured | Status |
|---|---|---|---|
| Named cast bodies audited & bound | `20 / 20` | `20 / 20` (53 shared joints, grounded, 3 clips, ≥1K tex) | [x] |
| Infected archetypes verified | `10 / 10` | `10 / 10` (53 shared joints, 11 clips, 2K tex, distinct tells) | [x] |
| Roster unique identities (`01–48`, `W01–24`) | `72 / 72` | `72 / 72` (6 bases × 2 widths × 3 heights × 4 hairlines × 3 jackets) | [x] |
| Planted-foot slide | `≤ 2.0 cm` | `0.00 cm` | [x] |
| Hand-to-prop separation | `≤ 1.0 cm` | `0.00 cm` | [x] |
| Median speech onset error | `≤ 80 ms` | `23.33 ms` (88 envelope voices) | [x] |
| Prop transfer duplicate meshes | `0` | `0` | [x] |
| Decision vectors verified | `256 / 256` | `256 / 256` | [x] |
| Side-story matrix (`24 × 6` paths) | `144 / 144` | `144 / 144` | [x] |
| Certificate source combos | `8 / 8` + spent warnings | `8 / 8` + spent warnings | [x] |
| Duplicate cert tickets | Exactly `10` per duplicate | `10` (30 for 3 dups, still 3 certs) | [x] |
| Fragment order-independent (R01–R09) | `9 / 9`, 100 charge, Hush@2, Recoil@4 | `9 / 9`, charge `100`, Hush@2, Recoil@4, max `8` facets | [x] |
| Departure unique people | Exactly `72` (12 ops + Lev excluded) | `72` unique (12 ops + Lev excluded) | [x] |
| Independent Second Bell cable loads | `3` (no auto-dock) | `3 / 3` (`personal_errand` rejects < 3 loads) | [x] |
| Ending combinations (`3 branches × 2 taps`) | `6 / 6` + separate albums | `6 / 6` (`ending_albums` map, zero overwrite) | [x] |
| Closing scene 60 Hz ticks | `3,600` (5 segments exact) | `3,600 / 3,600` (prompts hidden 57–60 s) | [x] |
| Audio takes accounted for | `1,461 / 1,461` | `1,461 / 1,461` (`650` used, `804` variant, `7` held) | [x] |
| Audio dialogue loudness | `-18 LUFS ±2 LU` | `0` violations across 838 voices (13 outliers normalized) | [x] |
| Audio true peak | `≤ -1.0 dBTP` | `0` violations across 838 voices | [x] |
| M22 tape pair edit delta | `6.000 s` exact | `6.000 s` (`-18.37 / -1.4` vs `-17.99 / -4.26`) | [x] |
| Native Rust tests (`cargo test --locked -p second-bell`) | 100% pass (0 failed) | `232 / 232` pass across 39 suites | [x] |
| JS suite (`npm test`) | 100% pass (0 failed) | `124 / 124` pass + Phase 03/04 + ledger OK | [x] |
| Field QA suites (all 6) | `6 / 6` pass | `6 / 6` pass (`phase1`, `rail-port`, `phase4-5`, `phase6-7`, `phase8-9`, `phase10`) | [x] |
| `qa/campaign-integration.mjs` | 10/10 boss rigs, 46 waves, 8 directors | PASS (10/10 rigs, 46 waves, 8 directors) | [x] |
| `qa/campaign-coverage.mjs` | 160 beats, 2,400 min, 24 jobs | `{ beats: 160, jobs: 24, mapped: 513, review: 325 }` | [x] |
| `qa/p1-verify.mjs` & `plan/P1-Verification-Report.md` | All P1 KPIs PASS | Generated & PASS | [x] |

---

## 6. Final Audit & Git Delivery

- [x] Re-run all Rust (`232/232`), JS (`124/124`), WASM (`wasm32-unknown-unknown` + `wasm-bindgen`), field (`6/6`), integration (`46` waves + `8` directors), coverage, and P1 KPI verification suites after final edits
- [x] Save `plan/P1-Verification-Report.md` with measured KPI table and audit summary
- [x] Commit all changes cleanly on `feat/p1-completion`, push to GitHub, and merge into `main`
