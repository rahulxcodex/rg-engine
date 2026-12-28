# DEADZONE / Second Bell — Master Blender Audit & Upgrade Ledger

**Branch:** `art/blender-audit-and-upgrade`  
**Toolchain installed & verified:**
- `Blender 5.2.6 LTS` (`/usr/local/bin/blender`, `/home/antigravity/blender-studio/blender/blender`)
- `git-lfs 3.4.1` (initialized)
- `ffmpeg 6.1.1`
- `blender-mcp 2.0.0` (system Python)
- `Pillow` (system + Blender Python) & `numpy` (`2.3.4` in Blender Python)
- **Colab MCP:** Not currently connected in this session (only `chrome-devtools-plugin` is active). All builds, bakes, and renders ran on CPU Cycles + OpenImageDenoise.

## Recorded Source-of-Truth Conflicts

| Conflict | Document A | Document B | Resolution |
| --- | --- | --- | --- |
| Blender version | `Second-Bell-AAA-9-Quality-Plan.md` references `Blender 4.3.2` | Existing `blender/masters/` `.blend` files and `validate_rig.py` use `Blender 5.2.6 LTS` (layered Actions API) | Installed **`Blender 5.2.6 LTS`** to stay compatible with existing repo masters and scripts. |
| Scope | `Second-Bell-AAA-9-Quality-Plan.md` spans game code, web app, audio, Rust, QA, and Blender (160 items) | User role rules restrict edits strictly to `blender/` (no game code, web app, or story docs) | Strictly editing only files under `blender/`. Engine/runtime items are tracked as **`NEEDS ENGINE`**. |
| Phase 2 weapons | `PHASE_1_2_PROGRESS.md` excluded weapons in one prior branch | `MASTER_PROMPT.md` includes AR rifle, 6 other guns, melee, fittings, ammo, and 4 FPS arms variants | Tracked honestly across all items below. |

## Phase 0 — Setup & Standards

| Item | Status | Evidence |
| --- | --- | --- |
| Toolchain (`Blender 5.2.6 LTS`, `git-lfs`, `ffmpeg`, `blender-mcp`, `Pillow`, `numpy`) | **PASS** | Verified via CLI |
| Art Bible (`blender/docs/ART_BIBLE.md`) | **PASS** | Palette, 4 HDRI looks, metric scale, bone names, glTF contract |
| Validation Suite (`validate_mesh`, `validate_textures`, `validate_rig`, `validate_export`) | **PASS** | `test_validators.py` negative exit test: **4/4 caught broken test file (`rc=1`)** |

## Phase 1 — Materials & Lighting

| Asset | Master `.blend` / GLB Export | Script Gate | Visual Gate (re-verified) | Status |
| --- | --- | --- | --- | --- |
| `P1_Materials_And_Lighting` (32 PBR mats, 4 HDRI looks, 6 tiled planes) | `masters/phase01_materials/P1_Materials_And_Lighting.blend` / `exports/phase01_materials/P1_Materials_Library.glb` (73.6 MB, 63 imgs, 49,548 tris) | `mesh/tex/exp`: **PASS** (0 err) | `contact_sheet_4_looks.png`: **4.5 / 4.0 / 4.5 / 4.0**<br>`tiled_seams_sodium_dusk.png`: **4.0 / 4.0 / 4.0 / 4.0** | **PASS** |
| Legacy `art12_closeup_macro.png` & `art12_tiled_seam_test.png` | Superseded (`games/zombie-survival/blender/` outside `blender/` scope) | — | Mirror seam on forest floor, glossy walnut/brick, `concrete_wall_006` banding | **WEAK (superseded)** |

## Phase 2 — Weapons & Hands

