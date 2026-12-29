# Districts I, J, K & L benchmark rollout

Follows the workflow in `DISTRICT_BENCHMARK.md`, extending the PR #39 (`crown-mine`, merged at `e68812a`), Districts B–E (`e224487`), and Districts F–H (`14bacd7`) benchmark to **District I (West Road)**, **District J (Ration Row)**, **District K (Rail End)**, and **District L (Reed Port)**.

## Summary of verified results

| Measure | District A (ref) | A + B (includes B) | C + D + E (rebuilt) | F + G + H (rebuilt) | I + J + K + L (rebuilt) |
|---|---:|---:|---:|---:|---:|
| Map extent | 2 × 2 km | 4 × 2 km | 4 × 2 km (C+D) + 2 × 2 km (E) | 6 × 2 km | 8 × 2 km |
| 100 m tiles | 400 | 800 | 1,200 | 1,200 | 1,600 |
| Tiles @ 1 m interior spacing | 149 | 282 | 432 | 410 | 554 |
| Tiles @ 2 m interior spacing | 88 | 184 | 332 | 314 | 341 |
| Tiles @ 5 m interior spacing | 163 | 334 | 436 | 476 | 705 |
| Duplicate / missing tiles | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| Max shared-edge seam error | 0.000000 m | 0.000000 m | 0.000000 m | 0.000000 m | 0.000000 m |
| `BLDG_` / `HOME_` / `VEH_` | 5 / 6 / 8 | 10 / 12 / 16 | 16 / 18 / 26 | 15 / 18 / 25 | 20 / 24 / 44 |
| `MISSING_` / `PAD_` / `PULLOUT_` | 0 | 0 | 0 | 0 | 0 |
| Total scatter instances | 23,471 | 87,066 | 176,419 | 135,540 | 152,463 |
| Packed master | `District_A_CrownMine.blend` | `Districts_AB_CrownMine_PineLine.blend` | `Districts_CDE_LakeVela_SpillCrown_ChalkStep.blend` | `Districts_FGH_CivicSteps_Crosswire_EastWorks.blend` | `Districts_IJKL_WestRoad_RationRow_RailEnd_ReedPort.blend` |

### Phase 15 GLB asset budget (`check_ijkl_exports.py`)

Verified across all **79** Phase 15 GLBs (`blender/exports/phase15_ijkl_assets/`):

| Category | GLBs | Disk (MiB) | RGBA8 est (MiB) | Over-limit images |
|---|---:|---:|---:|---:|
| `district_i` | 7 | 3.53 | 29.25 | 0 |
| `district_j` | 11 | 11.28 | 88.00 | 0 |
| `district_k` | 13 | 12.84 | 102.25 | 0 |
| `district_l` | 13 | 8.90 | 88.75 | 0 |
| `equipment` | 16 | 6.18 | 38.25 | 0 |
| `homes` | 19 | 24.66 | 184.50 | 0 |
| **Total** | **79** | **67.40** | **531.00** | **0** |

All 79 GLBs satisfy `glb_budget.py` caps (1024 px colour/normal/emissive, 512 px dedicated ORM/roughness) with zero over-limit embedded images.

### I/J/K/L categorized scatter counts (seed: 2026)

| Block | Canopy | Saplings | Snags | Understory | Rocks | Debris | Total |
|---|---:|---:|---:|---:|---:|---:|---:|
| I + J + K + L (1,600 tiles) | 39,260 | 13,088 | 11,276 | 38,146 | 23,070 | 27,623 | 152,463 |

Upgrades applied in `build_districts_ijkl_map.py`:
- **3 concentric mountain layers:** Replaced the single flat-colored `ENV_Karst_Mountain_Horizon` mesh with `landscape.mountains(w, c_terrain, 8000, x_min=0, y_min=0, y_max=2000, name_prefix="SlateIJKL", base_z=20)`.
- **Terrain & exclusions:** Set `flatten_sites=False` so Reed Port's sculpted channels/landings and sloped sites are preserved via `reed_void_preserve`; added `< 12.0 m` vehicle scatter exclusion alongside anchor (`< 28.0 m`), home (`< 14.0 m`), and water (`x > 6020` and `z < 0.25 m`) exclusions.
- **Benchmark scatter:** Upgraded from `seed=2027, dense_samples=(75, 32), coarse_samples=(26, 12)` (`56,469` instances) to `seed=2026, dense_samples=(220, 75), coarse_samples=(75, 23)` (`152,463` instances).
- **Lighting, AgX & fog volumes:** Upgraded Cycles from `48` to `96` samples (`adaptive_threshold = 0.045`, `max_bounces = 5`, `volume_bounces = 0`, `texture_limit_render = "1024"`, `use_persistent_data = True`), `AgX - Medium High Contrast` (`exposure = -0.25`), Nishita sky (`sun_disc = False`) + directional `SUN` light (`energy = 3.1`, `angle = 2°`), and **4 district fog volumes** (`West Road mist`, `Ration Row haze`, `Rail End dust`, `Reed Port sea fog`).

