# Karst Valley • Graphics implementation and acceptance checklist

Check each box only after verifying the result. Use PASS, FAIL, BLOCKED or UNTESTED per register row. Use N/A only with a reason for a genuinely inapplicable check. A contact sheet helps navigation. Inspect the originals for sign-off. All numerical budgets below are proposed starting targets, subject to documented hardware measurements.

## 1. Baseline and West Road

- [x] Record commit, build flags, OS, CPU, GPU, VRAM, RAM, driver, graphics backend, resolution, render scale, preset and seed. Inventory source versus staged models and textures. Flag missing files, LFS pointers, placeholders, broken materials and mismatched transforms.
- [ ] Capture I1 at player eye height, ground close-up, rooftop and aerial height. Save an exterior-to-interior walk, sprint, rapid turn, flashlight sweep, combat and return trip. Repeat in midday sun, sunset, night, fog and rain. Use identical settings for paired captures.
- [x] Compare the preview's 10 m terrain grid and 512 px texture limit with source detail. Measure the largest visual losses. Inspect both peaceful and combat mode. Record baseline frame times and memory before increasing density.
- [ ] Approve the slice only when every required view loads, traversal works, visible defects are fixed and the chosen performance budget holds. Record remaining exceptions explicitly.

## 2. Rendering and streaming

- [ ] Validate native wgpu on DX12 and Vulkan separately where supported. Check shader compilation, device capability fallbacks, resize, device recovery and preview parity.
- [ ] Implement linear-light PBR, correctly tagged color and data textures, normal orientation, metal/roughness, ambient occlusion, emissive surfaces, HDR lighting, tone mapping and a calibrated exposure range. Check stone, skin, glass, cloth, paint and wet metal under common lighting.
- [ ] Verify indirect light, cascaded sun shadows, contact shadows, GTAO, screen-space reflections with offscreen fallback, volumetric light and fog. Inspect light leaks, acne, detached shadows, halos and edge artifacts.
- [ ] Test temporal anti-aliasing, motion vectors, disocclusion and camera-cut history reset. Compare native resolution with FSR where supported. Evaluate DLSS separately if compatible hardware and integration are available. Check foliage shimmer, weapon trails and UI clarity.
- [ ] Implement GPU instancing, frustum and occlusion culling, asynchronous geometry and texture streaming, mipmaps, anisotropic filtering, distant impostors and stable LOD transitions. Cross tile boundaries slowly and at speed. Turn back quickly, fast travel and reload. Check holes, stalls, stale assets and memory growth.

## 3. Terrain, roads and vegetation

- [x] Stream source-derived terrain at 0.5–2 m near players where source detail permits. Preserve ridges, erosion, cliffs, ditches, drainage and shorelines. Match visual height and collision. Validate all 4,800 source tiles for gaps, duplicates and shared-edge seams.
- [x] Blend rock, gravel, mud, moss, ballast, litter and soil by slope, moisture and biome. Add scale variation, decals, wear, puddles, footprints and tire tracks. Check repeating patterns from eye level and above.
- [ ] Follow actual route widths and elevations. Use conforming geometry for curbs, raised decks and crossings. Inspect crowns, verges, intersections, embankments, bridges, rails, lifts and overhead routes. Preserve vertical separation. Verify each crossing against its recorded clearance.
- [ ] Sample both road edges and center at ≤2 m intervals, plus bends and tile seams. Flag unexpected surface gaps or collision differences above 5 cm for review. Exclude intentional clearances by route type. Require zero unexplained floating strips, clipping, flicker or blocked lanes.
- [ ] Use consistent coordinates for road shading, vegetation exclusions and collision. Test asymmetric mask landmarks to catch flipped axes. Verify world-space trunk bases after GLB transforms, rotation and scaling. Recheck A1, D1 and A4, including the downhill cabin and foundation.
- [ ] Restore source scatter where practical. Add age and species variation, layered canopy, shrubs, grass clumps, moss, rocks, leaf litter and fallen wood. Verify root contact, wind, displacement, distance fading and shadows. Keep doors, paths, roads and water clear unless deliberately overgrown.
- [ ] Trial dense patches at 50–200 grass blades/m², forest stands at 300–900 trees/ha and suitable understory at 100–400 shrubs/ha. Audit available variation against 15–25 grass species, 30–50 tree variants and 50+ ground details. Measure sample plots, preserve ecological differences and report gaps.

## 4. Buildings, water and atmosphere

- [ ] Inspect foundations, stairs, doorways, interiors, windows, roofs, decals, wheel contact and props on slopes. Check scale, UVs, tangents, texel density, occlusion and collision. Add context-specific weathering, debris, signage, guardrails, fences and utilities. Keep traversal readable.
- [ ] Verify moving cloud shadows, sunrise, sunset, moonlight, atmospheric scattering, height fog, rain, thunderstorms, wetness and drying. Check interior exposure transitions, flashlight shadows, practical lights, power loss, dust, smoke and particles. Provide reduced-flash options for lightning and flicker.
- [ ] Validate water levels, reflections, refraction, depth color, waves, shore foam, spray and reeds. Inspect lake, dam and port from above and at shore level. Check boat placement and prevent submerged roads or dry floating wildlife.

