# World, scenes, scripting and AI implementation

The first world slice follows the [world tick](logic/00-world.md), [scene lifecycle](logic/06-scenes.md), [typed rules](logic/07-scripting.md) and [agent behavior](logic/08-ai.md). It runs in the reference room at 60 simulation ticks per second.

## Runtime boundaries

| Module | Responsibility |
|---|---|
| `rg_world::scene` | Stage an authored hierarchy with unique IDs, required parents, finite world poses and inherited enablement. Publish a replacement only after validation and with a strictly newer epoch. Retire descendants before their parent. |
| `rg_world::script` | Validate a typed graph of flag requests, enablement branches, positive waits and exits. Reject bad edges and cycles that can run without yielding. Deliver host-owned requests tagged with the triggering fact. |
| `rg_world::ai` | Search directed, positively weighted waypoints with deterministic Dijkstra ordering. Update fixture-controlled links and select between patrol and investigation using expiring, authorized hearing evidence. |
| `rg-demo` | Own the tick and commit checkpoint requests. Convert guard intent through `rg_input::BotIntentInput` and validate the resulting `rg_core::TickCommand` before using the same capsule motor as the reference replay. |

Scene objects are supplied as a flat Rust list with optional parent links. Each local rigid pose composes with its parent in parent-first order. The authored ID becomes the live serial within one epoch, and retired serials are never reissued during that epoch. The host schedules replacement, enablement and retirement at its structural barrier.

A script runner accepts up to 256 input triggers per dispatch and deduplicates by owner and fact at the matching tick. It processes due timers first and ignores triggers from another epoch. Timers are canceled when their owner is disabled or stale at a dispatch boundary. Graphs have up to 128 nodes and runners have up to 256 pending timers. A wait that cannot be queued discards the current slice's requests and reports the rejected activation. The host owns flag validation and commit. Recreate the runner when starting a fresh tick timeline.

A guard can receive an exact acoustic observation from `rg-audio` and project its approximate position onto authored waypoints. Coarse hearing consults a region marker supplied by the host. Memory yields to patrol at the exclusive expiry tick or when the host revokes it. Route results distinguish a disconnected goal from an exhausted expansion budget. Hosts resubmit a bounded search after link changes and pass all movement through physics.

## Reference room trace

1. Scene staging resolves the checkpoint sensor's rigid pose from its parent. The host installs the collider in the physics query scene.
2. The bot fixture feeds an authorized region-only cue to the guard before motion. The cue identifies a region, and the guard selects the authored waypoint for that region. No playback device is opened.
3. The bot approaches the door and waits on the near side. The fixture issues an ordinary interaction command at tick 146. The navigation link opens for the next intent once the previously committed door height gives the standing capsule clearance.
4. The physics sensor reports entry after motion. The host creates a physics fact at that tick, dispatches the checkpoint rule in the rules phase, validates its flag request and publishes the committed checkpoint value.

The original movement replay also goes through the checkpoint rule. The guard demo checks the audio-to-agent handoff with an authored cue. Existing audio acceptance tests exercise portal loss, occlusion and mixer behavior separately.

## Verification

```sh
cargo test --locked --workspace --all-features
cargo run --locked -p rg-demo --bin rg-headless
cargo check --locked --target wasm32-unknown-unknown -p rg-demo --lib --features graphics,dynamics
```

Acceptance covers invalid scene replacements and stale handles, inherited enablement and retirement, immediate cycles and invalid waits, duplicate fact delivery, canceled timers, deterministic route ties and door-link changes, coarse-region privacy, evidence expiry and checkpoint crossing at all three render schedules. The [audio and input notes](audio-input-implementation.md#verification-and-limits) record the separate PR #2 merge verification.

## Remaining milestones

The scene registry needs prefab expansion and overrides, component ownership, authored asset loading and streaming, preservable scene state and scalable transform updates. The script runtime needs additional typed operations, transactions across state owners, signal waits, checkpoint restoration and editor tooling. AI needs sight queries, richer decision state, a baked navigation mesh, resumable search, route repair and crowds. The reference room still needs device audio output and compiled content pipelines before it can exercise the complete platform path.
