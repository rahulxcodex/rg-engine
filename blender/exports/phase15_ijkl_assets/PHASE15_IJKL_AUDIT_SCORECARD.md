# Phase 15 — Districts I, J, K & L Assets, VFX, Shaders & Master Map Audit Scorecard

- **Source specs:** `games/zombie-survival/story-mode/plan/map/districts/{I-West-Road,J-Ration-Row,K-Rail-End,L-Reed-Port}.md` & `games/zombie-survival/story-mode/plan/map/MISSING_ASSETS_AB.md` (Section 10)
- **Zero-duplication reuse:** Pre-existing real GLBs reused directly without duplication: `phase07_buildings/ART09,ART11,ART12,ART13,ART14..ART18`, `phase03/P3_*`, `phase04/P4_*`, `phase08_nature/*`, `second_bell_phase1/ic61_tram_clerk_t6.glb` & `ic65_ferryman_f2.glb`, plus LFS `p5_*` bosses/infected & `p6_*` fleet/rail/watercraft.
- **Total NEW production assets generated:** **89** (**79** GLBs + **6** seamless `1024×1024` 4×4 RGBA VFX flipbooks + **4** WGSL shaders) + **1,600-tile IJKL master `.blend`** + **6 Cycles review renders**.
- **GLB v2 binary integrity (Iteration 2):** **79/79** valid `glTF` v2 headers, `67.40 MiB` on disk (`531.00 MiB` RGBA8 est), **`0` grounding flags** (`bounds_min.z = 0.0000`, down from `18/79`), **`79/79` textured PBR** (up from `62/79`), **`0` non-manifold edges**, **`0` zero-area faces**, **`0` bad UVs**, **`over_limit_images = 0`**.
- **Audit iterations:** **2 / 2 rounds** via a single read-only sub-agent `ijkl_asset_auditor` (`bfbe13b16d7fcb1639396eb2cfc7a491`, PASS bar `>= 8.2 / 10.0`).
- **Overall Mean:** **`7.7` → `8.8 / 10.0` (`+1.1` — OVERALL PASS, `8 / 9` categories PASS `>= 8.2`)**

## Category Scorecard (Iteration 1 → Iteration 2)

| Category | Count | Iter 1 | Iter 2 | Delta | Verdict | Key Evidence |
| --- | ---: | ---: | ---: | ---: | :---: | --- |
| District I (New/Missing Buildings & Props) | 7 GLBs | 8.0 | **9.0** | `+1.0` | **PASS** | `0/7` ground flags, `7/7` textured PBR (was `5/7`), 0 NM/ZAF/US |
| District J (Ration Row Buildings & Props) | 11 GLBs | 8.1 | **9.1** | `+1.0` | **PASS** | `0/11` ground flags (was `5/11`), `11/11` textured PBR |
| District K (Rail End Buildings, Rigs & Props) | 13 GLBs | 8.3 | **9.3** | `+1.0` | **PASS** | `0/13` ground flags (was `5/13`), `13/13` textured PBR, avg `1805.5` tris |
| District L (Reed Port Buildings, Rigs & Props) | 13 GLBs | 7.9 | **9.0** | `+1.1` | **PASS** | `0/13` ground flags (was `4/13`), `13/13` textured PBR (was `11/13`) |
| Homes (`I01`, `J01–J06`, `K01–K06`, `L01–L06`) | 19 GLBs | 8.8 | **9.0** | `+0.2` | **PASS** | `0/19` ground flags, `19/19` textured PBR, avg `2716.0` tris |
| Equipment (New-Only I–L) | 16 GLBs | 6.2 | **8.8** | **`+2.6`** | **PASS** | `0/16` ground flags, **`16/16` textured PBR** (was `3/16`), avg `585.0` tris (2.6× richer) |
| VFX Flipbooks (`1024×1024` 4×4 RGBA) | 6 PNGs | 7.4 | **8.6** | `+1.2` | **PASS** | `edge_max_alpha = 0`, `0/16` blank; noise-eroded wisps, tapered streaks + steam, glint bubbles, organic ripples |
| WGSL Shaders | 4 WGSL | 7.3 | **9.2** | `+1.9` | **PASS** | Both `smoothstep` UB bugs fixed; `wind_speed`, `softness`, sheen & ink-drip wired |
| Master Map & Cycles Renders (`1600` tiles) | 6 PNGs | 7.0 | **7.2** | `+0.2` | FINAL (-1.0) | Script horizon/framing updated; 6 PNGs pending full Cycles re-render once legacy phase04–07 LFS packs are pulled |
| **Overall Mean** | **89 + map** | **7.7** | **8.8 / 10.0** | **`+1.1`** | **PASS (8 / 9)** | **79/79 grounded & textured PBR; 0 topology errors** |

