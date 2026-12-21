# 01 · Rendering

[Systems index](README.md) · [Animation](05-animation.md) · [Resources](10-assets.md) · [Algorithms and checks](../logic/01-rendering.md)

The renderer turns an authorized scene view into a display frame. The world supplies transforms, bounds, cameras, lights, mesh references, visibility permissions and effects. The renderer owns GPU objects and frame history. Its decisions cannot change movement, hit detection or bot perception.

## Build a view

1. **Choose a camera.** The active player supplies an eye anchor, look rotation, near and far limits, vertical field of view and viewport. Use perspective projection for the world and orthographic projection for menus and 2D scenes. A scripted story view takes control through a timed camera request and returns it on skip, completion or load.
2. **Gather candidates.** Use the last two authorized world snapshots. Interpolate continuous transforms, snap on teleport, and discard stale generations. Cull cells outside the camera volume, then individual bounds. Cull occluded objects conservatively. A newly opened doorway invalidates its previous occlusion result.
3. **Choose detail.** Estimate on-screen size from bounds, projection and distance. Switch to a cheaper mesh below a threshold and require a slightly larger size to switch back. Preserve silhouettes that block sight. Keep mandatory cover resident.
4. **Prepare draw lists.** Group opaque instances by pipeline, material and mesh, ordering front to back within practical batches. Sort transparent surfaces back to front where blending requires it. Compute animation once for all cameras at the same presentation time.

## Frame passes and dependencies

| Pass | Reads and writes | Important decision |
|---|---|---|
| Shadows | Light views and visible casters produce depth maps | Tune slope and depth bias on grazing walls. Excessive bias detaches shadows from feet. Hidden objects cannot cast revealing shadows. |
| Opaque world | Geometry, skinning, materials and lights produce depth and lit color | Use forward lighting. Limit lights per object on phones, group lights by screen region and depth where compute is available. |
| Reflections and effects | Probes, depth and lit color feed reflections, decals, smoke and particles | Fall back to probes for offscreen reflections. Use shared gameplay smoke coverage even at low particle counts. |
| First-person view | Arms, sights and foreground pose produce a separate depth layer | Adjust the pose near walls. Avoid drawing equipment through cover. A second scope view must obey the same disclosure and visibility limits. |
| Post-processing | Scene color and optional velocity history produce display color | Apply anti-aliasing, exposure, tone mapping and restrained bloom. Reset temporal history on camera cuts, resize or restore. |
| 2D composition | Sprites, text, HUD and menus produce the final image | Batch compatible sprites in stable layer order. Clip panels to their parents. Draw text at output resolution after world upscaling. |

## Materials, shaders and device access

A material specifies a shader family, base color, surface roughness, metalness, normal map, emissive contribution and optional transparency. Decode color textures to linear light for shading. Sample normal and mask data without color conversion. Use neutral defaults for missing optional maps. Store ambient light in baked probes and lightmaps. Reserve dynamic lights for moving or changing sources.

The editor validates material inputs and shader variants against each device profile. The engine prepares supported pipelines before gameplay, binds compatible textures and buffers, records pass commands and submits them through wgpu. Reuse transient textures only after the last reading pass. Retire in-flight resources after GPU completion.

**Platform policy.** Start with Vulkan on Android and Linux, DX12 on Windows and WebGPU in browsers. A reduced WebGL2 path needs separate feature and visibility checks. On device loss, stop submission, restore the surface, rebuild GPU resources from asset handles and request a fresh frame. Leave the world and saves intact.

## Acceptance scenes

- Rotate around a bright doorway leading into a dark room. The player silhouette remains readable, feet remain grounded and the first uncovered frame reveals the room.
- Render the same scene with normal view, zoom and reduced resolution. The reticle, cover edge and target visibility agree.
- Hide an objective. Verify its absence from reflections, shadow maps, outlines, minimaps and particles until authorized.
- Lose the GPU during a dialogue transition. Restore the correct camera, text and current line without replaying the decision.
