# A name on the wall

Phase 4 (`M13`–`M16`, `S09`–`S14`, `R04`, `B03`) covers East Works paper mill (`H1`–`H2`), exchange routing (`H3`–`G1`–`G2`), shelter hotel & 49th tag (`G2`–`F1`–`F2`), and the public hearing (`F2`–`F4`). It uses the deterministic 60 Hz mission runner (`MissionHost`), the persisted `CampaignSaveData.phase4` field state under save schema v2, and live Karst Valley props via `phase4-5-staging.js`. Use **L** to cycle available side stories (`S09`–`S14`) and the main route, **E** for the primary action, and **Q** for the alternate path or deferral.

| Mission | Entry and landmarks | Commit and recovery |
| --- | --- | --- |
| M13 · Paper mill | `H1` convoy lamp socket, spoiled forms, `H2` press wheel & `R04` inspection drum, clean strip | Stopping rollers cuts drum noise (`pressRollerNoise`). `R04` awards 1 facet and unlocks carbon copies. Jammed press yields a readable negative. |
| M14 · Call waiting | `H3` overhead trunk cable, `G1` Min access or umbrella lift reroute, `G2` Mill/Exchange/Ridge patch, Ana live call | Alternate lift route stores Min’s umbrella. Dropped call resumes from stored exchange spool. Remote PA routing granted after check phrase. |
| M15 · Forty-eight hooks | `F1` hotel lobby, key-to-ledger matching, dumbwaiter or dining room tag crate, `F2` 49th tag | Dining room stop issues a confiscation receipt proving the same point. Public seat board unlocks. |
| M16 · Public hearing | `F4` chair sight lines, both manifests over loop, `B03` The Usher, bent tray show/conceal, Ana’s W01–W24 roll, `NAMES` | `B03` obeys the common boss contract (per-phase checkpoint, attempt-2 tell diagram, attempt-3 slower telegraphs, practice copy grants no supplies). `NAMES` persists Publish (`A`) or Seal (`B`). |

## Side stories and certificates

| Side | Giver · Opens → Target | Outcomes & notes |
| --- | --- | --- |
| S09 · Copper saints | Bela · `M13` → `M28` | `A`: Rebuild cable return (**LINE** certificate). `B`: Restore casting crane. Favor: Ridge. |
| S10 · Night wages | Vik · `M13` → `M27` | `A`: Return wages (lit path). `B`: Thermal coats. Favor: Ridge. |
| S11 · The wrong number | Min · `M14` → `M29` | `A`: Party line. `B`: Private latch. Favor: Rail. |
| S12 · A wall between us | Eda · `M14` → `M30` | `A`: Reunite tenants. `B`: Split loft. Favor: Rail. |
| S13 · All rise | Sal · `M15` → `M16` | `A`: Loop control clerk. `B`: Side aisle usher. Late turn-in preserves `LateTurnIn(A/B)`. Favor: Rail. |
| S14 · Stamp duty | Pavel · `M16` → `M30` | `A`: Sworn declaration (**WITNESS** certificate). `B`: Seal to families. Favor: Rail. |

## Deliverables status

- **DONE:** `src/phase4/mod.rs`, `phase4-stops.json`, `phase4-jobs.json`, `phase4-5-field.js`, `phase4-5-staging.js`, `tests/phase4_campaign.rs`, `qa/phase4-5-field.mjs`, `MissionHost::load_registered("M13".."M16")`, `Clinic::phase4_action` / `phase4_job` / `boss_fail_hint`, `CampaignSaveData.phase4` schema v2 persistence, and `valley.js` live `L`/`E`/`Q` controls.
- **DONE:** Blender 4.0.2 GLB visual inspection of `p5_boss_b03_usher.glb` (97,944 tris, 53 bones, 15 clips, 26 textures), `p5_inf06_listener.glb` (39,208 tris, 53 bones, 11 clips, 14 textures), `PROP_F_B03_Hearing_Hall_Arena_Rig.glb` (grounded `z = 0.0`), `PROP_H_R04_Inspection_Drum.glb` (grounded `z = 0.0`), `PROP_H_S09_Copper_Saints.glb` (grounded `z = 0.0`), `PROP_F_S14_Stamp_Duty.glb` (grounded `z = 0.0`), `BLDG_H2_Paper_press.glb`, and `BLDG_F4_Hearing_hall.glb`.
- **PLACEHOLDER:** `BLDG_H2_Paper_press.glb` is currently an exterior massing shell (`2,068 tris`, dark concrete bands, flat roof) without window openings or signage; `phase4-5-staging.js` uses procedural setpiece geometry for live animated drums, switchboard lamps, stage rail/rope, and memorial board until hero prop streaming replaces them.
- **NOT DONE:** Final voice recordings, facial/lip-sync animation capture, shipping GPU lighting/performance certification, and downstream Act 3–5 scene payoffs (`M27`–`M40`).

## Candidate review

Linux cloud, Blender 4.0.2, Git LFS 3.4.1. Debug WebAssembly SHA-256 `573f6a9174e7abb69f5b776a6de2301402438ae3c0ec5bc578c66eed4c7a7fbf`.

| Check | Result | Evidence |
| --- | --- | --- |
| Formatting, clippy (`-D warnings`), Rust tests | PASS | `cargo fmt --all`, `cargo clippy --locked -p second-bell --all-targets -- -D warnings`, `cargo test --locked -p rg-abilities -p second-bell` |
| Main & alternate routes, `R04`, `B03` contract, `S09`–`S14` outcomes, Karst Valley collisions | PASS | `node qa/phase4-5-field.mjs` after nudging `S10-2`, `S11-2`, `S13-0` clear of building walls |
| Blender 4.0.2 visual renders | PASS | Rendered at 64 samples Workbench studio cavity+shadows and visually inspected (`B03_Usher.png`, `INF06_Listener.png`, `PROP_F_B03_Arena.png`, `BLDG_H2_PaperPress.png`, `BLDG_F4_HearingHall.png`) |
| Shipping renderer / voice / human timing | UNTESTED | Requires production review and later-phase integration |
