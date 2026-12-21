# 01 · Rendering algorithms

[Logic index](README.md) · [System brief](../systems/01-rendering.md) · [Poses](05-animation.md) · [Quality budgets](18-validation.md)

**Owner** — the renderer owns per-view lists, resources, temporal history and submissions. Its only scene input is an authorized immutable view plus permitted animation and effects. Never consult undisclosed objects, even for indirect passes.

## 01.1 Construct a camera

1. Select the highest authorized camera request. A bounded sequence can borrow the view. Release its token on skip, load or expiry. In the FPS fixture use the wearer's eye or an eligible teammate's first-person view on death. Disable developer flight in public play.
2. Interpolate between samples bracketing display time with a clamped time fraction. Use linear position and shortest-arc quaternion interpolation. Snap and clear history when identity, permission, teleport revision or active camera changes. Apply pending local look once using [04](04-input.md).
3. Build a right-handed view looking down local negative Z. Use a perspective projection with vertical field of view, positive near distance, farther finite far plane and device depth range zero to one. Use the playlist's aspect cap and letterbox excess width. For menus use an orthographic mapping from the safe viewport into logical units.
4. Keep an unjittered gameplay projection for aiming. From a base vertical half-angle, divide its tangent by magnification and take the arctangent to get the new half-angle. At 90° base and 2× the full angle is about 53.13°. A stepped lens and a second-view optic use the same center ray, aspect policy and allowed scene. Never let a smaller render target shift that point.

## 01.2 Select visible geometry

Traverse intersecting cells, then their bounding volume hierarchies (BVHs). Reject a box only if its most positive vertex along an inward frustum plane lies outside that plane. Use swept bounds for interpolated objects and animated bounds for skinned meshes. Keep near-plane intersections. Apply only approved range limits.

For optional occlusion on capable devices, build a hierarchical depth buffer from current opaque occluders. With ordinary depth, reduce by maximum. Reject a candidate only when its nearest depth is behind every covering tile with a bias. Treat missing tiles, changed doors and camera cuts as visible until retested. Never reuse a stale negative across an opening.

Estimate projected diameter in pixels as viewport height times bounding radius divided by forward depth and the tangent of the vertical half-angle. Use the finest detail near the eye. Select detail by authored thresholds with hysteresis. For example, drop below 40 px and return above 48 px. At 42 px keep the previous selection. Use a common reference resolution for required cover and silhouette limits. Missing detail falls back only to approved resident geometry.

## 01.3 Order passes and light the scene

Build a dependency graph from declared resource reads and writes. Topologically order with a stable pass key. Reject missing producers, incompatible formats and cycles at preparation. A prior-frame history surface is a separate input. Share transient memory only across nonoverlapping lifetimes and completed submissions.

| Pass | Algorithm and decision | Output or fallback |
|---|---|---|
| Shadows | Fit directional orthographic bounds to the camera range, snap to shadow texels, use slope bias and percentage-closer filtering. Split near and far cascades on high tiers. | Depth atlas from permitted casters. Reduce distance before compromising required contrast. |
| Opaque | Group by pipeline, material and mesh. Instance repeats, use coarse front-to-back depth bins and stable ties. Depth-test cutouts consistently in shadows and color. | Depth, linear lit color and optional motion vectors |
| Lights | On low tiers rank intersecting light spheres by priority and estimated contribution, tie by ID. On higher tiers bin them into screen tiles and logarithmic depth slices. Select the strongest allowed lights on overflow. | Bounded forward light lists. Record overflow instead of losing arbitrary lights. |
| Surface | Decode base color to linear light, transform tangent-space normals with a corrected orthogonal basis, clamp roughness away from singularity. Use Cook–Torrance with GGX distribution, Smith masking and Schlick Fresnel. Weight Lambert diffuse by nonmetal fraction and remaining energy. | Sum direct light, lightmaps or irradiance probes, roughness-filtered reflection probes and emissive. Missing optional normals use the geometric normal. |
| Effects | Apply depth-projected decals, then ordered transparency with premultiplied alpha. Use stable back-to-front depth within blend layers. Integrate the [shared obscuring volume](15-effects.md) on every tier. | Particles add detail only. No hidden silhouettes through reflections, fog, minimaps or outlines. |
| Arms and lens | Test world clearance from eye to grip, retract the foreground pose near walls and composite a separate depth layer bounded by the obstruction. Use the [gameplay muzzle](14-equipment.md) for obstruction feedback. | No second hit ray. Share pose evaluation across views. |
| Post | Bound exposure from a luminance histogram, smooth in display time, add limited bloom, tone-map and encode once for output. Use spatial AA at baseline. For temporal AA, reproject with motion, reject depth mismatches and clamp history to current neighborhood. | Clear history on resize, restore, discontinuity or lost visibility. Composite full-resolution UI last. |

## 01.4 Compose sprites, text and HUD

Resolve parent rectangles and anchors top down. Intersect nested clips. Lay out shaped glyph runs with the selected scale and language. Order by layer, sibling order and stable ID. Merge only adjacent compatible draws so translucent panels retain order. Use the same hit rectangles for input. Bind health, armor, ammo, charges, timers, score, phase and markers to the recipient's current view. Clamp bars to their valid fractions, omit absent resources and label predictions. A revocation removes its indicator immediately, including any fade, direction arrow or tooltip.

Reduced motion suppresses camera decoration. High contrast adds shapes and text to colors. Verify zoom alignment at 1×, 2×, 4× and 8× on wide and narrow screens. Compare the first visible door frame, smoke coverage and HUD clipping at low and high quality.

## 01.5 Submit and recover

Validate WGSL bindings, limits and target formats per variant before play. Warm required pipelines. Record commands through wgpu and associate referenced buffers with the completion fence. Zero-area surfaces suspend drawing. On device loss abandon old device handles, recreate surface and mandatory resources from pinned descriptions, invalidate all view histories and request the newest authorized view. An unavailable required shader or visibility feature stops admission with a named compatibility reason. Keep simulation and saves intact.

**Failure exercise.** Lose the device between a camera cut and a revoked marker. Restoring during dialogue must produce the current line, no old reflection or marker, and no repeated decision. Inspect shadow, lens and UI passes individually.
