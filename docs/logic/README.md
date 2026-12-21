# RG Engine · Logic and algorithms

[Repository](../../README.md) · [Architecture blueprint](../RG-Engine.md) · [System briefs](../systems/README.md)

**Design only.** These chapters describe how RG Engine should behave. The [blueprint](../RG-Engine.md) sets the targets and the [system briefs](../systems/README.md) define the responsibilities. This guide supplies algorithms, execution order, conflict rules and expected results for future implementation. No runtime or benchmark results exist yet.

For a first task, read [the six tick phases](00-world.md#003-advance-one-60-hz-tick), then follow [one movement through an edited door](00-world.md#005-trace-one-edited-doorway). Pick the numbered block that owns the next decision. A task can be as small as **02.2**, moving a capsule. It need not include rendering, bots or game rules.

## How to use a block

1. Read its system brief and the [identity and ordering rules](00-world.md). Pin the applicable project profile. Use the table below to identify the incoming data and the next consumer.
2. Give one owner responsibility for each change. Specify what happens on a duplicate request, interruption or missing dependency. Keep local prediction and presentation separate from committed state.
3. Work through the chapter's normal case and one failing case by hand. Compare the first observable difference at the handoff. Use [18.1](18-validation.md#181-record-comparable-runs) to choose the integrated scenario.
4. Distinguish shared rules from project choices. Where the briefs leave a choice open, this guide proposes a starting algorithm or policy. Keep tunable values in the relevant profile and record any change that affects replay, save or network compatibility.

## Find an implementation task

The numbers 01–13 match the existing system chapters. The **Reads** column names the inputs a task can use in isolation. The final column gives the first result to verify with the next system.

| Block and scope | Reads | Produces and first check |
|---|---|---|
| [00 · World and replay](00-world.md) | Launch profile, command stream, seeds | Six ordered phases and owner digests. A headless door replay spends one key. |
| [01 · Rendering and HUD](01-rendering.md) | Authorized scenes, poses, materials, device limits | Ordered passes and readable UI. Zoom preserves the center ray. |
| [02 · Physics and character motor](02-physics.md) | Legal motion, layers, shapes, support motion | Corrected pose and travel segments. A blocked 5 cm move advances only 2 cm. |
| [03 · Audio and hearing](03-audio.md) | Ground segments, events, audience and portals | Acoustic observations and local mix. Muting cannot change bot decisions. |
| [04 · Input](04-input.md) | Timestamped devices, bindings, context stack | Sequenced intent. A tap between frames creates exactly one press. |
| [05 · Animation](05-animation.md) | Rig, support-relative motion and action clock | Skinning palette, sockets and markers. Skipping a frame cannot move a reload transfer. |
| [06 · Objects, scenes and prefabs](06-scenes.md) | Stable IDs, templates, components and saved deltas | A live hierarchy. A retired slot rejects an old callback. |
| [07 · Visual scripting](07-scripting.md) | Typed graph, snapshot, fact or timer | Validated grouped requests. Two users spend one shared key once. |
| [08 · AI, bots and crowds](08-ai.md) | Permitted evidence, agent profile and navigation mesh | Goals, A* routes and ordinary commands. Hidden movement cannot refresh memory. |
| [09 · Multiplayer](09-multiplayer.md) | Parties, versions, commands and recipient permissions | Seat ownership, correction and filtered state. A stale packet cannot restore a revoked grant. |
| [10 · Assets and upgrades](10-assets.md) | Content graph, target, memory and version constraints | Verified packs and shared resources. Two rooms can share one mesh. |
| [11 · Creator tools](11-tools.md) | Project revision, gesture and selected IDs | Undoable edit and affected bakes. A phone project reopens offline and on desktop. |
| [12 · Core services](12-infrastructure.md) | Platform capabilities, clocks, storage and jobs | Lifecycle, memory and scheduling. A resumed tab cannot simulate an hour of missed input. |
| [13 · Story and co-op](13-story.md) | Missions, choices, participants and durable slot | One committed branch and recoverable checkpoint. Rejoin cannot duplicate a vote. |
| [14 · Equipment and attacks](14-equipment.md) | Definitions, inventory, trigger and query scene | Indexed attack proposals. Check all 24 records, melee, optics and throwables. |
| [15 · Effects, abilities and roles](15-effects.md) | Contacts, protection, attributes and roster | Batch outcomes and bounded powers. Two lethal contacts cause one death. |
| [16 · Modes, scoring and respawn](16-modes.md) | Confirmed events, affiliations, phase and map | One outcome after the entire tick. A multi-target action earns one Relay Rack stage. |
| [17 · Watchdog and maps](17-watchdog.md) | Sockets, paths, votes, visibility and damage | Private placement, timed grants and round result. Both destructions on the final tick draw. |
| [18 · Integration and delivery](18-validation.md) | Reference scenarios, device profiles, evidence | Acceptance criteria, performance limits and release or rollback decisions |

## Trace a feature across owners

| Feature | Read these blocks in order | Boundary to protect |
|---|---|---|
| Move, hear and display a step | [04.3](04-input.md#043-build-and-consume-a-command) → [02.2](02-physics.md#022-move-the-character) → [03.1](03-audio.md#031-emit-an-occurrence) → [05.2](05-animation.md#052-choose-and-sample-a-pose) and [03.3](03-audio.md#033-play-and-mix) → [01.3](01-rendering.md#013-order-passes-and-light-the-scene) | Actual travel drives steps. Rendering may stall independently. |
| Edit and reopen a room | [11.1](11-tools.md#111-turn-a-gesture-into-an-edit) → [06.3](06-scenes.md#063-propagate-transforms) → [11.2](11-tools.md#112-dispatch-to-the-right-editor) → [10.1](10-assets.md#101-discover-and-rebuild-only-affected-content) → [11.3](11-tools.md#113-autosave-and-preview) → [06.2](06-scenes.md#062-allocate-and-activate) | Preview changes never overwrite the authored project. |
| Unlock an interaction and save | [04.2](04-input.md#042-route-one-edge) → [07.2](07-scripting.md#072-dispatch-an-activation) → [13.2](13-story.md#132-advance-objectives-in-phase-5) → [13.5](13-story.md#135-commit-and-restore-a-checkpoint) → [06.2](06-scenes.md#062-allocate-and-activate) | One committed fact survives a new world generation. |
| Correct a remote shot | [09.3](09-multiplayer.md#093-accept-commands-and-publish-differences) → [02.1](02-physics.md#021-prepare-the-query-scene) → [14.3](14-equipment.md#143-resolve-a-shot) with [09.4](09-multiplayer.md#094-predict-align-and-correct) → [15.1](15-effects.md#151-resolve-one-batch-of-effects) → [16.1](16-modes.md#161-enter-a-match-and-advance-a-phase) → [09.3](09-multiplayer.md#093-accept-commands-and-publish-differences) | A client supplies intent. The server decides contact and credit. |
| Hide and find an objective | [17.1](17-watchdog.md#171-admit-a-layout) → [17.2](17-watchdog.md#172-select-and-lock-privately) → [17.3](17-watchdog.md#173-compute-knowledge-before-replication) → [09.3](09-multiplayer.md#093-accept-commands-and-publish-differences) → [01.4](01-rendering.md#014-compose-sprites-text-and-hud) and [03.2](03-audio.md#032-compute-hearing) | Filter before replication, sensing and presentation. |
| Ship a compatible update | [00.1](00-world.md#001-resolve-a-launch-profile) → [11.4](11-tools.md#114-package-and-check) → [10.4](10-assets.md#104-activate-an-upgrade) → [18.4](18-validation.md#184-operate-and-roll-back) | A running session stays pinned to one release. |

## Example handoff for a coding agent

**Task 02.2 · Grounded motion against a door.** Use the world units and phase order in 00, the query contract in 02.1 and the input from 04.3. Accept a capsule already traveling at 3 m/s on level ground. A closed door permits 2 cm of safe travel. Return corrected pose, support material and ground segments to 03.1. On the next tick return zero forward travel while blocked. The test starts 2 cm short of the next step, so the two ticks together produce one footstep. Keep audio sample selection, animation, door unlocking and networking with their owners. Repeat after the door opens and compare the [trace](00-world.md#005-trace-one-edited-doorway).

## What remains configurable

- **Engine contracts** include one authority, fixed simulation order, scoped IDs, bounded work, atomic grants, permission filtering and recoverable storage. Keep these consistent across the phone, browser, PC and headless host.
- **Proposed choices** include same-tick cancellation priority, movement sweep cap, missing-input grace, status arithmetic, elimination credit, spawn weights and voting fallbacks. These make examples reproducible. They remain subject to review and measurement.
- **Optional fixtures** in 14–17 exercise the original FPS requirements. The 24 firearms, six roles, 4v4 teams, Deathmatch, Relay Rack and Watchdog belong to a test project. A story can omit all of them. An online project can omit story. An offline project can omit networking.
- **Measurements still required** include device support, sustained performance, transport behavior, gameplay tuning and balance. Use [the original experiment](../RG-Engine.md) and [acceptance gates](18-validation.md) before treating a target as proven.
