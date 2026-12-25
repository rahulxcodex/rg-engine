# 11 · Creator tools, recovery and export

[Logic index](README.md) · [System brief](../systems/11-tools.md) · [Asset conversion](10-assets.md) · [Map checks](17-watchdog.md)

**Owner** — one versioned project document feeds phone and desktop workspaces, preview, validation and export. Selection stores stable IDs. The preview has its own world generation. An edit affects authored state only through an accepted transaction.

## 11.1 Turn a gesture into an edit

1. Choose project template, minimum profile, entry scene and installed modules. Offline operation includes the installed kit, local graph validation, preview and recovery. Surface unavailable imports before starting an edit.
2. Convert screen coordinates through density, orientation, safe area and viewport. Capture navigation and manipulation separately. Give handles and panels priority over scene picking. Two-finger orbit cannot also place an object. Raycast the scene BVH and choose the nearest selectable surface with stable ties.
3. Snapshot the original selection, revision and values. Intersect the pointer ray with the constrained plane or closest point on the gizmo axis. Reject nearly parallel solutions and retain the last valid value. Transform to the chosen local or world grid. Round offsets to the nearest step with a fixed tie rule. Always recompute from the original pose to avoid drift.
4. Show a temporary preview during the drag. On release validate all affected objects against the base revision and record one transaction containing before and after values, IDs and dependency changes. Cancellation restores the original. Numeric bottom-sheet and desktop inspector edits use the same checks.
5. Apply the inverse transaction for Undo. Redo verifies its expected base. A divergent edit clears the redo branch. For an imported archive compare common base, local and incoming values by stable field. Merge independent changes and flag edit-versus-delete or differing edits to one field for review.

## 11.2 Dispatch to the right editor

| Editor | What to calculate on edit | What blocks export |
|---|---|---|
| Level | Union old and new bounds, expand by agent radius and bake margin. Rebuild intersecting collision and navigation tiles, adjoining seams, portal reachability, affected probes, sightlines, spawns and sockets. | Overlap, unsafe spawn, unreachable mandatory goal or invalid [approach](17-watchdog.md) |
| Scene and inspector | Apply the [hierarchy and override rules](06-scenes.md). Show inherited and overridden values separately. | Cycle, conflicting owner or unresolved required reference |
| Material | Preview typed channels under fixed indoor and outdoor light. Show texture memory by target. | Unsupported binding or unapproved fallback |
| Shader | Topologically evaluate the typed node graph, derive blend and depth state and compile reachable variants per profile. | Immediate cycle, type conflict or target limit violation |
| Animation | Trim and resample curves, map sockets, scrub body and arms at the same action fraction with cues suppressed. | Missing grip, clipped required marker or incompatible skeleton |
| Terrain | Apply radial brush falloff to height samples. Smooth from an unchanged neighborhood, normalize painted layers and share border samples. Rebuild normals, bounds, collision, lighting and paths. | Cracked edges, missing collision or impassable required route |
| Particles | Accumulate fractional emission over time, cap live particles from rate, lifetime and bursts, integrate motion and estimate swept bounds and screen coverage. | Unbounded emission or quality variant changing authoritative smoke coverage |
| UI | Resolve anchors and constraints from parent to child. Measure shaped text and traverse the focus graph from the default control. | Unreachable Cancel, clipped mandatory text, unsafe touch target or ambiguous modal focus |
| Gameplay and story | Edit definitions, curves, phase and quest graphs. Run [graph validation](07-scripting.md) and [branch checks](13-story.md) from each entry. | Impossible transition, duplicate grant, dead end, excessive work or missing migration |
| AI and navigation | Rebuild by agent profile, visualize walkable cells, portals, actual observations, utility terms and failed traversal. | Required unbaked ability, incompatible clearance or broken mandatory route |

Invalidate downstream artifacts through the reverse dependency graph. Tag jobs with project revision and tile input hash. Reject late results after Undo. Show each error with object, rule, measured value, expected bound and a focus action. Superseded diagnostics must clear on the next successful validation.

## 11.3 Autosave and preview

Append a length-checked journal entry with revision, transaction identity, inverse and integrity check. Acknowledge durable edits only after storage confirms them. Periodically compact into a verified snapshot before retiring earlier entries. After process death open the last valid snapshot, replay complete contiguous entries once and stop at the first torn or incompatible entry. Preserve the original for recovery. On quota errors keep edits in memory, mark unsaved state and offer export.

Play freezes the selected revision and launches an isolated copy. Reuse installed collision and probes and rebuild touched navigation tiles. Mark approximate lighting. Stop discards preview changes. Applying a deliberate change requires a field comparison against the original revision, validation and a normal undoable transaction. Exclude runtime IDs, transient deaths and story progress.

Pause and step only a local preview. Link a command to its tick, graph branch, contact and committed result. For live diagnosis use an authorized recording. Correlate CPU jobs, GPU passes, instance count, overdraw, memory, audio misses and network corrections by tick and frame ID. Replay recorded actions headlessly and compare first divergence with [00](00-world.md).

## 11.4 Package and check

Export a portable project with sources, manifest, versions, IDs, permitted kit references and rights through the Android document picker or desktop storage. Keep credentials outside the archive. An authorized build freezes the revision, resolves dependencies, cooks variants, compares gameplay hashes, runs profile checks, packages the selected Android bundle, web files, desktop clients and Linux host and records a build report. Signing occurs in the release environment.

**Phone exercise** — in airplane mode build two rooms, drag a wall, undo, adjust a weapon, add a bot and score limit, play to completion and stop. Kill during the next autosave, reopen, recover and export. Open on desktop and compare the wall, IDs, bot, score limit and gameplay hash. Moving the wall over a checkpoint must produce a selectable error that clears when corrected.