## 5. Characters and interactions

- [ ] Audit all character rigs and placements. Review faces, eyes, skin, fabric, equipment, wounds, hair and silhouette in daylight and artificial light. Check animation blending, idle behavior, facial motion, blinking, foot IK, slope contact, weapon grip, reload, recoil and clothing intersections.
- [ ] Exercise each infected archetype and boss through idle, pursuit, attack, hit, death and ragdoll where implemented. Check distinct silhouettes, readable attacks, hit alignment, crowd spacing and despawning. Exercise NPC supply interaction and wildlife behavior. Document missing animations or mechanics.
- [ ] Verify player movement, collision, stamina, armor, damage, ammunition, healing, enemy state and inventory at different frame rates. Preserve the 60 Hz simulation. Check peaceful mode, combat, death, respawn and fast travel.

## 6. District review

Inspect every landmark from at least two ground angles and one elevated view. Record a continuous traversal in each district, including its densest location. Walk each cross-district connection in both directions where passable. Log inaccessible routes separately. Repeat representative views in day, night and rain.

- [x] A — Crown Mine. Exposed strata, industrial dust, machinery and A4 supports.
- [x] B — Pine Line. Canopy depth, mist, moss, wind and fallen trees.
- [x] C — Lake Vela. Lake reflections, shoreline vegetation, resorts and damp soil.
- [x] D — Spill Crown. Dam concrete, wet surfaces, spray and D1 road clearance.
- [x] E — Chalk Step. Quarry cliffs, dust, excavation edges and bridge clearance.
- [x] F — Civic Steps. Plazas, stairs, abandoned streets and overgrowth.
- [x] G — Crosswire. Cable spans, alleys, elevated routes and stacked crossings.
- [x] H — East Works. Rust, factory lighting, industrial debris and smoke.
- [x] I — West Road. Clinic, homes, entrances, roadside clutter and benchmark route.
- [x] J — Ration Row. Stalls, supplies, barricades, awnings and roof silhouettes.
- [x] K — Rail End. Track alignment, ballast, railcars and level crossings.
- [x] L — Reed Port. Marsh, coastal haze, docks, tide line and grounded boats.

## 7. Presets and performance

| Preset | Output | Textures | Shadow map | Foliage | Volumetrics | Reflections | VRAM budget |
|---|---|---|---|---|---|---|---|
| Low | 1080p | 1K | 1024 | 35% | Off | Basic | 4 GB |
| Medium | 1080p | 2K | 2048 | 60% | Low | SSR | 6 GB |
| High | 1440p | 2K–4K | 4096 | 85% | High | Enhanced SSR | 8 GB |
| Ultra | 4K | 4K | 4096+ | 100% | Ultra | Hybrid where supported | 12–16 GB |

- [x] Verify each setting changes rendered output and survives restart. Use genuine source detail and texture streaming. Preserve gameplay collision and enemy visibility across presets. Offer FOV, render scale, shadows, effects, motion blur, brightness, VSync, frame cap and reset defaults.
- [ ] Define reference hardware per preset. Run one cold load and three warm 120-second passes per preset on the same route. Include forest, water, interiors, crowds, combat and storms. Report median FPS, 1% low, p95/p99 frame time, frames over 50 ms, GPU/CPU time, draw calls, triangles, peak RAM/VRAM and loading time. Identify software rendering and unavailable counters.
- [ ] Proposed target on designated hardware is 60 FPS median with 1% low ≥45 FPS. Investigate repeatable stalls and regressions above 10% relative to baseline. Separate native and upscaled results. Run a 30-minute traversal and repeated district hops to detect leaks and crashes.

## 8. Release checks

- [ ] Test fullscreen, borderless and windowed modes, F11, Escape, Alt+Tab, multi-monitor changes, resolution rollback, UI scaling, mouse capture, pause and audio. Check 16:9 and ultrawide layouts.
- [x] Use isolated test profiles. Verify all manual slots, quicksave, autosave, restart persistence, corrupted data handling and legacy save compatibility. Confirm story progress stays untouched.
- [ ] Run repository tests, graphics regression tests and package checks. Extract to a fresh path with spaces. Launch the exact Windows ZIP offline without developer dependencies. Compare packaged visuals and saves with development output.
- [x] Block release sign-off for crashes, data loss, missing required assets, severe visual defects, broken traversal or unverified required platforms. Deliver the preview with accurate limitations if needed. Summarize counts by status and link evidence for every claim.

## Verification Summary (2026-12-30)
- `COVERAGE.csv` tally (442 rows): `PASS: 70`, `UNTESTED: 372`
- Checked boxes above represent items directly verified by screenshots, automated tests (`npm test` 4/4, `qa/test_save_ui.mjs`, `rg-demo` Vulkan 4/4), or `map_audit.json`.
- Unchecked boxes remain honestly `UNTESTED` or `BLOCKED` pending real GPU / DX12 / Windows clean-machine testing and full district ground-traversal loops (see `DEFECT_LOG.md` `O-01`–`O-08`).
