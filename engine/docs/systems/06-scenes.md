# 06 · Game objects, scenes and prefabs

[Systems index](README.md) · [Resources](10-assets.md) · [Story saves](13-story.md) · [Algorithms and checks](../logic/06-scenes.md)

A **game object** is what a creator selects in the editor. An **entity** is its live identity in a world. Components hold individual kinds of data. Systems find the entities with the components they need. A single authored prefab can create many entities, each with independent state.

## What a scene contains

| Concept | Example in a workshop | Rule |
|---|---|---|
| Scene | Workshop room, spawn points, references to lighting and rules | Holds authored data and links to neighboring areas. Each loaded instance has a distinct identity. |
| Object | East door | Stable authored ID survives rename or movement in the hierarchy. |
| Components | Transform, hinge, collider, lock state, interaction, sound emitter | Validate required companions and reject incompatible writers of a transform. |
| Parent and child | Door frame, hinged leaf, handle | Child motion follows its parent. A reference to an external switch does not make it a child. |
| Prefab | Reusable security door | Base template plus explicit per-instance overrides and a template version |
| Runtime identity | This particular open door | World, slot and generation protect against reusing a deleted object's handle. A network ID has its own session scope. |

### Transform rules

Local position is measured in meters, rotation is stored as a normalized quaternion and scale is relative to the parent. The editor can display degrees. Build a local transform by scaling, rotating and translating, then compose it with the parent's world transform. A root's local and world transforms coincide. Recalculate dirty branches parent first before collision and presentation queries.

For example, a door frame at 10 m along X with a child 2 m along local X places the child at 12 m when unrotated and unscaled. Rotating the frame rotates that offset around the frame origin. Opening the leaf moves its handle without editing the handle's saved coordinates.

Reparenting offers **keep local** and **keep world**. For keep world, transform the old world pose into the new parent's space. Reject cycles, singular transforms and results requiring unsupported shear. Keep dynamic rigid bodies at world roots with uniform positive scale. Change their dimensions by rebuilding shapes at a safe boundary.

## Create, activate and retire

1. **Stage.** Read a versioned scene, resolve prefab versions, expand required dependencies and validate references, hierarchy, spawn points and rule entry conditions. Keep the current scene active on failure.
2. **Instantiate.** Allocate all entity identities first, populate components, then resolve cross-links. Load saved overrides before any start event. A missing required link blocks activation. An optional one reports unavailable.
3. **Activate.** Establish world transforms, spatial indices, physics bodies and navigation. Register subscriptions. Run initialization once, then enable and enter the scene at a commit boundary. A restored scene receives a restore event distinct from first entry.
4. **Run.** Only active objects receive ordinary updates. A disabled parent suppresses its subtree while preserving individual enable choices. Queue component and hierarchy changes until current iteration finishes.
5. **Retire.** Mark pending destruction, block new work, cancel timers, detach listeners and remove physics and navigation participation. Destroy owned children before their parent. Release resources after consumers finish. Increase the slot generation before reuse.

For additive loading, keep party and campaign state in a persistent world scope. Preload the next room's essential assets, transfer the player once at the agreed transition point, then release the old room. External handles become unresolved when their scene exits. Cross-area quests use stable IDs and saved facts.

## Prefab editing and persistence

A base door includes a frame, leaf, lock, interaction and sound. Two instances inherit the same opening speed. Only the east door overrides its key requirement. Editing the base speed updates both. Reverting the key override restores the base value. Editing an instance's live lock during play changes only that world's state.

Store overrides by instance ID, template child ID, component and field. Remap internal references on duplication. Prevent recursive prefab nesting. When a template removes a customized field, display a conflict and require migration or explicit discard. Save campaign changes by stable scene and instance identities, never by a transient entity slot.

## Acceptance checks

Duplicate a door and verify that its switch controls its own leaf. Reparent it while keeping world position, reject a cycle, and test a failed room load without losing the player. Unload a room with pending sounds and path requests, reuse its slots and confirm stale callbacks cannot reach the new occupants.
