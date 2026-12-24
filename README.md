# RG Engine

A first-person game engine in development for Android, browsers and PC, with game creation tools for phones and desktops.

The runtime includes a GPU-free 60 Hz physics library, a custom wgpu renderer, and an original reference room that exercises physics, scene setup, scripting, and bot input.

See the [release review and test instructions](docs/release-review.md) for a checklist covering all 85 plan sections, current limitations, and free hardware and browser checks.

[Physical Android results, before and after images, and profiling instructions](docs/mobile-rendering/README.md)

## Play Deadzone in Chrome

[Deadzone](docs/deadzone.md) is a solo zombie survival mode for WebGL 2 browsers. Scavenge Karst Valley, fight through five waves and evacuate or stay for harder waves. Choose a weapon and spawn in Loadout. The Field Manual covers keyboard, mouse and touch controls.

```sh
rustup target add wasm32-unknown-unknown
npm ci --prefix web/outbreak
npm run portable --prefix web/outbreak
```

Open `target/Deadzone.html` or serve `web/outbreak/dist`. The mode runs the Rust survival rules in WebAssembly with a Three.js browser client. See [build steps, tests and asset credits](docs/deadzone.md).

## Run the reference room

```sh
cargo run --locked -p rg-demo --bin rg-headless
cargo run --locked -p rg-demo --features desktop,dynamics --bin rg-desktop
cargo test --locked --workspace --all-features
cargo run --locked --release -p rg-demo --example tick_budget
```

The desktop room uses Vulkan on Linux and Direct3D 12 on Windows. Click to capture the mouse. Use **WASD** to move, **Space** to jump, **C** to crouch, **Shift** to sprint, **E** for the door, and **L** for the lift. Hold the right mouse button to zoom. **V** selects the second-view optic, **F** toggles smoke, and **Q** changes quality.

The [rendering and physics implementation notes](docs/rendering-physics-implementation.md) cover browser builds, offscreen captures, technical decisions and remaining delivery gates.

## Engine quality enhancements (Antigravity)

- **[Engine quality enhancements](docs/aaa-engine-enhancements.md)** documents the bug fixes, algorithmic upgrades, and unit-test verification across all 18 crates (SAH BVH, slicing-by-8 CRC-32, GGX/ACES/Vogel-disk PCF shaders, XPBD cloth, inertialization/FABRIK/dual-quat skinning, FDN reverb, delta-compressed `WIRE_VERSION_V2`, NavMesh A*/funnel/ORCA, iterative Tarjan/sparse Dinic, replication scheduling, ballistics, Watchdog oracle & 24,300-case matrix, and statistical validation gates) while keeping zero new external dependencies. Note: several listed subsystems are pure-Rust libraries not yet wired into a runnable binary or tested on physical target hardware.

## Implementation (Audio & Input — Gemini)

- **[Audio & input implementation notes](docs/audio-input-implementation.md)** cover crate consolidation on `crates/core`, swarm audit fixes, `rg-demo`/`rg-render`/`rg-physics` integration hooks, real-dependency verification, and remaining platform and codec work.
- **`crates/audio` (`rg-audio`)** provides stride footsteps, portal Dijkstra propagation, disclosure-first captions/AI hearing, lock-free SPSC rings, WAV decoding/resampling, spatial DSP, reverb, ducking, virtualization, and pull callback bridges (no `cpal`/`AudioWorklet`/compressed codecs yet).
- **`crates/input` (`rg-input`)** provides half-open tick windowing, subinterval rate integration, contact-locked multitouch, context stack, synthetic cancellations, wire codec, authoritative `ServerCommandReceiver`, and replay verification (no `winit`/`GameActivity`/`wasm-bindgen` wiring yet).

## World, scenes, scripting and AI

The headless reference room runs both the original movement replay and a guard investigation at 30, 60 and 120 fps. The [world implementation notes](docs/world-implementation.md) describe the scene registry, typed rules, waypoint navigation, audio and input handoffs, and remaining milestones.

## Implementation (Infrastructure, Assets & Tools — Gemini)

