# RG Engine · Systems design

[Architecture blueprint](../RG-Engine.md) · [Logic and algorithms](../logic/README.md) · [Repository home](../../README.md)

**Planning only.** These chapters specify decisions, examples and acceptance tests for a proposed first-person engine. The original blueprint sets the performance targets and project milestones. This supplement expands the design to cover offline story campaigns, competitive multiplayer and cooperative story sessions. All three use the same scene format, simulation and authoring tools.

## Find a system

Each brief links to its matching [algorithm chapter](../logic/README.md). The numbering is shared for 01–13. Read [00](../logic/00-world.md) for the tick order and [18](../logic/18-validation.md) for integrated checks.

| Chapter | Question it answers |
|---|---|
| [01 · Rendering](01-rendering.md) | How does the engine draw a lit 3D room, moving characters and a 2D interface on different GPUs? |
| [02 · Physics](02-physics.md) | Who moves a character, what blocks it and how do forces and contacts resolve? |
| [03 · Audio](03-audio.md) | Which sounds reach the listener, how are they mixed and what can a bot hear? |
| [04 · Input](04-input.md) | How do touch, keyboard, mouse and controllers produce the same action? |
| [05 · Animation](05-animation.md) | How are poses blended, corrected and synchronized to gameplay? |
| [06 · Objects and scenes](06-scenes.md) | How do entities, components, hierarchies, transforms and prefabs survive creation and unload? |
| [07 · Gameplay scripting](07-scripting.md) | How can a creator express interactions, abilities, quests and rules without editing the engine? |
| [08 · AI and navigation](08-ai.md) | How do bots perceive, decide, plan routes and pass one another? |
| [09 · Multiplayer](09-multiplayer.md) | How do players find a game, join, predict, synchronize and reconnect? |
| [10 · Assets and resources](10-assets.md) | How does source content become a bounded set of usable resources? |
| [11 · Creator tools](11-tools.md) | How do level editing, inspectors, debugging, profiling and builds work together? |
| [12 · Infrastructure](12-infrastructure.md) | Who owns platform services, memory, threads, time and events? |
| [13 · Story and co-op](13-story.md) | How do authored choices, missions, saves and shared progress survive interruptions? |

## How developers select capabilities

The developer selects an entry scene, target devices and optional modules in the project settings. The editor resolves dependencies, explains what each selection adds and checks for incompatible choices before export. Multiple launch profiles can share the same project content. A local profile starts a world directly. An online profile creates or joins a session before entering the world.

| Engine mechanism | Supplied by the project | What to reject before export |
|---|---|---|
| World and simulation | Component definitions supported by the selected engine version, prefab instances and area links | A required component, asset or entry scene cannot be resolved. |
| Gameplay graphs | Action bindings, conditions, event handlers and outcomes | A graph references an unavailable capability or tries to write a value it does not own. |
| AI | Actor profiles, perception limits, navigation requirements and goals | An agent requires an unbaked route type or unknown traversal ability. |
| Session service | Seat counts, teams, admission rules, reconnect policy and optional matchmaking | An online profile lacks an authority or a compatible protocol. Private sessions can omit matchmaking. |
| Story service | Mission graphs, choice policies, save schema and checkpoints | A required branch lacks a valid exit, restore target or migration path for supported saves. |
| Co-op integration | Choice ownership, shared and personal progress, late join and recovery rules | Multiple writers control the same campaign slot or a shared choice has no resolution rule. |

**Independence test.** Disable the FPS equipment package, role selection and competitive scoring. A creator must still be able to build a first-person scene with an interaction, dialogue and a save. Next disable story, enable a session and replicate the interaction without creating a campaign slot. Finally enable both and verify that reconnecting restores the same committed interaction once. These tests check the engine boundary without prescribing game content.

## How the six systems in the reference diagram cooperate

![Keyboard, bot and network input enter gameplay rules, then physics. The committed scene supplies replication, animation and audio. Rendering consumes the animated scene.](movement.png)

