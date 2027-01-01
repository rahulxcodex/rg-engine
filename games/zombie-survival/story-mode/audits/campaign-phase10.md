# Wait for an answer

Phase 10 (`M37`–`M40`, `B08` The Choir, Certificate Board, protected `M38` return save, all three departures, and the shared 60-second clinic ending) completes the 40-mission / 160-beat *Second Bell* campaign plan. It uses the deterministic 60 Hz mission runner (`MissionHost`), persisted `CampaignSaveData.phase10` and separate `protected_m38_return` bytes under save schema v2, live Karst Valley props via `phase10-staging.js`, and live `E`/`Q` + departure board controls in `valley.js`.

| Mission | Entry and landmarks | Commit and recovery |
| --- | --- | --- |
| M37 · The other shore | `C4` upper cable landing, ballast water drums (`S22`), manual fallback descent (`train` vs `ridge`), `D1` certificate board | Evaluates all 8 `LINE`/`BRAKE`/`WITNESS` combinations (`H2`/`B2`, `K1`/`E2`, `L3`/`F3`). Duplicate awards add 10 trade tickets without doubling capacity. Strikes through spent sources and replaces both-spent hints with Rafi’s ridge fallback. Failed ballast test grants a spare drum repeat. Opens staging transfers. |
| M38 · Last requests | `D1` elected authority (`CHAIR`/`NAMES`), `D3` valve hall (white public vs repainted service line), speaker order answers, `D4` muster plan & protected return | Consumes `S01`–`S24`, late turn-ins, and collected fragments (`R01`–`R09`). Lists missing-cert props (loose plug, cracked governor, empty chair; all three click off Inez’s desk lamp). `Q` ("Keep searching") leaves the valley open indefinitely; `E` ("Begin the relay crossing") saves the permanent protected `M38` return snapshot before mutating state and locks `M39` only. |
| M39 · The voice of Karst | `D4` looping master & bowl-call pause (`M35` diversion), `D2` `B08` The Choir (`S23`/`S24`/`CHAIR`), `D1` hand disconnect & Ana’s two taps | `B08` enforces the common boss contract (attempt-2 tell diagram, attempt-3 slower telegraphs, practice copy yields zero supplies, missed timing never resets prior gates, high walkway viable without ammo). Lost bell line falls back to Mira’s two semaphore panels. Commits the quiet valley and clears the train signal. |
| M40 · Count them out | `D1` departure chalkboard, `K2` stamp board (`TheList`, `TheSwap`, `SecondBell`), personal errand, `I1` 60-second memorial & human two-tap reply | Never offers a phantom fourth departure; `SecondBell` requires `LINE`+`BRAKE`+`WITNESS`. Counts `48 + 24 = 72` unique people once (never adding 12 relay operators or Lev). Cancelling before stamp has zero consequence. Saves `EndingAlbum` separately from the protected `M38` return save. Sliver stays quiet (`auto_gestures_disabled`); both `tap_twice` and `wait_for_inez` yield a human two-tap reply. |

## Engineering Phases 10–12 verification

The separate 12-phase engineering/release-readiness track (`src/systems/ui_a11y_p10.rs`, `ui-a11y-p10.js`, `src/systems/platform_p11.rs`, `tests/release_p12.rs`) was re-verified alongside the campaign finale:

- `ui_a11y_p10`: **11/11 PASS** (menu overwrite guard, priority HUD collapse, ID-stable inventory sort, map transform/fog, 15 s settings rollback, 60 s pause gating, monotonic loading, 50 occluded prompts, damage quadrants, controller deadzone, WCAG contrast & text expansion).
- `platform_p11`: **7/7 PASS** (draw sorting, LOD hysteresis, room/frustum culling, memory residency, streaming, budgets, 100 atomic save round trips & corruption fallback, stability/scalability parity).
- `release_p12`: **5/5 PASS** (muted/unmuted replay parity, 30 cross-system interruptions, 100 recovery round trips, reduced-motion/a11y parity, 50/100 infected stress churn).
- `qa/phase09_12.test.mjs` & `qa/validate_ledger.mjs`: **8/8 PASS**, **145/145 ledger records valid** (honestly kept `UNVERIFIED` pending external hardware benchmarks & human blind reviews).

*(Note: `Second-Bell-Campaign.md` ends at Phase 10 / `M40` — all 40 campaign missions and 160 beats are complete. Phases 11 and 12 exist only in the separate engineering/release-readiness track above.)*

## Deliverables status

