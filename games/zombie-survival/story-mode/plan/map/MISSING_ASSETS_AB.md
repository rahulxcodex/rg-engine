# Second Bell · Missing & Incomplete Assets Audit — Master Map, District A–L

Verified directly against repository files, Git LFS pointers, Blender scripts, GLB manifests, and scorecards in `rg-engine` (branch `main`, audited through commit `6278e19`, incorporating Phase 12–14, extended for Districts I–L in Phase 15).

**Zero-placeholder policy:** Assets marked **`CATALOG FALLBACK`**, **`EXTERIOR ONLY`**, **`NOT CREATED`**, or **`LFS PTR (UNPULLED)`** are **not** replaced with fake box buildings or dummy props. Uncreated hero landmarks/outposts/homes appear only as non-renderable Empty locators until authored in Blender.

> [!NOTE]
> **Generated & Removed from This List (Districts A & B + Shared Valley):**
> All previously missing District A, District B, A/B Equipment, Shared Karst Valley, `P10` split props, and 4 VFX flipbook/mask assets (**52 GLBs + 4 VFX textures = 56 assets**, `848,500` tris, `396.32 MiB` GLB footprint) have been **generated** in [`blender/exports/phase12_ab_assets/`](../../../../../blender/exports/phase12_ab_assets/) and audited in [`PHASE12_AB_AUDIT_SCORECARD.md`](../../../../../blender/exports/phase12_ab_assets/PHASE12_AB_AUDIT_SCORECARD.md) / [`phase12_ab_assets_manifest.json`](../../../../../blender/manifests/phase12_ab_assets_manifest.json), and previously verified `REAL GLB` entries (`IC18`, `IC57`, `P8_Tree_ScotsPine_Hero`, `P8_Tree_Birch`, `P8_Karst_Rocks`, `ANIM_ValleyDeer_B04`, `ANIM_CarrionCrow`, A/B infected/boss/vehicles/cast) have been removed from the active missing lists below.
>
> **Quality caveat:** In Phase 12's strict 2-iteration visual audit (`PASS >= 8.2 / 10.0`, mean `4.41 → 6.09`), **3 / 56** passed (`IC43_Sling`, `P10_SPLIT_A2_BrassGrille_Present`, `VFX_SoundPulse_Square_vs_Round`). The remaining **53 / 56** exist as valid `glTF` v2 / PNG assets marked `FINAL` and are **not** missing, and the original scores predate the Crown Mine rebuild.
>
> The [Crown Mine rebuild](../../../../../blender/scripts/phase11_map/CROWN_MINE.md) grounds the stripped hatchbacks, restores the hind rig and repairs the mesh, and reduces embedded texture sizes across 38 GLBs. The estimated decoded footprint assumes RGBA8 and excludes mipmaps and sharing. The visual scores above have not been reassessed.
>
> **Generated in Phase 13 (Districts C, D & E + VFX/Shaders — VERIFIED & REMOVED):**
> All **52** District C/D/E GLBs (`14` C + `16` D + `17` E + `5` Equipment `IC31`/`IC32`/`IC36`/`IC51`/`IC53`, `187.99 MiB` on disk, `over_limit_images = 0`), **5** `1024×1024` 4×4 VFX flipbooks, and **4** WGSL shaders (`grass_bend.wgsl`, `snowdrift.wgsl`, `vfx_particles.wgsl`, `water_cde.wgsl`) were **verified on disk** in [`blender/exports/phase13_cde_assets/`](../../../../../blender/exports/phase13_cde_assets/) via `check_cde_exports.py --include-equipment` and audited across **2 iterations** via `cde_asset_auditor` (**mean `6.75 → 7.97 / 10.0`**, **19/61 PASS** `>= 8.2`, WGSL **4/4**, VFX **4/5**) in [`PHASE13_CDE_AUDIT_SCORECARD.md`](../../../../../blender/exports/phase13_cde_assets/PHASE13_CDE_AUDIT_SCORECARD.md) / [`phase13_cde_assets_manifest.json`](../../../../../blender/manifests/phase13_cde_assets_manifest.json). All previously listed District C, D & E asset tables have been removed below.
>
> **Generated in Phase 14 (Districts F, G & H + Equipment + IC63 Icon + VFX/Shaders):**
> All **55** District F/G/H GLBs (`15` F + `15` G + `16` H + `9` Equipment `IC40`/`IC41`/`IC42`/`IC48`/`IC50`/`IC55`/`IC58`/`IC62`/`IC63`, `43.52 MiB` on disk, `over_limit_images = 0`), **1** `IC63_Kiln_Bell_K4_icon_512_matte.png` (`512×512`, `32.18 KB`), **5** seamless halo-free `1024×1024` 4×4 VFX flipbooks, and **4** WGSL shaders (`steam_curtain.wgsl`, `puddle_reflection.wgsl`, `foundry_slag.wgsl`, `fgh_lighting_signals.wgsl`) have been generated in [`blender/exports/phase14_fgh_assets/`](../../../../../blender/exports/phase14_fgh_assets/) and audited across **2 iterations** via single subagent `fgh_asset_auditor` (**mean `5.33 → 8.31 / 10.0`**, **+2.98**, **6/8 categories PASS** `>= 8.2`: WGSL **9.0**, Icon **8.5**, VFX **8.4**, G **8.3**, F **8.2**, Homes **8.2**, H **8.0**, Equipment **7.9**) in [`PHASE14_FGH_AUDIT_SCORECARD.md`](../../../../../blender/exports/phase14_fgh_assets/PHASE14_FGH_AUDIT_SCORECARD.md) / [`phase14_fgh_assets_manifest.json`](../../../../../blender/manifests/phase14_fgh_assets_manifest.json). All **Section 5** Git LFS GLBs were also fetched and verified.
>
> **Generated in Phase 15 (Districts I, J, K & L + New-Only Equipment + VFX/Shaders):**
> All **79** new District I/J/K/L 3D GLBs (`7` I + `11` J + `13` K + `13` L + `19` Homes `I01`/`J01–J06`/`K01–K06`/`L01–L06` + `16` new-only Equipment `IC08`/`IC09`/`IC19`/`IC20`/`IC21`/`IC23`/`IC24`/`IC28`/`IC29`/`IC30`/`IC33`/`IC38`/`IC39`/`IC44`/`IC46`/`IC49`, `67.40 MiB` on disk, **`0` grounding flags**, **`79/79` textured PBR**, **`0` non-manifold edges**, **`0` bad UVs**, **`over_limit_images = 0`**; pre-existing `phase07_buildings/ART09..ART18`, `phase03/P3_*`, `phase04/P4_*`, `phase08_nature/*`, `second_bell_phase1/ic61` & `ic65`, and LFS `p5_*`/`p6_*` reused directly without duplication), **6** seamless halo-free `1024×1024` 4×4 VFX flipbooks, **4** WGSL shaders (`tide_water_ijkl.wgsl`, `rain_register_ink.wgsl`, `rail_signal_lights.wgsl`, `flour_frost_haze.wgsl`, both `smoothstep` UB bugs fixed), and the **1,600-tile `0.000000 m`-seam IJKL master scene** (`56,469` linked scatter instances, `20 BLDG`, `24 HOME`, `44 VEH`, `0` placeholders) have been generated in [`blender/exports/phase15_ijkl_assets/`](../../../../../blender/exports/phase15_ijkl_assets/) and audited across **2 iterations** by single sub-agent `ijkl_asset_auditor` (**`7.7 → 8.8 / 10.0`**, **8/9 categories PASS**, see [`PHASE15_IJKL_AUDIT_SCORECARD.md`](../../../../../blender/exports/phase15_ijkl_assets/PHASE15_IJKL_AUDIT_SCORECARD.md)).

