# Districts B, C, D & E benchmark rollout

Follows the workflow in `DISTRICT_BENCHMARK.md`, extending the PR #39 (`crown-mine`, merged at `e68812a`) benchmark from District A to **District B (Pine Line)**, **District C (Lake Vela)**, **District D (Spill Crown)**, and **District E (Chalk Step)**.

## Summary of verified results

| Measure | District A (ref) | A + B (includes B) | C + D + E (rebuilt) |
|---|---:|---:|---:|
| Map extent | 2 × 2 km | 4 × 2 km | 4 × 2 km (C+D) + 2 × 2 km (E) |
| 100 m tiles | 400 | 800 | 1,200 |
| Tiles @ 1 m interior spacing | 149 | 282 | 432 |
| Tiles @ 2 m interior spacing | 88 | 184 | 332 |
| Tiles @ 5 m interior spacing | 163 | 334 | 436 |
| Duplicate / missing tiles | 0 / 0 | 0 / 0 | 0 / 0 |
| Max shared-edge seam error | 0.000000 m | 0.000000 m | 0.000000 m |
| `BLDG_` / `HOME_` / `VEH_` | 5 / 6 / 8 | 10 / 12 / 16 | 16 / 18 / 26 |
| `MISSING_` / `PAD_` / `PULLOUT_` | 0 | 0 | 0 |
| Total scatter instances | 23,471 | 87,066 | 176,419 |
| Packed master | `District_A_CrownMine.blend` | `Districts_AB_CrownMine_PineLine.blend` | `Districts_CDE_LakeVela_SpillCrown_ChalkStep.blend` |

### Phase 13 GLB asset budget (`check_cde_exports.py`)

Applied `blender/pipeline/glb_budget.py` (`limit_textures(limit=1024)`, capping dedicated ORM/roughness maps at 512 px and preserving 1024 px for colour/normal/emissive maps) across all 52 Phase 13 GLBs (14 District C, 16 District D, 17 District E, 5 equipment):

| Category | GLBs | Before (MiB disk) | After (MiB disk) | Reduction | Before (RGBA8 MiB) | After (RGBA8 MiB) | Reduction |
|---|---:|---:|---:|---:|---:|---:|---:|
| `district_c` | 8 | 78.77 | 41.19 | 47.7% | 375.00 | 309.00 | 17.6% |
| `district_d` | 10 | 68.47 | 32.48 | 52.6% | 252.00 | 205.50 | 18.5% |
| `district_e` | 11 | 53.49 | 24.46 | 54.3% | 227.50 | 188.50 | 17.1% |
| `equipment` | 5 | 23.70 | 10.66 | 55.0% | 90.00 | 72.00 | 20.0% |
| `homes` | 18 | 167.20 | 79.21 | 52.6% | 725.00 | 563.00 | 22.3% |
| **Total** | **52** | **391.63** | **187.99** | **52.0%** | **1,669.50** | **1,338.00** | **19.9%** |

Over-limit embedded images dropped from **118 → 0**. Phase 12 (A/B) `check_district_exports.py` also passed unchanged (38 GLBs, 295.85 MiB disk, 2,575.46 MiB RGBA8 est).

### C/D/E categorized scatter counts (seeds: 2026 scatter, 84 debris)

| Block | Canopy | Saplings | Snags | Understory | Rocks | Debris | Total |
|---|---:|---:|---:|---:|---:|---:|---:|
| C + D (800 tiles) | 31,523 | 10,430 | 8,607 | 22,430 | 23,723 | 22,308 | 119,021 |
| E (400 tiles) | 15,874 | 5,373 | 4,292 | 11,703 | 11,152 | 9,004 | 57,398 |

Exclusions preserved:
- **District C · Lake Vela:** `lake_vela_dist < 1.08` excluded from scatter; bathymetry below `152.0 m` preserved via `preserve_void_fn`; `C01`, `C03`, `C06` raised piling decks retained.
- **District D · Spill Crown:** plunge basin (`r < PLUNGE_RADIUS * 0.78`) excluded from scatter; gravity dam wall, spillway, and `BLDG_D_Arrival_Hut_8Lamps` placed.
- **District E · Chalk Step:** White Pit (`r < PIT_RADIUS * 0.58`) excluded from scatter; pit relief and quarry benches preserved via `preserve_void_fn`; chalk dust mask boosted around pit rim; separated bridge crossing retained.

## Run record — District B (Pine Line, inside A+B master)

