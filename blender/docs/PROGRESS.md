# DEADZONE / Second Bell — Production Progress Log

**Branch:** `art/phase1-2-aaa-production`  
**Scope:** Phases 0, 1, and 2 ONLY (Phases 3–10 out of scope per user request).  
**QA Subagent:** Single read-only auditor `aaa_qa_auditor` (`67ebc5db99d74d3fff6abb9a2aa6f789`) — full report in [`QA_AUDIT_LOG.md`](QA_AUDIT_LOG.md).

## Phase Status Summary

| Phase | Scope | Script Validation | Visual AAA QA (`aaa_qa_auditor`) | Notes |
| --- | --- | --- | --- | --- |
| Phase 0 | Toolchain (`Blender 5.2.6 LTS`, `git-lfs 3.4.1`, `ffmpeg 6.1.1`), CC0 HDRIs/textures, Art Bible, validation suite + broken-file exit tests | **PASS** (4/4 validators caught broken test file) | N/A | All docs written (`MASTER_PROMPT.md`, `ART_BIBLE.md`, `LICENCES.md`) |
| Phase 1 | 17 CC0 PBR material classes + wet/rusty/damaged variants + 4 HDRI lighting looks + tiled seam check + GLB export | **PASS** (`28` meshes, `207,116` tris, `33/33` img mats, `83` embedded GLB images, `0` errors) | **WEAK** (R2 Lighting hit **4/5** on overcast/cold dawn/sodium dusk; R3 fixed `moonlit_rain` exposure, `Skin_Dry` pores & raking seam test — ready for next polish round) | Biggest remaining visual gap: hero swatch wear/micro-detail & moss scan |
| Phase 2 | AR-30 benchmark (`LOD0–3`, `UCX`, 11 clips, isolated GLB) + 4 distinct FPS arm variants + 6 remaining guns + 3 melee + 6 fittings + ammo | **PASS** on AR-30 (`33,196` LOD0 tris, `27` embedded GLB imgs, `11` isolated actions) & FPS arms (`54,216` tris, `15` embedded GLB imgs, `9/9` img mats) | **WEAK** (`AR-30` ~`2/5`; other Phase 2 assets ~`1/5` blockout tier) | Technical export/texture/rig pipeline verified; visual geometry & layered wear need true high-poly SubD/sculpt pass |

## Verified Master & Export Outputs

| Asset | Master `.blend` | GLB Export | LOD0 Tris | Embedded GLB Imgs | Actions | Script Gate | Visual Gate |
| --- | --- | --- | ---: | ---: | ---: | --- | --- |
| Phase 1 Materials Studio | `blender/masters/phase01_materials_studio.blend` | `blender/exports/art12_materials_pairs.glb` | 207,116 | **83** | 0 | **PASS** | **WEAK** |
| AR-30 Benchmark | `blender/masters/phase02_ar30_benchmark.blend` | `blender/exports/art02_ar30_rigged.glb` | 33,196 (`LOD1`: 14,930 / `LOD2`: 6,634 / `LOD3`: 2,502) | **27** | **11** (isolated) | **PASS** | **WEAK** |
| FPS Arms (4 variants) | `blender/masters/phase02_fps_arms_variants.blend` | `blender/exports/art01_fps_arms_rigged.glb` | 11,224 (Base) / 54,216 (4 pairs) | **15** | **1** (isolated) | **PASS** | **WEAK** |
| Remaining Phase 2 Armory | `blender/masters/phase02_weapons_and_rigs.blend` | 6 per-weapon `.glb`s | see `manifests/phase02_remaining_weapons.json` | embedded CC0 | 10 each | **BUILT** | **WEAK** |
