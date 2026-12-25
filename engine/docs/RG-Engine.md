# RG Engine

**Architecture proposal   /   01**

[Expanded engine systems plan](systems/README.md) · [Logic and algorithms](logic/README.md) · [Original PDF edition](RG-Engine.pdf)

**Scope update.** The engine must let developers build offline story projects, multiplayer projects and cooperative campaigns independently. The [story module](systems/13-story.md) and [networking module](systems/09-multiplayer.md) can be selected separately or together. The examples in sections 12–17 describe acceptance workloads. All game-specific content, tuning and rules remain project choices. The PDF preserves the original proposal.

A first-person engine for Android, browsers and PC

> Build one small room. Edit it on a phone. Join it from a browser and a PC. Prove that all three players see the same doorway, hear the same step and agree on who got there first.

### The decision

Own the simulation, renderer, authoring tools, network protocol and content formats. Use established libraries for hardware access, geometry queries and secure transport. Start with Rust, WebAssembly and a custom renderer over wgpu.

### The proof

Use small test configurations to verify module boundaries. An offline Android project must be able to exclude teams, matchmaking and unused equipment. A separate online 4v4 test project must support six roles, 24 firearms, three rule sets and a hidden robotic puppy that stays put once deployed. A story-only test must support branching and checkpoint restoration without a server. Enabling co-op must preserve the same progress rules on reconnect.

### The boundary

This is an engineering plan. The shooter examples define what the engine must make possible. Names, tuning values and layouts are replaceable test data. No game code, assets or balance decisions are required at this stage.

**Status**   /   Pre-implementation   ·   Proposed targets, no benchmarks yet

## 01   /   What to build first

The biggest risk is spending a year making a PC scene look good and discovering that its simulation, assets and tools cannot run on a phone. Make the smallest cross-platform build the first milestone. Add visual complexity only against measured budgets.

| Requirement | First supported path | Proof before expanding |
|---|---|---|
| Develop on Android | Touch editor with local save and offline play, using a built-in asset kit | Create a room, move a spawn, change a rule and play after restarting in airplane mode |
| Play on Android | Native ARM64 app, Vulkan, Android 10+ as a provisional floor | Test GPU features on actual devices, resume after interruption and sustain a match |
| Play on the web | Browser-executed WebAssembly with WebGPU over HTTPS, no install or streaming | Join from a cold cache, acquire pointer or touch input, resume audio and recover after tab suspension |
| Play on PC | Windows x64 with DX12 first, Linux x64 with Vulkan for development and servers | Join the same match with keyboard and mouse, resize live, recover a lost graphics device |
| Grow over time | Independently versioned game packages | Add a map and a firearm without rebuilding the engine, then restore the prior release |

### Reading guide

Use the [logic index](logic/README.md) for numbered implementation tasks. The [world contract](logic/00-world.md) expands section 05. [Equipment](logic/14-equipment.md), [effects and roles](logic/15-effects.md), [modes](logic/16-modes.md) and [hidden objectives](logic/17-watchdog.md) expand sections 12–17.

See the [systems index](systems/README.md) for the detailed logic behind these sections, including the [movement flow](systems/movement.png), [entity lifecycle](systems/06-scenes.md), [gameplay scripting](systems/07-scripting.md), [bot decisions](systems/08-ai.md) and [creator tools](systems/11-tools.md).

- **02–04** explain the research, technology choices and ownership boundaries.
- **05–11** describe the runtime, presentation, budgets, networking and services.
- **12–17** specify the reusable FPS features and the 4v4 acceptance project.
- **18–20** cover creating, distributing and upgrading games.
- **21–24** set the tests, delivery gates, staffing assumptions and first experiment.
- **25** lists primary sources and the limits of the research.

**Scope assumption.** PC means Windows first. A phone can author and test games. Release packaging can run on a build service. Full desktop asset production on a phone, consoles, open worlds and an online marketplace are outside version one.

## 02   /   What existing engines teach us

These observations come from public source and documentation. The design decisions in the right column are proposals for RG. Source links are in section 25.

| Evidence | Decision for RG |
|---|---|
| Godot’s main loop advances fixed physics steps separately from frame processing and caps catch-up work. | Keep match time independent of refresh rate. Bound client catch-up and recover from long pauses with fresh state. |
| Bevy extracts data into a separate render world. | Publish immutable frame records. A scope, a replay viewer and the main view can consume them without changing combat. |
| Quake III’s client interpolates snapshots and predicts movement using player commands. | Replay only the local player’s unacknowledged actions. Interpolate remote actors behind server time. |
| Valve’s Source SDK stores player history, clamps rewind time and checks for teleports. | Query a bounded historical collision scene. Never rewind across respawn, teleport or a round boundary. |
| Filament targets Android, desktop and WebAssembly with physically based rendering. | Test a shared material model against very different hardware budgets before investing in high-end features. |
| AssaultCube registers a fixed set of weapon types when equipping a player. | Keep the set of supported actions small. Let packages define how many weapon records use those actions. |

### How large should the arsenal be?

I counted **34 firearm definitions** in the inspected Counter-Strike 2 item data. That includes 10 pistols, 7 SMGs, 7 assault rifles, 4 scoped sniper rifles, 4 shotguns and 2 machine guns. Paired pistols count once. Knives, electrical equipment, explosives, utility and cosmetics are excluded.

AssaultCube’s equipment function lists **six base firearm slots** plus a paired-pistol variant, knife and grenade. These counts describe different games and counting methods. Neither establishes an ideal launch size.

**Recommendation.** Exercise 24 distinct firearms, with one knife and an unarmed action counted separately. Build three contrasting firearm examples first. Use generated test records later to prove the catalog has no 24-item ceiling. Avoid any dependence on restricted Unreal source, proprietary weapon tables or extracted assets.

## 03   /   Technology decisions

**Choose Rust and wgpu provisionally.** A single language can carry gameplay, the dedicated server, asset tools and most browser logic. The cost is managing browser limits and native integration. Treat successful builds on all targets as the decision gate.

