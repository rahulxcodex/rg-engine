# Two claims on one seat

Phase 8 (`M29`–`M32`, `R08`, `B07`, `TAG`, `CHAIR`) covers Min’s supervised call & `R08` relay tenement (`H1`–`G4`–`G3`), the municipal baths council hearing & seat-17 resolution (`G3`–`G1`–`F3`), bedding-cart evacuation to the 48-bed rail shelter (`F3`–`J4`–`K3`), and Bo’s trial run + `B07` The Coupled + washed-out second coach reveal (`K3`–`K1`–`K4`). It uses the deterministic 60 Hz mission runner (`MissionHost`), persisted `CampaignSaveData.phase8` state under save schema v2, live Karst Valley props via `phase8-9-staging.js`, and live `E`/`Q` controls in `valley.js`.

| Mission | Entry and landmarks | Commit and recovery |
| --- | --- | --- |
| M29 · Party line | `H1` supervised call, `G4` relay balconies & `R08` chipped insulator, `G3` intercepted seat-17 order & `TAG` | Checks `S11` before staging. `R08` awards 1 facet (Resonance cannot recover speech). Cut line leaves a carbon order in the receiver. `TAG: A` gives original tag to Vera (guide through `M30`); `TAG: B` keeps tag as exhibit for Pavel. |
| M30 · The long table | `G3` council convene, `G1` shut steam & folding walls, `F3` testimony, silent alarm lamp & `CHAIR` | Consumes `VOICE` (`M22`), `TAG` (`M29`), `S12`, and `S14`. Resolves seat 17 → Vera and row 25 → Lena (both within 48 seats). Ignored silent alarm uses bath’s old delivery hatch. `CHAIR: A` retains Saye under observation; `CHAIR: B` hands seal to council. Both release coupling permit. |
| M31 · What we can carry | `F3` pair guides, `J4` bedding cart (`shops` vs `buses`), decoy crossing, `K3` 48-bed rail shelter | Consumes `POWER` (`M04`, Market ration cache) and `S03`. Volunteer turn-back keeps cart moving with Lev. Numbers 48 beds + 24 overflow name slots. |
| M32 · Do not lean out | `K3` inspect coupling, `K1` slow trial run & `B07` The Coupled, `K4` departure clock & washed-out second coach | Consumes `CREW` (`M27`: hand = 2 silent locks, powered = 1 lever + 2 extra runners), `S05`, and `S06`. `B07` obeys common boss contract (attempt-2 tell diagram, attempt-3 slower telegraphs, practice copy yields zero supplies, handrail single-input climb recovery). Uncouples test wagon leaving passenger coach intact. Unlocks final transfer timetable. |

## Deliverables status

- **DONE:** `src/phase8/mod.rs`, `phase8-stops.json`, `phase8-9-field.js`, `phase8-9-staging.js`, `tests/phase8_campaign.rs`, `qa/phase8-9-field.mjs`, `qa/inspect_phase89_blender.py`, `MissionHost::load_registered("M29".."M32")`, `Clinic::phase8_action` / `boss_fail_hint("B07")`, `CampaignSaveData.phase8` schema v2 persistence, `stage-desktop.sh` bundling, and live `valley.js` `E`/`Q` controls + `valley-render.js` prop staging.
- **DONE:** Blender 4.0.2 GLB visual inspection (`64 samples` Workbench studio cavity+shadows) of `p5_boss_b07_coupled.glb` (88,476 tris, 20 meshes, 26 mats, 36 textures, 4 bones, 4 actions), `PROP_K_B07_Test_Wagon_Rig.glb` (`z = 0.0`, 1,412 tris, white centerline & twin climb handrails), `PROP_G_R08_Insulator_Housing.glb` (`z = 0.0`, 360 tris, flat rear bracket plate), `PROP_K_K3_Stamp_Carousel_Spur.glb` (`z = 0.0`, 312 tris), `PROP_K_K4_ShortLine_Board.glb` (`z = 0.0`, 1,736 tris), `PROP_K_Washout_Bridge_Vista.glb` (`z = 0.0`, 26.5 m wide severed rail gap), `BLDG_G4_Relay_tenement.glb` (`z = 0.0`), `BLDG_G3_Balcony_flats.glb` (`z = 0.0`), `BLDG_G1_Exchange_lift.glb` (`z = 0.0`), `BLDG_F3_Public_baths.glb` (`z = 0.0`), `BLDG_J4_Transformer_row.glb` (`z = 0.0`), `BLDG_K3_Baggage_room.glb` (`z = 0.0`), `BLDG_K1_Ticket_office.glb` (`z = 0.0`), and `BLDG_K4_Dispatch_perch.glb` (`z = 0.0`).
- **PLACEHOLDER:** `phase8-9-staging.js` uses procedural setpiece geometry for the relay insulator wire, baths long table & silent alarm lamp, 48-bed numbering board, test-wagon deforming cable & freight hook, and washout beacon until hero prop streaming replaces them.
- **NOT DONE:**
  - `p5_boss_b07_coupled.glb` rig upgrade: currently 4 bones / 4 actions with root helper offset `bbox_min.z = -1.0 m` (same pattern as B05/B06); needs independent full skeletal rigs for opposite limp cycles and a 3rd midpoint hook bone per `Second-Bell-Campaign.md`.
  - `PROP_K_K3_Stamp_Carousel_Spur.glb`: sign texture (`BAGGAGE K3`) is vertically inverted/upside down in the rendered view.
  - `BLDG_K4_Dispatch_perch.glb`: one ground-level red crate sits slightly outside the concrete base pad.
  - Final voice recordings, shipping GPU lighting/performance certification, and Phase 10 payoffs (`M37`–`M40`).

## Candidate review

Linux cloud, Blender 4.0.2, Git LFS 3.4.1. Release WebAssembly SHA-256 `18a01f3e32f8f5021368b3e97c89fa2b0a61ddf08824c6d2fcb7e1df4227fabd`.

| Check | Result | Evidence |
| --- | --- | --- |
| Formatting, clippy (`-D warnings`), full Rust tests | PASS | `cargo fmt --all`, `cargo clippy --locked -p second-bell --all-targets -- -D warnings`, `cargo test --locked -p rg-abilities -p second-bell` (`phase8_campaign`: 4/4 incl. all 4 `TAG×CHAIR` combos, `CREW` brake modes, no-help vs all-help handoffs, `B07` contract) |
| Main & alternate routes, `R08`, `B07` fail hints, `TAG`/`CHAIR`, seat 17, Karst Valley collisions | PASS | `node qa/phase8-9-field.mjs` + regression `node qa/phase6-7-field.mjs` |
| Node unit suite & renderer bundle | PASS | `npm test` (118/118), `esbuild valley-render.js` (1.0 MB) |
| Blender 4.0.2 visual renders | PASS | Visually inspected `B07_Coupled.png`, `PROP_K_B07_TestWagon.png`, `PROP_G_R08_Insulator.png`, `PROP_K_K3_StampCarousel.png`, `PROP_K_K4_ShortLine.png`, `PROP_K_WashoutBridge.png`, `BLDG_G4_RelayTenement.png`, `BLDG_G3_BalconyFlats.png`, `BLDG_F3_PublicBaths.png`, `BLDG_K1_TicketOffice.png`, `BLDG_K4_DispatchPerch.png` |
| Shipping renderer / voice / human timing | UNTESTED | Requires production review and Phase 10 integration |
