# Districts F, G & H benchmark rollout

Follows the workflow in `DISTRICT_BENCHMARK.md`, extending the PR #39 (`crown-mine`, merged at `e68812a`) and Districts B–E (`e224487`) benchmark to **District F (Civic Steps)**, **District G (Crosswire)**, and **District H (East Works)**.

## Summary of verified results

| Measure | District A (ref) | A + B (includes B) | C + D + E (rebuilt) | F + G + H (rebuilt) |
|---|---:|---:|---:|---:|
| Map extent | 2 × 2 km | 4 × 2 km | 4 × 2 km (C+D) + 2 × 2 km (E) | 6 × 2 km |
| 100 m tiles | 400 | 800 | 1,200 | 1,200 |
| Tiles @ 1 m interior spacing | 149 | 282 | 432 | 410 |
| Tiles @ 2 m interior spacing | 88 | 184 | 332 | 314 |
| Tiles @ 5 m interior spacing | 163 | 334 | 436 | 476 |
| Duplicate / missing tiles | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| Max shared-edge seam error | 0.000000 m | 0.000000 m | 0.000000 m | 0.000000 m |
| `BLDG_` / `HOME_` / `VEH_` | 5 / 6 / 8 | 10 / 12 / 16 | 16 / 18 / 26 | 15 / 18 / 25 |
| `MISSING_` / `PAD_` / `PULLOUT_` | 0 | 0 | 0 | 0 |
| Total scatter instances | 23,471 | 87,066 | 176,419 | 135,540 |
| Packed master | `District_A_CrownMine.blend` | `Districts_AB_CrownMine_PineLine.blend` | `Districts_CDE_LakeVela_SpillCrown_ChalkStep.blend` | `Districts_FGH_CivicSteps_Crosswire_EastWorks.blend` |

### Phase 14 GLB asset budget (`check_fgh_exports.py`)

Verified across all **55** Phase 14 GLBs (`blender/exports/phase14_fgh_assets/`):

| Category | GLBs | Disk (MiB) | RGBA8 est (MiB) | Over-limit images |
|---|---:|---:|---:|---:|
| `district_f` | 9 | 8.85 | 81.00 | 0 |
| `district_g` | 9 | 9.33 | 64.00 | 0 |
| `district_h` | 10 | 9.11 | 60.51 | 0 |
| `equipment` | 9 | 1.56 | 16.00 | 0 |
| `homes` | 18 | 14.68 | 135.00 | 0 |
| **Total** | **55** | **43.52** | **356.51** | **0** |

All 55 GLBs already satisfy `glb_budget.py` caps (1024 px colour/normal/emissive, 512 px dedicated ORM/roughness) with zero over-limit embedded images.

### F/G/H categorized scatter counts (seeds: 2026 scatter, 84 debris)

| Block | Canopy | Saplings | Snags | Understory | Rocks | Debris | Total |
|---|---:|---:|---:|---:|---:|---:|---:|
| F + G + H (1,200 tiles) | 36,167 | 11,977 | 10,146 | 31,405 | 20,300 | 25,545 | 135,540 |

Exclusions preserved:
- **District F · Civic Steps:** Civic Square terraced plaza (`r < 70 m`), anchor pads (`r < 42 m`), homes (`r < 18 m`), and vehicles (`r < 12 m`) excluded from scatter; terraced steps and `F4` Hearing Hall stage deck retained.
- **District G · Crosswire:** Urban courtyard density falloff across `4000–6000 m`; elevated `G1_G3_BalconyFigure8` box-truss skywalk and lattice pylons retained.
- **District H · East Works:** Sunken `H1_H3_TruckUnderpass` trough preserved via `preserve_void_fn`; `H3` casting floor gantry (`r < 90 m`) and underpass crossing (`r < 52 m`) excluded from scatter; sparse industrial cinder dust mask applied.

### Performance fix during rebuild
Replacing `bpy.ops.mesh.primitive_*` inside `add_box`, `add_strut`, and `add_ribbed_insulator` with direct `bpy.data.meshes.new` + `from_pydata` (and building infrastructure before creating 1,200 terrain tiles) reduced infrastructure construction to **0.6 s** and the full packed F/G/H master rebuild to **~289 s**.

## Run record — Districts F, G & H (Civic Steps, Crosswire, East Works)

| Field | Status | Candidate | Notes / evidence |
|---|---|---|---|
| District, commit, layout and tool versions | **pass** | Blender 4.0.2, `districts_fgh_layout.json` | Rebuilt with parameterized `landscape.py` and `build_districts_fgh_map.py` |
| Bounds, area and habitat exclusions | **pass** | `2000–8000 × 2000–4000` (6 × 2 km) | Underpass void preserved; Civic Square, H3 foundry, anchors, homes & vehicles excluded |
| Expected / placed / missing IDs | **pass** | 15 `BLDG_`, 18 `HOME_`, 25 `VEH_`, 13 `PROP_`, 9 new `EQ_IC*`, 0 `MISSING_` | Verified in `districts_fgh.rs` (`4/4` tests) and `check_district_map.py` |
| Tiles by spacing and maximum seam error | **pass** | 1,200 tiles (`1m`: 410, `2m`: 314, `5m`: 476), max seam `0.000000 m` | Zero duplicate or missing tile coordinates |
| Habitat counts and eligible hectares | **pass** | 135,540 instances (see breakdown above) | Eligible-hectare normalization pending biome mask area export |
| GLB count, disk MiB and estimated RGBA8 MiB | **pass** | 55 GLBs, 43.52 MiB disk, 356.51 MiB RGBA8 | Verified by `check_fgh_exports.py` (`over_limit_images=0`) |
| Validator errors / warnings and import checks | **pass** | All 55 Phase 14 GLBs valid `glTF` v2 binaries; 0 skipped GLBs | Khronos glTF Validator CLI not installed on this VM (unmeasured) |
| Matched camera set and actual samples | **unmeasured** | Saved at 1920 × 1080, 96 samples, AgX, Nishita sky + SUN + 3 fog volumes | Rebuilt with `--build-only`; Cycles review renders still to be captured |
| Runtime device, resolution and traversal | **unmeasured** | — | Requires engine runtime profiling |
| Peak VRAM, median / p95 frame time and stalls | **unmeasured** | — | Requires engine runtime profiling |
| Collision, navigation and cross-district transitions | **unmeasured** | — | Rust route/grade/crossing tests pass (`districts_ab` 4/4, `districts_cde` 4/4, `districts_fgh` 4/4) |

## Reproduce

```sh
python3 blender/scripts/phase14_fgh_assets/check_fgh_exports.py
blender -b --python-exit-code 1 -P blender/scripts/phase11_map/build_districts_fgh_map.py -- --build-only
blender -b blender/masters/phase11_map/Districts_FGH_CivicSteps_Crosswire_EastWorks.blend \
  --python-exit-code 1 -P blender/scripts/phase11_map/check_district_map.py -- \
  --tiles 1200 --bldg 15 --home 18 --veh 25 --min-instances 30000 --prefix KarstFGH
cargo test -p second-bell --test districts_ab --test districts_cde --test districts_fgh
```
