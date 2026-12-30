# Second Bell • Campaign graphics and integration plan

## Target and evidence

Ship one player-facing game from `games/zombie-survival/story-mode`. The default URL loads the campaign. Keep `?practice` for isolated regression tests. The sibling free-roam directory contains a different stress-test scene, a Windows wrapper and historical QA. Its captures and its memory readings cannot certify the campaign. Start from the merged revision and record the exact SHA with every run.

Blender supplies the 66-model playable catalog via export_valley.py, the opening cast via export_cast.py and additional authored GLBs via prepare_valley.py. The game does not load a single finished Blender render. Clinic.valley_scene in src/browser.rs exports a 50 m elevation grid, routes, fragments and 132 site records. valley.js interpolates height, blends pads and constructs collision. valley-render.js streams terrain patches, vegetation and characters. A change only to the reference Blender scene will not propagate unless an exporter and runtime consumer use it.

### What is connected

| Subsystem | Campaign implementation | Remaining gap and next action |
|---|---|---|
| Weapon and skill ownership | src/field.rs steps the campaign actor, catalog, equipment spread and inventory. The browser supplies visible contacts, timed inputs and hit geometry. | The field view renders the AR-30. Map each additional equipped weapon ID to its own view model, animation clips and damage profile before exposing a swap key. Keep inventory authoritative through reload cancellation and saves. |
| Combat | encounter.js evaluates ballistic height, hit zones and energy after a single thin barrier. V, H and B use discovery gates, charge and cooldowns. | The field uses horizontal proxies. Test elevation differences and replace the ray height approximation with world-space target bones. Create encounter directors beyond the opening missions. |
| Vehicles | Three persistent road vehicles use the campaign fleet rules and a local driving controller. | The additional district vehicles are scenery. Map each intended drivable vehicle to a stable fleet record, ownership, fuel, collision and save migration before enabling it. |
| World | 48 landmarks, 72 homes, 12 outposts. At this revision the layout test finds 170 authored door positions and 278 generated entrances. | Most landmark facades have no interior. Author interiors and replace footprint blocking before registering new doors. Keep existing routes and mission triggers clear. |
| Rendering | WebGL2, Three.js, local GLBs, low-memory path by default. | Native wgpu, the separate physics demo and reference room results do not demonstrate full campaign parity. Track the native port independently. |

## 1. Rebuild and reproduce

Use the pinned Rust toolchain, Node 22+, Blender 4.3, Python 3 with Pillow, Git LFS, wasm-bindgen-cli 0.2.130, Chromium and Playwright. See README.md for source directories. Check GLBs begin with glTF and reject unresolved LFS pointers before staging. Run in story-mode.

```sh
rustup target add wasm32-unknown-unknown
sh build.sh
npm test
cargo test --locked -p second-bell --lib
node qa/field-wasm.mjs
python3 -m http.server 3100 --bind 127.0.0.1
```

In a second terminal run `node opening.cjs`, `node clinic.cjs` and `node valley.cjs`. Capture the default campaign and `/?high` on the same physical GPU with the same save. Start with a fresh profile, skip dispatch with E and record the West Road pack approach. Walk into I1, open and close both doors, aim and fire, reload, turn quickly, walk outside and return. Repeat at I01 including both stair landings. Drive the West Road hatchback across two streaming boundaries. Return on foot. Record a 10-minute repeat loop and screenshots at eye level, ground level and an elevated diagnostic pose. Use a fixed seed and identical time, weather and camera for comparisons.

Capture frame times with PresentMon. Record Windows GPU Activity with WPR, inspect residency and paging in GPUView, and include the Electron GPU process. Record baseline desktop allocation, dedicated budget, peak dedicated use, shared use and evictions. Inspect one representative WebGL frame per route with Spector.js and profile stalls in Chromium DevTools. Time clean runs with capture extensions disabled. Record OS, driver, adapter, CPU, RAM, display scale, backend, render buffer dimensions and warm-up duration. SwiftShader can validate output but cannot establish hardware FPS or memory residency.

**Proposed acceptance gates** on the 2 GB card at 1280×720 output, default quality, are ≤1,600 MiB peak dedicated use, no sustained paging, median frame time ≤33.3 ms, p95 ≤50 ms and <50 MiB additional settled allocation between circuits two and five. Mark every unmeasured result UNTESTED. The historical 127 MiB preview counter measures a subset of textures only.

## 2. Address memory before adding effects