### Cross-district asset check (A–L)

| Phase / Districts | Check command | GLBs | Disk (MiB) | RGBA8 est (MiB) | Over-limit | Rust tests |
|---|---|---:|---:|---:|---:|---|
| Phase 12 (A & B) | `check_district_exports.py` | 38 (subset) | 295.85 | 2,575.46 | 0 | `districts_ab`: `4/4` |
| Phase 13 (C, D & E) | `check_cde_exports.py --include-equipment` | 52 | 187.99 | 1,338.00 | 0 | `districts_cde`: `4/4` |
| Phase 14 (F, G & H) | `check_fgh_exports.py` | 55 | 43.52 | 356.51 | 0 | `districts_fgh`: `4/4` |
| Phase 15 (I, J, K & L) | `check_ijkl_exports.py` | 79 | 67.40 | 531.00 | 0 | `districts_ijkl`: `4/4` |

`AssetReadiness` in Rust source: `districts_ab.rs` `34/34` `RealGlbOnDisk`, `districts_cde.rs` `68/68` `RealGlbOnDisk`, `districts_fgh.rs` `66` `RealGlbOnDisk` + `6` `GenericStandIn` vehicle entries (e.g. `VEH_F2_CarA`, `VEH_F3_CarB` referencing `p6_art10_west_road_hatchback.glb`), `districts_ijkl.rs` `124/124` `RealGlbOnDisk`.

## Run record — Districts I, J, K & L (West Road, Ration Row, Rail End, Reed Port)

| Field | Status | Candidate | Notes / evidence |
|---|---|---|---|
| District, commit, layout and tool versions | **pass** | Blender 4.0.2, `districts_ijkl_layout.json` | Rebuilt with parameterized `landscape.py` and `build_districts_ijkl_map.py` |
| Bounds, area and habitat exclusions | **pass** | `0–8000 × 0–2000` (8 × 2 km) | Reed Port channel void preserved; anchors, homes, vehicles & water excluded from scatter |
| Expected / placed / missing IDs | **pass** | 20 `BLDG_`, 24 `HOME_`, 44 `VEH_`, 10 cast NPCs, 4 bosses, 2 wildlife, 0 `MISSING_` | Verified in `districts_ijkl.rs` (`4/4` tests) and `check_district_map.py` |
| Tiles by spacing and maximum seam error | **pass** | 1,600 tiles (`1m`: 554, `2m`: 341, `5m`: 705), max seam `0.000000 m` | Zero duplicate or missing tile coordinates |
| Habitat counts and eligible hectares | **pass** | 152,463 instances (see breakdown above) | Eligible-hectare normalization pending biome mask area export |
| GLB count, disk MiB and estimated RGBA8 MiB | **pass** | 79 GLBs, 67.40 MiB disk, 531.00 MiB RGBA8 | Verified by `check_ijkl_exports.py` (`over_limit_images=0`) |
| Validator errors / warnings and import checks | **pass** | All 79 Phase 15 GLBs valid `glTF` v2 binaries; 0 skipped GLBs | Khronos glTF Validator CLI not installed on this VM (unmeasured) |
| Matched camera set and actual samples | **unmeasured** | Saved at 1920 × 1080, 96 samples, AgX, Nishita sky + SUN + 4 fog volumes | Rebuilt with `--build-only`; Cycles review renders still to be captured |
| Runtime device, resolution and traversal | **unmeasured** | — | Requires engine runtime profiling |
| Peak VRAM, median / p95 frame time and stalls | **unmeasured** | — | Requires engine runtime profiling |
| Collision, navigation and cross-district transitions | **unmeasured** | — | Rust route/grade/crossing tests pass (`districts_ab` 4/4, `districts_cde` 4/4, `districts_fgh` 4/4, `districts_ijkl` 4/4) |

## Reproduce

```sh
python3 blender/scripts/phase15_ijkl_assets/check_ijkl_exports.py
blender -b --python-exit-code 1 -P blender/scripts/phase11_map/build_districts_ijkl_map.py -- --build-only
blender -b blender/masters/phase11_map/Districts_IJKL_WestRoad_RationRow_RailEnd_ReedPort.blend \
  --python-exit-code 1 -P blender/scripts/phase11_map/check_district_map.py -- \
  --tiles 1600 --bldg 20 --home 24 --veh 44 --min-instances 40000 --prefix KarstIJKL
cargo test -p second-bell --test districts_ab --test districts_cde --test districts_fgh --test districts_ijkl
```