| Asset | Master `.blend` / Export | LOD0 Tris (Target) | Script Gate | Visual Gate | Status |
| --- | --- | ---: | --- | --- | --- |
| `FPSArms_V1_OliveField` | `masters/phase02_hands/FPSArms_V1_OliveField.blend` / `.glb` (24.7 MB, 21 imgs, 8 anims) | 14,232 (target: 30k–50k) | `mesh/tex/rig/exp`: **PASS** (`0` err, `0` warn; 130 LOD1–3 verts clamped ≤4 inf; PBR baked to PNG) | `2.5 / 2.5 / 3.5 / 3.5 / 3.5` (dark matte PBR improved; tube-hand anatomy & joint pinching remain) | **WEAK** |
| `FPSArms_V2_Mechanic` | `masters/phase02_hands/FPSArms_V2_Mechanic.blend` / `.glb` (25.6 MB, 8 anims) | 14,592 (target: 30k–50k) | `validate_rig`: **PASS** (`0` err, `0` warn; 125 verts clamped; PBR baked to PNG) | `2.5 / 2.5 / 3.5 / 3.5 / 3.5` (crisp charcoal + orange bumper contrast) | **WEAK** |
| `FPSArms_V3_Climber` | `masters/phase02_hands/FPSArms_V3_Climber.blend` / `.glb` (24.4 MB, 8 anims) | 15,256 (target: 30k–50k) | `validate_rig`: **PASS** (`0` err, `0` warn; 130 verts clamped; glossy sleeve fixed to matte `0.82` roughness) | `2.5 / 2.5 / 3.5 / 3.5 / 3.5` (matte orange softshell fix verified) | **WEAK** |
| `FPSArms_V4_QuarryLeather` | `masters/phase02_hands/FPSArms_V4_QuarryLeather.blend` / `.glb` (17.5 MB, 8 anims) | 12,384 (target: 30k–50k) | `validate_rig`: **PASS** (`0` err, `0` warn; 131 verts clamped; PBR baked to PNG) | `2.5 / 2.5 / 3.5 / 3.5 / 3.5` (clean dark leather gauntlet) | **WEAK** |
| `ART17_ServiceRifle` (CC0) | `exports/art17_service_rifle_rigged.glb` (80.3 MB, 7 imgs, 2 anims) | 19,985 (target: 40k–80k) | `validate_export`: **PASS** (`0` err; note generic node names `Cube.047` etc.) | Prior: **PASS** (5/5) | **PASS (export verified)** |
| `ART04_P15_Sidearm` (CC0) | `exports/art04_p15_sidearm_rigged.glb` | 17,450 (target: 40k–80k) | Unverified this session | Prior: **PASS** (5/5) | **UNVERIFIED** |
| `ART16_WoodsHatchet` (CC0) | `exports/art16_hatchet.glb` (21.9 MB, 3 imgs) | 5,250 (target: 2k–12k) | `validate_export`: **PASS** (`0` err; node name `Plane.002`) | Prior: **PASS** (4/5) | **PASS (export verified)** |
| `ART16_PryBar` (CC0) | `exports/art16_prybar.glb` (14.5 MB, 3 imgs) | 2,300 (target: 2k–12k) | `validate_export`: **PASS** (`0` err; node name `Cube.001`) | Prior: **PASS** (4/5) | **PASS (export verified)** |
| `ART17_AmmoBox` (CC0) | `exports/art17_ammo_box.glb` (11.9 MB, 3 imgs) | 4,382 (target: 2k–12k) | `validate_export`: **PASS** (`0` err; node names `Cube.004`, `Plane.004`) | Prior: **PASS** (4/5) | **PASS (export verified)** |
| `ART02_AR30` + remaining procedural weapons | `masters/phase02_ar30_benchmark.blend`, `exports/art17_*.glb` | Below hero targets | Unverified this session | Prior: **WEAK** (1.5–2.5/5) | **WEAK** |

## Phase 3 — Consumables, Throwables & Pickups (**NEW: 19 Isolated GLBs Built!**)

- **Builder:** `blender/scripts/phase03_atlas_props/build_phase03_kit.py`
- **Master `.blend`:** `blender/masters/phase03/P3_Consumables_And_Throwables.blend`
- **Manifest:** `blender/manifests/phase03_consumables_throwables.json`
- **Render:** `blender/renders/phase03/P3_Consumables_And_Throwables/phase03_contact_sheet.png`
- **Items (19 isolated GLBs in `blender/exports/phase03/P3_*.glb`):**
  - Medical (6): `P3_Medkit`, `P3_BandageWrap`, `P3_Antiseptic`, `P3_TraumaPad`, `P3_AutoInjector`, `P3_ArmorPlate`
  - Food & Utility (6): `P3_RationTin`, `P3_WaterBottle`, `P3_WaterFilter`, `P3_EnamelMug`, `P3_HeatingSachet`, `P3_FuelCan`
  - Throwables (7): `P3_FragGrenade`, `P3_SmokeGrenade`, `P3_StunGrenade`, `P3_GlassBottle`, `P3_TinDecoy`, `P3_ChalkStick`, `P3_RoadFlare`