| Area | Proposed stack | Responsibility and risk |
|---|---|---|
| Foundation | Stable Rust, Cargo workspace, glam, Serde | Typed units, transforms and authoring data. Lock compiler and dependencies after compatibility trials. Use explicit wire schemas. |
| Platform | winit, Android GameActivity, Gradle and cargo-ndk, wasm-bindgen and web-sys | Native lifecycle, canvas, pointer lock, browser storage and permission requests need platform-specific work. |
| Rendering | wgpu, WGSL, Naga validation | RG owns lighting, passes, batching and materials. Test shader limits per backend. WebGL2 is a separate feasibility target. |
| Collision | Parry 3D, optional Rapier for props | RG owns movement, hit tests and prediction policy. Keep rigid debris cosmetic. |
| Sound | CPAL for native output, Web Audio on browsers | Share event and mixing rules. Test unlock, latency and device changes independently. |
| Network | Browser WebRTC, libdatachannel C interface for native clients and Linux server, HTTPS signaling | One data-channel protocol. Isolate native bindings. Prove Android packaging, relay behavior and licensing early. |
| Tools | egui for inspectors, custom touch layout, Blender and glTF 2.0, KTX2 | Validate text input and gestures on phones. Build platform-ready texture packs offline. |
| Services | Rust with Tokio and Axum, PostgreSQL, object storage and CDN | Begin with local sessions. Add persistence when identity, results and releases need it. |

### Alternatives considered

C++ with SDL and Emscripten is viable if the team already has deep C++ experience. Budget separately for native memory safety and web glue. Building on an existing full engine would speed delivery of a game, but hands off much of the engine design the project wants to own. Keep the data schemas portable whichever language wins.

## 04   /   Boundaries that keep games separate

A project selects capabilities at build time and content at load time. Every module has one owner for its writable state. Communication across boundaries uses typed commands, immutable facts or stable asset references.

| Layer | Owns | Must remain independent of |
|---|---|---|
| Platform adapters | Clocks, files, touch, mouse, device events, storage, network I/O | Teams, maps, weapons |
| Foundation | Math, jobs, resource handles, diagnostics, versioned schemas | GPU, operating system specifics, game rules |
| World | Entity lifetime, components, fixed scheduler, collision, spatial queries, events and timers | Renderer, device callbacks, account services |
| Optional FPS package | Character motor, aiming, equipment, damage, status effects, perception | Particular roles, weapon counts and win conditions |
| Game project | Definitions, phases, spawning, scoring, team restrictions, disclosure rules | Hardware details and direct socket access |
| Presentation | Frame extraction, animation, lighting, sound, HUD and accessibility | Authority over hits, ammunition or scores |
| Hosts and tools | Client, headless server, preview, cooker, editor, test runner | Hidden copies of gameplay logic |

### Composition test

**Small Android project.** Include the local world host, movement, one weapon action, stationary targets, HUD and one room. Strip transports, account screens, role data, extra animations and unused textures. Verify the install manifest has no dependency on the competitive project.

**Online test project.** Load the same world and FPS modules into a Linux server. Connect eight clients with different render profiles. The server loads collision, gameplay poses, rules and visibility metadata. It needs no graphics device, input system or sound card.

**Extension rule.** A new rifle using an existing firing action is data. A ricocheting projectile requires a reviewed simulation action, prediction and replay tests, a capability version and editor support. A new scoring rule composed from known events belongs to the project. Promote features to the shared core only when a second project demonstrates the need.

## 05   /   The world and its clock

Use a compact entity-component model. A stable project ID identifies authored objects. A generational handle identifies a live instance and rejects stale references. Network IDs are scoped to a match and spawn generation. Never send memory addresses or storage indices.

**Coordinates.** Right-handed, meters, Y up, camera looking down local negative Z. Convert incoming asset orientation once at import. Use radians internally and degrees in the editor. Quantize network positions relative to a map cell. Store gameplay durations as ticks and presentation time in seconds.

### One server tick, in order

1. **Accept intent.** Collect sequenced commands for this tick. Validate membership, phase, ownership, rate and input range. Apply disconnects and due timers.
2. **Advance movement.** Resolve locomotion, stance, grounded state, dynamic obstacles and ability movement. Update the spatial index and the simplified hit poses.
3. **Resolve actions.** Validate resource costs, cooldowns, fire cadence and phase permissions. Trace hits and advance projectiles. Record proposed effects without killing actors mid-loop.
4. **Commit effects.** Apply protection, damage and healing in a specified order. Resolve simultaneous lethal damage as a batch. Emit each death or destruction once.
5. **Evaluate rules.** Apply objective outcomes before timeout, then scoring, end conditions and queued spawn changes. Commit structural changes at the barrier.
6. **Publish.** Save history, filter state per recipient, enqueue network updates, record replay facts and publish an immutable local frame.

### Keeping time stable

Start at **60 simulation ticks per second**. Render independently at 30, 60 or higher. Clients catch up at most four ticks per frame, then request a baseline after severe stalls. The server records every deadline miss and sheds optional work before refusing additional matches. Never silently slow a live match.

Keep gameplay edits on a single ordered thread initially. Parallelize read-only culling, decompression and asset preparation. Use explicit random streams per system and stable entity ordering for ties. Seek repeatable same-build replays. Cross-device floating-point identity is an unsafe assumption.

## 06   /   Movement, input and first-person feel

### One action vocabulary

Map mouse, keyboard, controller, multitouch and optional gyroscope to the same actions. Store press, release and held state separately. Sample look deltas at device rate and consume each delta once. Queue short taps across frames. Cancel held actions on focus loss, unplug or interrupted touch.

| System | Contract | Failure to test |
|---|---|---|
| Character motor | Swept capsule, acceleration, friction, walk, sprint, jump, air control, crouch, slope and stair limits | Corner snagging, tunneling, standing under a low ceiling, stepping over forbidden cover |
| World contact | Static triangle acceleration structure, dynamic shape index, tagged surfaces and explicit query masks | A cosmetic prop changes where one player can stand or shoot |
| Camera | Eye anchor follows stance. Apply immediate local look and separately bounded shake, bob and recoil | Seeing through a wall, reticle disagreement, animation moving the authoritative aim |
| Touch | Editable anchors, thumb zones, simultaneous move, look, aim and fire, left-handed presets | Finger reassignment when another touch ends, unsafe screen cutouts, rotation during play |
| Browser | Request pointer lock from a gesture and release to menus. Support drag look on touch | Stuck fire after escape, lost pointer lock, missed input after tab resume |
| Fair play | Record input category. Keep optional assistance explicit, capped and controlled by the playlist | An unannounced platform bonus in a mixed competitive match |

### First-person contract

