# Phase 13 — Districts C, D & E Missing Graphics Assets, VFX & Shaders Audit Scorecard

- **Source spec:** `games/zombie-survival/story-mode/plan/map/MISSING_ASSETS_AB.md` (Sections 5, 6 VFX/Shaders, 8.1–8.5)
- **Scope:** Districts C (14 GLBs), D (16 GLBs), E (17 GLBs), Equipment (5 GLBs), VFX Flipbooks (5 PNGs), and WGSL Shaders (4 shaders). *(Districts F, G, H explicitly excluded.)*
- **Total assets generated & audited:** **61** (**52** GLBs + **5** VFX 4×4 flipbooks + **4** WGSL shaders)
- **GLB v2 binary integrity:** **52/52** valid `glTF` v2 headers, `0` non-manifold edges, `0` zero-area faces, `0` unapplied scales
- **Audit iterations:** **2 / 2** strictly via single `cde_asset_auditor` subagent (PASS bar `>= 8.2 / 10.0`)
- **Mean score:** **6.75** → **7.97 / 10.0** (**+1.22**)
- **PASS (`>= 8.2`):** **2 / 61** (3.3%) → **19 / 61** (31.1%)

## Category Summary (Iteration 1 → Iteration 2)

| Category | Count | Iter 1 Mean | Iter 2 Mean | Delta | Iter 1 Pass | Iter 2 Pass (`>= 8.2`) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| District C (Buildings, Props & Homes) | 14 | 6.93 | **7.96** | +1.03 | 0 | **3** |
| District D (Buildings, Props & Homes) | 16 | 6.61 | **7.89** | +1.28 | 0 | **4** |
| District E (Buildings, Props & Homes) | 17 | 6.24 | **7.72** | +1.48 | 0 | **2** |
| Equipment GLBs | 5 | 6.88 | **8.14** | +1.26 | 0 | **2** |
| VFX Flipbooks (`1024×1024` 4×4) | 5 | 7.62 | **8.28** | +0.66 | 2 | **4** |
| WGSL Shaders | 4 | 7.65 | **8.75** | +1.10 | 0 | **4** |
| **Overall** | **61** | **6.75** | **7.97 / 10.0** | **+1.22** | **2 / 61** | **19 / 61** |

## 3D GLB Assets — District C (14)

| Asset ID | Tris (I1→I2) | Size (MB) | Iter 1 | Iter 2 | Delta | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `BLDG_C1_Resort_gate` | 2,692 | 11.26 | 7.6 | **8.2** | +0.6 | PASS |
| `BLDG_C2_Lake_infirmary` | 1,868 | 11.11 | 7.2 | **7.9** | +0.7 | FINAL |
| `BLDG_C3_Drowned_hotel` | 8,288→9,332 | 11.56 | 7.8 | **8.7** | +0.9 | PASS |
| `BLDG_C4_Cable_landing` | 1,740 | 7.53 | 7.3 | **7.8** | +0.5 | FINAL |
| `BLDG_C5_Lost_luggage` | 3,288 | 10.84 | 7.5 | **8.0** | +0.5 | FINAL |
| `PROP_C_S21_Vacancy` | 536 | 11.49 | 6.4 | **7.2** | +0.8 | FINAL |
| `PROP_C_S22_No_Ballast` | 1,644 | 7.25 | 7.4 | **8.0** | +0.6 | FINAL |
| `PROP_C_B05_Pool_Arena_Rig` | 2,408 | 7.73 | 7.7 | **8.3** | +0.6 | PASS |
| `HOME_C01_Stair_Flood_Towels` | 2,224→2,688 | 10.48 | 6.5 | **8.0** | +1.5 | FINAL |
| `HOME_C02_Boat_Painter` | 1,328→1,792 | 10.97 | 6.4 | **7.9** | +1.5 | FINAL |
| `HOME_C03_Drying_Prints` | 1,404→1,868 | 11.02 | 6.4 | **8.0** | +1.6 | FINAL |
| `HOME_C04_Tea_Chest_Step` | 1,328→1,792 | 10.61 | 6.2 | **7.8** | +1.6 | FINAL |
| `HOME_C05_Split_Paddle` | 1,452→1,916 | 11.01 | 6.3 | **7.8** | +1.5 | FINAL |
| `HOME_C06_Tilted_Bath_Plug` | 1,436→1,900 | 10.76 | 6.3 | **7.9** | +1.6 | FINAL |

