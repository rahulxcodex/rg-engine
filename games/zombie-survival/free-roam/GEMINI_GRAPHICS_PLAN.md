# Karst Valley graphics and performance implementation plan

Work in `games/zombie-survival/free-roam`. Start from main after the gameplay audit. The Windows game runs Electron, Three.js WebGL2 and a Rust survival module compiled to Wasm. Native wgpu demo results cannot certify this executable. Preserve save keys and the 60 Hz simulation throughout.

## 1. Establish a comparable baseline

Use Git LFS, Blender 4.3, Python 3 with Pillow, Node 22+, the pinned Rust toolchain and a Chromium build with WebGL2. Run from the free-roam directory.

```bash
git lfs pull
rustup target add wasm32-unknown-unknown
bash build.sh
cargo test --locked -p rg-modes
node qa/capture.mjs --dir app --chrome /usr/bin/chromium --out qa/reference --mode after
node qa/capture.mjs --dir app --chrome /usr/bin/chromium --out qa/reference-weather --mode weather
node qa/capture.mjs --dir app --chrome /usr/bin/chromium --out qa/reference-areas --mode districts
```

Keep headless captures for visual comparison. Run performance tests separately on the physical Windows 2 GB adapter. Record GPU, driver, OS, dedicated memory budget, Electron version, ANGLE backend, monitor scale, resolution, preset, Git SHA and fresh or existing profile. Close other GPU applications. Run three cold starts and five warm circuits per change. Start at I1 (959 E, 927 N) facing north. Walk into the clinic, shoot and reload, return outside, drive through two streaming boundaries, switch chase/hood views and exit. Travel to A4, B2, C1, D1, L2 and back to I1. At each stop turn 360 degrees and stay for 15 seconds. Cycle midday, sunset, fog, rain and night. Repeat at 1280×720 Low and 1920×1080 Medium. Save eye-level, doorway and aerial pairs under separate before and after directories.

Use PresentMon for frame times and GPUView or Windows Performance Recorder GPU Activity for residency, evictions and shared memory. Include the Electron GPU process. Record baseline desktop usage independently. Use Spector.js for one frame per scenario and Chrome DevTools Performance for the worst stall. Do timing runs without capture extensions. The overlay and historical qa/v2/report.json count selected texture maps only. They exclude buffers, framebuffers, depth, shadows, shader uniforms, browser surfaces and driver overhead.

Proposed Low release gates on the target card are peak dedicated allocation below 1,600 MiB, no sustained paging, less than 50 MiB growth between settled circuits two and five, median frame time ≤33.3 ms and p95 ≤50 ms. Mark unmeasured results UNTESTED. Report spikes above 100 ms with their trace location.

## 2. Reduce residency and streaming stalls first

1. In game.js sample renderer.info.memory, draw calls, triangles, drawing-buffer dimensions, preset and tile counts twice per second. In actors.js log cache entries, refs, pending loads, failed files and load/decode times. Add separate counters for terrain shader textures, shared texture sources, unique geometry attributes, sky targets, shadow maps and the weapon scene. Deduplicate shared sources and interleaved buffers. Keep estimates distinct from driver readings.
2. In ../story-mode/prepare_valley.py generate a separate Low asset manifest at build time. Keep original exports untouched. Use glTF Transform and KTX-Software to test ETC1S for opaque albedo and UASTC for normals and alpha cutouts. Tag albedo/emissive as sRGB and normal/ORM as linear. Preserve alpha coverage across mip levels. Start with 256 px prop albedo, 128 px data, 512 px landmarks and 1,024 px first-person weapons. Compare text readability, thin rails and leaf edges before reducing hero textures.
3. Register Three.js KTX2Loader with detectSupport(renderer) for every GLTFLoader in game.js, terrain.js and actors.js. Bundle the matching Basis transcoder JS and Wasm locally via build.sh. Check main.cjs protocol path rules, MIME and offline worker loading. Retain JPEG/PNG fallback until BC-capable and fallback devices both pass. Test Low → Ultra → Low without travel. Current in-memory downsizing loses detail until an asset reload. Swap cached resources progressively when raising quality and dispose after the last reference.
4. Bound simultaneous GLB decodes to two on Low. Prioritize nearby interactive geometry over distant decoration. Cancel queued requests on travel, retain token checks for in-flight results and release old skeletons, materials and geometry. Profile BVH build time before moving rigid mesh indexing into workers. Test five rapid teleports for stale actors and late allocations.
5. In terrain.js retire out-of-range tiles before new allocations. Add hysteresis for demoting high-resolution tiles and a per-frame time limit for mesh generation. Compare shadow maps off/1024, MSAA off/on at context creation, and 70/80/100% scale one variable at a time. Keep the HUD at CSS resolution.

