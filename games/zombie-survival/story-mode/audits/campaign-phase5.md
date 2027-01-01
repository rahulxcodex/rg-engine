# The people under the hill

Phase 5 (`M17`–`M20`, `S15`–`S18`, `R05`, `B04`, `B09`) covers chalk country & survey rim (`F4`–`E1`–`E2`), rock cradle & emergency pump (`E2`–`E3`–`E4`), extractor fans & Ana grille reunion (`E4`–`A1`–`A2`), and the freight lift + `B04` Rigger + ridge shelter (`A2`–`A3`). It uses the deterministic 60 Hz mission runner (`MissionHost`), persisted `CampaignSaveData.phase5` state under save schema v2, and live Karst Valley props via `phase4-5-staging.js`. Use **L** to cycle available side stories (`S15`–`S18`) and the main route, **E** for primary, and **Q** for alternate/defer.

| Mission | Entry and landmarks | Commit and recovery |
| --- | --- | --- |
| M17 · Chalk country | `E1` spoil camp with Kim, `E2` mirror sight line & `R05`, sleeper field, boot chalk | `R05` awards 1 facet. Anchored scree handrail retreats safely past woken sleepers. Grants survey lens. |
| M18 · Everything goes down | `E2` basket cradle balance, `E3` early catwalk or deeper landing, `E4` 3 pump pulses, Ana call | Tipped cradle leaves an escape ladder. Grants lift shortcut & hand line instruction. |
| M19 · Leave it here | `A1` hand radio to Kim, airflow/stripes climb (or soup-tin trail), twin extractor fans, `A2` grille token match | `radio_with_kim` stays true until `M20D`. Split brass token matches; `dinner_count` records all 24 workers (3 tables × 8). |
| M20 · The empty harness | `A2` dead miner’s tool roll (pencil left), `A3` freight lift rethread, `B04` The Rigger, ridge shelter & receiver restore | `B04` obeys the common boss contract (attempt-2 tell diagram, attempt-3 slower telegraphs, practice copy grants no supplies). Missed lift lands in safety net. |

## Side stories and certificates

| Side | Giver · Opens → Target | Outcomes & notes |
| --- | --- | --- |
| S15 · The white dog | Kim · `M17` → `M20` | Includes `B09` White Dog boss (pit lure/grille or 2×80 clasps or escape ladder). `A`: Rig harness on lift catch. `B`: Extra platform. Favor: Ridge. |
| S16 · Measure twice | Yun · `M18` → `M34` | `A`: Rebuild cable governor (**BRAKE** certificate; awards 10 duplicate tickets if `S05` already granted it). `B`: Leave on quarry lift. Favor: Ridge. |
| S17 · Twelve left boots | Ana · `M20` → `M36` | `A`: Fit scouts (shorter high route). `B`: Fit injured (no stretcher). Favor: Ridge. |
| S18 · A room of their own | Tavi · `M20` → `M34` | `A`: Clinic winter infirmary. `B`: Communal intake flaps. Favor: Ridge. |

## Deliverables status

- **DONE:** `src/phase5/mod.rs`, `phase5-stops.json`, `phase5-jobs.json`, `phase4-5-field.js`, `phase4-5-staging.js`, `tests/phase5_campaign.rs`, `qa/phase4-5-field.mjs`, `MissionHost::load_registered("M17".."M20")`, `Clinic::phase5_action` / `phase5_job` / `boss_fail_hint`, `CampaignSaveData.phase5` schema v2 persistence, and `valley.js` live `L`/`E`/`Q` controls.
- **DONE:** Blender 4.0.2 GLB visual inspection of `p5_boss_b04_rigger.glb` (90,982 tris, 53 bones, 15 clips, 23 textures), `p5_boss_b09_whitedog.glb` (88,814 tris, 53 bones, 15 clips, 32 textures), `p5_inf07_sleeper.glb` (49,802 tris, 53 bones, 11 clips, 20 textures), `p5_inf08_clinger.glb` (42,586 tris, 53 bones, 11 clips, 29 textures), `PROP_A_B04_Arena_Rig_And_Net.glb` (grounded `z = 0.0`, full gantry/decks/cage/net), `PROP_E_B09_Pit_Rig_And_Clasps.glb` (grounded `z = 0.0`, hopper/clasps/hanging bowl), `PROP_A_S17_Twelve_Left_Boots.glb` (12 left boots + lamps + spare right boots + stretcher), `PROP_E_R05_Mirror_Glint_Stone.glb` (grounded `z = 0.0`), `BLDG_E2_Survey_rim.glb` (grounded `z = 0.0`), and `BLDG_A2_Gallery_grille.glb`.
- **PLACEHOLDER:** `phase4-5-staging.js` uses procedural setpiece geometry for spinning extractor fans, oscillating mirror disc, rock cradle, gallery dinner tables, and swinging hoist hook until hero prop streaming replaces them.
- **NOT DONE:** Visual/rig cleanup for `p5_boss_b04_rigger.glb` rest-pose bounding box tail (`bbox_max.x = 7.487 m` from an extended helper/control bone), final voice recordings, facial/lip-sync animation capture, shipping GPU lighting/performance certification, and Act 3–5 payoffs (`M21`–`M40`).

## Candidate review

Linux cloud, Blender 4.0.2, Git LFS 3.4.1. Debug WebAssembly SHA-256 `573f6a9174e7abb69f5b776a6de2301402438ae3c0ec5bc578c66eed4c7a7fbf`.

| Check | Result | Evidence |
| --- | --- | --- |
| Formatting, clippy (`-D warnings`), Rust tests | PASS | `cargo fmt --all`, `cargo clippy --locked -p second-bell --all-targets -- -D warnings`, `cargo test --locked -p rg-abilities -p second-bell` |
| Main & alternate routes, `R05`, `B09` & `B04` contracts, `S15`–`S18` outcomes, `BRAKE` duplicate ticket, Karst Valley collisions | PASS | `node qa/phase4-5-field.mjs` after nudging `gallery_grille`, `rigger_boss`, `S15-0`, `S16-0`, `S16-2`, `S18-0` clear of building walls |
| Blender 4.0.2 visual renders | PASS | Rendered at 64 samples Workbench studio cavity+shadows and visually inspected (`B04_Rigger.png`, `B09_WhiteDog.png`, `INF07_Sleeper.png`, `INF08_Clinger.png`, `PROP_A_B04_Arena.png`, `PROP_E_B09_Pit.png`, `PROP_A_S17_Boots.png`, `BLDG_A2_GalleryGrille.png`) |
| Shipping renderer / voice / human timing | UNTESTED | Requires production review and later-phase integration |
