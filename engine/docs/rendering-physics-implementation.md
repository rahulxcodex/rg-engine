# Rendering and physics implementation

The first runtime follows the [world tick](logic/00-world.md), [rendering algorithms](logic/01-rendering.md), and [physics algorithms](logic/02-physics.md) at design revision `c80a84f`. The reference room exercises the handoff from collision and movement to immutable presentation. It uses original procedural geometry and materials.

## Runtime boundaries

| Crate | Responsibility |
|---|---|
| `rg-core` | Right-handed poses in meters, stable world-scoped identities, AABB/BVH utilities, exact integer 60 Hz scheduling, and shared optical-depth arithmetic |
| `rg-physics` | Collision shapes, layer and mask filtering, spatial queries, history, fixture motion, capsule locomotion, sensors, stride crossings and optional rigid bodies |
| `rg-render` | Authorized camera and scene data, visibility and LOD, mesh and material resources, forward PBR, shadow maps, transparency, optics, post-processing and HUD composition |
| `rg-demo` | One reference room, deterministic replay, desktop and browser hosts, and offscreen captures |

The headless demo defaults to the Parry query scene and RG character motor. The `dynamics` feature adds Rapier-backed rigid bodies. The `graphics` feature connects presentation. The physics crate has no graphics dependency.

## Research decisions

