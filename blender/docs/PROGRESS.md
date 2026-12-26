# DEADZONE / Second Bell — Production Progress Log

**Branch:** `art/phase1-2-aaa-production`  
**Scope:** Phases 0, 1, and 2 ONLY (Phases 3–10 out of scope per user request).  
**QA Subagent:** Single read-only auditor `aaa_qa_auditor` (`67ebc5db99d74d3fff6abb9a2aa6f789`) — full report in [`QA_AUDIT_LOG.md`](QA_AUDIT_LOG.md).

## Phase Status Summary

| Phase | Scope | Script Validation | Visual AAA QA (`aaa_qa_auditor`) | Notes |
| --- | --- | --- | --- | --- |
| **Phase 0** | Toolchain (`Blender 5.2.6 LTS`, `git-lfs 3.4.1`, `ffmpeg 6.1.1`), CC0 HDRIs/textures, Art Bible, validation suite + broken-file exit tests | **PASS** (4/4 validators caught broken test file) | N/A | All docs written (`MASTER_PROMPT.md`, `ART_BIBLE.md`, `LICENCES.md`) |
| **Phase 1** | 17 CC0 PBR material classes + wet/rusty/damaged variants + 4 real 2K HDRI looks + visible plinth hex bolts + raking seam check + GLB export | **PASS** (`28` meshes, `214,460` tris, `34/34` img mats, `86` embedded GLB images, `0` errors) | **4/6 PASS, 2/6 WEAK** (`overcast`, `cold_dawn`, `sodium_dusk`, `moonlit_rain` ALL **4–4.5/5 PASS!**) | Remaining 2 items: `closeup_macro` (walnut/brick base roughness, forest_floor symmetry) & `tiled_seam_test` (concrete banding + labels) |
| **Phase 2** | **Realistic CC0 Hero Pack** (`Service Rifle`, `P15 Sidearm`, `Hatchet`, `Pry Bar`, `Ammo Box`) + procedural `AR-30`, `FPS Arms`, `S8`, `Coil Carbine`, `Rescue Bow`, `Flare Pistol` | **5/5 GLB exports PASS** (`0` errors); `validate_textures` & `validate_rig` **PASS**; `validate_mesh` flags Poly Haven shell open edges | **9/9 PASS** on CC0 Hero Pack (`5/5` rifle & pistol, `4/5` hatchet/prybar/ammo box); procedural items remain `WEAK` (`1.5–2.5/5`) | Fixed floating cartridges/mag, framing, `ammo_box` `"CARTRIDGES"` typo & `+1.2` EV |

## Verified Master & Export Outputs

