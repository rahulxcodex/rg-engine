# 12 · Platform, timing and core services

[Logic index](README.md) · [System brief](../systems/12-infrastructure.md) · [Tick contract](00-world.md) · [Budgets](18-validation.md)

**Owners** — platform adapters report capabilities and lifecycle events. The world scheduler owns simulation time. Jobs operate on captured inputs. Device owners manage submissions and completion. Each service must describe how it fails without corrupting the active world.

## 12.1 Start a host

Initialize diagnostics, monotonic clock, allocation tracking and logical file mounts. Resolve the launch graph, query device limits, select approved fallbacks, verify required packs and establish the entry world or admission screen. On startup failure unwind only initialized services in reverse dependency order. Report the missing capability, target and possible remedy.

| Target | Initial adapter path | Lifecycle rule |
|---|---|---|
| Android ARM64 | GameActivity, Vulkan through wgpu, CPAL, local project storage and document picker | Suspend on surface loss, release interrupted contacts, recreate safe-area mapping and audio route on return. Assume process death can skip shutdown. |
| Browser | WebAssembly, WebGPU on a secure origin, Web Audio and transactional browser storage | Start with a single-thread path. Acquire sound and pointer lock by gesture. Zero-size canvas stops drawing. Detect cache loss before claiming offline readiness. |
| PC | Desktop window events, DX12 on Windows or Vulkan on Linux, native sound | Coalesce resize events, update logical-to-physical scale and rebuild size-dependent targets. Cancel input on focus loss. |
| Headless Linux | Monotonic deadlines, required packs and session services | No window, audio device or GPU. Keep collision, gameplay poses, sensory facts and rules. |

Denying optional gyro permission selects touch controls. A missing required graphics feature selects a tested compatible profile or stops before admission. WebGL2 remains a separate feasibility check.

## 12.2 Schedule time without drift

Accumulate integer monotonic time differences multiplied by the tick frequency. Consume one second's worth of these scaled units per fixed step. This avoids repeatedly rounding 1/60 second to milliseconds. Keep the unconsumed fraction for interpolation. Use absolute server deadlines relative to the initial epoch. Ignore a negative clock delta and report discontinuity.

At 30 fps steady play normally consumes two ticks. At 120 fps two renders can share one tick. A client consumes at most four catch-up ticks in a frame. After a severe online gap stop predicting, clear stale edges, request a baseline and reset interpolation. In offline play distinguish sustained overload from suspension. Preserve small outstanding debt. Treat a long interruption as pause, reset the wall-time anchor and resume from the last committed world. UI time remains available. Audio uses a separate [sample anchor](03-audio.md).

The authoritative server records every missed deadline, sheds optional work and blocks new allocation before capacity is exhausted. Preserve gameplay order and duration. If the host cannot sustain a trustworthy match, invoke the declared interruption policy. Never silently skip a damage or vote tick.

## 12.3 Allocate and schedule jobs

| Lifetime | Allocation rule | Reuse condition |
|---|---|---|
| Persistent | Version tables, stable registries, device descriptions and service pools | Release after all dependents stop |
| Scene | Group component storage and spatial data by scene generation | Unloaded and all captured jobs and views released |
| Frame | Rotate linear scratch arenas for extracted records and transient lists | CPU readers finished and GPU fence completed |
| Streaming and audio | Reserve decoded overlap, bounded upload pages and preallocated sample rings | Last claim gone and device readers finished |

Declare job dependencies and reject cycles. Use Kahn's topological algorithm with a ready queue ordered by criticality, deadline and stable job ID. Start a job only when its inputs and memory reservation are available. Age optional jobs within their class. Split long tasks into bounded slices on single-thread browsers. Reserve space for critical save completion and recovery.

Workers return immutable results tagged with owner, generation and input revision. Recheck all three at the integration boundary. Drop stale results and free reservations even on cancellation. Independent decompression and culling may finish out of order. Simulation-sensitive decisions use deterministic work slices, an agreed readiness barrier or a recorded acceptance tick. The world thread never waits for a device callback.

## 12.4 Enforce service contracts

- **Math.** Use [canonical transforms](06-scenes.md). Compare squared distances for range, unit-vector dot products for facing and cross products for handed axes. Reject non-finite values, zero-length normalization and near-singular inverses. Name separate tolerances for contact, transform reconstruction and network rounding. Pin them in the simulation profile.
- **Files.** Separate read-only packs, editable projects, saves, replaceable cache and diagnostics. Resolve paths within the declared mount. Reject escape, ambiguous duplicate entries and excessive archive expansion. Check quotas and cancellation before switching generations. Verify writes on a copy and retain the previous good version.
- **Events.** Index subscriptions by fact class and scope. Freeze the subscriber list for a dispatch. Queue additions, removals and responses for the boundary. Coalesce replaceable previews and snapshots. Reserve capacity before a critical transaction or explicitly reject it. Deduplicate retries by [record identity](00-world.md).
- **Logging.** Record severity, owner, build, scene, tick, frame, action, resource totals and cause. Rate-limit repeats with a count and periodic summary. Redact credentials, private locations and sensitive user records. Use pseudonymous participation IDs, controlled retention and consent for diagnostics.

## 12.5 Suspend, recover and stop

Stop new input, preserve the latest confirmed safe point and release replaceable presentation resources. A personal suspension cannot pause a shared world. On resume check generations, permissions, resource residency and connection before accepting input. At exit stop admission, hand off durable work, cancel optional jobs, drain device readers, release worlds and unwind devices and mounts.

**Check** — resize to zero during an upload, cancel its scene, deny optional permission and resume after one hour. Expect no stale attachment, time burst or replayed tap. Repeat the same room on a single worker and several workers, reversing decode completion order. Compare committed facts and peak allocations.
