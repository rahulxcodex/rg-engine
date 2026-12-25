# 12 · Platform services and core infrastructure

[Systems index](README.md) · [Rendering](01-rendering.md) · [Multiplayer](09-multiplayer.md) · [Algorithms and checks](../logic/12-infrastructure.md)

The same simulation must run in a desktop window, an Android activity, a browser tab and a display-free server. Platforms report available capabilities at startup. The project declares its minimum requirements. Unsupported optional features select a named fallback. Missing essential capabilities produce an explanation before loading the world.

## Ownership and failure boundaries

| Service | Responsibility | Required behavior under stress |
|---|---|---|
| Platform abstraction | Adapt lifecycle, permissions, devices, storage and networking to shared operations. | A denied optional permission disables only its feature. Offline play needs no connection. |
| Window management | Handle desktop windows, Android surfaces and browser canvases, pixel density, orientation and focus. | A zero-size or lost surface suspends drawing. Recreate size-dependent targets and refresh input mapping on return. |
| GPU abstraction | Use wgpu for adapter selection, limits, resource binding, submission and completion. | Recover from device loss using resource descriptions. No GPU initialization on the host. Metal remains an option for later Apple targets. |
| File system | Separate read-only packs, writable projects, saves, cache and diagnostic storage. | Resolve logical paths within their mount. Validate quota, partial writes and cancellation. Preserve a known-good save. |
| Memory management | Separate persistent data, scene allocations, temporary frame buffers, upload pools and audio buffers. | Account for peak overlap. Free scene data after dependent work completes. Report outstanding handles. |
| Mathematics | Define vectors, matrices, dot and cross products, quaternions, projections and spatial tolerances. | Use meters, seconds, Y up and right-handed coordinates. Reject invalid numbers and unsafe inversions at boundaries. |
| Time management | Own monotonic elapsed time, fixed simulation ticks, UI time and audio timestamps. | Clamp client catch-up. A suspended tab cannot advance a campaign by an hour on resume. |
| Job system | Schedule independent work with declared inputs, dependencies, priorities and cancellation ownership. | Recheck generation on completion. Respect a memory budget as well as worker availability. |
| Multithreading | Isolate writable world state, renderer, device callbacks and worker data. | Keep a single-threaded path for constrained browser environments. A slow background task cannot block audio. |
| Event system | Carry intent, confirmed facts and presentation cues with scope, ordering and audience. | Deduplicate retries. Bound queues. Never discard a critical transaction silently. |
| Logging | Record severity, subsystem, build, scene, tick, frame, action identity and reason. | Limit repeated messages, redact sensitive data and keep private facts out of client reports. |

## A frame is not a tick

Start the world at 60 ticks per second. At a stable 30 fps, one displayed frame normally covers two simulation ticks. At 120 fps, two frames may share one tick. Timestamp input before stepping. Accumulate monotonic time, consume full tick intervals, then use the remaining fraction to interpolate display state. The camera can preview local aim separately.

Use the [six phases of the blueprint](../RG-Engine.md) for every authority. First validate commands and due timers, then move bodies, resolve actions, commit effects, evaluate rules and publish. Allow a client at most four catch-up ticks per frame. After a long online stall, replace stale state with an authorized baseline. An offline pause freezes the simulation clock while menus remain responsive. The server tracks missed deadlines instead of dropping gameplay time.

## Concurrency and event discipline

- **Single writer.** The simulation owns mutable components. Jobs receive immutable inputs and return results tagged with world generation and source revision. Commit at an explicit boundary, using stable ordering where results affect gameplay.
- **Dependency example.** Reading a mesh precedes decoding. Collision preparation and visual upload can then proceed independently. The physics owner accepts the collision result. The renderer handles upload. Both signal required readiness before a playable scene starts.
- **Backpressure.** Coalesce obsolete preview work and replaceable snapshots. Postpone optional streaming. Reserve capacity for save and result completion. If a critical queue cannot accept an operation, reject it explicitly before changing its associated state.
- **Event lifetime.** Index a command by actor, session and sequence. A confirmed fact has a distinct identity and can cause several local cues. Unsubscribe listeners on deactivation and cancel scoped work on destruction.

## Start, suspend and stop

Initialize diagnostics, clock, storage and allocation tracking first. Select capabilities, create required devices, mount verified resources and activate the entry world. On suspension, stop new input, preserve the latest safe checkpoint and release replaceable presentation resources. Save during normal progress as forced process termination can skip shutdown. On exit, stop admission, settle durable work, drain jobs and device readers, then release worlds, devices and platform resources.

**Acceptance checks.** Test resize, orientation, permission denial, storage exhaustion, backgrounding, GPU loss and worker cancellation. Run a dedicated match without a display or audio device. Compare an offline room on one thread and several workers. The same inputs should produce the same authoritative events in the same build.
