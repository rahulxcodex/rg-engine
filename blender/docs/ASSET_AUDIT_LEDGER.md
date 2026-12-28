# DEADZONE / Second Bell — Master Blender Audit & Upgrade Ledger

**Branch:** `art/blender-audit-and-upgrade`  
**Toolchain installed & verified:**
- `Blender 5.2.6 LTS` (`/usr/local/bin/blender`, `/home/antigravity/blender-studio/blender/blender`)
- `git-lfs 3.4.1` (initialized)
- `ffmpeg 6.1.1`
- `blender-mcp 2.0.0` (system Python)
- `Pillow` & `numpy` (`2.3.4` in Blender Python)
- **Colab MCP:** Not currently connected in this session (only `chrome-devtools-plugin` is active). Using CPU Cycles + OpenImageDenoise.

## Recorded Source-of-Truth Conflicts

| Conflict | Document A | Document B | Resolution |
| --- | --- | --- | --- |
| Blender version | `Second-Bell-AAA-9-Quality-Plan.md` references `Blender 4.3.2` | Existing `blender/masters/` `.blend` files and `validate_rig.py` use `Blender 5.2.6 LTS` (layered Actions API) | Installed **`Blender 5.2.6 LTS`** to stay compatible with existing repo masters and scripts. |
| Scope | `Second-Bell-AAA-9-Quality-Plan.md` spans game code, web app, audio, Rust, QA, and Blender (160 items) | User role rules restrict edits strictly to `blender/` (no game code, web app, or story docs) | Strictly editing only files under `blender/`. Engine/runtime items are tracked as **`NEEDS ENGINE`**. |
| Phase 2 weapons | `PHASE_1_2_PROGRESS.md` excluded weapons in one prior branch | `MASTER_PROMPT.md` includes AR rifle, 6 other guns, melee, fittings, ammo, and 4 FPS arms variants | All missing/WEAK Phase 2 items tracked honestly below. |

## Phase 0 — Setup & Standards

| Item | Status | Evidence |
| --- | --- | --- |
| Toolchain (`Blender 5.2.6 LTS`, `git-lfs`, `ffmpeg`, `blender-mcp`, `Pillow`, `numpy`) | **PASS** | Verified via CLI |
| Art Bible (`blender/docs/ART_BIBLE.md`) | **PASS** | Exists; documents palette, 4 HDRI looks, metric scale, bone names, glTF contract |
| Validation Suite (`validate_mesh`, `validate_textures`, `validate_rig`, `validate_export`) | **PASS** | `test_validators.py` negative exit test: **4/4 caught broken test file (`rc=1`)** |

## Phase 1 — Materials & Lighting

| Asset | Master `.blend` | GLB Export | Script Gate | Visual Gate (re-verified) | Status |
| --- | --- | --- | --- | --- | --- |
| `P1_Materials_And_Lighting` (32 PBR mats, 4 HDRI looks, 6 tiled planes) | `blender/masters/phase01_materials/P1_Materials_And_Lighting.blend` | `blender/exports/phase01_materials/P1_Materials_Library.glb` (73.6 MB, 63 imgs, 49,548 tris) | `validate_mesh`: **PASS** (0 err)<br>`validate_textures`: **PASS** (33/34 img mats, 0 err)<br>`validate_export`: **PASS** (0 err) | `contact_sheet_4_looks.png`: **4.5 / 4.0 / 4.5 / 4.0**<br>`tiled_seams_sodium_dusk.png`: **4.0 / 4.0 / 4.0 / 4.0** | **PASS** |
| Legacy `art12_closeup_macro.png` & `art12_tiled_seam_test.png` | Superseded (`games/zombie-survival/blender/masters/phase01_materials_studio.blend` outside `blender/` scope) | — | — | Old renders show mirror seam on forest floor, glossy walnut/brick, and `concrete_wall_006` 3×3 grid banding | **WEAK (superseded)** |

## Phase 2 — Weapons & Hands