The wearer sees arms and equipment. Other viewers see a synchronized full-body proxy for movement, audio and hit testing. Death and spectator cameras in the example remain first person. A developer-only free camera is disabled in public matches.

Keep world field of view independent of the weapon presentation lens. Use a vertical reference angle with a competitive aspect-ratio policy. Provide separate sensitivity per zoom, toggle or hold controls, adjustable text size, high-contrast team shapes, subtitle options and reduced motion. Visual comfort settings must preserve gameplay timing and the visibility of cover.

## 07   /   Rendering for three device classes

**Art target.** Aim for materials that read at arm’s length, stable distant silhouettes, believable light indoors and outdoors, and immediate feedback. A premium military FPS is a reference for these qualities. Visual parity needs measured hardware, skilled artists, lighting work and sustained content production.

### A frame from world to screen

1. Extract transforms, pose palettes, light lists, material handles, decals and particles. Cull by cell, frustum and distance. Select mesh detail with hysteresis to avoid visible switching.
2. Build sunlight shadows and probe lookups. Render opaque surfaces with a forward lighting path. Use a short per-object light list on small devices and clustered lighting on capable GPUs.
3. Shade metallic and rough dielectric materials with a consistent energy-conserving model, normal maps, baked indirect light, reflection probes and a calibrated exposure range. Keep a neutral reference room for asset checks.
4. Composite transparent effects, smoke and particles. Use one shared occlusion volume for competitive smoke. Vary cosmetic particle count only.
5. Render first-person arms with a separate depth policy and wall-proximity poses. Apply anti-aliasing, tone mapping, restrained bloom, color grading and a full-resolution HUD. Keep blur and film grain optional.

### Scale quality without changing the match

| Low-cost path | Higher-cost path | Invariant |
|---|---|---|
| Baked ambient lighting, one short-range shadow map | Cascaded sun shadows, local shadows, ambient occlusion | Minimum player contrast and identical door states |
| Reduced texture mips and simplified geometry | High-resolution normals, decals and reflections | Cover silhouette, collision and gameplay sightlines |
| Single-view zoom, spatial anti-aliasing | Optional second-view optic, temporal anti-aliasing with motion vectors | Reticle alignment, magnification and information policy |
| CPU culling and uniform buffers | Optional compute culling and light grids | Same visible game objects at required ranges |

Precompile a bounded set of material variants. Warm critical pipelines before spawning. Track shader compilation and GPU stalls separately. If WebGL2 cannot preserve these invariants, show an explicit compatibility screen on unsupported browsers.

## 08   /   Animation, sound and feedback

### Keep the event and its presentation separate

A confirmed gameplay event carries tick, source, target where permitted, surface, position, intensity and a unique action ID. Animation, audio, particles, captions and HUD subscribe independently. A predicted event uses the same ID so confirmation does not double-play it.

**Animation.** Import a canonical skeleton, skin weights, sockets and clip markers. Blend locomotion by speed and direction. Layer upper-body actions over movement, then grip alignment, aiming and constrained procedural recoil. Use hand targets for different magazines and grip positions. Drive crouch height and collision from simulation. Animation follows the agreed reload and hit windows.

| Sound family | Inputs and behavior | Test |
|---|---|---|
| Footsteps and landing | Travel distance, gait, stance, contact material and landing speed. Choose nonrepeating samples. | Changing frame rate leaves step timing unchanged. Metal, water and concrete remain distinguishable. |
| Firearms and mechanisms | Close transient, mechanical layer, distant report, indoor or outdoor tail and reload cues | A local shot plays once under network correction. Distant bursts respect the voice budget. |
| Punch, knife and impact | Swing, confirmed contact and material-dependent response | A miss makes no confirmed hit sound. Occluded hits do not identify a hidden target. |
| Grenades and abilities | Throw, bounce, fuse, effect onset, expiry and counter cues | Critical cues survive a busy mix. Captions obey the same disclosure rules. |

### Mixer and interface

Group sound into world, local actions, communication, music and UI buses. Prioritize critical nearby events. Apply distance curves, limited occlusion rays, room reverb sends, a peak limiter and optional headphone spatialization. Stream ambience and keep short cues decoded. No blocking file work inside audio callbacks.

The HUD binds to an authorized view of health, protection, ammunition, grenades, ability timers, score, phase and objective knowledge. Show damage direction only when rules permit it. Use shapes as well as color. Resume audio after a browser gesture and handle Android focus loss and route changes.

## 09   /   Performance contracts

These are **initial engineering budgets** for a representative 4v4 room. Revise them against measurements. Browser memory means tracked engine allocations plus estimated resident graphics resources, excluding browser overhead. Report actual process memory separately.

| Profile | Starting workload | Frame target | Working set | Texture pool |
|---|---|---|---|---|
| Android baseline | 4 GB ARM64 phone, Vulkan, 720p internal | 30 fps, 33.3 ms | 650 MiB | 200 MiB |
| Android performance | 8 GB phone, 900p dynamic | 60 fps, 16.7 ms | 1,000 MiB | 360 MiB |
| Desktop web | Integrated GPU, WebGPU, 720p | 60 fps, 30 fallback | 512 MiB | 160 MiB |
| PC high | 6 GB discrete GPU, 1080p | 60 fps, 120 stretch | 2.5 GiB | 1.25 GiB |
| Linux match host | Eight clients, one match | 60 ticks/s | 256 MiB per match | None |

### How to measure

Use the same recorded run through a doorway, an outdoor lane, eight animated actors, several effects, a zoom transition and a simultaneous objective attack. Capture frame-time percentiles, CPU and GPU time, peak allocation, upload stalls, audio glitches, network queue age and device temperature. Repeat after a cold load and after 20 minutes on a phone.

At 60 fps, start with 6 ms CPU and 13 ms GPU budgets that overlap. Require p95 frame time within the selected interval and p99 within 1.5 times that interval during play. For the server, aim for p99 simulation under 8 ms and flag every missed 16.7 ms deadline. Stop increasing content density when these fail.

### Loading and degradation

Target a compressed web entry of 8 MiB or less and a first playable room of 25 MiB total or less. At 20 Mbit/s, 25 MiB takes about 10.5 seconds before processing. Stage the room behind a progress screen. Under pressure reduce effects, shadow range, render scale and texture residency in that order. Never degrade hit tests, enemy visibility rules or simulation rate.