1. Add a diagnostics switch in valley-render.js. Sample renderer.info.memory, scene draws, triangles, render-buffer dimensions, live trees, visible buildings, active cast and texture-source counts at 2 Hz. Track geometry index and attribute buffers once per unique buffer. Include render targets, mip chains, environment probes, shadow and depth buffers, weapon maps and the browser compositor in separate categories. Reconcile estimates with driver readings.
2. Split the initial 66-model GLB into district manifests and shared home prototypes. Export stable node names, local origins and floor markers from export_valley.py. Keep collision and story metadata resident. In valley-render.js queue the two nearest missing assets first, cap concurrent decodes at two on Low, prefetch along velocity and expire requests by generation after travel. Use shared references and dispose a resource only when its last owner leaves. Compare cold start, 180-degree turns and five rapid restores. Reject missing colliders, invisible blockers and stale NPCs.
3. Add KTX-Software and glTF Transform after staging. Use ETC1S for opaque albedo and UASTC for normals, signs and cutout foliage. Test 256 px props, 512 px structures and 1024 px first-person maps on Low. Preserve sRGB albedo, linear normal and ORM data, and alpha coverage across mips. Add Three.js KTX2Loader.detectSupport to every loader, stage the Basis transcoder locally and extend Electron's restricted pkg path allowlist only for the required files. Keep a fallback until tested on BC and uncompressed paths. Compare staging bytes and GPU residency separately.
4. Replace per-tree clones with per-species instanced batches in 32 m cells, sharing geometry and materials. Preserve valley.js trunk collision and deterministic placement. Add impostors past the detailed radius with 8 m hysteresis. Match silhouette, trunk base and foliage tint. Check the road, grass, home foundations, water and emergency paths at West Road and C3. Never omit an obstacle from both visible LODs while its collider remains active.
5. Split ../neighborhood.js batches by 240 m cells to allow frustum culling. Preserve stable door indices across rebuilds and saves. Add window recesses, sills, handles, roof variation and warm/cool facade colors via one trim atlas. Keep timber door thickness consistent with the penetration query. Verify every generated approach with qa/field-wasm.mjs after each change.

## 3. Improve geometry, lighting and readability

- In src/browser.rs and valley.js test adaptive near terrain sampling at 2–4 m using the source elevation function. Retain far tiles. Compare visual and collision heights every 0.25 m along both edges of roads, thresholds and landings. Investigate settled gaps above 5 cm. Never invent fine terrain by repeatedly subdividing a flat source.
- In Blender separate intended entrance leaves, model jambs, hinge pivots, floor slabs and interior wall faces, and export collision metadata in local metres. Validate node transforms with Khronos glTF Validator. Start with I1 and I01. Preserve at least the current clear opening. Verify wall blocking, visibility, bullet occlusion, enemy navigation, stair descent and opening from either side. Keep facade-only sites marked until playable.
- Compare the AR-30 against shade, bright sky and night. Inspect receiver detail, sights and hand clipping at hip and ADS, during firing and every reload phase. Use key and rim lights on the weapon scene. Avoid compensating by washing out world exposure. Match camera and hit rays to eye height, floor and recoil. Record crosshair-to-impact offset at 5, 25 and 50 m on level and sloped ground.
- Test linear-light materials, roughness response, normal orientation, distant road aliasing and contact shadows. Add tiled detail normals near the camera only. Test 1024 sun shadows and the existing reflection probes separately. Keep extra postprocessing disabled until the measured Low budget holds.

## 4. Delivery

Commit the implementation, a route-by-route CSV with hardware settings and pass/fail/untested states, matched PNGs, profiler trace locations and a list of unresolved defects. Re-run all automated checks. Package via ../free-roam/package-win.sh and verify the extracted Windows game offline with fresh and existing story slots. Confirm the first screen is Second Bell and the archive contains one campaign payload. Test the previous save before and after an engine reload, including a partially used magazine, unlocked powers and closed doors.

## Dispatch screenshot review

On the low preset in Chromium with software WebGL, the rifle and HUD rendered. The road foreground showed a sharp rectangular texture change, trees in the mist had triangular silhouettes and the left facade looked blank. Reproduce at spawn before moving. In valley-render.js temporarily color each terrain patch by its level of detail, then disable road decals separately. If the boundary tracks a patch, derive UVs from world XZ and blend adjacent levels over a shared border. If it follows a decal, feather its alpha and check depth bias. Capture a 20 m walk at fixed exposure to check for crawling seams. Replace distant tree cones with a shared alpha-tested crown atlas baked from the existing Blender trees. Compare overdraw and frame time before increasing tree counts. Add window recesses to the nearest facade LOD only after checking the door collision tests.
