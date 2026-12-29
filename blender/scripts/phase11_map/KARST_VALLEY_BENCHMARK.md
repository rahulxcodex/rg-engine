# Karst Valley full 8 × 6 km master map benchmark

Extends the benchmark workflow in `DISTRICT_BENCHMARK.md` (PR #39 `crown-mine`, `DISTRICTS_BCDE_BENCHMARK.md`, `DISTRICTS_FGH_BENCHMARK.md`, and `DISTRICTS_IJKL_BENCHMARK.md`) to the **complete unified 8 × 6 km Karst Valley master scene** spanning all 12 districts (**A–L**).

## Summary of verified results

| Measure | Value | Notes |
|---|---:|---|
| Map extent | 8 × 6 km (48.0 km²) | Exact 4 × 3 grid of 2 × 2 km districts (`A–L`) |
| 100 m tiles | 4,800 | `KarstValley_<east>_<north>_<lod>`, 0 duplicate / 0 missing |
| Tiles @ 1 m interior spacing | 1,814 | Routes & site corridors |
| Tiles @ 2 m interior spacing | 1,075 | Mid-distance buffers |
| Tiles @ 5 m interior spacing | 1,911 | Outer terrain |
| Max shared-edge seam error | `0.000000 m` | C¹ smoothstep blending across all 5 internal block boundaries |
| Continuous ground masks | 7 | `Ballast`, `Road`, `Drainage`, `Moss`, `Litter`, `Apron`, `Dust` |
| Mountain horizon layers | 3 | `KarstRim 0..2` |
| Regional fog volumes | 4 | Highland AB, Lake/Dam CDE, Civic/Foundry FGH, Lowland/Sea IJKL |
| `BLDG_` / `HOME_` / `VEH_` | 61 / 72 / 111 | 60 anchors + `BLDG_D_Arrival_Hut_8Lamps`; 6×12 homes; 105 real + 6 `GenericStandIn` |
| Cross-district edges | 18 | Matched verbatim to `src/valley/routes.rs` |
| Infected encounter units | 185 | Across all 49 encounters using all 10 `INF01–INF10` GLBs |
| Extra props & equipment | 44 | Includes all 13 Phase 14 F/G/H props/kits & 9 equipment GLBs |
| `MISSING_` / `PAD_` / `PULLOUT_` | 0 | Verified dynamically in Blender |
| Total linked scatter instances | 273,981 | Seed `2026` (debris seed `84`) |
| Packed master | `blender/masters/phase11_map/Karst_Valley_8x6km.blend` | ~1.2 GiB compressed, Blender 4.0.2 |

### Categorized scatter breakdown (seed: 2026)

| Canopy | Saplings | Snags | Understory | Rocks | Debris | Total |
|---:|---:|---:|---:|---:|---:|---:|
| 71,642 | 23,908 | 20,484 | 65,157 | 43,212 | 49,578 | 273,981 |

## Texture budget note

- All standalone district GLBs in `blender/exports/phase12..15` remain at their full validated resolution (**1024 px** colour/normal/emissive, **512 px** dedicated ORM/roughness, **0** over-limit images).
- Inside the combined 48 km² `Karst_Valley_8x6km.blend` master only, `MAX_IMPORT_TEX = 256` is applied during GLB import so all **245 unique GLBs** (213 initial + 32 patched F/G/H props/equipment/infected) fit simultaneously inside a 15 GiB RAM host while preserving 100% of geometry, materials, UVs, tiles, seams, and scatter.

## Missing / stand-in assets status

1. **6 `GenericStandIn` vehicles in Districts F, G & H** (`games/zombie-survival/story-mode/src/valley/districts_fgh.rs`):
   - `VEH_F2_CarA`, `VEH_F3_CarB`, `VEH_G2_CarA`, `VEH_G3_CarB`, `VEH_H2_CarA`, `VEH_H3_CarB` all reuse `blender/exports/p6_art10_west_road_hatchback.glb`. They are valid real GLBs on disk, flagged as stand-ins pending bespoke district variants.
2. **Audio takes (`missing.tsv`):** **0 missing** (`games/zombie-survival/story-mode/assets/audio/second-bell/missing.tsv` contains only the header row).
3. **`second_bell_phase1` weapons & mattes:**
   - All **6 GLBs** (`ic61`–`ic65` + `resonance_ceramic_reader.glb`) exist in `games/zombie-survival/blender/exports/second_bell_phase1/`.
   - All **6 icon mattes** (`icon_512_matte.png`, RGBA 512×512) now exist (`resonance_ceramic_reader/icon_512_matte.png` generated from its RGBA source alpha).

## Independent sub-agent audit & fixes applied

Audited read-only by `Karst Valley Map Auditor` (initial verdict: **Pass with issues, 7.0/10**). Fixes applied in the same turn:

- **Fixed (Critical):** Re-grounded all **15 J/K/L anchors** (`ground_anchor_z`) so none sit buried below terrain (previously up to −5.64 m at `K1`); `L2` stays at `0.35 m` above the `0.0 m` tide datum.
- **Fixed (Critical):** Added `spawn_encounters` and spawned all **185 infected units** across all **49 encounters** (`INF01–INF10`).
- **Fixed (Medium):** Ported all **13 Phase 14 F/G/H props/arena rigs/kits** and **9 Phase 14 equipment pickups** (`+22` added props, `44` total).
- **Fixed (Medium):** Generated missing `resonance_ceramic_reader/icon_512_matte.png` (`RGBA 512×512`).
- **Fixed (Low):** Synced `B4->C1` evidence string in `export_valley_layout.py` verbatim with `routes.rs:100`; expanded `exclude_pt()` for arrival hut, dam crest, NPCs, bosses, extra props, and PA masts; made `placeholder_count` dynamic; made `--stage terrain` idempotent.
- **Open (unmeasured / follow-up):** Cycles review PNG renders for the 5 valley cameras, bespoke replacements for the 6 F/G/H `GenericStandIn` hatchbacks, Khronos glTF Validator CLI, and runtime VRAM/frame-time profiling.

## Reproduce

```sh
python3 blender/scripts/phase11_map/export_valley_layout.py
blender -b --python-exit-code 1 -P blender/scripts/phase11_map/build_karst_valley_map.py -- --build-only --stage assets
blender -b --python-exit-code 1 -P blender/scripts/phase11_map/build_karst_valley_map.py -- --build-only --stage terrain --dense-scatter 120 --coarse-scatter 38
blender -b blender/masters/phase11_map/Karst_Valley_8x6km.blend \
  --python-exit-code 1 -P blender/scripts/phase11_map/check_district_map.py -- \
  --tiles 4800 --bldg 61 --home 72 --veh 111 --min-instances 120000 --prefix KarstValley
cargo test -p second-bell --test districts_ab --test districts_cde --test districts_fgh --test districts_ijkl
```