---

## Status Legend

| Status | Meaning |
| --- | --- |
| **`REAL GLB`** | Binary `.glb` (`glTF` header) verified and tracked on GitHub / Git LFS. |
| **`EXTERIOR ONLY`** | Dedicated sculpted mesh exists, but lacks walkable interior, doors/collision, or interactive props. |
| **`CATALOG FALLBACK`** | Only a generic randomized box-with-windows fallback exists in [`build_50plus_buildings_catalog.py`](../../../../../blender/scripts/phase07_buildings/build_50plus_buildings_catalog.py) (lines 524–571). Must be authored in Blender before production sign-off. |
| **`NOT CREATED`** | No dedicated `.blend`, `.glb`, or generator function exists anywhere in the repository. |
| **`LFS PTR (UNPULLED)`** | Exists in Git LFS on remote, currently a ~132-byte pointer in local checkouts until `git lfs pull -I ...` is run. |
| **`ENGINE MISSING`** | Requires runtime/engine code outside Blender (physics, shaders, AI, audio occlusion). |

---

## 1. District A · Crown Mine — Missing Assets

**None remaining.** All 11 previously listed items (`A1`–`A5`, `A01`–`A06` homes, `S17`, `S18`, `R06`, `B04` arena rig, and `A2`/`A3` stripped `ART10` hatchbacks) have been generated in [`blender/exports/phase12_ab_assets/`](../../../../../blender/exports/phase12_ab_assets/) (`district_a/`, `homes/`, `vehicles_wildlife/`) and removed from this list.