| Asset | Master `.blend` / Export | LOD0 Tris (Target) | Script Gate | Visual Gate | Status |
| --- | --- | ---: | --- | --- | --- |
| `FPSArms_V1_OliveField` | `masters/phase02_hands/FPSArms_V1_OliveField.blend` / `.glb` (24.7 MB, 21 imgs, 8 anims) | 14,232 (target: 30k–50k) | `mesh/tex/rig/exp`: **PASS** (`0` err, `0` warn; 130 LOD1–3 verts clamped ≤4 inf; PBR baked to PNG) | `2.5 / 2.5 / 3.5 / 3.5 / 3.5` (matte PBR improved; finger joint pinching & tube hands remain) | **WEAK** |
| `FPSArms_V2_Mechanic` | `masters/phase02_hands/FPSArms_V2_Mechanic.blend` / `.glb` | 14,592 (target: 30k–50k) | `validate_rig`: **PASS** (`0` err, `0` warn; 125 LOD1–3 verts clamped ≤4 inf) | Prior: **WEAK** | **WEAK** |
| `FPSArms_V3_Climber` | `masters/phase02_hands/FPSArms_V3_Climber.blend` / `.glb` | 15,256 (target: 30k–50k) | `validate_rig`: **PASS** (`0` err, `0` warn; 130 LOD1–3 verts clamped ≤4 inf) | Prior: **WEAK** | **WEAK** |
| `FPSArms_V4_QuarryLeather` | `masters/phase02_hands/FPSArms_V4_QuarryLeather.blend` / `.glb` | 12,384 (target: 30k–50k) | `validate_rig`: **PASS** (`0` err, `0` warn; 131 LOD1–3 verts clamped ≤4 inf) | Prior: **WEAK** | **WEAK** |
| `ART17_ServiceRifle` (CC0) | `exports/art17_service_rifle_rigged.glb` (80.3 MB, 7 imgs, 2 anims) | 19,985 (target: 40k–80k) | `validate_export`: **PASS** (0 err; note generic mesh node names like `Cube.047`) | Prior: **PASS** (5/5) | **PASS (export verified)** |
| `ART04_P15_Sidearm` (CC0) | `exports/art04_p15_sidearm_rigged.glb` | 17,450 (target: 40k–80k) | Unverified this session (LFS pointer not pulled) | Prior: **PASS** (5/5) | **UNVERIFIED** |
| `ART16_WoodsHatchet` (CC0) | `exports/art16_hatchet.glb` (21.9 MB, 3 imgs) | 5,250 (target: 2k–12k) | `validate_export`: **PASS** (0 err; note node name `Plane.002`) | Prior: **PASS** (4/5) | **PASS (export verified)** |
| `ART16_PryBar` (CC0) | `exports/art16_prybar.glb` (14.5 MB, 3 imgs) | 2,300 (target: 2k–12k) | `validate_export`: **PASS** (0 err; note node name `Cube.001`) | Prior: **PASS** (4/5) | **PASS (export verified)** |
| `ART17_AmmoBox` (CC0) | `exports/art17_ammo_box.glb` (11.9 MB, 3 imgs) | 4,382 (target: 2k–12k) | `validate_export`: **PASS** (0 err; note node names `Cube.004`, `Plane.004`) | Prior: **PASS** (4/5) | **PASS (export verified)** |
| `ART02_AR30` (procedural) | `masters/phase02_ar30_benchmark.blend` | 33,392 (target: 40k–80k) | Unverified this session | Prior: **WEAK** (2.5/5) | **WEAK** |
| `S8_Breacher`, `CoilCarbine`, `RescueBow`, `FlarePistol`, `DockHook`, fittings | Procedural exports | Below hero targets | Unverified this session | Prior: **WEAK** (1.5–2/5) | **WEAK / MISSING** |

## Phases 3–10 — Complete Repo Inventory (Prior Claims Treated as Unverified)

| Phase | Existing Exports in `blender/exports/` | Status | Key Gaps vs `MASTER_PROMPT.md` |
| --- | --- | --- | --- |
| **Phase 3** · Consumables, Throwables & Pickups | `R00_Shard_Master.glb`, `C4_Suspended_Basket.glb` | **WEAK / MISSING** | Missing medkit, wrap, antiseptic, trauma pad, injector, armor plates, rations, water, filter, mug, fuel can, frag, smoke, stun, bottle, tin decoy, chalk, flare |
| **Phase 4** · Characters & NPCs | None in `blender/exports/` | **MISSING** | Named cast (Inez, Deni, ladder worker, witnesses) + modular passengers, facial shape keys, clips |
| **Phase 5** · Zombies & Bosses | 10 infected (`p5_inf01..10_*.glb`) + 10 bosses (`p5_boss_b01..10_*.glb`) | **UNVERIFIED / WEAK** (1 prior boss PASS: `B08_Choir`) | Needs individual LFS pull, validation, and strict visual polish on 19 remaining types |
| **Phase 6** · Vehicles & Driving Rig | `p6_art10_west_road_hatchback.glb` + 9 fleet + 6 rail/maritime | **UNVERIFIED / WEAK** | 16/16 built & exported; needs strict visual polish + LFS verification |
| **Phase 7** · Buildings & Interactions | `ART09_I1_WestRoad_Clinic.glb`, `ART11_I4_Deni_Cottage.glb`, `BLDG_D4_Master_relay.glb`, `P7_ModularKit_And_Interactions.glb` | **UNVERIFIED** (prior: 4/4 PASS) | Re-verify after LFS pull |
| **Phase 8** · Terrain, Nature & Animals | `P8_Karst_Rocks.glb`, `P8_Tree_Birch.glb`, `P8_Tree_ScotsPine_Hero.glb`, 5 animal GLBs | **UNVERIFIED** (prior: PASS) | Re-verify after LFS pull; grass bending simulation is **NEEDS ENGINE** |
| **Phase 9** · Water, Swimming & Effects | `P9_Water_Systems.glb`, `P9_Swimming_Rig.glb`, `P9_VFX_Flipbooks.glb` | **WEAK** | Sculpted swimmer mesh, denser rain/spray, riverbanks, flipbook polish |
| **Phase 10** · PA System, Props & 60 Icons | `P10_PA_System.glb`, `P10_Discoveries_And_StoryProps.glb`, 60 unique studio icons | **WEAK** | Hero weathering on story props & icons; horn rim topology note |
| **Engine Runtime** | — | **NEEDS ENGINE** | Driving physics, ballistics, swimming physics, AI navigation, live bending grass, audio occlusion, UI/HUD, native desktop adapter |
