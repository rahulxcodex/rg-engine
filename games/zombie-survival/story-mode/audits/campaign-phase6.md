# Six missing seconds

Phase 6 (`M21`–`M24`, `S19`–`S22`, `R06`, `B05`) covers Ana’s ridge listening post (`A3`–`A4`–`B1`), the soundproofed forest radio studio & six-second cut (`B1`–`B3`), the high-water mark & infirmary cold-box shift (`B4`–`C1`–`C2`), and the drowned hotel + `B05` Bathers + `SPILL WARNING` (`C2`–`C3`–`C4`). It uses the deterministic 60 Hz mission runner (`MissionHost`), persisted `CampaignSaveData.phase6` state under save schema v2, live Karst Valley props via `phase6-7-staging.js`, and live `L`/`E`/`Q` controls in `valley.js`.

| Mission | Entry and landmarks | Commit and recovery |
| --- | --- | --- |
| M21 · Lunch for a ghost | `A3` meal tray, `A4` short-caster chair & `R06`, survey lens view, `B1` cable-station chair weight & lead-in tape | `R06` awards 1 facet (primary chalk roll or service cabin). Dropped box replaced by a fixed sandbag on the chair. Grants master spool. |
| M22 · Room tone | `B1`–`B3` escort Sal, trash carousel 3 cut strips, double-glass splice, Ana playback & `VOICE` | Both `VOICE: A` (public admission) and `VOICE: B` (private copy) restore the exact same pre-cut directive (`"Clear the square after a second bell from the far end."`). Broken glass falls back to the remote editing booth with captions. |
| M23 · The high-water mark | `B4` firebreak cable car, `C1` flood gauge shadows, `C2` infirmary cold boxes & valley flood overlay | Lower path flooded falls back to the dumbwaiter for both cold boxes. Unlocks flood overlays and shore descent. |
| M24 · A town underwater | `C3` third-floor lobby, broken balconies, `B05` The Bathers in drained pool, `C4` model town | `B05` obeys the common boss contract (per-phase checkpoint, attempt-2 tell diagram, attempt-3 slower telegraphs, practice copy yields no supplies). Model town reveals dam cable, grants descent gear, and advances storm board to `SpillWarning`. |

## Side stories and certificates

| Side | Giver · Opens → Target | Outcomes & notes |
| --- | --- | --- |
| S19 · Weather permitting | Deni · `M21` → `M35` | `A`: String cable circuit (**LINE** certificate; awards 10 duplicate tickets if `S09` already granted it). `B`: Light lookout tower. Favor: Ridge. |
| S20 · A minute of silence | Sal · `M22` → `M35` | `A`: Play the difference (marks false horn). `B`: Keep silence (hunters’ route). Favor: Ridge. |
| S21 · Vacancy | Eda · `M23` → `M36` | `A`: Reopen dry staff passage. `B`: Leave annex closed (luminous sheets). Favor: Dock. |
| S22 · No ballast | Rafi · `M24` → `M37` | `A`: Weighted luggage cases. `B`: Rollers under drums. Favor: Dock. |

## Deliverables status

- **DONE:** `src/phase6/mod.rs`, `phase6-stops.json`, `phase6-jobs.json`, `phase6-7-field.js`, `phase6-7-staging.js`, `tests/phase6_campaign.rs`, `qa/phase6-7-field.mjs`, `qa/inspect_phase67_blender.py`, `MissionHost::load_registered("M21".."M24")`, `Clinic::phase6_action` / `phase6_job` / `boss_fail_hint("B05")`, `CampaignSaveData.phase6` schema v2 persistence, and live `valley.js` `L`/`E`/`Q` controls + `valley-render.js` prop staging.
- **DONE:** Blender 4.0.2 GLB visual inspection (`64 samples` Workbench studio cavity+shadows) of `p5_boss_b05_bathers.glb` (139,918 tris, 4 bones, 4 actions, 40 textures), `PROP_A_R06_Short_Caster_Chair.glb` (grounded `z = 0.0005 m`, chalk ring, visible short caster & recess socket), `PROP_B_S19_Weather_Permitting.glb` (`z = 0.0`), `PROP_B_S20_Minute_Of_Silence.glb` (`z = 0.0`), `PROP_C_B05_Pool_Arena_Rig.glb` (`z = 0.0`, numbered lanes 1–4, floats, valves, lifeguard chair), `PROP_C_S21_Vacancy.glb` (`z = 0.0`), `PROP_C_S22_No_Ballast.glb` (`z = 0.0`, trolleys, balance scale, rope arc), `BLDG_A4_Listening_post.glb` (downhill cabin extends to `z = -3.7 m`), `BLDG_B3_Radio_studio.glb` (double-glass sound booth), and `BLDG_C3_Drowned_hotel.glb` (3-story hotel + flooded pool skirt `z = -0.8 m`).
- **PLACEHOLDER:** `phase6-7-staging.js` uses procedural setpiece geometry for spinning tape reels, red `ON AIR` lamp, lane indicator lights, and the model town until hero prop streaming replaces them.
- **NOT DONE:** Rig upgrade for `p5_boss_b05_bathers.glb` (currently 4 bones / 4 actions without independent per-swimmer rigs, distinct cap stripes, or `z = 0` ground origin; `bbox_min.z = -1.0 m`), final voice recordings & two-tape splice audio cut, shipping GPU lighting/performance certification, and downstream Act 4–5 payoffs (`M29`–`M40`).

## Candidate review

Linux cloud, Blender 4.0.2, Git LFS 3.4.1. Release WebAssembly SHA-256 `48c5f3945bf4df82f171f97b6087bed3da298b1d152e9f9593feba95e32c281d`.

| Check | Result | Evidence |
| --- | --- | --- |
| Formatting, clippy (`-D warnings`), full Rust tests | PASS | `cargo fmt --all`, `cargo clippy --locked -p second-bell --all-targets -- -D warnings`, `cargo test --locked -p rg-abilities -p second-bell` |
| Main & alternate routes, `VOICE` parity, `R06`, `SpillWarning`, `B05` contract, `S19`–`S22`, Karst Valley collisions | PASS | `node qa/phase6-7-field.mjs` |
| Node unit suite & renderer bundle | PASS | `npm test` (118/118), `esbuild valley-render.js` (1018.5 kb) |
| Blender 4.0.2 visual renders | PASS | Visually inspected `B05_Bathers.png`, `PROP_A_R06_Chair.png`, `PROP_C_B05_PoolArena.png`, `PROP_C_S22_Ballast.png`, `BLDG_A4_ListeningPost.png`, `BLDG_B3_RadioStudio.png`, `BLDG_C3_DrownedHotel.png` |
| Shipping renderer / voice / human timing | UNTESTED | Requires production review and later-phase integration |