- **DONE:** `src/phase10/mod.rs`, `phase10-stops.json`, `phase10-field.js`, `phase10-staging.js`, `tests/phase10_campaign.rs`, `qa/phase10-field.mjs`, `qa/inspect_phase10_blender.py`, `MissionHost::load_registered("M37".."M40")`, `Clinic::phase10_action` / `phase10_select_departure` / `phase10_cancel_departure` / `phase10_certificate_board` / `phase10_muster_plan` / `phase10_protected_return` / `phase10_ending_album` / `boss_fail_hint("B08")`, `CampaignSaveData.phase10` + `protected_m38_return`, `stage-desktop.sh` bundling, and live `valley.js` controls + `valley-render.js` prop staging.
- **FIXED & VISUALLY VERIFIED (Blender 4.0.2):** `blender/exports/phase15_ijkl_assets/district_k/BLDG_K2_Coach_shed.glb` — fixed roof pitch/height (`pitch_y=0.054`, `z=7.02`) in `build_district_k.py` so steel portal crossbeams no longer poke through the corrugated roof; re-exported with all 16/16 textures (`2.15 MB`, `7,672 tris`, grounded `z = 0.0`) and visually confirmed clean in Workbench render.
- **DONE (Blender 4.0.2 visual audit of all 18 Phase 10 GLBs):** Clean hero/production renders verified for `B08_Choir` (`91,652 tris`, 24 textures, 4 actions), `ART09_I1_Clinic` (`31,012 tris`), `C4_SuspendedBasket` (`2,808 tris`), `P10_PA_System` (`9,644 tris`), `P10_PA_HornMast` (`3,544 tris`), and `HOME_D04_ValveWheelTable` (`1,320 tris`).
- **PLACEHOLDER:** `phase10-staging.js` uses procedural geometry for the ballast drums, certificate board, valve hall pipes, muster desk lamp, B08 animated bars/needle/shutters, 3-leaf departure board + spring clips, and quiet cup hook indicator.
- **NOT DONE (recorded honestly from visual audit):**
  - `phase13_cde_assets` re-export requires pulling `blender/assets_cc0` / `phase12` source textures (re-export without them dropped embedded texture counts); therefore the following Phase 10 geometry polish items remain documented without overwriting original textured GLBs:
    - `BLDG_C4_Cable_landing.glb`: vertical red load pointer has no hanger strut to the gantry beam.
    - `BLDG_D_Arrival_Hut_8Lamps.glb`: corrugated roof clips wall top creating an eave gap.
    - `BLDG_D2_Counterweight_hall.glb`: rear wall top pokes through corrugated roof ridge.
    - `BLDG_D3_Penstock_stairs.glb`: penstock pipes lack concrete saddle piers down to slab; corrugated panel lies flat.
    - `BLDG_D4_Master_relay_Interior.glb`: two yellow strips protrude through outer wall.
    - `BLDG_D5_Gauge_shed.glb`: fascia bars extend past roof posts; interior sheets overlap crates.
    - `PROP_D_B08_Choir_Gantry_Rig.glb`: blockout gantry with floating lever bar (hero `p5_boss_b08_choir.glb` is production-quality).
    - `PROP_C_S22_No_Ballast.glb`: curved red test rope floats above trolleys.
    - `PROP_D_S23_Red_Stripe.glb` / `PROP_D_S24_Spare_Voice.glb`: perpendicular grey wipe-mask panes / slight horn-shutter clip.
  - `p5_boss_b08_choir.glb` rig upgrade (3 bones, `bbox_min.z = -1.0` helper offset), final voice recordings, external hardware GPU benchmarks, and human blind reviews.

## Candidate review

Linux cloud, Blender 4.0.2, Git LFS 3.4.1, `wasm-bindgen 0.2.130`. Release WebAssembly SHA-256 `00a38cdcf63442569dc82d0ce9b20c7bed760f439d4b6c0312d3b79fc19f35b1`.

| Check | Result | Evidence |
| --- | --- | --- |
| Formatting, clippy (`-D warnings`), Rust tests (Phases 6–10 + P10–P12) | PASS | `cargo fmt --all`, `cargo clippy --locked -p second-bell --all-targets -- -D warnings`, `cargo test --locked -p second-bell --test phase6_campaign --test phase7_campaign --test phase8_campaign --test phase9_campaign --test phase10_campaign --test ui_a11y_p10 --test platform_p11 --test release_p12` (42/42) |
| Live WASM + Karst Valley field QA (Phases 6–10) | PASS | `node qa/phase6-7-field.mjs`, `node qa/phase8-9-field.mjs`, `node qa/phase10-field.mjs` |
| Node unit suite, ledger & renderer bundle | PASS | `npm test` (118/118), `node qa/validate_ledger.mjs` (145/145), `esbuild valley-render.js` (1.0 MB) |
| Blender 4.0.2 visual audit & K2 fix | PASS | Visually inspected all 18 Phase 10 GLBs + re-verified fixed `BLDG_K2_Coach_shed.glb` |
| Shipping renderer / voice / external hardware benchmarks | UNTESTED | Requires production review, external GPU rigs & human blind testing |