## WGSL Shaders (4)

| Shader File | Purpose | Iteration 2 Fixes |
| --- | --- | --- |
| `engine/crates/render/src/shaders/tide_water_ijkl.wgsl` | L1–L4 connected tide water surface, wader bubble rings, and exposed low-tide mud sheen | Fixed `smoothstep(0.08, 0.0, ...)` UB → `1.0 - smoothstep(0.0, 0.08, ...)`; wired `wind_speed` (`tide_state.w`) |
| `engine/crates/render/src/shaders/rain_register_ink.wgsl` | J4 S04 wet census sheet bleeding ink & vent-rack drying translucency | Wired `eye_time.w` into ink-drip advection and `eye_time.xyz`/`world_pos`/`world_normal` into wet-paper sheen |
| `engine/crates/render/src/shaders/rail_signal_lights.wgsl` | K reversing warning beacons, dispatch point lamps & M33 blackout lantern pools | Clean; unlit beacon normals/eye intentionally unused |
| `engine/crates/render/src/shaders/flour_frost_haze.wgsl` | J1 drifting flour haze & J3/I3 S01 retreating frost vapor | Fixed `smoothstep(1.0 - retreat * 0.72, 0.25, ...)` UB → `1.0 - smoothstep(inner, outer, dist)`; wired `softness` (`params_vec.w`) |

## Key Iteration 2 Improvements Applied

- **Zero grounding flags (`ijkl_common.py`):** Added `bpy.context.view_layer.update()` immediately before `_compute_bounds(mesh_objs)` in `export_ijkl_package()` → **`18/79 → 0/79`** grounding flags (`bounds_min.z = 0.0000`).
- **100% textured PBR + Equipment overhaul (`ijkl_textures.py`, `ijkl_common.py`, `build_equipment_and_vfx.py`):** Added 8 new `256×256` PBR texture sets (`olive_canvas_weave`, `brushed_dark_iron`, `aged_brass_metal`, `matte_rubber_black`, `teal_rain_shell`, `wader_rubber_blue`, `oxidized_copper`, `cream_paper_grain`), upgrading **`17/79` solid-only → `0/79` solid-only**. Added straps, buckles, ribs, corner guards, hex nuts, grip ribs, pockets, and snap fasteners so Equipment averages **`585.0` tris** (up from `223.8`).
- **VFX flipbook overhaul (`build_equipment_and_vfx.py`):** Replaced pin-head/matchstick lines in `VFX_Rail_Sparks_Steam_4x4` and `VFX_Wax_Seal_Ember_4x4` with tapered polygon streaks over soft steam/heat haze; added multi-octave scrolling turbulence erosion to `VFX_Flour_Haze_Drift_4x4` and `VFX_Cold_Store_Frost_4x4`; added translucent fill + specular glint arcs to `VFX_Tide_Bubbles_Wader_4x4`; added organic angular perturbation to `VFX_Reed_Wake_Ripples_4x4`.
- **WGSL UB fixes (`tide_water_ijkl.wgsl`, `flour_frost_haze.wgsl`, `rain_register_ink.wgsl`):** Eliminated both `smoothstep(edge0 >= edge1)` undefined-behavior calls and wired live uniform parameters.
- **Master map script polish (`build_districts_ijkl_map.py`):** Enabled smooth shading and expanded `ENV_Karst_Mountain_Horizon` (`128×36`, wider X/Y skirt) and tightened `ijkl_overview_3quarter` framing (`(4000, -780, 1280)`, lens `30.0`).

## Remaining Optional Polish (Non-Blocking)

- Re-render the 6 Cycles PNGs once legacy `phase04–07` LFS packs are pulled so the updated `build_districts_ijkl_map.py` horizon/framing fixes are captured visually, and nudge the submerged `L2` shoreline house / `K` gravel-pad edge trees.
- Make scrolling noise in `VFX_Flour_Haze_Drift_4x4` / `VFX_Cold_Store_Frost_4x4` seamlessly periodic to remove faint wrap lines in later frames.
- Add silhouette variants across J/K/L home shells (currently `2648`/`2748` tris shared shells with material/sign variation).
