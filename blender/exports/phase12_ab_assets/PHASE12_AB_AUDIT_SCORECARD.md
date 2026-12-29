# Phase 12 — District A & B Missing Graphics Assets Audit Scorecard

- **Source spec:** `games/zombie-survival/story-mode/plan/map/MISSING_ASSETS_AB.md`
- **Total graphics assets generated & audited:** **56** (**52** GLBs + **4** VFX flipbooks)
- **GLB v2 binary integrity:** **52/52** valid `glTF` v2 headers
- **Total triangles:** **849,893** tris
- **Total GLB footprint:** **1,017.60 MB**
- **Audit iterations per asset:** **2 / 2** (strictly via `asset_auditor` subagent; PASS bar `>= 8.2 / 10.0`)
- **Mean score:** **4.41** -> **6.09 / 10.0** (+1.68)
- **PASS (`>= 8.2`):** **3** (`IC43_Sling`, `P10_SPLIT_A2_BrassGrille_Present`, `VFX_SoundPulse_Square_vs_Round`)

> **Excluded by scope:** Audio files (`manifest.tsv`, `vo_*`, `.wav`/`.ogg`) and Rust engine systems (`ENGINE MISSING`).

## 3D GLB Assets (52)

| Category | Asset | Tris | Size (MB) | Imgs | Nodes | Iter 1 | Iter 2 | Delta | Verdict |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `district_a` | `BLDG_A1_Extractor_stairs` | 13,368 | 32.01 | 35 | 4 | 5.0 | **7.6** | +2.6 | FINAL |
| `district_a` | `BLDG_A2_Gallery_grille` | 5,888 | 32.05 | 34 | 4 | 3.3 | **4.8** | +1.5 | FINAL |
| `district_a` | `BLDG_A3_Ridge_shelter` | 32,196 | 35.40 | 37 | 3 | 4.7 | **5.5** | +0.8 | FINAL |
| `district_a` | `BLDG_A4_Listening_post` | 4,212 | 29.03 | 36 | 3 | 4.2 | **5.6** | +1.4 | FINAL |
| `district_a` | `BLDG_A5_Fan_hut` | 5,836 | 26.09 | 28 | 3 | 4.2 | **6.6** | +2.4 | FINAL |
| `district_a` | `PROP_A_B04_Arena_Rig_And_Net` | 15,720 | 18.90 | 21 | 4 | 4.7 | **6.1** | +1.4 | FINAL |
| `district_a` | `PROP_A_R06_Short_Caster_Chair` | 1,892 | 10.60 | 14 | 5 | 4.9 | **5.8** | +0.9 | FINAL |
| `district_a` | `PROP_A_S17_Twelve_Left_Boots` | 15,784 | 25.76 | 24 | 3 | 4.1 | **6.9** | +2.8 | FINAL |
| `district_a` | `PROP_A_S18_Room_Of_Their_Own` | 4,700 | 16.06 | 15 | 3 | 3.8 | **5.6** | +1.8 | FINAL |
| `district_b` | `BLDG_B1_Chair_station` | 9,484 | 30.00 | 37 | 6 | 3.5 | **5.6** | +2.1 | FINAL |
| `district_b` | `BLDG_B2_Lookout_AAA` | 8,070 | 18.13 | 28 | 4 | 4.9 | **6.6** | +1.7 | FINAL |
| `district_b` | `BLDG_B3_Radio_studio` | 4,868 | 20.50 | 31 | 2 | 4.0 | **5.0** | +1.0 | FINAL |
| `district_b` | `BLDG_B4_Firebreak` | 4,532 | 25.19 | 34 | 4 | 4.1 | **5.9** | +1.8 | FINAL |
| `district_b` | `BLDG_B5_Needle_hut` | 1,880 | 16.56 | 22 | 2 | 4.4 | **5.5** | +1.1 | FINAL |
| `district_b` | `PROP_AB_StoryProps_Kit` | 2,920 | 19.07 | 22 | 6 | 3.7 | **3.8** | +0.1 | FINAL |
| `district_b` | `PROP_B_ChairLine_Pylons_And_Chairs` | 6,440 | 13.24 | 18 | 3 | 3.3 | **6.4** | +3.1 | FINAL |
| `district_b` | `PROP_B_DeadSnag_R09_Bark` | 716 | 1.95 | 7 | 3 | 3.3 | **3.6** | +0.3 | FINAL |
| `district_b` | `PROP_B_Fallen_Tower` | 1,632 | 12.48 | 15 | 1 | 4.1 | **4.7** | +0.6 | FINAL |
| `district_b` | `PROP_B_ForkedPine_B3` | 5,464 | 5.40 | 4 | 1 | 4.6 | **6.3** | +1.7 | FINAL |
| `district_b` | `PROP_B_S19_Weather_Permitting` | 2,124 | 13.98 | 21 | 1 | 4.2 | **5.9** | +1.7 | FINAL |
| `district_b` | `PROP_B_S20_Minute_Of_Silence` | 384 | 14.52 | 17 | 1 | 4.0 | **5.2** | +1.2 | FINAL |
| `equipment` | `IC22_Resin` | 7,052 | 8.05 | 13 | 1 | 5.6 | **7.2** | +1.6 | FINAL |
| `equipment` | `IC37_BoltBundle` | 2,324 | 5.55 | 15 | 1 | 5.9 | **7.3** | +1.4 | FINAL |
| `equipment` | `IC43_Sling` | 2,256 | 3.62 | 12 | 1 | 5.5 | **8.2** | +2.7 | PASS |
| `equipment` | `IC45_PaddedStock` | 3,040 | 7.49 | 18 | 1 | 5.1 | **7.7** | +2.6 | FINAL |
| `equipment` | `IC47_QuiltedJacket` | 2,794 | 7.28 | 15 | 1 | 5.1 | **6.2** | +1.1 | FINAL |
| `equipment` | `IC64_Snowglass_S3` | 3,120 | 5.37 | 17 | 1 | 5.0 | **6.9** | +1.9 | FINAL |
| `homes` | `HOME_A01_Seamstress` | 6,280 | 29.32 | 30 | 2 | 4.0 | **5.6** | +1.6 | FINAL |
| `homes` | `HOME_A02_Fan_Keeper` | 3,304 | 26.96 | 24 | 2 | 4.4 | **6.1** | +1.7 | FINAL |
| `homes` | `HOME_A03_Night_Cook` | 3,820 | 28.91 | 27 | 2 | 4.2 | **5.6** | +1.4 | FINAL |
| `homes` | `HOME_A04_Rock_Inspector` | 3,052 | 26.41 | 27 | 2 | 3.6 | **5.2** | +1.6 | FINAL |
| `homes` | `HOME_A05_Sisters_Stair` | 3,372 | 19.97 | 18 | 2 | 4.0 | **5.7** | +1.7 | FINAL |
| `homes` | `HOME_A06_Blaster` | 3,368 | 23.64 | 24 | 2 | 4.1 | **5.2** | +1.1 | FINAL |
| `homes` | `HOME_B01_Fire_Watcher` | 2,960 | 16.54 | 19 | 2 | 4.0 | **5.4** | +1.4 | FINAL |
| `homes` | `HOME_B02_Voice_Actor` | 4,812 | 23.31 | 24 | 2 | 4.6 | **5.4** | +0.8 | FINAL |
| `homes` | `HOME_B03_Chair_Mechanic` | 2,788 | 16.77 | 18 | 2 | 3.8 | **4.9** | +1.1 | FINAL |
| `homes` | `HOME_B04_Wildlife_Paint` | 2,744 | 14.28 | 19 | 2 | 3.8 | **5.6** | +1.8 | FINAL |
| `homes` | `HOME_B05_Apprentices` | 3,252 | 20.54 | 18 | 2 | 3.8 | **4.9** | +1.1 | FINAL |
| `homes` | `HOME_B06_Producer` | 2,792 | 15.09 | 19 | 2 | 4.2 | **6.5** | +2.3 | FINAL |
| `p10_split` | `P10_SPLIT_A2_BrassGrille_Present` | 2,400 | 3.27 | 9 | 1 | 6.5 | **8.6** | +2.1 | PASS |
| `p10_split` | `P10_SPLIT_A2_CopperGrip_Hooks` | 720 | 4.67 | 12 | 1 | 4.0 | **8.1** | +4.1 | FINAL |
| `p10_split` | `P10_SPLIT_H2_PrintBlock` | 604 | 2.07 | 9 | 1 | 3.1 | **6.6** | +3.5 | FINAL |
| `p10_split` | `P10_SPLIT_Journal` | 1,296 | 9.95 | 15 | 1 | 5.0 | **8.1** | +3.1 | FINAL |
| `shared_valley` | `P10_PA_Outdoor_Horn_Mast_Plinth` | 3,544 | 12.80 | 20 | 1 | 5.1 | **7.4** | +2.3 | FINAL |
| `shared_valley` | `P8_RoadModules` | 1,830 | 18.86 | 19 | 5 | 3.9 | **6.5** | +2.6 | FINAL |
| `shared_valley` | `P8_Vegetation_Cards` | 360 | 0.25 | 5 | 5 | 4.4 | **6.9** | +2.5 | FINAL |
| `shared_valley` | `P8_Wayfinding_Signs_Markers` | 1,470 | 11.23 | 15 | 4 | 4.3 | **7.3** | +3.0 | FINAL |
| `vehicles_wildlife` | `ANIM_ValleyDeer_B04_Hind` | 17,761 | 1.50 | 3 | 1 | 4.5 | **4.2** | -0.3 | FINAL |
| `vehicles_wildlife` | `VEH_A2_Stripped_Hatchback_A` | 160,940 | 59.99 | 69 | 18 | 5.6 | **6.1** | +0.5 | FINAL |
| `vehicles_wildlife` | `VEH_A3_Stripped_Hatchback_B` | 137,676 | 58.40 | 66 | 17 | 5.8 | **5.3** | -0.5 | FINAL |
| `vehicles_wildlife` | `VEH_B2_Stripped_Hatchback_A` | 148,370 | 59.47 | 70 | 18 | 6.3 | **6.1** | -0.2 | FINAL |
| `vehicles_wildlife` | `VEH_B3_Stripped_Hatchback_B` | 161,682 | 59.10 | 66 | 17 | 3.6 | **5.1** | +1.5 | FINAL |