- **Timing and coordinates.** RG accumulates integer nanoseconds multiplied by 60, consumes whole ticks and keeps the remainder for visual interpolation. The offline host caps catch-up at four ticks per frame and treats a long stall as a pause. Camera depth runs from 0 at the near plane to 1 at the far plane. Magnification shrinks the tangent of the vertical half-angle, keeping the center ray fixed. [Fix Your Timestep](https://gafferongames.com/post/fix_your_timestep/) · [WebGPU coordinate systems](https://www.w3.org/TR/webgpu/#coordinate-systems)
- **Collision and contact.** A broad-phase BVH rejects irrelevant boxes before Parry's narrow phase. Static triangle cells share their cooked mesh BVHs. A moving tree refits accepted poses. Rays select the nearest eligible hit and favor solid cover within the tie tolerance. Convex sweeps return times of impact and surface normals, and rotating fixtures use nonlinear sweeps. The RG capsule motor clips motion against contact planes and verifies stair rise, tread and headroom. [Parry query API](https://docs.rs/parry3d/0.21.1/parry3d/query/index.html) · [Rapier character controller](https://rapier.rs/docs/user_guides/rust/character_controller/)
- **Dynamics and sensors.** The optional body adapter uses Rapier for inertia, friction, restitution, CCD, contacts and sleep. RG owns layer mapping, fixed-step force lifetime, ordered publication and body state restoration. Sensors compare owner pairs and use relative-motion sweeps for between-tick crossings. The cosmetic cloth solver uses damped Verlet and bounded distance projections. [Rapier rigid bodies](https://rapier.rs/docs/user_guides/rust/rigid_bodies/) · [Sequential Impulses](https://box2d.org/files/ErinCatto_SequentialImpulses_GDC2006.pdf)
- **Visibility and lighting.** The renderer traverses conservative bounds and tests each box's positive vertex against the frustum. It selects detail using reference-resolution hysteresis and batches compatible opaque instances. Transparent draws retain back-to-front ordering inside each blend layer. Directional shadows use texel-snapped bounds and percentage-closer filtering with either one map or two overlapping cascades. Point lights use stable per-object selection or screen tiles with logarithmic depth slices. [WebGPU render pipelines](https://www.w3.org/TR/webgpu/#render-pipelines) · [Filament material model](https://google.github.io/filament/Filament.md.html)
- **Materials and output.** Base maps decode from sRGB, normal maps are linear, and a corrected tangent basis supports nonuniform scale. The shading path combines GGX distribution, Smith visibility, Schlick Fresnel, Lambert diffuse, emissive and a scene ambient term. Post-processing reconstructs each pixel's visible path through the same smoke spheres used by gameplay, applies spatial AA and bloom, tone maps, and composites HUD at output resolution. The device callback stops submissions on loss. Rebuilding uses CPU-side asset descriptions and the next authorized view. [Physically Based Rendering in Filament](https://google.github.io/filament/Filament.md.html) · [wgpu device documentation](https://docs.rs/wgpu/29.0.4/wgpu/struct.Device.html)

## Build and inspect

Run the GPU-free replay and the native room from the `engine/` directory.

```sh
cargo run --locked -p rg-demo --bin rg-headless
cargo run --locked -p rg-demo --features desktop,dynamics --bin rg-desktop
```

Produce an offscreen frame without opening a window. Use `--software` when a software Vulkan adapter is installed and selected by the system loader. Pass `closed`, `open`, `smoke`, `optic`, `low`, `cluster` or `restore` to capture the corresponding case.

```sh
cargo run --locked -p rg-demo --features graphics,dynamics --bin rg-capture -- room.ppm cluster
```

Prepare the browser bundle with the WebAssembly standard library and the `wasm-bindgen` CLI version pinned by `Cargo.lock`.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo build --locked --release --target wasm32-unknown-unknown -p rg-demo --lib --features graphics,dynamics
wasm-bindgen --target web --out-dir web/pkg target/wasm32-unknown-unknown/release/rg_demo.wasm
python3 -m http.server 3000 --directory web
```

Open port 3000 in a WebGPU browser using HTTPS or localhost. Append `?readback=1` to test the same WebGPU renderer with a Canvas 2D presentation path. That path copies rendered pixels back to the CPU and is intended for diagnosing browser compositor issues.

## Iterations and acceptance

The stage is sized at **eight engineering iterations**, with an allowance of two more if physical-device profiling exposes a backend or driver issue. An iteration is a reviewable set of code and acceptance checks.

| Iteration | Result and completion criteria |
|---|---|
| 1. Runtime seams | Cargo workspace, 60 Hz clock, shared transforms, headless feature selection and immutable render views |
| 2. Query scene | Static and moving bounds, Parry shape queries and historical snapshots. Verify masks, thin cover and stable ties. |
| 3. Locomotion | Feet-fixed capsule, crouch, gait, jump, stairs, contact-plane clipping, moving supports, sensors and stride reporting. Verify the doorway, stair and lift cases. |
| 4. Bodies | Optional mass and inertia, forces, impulses, CCD, sleeping contacts and state restore. Verify support removal and one-time force consumption. |
| 5. Baseline renderer | Native and WebGPU entry points, frustum and LOD, material and light passes, cutout shadows, post and HUD. Verify rendered room output and the zoom ray. |
| 6. Quality and integration | Clustered lights, cascades, smoke and second-view optics are implemented. Complete cooked texture and mesh ingestion, animation-fed skinning and viewmodel depth, probes, decals and shaped sprite/text composition. |
| 7. Visual stability and collision scale | Add conservative GPU occlusion, temporal AA and exposure history, pooled transient resources, and larger-query-scene benchmarks. Validate multi-body stacking, rotational carry and continuous sensors on multi-segment motion. |
| 8. Platform and release evidence | Run device recovery, cross-backend pixel and motion checks, physical Android and Windows runs, browser matrix, cold loads and thermal budgets. Validate the [platform acceptance criteria](logic/18-validation.md) before marking the stage complete. |

Query history stores exact tick snapshots and can interpolate continuous colliders between adjacent ticks. A networked host must choose the time window and validate life, teleport, round and disclosure at its action boundary. The offscreen fixture tests the normal renderer path. The blueprint's project cooker, animation, dialogue, multiplayer and other collaborating owners remain necessary for their integrated acceptance scenes.

## Reference-room evidence

- The headless replay advances 360 identical simulation ticks under 30, 60 and 120 fps schedules. It opens the door, crosses the same checkpoint and finishes with identical position and grounded travel.
- Collision checks cover actual doorway travel, stairs and low ceilings, stance clearance, jump apex and landing, translating lifts, rotating fixtures, thin cover, history, sensor crossings, cloth pins and rigid-body sleep and wake.
- Native Vulkan captures at 960 × 540 exercise the closed and open door, reduced resolution, an independent optic, smoke, clustered lighting and two shadow cascades. After explicitly destroying and recreating the device, the restored room capture matches the ordinary open-door capture byte for byte.
- Headless Chromium runs the WebAssembly room with the WebGPU readback path. The run checks presented pixels, canvas resize, quality controls, optics, smoke and checkpoint traversal. Cloud Chromium's software GPU failed to allocate direct WebGPU compositor textures, so the run uses Canvas 2D presentation.
- Windows desktop and Android ARM64 library checks compile the Rust targets. Physical Windows and Android execution, Android package installation, sustained performance measurements and the browser compatibility matrix remain release gates.