## 10   /   Multiplayer and hit agreement

Use one authoritative Linux match host, including for mixed-platform play. Offline games run the same rules in process. Clients submit intent. The host decides legal movement, ammunition, hit results, objective state and scores.

### Transport and timing

- **Connection.** Exchange an authenticated, short-lived match ticket and WebRTC session details over HTTPS. Each client connects to the server. Use ICE with STUN and a TURN relay fallback. Budget and monitor relay costs.
- **Fast channel.** Unordered data with no retransmissions for input and snapshots. Sample at 60 Hz, initially send input at 30 Hz with recent commands repeated. Deduplicate by sequence number. Send state at 20 Hz against an acknowledged baseline.
- **Reliable channel.** Ordered delivery for admission, phase transitions, inventory grants and results. Use event IDs and acknowledgments. Keep asset downloads off this connection. Split baselines into bounded chunks.
- **Budget.** Start with an average of 25 KiB/s down and 8 KiB/s up per client for game payloads. Measure transport overhead separately. Drop obsolete deltas under pressure, then request a fresh baseline.

### Example of a corrected shot

A player steps out, aims and fires. The client predicts movement, flash, recoil and ammunition. The host estimates the view time from measured latency, clock offset and interpolation delay. It validates the command sequence and weapon state, then queries historical player poses and relevant moving cover. Cap rewind at 150 ms initially. Never take the client’s hit claim as evidence.

Confirm damage once. Rebase the shooter on the last acknowledged state and replay later inputs. Blend small visual corrections and snap on discontinuities. Interpolate remote actors using an adaptive buffer starting at two snapshot intervals. Limit extrapolation, then hold stale actors and display connection trouble.

**Edge cases.** Reset history at respawn. Use server-time simulation for grenades. Revalidate current eligibility for hidden objectives before disclosing any hit. Test packet duplication, jitter, reordering, background tabs and Android network handoff. A relay failure must show a recoverable connection error.

## 11   /   Sessions, trust and operations

### Match lifecycle

| Stage | Owner and contract |
|---|---|
| Create | Start with direct private rooms. Later, an account service issues session tokens and a lobby forms parties. Support a local offline profile without a login. |
| Allocate | Select region, game build, content manifest, input policy and team sizes. Reserve a compatible server with capacity before issuing per-seat tickets. |
| Admit | Check ticket expiry, intended seat, protocol version and required gameplay hashes. Wait for all required collision and gameplay assets. Backfill or cancel incomplete ranked starts. |
| Run | Send heartbeats, queue metrics, tick timing and round results. Keep persistence calls out of the fixed tick. During a disconnect, stop movement and leave the avatar vulnerable. |
| Rejoin | Reserve a seat for a configurable interval, initially 30 seconds. Invalidate the old connection and send only the current authorized baseline. Reject stale actions. |
| Finish | Commit an idempotent result under the match ID. Retry delivery from a durable outbox. Drain the server and release resources. Void interrupted ranked rounds without a trustworthy result. |

### Trust boundaries

Validate action rates, durations, costs, movement envelopes and world collisions. Limit incoming message sizes and work per peer. Keep credentials and privileged decisions on services. Use maintained transport libraries, standard authentication and platform key storage. Restrict spectators to teammate views during live play. Keep complete replays private until the match ends.

Use pseudonymous player IDs in diagnostics. Set retention and deletion rules before public testing. Collect crash reports with user consent where required. Defer open voice and text until moderation, muting, reporting, child-safety and privacy requirements are defined. Start with contextual team pings.

### Operate gradually

One host and a local room directory are enough for initial trials. Add managed regional capacity only after measuring CPU, memory, relay traffic and queue times. Alert on missed ticks, failed joins, unexpected disconnects, excess correction distance and result-write failures. Exercise server shutdown, storage outage, build rollback and recovery before ranked play.

## 12   /   Combat as reusable actions

Separate immutable definitions from live state. Each definition declares allowed triggers, action stages, timing, resource costs, targeting method, effect list, cancellation points and presentation references. Each equipped instance owns its remaining charges, magazine, next legal tick, action stage and unique action sequence.

| Capability | Engine behavior | Acceptance example |
|---|---|---|
| Equip and fire | Draw, ready, aim, fire, recover, reload and stow. Use integer timing with fractional cadence carry. | A held automatic trigger yields the same count at 30 and 120 fps. |
| Aim and scopes | Blend field of view, sensitivity and reticle. Support iron sights, fixed optics and stepped magnification. | A target stays centered at 1×, 2×, 4× and 8×. A near obstruction blocks a shot even when the camera sees over it. |
| Hitscan and pellets | Camera chooses the aim point. Trace from the gameplay muzzle to it. Apply bounded spread from an action seed. | A single shot cannot hit through the shooter’s cover. Aggregate pellets per target for feedback. |
| Melee | Sweep a bounded shape during active ticks, with facing, occlusion and a per-swing target set. | Punch and one knife stab have independent timings. A long overlap causes one contact per target. |
| Throwables | Reserve on start, commit on release, sweep flight, bounce by material, trigger by timer or impact. | Canceling before release refunds once. A released grenade survives the thrower’s death. |
| Health | Apply shields, armor and health in order, clamp values and emit damage, elimination and assist events. | Two simultaneous lethal hits produce one death. A health bar corrects to server truth. |

### Timing and fairness

A reload moves ammunition only at a declared commit point. Per-shell reloads use one commit per shell. Interruptions cannot create resources. Resolve status expiry before accepting the next action. Keep view kick separate from authoritative recoil and accessibility shake. For the first release, disable bullet penetration and unrestricted destruction. Both would complicate map validation and hidden-objective fairness.

## 13   /   A 24-firearm coverage matrix

These are test records for the content pipeline. Each row must exercise distinct behavior with the same underlying equipment system. A skin, scope change or paired animation never increases the count.

| Family | Records | Behaviors the records must cover |
|---|---|---|
| Pistols | P1–P4 · 4 | Standard semi-auto, heavy slow recovery, burst sidearm, low-report compact |
| Assault rifles | A1–A5 · 5 | Balanced automatic, controlled burst, slow heavy, fast light, selectable fire |
| Submachine guns | S1–S4 · 4 | Compact quick draw, high cadence, extended magazine, quiet close-range |
| Light machine guns | L1–L3 · 3 | Long belt reload, magazine-fed support, sustained-fire heat limit |
| Precision rifles | R1–R4 · 4 | Manual bolt cycle, semi-auto marksman, fixed high zoom, variable zoom sniper |
| Shotguns | H1–H4 · 4 | Pump cycle, semi-auto, two-shot break action, magazine-fed multi-pellet |

