# RG Engine

A first-person game engine in development for Android, browsers and PC, with game creation tools for phones and desktops.

The runtime includes a GPU-free 60 Hz physics library, a custom wgpu renderer, and an original reference room that exercises physics, scene setup, scripting, and bot input.

## Run the reference room

```sh
cargo run --locked -p rg-demo --bin rg-headless
cargo run --locked -p rg-demo --features desktop,dynamics --bin rg-desktop
cargo test --locked --workspace --all-features
```

The desktop room uses Vulkan on Linux and Direct3D 12 on Windows. Click to capture the mouse. Use **WASD** to move, **Space** to jump, **C** to crouch, **Shift** to sprint, **E** for the door, and **L** for the lift. Hold the right mouse button to zoom. **V** selects the second-view optic, **F** toggles smoke, and **Q** changes quality.

The [rendering and physics implementation notes](docs/rendering-physics-implementation.md) cover browser builds, offscreen captures, technical decisions and remaining delivery gates.

## Implementation (Audio & Input — Gemini)

- **[Audio & input implementation notes](docs/audio-input-implementation.md)** cover crate consolidation on `crates/core`, swarm audit fixes, `rg-demo`/`rg-render`/`rg-physics` integration hooks, real-dependency verification, and remaining platform and codec work.
- **`crates/audio` (`rg-audio`)** provides stride footsteps, portal Dijkstra propagation, disclosure-first captions/AI hearing, lock-free SPSC rings, WAV decoding/resampling, spatial DSP, reverb, ducking, virtualization, and pull callback bridges (no `cpal`/`AudioWorklet`/compressed codecs yet).
- **`crates/input` (`rg-input`)** provides half-open tick windowing, subinterval rate integration, contact-locked multitouch, context stack, synthetic cancellations, wire codec, authoritative `ServerCommandReceiver`, and replay verification (no `winit`/`GameActivity`/`wasm-bindgen` wiring yet).

## World, scenes, scripting and AI

The headless reference room runs both the original movement replay and a guard investigation at 30, 60 and 120 fps. The [world implementation notes](docs/world-implementation.md) describe the scene registry, typed rules, waypoint navigation, audio and input handoffs, and remaining milestones.

## Start here

- **[Logic and algorithms for future implementation](docs/logic/README.md)** maps each system to numbered tasks, inputs, decision rules and expected results. Start with the [world tick and worked doorway example](docs/logic/00-world.md). The [optional FPS mechanics](docs/logic/14-equipment.md) cover the original test catalog.
- **[Engine systems and how they work together](docs/systems/README.md)** covers the runtime, creator tools, platform services and acceptance criteria. Start with the [movement diagram](docs/systems/movement.png) to follow one command through the engine.
- **[Architecture blueprint](docs/RG-Engine.md)** covers the proposed technology stack, performance targets and development milestones.
- **[Original 26-page PDF](docs/RG-Engine.pdf)** preserves the initial proposal. The expanded systems design lives in the Markdown chapters above.

## What developers can choose

| Capability | Design documents |
|---|---|
| Build worlds and define gameplay | [Scenes, entities and prefabs](docs/systems/06-scenes.md) · [Scripting](docs/systems/07-scripting.md) · [Creator tools](docs/systems/11-tools.md) |
| Present and control a world | [Rendering](docs/systems/01-rendering.md) · [Physics](docs/systems/02-physics.md) · [Audio](docs/systems/03-audio.md) · [Input](docs/systems/04-input.md) · [Animation](docs/systems/05-animation.md) |
| Add autonomous characters | [AI, perception, navigation and crowds](docs/systems/08-ai.md) |
| Support online sessions | [Networking, replication and matchmaking](docs/systems/09-multiplayer.md) |
| Support offline stories or shared campaigns | [Narrative graphs, checkpoints and co-op](docs/systems/13-story.md) |
| Package and run a project | [Assets and streaming](docs/systems/10-assets.md) · [Core infrastructure](docs/systems/12-infrastructure.md) |

A developer supplies the content, characters, rules and story. The examples in the original blueprint are test cases for flexibility. They impose no fixed team size, arsenal, character roster or story on projects built with RG Engine.