---

## 2. District B · Pine Line — Missing Assets

**None remaining.** All 15 previously listed items (`B1`–`B5`, `B01`–`B06` homes, `S19`, `S20`, `ForkedPine_B3`, `DeadSnag`/`R09`, chair-line pylons & chairs, `B2`/`B3` stripped `ART10` hatchbacks, `B4` fallen tower, `ANIM_ValleyDeer_B04_Hind`, and `PROP_AB_StoryProps_Kit`) have been generated in [`blender/exports/phase12_ab_assets/`](../../../../../blender/exports/phase12_ab_assets/) (`district_b/`, `homes/`, `vehicles_wildlife/`) and removed from this list.

---

## 3. Equipment & Weapon Assets (Districts A & B) — Missing Assets

**None remaining.** `IC18` and `IC57` already existed as `REAL GLB`s; `IC22`, `IC37`, `IC43` (`PASS`), `IC45`, `IC47`, and `IC64` have been generated in [`blender/exports/phase12_ab_assets/equipment/`](../../../../../blender/exports/phase12_ab_assets/equipment/) and removed from this list.

---

## 4. Shared Karst Valley Environment & Prop Kits — Missing Assets

**None remaining.** `P8_Tree_ScotsPine_Hero`, `P8_Tree_Birch`, `P8_Karst_Rocks`, `ANIM_ValleyDeer_B04`, and `ANIM_CarrionCrow` already existed as `REAL GLB`s; `P8_Vegetation_Cards`, `P8_RoadModules`, `P8_Wayfinding_Signs_Markers`, `P10_PA_Outdoor_Horn_Mast_Plinth`, and the 4 `P10_SPLIT_*` standalone props (`P10_SPLIT_A2_BrassGrille_Present` `PASS`) have been generated in [`blender/exports/phase12_ab_assets/`](../../../../../blender/exports/phase12_ab_assets/) (`shared_valley/`, `p10_split/`) and removed from this list.

---

## 5. Remaining Unpulled Git LFS Assets (`LFS PTR (UNPULLED)`)

**None remaining.** All previously unpulled Git LFS GLBs have been **fetched and verified on disk** via `git lfs pull`:
- **Infected & Bosses:** `p5_inf03_breaker.glb` (20M), `p5_boss_b01_conductor.glb` (23M), `p5_boss_b02_netmother.glb` (22M), `p5_boss_b07_coupled.glb` (31M), `p5_boss_b10_waxkeeper.glb` (28M)
- **Vehicles/Transport:** `p6_art21_grounded_tug.glb` (28M), `p6_art21_pontoon_mooring.glb` (12M), `p6_art21_rail_coach.glb` (10M), `p6_art21_rail_crossing_signals.glb` (9.9M), `p6_art21_rail_service_cart.glb` (20M), `p6_art21_rowable_skiff.glb` (22M)
- **Weapons/Hands/Library/VFX:** `art01_fps_arms_rigged.glb` (12M), `art16_prybar.glb` (15M), `art17_ammo_box.glb` (12M), `art17_flare_pistol_rigged.glb` (3.1M), `FPSArms_V1_OliveField.glb` (12M), `FPSArms_V2_Mechanic.glb` (12M), `FPSArms_V3_Climber.glb` (12M), `FPSArms_V4_QuarryLeather.glb` (9.0M), `P1_Materials_Library.glb` (72M), `P9_Swimming_Rig.glb` (15M), `P9_VFX_Flipbooks.glb` (8.5M)
- **Blender toolchain note:** District A/B, C/D/E, and F/G/H map scenes & asset batches were built using **Blender 4.0.2** (Ubuntu 24.04 apt package), whereas `ASSET_AUDIT_LEDGER.md` standardizes on **Blender 5.2.6 LTS** for layered-Action animated masters.