### Authoring contract

A record has a stable ID, family, localization key, allowed slots, inventory cost, compatible attachments, action references, ammo pool, magazine and reserve limits, fire cadence, spread and recoil curves, range response, zoom steps, pose set, model sockets, sound bank and effect references.

Validate nonnegative costs, bounded bursts, possible transitions back to ready state, valid attachment combinations, muzzle alignment and complete first-person assets. Preview recoil, aim transitions and reload synchronization in a room with distance markers. Compare results across devices from a recorded input stream.

### Order of delivery

1. Prove a semi-auto pistol, automatic rifle and bolt-action scoped rifle. Include unarmed punch, one knife and one throwable as separate action tests.
2. Add pellet, charge, heat and per-shell actions only when a record uses them. Support fragmentation, smoke and flash effects through the same throwable lifecycle.
3. Expand to all 24 records and verify a 25th needs no core edit. Load 100 synthetic definitions to find hard-coded limits. A mobile project packages only the definitions it references.

## 14   /   Teams, roles and powers

The sample playlist sets two teams of four, six available role definitions, one selection per player and no duplicate role within a team. This gives **15 possible four-role lineups per side**. Both teams may pick the same lineup. A casual playlist can relax uniqueness.

| Example role | Distinguishing capability | Limit or counterplay |
|---|---|---|
| Guardian · tank | Extra protection and a brief frontal barrier | Reduced sprint, side exposure, no sealing a required passage |
| Carrier · logistics | Extra utility capacity and a limited teammate resupply | Per-item caps, shared cooldown, no infinite grenade exchanges |
| Scout · perception | Briefly marks opponents visible to a directional scan | Line-of-sight check, audible cue, never identifies hidden robots |
| Medic · recovery | Restores a nearby teammate’s health over time | Interrupted by damage or broken range, no revival or objective repair |
| Engineer · control | Places a temporary sensor for enemy crossings | Destructible, limited lifetime, exclusion zones around spawns and sockets |
| Arcanist · mage | Casts a temporary distortion field that obscures a lane | Visible boundary, capped duration, same occlusion across quality tiers |

### Ability model

A passive modifies a named attribute within declared bounds. An active ability follows eligibility, targeting, wind-up, commit, duration, expiry and cooldown. At commit the server checks charges, range, permitted target tags, line of sight and phase again. Refund policy is explicit for each interruption point.

Effects declare stacking policy, maximum stacks, refresh rules, source and cleanup conditions. Resolve replacements by priority and stable ID. Remove temporary modifiers and owned objects at round reset. Bonuses such as extra carrying capacity cannot override an item’s hard limit.

### Selection and fairness checks

Reserve role selections atomically. Resolve competing requests by server order, tell the losing player what remains and auto-fill a legal choice on timeout. Keep choices private until lock. Run all 225 opposing lineup pairs through rule checks. Every legal lineup must be able to locate, approach and damage an objective without a mandatory role. Track win rates and pick rates separately from engine correctness.

## 15   /   Modes as replaceable rules

A mode owns a phase graph, eligible participants, score ledger, spawn policy, victory predicates, tie policy, map requirements and event permissions. It receives confirmed events after a tick commits and can request bounded changes for the next phase. It cannot invoke a renderer, read raw inputs or issue arbitrary network messages.

| Test mode | Rules expressed through the engine | What it proves |
|---|---|---|
| Deathmatch | Two teams, immediate score on eligible eliminations, short respawn and a timer or score cap. Permit free-for-all by changing affiliation policy. | Score attribution, assists, spawn selection, repeated deaths and a tied final tick |
| Relay Rack | Each player advances along an ordered weapon list after an eligible elimination. A final knife elimination completes the sequence. Configure team scoring separately. | Inventory replacement, stage tracking, final-action predicates and a finish unrelated to total kills |
| Watchdog | Both teams secretly place a robotic puppy and defend it while searching for the other. Destroying the opposing robot decides the round. | Private setup, per-team information, simultaneous objectives, timed hints and round reset |

### Policies that matter

**Scoring.** Give each event a stable ID, source, victim, cause and tick. Process once. Exclude self-eliminations, friendly fire and practice targets from progression. On multi-target hits, cap progression to one stage per triggering action. Resolve tied threshold crossings using an explicit draw or sudden-death policy.

**Spawning.** Filter blocked volumes and unsafe sightlines. Rank remaining points by recent deaths, enemy distance and teammate proximity. If all points fail, defer and retry, then use a protected fallback room. Cancel protection on attack or leaving the room.

**Testing tools.** A headless bot submits the same action commands as a human. Give it a navigation mesh, path queries, a limited perception feed, hearing events and simple patrol, search, defend and regroup behaviors. It cannot read private objective placements. Keep omniscient map-validation agents separate from playtest bots.

## 16   /   Watchdog, the hidden-objective test

The engine primitive is a **team-owned, damageable object with restricted disclosure**. A project supplies the puppy mesh, idle animation, sounds and rules. Its physical anchor stays fixed for the round. No navigation AI or escort behavior is needed for this test.

### Proposed round sequence

1. **Select and hide, 25 seconds.** Limit teams to their halves. Each chooses one of six or more validated sockets on its own side. Show a team-only placement preview. A majority locks early. On timeout use the highest vote count, breaking ties privately on the server. With no votes, choose a valid socket at random.
2. **Lock.** Recheck reachability, clearance and occupancy. If invalid, choose another legal socket privately. Abort before play if either side has none. Spawn both robots together, clear preview state, open the map and enable damage.
3. **Search and defend, 150 seconds.** Both sides attack and defend simultaneously. Begin with five-second respawns. Player eliminations never end the round. A player who maintains direct sight within 18 m for 0.5 seconds earns a persistent team marker. A visible target can take damage immediately.
4. **Prevent stalemates.** At 75 seconds, disclose a coarse zone to each attacking team. At 120 seconds, mark both exact positions. Require every early hint zone to contain multiple possible sockets. Reveal sooner if measured search times demand it.
5. **Resolve.** Batch damage before the timer check. One destroyed robot gives the other team the round. Both destroyed on the same tick, or both alive at timeout, means a draw. Reset everything and swap sides. A six-round trial uses total round wins and permits a tied match.

