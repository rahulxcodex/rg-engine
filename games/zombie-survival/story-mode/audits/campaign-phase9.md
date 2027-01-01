# Three groups of eight

Phase 9 (`M33`–`M36`, `R09`, `STEWARD`, `SCOUT`) covers the dark rehearsal & hooded lamp (`K4`–`J2`–`I2`), winter ridge shelter & `STEWARD` decision (`I2`–`E1`–`A3`), the sound check + `R09` final meteorite fragment + master all-clear override discovery (`A4`–`B2`–`B4`), and moving all 24 residents in three saved groups of eight + Ana’s punched shift token (`B4`–`C1`–`C3`). It uses the deterministic 60 Hz mission runner (`MissionHost`), persisted `CampaignSaveData.phase9` state under save schema v2, live Karst Valley props via `phase8-9-staging.js`, and live `E`/`Q` controls in `valley.js`.

| Mission | Entry and landmarks | Commit and recovery |
| --- | --- | --- |
| M33 · The dark rehearsal | `K4` empty stretcher, `J2` PA off & lantern marks, `I2` volunteer casualty carry & cold-cabinet bandages | Consumes `POWER` (`M04`: Clinic lit shutter strip vs Market cold-door packet), `S01`, and `S02`. Failed drill replays only the failed crossing. Grants hooded lamp (`IC33`) and volunteer map overlay. |
| M34 · A place for winter | `I2`→`E1` cut three snags on bypass, `A3` quarry-lift crates in bed alcoves, heat-outlet diversion & fresh-air flaps, `STEWARD` | Consumes `S16` and `S18`. Exposed shelter adds second perimeter of noise traps. `STEWARD: A` names Nara (food line inside hall, clinic windbreak); `STEWARD: B` names Inez (infirmary by stove, supper on steps). Grants ridge store. |
| M35 · A sound check | `A4` lookout echo test, `B2` telephone forest quiet gap, `B4` three horns aimed at limestone bowl + `R09` charred pine + master switch override | Consumes `S19` and `S20`. Misplaced horn can be turned from below while shed ramp keeps `R09` return path intact. `R09` awards 1 facet (final meteorite fragment). Discovers Deni’s master switch override & earns coordinated `M39` district diversion. |
| M36 · In single file | `B4` `SCOUT` decision, `C1` tied bed sheets (group 1 of 8), `C3` parallel walkways / service landing (groups 2 & 3 of 8), count 24 & punched token | Consumes `NAMES` (`M16`), `S08`, `S17`, and `S21`. `SCOUT: A` sends experienced leads first (orange defenders); `SCOUT: B` holds healthy volunteers at rear with folding screens. Persists all 3 group routes (`3 × 8 = 24`) and Ana’s punched shift token (`SCOUT` branch preserved through `M36D`). |

## Deliverables status

- **DONE:** `src/phase9/mod.rs`, `phase9-stops.json`, `phase8-9-field.js`, `phase8-9-staging.js`, `tests/phase9_campaign.rs`, `qa/phase8-9-field.mjs`, `qa/inspect_phase89_blender.py`, `MissionHost::load_registered("M33".."M36")`, `Clinic::phase9_action`, `CampaignSaveData.phase9` schema v2 persistence (incl. `SCOUT` branch preservation across `M36D`), `stage-desktop.sh` bundling, and live `valley.js` `E`/`Q` controls + `valley-render.js` prop staging.
- **DONE:** Blender 4.0.2 GLB visual inspection (`64 samples` Workbench studio cavity+shadows) of `PROP_B_DeadSnag_R09_Bark.glb` (716 tris, 9.716 m tall charred snag, `grounding_z_m = -0.1094` root flare), `IC33_Hooded_Lamp.glb` (`z = 0.0`, 564 tris, brass carry ring & glowing hooded aperture), `BLDG_J2_Tin_alley.glb` (`z = 0.0`), `BLDG_I2_Sector_07_pad.glb` (`z = 0.0`), `BLDG_E1_Spoil_camp.glb` (`z = 0.0`), `BLDG_A3_Ridge_shelter.glb` (32,196 tris, full `-66.0 m` quarry lift truss tower), `BLDG_A4_Listening_post.glb` (`z = -3.7 m` downhill cabin), `BLDG_B2_Lookout_AAA.glb` (`z = -0.6 m`), `BLDG_B4_Firebreak.glb` (4,532 tris, bunker + shed ramp + 3 turntable PA horns), `BLDG_C1_Resort_gate.glb` (`z = 0.0`), and `BLDG_C3_Drowned_hotel.glb` (`z = -0.8 m` pool skirt).
- **PLACEHOLDER:** `phase8-9-staging.js` uses procedural setpiece geometry for the hooded lamp stand, animated horn barrels, and tied white bed sheets until hero prop streaming replaces them.
- **NOT DONE:** Final voice recordings, shipping GPU lighting/performance certification, and Phase 10 finale (`M37`–`M40`, `B08` The Choir, departure commitment & endings).

## Candidate review

Linux cloud, Blender 4.0.2, Git LFS 3.4.1. Release WebAssembly SHA-256 `18a01f3e32f8f5021368b3e97c89fa2b0a61ddf08824c6d2fcb7e1df4227fabd`.

| Check | Result | Evidence |
| --- | --- | --- |
| Formatting, clippy (`-D warnings`), full Rust tests | PASS | `cargo fmt --all`, `cargo clippy --locked -p second-bell --all-targets -- -D warnings`, `cargo test --locked -p rg-abilities -p second-bell` (`phase9_campaign`: 3/3 incl. no-help vs all-help handoffs, warm/dark shelter paths, `R09` intact return, `3 × 8 = 24` group routes, `STEWARD`/`SCOUT` branches) |
| Main & alternate routes, `R09`, `STEWARD`/`SCOUT`, `SCOUT` M36D preservation, 24 residents, Karst Valley collisions | PASS | `node qa/phase8-9-field.mjs` + regression `node qa/phase6-7-field.mjs` |
| Node unit suite & renderer bundle | PASS | `npm test` (118/118), `esbuild valley-render.js` (1.0 MB) |
| Blender 4.0.2 visual renders | PASS | Visually inspected `PROP_B_R09_DeadSnag.png`, `IC33_HoodedLamp.png`, `BLDG_A3_RidgeShelter.png`, `BLDG_B4_Firebreak.png` |
| Shipping renderer / voice / human timing | UNTESTED | Requires production review and Phase 10 integration |