| Asset | Master `.blend` | GLB Export | LOD0 Tris | Embedded GLB Imgs | Actions | Script Gate | Visual Gate |
| --- | --- | --- | ---: | ---: | ---: | --- | --- |
| **ART17 Service Rifle (CC0)** | `blender/masters/phase02_cc0_service_rifle.blend` | `blender/exports/art17_service_rifle_rigged.glb` | 19,985 | **7** (2K PBR) | **2** (Idle, Fire) | tex/rig/exp **PASS** (open shell edges) | **PASS (`5/5`)** |
| **ART04 P15 Sidearm (CC0)** | `blender/masters/phase02_cc0_service_pistol.blend` | `blender/exports/art04_p15_sidearm_rigged.glb` | 17,450 | **3** (2K PBR) | **3** (Idle, Fire, Reload) | tex/rig/exp **PASS** (open shell edges) | **PASS (`5/5`)** |
| **ART16 Woods Hatchet (CC0)** | `blender/masters/phase02_cc0_hatchet.blend` | `blender/exports/art16_hatchet.glb` | 5,250 | **3** (2K PBR) | 0 | exp **PASS** | **PASS (`4/5`)** |
| **ART16 Pry Bar (CC0)** | `blender/masters/phase02_cc0_crowbar.blend` | `blender/exports/art16_prybar.glb` | 2,300 | **3** (2K PBR) | 0 | exp **PASS** | **PASS (`4/5`)** |
| **ART17 Ammo Box (CC0)** | `blender/masters/phase02_cc0_ammo_box.blend` | `blender/exports/art17_ammo_box.glb` | 4,382 | **3** (2K PBR) | 0 | exp **PASS** | **PASS (`4/5`)** |
| Phase 1 Materials Studio | `blender/masters/phase01_materials_studio.blend` | `blender/exports/art12_materials_pairs.glb` | 214,460 | **86** | 0 | **PASS** | **4/6 PASS** |
| AR-30 Benchmark (procedural) | `blender/masters/phase02_ar30_benchmark.blend` | `blender/exports/art02_ar30_rigged.glb` | 33,392 (`LOD1`: 15,018 / `LOD2`: 6,672 / `LOD3`: 2,520) | **27** | **11** (isolated) | tex/rig/exp **PASS** (4 dup verts) | **WEAK** (`2.5/5`) |
| FPS Arms (4 variants, procedural) | `blender/masters/phase02_fps_arms_variants.blend` | `blender/exports/art01_fps_arms_rigged.glb` | 54,216 (4 pairs) | **15** | **1** (isolated) | **PASS** | **WEAK** (`1.5/5`) |
| Remaining Phase 2 Armory (procedural) | `blender/masters/phase02_weapons_and_rigs.blend` | per-weapon `.glb`s | see `manifests/phase02_remaining_weapons.json` | embedded CC0 | 10 each | **BUILT** | **WEAK** (`1.5–2/5`) |
| **IC61 Tram Clerk T6 (R2)** | `games/zombie-survival/blender/masters/second_bell_phase1/ic61_tram_clerk_t6.blend` | `games/zombie-survival/blender/exports/second_bell_phase1/ic61_tram_clerk_t6.glb` | 24,308 | **21** (1K PBR) | **13** (prefixed NLA) | **4/4 PASS** | **WEAK** (`2/3/2/3/3`) |
| **IC63 Kiln Bell K4** | `games/zombie-survival/blender/masters/second_bell_phase1/ic63_kiln_bell_k4.blend` | `games/zombie-survival/blender/exports/second_bell_phase1/ic63_kiln_bell_k4.glb` | 18,544 | **21** (1K PBR) | **13** (prefixed NLA) | **4/4 PASS** | **WEAK** (`2/2/2/3/2`) |
| **IC64 Snowglass S3** | `games/zombie-survival/blender/masters/second_bell_phase1/ic64_snowglass_s3.blend` | `games/zombie-survival/blender/exports/second_bell_phase1/ic64_snowglass_s3.glb` | 10,904 | **21** (1K PBR) | **13** (prefixed NLA) | **4/4 PASS** | **WEAK** (`1/2/2/3/2`) |
| **IC65 Ferryman F2** | `games/zombie-survival/blender/masters/second_bell_phase1/ic65_ferryman_f2.blend` | `games/zombie-survival/blender/exports/second_bell_phase1/ic65_ferryman_f2.glb` | 10,560 | **21** (1K PBR) | **13** (prefixed NLA) | **4/4 PASS** | **WEAK** (`2/2/2/3/2`) |
| **Resonance Ceramic Reader** | `games/zombie-survival/blender/masters/second_bell_phase1/resonance_ceramic_reader.blend` | `games/zombie-survival/blender/exports/second_bell_phase1/resonance_ceramic_reader.glb` | 1,640 | **12** (1K PBR) | **13** (prefixed NLA) | **4/4 PASS** | **WEAK** (`1/1/1/1/2`) |

*Full honest Phase 1 weapons QA audit (including triangle-budget conflict, visual defects, and MP4 gaps) logged in [`QA_AUDIT_LOG_PHASE1_WEAPONS.md`](QA_AUDIT_LOG_PHASE1_WEAPONS.md).*
*Systems requiring engine code (`NEEDS ENGINE`): driving physics, shooting ballistics, swimming buoyancy, AI navigation/crowd behavior, and live bending grass shader.*