### Information policy

Send an opponent’s robot transform only on authorized visibility or reveal. Before a team marker, only the observing client receives an update. Stop updates when sight breaks. A player may remember a seen location. Hide health, precise sounds, shadows, markers, spectator data and debug state on the same policy. Use a nonblocking hurt volume. Require a clear damage path for splash and suppress hidden hit feedback. Disable friendly damage, relocation, healing and ability-based reveals for this test.

### Example of a private placement

Suppose the defenders choose the workshop’s second socket. Both workshop sockets appear in the public map file. Only the server and defenders know which one is occupied. At 75 seconds the attackers receive “workshop.” A scout who spots the puppy and immediately turns away sees it briefly but earns no team marker. At 120 seconds everyone can locate it. The server records each disclosure separately so a reconnect cannot bypass the search.

## 17   /   How a map earns valid hiding spots

Designers place candidate anchors with a side, zone, position, orientation, footprint, permitted approach directions, reveal region and interaction volume. The editor shows clearance, approach routes, cover, sightlines and predicted travel times. It saves candidates, never a live selection.

### Three layout fixtures for the validator

| Fixture | Six sockets per half | Rejection to demonstrate |
|---|---|---|
| Courtyard | Two each in a workshop, arcade and garden. Paths enter through the center and an outer walk. | The opposing spawn can see a garden socket through a gate when the round opens. |
| Split level | Two each on a lower concourse, mezzanine and rear gallery. Ramps and stairs provide independent approaches. | An upper ledge requires a special jump, or both routes share one lockable door. |
| Loop | Two each in a depot, service court and transit bay. A ring and cross-links allow flanks. | A long curved wall makes one side’s fastest route materially slower than its counterpart. |

### Publish-time checks

1. Bake navigation and visibility with the smallest common movement kit and largest legal capsule. Reject intersecting geometry, out-of-bounds anchors, spawn protection, unreachable heights and placement in moving props.
2. Find two approaches from enemy staging to separate firing positions. Remove the main choke from the route graph and search again. Validate actual capsule travel beyond the graph. Require at least one ordinary weapon to reach the hurt volume from each position.
3. Test every legal door state and allowed deployable combination within the supported limits. When exhaustive checks are too costly, reserve protected approach corridors and reject blockers at runtime.
4. Compare mirrored teams’ quickest arrival times and exposed travel. Flag a difference above 10% for review. Check every pair of candidate placements, all 36 for a six-by-six layout, and the loss of one candidate.
5. Playtest search time, pick distribution, first-contact timing, win rate by side and draw frequency. Geometry checks cannot establish balance. Retire a dominant socket through a versioned rules update.

**Release invariant.** Every authorized role can attack every valid socket. Every zone has at least two candidates. If a change breaks either test, the map cannot enter this playlist.

## 18   /   Build games on a phone

Ship an authoring app with a shared project format, a touch-first workspace and an embedded local preview. Desktop gets the same commands with a larger viewport, keyboard shortcuts and detailed diagnostic panels. Keep the playing client small by packaging authoring separately.

### A complete offline phone workflow

1. Choose an empty project or a small FPS template. Pick portrait-friendly panels or landscape editing. Name the project and select the lowest supported device profile.
2. Drag modular walls, ramps and cover from an installed kit. Snap to a grid, orbit with two fingers, fit selection and adjust precise values in a bottom sheet. Separate navigation and placement gestures.
3. Place spawns, assign materials and add objective sockets. Use color plus labels to show ownership and route errors. Inspect the scene hierarchy and filter by component.
4. Define weapons, roles and phase rules with forms, curves and a bounded event graph. Validate references, missing exits, invalid costs and excessive per-tick work. Offer plain-language fixes linked to the affected object.
5. Tap Play. Snapshot the project into an isolated world with temporary collision and simplified lighting. Stop to return to the original scene. Keep an edit history, autosave journal and explicit recovery after process death.
6. Export a portable, versioned project archive through Android’s document picker. Open it on a desktop, or send it to an authorized build service for final baking and signed packages. Preserve stable IDs and surface conflicts before merging.

### What stays local

Creating, editing, saving and testing projects built from installed modules must work offline. Precompute modular collision and light probes. Rebuild only touched navigation tiles in preview. Large imports, high-quality light baking and release signing can run elsewhere. Mark approximate preview lighting clearly.

**Acceptance test.** A creator using only a phone builds a two-room training challenge, edits a weapon, places a bot, sets a score limit and plays to completion without a network. After restart, export it and launch the same project in a desktop build without hand-editing a file.

## 19   /   Content from source to runtime

Keep editable sources separate from optimized outputs. A project manifest lists the engine compatibility range, optional packages, entry scene, game rules, target profiles, localization tables, content rights and stable asset IDs. A dependency graph determines what each build actually ships.

| Stage | Required work | Reject the build when |
|---|---|---|
| Import | Read glTF 2.0 meshes, rigs, clips and materials, lossless textures and WAV masters. Convert coordinates and tag sound surfaces. | Scale, skeleton, texture channels, source rights or required sockets are missing or invalid. |
| Prepare | Generate mesh detail levels, tangents, collision proxies, navigation tiles, probes, lightmaps and acoustic zones. | Simplification changes gameplay cover or a required route fails validation. |
| Compress | Produce KTX2 textures. Choose BC on capable desktops, ASTC or ETC2 on phones and supported transcode targets on the web. Stream long sound banks. | A target lacks a usable format or exceeds memory limits after decoding. |
| Partition | Separate shared gameplay, map chunks, language, audio and quality variants. Deduplicate by hash. | A gameplay dependency is missing or a small project pulls in an unrelated library. |
| Publish | Emit immutable packs, schema versions, content hashes, provenance, notices and a signed manifest. | Platform simulation data differs or required acceptance checks failed. |

### Runtime loading

Load the manifest, verify compatibility, fetch essential collision and low-detail visuals, then higher mips and optional audio. A match starts only when gameplay data and all competitive visual minimums are resident. Allow placeholder art in editor previews. Fail safely on missing collision or invalid rules.

