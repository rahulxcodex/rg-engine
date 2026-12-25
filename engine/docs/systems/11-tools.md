# 11 · Creator tools and build workflow

[Systems index](README.md) · [Asset pipeline](10-assets.md) · [Platform services](12-infrastructure.md) · [Algorithms and checks](../logic/11-tools.md)

Use one versioned project model for the phone editor, desktop editor, automated validation and final builds. A selection refers to a stable project ID. An edit records the before and after values, affected objects and derived assets that must be refreshed. Group a continuous drag into one undo operation.

## Editors and their outputs

| Tool | Creator workflow | Saved result and immediate checks |
|---|---|---|
| Level editor | Block out rooms, snap modular kits, place spawns, lights, checkpoints and objective sockets. Overlay sightlines and travel times. | Map cells, volumes and gameplay anchors. Flag unreachable goals, overlap and unsafe spawns. |
| Scene editor and inspector | Organize the hierarchy, set transforms, add components, compare prefab overrides and bind references. | Scene and prefab records. Reject cycles, duplicate ownership and broken required links. |
| Material editor | Assign surface maps, adjust roughness and preview across indoor and outdoor lighting. | Parameters and texture dependencies. Show missing maps and platform cost. |
| Shader editor | Connect supported effect nodes, select blend and depth behavior and preview target variants. | Shader graph and feature requirements. Validate compatible types, resource limits and fallback paths. |
| Animation editor | Inspect bones, align grips, trim clips, blend states, edit morph curves and scrub action markers. | Rig bindings and animation graphs. Compare first-person and observer timing against simulation. |
| Terrain editor | Sculpt tiled heights, paint layers, smooth seams and mark nonwalkable areas. | Height, material and collision tiles. Invalidate affected navigation, bounds and lighting. |
| Particle editor | Tune emission, lifetime, motion, color, collision approximation and bounds for smoke, fire or impact effects. | A bounded effect with quality variants. Report overdraw and preserve gameplay visibility. |
| UI editor | Anchor menus, HUDs, subtitles and dialogue options. Preview touch targets, focus order and localization. | Responsive layouts and bindings. Check safe areas, text overflow and controller access. |
| Gameplay and story editor | Link events and conditions, inspect branch consequences, set quest stages, choices and checkpoints. | Typed rule graphs. Trace unreachable scenes, dead ends, duplicate rewards and missing migrations. |
| AI and navigation editor | Bake paths for each agent size, mark traversal links and test senses and behavior branches. | Navigation data and behavior definitions. Display the agent's actual knowledge beside its chosen route. |

## A complete level edit

A creator moves a doorway. The editor shows the new geometry immediately, marks collision and adjacent navigation tiles dirty, and recalculates affected acoustic portals, light probes and line-of-sight tests. It warns that an existing checkpoint now overlaps the wall. Selecting the warning focuses the checkpoint. Moving the checkpoint clears the error after validation.

Play creates an isolated copy of the edited world. Pause and inspect either the agent that cannot pass or the collider blocking it. Stop restores authored state. Explicitly applying a preview change opens a comparison and records an undoable edit. Simulated deaths, inventory and story decisions never silently enter the source project.

## Debugger, profiler and tests

- **Debugger.** Pause a local preview at a node, step one tick, inspect variables and component history, trace a command to the world event and compare expected and actual results. Use a recorded replay for live sessions. Never pause a public match or expose other players' private data.
- **Profiler.** Correlate simulation ticks, frame IDs, CPU jobs, GPU passes, drawn instances, particle overdraw, asset residency, audio underruns and network correction. Compare a baseline run with the edited level on the same device.
- **Scenario runner.** Launch a saved starting state with scripted actions in a display-free host. Check final facts, navigation and state transitions. Add real device runs for input, graphics, audio and thermal performance.

## Build and export

1. Freeze a project revision and select platforms, quality levels, languages, module set and entry scene. Show affected packages and estimated sizes.
2. Import through the shared asset pipeline. Rebuild changed dependencies with pinned tools. Run scene, shader, graph, navigation and save-compatibility checks. Link errors to the source editor.
3. Prepare a native Android bundle, browser package, desktop build and optional Linux server as selected. Include only referenced content and capabilities. The server can omit presentation assets.
4. Verify matching simulation hashes, start the project, exercise the chosen mode and produce a build report with versions and diagnostics. Keep signing credentials outside project files. Publish only through an authorized release process.

**Phone-first scope.** An installed kit must allow offline level creation, graph editing, preview, autosave and project export. Use touch handles, bottom-sheet inspectors and a local journal. Offer expensive bakes, full shader compilation and release signing on desktop or a build service. Clearly label approximate previews. The first milestone needs only a movable wall, undo and local play. The full editor suite is a staged target.