## 3. Fix visible discontinuities

- **Vegetation.** Inspect the abrupt tree boundary in qa/v2/v2_03_I1_aerial_village_forest.png. In terrain.js refine updateTrees, which now switches per trunk at 62/95/145 m with a 10 m return margin. Test an 8 m transition zone around each threshold. Match card scale, trunk base, canopy tint and alpha to each tree prototype. Use complementary screen-door dithering and opaque depth writes. Keep only the nearby ring shadowed. Add sparse distant stands using shared impostors outside terrain tile range. Check the city edge from the air and during a fast reverse drive. Reject flicker, phantom trunk collision, grass inside floors and trees on roads.
- **Buildings.** In settlement.js split instanced batches into 240 m cells for frustum culling. Retain a shared mesh/material per part within each cell. Add recessed dark window reveals, sills, roof trim, shutters and a handle to distinguish doors from walls. Use instanced color variation and one trim atlas. Preserve the 1.8 m opening and current collision tests. Replace the retracting panel with a hinged leaf only after checking swing clearance from both sides. Inspect steep sites for buried floors and floating foundations.
- **Authored assets.** Inventory GLB node names and Blender source generators under blender/scripts/phase07_buildings and phase12 through phase15. Flag decorative doors baked into joined wall meshes separately from actual openings. For each intended entry cut the wall opening in Blender, model an interior floor and lintel, separate the leaf, set its origin to the hinge and export Door_Front or Door_Rear. Use _L and _R for split leaves. Keep UCX_ and COL_ helpers out of visible geometry. Verify GLB transforms with Khronos glTF Validator, then test closed collision, E, entry, exit, firing and reload. Do not claim full interior coverage from generated-house tests.
- **Lighting and surface detail.** Compare the rifle silhouette in shade, against sky and at night. In game.js test the hands scene with a shared sky.environment and controlled roughness before increasing light intensity. Keep barrel detail below clipping and verify recoil and reload at 16:9 and 4:3. In terrain.js inspect normal orientation, asphalt shoulder aliasing and repeating ground patterns at 1.72 m eye height. Use a near-only detail normal and distance fade. Check shadow acne and detached contacts at noon and sunset before increasing resolution.
- **Bridges and stairs.** In structures.js compare every separated crossing to route tangents and source clearance. Add approach ramps where the deck cannot be reached from ground level. Generate visible geometry and walking surfaces from identical transforms. Sample both directions at 0.25 m intervals, including underpasses. In actors.js compare each authored stair tread to walkHeight and test sprint, descent and low ceilings. Record any mismatch over 5 cm after settling.

## 4. Deliver evidence

Run npm test and the same capture commands into new directories. Run `CHROME=/usr/bin/chromium node qa/test_save_ui.mjs app qa/save-check.json` and inspect its JSON. Build the Windows archive via bash package-win.sh only after source validation. Test the extracted archive offline with an existing profile and a clean one. Include the checksum, per-run CSV, trace links, matched PNGs, rejected experiments and unresolved defects. Update qa/COVERAGE.csv per row with coordinates, view, preset, test evidence and status. Retain qa/CHECKLIST.md as the wider acceptance checklist. Report native Vulkan and DX12 separately. Defer extra full-screen effects until the Low memory and frame-time gates pass.