- **Validation:** `validate_mesh`: **PASS** (`20` meshes, `18,358` tris, `0` err); `validate_textures`: **PASS** (`18/19` CC0 image mats, `0` err); `validate_export`: **PASS** on sampled `P3_Medkit` (`15` imgs), `P3_FuelCan` (`9` imgs), `P3_FragGrenade` (`9` imgs).
- **Visual scores:** **`4.0 / 3.5 / 4.0 / 4.0`** — **PASS (prop kit)**; minor follow-up: widen `lineup_overview.png` framing & add stencil graphics for AAA close-ups.

## Phase 4 — Characters & NPCs (**NEW: West Road Core Cast Built!**)

- **Builder:** `blender/scripts/phase04_characters/build_phase04_cast.py`
- **Master `.blend`:** `blender/masters/phase04/P4_WestRoad_Cast.blend`
- **Manifest:** `blender/manifests/phase04_westroad_cast.json`
- **Render:** `blender/renders/phase04/P4_WestRoad_Cast/phase04_contact_sheet.png`
- **Characters (3 isolated GLBs in `blender/exports/phase04/`, 22 bones each, 3 isolated clips each: `Idle`, `Walk`, `Talk_Gesture`):**
  - `P4_Inez.glb` (`6.95 MB`, `5,528` tris, `21` imgs, `7` mats, `3` anims, `0` err)
  - `P4_Deni.glb` (`6.04 MB`, `5,320` tris, `18` imgs, `6` mats, `3` anims, `0` err)
  - `P4_LadderWorker.glb` (`6.89 MB`, `5,380` tris, `21` imgs, `7` mats, `3` anims, `0` err)
- **Validation:** `validate_mesh`, `validate_textures`, `validate_rig` (`0` err, `0` warn), `validate_export --expected-prefix` (**0 leaked clips**): **ALL PASS**.
- **Visual scores:** **`2.0 / 2.0 / 3.5 / 3.5 / 3.5`** — **WEAK / PLACEHOLDER** (honest rating: functional rigged proxies with distinct silhouettes & props; need sculpted anatomical bodies + facial shape keys for AAA ≥4/5).

## Phases 5–10 — Re-Verified Benchmark Exports

| Phase | Benchmark GLB | Size | Tris | Imgs | Mats | Anims | `validate_export` | Status / Honest Notes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| **Phase 5 (Infected)** | `p5_inf01_walker.glb` | 14.3 MB | **50,146** | 17 | 12 | 11 | **PASS** (0 err) | Meets 30k–60k NPC/zombie target |
| **Phase 5 (Boss)** | `p5_boss_b08_choir.glb` | 27.4 MB | **91,572** | 24 | 9 | 4 | **PASS** (0 err) | Meets 80k–150k boss target |
| **Phase 6 (Vehicle)** | `p6_art10_west_road_hatchback.glb` | 59.6 MB | **94,246** | 70 | 25 | 6 | **PASS** (0 err) | Below 150k–300k car target; clean doors/wheels/interior |
| **Phase 7–8** | Buildings, trees, rocks, 5 animals | — | — | — | — | — | Prior: PASS | Not all LFS files pulled this session (`UNVERIFIED`) |
| **Phase 9 (Water/VFX)** | `P9_Swimming_Rig.glb` | 270 KB | 4,564 | **0** | 5 | 8 | **PASS** (`--no-require-images`) | **WEAK**: missing embedded PBR textures & sculpted anatomical swimmer mesh |
| **Phase 10 (PA/Props)** | `P10_PA_System.glb` | 6.6 MB | 9,116 | 8 | 13 | 3 | **PASS** (0 err) | Functional hero rig; horn rim open edges noted |
| **Engine Runtime** | — | — | — | — | — | — | — | **NEEDS ENGINE**: driving physics, ballistics, swimming physics, AI navigation, live grass bending, audio occlusion, UI/HUD, native desktop |