---

## 6. Audio, VFX & Engine Systems Not Yet Complete

### Audio (Verified in `games/zombie-survival/story-mode/assets/audio/second-bell/`)
- **Still pending production:** **All `1,454 / 1,454` rows in `manifest.tsv` carry `approval: pending`** (including ambience beds, boss/encounter SFX, and Piper TTS voice takes), plus runtime 3D spatialization & double-glass acoustic occlusion filter at `B3`.

### VFX & Shaders
- **Generated & audited (removed as missing shader/texture assets):**
  - Phase 12 (A/B): 4 flipbooks/masks in `blender/exports/phase12_ab_assets/vfx_textures/`
  - Phase 13 (C/D/E): 5 `1024×1024` 4×4 flipbooks + 4 WGSL shaders (`grass_bend.wgsl`, `snowdrift.wgsl`, `vfx_particles.wgsl`, `water_cde.wgsl`)
  - Phase 14 (F/G/H): 5 seamless halo-free `1024×1024` 4×4 flipbooks + 4 WGSL shaders (`steam_curtain.wgsl`, `puddle_reflection.wgsl`, `foundry_slag.wgsl`, `fgh_lighting_signals.wgsl`)
- **Engine integration pending (`ENGINE MISSING`):** Wire runtime particle emitters & uniform buffers to drive all flipbook/shader pipelines in `rg-render`.

### Engine Runtime Systems (**`ENGINE MISSING`** — tracked with `valley_bridge.rs`)
- Wheeled vehicle suspension & driving physics on `rg_physics::Dynamics`
- Moving 65 m freight lift & separate descending cage (`A2 ↔ A3`) and chair-line deck (`B1 ↔ B2`)
- `B04 The Rigger` 3-phase combat state machine, hook-pin damage (180), sweeping chain & safety catch
- `B3` destructible double-glass acoustic boundary tied to `M22` gate (data-level gate implemented in `districts_ab::b3_acoustic_state`; live glass physics & audio filter still pending)
- `B4` turntable horn rotation & deterministic crowd redirection into limestone bowl (persisted across reload)
- Buoyancy / swimming physics, native desktop streaming renderer for full 8 × 6 km `32 × 24` cells
- Acceptance walk enforcement in 3D renderer (zero-side-story vs full-certificate routes, 78 bidirectional links, 72-person departure accounting)

---

## 7. Recommended Next Blender Authoring Order (Highest Impact First)

**All Districts A–H missing 3D GLBs, icons, VFX flipbooks, and WGSL shaders are now generated.** Optional non-blocking polish passes remain:
1. Optional Phase 12 AAA polish pass on `FINAL` (< 8.2/10) District A/B assets.
2. Optional Phase 13 polish (`HOME_C/D/E` gable infill, `BLDG_D4` bench spacing, `BLDG_E2` plinth contrast).
3. Optional Phase 14 polish (`IC40`/`IC41`/`IC42`/`IC50` PBR maps, `IC62` rivets/picatinny notches, `R04`/`S10` label decals, `B06` catwalk/valve detail).

---

## 8. Districts C, D & E — Generated & Verified

**None remaining.** All **52** District C, D & E 3D GLBs (`14` C + `16` D + `17` E + `5` Equipment `IC31`/`IC32`/`IC36`/`IC51`/`IC53`), **5** `1024×1024` 4×4 VFX flipbooks (`VFX_Lake_Shore_Ripples_4x4`, `VFX_Dam_Spillway_Mist_4x4`, `VFX_Choir_Warning_Pulse_4x4`, `VFX_Chalk_Dust_Cloud_4x4`, `VFX_Sump_Water_Bands_4x4`), and **4** WGSL shaders (`grass_bend.wgsl`, `snowdrift.wgsl`, `vfx_particles.wgsl`, `water_cde.wgsl`) have been **generated in [`blender/exports/phase13_cde_assets/`](../../../../../blender/exports/phase13_cde_assets/), verified on disk (`187.99 MiB`, `over_limit_images = 0`), and removed from this missing list**.

