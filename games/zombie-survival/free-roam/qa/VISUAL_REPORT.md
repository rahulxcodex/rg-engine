# Karst Valley Graphics Upgrade — Visual Comparison Report

Baseline commit: `a90bdb9` (`Support the elevated A4 listening post above the downhill cabin`)  
Upgraded branch: `graphics-upgrade`  
Renderer (`KarstValley.exe`): Electron v39.2.7 / Chromium WebGL2 + Three.js 0.180.0 (ACES Filmic tone mapping, linear-light PBR, cached PMREM HDR sky)  
Native milestone (`rg-render`): Rust/wgpu verified on Mesa Lavapipe Vulkan 1.3 (`engine/crates/demo` 4/4 reference images pass)

## 1. Before vs. After — West Road (`I1`) Benchmark

- **Before (unmodified `a90bdb9`):** `qa/baseline_00_menu_a90bdb9.png` (`1280×720`, cold load `49.9 s`)
  - Flat gradient sky with no clouds or atmospheric scattering.
  - Empty horizon with no mountain backdrop.
  - Single-albedo muddy ground plane with sparse flat triangle grass blades.
  - Unhidden `COL_` helper shell over `I1` clinic and dark murky ambient shading.
  - No practical street lighting, weather presets, flashlight, or quality preset scaling.
- **After (`graphics-upgrade`):** `qa/after/00_menu.png` .. `10_I1_combat.png` (`1280×720`, `high`, cold load `8.8 s`)
  - **Side-by-side comparison:** `qa/pairs/pair_00_menu.png`
  - **Contact sheet:** `qa/westroad_contact_sheet.png`
  - **Midday (`01_I1_spawn.png`):** Procedural Rayleigh/Mie HDR sky with drifting layered clouds, alpine `KarstRim` silhouettes on the horizon, crisp sunlit `WEST ROAD CLINIC` facade & brick base (`COL_` shell hidden), practical lamp post, weathered tarmac apron feathered organically into mossy earth, and ~`7.7k` visible Phase 08 alpha-cutout crossed-clump wind foliage instances.
  - **Ground close-up (`02_I1_closeup_ground.png`):** Crisp multi-layer PBR gravel/concrete normal variation with zero tile-edge dark seams; `NPC_Lev_Orra_I1` stands full-height behind the left corner next to the hatchback.
  - **Rooftop & Aerial (`03_I1_rooftop.png`, `04_I1_aerial_500m.png`):** Anti-aliased per-pixel `512×512` `CanvasTexture` asphalt roads and gravel shoulders meeting the Sector 07 helipad cleanly; zero sawtooth striping, zero dark `120 m` tile border lines.
  - **Vehicle & Character Contact (`05_I1_vehicle_contact.png`):** `p6_art10_west_road_hatchback.glb` grounded flush on all 4 wheels with clean tinted automotive glass showing interior seats; `NPC_Lev_Orra_I1` (previously waist-deep due to double-counted `SkinnedMesh` armature offset!) now stands full-height with both boots flush on tarmac centered over his contact shadow disc. Note: the source `P4_Lev_Orra_Idle` clip retains slightly wide outstretched arms (logged as `O-01`).
  - **Golden Sunset (`06_I1_sunset.png`):** Warm Mie scattering peach/gold sky, glowing amber streetlamp, long warm directional shadows, alpine ridge silhouettes.
  - **Moonlit Night + Flashlight (`07_I1_night_flashlight.png`):** Star-studded sky dome, cool moonlit karst peaks, glowing amber landmark lamp, crisp tactical LED flashlight cone illuminating ground grass and clinic entrance.
  - **Valley Fog (`08_I1_fog.png`):** Overcast atmospheric haze softly veiling distant ridges while keeping foreground landmarks readable.
  - **Thunderstorm Rain (`09_I1_rain_storm.png`):** Dark storm clouds, diagonal rain streak particles, darkened wet ground, **glossy puddle/wet tarmac sky reflections** on the right, and warm lamp specular reflection across wet earth.
  - **Combat Mode (`10_I1_combat.png`):** Depth-cleared first-person rifle viewmodel renders cleanly with metallic sheen and optic tint (zero clipping).

## 2. All 12 Districts (`A`–`L`) + `A4` & `K4` (`qa/districts/`, `960×540`, `high`)

Contact sheet: `qa/district_contact_sheet.png`

| District | Capture | Key Visual Checks | Status |
|---|---|---|---|
| A — Crown Mine | `A_CrownMine.png` | `A1` extractor stairs grounded, gravel paths crisp, ambulance & van wheels flush, zero skirt bleed | PASS (visual) |
| A4 — Listening Post | `A4_ListeningPost.png` | Full-height concrete pier directly under `A4_Main_Post` slab; downhill cabin & stairs clear; infected grounded | PASS (visual) |
| B — Pine Line | `B_PineLine.png` | Lookout tower on concrete footings, pines/birches/snags grounded, smooth asphalt & gravel paths | PASS (visual) |
| C — Lake Vela | `C_LakeVela.png` | Lake horizon visible beyond resort pines, smooth roads, zero skirt bleed (note dense pine framing) | PASS (visual) |
| D — Spill Crown | `D_SpillCrown.png` | `D1` crest house grounded, smooth gravel/asphalt convergence, distant lake & alpine peaks | PASS (visual) |
| E — Chalk Step | `E_ChalkStep.png` | Quarry excavation pit clear (zero skirt bleed), flatbed crane truck grounded, rim roads crisp | PASS (visual) |
| F — Civic Steps | `F_CivicSteps.png` | `F1` Shelter hotel (`P14_PlasterPlum`, verified intentional 13/13 textures) + stairs, van & sedan flush | PASS (visual) |
| G — Crosswire | `G_Crosswire.png` | Elevated gantry tower, overhead cable span, grounded NPCs/infected, zero seams (road converges on `G1` — `O-02`) | PASS (with note) |
| H — East Works | `H_EastWorks.png` | Industrial gantry, ambulance & crane truck grounded, cable spans, distant lake (road converges on `H1` — `O-02`) | PASS (with note) |
| I — West Road | `I_WestRoad.png` | Clinic, ambulance, hatchback, delivery van, NPCs & infected all grounded, crisp horizon | PASS (visual) |
| J — Ration Row | `J_RationRow.png` | Red corrugated market hall, hatchback, clean asphalt intersections, lush pines | PASS (visual) |
| K — Rail End | `K_RailEnd.png` | Blue commuter railcar aligned on rail sleepers, depot hall, crane truck grounded | PASS (visual) |
| K4 — Bridge Crossing | `K4_Bridge.png` | Grade-separated concrete deck & 4 piers grounded cleanly with full clearance over railway tracks below | PASS (visual) |
| L — Reed Port | `L_ReedPort.png` | Fresnel-reflective lagoon water, raised wooden boardwalk causeways, `L2` Ferry Market (`0.35 m`), 4 pontoons + skiff floating (`0.05 m`), `INF05` wader upright | PASS (visual) |

## 3. Native `rg-render` Vulkan Comparison (`qa/native_diffs/`)

Side-by-side PNG comparisons (`closed_compare.png`, `open_compare.png`, `cluster_compare.png`, `smoke_compare.png`) confirm that adding sRGB-correct linear mipmaps, tangent-space normal renormalization, and 8× anisotropic filtering eliminated shimmering/aliasing moiré on tiled floor and wall panel seams on Mesa Lavapipe Vulkan 1.3 (`4/4` golden PPM regression tests pass).