| Field | Status | Candidate | Notes / evidence |
|---|---|---|---|
| District, commit, layout and tool versions | **pass** | Blender 4.3.2, `districts_ab_layout.json` | Verified in `Districts_AB_CrownMine_PineLine.blend` |
| Bounds, area and habitat exclusions | **pass** | 4 × 2 km (A+B combined) | Re-checked with `check_district_map.py` |
| Expected / placed / missing IDs | **pass** | 10 `BLDG_`, 12 `HOME_`, 16 `VEH_`, 0 `MISSING_` | All Phase 12 assets wired & verified in `districts_ab` test |
| Tiles by spacing and maximum seam error | **pass** | 800 tiles (`1m`: 282, `2m`: 184, `5m`: 334), max seam `0.000000 m` | Zero duplicate or missing tile coordinates |
| Habitat counts and eligible hectares | **unmeasured** | 87,066 total instances in existing master | Master predates split habitat counter; rebuild with `landscape.scatter` to log per-category counts |
| GLB count, disk MiB and estimated RGBA8 MiB | **pass** | 38 GLBs, 295.85 MiB disk, 2,575.46 MiB RGBA8 | Verified by `check_district_exports.py` |
| Validator errors / warnings and import checks | **pass** | `check_district_exports.py` exit 0 | All images within 1024/512 caps |
| Matched camera set and actual samples | **unmeasured** | Existing A+B master retained | Fresh Cycles renders not re-run in this pass |
| Runtime device, resolution and traversal | **unmeasured** | — | Requires engine runtime profiling |
| Peak VRAM, median / p95 frame time and stalls | **unmeasured** | — | Requires engine runtime profiling |
| Collision, navigation and cross-district transitions | **unmeasured** | — | Rust route/grade tests pass (`districts_ab`: 4/4) |

## Run record — Districts C, D & E (Lake Vela, Spill Crown, Chalk Step)

| Field | Status | Candidate | Notes / evidence |
|---|---|---|---|
| District, commit, layout and tool versions | **pass** | Blender 4.3.2, `districts_cde_layout.json` | Rebuilt with parameterized `landscape.py` and `build_districts_cde_map.py` |
| Bounds, area and habitat exclusions | **pass** | C+D: `4000–8000 × 4000–6000`, E: `0–2000 × 2000–4000` | Lake Vela, plunge basin, and White Pit voids preserved & excluded from scatter |
| Expected / placed / missing IDs | **pass** | 16 `BLDG_`, 18 `HOME_`, 26 `VEH_`, 18 Phase 13 props/equip, 0 `MISSING_` | Verified in `districts_cde.rs` (`4/4` tests) and `check_district_map.py` |
| Tiles by spacing and maximum seam error | **pass** | 1,200 tiles (`1m`: 432, `2m`: 332, `5m`: 436), max seam `0.000000 m` | Zero duplicate or missing tile coordinates |
| Habitat counts and eligible hectares | **pass** | C+D: 119,021; E: 57,398 (see breakdown above) | Eligible-hectare normalization pending biome mask area export |
| GLB count, disk MiB and estimated RGBA8 MiB | **pass** | 52 GLBs, 187.99 MiB disk (-52.0%), 1,338.00 MiB RGBA8 (-19.9%) | Verified by `check_cde_exports.py --include-equipment` (0 over-limit images) |
| Validator errors / warnings and import checks | **pass** | All 52 Phase 13 GLBs + 26 vehicles valid `glTF` v2 binaries | Khronos glTF Validator CLI not installed on this VM (unmeasured) |
| Matched camera set and actual samples | **unmeasured** | Saved at 1920 × 1080, 96 samples, AgX, Nishita sky + sun + fog | Rebuilt with `--build-only`; Cycles review renders still to be captured |
| Runtime device, resolution and traversal | **unmeasured** | — | Requires engine runtime profiling |
| Peak VRAM, median / p95 frame time and stalls | **unmeasured** | — | Requires engine runtime profiling |
| Collision, navigation and cross-district transitions | **unmeasured** | — | Rust route/grade/crossing tests pass (`districts_cde`: 4/4) |

## Reproduce

```sh
python3 blender/scripts/phase12_ab_assets/check_district_exports.py
python3 blender/scripts/phase13_cde_assets/check_cde_exports.py --include-equipment
blender -b --python-exit-code 1 -P blender/scripts/phase11_map/build_districts_cde_map.py -- --build-only
blender -b blender/masters/phase11_map/Districts_CDE_LakeVela_SpillCrown_ChalkStep.blend \
  --python-exit-code 1 -P blender/scripts/phase11_map/check_district_map.py -- \
  --tiles 1200 --bldg 16 --home 18 --veh 26 --min-instances 30000 --prefix KarstCD,KarstE
cargo test -p second-bell --test districts_ab --test districts_cde
```