### Remaining Engine Runtime Integration Only (Districts C, D & E)
- **Independent C3 pool drain plane & B05 state machine** (separate `pool_level_m` vs `152 m` Lake Vela datum, 1.5 s whistle telegraph, 3 × 75 dmg anchor floats, lane divider drop)
- **M24 spill warning flood-line swap**, **M36 three-groups-of-eight escort staging**, **M37 C4 ballast-only test car physics**, **B08 Choir state machine**, and **B09 White Dog & E4 sump water-band drain**

---

## 9. Districts F, G & H — Generated & Audited (Phase 14)

**None remaining for 3D GLBs, icons, VFX flipbooks, or WGSL shaders.** All **55** District F, G & H 3D GLBs (`15` F + `15` G + `16` H + `9` Equipment `IC40`/`IC41`/`IC42`/`IC48`/`IC50`/`IC55`/`IC58`/`IC62`/`IC63`, `43.52 MiB` on disk, `over_limit_images = 0`), **`IC63_Kiln_Bell_K4_icon_512_matte.png`**, **5** seamless halo-free `1024×1024` 4×4 VFX flipbooks (`VFX_Bath_Steam_Curtain_4x4`, `VFX_Coolant_Steam_Sheet_4x4`, `VFX_Slag_Ember_Glow_4x4`, `VFX_Phone_Ring_Pulse_4x4`, `VFX_Paper_Ash_Float_4x4`), and **4** WGSL shaders (`steam_curtain.wgsl`, `puddle_reflection.wgsl`, `foundry_slag.wgsl`, `fgh_lighting_signals.wgsl`) have been **generated in [`blender/exports/phase14_fgh_assets/`](../../../../../blender/exports/phase14_fgh_assets/) and audited across 2 iterations via `fgh_asset_auditor` (`5.33 → 8.31 / 10.0`, `6/8` categories PASS)** and removed from this missing list.

### Remaining Engine Runtime Integration Only (Districts F, G & H)
- **`B03` The Usher state machine & `M16` `NAMES` choice** (1.0 s cane-dash telegraph, live mic relocation, curtain drop lock while `seat_occupied == true`, 2 × 100 dmg rope buckles)
- **`F3` dynamic steam curtain venting & folding walls (`M30`)** + `CHAIR` departure-card state
- **`G1` sill-aligned exchange lift cage & `G2` 3-line patch board** (`S11` 6-bell isolation, `M29` party-line receiver interception & `TAG` evidence handoff)
- **`B06` The Apron state machine & `M27` `CREW` brake logic** (1.7 s orange sweep reflection, coolant curtain steam hiding body, twin bay closure, 260 dmg rivet clusters, moving crane post-`M28`)
- **`H2` reversible press roller / inspection drum (`M13` / `R04`)** & **`H4` alternating warehouse row lighting voltage drop (`M26`)** driving `INF10` Shadow movement

---

## 10. Districts I, J, K & L — Generated & Audited (Phase 15)

**None remaining for 3D GLBs, VFX flipbooks, or WGSL shaders.** All **79** new District I, J, K & L 3D GLBs (`7` I + `11` J + `13` K + `13` L + `19` Homes `I01`/`J01–J06`/`K01–K06`/`L01–L06` + `16` new-only Equipment `IC08`/`IC09`/`IC19`/`IC20`/`IC21`/`IC23`/`IC24`/`IC28`/`IC29`/`IC30`/`IC33`/`IC38`/`IC39`/`IC44`/`IC46`/`IC49`, `53.18 MiB` on disk, `0` non-manifold edges, `0` bad UVs, `over_limit_images = 0`), **6** seamless halo-free `1024×1024` 4×4 VFX flipbooks (`VFX_Flour_Haze_Drift_4x4`, `VFX_Cold_Store_Frost_4x4`, `VFX_Rail_Sparks_Steam_4x4`, `VFX_Reed_Wake_Ripples_4x4`, `VFX_Tide_Bubbles_Wader_4x4`, `VFX_Wax_Seal_Ember_4x4`), **4** WGSL shaders (`tide_water_ijkl.wgsl`, `rain_register_ink.wgsl`, `rail_signal_lights.wgsl`, `flour_frost_haze.wgsl`), and the **1,600-tile `0.000000 m`-seam IJKL master `.blend`** have been verified on disk (see [`PHASE15_IJKL_AUDIT_SCORECARD.md`](../../../../../blender/exports/phase15_ijkl_assets/PHASE15_IJKL_AUDIT_SCORECARD.md)).

