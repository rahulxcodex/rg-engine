# Second Bell · Missing & Incomplete Assets Audit — Master Map, District A–H

Verified directly against repository files, Git LFS pointers, Blender scripts, GLB manifests, and scorecards in `rg-engine` (branch `main`, audited through commit `9e0e170`, incorporating Phase 12 commit `f05f9f8`, extended for Districts F–H).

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