The arrows follow **one movement command**. A renderer also reads static scene data. A dedicated server stops after publishing authorized state and events. An online client renders its own predicted movement alongside permitted server updates.

### Follow one step through a doorway

1. **Input.** Pressing W, pushing a stick or dragging a touch control produces forward intent for one simulation tick. A bot can request the same movement from its current path.
2. **Gameplay.** The movement controller reads stance and the active rules. During a conversation it may allow looking but suppress walking. When control returns, it calculates the permitted speed.
3. **Physics.** On level ground at 3 m/s, a 60 Hz tick requests 5 cm of travel. If a closed door allows only 2 cm before the collision margin, the controller moves 2 cm and removes the blocked part. It reports the actual surface and displacement.
4. **Scene.** The world commits that result, updates attachments and accumulates 2 cm toward the next stride. Subsequent ticks against the closed door add zero. The online host includes the result in an authorized update.
5. **Animation and audio.** The pose follows actual motion. A stride crossing emits one footstep on the correct material. Continued pressure against a stationary door cannot generate walking sounds. Audio can proceed even if rendering stalls.
6. **Rendering.** At the next display frame the camera follows the corrected eye position. The lit door occludes the room beyond. A HUD prompt appears only if interaction is available.

**Change one fact.** An authorized interaction unlocks the door. Its moving collider opens gradually. Navigation permits passage once there is capsule clearance, audio transmission changes with the opening, and the same next movement command can now advance. A checkpoint remembers the door's logical state. A late joiner sees its current state without replaying the unlock sound.

## Where the work lives

| Layer | Owns | Output for the next layer |
|---|---|---|
| Development tools | Project editing, previews, import, diagnostics and export | Versioned scenes, rule graphs, validated asset packs and manifests |
| Runtime | World, actions, simulation, AI, story, replication and presentation | Committed state, player-specific views, durable progress and feedback |
| Core infrastructure | Clocks, memory, jobs, files, device access, GPU services and logs | Platform-neutral operations with explicit failure and cancellation |

### Three supported project profiles to validate

| Decision | Offline story | Competitive multiplayer | Cooperative story |
|---|---|---|---|
| Authority | Local world, no login | Dedicated match host | Authoritative session server |
| Time | Pause, checkpoint and resume | Continuous match clock | Continuous while connected unless a shared pause is accepted |
| Persistent state | Local campaign slot | Confirmed results and profile only | Shared campaign slot plus separate personal settings |
| AI | Companions, enemies and crowds | Rule-limited opponents or test bots | Server-controlled companions and enemies |
| Content | Stream the next area before transition | Complete required match assets before spawn | Coordinate area readiness and send current story state on join |
| Optional modules | Omit online services entirely | Omit narrative graphs and campaign saves | Include both, with a shared decision policy |

The small offline training project in the blueprint remains a packaging check. It may omit both story and online services. Conversely, a dialogue-focused project can omit the arsenal, roles and match scoring.

## How to prove the design in stages

These are additions to the [original gates in section 22](../RG-Engine.md). Their cost needs estimating after the first prototype, especially for co-op and editor work.

| Gate | Demonstration and release condition |
|---|---|
| A · Platform | Draw a textured 2D panel and a 3D room, receive actions and play a sound on Android, web and PC. Save one phone edit offline. |
| B · Foundation | Move through a prefab doorway. Reload the scene and replay the same commands headlessly. Show a matching final door and player state. |
| C · Gameplay | Run a complete eight-player match. Separately finish a short offline encounter with a bot and save after a choice. |
| D · Authoring | Build two branches with tools, restore both checkpoints, and test the three competitive modes. Verify a disconnected phone can open the story project. |
| E · Presentation | Measure one room with layered animation, shadows, voices and captions against the blueprint's device budgets. |
| F · Integration | Join a co-op campaign in progress, disconnect during a vote, migrate a save and test interrupted asset loading. Run the separate competitive coverage matrix. |
| G · Pilot | Have a creator outside the team ship a small campaign and a multiplayer project from the same engine release. Update their content and restore the prior release safely. |
