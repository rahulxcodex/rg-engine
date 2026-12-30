# Karst Valley Graphics Upgrade — Performance Report

> [!IMPORTANT]
> **Measurement Environment Warning:** All WebGL2 browser timings below were captured on a **CPU-only Linux VM running Chrome Headless with SwiftShader CPU software rasterization** (no hardware GPU, no DX12, no VRAM counters). Frame times in software rasterization are **~1,000× slower** than a real discrete GPU and must **NOT** be interpreted as hardware GPU FPS. Hardware 60 FPS median / ≥45 FPS 1% low / 30-min VRAM soak acceptance remains **BLOCKED** pending testing on real Windows GPU hardware.

## 1. Test Hardware & Software Stack

| Property | Value |
|---|---|
| OS / Kernel | Linux 6.18.65 x86_64 (Ubuntu 24.04 VM) |
| CPU | Intel(R) Xeon(R) CPU @ 2.30 GHz (4 vCPU) |
| RAM | 15 GiB total (~9.7 GiB available during tests) |
| GPU / WebGL2 Backend | **None (CPU-only VM)** — Chrome Headless SwiftShader WebGL2 software rasterizer |
| Native Vulkan Backend | Mesa Lavapipe Vulkan 1.3 (CPU software rasterizer; `rg-demo` 4/4 tests in `4.86 s`) |
| Electron / Three.js | Electron v39.2.7 / Three.js 0.180.0 / esbuild 0.25.12 |
| Rust Toolchain | `rustc 1.100.1` (`wasm32-unknown-unknown` target) |
| Baseline Commit | `a90bdb9` |
| Upgraded Branch | `graphics-upgrade` |

## 2. Cold Load & Staged Package Size (Baseline vs. Upgraded)

| Metric | Baseline (`a90bdb9`) | Upgraded (`graphics-upgrade`) | Delta |
|---|---|---|---|
| Staged `app/` size (`du -sh`) | **968 MB** (`994.1 MB` GLBs, 512 px PNG) | **418 MB** (v2: 512 px / 1024 px hero JPEG q=88 + PBR + foliage + 3 GLBs) | **−57% smaller** |
| Decoded GLB GPU VRAM at `I1` spawn | `~1,846 MB` (v1 1024/1536 px) | **`~252–359 MB`** (v2 `high`, runtime color/data caps) | **−80.6% VRAM** (2 GB GPU-safe) |
| Cold load ready (`1280×720`, `high`) | `49,945 ms` (`81,606 ms` @ `960×540`) | **`6,047 ms`** (v2; v1 was `8,504–10,406 ms`) | **~88% faster** |
| Automated unit/parity tests | `2/2` pass | **`4/4` pass** (`181–379 ms`) + save/UI CDP + v2 gameplay checks | All pass (`0` errors) |
| Native `rg-render` reference suite | `4/4` pass (no mipmaps/aniso) | **`4/4` pass** (`4.86 s`, linear mipmaps + 8× aniso) | Aliasing eliminated |

Key cold-load optimizations implemented:
- `world_field.js`: squared-distance `ijklAnchors` pruning.
- `terrain.js`: bilinear vertex-buffer `sampleGrid()` scatter sampling (avoiding repeated analytic field queries).
- `sky_weather.js`: cached PMREM environment cubemaps (`envCache`) keyed by weather preset.
- `game.js`: reduced `high` shadow map `4096 → 2048` (`ultra` keeps `4096`).
- `prepare_valley.py`: 4-worker parallel `ThreadPoolExecutor`, mtime skip, JPEG q=88 for opaque RGB (PNG preserved for alpha).

## 3. Quality Preset Scaling (`I1` West Road, `960×540`, SwiftShader CPU)

| Preset | Resolution Scale | Shadow Map | Foliage Density | Draw Calls | Triangles | Visible Clumps | Single-Frame Software Render Time |
|---|---:|---:|---:|---:|---:|---:|---:|
| Low | 80% | 1024 | 35% | `867` | `3,194,636` | `466` | `40,269 ms` (CPU) |
| Medium | 100% | 2048 | 60% | `950` | `3,701,388` | `4,560` | `27,551 ms` (CPU) |
| High (default) | 100% | 2048 | 85% | `946` | `4,048,376` | `7,735` | `35,508 ms` (CPU) |
| Ultra | 100% | 4096 | 100% | `1,062` | `5,524,296` | `10,554` | `80,603 ms` (CPU) |

*Note:* All 4 presets visibly scale grass density, shadow crispness, draw distance, and geometry counts while preserving identical tree/building collision (`qa/presets_contact_sheet.png`).