Use storage quotas and least-recently-used eviction for unpinned content. Keep the active manifest and previous known-good release until the replacement is verified. In browsers, cache versioned resources and recover from eviction. On Android, tolerate process death while unpacking. Bound decoded sizes, paths and reference depth for imported projects.

**Repeatability.** Record source hashes, tool versions, target and bake settings. Reimporting an unchanged project should produce identical gameplay hashes. Explain any nondeterministic visual output before allowing a cache miss to invalidate every package.

## 20   /   Upgrades without breaking old games

Track four independent versions. Engine releases describe runtime capabilities. Project schemas describe editable data. Network versions describe messages and simulation compatibility. Content manifests identify the exact rules, map and art packs used in a session.

| Change | Delivery path | Required evidence |
|---|---|---|
| New map | Cook map chunks and publish a new playlist manifest | Route, spawn, memory and disclosure tests pass on every target |
| New weapon or role using known actions | Publish typed definitions, art and sound dependencies | Existing runtime can validate, predict, display and replay it |
| New ability primitive | Ship a new runtime and editor capability, then enable the content | Older clients cannot join an incompatible match. Old projects still open. |
| Graphics upgrade | Publish optional quality packs, or ship a runtime for new passes | Same collision, minimum visibility and gameplay hashes |
| Schema change | Migrate a copy, validate it and keep the original recoverable | Open a previous release’s project, save, reopen and compare behavior |

### Safe release sequence

1. Build once from pinned sources. Assign immutable IDs to binaries and assets. Verify signatures and compatibility in staging. Package Windows and Linux clients, browser files, Android app bundles and the headless server separately.
2. Publish new packs before directing traffic to them. Preload in the background, pin each active match to one version and activate only between sessions. A web service worker must not replace files during a match.
3. Admit a small cohort. Compare crashes, match completions, frame time and failed joins with the previous release. Stop expansion on regressions. Drain sessions before retiring old hosts.
4. Restore the last compatible manifest and server pool if a release fails. Keep platform binaries compatible with the previous content where possible. Store rollbacks can take time, so keep a supported fallback playlist.

**Guardrails.** Keep remote content declarative. New executable behavior goes through normal client distribution and platform review. Use a bounded graph with typed nodes, execution limits and no arbitrary file or network access. Save local preferences separately from authoritative results. Version replay headers and retain periodic checkpoints for diagnosis across releases.

## 21   /   Tests that decide readiness

A green build only establishes that compilation succeeded. Each capability needs a failing case and a measurable outcome. Keep a small set of reference projects and recorded inputs in continuous testing.

| Suite | Required proof |
|---|---|
| World and movement | Replay input at 30, 60 and 120 render fps. Compare action ticks and same-build state digests. Exercise slopes, ceilings, moving doors, interrupted input and respawn. |
| Combat | Verify all 24 definitions, concurrent reload and swap, zoom alignment, effect cleanup, grenade ownership, no negative inventory and one damage event per valid contact. |
| Multiplayer | Run eight scripted clients at 20, 80 and 150 ms round trips, then inject 2% loss, 20 ms jitter, reordering and a disconnect. Require one final score, no duplicate actions and bounded recovery. |
| Secrecy | Compare opponent packets, sounds, UI, reconnect state and spectator views for two hidden placements before discovery. Reject exact-location leaks, including state sent but visually hidden. |
| Maps and roles | Check 36 placement pairs per six-by-six layout and 225 opposing role lineups. Cross them for 8,100 rule cases per layout. Sample high-cost live matches separately. |
| Graphics and audio | Compare reference captures at each quality level with tolerance. Inspect cover boundaries, reticles, smoke, repeated audio, subtitles and interruptions. Run the thermal test. |
| Phone editor | Kill during autosave, reopen, undo, export and round-trip to desktop. Verify stable IDs, rule values and an offline playable build. |
| Delivery | Simulate disk exhaustion, cache eviction, corrupt packs, interrupted upgrades and mixed versions. Recover the last good project or present a specific error. |

### Execution schedule

**Every change** runs schema, movement, combat, deterministic replay and headless rules tests plus affected target builds. **Nightly** adds browser sessions, packet impairment and bot matches. **Release candidates** require physical Android devices across at least two GPU families, Windows and Linux hardware, target browsers, a rollback drill and human playtests.

Keep a report with build ID, device, driver, settings, scenario hash, percentiles and failures. All checks on this page are planned. None has been run against an engine implementation.

## 22   /   Delivery gates and dependencies

These estimates assume a small experienced team. Tasks can overlap after their dependencies pass review.

| Gate | Indicative effort | Evidence needed to proceed |
|---|---|---|
| A · Platform feasibility | 3–5 weeks | One room on phone, web and PC. Real input, sound and a dedicated connection. A phone edit persists offline. See section 24. |
| B · Shared foundation | 6–10 weeks | Fixed world, asset IDs, importer, movement, two-client prediction and a headless replay. No renderer dependency in the host. |
| C · First complete loop | 8–12 weeks | Eight players in one untextured map, three gun behaviors, melee, a grenade, health, respawn and a complete deathmatch with reconnect. |
| D · Tools and rules | 10–16 weeks | Offline phone authoring, map checks, roles, all modes, hidden state and a desktop round trip. A second small game strips online dependencies. |
| E · Visual and audio quality | 12–20 weeks | One production-quality room, authored lighting, first-person animation, positional mix, quality tiers and sustained frame budgets. |
| F · Breadth and resilience | 10–16 weeks | All 24 weapon records, three map fixtures, ability matrix, impaired networking, package upgrades and compatibility tests. |
| G · External pilot | 6–10 weeks | Signed candidate packages, limited real-player sessions, monitored hosting, incident recovery, updated documentation and a reproducible SDK release. |

### What can run in parallel

Begin a material and animation study at Gate A. Start editor interaction research alongside Gate B using real phone screens. Test the hidden-objective disclosure policy in Gate C before building detailed maps. Wait for Gate E before commissioning a large asset library.

**Exit from version one.** A creator outside the engine team must be able to follow the documentation, make a small game, export it to three platforms and publish a content update without changing the engine. Separately, the online sample must complete an eight-player match after a compatible content upgrade.

## 23   /   People, cost and risk

### Staffing assumption

Plan for **six to eight core contributors** covering simulation and physics, graphics, network and services, Android and browser integration, tools and pipeline, technical art and animation, and testing and release engineering. Some responsibilities can be combined. Budget separately for sound design, original art, gameplay evaluation and platform review.

