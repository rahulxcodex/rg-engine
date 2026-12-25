# DEADZONE / Second Bell — Production Progress Log

**Branch:** `art/phase1-2-aaa-production`  
**Scope:** Phases 0, 1, and 2 ONLY (Phases 3–10 out of scope per user request).  
**QA Subagent:** Single read-only auditor `aaa_qa_auditor` (`67ebc5db99d74d3fff6abb9a2aa6f789`) — full report in [`QA_AUDIT_LOG.md`](QA_AUDIT_LOG.md).

## Phase Status Summary

| Phase | Scope | Script Validation | Visual AAA QA (`aaa_qa_auditor`) | Notes |
| --- | --- | --- | --- | --- |
| **Phase 0** | Toolchain (`Blender 5.2.6 LTS`, `git-lfs 3.4.1`, `ffmpeg 6.1.1`), CC0 HDRIs/textures, Art Bible, validation suite + broken-file exit tests | **PASS** (4/4 validators caught broken test file) | N/A | All docs written (`MASTER_PROMPT.md`, `ART_BIBLE.md`, `LICENCES.md`) |
| **Phase 1** | 17 CC0 PBR material classes + wet/rusty/damaged variants + 4 real 2K HDRI looks + visible plinth hex bolts + raking seam check + GLB export | **PASS** (`28` meshes, `214,460` tris, `34/34` img mats, `86` embedded GLB images, `0` errors) | **4/6 PASS, 2/6 WEAK** (`overcast`, `cold_dawn`, `sodium_dusk`, `moonlit_rain` ALL **4–4.5/5 PASS!**) | Remaining 2 items: `closeup_macro` (walnut/brick base roughness, forest_floor symmetry) & `tiled_seam_test` (concrete banding + labels) |
| **Phase 2** | AR-30 benchmark (`LOD0–3`, `UCX`, 11 clips, razor-sharp EOTech reticle, isolated GLB) + 4 distinct FPS arm variants + 6 remaining guns + 3 melee + 6 fittings + ammo | **PASS** on AR-30 textures/rig/export (`33,392` LOD0 tris, `27` embedded GLB imgs, `11` isolated actions; 4 dup verts on rail bridge noted) | **0/14 PASS, 14/14 WEAK** (honest audit: procedural `bmesh` hits technical gates & clean mechanics, but true AAA weapons/hands require sculpted/SubD/CC0 base meshes) | Fixed floating Coil Carbine optic, floating Flare Pistol hammer, Rescue Bow arrow clearance, and AR-30 ADS optic reticle warp (`ior=1.01`) |

## Verified Master & Export Outputs

| Asset | Master `.blend` | GLB Export | LOD0 Tris | Embedded GLB Imgs | Actions | Script Gate | Visual Gate |
| --- | --- | --- | ---: | ---: | ---: | --- | --- |
| Phase 1 Materials Studio | `blender/masters/phase01_materials_studio.blend` | `blender/exports/art12_materials_pairs.glb` | 214,460 | **86** | 0 | **PASS** | **4/6 PASS** |
| AR-30 Benchmark | `blender/masters/phase02_ar30_benchmark.blend` | `blender/exports/art02_ar30_rigged.glb` | 33,392 (`LOD1`: 15,018 / `LOD2`: 6,672 / `LOD3`: 2,520) | **27** | **11** (isolated) | tex/rig/exp **PASS** (4 dup verts) | **WEAK** (`2.5/5`) |
| FPS Arms (4 variants) | `blender/masters/phase02_fps_arms_variants.blend` | `blender/exports/art01_fps_arms_rigged.glb` | 54,216 (4 pairs) | **15** | **1** (isolated) | **PASS** | **WEAK** (`1.5/5`) |
| Remaining Phase 2 Armory | `blender/masters/phase02_weapons_and_rigs.blend` | 6 per-weapon `.glb`s | see `manifests/phase02_remaining_weapons.json` | embedded CC0 | 10 each | **BUILT** | **WEAK** (`1.5–2/5`) |
