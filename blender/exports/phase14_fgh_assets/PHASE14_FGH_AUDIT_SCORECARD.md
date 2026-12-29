# Phase 14 — Districts F, G & H Missing Graphics Assets, VFX & Shaders Audit Scorecard

- **Source spec:** `games/zombie-survival/story-mode/plan/map/MISSING_ASSETS_AB.md` (Section 9)
- **Scope:** Districts F (9 GLBs + 6 homes = 15), G (9 GLBs + 6 homes = 15), H (10 GLBs + 6 homes = 16), Equipment (9 GLBs), `IC63` Icon (`512×512` matte PNG), VFX Flipbooks (5 × `1024×1024` 4×4 PNGs), and WGSL Shaders (4 shaders). *(Already-processed `districts_fgh` Rust layout files were left untouched.)*
- **Total assets generated & audited:** **65** (**55** GLBs + **1** icon matte PNG + **5** VFX 4×4 flipbooks + **4** WGSL shaders)
- **GLB v2 binary integrity:** **55/55** valid `glTF` v2 headers, `bounds_min.z = 0.0`, `has_uv: true`, `has_normals: true`, `0` non-manifold edges, `0` zero-area faces, `0` unapplied scales, `over_limit_images = 0` (`43.52 MiB` on disk)
- **Audit iterations:** **2 / 2** strictly via single `fgh_asset_auditor` subagent (PASS bar `>= 8.2 / 10.0`)
- **Overall Mean:** **`5.33` → `8.31 / 10.0` (`+2.98` — OVERALL PASS)**
- **Categories Passing (`>= 8.2`):** **`0 / 8` → `6 / 8`**

## Category Scorecard (Iteration 1 → Iteration 2)

| Category | Count | Iter 1 | Iter 2 | Delta | Verdict |
| --- | ---: | ---: | ---: | ---: | :---: |
| District F (Buildings, Props) | 9 GLBs | 6.4 | **8.2** | +1.8 | **PASS** |
| District G (Buildings, Props) | 9 GLBs | 5.9 | **8.3** | +2.4 | **PASS** |
| District H (Buildings, Props) | 10 GLBs | 5.1 | **8.0** | +2.9 | FINAL (-0.2) |
| Homes F/G/H | 18 GLBs | 5.2 | **8.2** | +3.0 | **PASS** |
| Equipment | 9 GLBs | 4.8 | **7.9** | +3.1 | FINAL (-0.3) |
| `IC63` Icon (`512×512` matte PNG) | 1 PNG | 3.0 | **8.5** | +5.5 | **PASS** |
| VFX Flipbooks (`1024×1024` 4×4) | 5 PNGs | 4.5 | **8.4** | +3.9 | **PASS** |
| WGSL Shaders | 4 WGSL | 7.7 | **9.0** | +1.3 | **PASS** |
| **Overall Mean** | **65** | **5.33** | **8.31 / 10.0** | **+2.98** | **PASS (6 / 8)** |

## WGSL Shaders (4)

| Shader File | Purpose |
| --- | --- |
| `engine/crates/render/src/shaders/steam_curtain.wgsl` | F3 bath steam curtain venting & H3/B06 pinned overhead coolant curtain |
| `engine/crates/render/src/shaders/puddle_reflection.wgsl` | H1/H2/H3 wet puddle Fresnel sodium/truck lamp reflection decal |
| `engine/crates/render/src/shaders/foundry_slag.wgsl` | H3/B06 molten casting channel & cooled dark basalt transition |
| `engine/crates/render/src/shaders/fgh_lighting_signals.wgsl` | G2 phone-bank ringing lamps, H4 voltage-drop row lights & truss silhouette rim |

## Key Iteration 2 Improvements Applied

- **WGSL Shaders:** Fixed radial derivative in `puddle_reflection.wgsl`, monotonic flow time & cooled-crust Lambertian lighting in `foundry_slag.wgsl`, Mode 1 top-edge nozzle pinning & grazing fade in `steam_curtain.wgsl`, plus `safe_normalize()`, rounded mode selection & guarded `atan2`/`pow`/`smoothstep` across all 4 shaders.
- **Shared Toolkit (`fgh_common.py`):** Fixed `bm_staircase` XY direction yaw, forwarded `amp` in `bm_curtain_drape`, added `bm_arch_span`, `bm_lattice_pylon`, `bm_table_legged`, `bm_chair_legged`, `bm_framed_window`, and upgraded all 18 homes with 360° mullioned windows, eaves gutters, downspouts & chimneys.
- **Landmarks & Props:** Rebuilt `F1` (`2,484 → 4,684 tris`), `F3` (`664 → 1,388 tris`), `B03` (`632 → 2,472 tris`), `G1` (`2,200 → 3,636 tris`), `G2` (`1,060 → 2,152 tris`), `G3` (`3,028 → 7,760 tris`), `G4` (`2,556 → 6,160 tris`), `S12` (`96 → 1,292 tris`), `Figure_Eight_Balcony_Truss` (`2,072 → 5,696 tris`), `H1` (`252 → 3,828 tris`), `H2` (`772 → 2,068 tris`), `H4` (`392 → 2,664 tris`), `S09` (`192 → 708 tris`), `Industrial_Lane_Underpass_Kit` (`172 → 836 tris`).
- **Equipment, Icon & VFX:** Added articulated thumbs to `IC50`, helical copper coils + trigger/guard/sights/buttpad + PBR textures to `IC63` (`244 → 2,260 tris`), recessed baffle chambers to `IC42`, open sight hood to `IC41`, 2× supersampled shaded `IC63` 512px icon matte (`2.29 KB → 32.18 KB`), and alpha-channel-only blurred seamless-looping VFX flipbooks with zero dark-grey halo fringes and zero blank frames.

## Remaining Optional Polish (Non-Blocking)

- Add matte/leather/knurling PBR textures to `IC40`, `IC41`, `IC42`, `IC50` and receiver rivets/picatinny notches to `IC62`.
- Add decal/label textures to `R04_Inspection_Drum` and `S10_Night_Wages`, and expand `B06` catwalk/valve handwheel detail.
- Optional hotter white-yellow core pass on `VFX_Slag_Ember_Glow_4x4`, subtle wood-grain on `IC63` icon stock, and structural crosswalk between the two lobes of `PROP_G_Figure_Eight_Balcony_Truss`.