## 3D GLB Assets — District D (16)

| Asset ID | Tris (I1→I2) | Size (MB) | Iter 1 | Iter 2 | Delta | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `BLDG_D1_Crest_house` | 1,508→1,836 | 5.53 | 6.4 | **8.3** | +1.9 | PASS |
| `BLDG_D2_Counterweight_hall` | 9,104 | 5.23 | 8.0 | **8.6** | +0.6 | PASS |
| `BLDG_D3_Penstock_stairs` | 5,472 | 6.10 | 7.8 | **8.5** | +0.7 | PASS |
| `BLDG_D4_Master_relay_Interior` | 5,788→5,920 | 9.61 | 6.0 | **7.7** | +1.7 | FINAL |
| `BLDG_D_Arrival_Hut_8Lamps` | 1,312 | 9.07 | 7.1 | **7.9** | +0.8 | FINAL |
| `BLDG_D5_Gauge_shed` | 2,136 | 9.85 | 7.2 | **8.0** | +0.8 | FINAL |
| `PROP_D_S23_Red_Stripe` | 288 | 5.34 | 6.0 | **7.0** | +1.0 | FINAL |
| `PROP_D_S24_Spare_Voice` | 980 | 7.09 | 7.0 | **7.9** | +0.9 | FINAL |
| `PROP_D_R07_Contrary_Flag` | 160 | 4.44 | 6.1 | **7.0** | +0.9 | FINAL |
| `PROP_D_B08_Choir_Gantry_Rig` | 7,792→7,968 | 6.21 | 7.6 | **8.8** | +1.2 | PASS |
| `HOME_D01_String_Meter_Wall` | 1,340→1,616 | 10.97 | 6.3 | **8.0** | +1.7 | FINAL |
| `HOME_D02_Rope_Seat_Hatch` | 752→1,028 | 10.73 | 6.0 | **7.7** | +1.7 | FINAL |
| `HOME_D03_Diversion_Clock` | 612→888 | 10.15 | 5.9 | **7.6** | +1.7 | FINAL |
| `HOME_D04_Valve_Wheel_Table` | 932→1,208 | 10.37 | 6.2 | **7.8** | +1.6 | FINAL |
| `HOME_D05_Balcony_Scaffold` | 832→1,108 | 10.16 | 6.1 | **7.7** | +1.6 | FINAL |
| `HOME_D06_Brass_Diver_Mask` | 808→1,084 | 10.16 | 6.1 | **7.8** | +1.7 | FINAL |

## 3D GLB Assets — District E (17)

| Asset ID | Tris (I1→I2) | Size (MB) | Iter 1 | Iter 2 | Delta | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `BLDG_E1_Spoil_camp` | 816 | 7.85 | 6.8 | **7.6** | +0.8 | FINAL |
| `BLDG_E2_Survey_rim` | 608→764 | 5.29 | 5.4 | **7.7** | +2.3 | FINAL |
| `BLDG_E3_White_pit` | 992 | 5.18 | 6.8 | **7.7** | +0.9 | FINAL |
| `BLDG_E4_Sump_shaft` | 1,148→1,636 | 4.80 | 5.6 | **8.2** | +2.6 | PASS |
| `BLDG_E5_Lime_weighbridge` | 2,116 | 6.70 | 7.2 | **8.1** | +0.9 | FINAL |
| `PROP_E_S15_White_Dog` | 860 | 1.17 | 6.8 | **7.6** | +0.8 | FINAL |
| `PROP_E_S16_Measure_Twice` | 220 | 4.43 | 6.3 | **7.2** | +0.9 | FINAL |
| `PROP_E_R05_Mirror_Glint_Stone` | 132 | 0.32 | 6.5 | **7.5** | +1.0 | FINAL |
| `PROP_E_B09_Pit_Rig_And_Clasps` | 860→1,912 | 5.63 | 5.5 | **8.4** | +2.9 | PASS |
| `PROP_E_Overhead_Rock_Cradle` | 920 | 6.06 | 6.4 | **7.4** | +1.0 | FINAL |
| `PROP_E_Rim_Bridge_Trestle` | 1,052 | 6.06 | 7.1 | **7.9** | +0.8 | FINAL |
| `HOME_E01_Dated_Medical_Jars` | 744→988 | 6.78 | 6.1 | **7.8** | +1.7 | FINAL |
| `HOME_E02_Holiday_Survey_Maps` | 592→836 | 6.38 | 6.0 | **7.7** | +1.7 | FINAL |
| `HOME_E03_Cellar_Seam_Blanket` | 692→936 | 6.87 | 5.9 | **7.6** | +1.7 | FINAL |
| `HOME_E04_Homemade_Chess_Set` | 712→956 | 6.37 | 5.9 | **7.6** | +1.7 | FINAL |
| `HOME_E05_Half_Dry_Bed` | 612→856 | 7.06 | 5.9 | **7.6** | +1.7 | FINAL |
| `HOME_E06_Jammed_Dog_Flap` | 644→888 | 6.37 | 5.9 | **7.6** | +1.7 | FINAL |