## 4. West Road (`I1`) Suite Telemetry (`1280×720`, `high`, SwiftShader CPU)

| Shot | Draw Calls | Triangles | Grass Clumps | Software Render ms |
|---|---:|---:|---:|---:|
| `00_menu.png` | `953` | `4,048,376` | `7,735` | `88,995` |
| `01_I1_spawn.png` | `953` | `4,048,376` | `7,735` | `42,316` |
| `02_I1_closeup_ground.png` | `982` | `3,976,502` | `6,463` | `32,896` |
| `03_I1_rooftop.png` | `1,118` | `4,446,486` | `7,719` | `32,502` |
| `04_I1_aerial_500m.png` | `908` | `3,679,960` | `7,153` | `34,344` |
| `05_I1_vehicle_contact.png` | `782` | `3,535,974` | `7,083` | `43,805` |
| `06_I1_sunset.png` | `955` | `4,214,136` | `10,198` | `47,704` |
| `07_I1_night_flashlight.png` | `953` | `4,048,376` | `10,198` | `41,465` |
| `08_I1_fog.png` | `953` | `4,048,376` | `10,198` | `33,501` |
| `09_I1_rain_storm.png` | `954` | `4,048,376` | `10,198` | `33,116` |
| `10_I1_combat.png` | `953`* | `4,048,376`* | `10,198` | `34,055` |

*\*Note: Fixed `game.js` after this capture to record `lastSceneStats` before `drawWeapon()` so combat captures report main-scene counts rather than the weapon overlay pass (`32` draws / `60,520` tris).*

## 5. District Sweep Telemetry (`960×540`, `high`, SwiftShader CPU)

| District / Shot | Draw Calls | Triangles | Grass Clumps | Software Render ms |
|---|---:|---:|---:|---:|
| `A_CrownMine.png` | `428` | `1,537,460` | `10,222` | `53,018` |
| `A4_ListeningPost.png` | `395` | `2,098,758` | `7,148` | `40,996` |
| `B_PineLine.png` | `614` | `3,452,130` | `8,882` | `75,714` |
| `C_LakeVela.png` | `413` | `2,726,674` | `9,681` | `49,728` |
| `D_SpillCrown.png` | `351` | `2,469,558` | `9,882` | `43,981` |
| `E_ChalkStep.png` | `680` | `3,529,428` | `9,919` | `68,593` |
| `F_CivicSteps.png` | `524` | `2,581,810` | `7,096` | `55,479` |
| `G_Crosswire.png` | `407` | `1,807,456` | `6,502` | `46,769` |
| `H_EastWorks.png` | `533` | `2,195,468` | `9,418` | `53,739` |
| `I_WestRoad.png` | `1,094` | `4,483,666` | `7,719` | `88,160` |
| `J_RationRow.png` | `658` | `3,285,068` | `9,151` | `63,881` |
| `K_RailEnd.png` | `626` | `2,376,944` | `8,971` | `55,023` |
| `K4_Bridge.png` | `472` | `1,738,788` | `7,806` | `17,800` |
| `L_ReedPort.png` | `556` | `1,770,250` | `127` | `65,424` |

## 6. Geometry Breakdown & Recommended Next Optimizations

From `qa/presets/ultra_report.json` (`960×540`, `ultra`, `40` active tiles):
- **Instanced geometry (`instTris`):** **`4,792,408` tris** — top contributors are `4,144`-tri pine canopy meshes instanced `17–23×` per tile (`70k–95k` tris per tile batch). Adding LOD1 billboard/card impostors beyond `160 m` would cut triangle counts by **>65%**.
- **Unique streamed meshes (`meshTris`):** **`1,062,998` tris** — dominated by `p6_art10_west_road_hatchback.glb` (`193k` tris), `VEH_*_Stripped_Hatchback` (`138–162k` tris), `p5_boss_*` (`88–140k` tris), and `P8_Karst_Rocks.glb` (`8.4k` tris). Blender decimation (`LOD0`/`LOD1`/`LOD2`) is the highest-impact future optimization.

## 7. Unavailable / Hardware-Blocked Measurements

- Real-GPU median FPS, 1% low FPS, p95/p99 frame times, frames >50 ms, GPU/CPU frame breakdown, and peak VRAM: **BLOCKED** (no hardware GPU in VM).
- 30-minute continuous traversal & leak soak on hardware GPU: **UNTESTED**.
- DX12 backend validation, FSR/DLSS upscaling, fullscreen/Alt+Tab/multi-monitor/ultrawide tests, and clean offline Windows `KarstValley.exe` launch: **BLOCKED** (Linux CPU-only VM).