- **[Infrastructure, assets, and tools implementation notes](docs/infrastructure-assets-tools-implementation.md)** cover the three standalone crates built on `rg-core` (leaving existing crates untouched for conflict-free merging with concurrent scripting, AI, and voice-chain work), self-audit fixes, integration hooks, and live `cargo test` verification.
- **`crates/infra` (`rg-infra`)** provides platform capability negotiation, launch-profile DFS closure, lifecycle controller, drift-free fixed clock, server deadlines, rational cadence, RTT sync, isolated RNG, memory budgets, fence-gated frame arenas, Kahn DAG job scheduler, mounts/atomic save store/write lease/outbox, scoped event bus, canonical reparenting/cell-offset/fixed-damage math, SHA-256/HMAC/CRC-32, redacted logger, and degradation controller.
- **`crates/assets` (`rg-assets`)** provides stable `AssetId`/4-version compatibility, dependency graph & incremental cooker, GLB/KTX2/WAV/rig/font/WGSL/Watchdog importers & validators, deduplicated `RGPK` packs & manifests, runtime `AssetManager` (coalescing, overlap serialization, LRU, uniform Watchdog preloading), and staged rollback upgrades.
- **`crates/tools` (`rg-tools`)** provides unified `RGPR` project documents, 3-way merge, viewport picking/gizmos, undo/redo & crash-safe `RGJN` autosave journal, multi-editor dispatch, 5-pass script (Tarjan SCC)/story/equipment/role/Watchdog (max-flow=2, 8,100 cases)/nav-grid validators, isolated preview, profiler, portable export, and build pipeline.

## Additional engine modules

- **[Engine verification against the plan](docs/engine-verification.md)** records tested subsystem behavior, cross-crate handoffs, and the remaining delivery criteria. The [PR implementation notes](docs/engine-completion-implementation.md) describe the eight additional crates.
- **`crates/animation` (`rg-animation`)** (`05`): parent-first skeletons, inverse-bind validation, retargeting, grip reach, state hysteresis, clip sampling, 2D blend spaces, analytical 2-bone IK, morphs, loop-splitting markers, and root-motion extraction.
- **`crates/net` (`rg-net`)** (`09`): intact-party matchmaking, admission tickets, chunked SHA-256 baselines, 30 s seat reservations, pre-filtered replication & tombstones, bandwidth budgets, missing-input substitution, prediction replay, and 150 ms / 9-tick rewind history.
- **`crates/equipment` (`rg-equipment`)** (`14`): 24-firearm reference catalog + melee + throwables (no hard cap), rational cadence, magazine/per-shell cancelable reloads, charge release/cancel semantics, stowed heat cooling, uniform-disk spread RNG, and bouncing throwables.
- **`crates/effects` (`rg-effects`)** (`15`): simultaneous Phase 4 effect batching, status stacking/expiry, 6 reference roles, shared `rg_core::transmission` obscuration, and atomic roster locking.
- **`crates/modes` (`rg-modes`)** (`16`): spawn scoring/reservation/fallback, order-independent Deathmatch (team & FFA, sudden death), and Relay Rack (1 stage/action/tick, final knife).
- **`crates/story` (`rg-story`)** (`13`): mission/objective joins, durable one-time grants, dialogue fallback, decision-stopping sequence skip, majority voting with leader tie-break, pause-independent control channel, copy-based migrations, and solo-to-shared conversion.
- **`crates/watchdog` (`rg-watchdog`)** (`17`): Courtyard/Split-Level/Loop six-socket-per-side reference layouts and static validation fixtures, 18 m / 30-tick streak & `4,500`/`7,200` reveals, 14-surface disclosure filter, non-union spectator view, private RNG vote, `8,999` simultaneous draw, and paired secrecy check.
- **`crates/validation` (`rg-validation`)** (`18`): comparable-run owner-digest comparison with redaction, nearest-rank frame/sim budget checks, Gate A–G tracking, rollout/rollback drills, and 4 cross-crate end-to-end tests.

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