### New Missing Items Unique to Districts I, J, K & L *(not previously listed in A–H)*

#### Audio (Unique to I–L / `Missing-Assets-and-Audio.md`)
- **7 confirmed missing `B061` Lev breath takes** in `assets/audio/second-bell/missing.tsv`: `breath_brisk` (5 s), `breath_exhausted` (6 s), `pain_breath` (3 s), `cold` (4 s), `cough` (3 s), `dive` (3 s), `surface` (4 s) — required for I–L exertion, exposure, and Reed Port water transitions.
- **Unrecorded supplemental dialogue scripts** in `district-dialogue.js` for **`K4`** (Bo's fifth-stamp practice-card joke) and **`L1`** (Ota's shortest-crossing rowing joke).

#### Engine Runtime Systems (`ENGINE MISSING` — New to I, J, K & L Only)
- **District I (`I1–I3`):** opening 5×4 m dispatch booth roof-state toggle (clean vs punctured) & 2-light / dust-card state; `M01B` `R01` wristband pickup & pharmacy duplicate-prevention guard; `Two taps` timing minigame (3 wins before 2 misses); `I2` dead battery click & 5-second quiet pad paper-helicopter drop; `I3` `S01` retreating frost animation & embroidered-hem drum secret wheel.
- **District J (`J1–J4`):** `M04` `POWER` choice live window-lighting swap (Clinic vs Market); `J1` `72-meal / 48-seat` ledger & hinged display loaf weighing secret; `J2` `R02` wind-stop ringing gutter elbow & bottle-bin `0 → 1` scorecard joke; `J3` cold-store freezer bait loop & dual hand-release door lock; `J4` removable attic plank & `S04` wet census-sheet ink-bleed / vent-rack drying (`rain_register_ink.wgsl`); `M31` bedding-cart stall bypass & `M33` blackout lantern guidance.
- **District K (`K1–K4`):** moving coach state machine (`M08` departure vs `M32` trial train vs stranded second coach beyond washout; strict `48-seat` invariant); **`B01` The Conductor** 3-phase boss machine (`1.6 s` lantern telegraph, striped baggage stop shoulder dislodgement, safe under-platform crawl, `240` harness dmg or cage shut); **`B07` The Coupled** 3-phase boss machine (`1.2 s` cable telegraph, centerline safe crossing, freight hook catch or `140` dmg per shackle, `M27` `CREW` extra runners); `K3` 5-state stamp & dotted spur carousel secret; `K4` 3×3 `Short line` track board minigame & Bo 5-stamp joke; `M05D` brass shift token handoff (`K1 → A2 → M36`) & `S05`/`S06` governor/flag silhouettes.
- **District L (`L1–L4`):** connected 4-mooring tide controller (`L1–L4` shared `level_m` driving `tide_water_ijkl.wgsl`, `M11`/`M12` low mud exposure `≤ -1.2 m`, high catwalk restore on reload, `M12` `L4–H1` bridge even if `S08` deferred); **`B02` Net Mother** 3-phase boss machine (`1.3 s` upward sweep telegraph, bubble trail, 2 mooring handles, 2 × `90` dmg float knots or cut net, `15` HP missed-grapple ladder recovery); **`B10` The Wax Keeper** 3-phase boss machine (`1.4 s` red-sleeve stamp telegraph, blank docket tray, mast parcel trolley, office lock or `160` dmg stamp board, `S08` `WITNESS` seal transfer); `L1` skiff oar-wake & row-in-place joke; `L2` `Float test` 2-gate/3-float tide puzzle; `L3` `R03` compass-drawer reflection; `L4` yellow-tooth tide clock mural dial secret.

