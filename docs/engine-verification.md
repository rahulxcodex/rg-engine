# PR #5 engine verification

The review integrated PR #5 with the landed PR #4, including its save, autosave, and asset recovery fixes. The workspace contains 18 crates covering parts of all 19 numbered logic chapters. The source of truth for the remaining delivery criteria is the [logic plan](logic/README.md).

## Plan coverage and evidence

| Chapter | Exercised in this review | Remaining plan work |
|---|---|---|
| 00 World and replay | Fixed 60 Hz reference-room and guard sequences reproduce at 30, 60, and 120 fps. Cross-crate tests pass finalized commands and confirmed facts between subsystem owners. | One authoritative live host with the complete phased loop, profile selection, and per-owner replay evidence across local and remote peers. |
| 01 Rendering and HUD | Camera zoom, LOD and revocation contracts, browser rendering, and seven Vulkan readbacks. The restored open-room readback matches the ordinary open-room readback byte for byte. | Physical GPU and driver matrix, sustained budgets, complete dialogue and localization presentation. |
| 02 Physics and motor | Character and support movement, steps, sensors, sweeps, rewind, dynamics and cloth covered by the motion suite. An exactly tangent floor supports the actor on the first tick. | Cross-target live physics and performance parity, and historical moving cover in a live match. |
| 03 Audio and hearing | Strides from actual collision-resolved travel, offline and callback mixer tests, captions while muted, and authorized bot hearing. | Native and browser audio output, physical route changes, and production codecs. |
| 04 Input | Keyboard events through the mapper, wire codec and receiver, with touch, gyro, focus and cancellation acceptance tests. A dropped input cancels Fire, then movement fallback expires. | Native Android input and device testing across the full set of adapters. |
| 05 Animation | Rig and inverse bind, clip sampling, projected blend-space weights, two-bone IK, and chronological marker playback and restore. | Playable animation pipeline with layered hands and skinning, support-relative foot locks, and timed dialogue presentation. |
| 06 Scenes | Scene hierarchy, generation checks and scene-to-physics handoff. | Full project prefab expansion and streamed world transfer. |
| 07 Scripting | Typed script dispatch, waits, validation, and reference-room checkpoint handoff. | Complete creator graph runtime and authored transactional branches across sessions. |
| 08 AI | Deterministic route choice and a region-only hearing cue that changes the guard's goal. | Full navigation-mesh and crowd integration with authored perception scenarios. |
| 09 Multiplayer | Intact-party assignment, admission conditions, reordered chunks, command finalization, prediction replay, rewind and grant revocation. | Live authenticated client/server transport, baselines and reconnect against real clients, durable match results, and network impairment trials. |
| 10 Assets | Dependency cook, package and manifest verification, load recovery, staged activation and rollback. | Full platform content decoding, storage backends and production publishing infrastructure. |
| 11 Creator tools | Document and journal recovery, undo, export/reopen and static validators. | Phone and desktop authoring shells and physical offline export and restore. |
| 12 Infrastructure | Timing, scoped events, jobs, memory bounds, leases and atomic save tests. | Actual host services and deployment, durable platform storage and multi-host coordination. |
| 13 Story and co-op | Mission joins, one-time grants, deadline-bound votes, checkpoint round trips, migrations, conversion and lease checks. | Playable branching campaign, multi-client co-op recovery, and complete checkpoint state applied to a restored world. |
| 14 Equipment | Reference catalog, exact cadence, reload, cancellation and charge timing, and a fixture connecting accepted input to cover-aware queries. | Full inventory and attachment transactions, aim and recoil integration, swept melee and projectile queries with complete effect handoffs. |
| 15 Effects | Simultaneous damage, pre-clamp credit, deduplication, healing interruption, status expiry, obscuration and roster locks. | Complete authored ability lifecycle and sustained match integration, including assist history. |
| 16 Modes | Full-tick Deathmatch and Relay Rack reduction, score ties, stale-event rejection and spawn selection. | Host phase transitions, respawn scheduling and reset across playable matches. |
| 17 Watchdog | Static graph checks on all three fixtures with deliberate defects, the sight/timer boundaries, and opposing deltas compared across different hidden positions. | Geometry-backed tests for the 24,300 placement and lineup combinations, protected blocker-state coverage and live observations across all consumer surfaces. |
| 18 Validation | Workspace and platform build checks, cross-crate scenarios, percentile checks, and rollback state transitions. | Measured device and live-network evidence for delivery gates A–G and an independent pilot. |

Each Watchdog fixture defines 8,100 possible placement and lineup combinations. The static validator checks socket metadata and routes, reports the size of the runtime matrix, and records zero executed runtime cases. Six sockets on a side also fail the documented leave-one-out publication check.

## Reproduce the checks

```sh
cargo test --locked --workspace --all-features
cargo run --locked -p rg-demo --bin rg-headless
cargo check --locked --workspace --all-features --target x86_64-pc-windows-gnu
cargo check --locked --workspace --lib --target aarch64-linux-android
```

Run the seven [offscreen scenarios](rendering-physics-implementation.md) with a Vulkan adapter. The review used SwiftShader for captures and headless Chromium WebGPU for the browser path. The browser smoke test enters the room, switches quality, opens the door, and walks through the checkpoint. It also checks presentation and touch entry at a phone-sized viewport. The Windows and Android commands check compilation. Device playthroughs, audio hardware and thermal measurements remain open.
