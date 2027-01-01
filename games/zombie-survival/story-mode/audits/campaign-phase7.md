# The price of current

Phase 7 (`M25`–`M28`, `S23`–`S24`, `R07`, `B06`) covers the dam crest & contrary flag counterweight hall (`C4`–`D1`–`D2`), penstock descent & `BellCarrier`/`Shadow` debuts (`D2`–`D3`–`H4`), foundry repair crews & `CREW` decision (`H4`–`H2`–`H3`), and the casting floor + `B06` Apron + coil carbine (`H3`–`H1`). It uses the deterministic 60 Hz mission runner (`MissionHost`), persisted `CampaignSaveData.phase7` state under save schema v2, live Karst Valley props via `phase6-7-staging.js`, and live `L`/`E`/`Q` controls in `valley.js`.

| Mission | Entry and landmarks | Commit and recovery |
| --- | --- | --- |
| M25 · Thin blue line | `C4`–`D1` pressure flags, `D2` swinging counterweight slack stroke & `R07`, bypass wheel/remote gates, backup bus test | `R07` awards 1 facet (slack lock or upper landing). Quiet remote gates skip waking the valve hall. Failed wheel breaks free to open lower controls. Unlocks crest travel. |
| M26 · Borrowed current | `D2` portable meter, `D3` penstock steps or inspection basket, `H4` alternating light rows (`BellCarrier` & `Shadow` debuts), Bela’s stolen winding | Severing the Bell Carrier’s chime strap drops alert radius to 0 m. Falling behind the Shadow triggers a short running fight. Grants temporary railway feed. |
| M27 · Work to rule | `H4` Vik’s soup break, `H2` timecards & tool cage, `H3` furnace islands (smoke or cold conveyor), `CREW` decision | Checks `S10` outcome prior to staging. `CREW: A` assigns quiet hand brake (two manual locks, silent in `B07`); `CREW: B` assigns powered switch (one lever, draws extra runners). Heat shield recovers panicked worker. |
| M28 · Pouring floor | `H3` lock crane & chalk-marked coupling, casting pit chain swings, `B06` The Apron, `H1` freight lift delivery | Checks `S09` crane cover prior to staging. Dropped coupling rolls to catch rail. `B06` obeys the common boss contract (attempt-2 tell diagram, attempt-3 slower telegraphs, practice copy yields no supplies). Unlocks coil carbine & reveals Saye’s private telephone. |

## Side stories

| Side | Giver · Opens → Target | Outcomes & notes |
| --- | --- | --- |
| S23 · The red stripe | Mira · `M25` → `M39` | `A`: Station observers to call the Choir’s approach. `B`: Reflective trail for dry retreat between pulses. Favor: Ridge. |
| S24 · The spare voice | Inez · `M26` → `M39` | `A`: Spoken warning for bell-lane crew. `B`: Blank air to block Saye’s override interrupt. Favor: Clinic. |

## Deliverables status

- **DONE:** `src/phase7/mod.rs`, `phase7-stops.json`, `phase7-jobs.json`, `phase6-7-field.js`, `phase6-7-staging.js`, `tests/phase7_campaign.rs`, `qa/phase6-7-field.mjs`, `qa/inspect_phase67_blender.py`, `MissionHost::load_registered("M25".."M28")`, `Clinic::phase7_action` / `phase7_job` / `boss_fail_hint("B06")`, `CampaignSaveData.phase7` schema v2 persistence, and live `valley.js` `L`/`E`/`Q` controls + `valley-render.js` prop staging.
- **DONE:** Blender 4.0.2 GLB visual inspection (`64 samples` Workbench studio cavity+shadows) of `p5_boss_b06_apron.glb` (88,070 tris, 53 bones, 15 actions, 23 textures), `p5_inf09_bellcarrier.glb` (52,920 tris, 53 bones, 11 actions, 26 textures), `p5_inf10_shadow.glb` (48,252 tris, 53 bones, 11 actions, 23 textures), `PROP_D_R07_Contrary_Flag.glb` (grounded `z = 0.0`), `PROP_D_S23_Red_Stripe.glb` (`z = 0.0`), `PROP_D_S24_Spare_Voice.glb` (`z = 0.0`, cylinder, horn, separate shutter plate, crank, interrupt lamp), `PROP_H_B06_Casting_Floor_Arena_Rig.glb` (`z = 0.0`), `BLDG_D2_Counterweight_hall.glb` (`z = 0.0`), `BLDG_H3_Casting_floor.glb` (`z = 0.0`, molten trough + catwalk stairs), and `BLDG_H4_Coil_store.glb` (`z = 0.0`).
- **PLACEHOLDER:** `BLDG_H4_Coil_store.glb` is currently an exterior massing shell (`2,664 tris`, no window/door openings or interior light rows); `phase6-7-staging.js` uses procedural setpiece geometry for swinging counterweights, contrary flag, twin quench bay glows, and the coil carbine rack.
- **NOT DONE:** Standalone vertical columns for `PROP_H_B06_Casting_Floor_Arena_Rig.glb` (its overhead yellow crane beam expects `BLDG_H3_Casting_floor.glb` columns when instanced), rest-pose helper-bone bbox cleanup on `p5_boss_b06_apron.glb` (`bbox_min.z = -1.0 m`, `bbox_max.x = 2.908 m`), `p5_inf09_bellcarrier.glb` (`bbox_min.z = -1.0 m`), and `p5_inf10_shadow.glb` (`bbox_max.x = 3.904 m`), final voice recordings, shipping GPU lighting/performance certification, and Act 4–5 payoffs (`M29`–`M40`).

## Candidate review

Linux cloud, Blender 4.0.2, Git LFS 3.4.1. Release WebAssembly SHA-256 `48c5f3945bf4df82f171f97b6087bed3da298b1d152e9f9593feba95e32c281d`.

| Check | Result | Evidence |
| --- | --- | --- |
| Formatting, clippy (`-D warnings`), full Rust tests | PASS | `cargo fmt --all`, `cargo clippy --locked -p second-bell --all-targets -- -D warnings`, `cargo test --locked -p rg-abilities -p second-bell` |
| Main & alternate routes, `CREW`, `S09`/`S10` checks, `R07`, `B06` contract, `coil_carbine`, `S23`–`S24`, Karst Valley collisions | PASS | `node qa/phase6-7-field.mjs` |
| Node unit suite & renderer bundle | PASS | `npm test` (118/118), `esbuild valley-render.js` (1018.5 kb) |
| Blender 4.0.2 visual renders | PASS | Visually inspected `B06_Apron.png`, `INF09_BellCarrier.png`, `INF10_Shadow.png`, `PROP_D_R07_Flag.png`, `PROP_D_S24_SpareVoice.png`, `PROP_H_B06_CastingArena.png`, `BLDG_D2_Counterweight.png`, `BLDG_H3_CastingFloor.png`, `BLDG_H4_CoilStore.png` |
| Shipping renderer / voice / human timing | UNTESTED | Requires production review and later-phase integration |