The seven gate ranges total **55–89 weeks** if done sequentially. With six people allocated full time, that is 330–534 person-weeks before contingency. This rough sizing covers a reusable engine and a representative pilot. A full commercial shooter, a large map catalog and ongoing live content require another production plan.

For a solo start, keep Gate A, one offline training room, the phone editor and a two-client networking proof. Preserve the architecture for eight players. Defer the full matrix of production assets until the basic loop works. Re-estimate after two measured milestones.

### Risk register

| Early evidence | Owner | Decision |
|---|---|---|
| Phone frame rate drops during sustained play | Graphics lead | Reduce light and texture cost, retest heat and only then revise the device floor. |
| Browser package or GPU features exceed limits | Web lead | Split optional packs, reduce shader variants and test a minimal fallback before promising wider support. |
| Mobile editing needs desktop intervention | Tools lead | Simplify touch commands and ship a better offline kit before adding graph nodes. |
| Aim corrections or hidden location leaks are visible | Simulation lead | Freeze competitive expansion. Fix identity, timing and disclosure tests first. |
| A material looks good only on PC | Technical artist | Rebuild the shared lighting reference and minimum character contrast before scaling content. |
| Relay share or server CPU makes play expensive | Online lead | Measure regional connection success and match density. Set a pilot concurrency cap. |

### Cost model

Estimate monthly compute from concurrent matches divided by measured matches per host, with spare capacity. Add relay traffic, content egress, storage, monitoring and support. At the proposed 25 KiB/s average downlink, eight clients consume about 703 MiB of server payload per match-hour before overhead. Measure the real mix before buying capacity.

## 24   /   The first experiment after approval

**Question.** Can a creator change a room on Android and have a browser player and PC player interact with that change under the same authoritative rules?

### A deliberately small room

Use a floor, one movable wall, a short ramp, a door, a target and two differently tagged walking surfaces. Include one simple lit material, one footstep pair, an aiming reticle and one single-shot action. The phone editor only needs to select, move, undo, save and reopen the wall. Use original placeholder assets.

### Run the experiment

1. Choose two physical Android devices, one Windows PC and two browser families. Record OS, driver, GPU capabilities and exact library versions. Prove an empty client and a GPU-free Linux host can be built reproducibly.
2. Render the room, walk and aim on each client, test foreground and background transitions, unlock browser sound, and check whether the chosen native transport can be packaged on Android.
3. Move the wall on the phone while offline. Restart, reopen and play locally. Export the saved project, cook it once and verify identical collision hashes on the server and all clients.
4. Join from the phone, browser and PC. Run once directly and once through a relay. Walk behind the edited wall, fire from either side and verify the same obstruction and one authoritative damage result when exposed.
5. Repeat with delay and packet loss. Record frame percentiles, cold download size, audio timing, prediction errors, memory, server deadlines and the 20-minute thermal result.

### What earns approval for Gate B

Keep the stack if the room round-trips without manual repair, all supported clients reconnect, no hit crosses the new cover, the host agrees on events and the lowest tier meets its frame budget. If one library fails, isolate it behind its adapter and rerun the same experiment with a substitute. If a whole platform fails, revise the support contract before scaling up.

**Deliverables for that future phase.** A reproducible build, project archive, three client captures, server trace, compatibility matrix, unresolved risks and a revised estimate. No engine implementation is part of this proposal.

## 25   /   Research notes and sources

The design uses public engineering references. Links point to the files inspected. Development branches and community-maintained data can change. Pin revisions, check licenses and validate versions before adopting dependencies.

### Engine architecture and FPS behavior

- [Godot 4.5 · main loop](https://github.com/godotengine/godot/blob/4.5-stable/main/main.cpp#L4688-L4808) covers fixed steps, interpolation and frame scheduling.
- [Bevy · render application](https://github.com/bevyengine/bevy/blob/main/crates/bevy_render/src/lib.rs) illustrates extraction and separate render state.
- [Quake III · prediction](https://github.com/id-Software/Quake-III-Arena/blob/master/code/cgame/cg_predict.c#L390) and [client snapshots](https://github.com/id-Software/Quake-III-Arena/blob/master/code/client/cl_cgame.c#L115) illustrate input replay and interpolation.
- [Valve Source SDK 2013 · lag compensation](https://github.com/ValveSoftware/source-sdk-2013/blob/master/src/game/server/player_lagcompensation.cpp#L382-L502) shows time limits, history and discontinuities.
- [Google Filament · renderer](https://github.com/google/filament) documents its material and platform goals.
- [SteamDatabase · CS2 item data](https://github.com/SteamDatabase/GameTracking-CS2/blob/master/game/csgo/pak01_dir/scripts/items/items_game.txt) is the community-tracked file used for the firearm count. [AssaultCube · equipment registration](https://github.com/assaultcube/AC/blob/master/source/src/weapon.cpp#L1082-L1095) is the smaller comparison.

### Technology feasibility

- [wgpu · backends and web features](https://github.com/gfx-rs/wgpu#supported-platforms) and [winit · platform features](https://github.com/rust-windowing/winit/blob/v0.30.12/FEATURES.md) describe backend coverage and important differences.
- [Android Activity · packaging](https://github.com/rust-mobile/android-activity) and [egui · integrations](https://github.com/emilk/egui) support the proposed native shell and editor study.
- [Parry](https://github.com/dimforge/parry) and [Rapier](https://github.com/dimforge/rapier) are candidates for geometry queries and optional rigid-body simulation.
- [CPAL · audio platforms](https://github.com/RustAudio/cpal) and [libdatachannel · WebRTC](https://github.com/paullouisageneau/libdatachannel) describe the native interfaces. [str0m · transport responsibilities](https://github.com/algesten/str0m#nic-enumeration-and-turn-and-stun) explains the extra networking work in a Rust alternative.
- [Khronos glTF 2.0](https://github.com/KhronosGroup/glTF/blob/main/specification/2.0/Specification.adoc) defines asset conventions. [KTX-Software](https://github.com/KhronosGroup/KTX-Software) describes texture storage and transcoding.

### Limits

This is a source review and design exercise. No proprietary game was reverse-engineered, no source or game assets were incorporated into RG, and no platform performance claim was tested. The library choices are candidates pending Gate A. The reference projects demonstrate techniques. Their licenses do not automatically permit copying code or shipping assets.