## Equipment GLBs (5)

| Asset ID | Tris (I1→I2) | Size (MB) | Iter 1 | Iter 2 | Delta | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `IC32_Descent_Kit` | 1,348→1,520 | 5.41 | 7.2 | **8.6** | +1.4 | PASS |
| `IC36_Door_Brace` | 192→208 | 4.24 | 6.4 | **7.6** | +1.2 | FINAL |
| `IC31_Survey_Lens` | 1,104→1,400 | 6.09 | 6.6 | **8.7** | +2.1 | PASS |
| `IC51_Climber_Gloves` | 544 | 2.31 | 7.1 | **7.9** | +0.8 | FINAL |
| `IC53_Chalk_Pouch` | 492 | 5.65 | 7.1 | **7.9** | +0.8 | FINAL |

## VFX Flipbooks (5)

| Asset ID | Res | Grid | Size (KB) | Border Max α | Iter 1 | Iter 2 | Delta | Verdict |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `VFX_Lake_Shore_Ripples_4x4` | 1024×1024 | 4×4 | 595.9 | 0 | 6.6 | **8.3** | +1.7 | PASS |
| `VFX_Dam_Spillway_Mist_4x4` | 1024×1024 | 4×4 | 414.4 | 0 | 8.2 | **8.4** | +0.2 | PASS |
| `VFX_Choir_Warning_Pulse_4x4` | 1024×1024 | 4×4 | 400.4 | 0 | 7.7 | **8.5** | +0.8 | PASS |
| `VFX_Chalk_Dust_Cloud_4x4` | 1024×1024 | 4×4 | 398.6 | 0 | 8.2 | **8.4** | +0.2 | PASS |
| `VFX_Sump_Water_Bands_4x4` | 1024×1024 | 4×4 | 177.1 | 0 | 7.4 | **7.8** | +0.4 | FINAL |

## WGSL Shaders (4)

| Shader File | Lines (I1→I2) | Iter 1 | Iter 2 | Delta | Verdict |
| --- | ---: | ---: | ---: | ---: | --- |
| `engine/crates/render/src/shaders/grass_bend.wgsl` | 105→127 | 7.8 | **8.8** | +1.0 | PASS |
| `engine/crates/render/src/shaders/snowdrift.wgsl` | 83→96 | 7.6 | **8.7** | +1.1 | PASS |
| `engine/crates/render/src/shaders/vfx_particles.wgsl` | 84→99 | 8.0 | **9.0** | +1.0 | PASS |
| `engine/crates/render/src/shaders/water_cde.wgsl` | 87→129 | 7.2 | **8.5** | +1.3 | PASS |

## Honest Notes & Remaining Optional Polish

- **Roof gable infill (`HOME_C*`, `HOME_D*`, `HOME_E*`):** Raising the corrugated roof resolved wall-roof clipping cleanly, leaving small open triangular gable gaps under the raised slope.
- **`BLDG_D4_Master_relay_Interior` & `BLDG_E2_Survey_rim`:** Pull the two yellow benches in `D4` inward ~0.25 m clear of the back wall; add a darker slate/timber border on `E2`'s `LONG NOON` plinth for contrast against the bright chalk slab.
- **GLB texture payload:** Embedded RGBA PNGs remain ~4.4–11.6 MB per architectural GLB; ORM channel packing / KTX2 conversion at engine ingest will cut runtime VRAM significantly.
- **Post-audit micro-fix applied:** Updated `grass_bend.wgsl:104` to `in.instance_pos.y + 0.02 * h` so blade roots remain strictly planted at ground level.