## VFX Flipbooks & Masks (4)

| Asset | Res | Grid | Size (KB) | Border Max α | Iter 1 | Iter 2 | Delta | Verdict |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `VFX_Frost_Breath_Mist_4x4` | 1024x1024 | 4x4 | 170.4 | 0 | 5.4 | **5.6** | +0.2 | FINAL |
| `VFX_Limestone_Dust_Grit_4x4` | 1024x1024 | 4x4 | 848.0 | 0 | 2.5 | **5.9** | +3.4 | FINAL |
| `VFX_Magnetic_Shard_Dust_4x4` | 1024x1024 | 4x4 | 94.0 | 0 | 3.8 | **6.1** | +2.3 | FINAL |
| `VFX_SoundPulse_Square_vs_Round` | 1024x512 | 2x1 | 146.1 | 0 | 5.4 | **8.5** | +3.1 | PASS |

## Honest Notes & Recommended Follow-Up Polish

- **GLB texture payload:** `p78_materials.py` wires `ShaderNodeMix` for AO multiply, which causes Blender's glTF exporter to re-encode textures into large uncompressed RGBA PNGs (~10–35 MB per building, ~59 MB per ART10 vehicle). Packing ORM maps / converting to KTX2 or WebP in-engine will cut VRAM dramatically.
- **Stripped `ART10` hatchbacks (`VEH_*`):** Inherited a `-1.0 m` vertical bound from the upstream `ART10` chassis geometry, leaving the chassis hovering above the grounded cinder blocks in previews. Resetting the internal mesh vertices before engine placement fixes grounding.
- **`ANIM_ValleyDeer_B04_Hind`:** Antlers stripped cleanly and hooves grounded at `z = 0.0`, but the upstream mesh had 1,489 non-manifold edges and flipped UV island patchwork; re-exporting with the armature and dedicated hind coat UVs is recommended.
- **Buildings & Hero Homes:** All 33 architectural assets carry clean semantic hierarchies, real PBR image maps, and `0` non-manifold edges on hero homes, while staying honest about needing denser interior clutter / architectural trim to pass the `8.2` AAA bar.
