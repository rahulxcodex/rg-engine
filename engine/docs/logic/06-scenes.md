# 06 · Scenes, entities and prefabs

[Logic index](README.md) · [System brief](../systems/06-scenes.md) · [Resources](10-assets.md) · [Restore](13-story.md)

**Owner** — a world registry controls entity lifetime and structural changes. Each component declares its data owner, requirements, conflicts, persistence and replication fields. An authoring object can yield multiple live instances. Resolve each by the identities in [00](00-world.md).

## 06.1 Expand templates before activation

1. Walk nested prefab dependencies with a recursion stack. Reject a repeated active template and bound depth and expanded object count. For each instance build a map from template child ID to instance-qualified ID. Allocate all child identities before remapping internal links. Preserve explicit external links.
2. Apply defaults, base template, nested overrides and outer instance overrides in order. Key overrides by instance path, child, component and field. A revert removes that entry. On upgrade compare old base, new base and local override. Unchanged inherited fields adopt the new value. Preserve explicit values when the field remains compatible. Flag removed, retyped or conflicting edits for migration or explicit discard.
3. Validate component requirements and uniqueness of writers. A rigid body and a scripted controller cannot both write one world pose. Build a parent graph and an independent reference graph. Reject parent cycles. Ordinary mutual switch references are legal.
4. Stage required assets, rule entries, spawn volumes and area links in a new scene generation. A failed preflight leaves the current world active and releases staging claims.

## 06.2 Allocate and activate

Use a generational slot registry and dense component pools with sparse lookup by slot. For a query iterate the smallest required pool, test the other memberships and effective enabled state, then sort order-sensitive work by stable simulation ID. Moving the last dense entry into a removed slot must repair its index. Never expose dense offsets as identities.

| Transition | Actions | Guard |
|---|---|---|
| Staged → bound | Allocate all handles, fill components, resolve links, layer saved state and tombstones over authored defaults | Required unresolved link aborts staging. Optional references become unavailable. |
| Bound → active | Build transforms, bodies, indices and navigation. Initialize once, register eligible subscriptions and issue enable plus first-entry or restore at the barrier. | Restored instances cannot run first-time grants. |
| Active ↔ disabled | Recompute effective enablement from parent and local flags. Suspend participation and scoped listeners, preserve local child flags. | Enable parents before children, disable children before parents. Declare whether timers pause or cancel. |
| Live → retiring | Queue teardown, reject new references after the barrier, cancel jobs and waits, remove queries and subscriptions, detach weak links. | Finish current snapshot iteration. Destroy owned children first. |
| Retiring → free | Release resources after readers finish, increment generation before reuse | A stale callback fails even if its slot exists again. Retire a slot before generation wrap. |

A structural request carries its expected generation. Group requests by entity at the barrier. Destruction wins over a simultaneous component edit. Validate a group of additions and removals as one final component set. Reject an invalid group without partial membership changes. Rebuild indices before exposing the new snapshot.

## 06.3 Propagate transforms

Use column vectors in meters, right-handed axes, Y up and local forward along negative Z. Scale then rotate by normalized quaternion then translate. Multiply the parent's world matrix by the child's local matrix. Mark edited roots dirty, collapse nested dirty roots and traverse parent first. Recompute only when local or parent revision changed. Transform normals by inverse transpose. Reject non-finite inputs and singular inverses.

For keep-local reparenting change the parent and retain the local values. For keep-world, first reject a self or descendant parent. Multiply the inverse new parent world matrix by the old child world matrix. Decompose into translation, orthogonal rotation and supported scale. Recompose and reject excessive residual or unsupported shear before editing either hierarchy. Dynamic bodies remain uniformly and positively scaled world roots.

**Check** — a parent at X = 10 with scale 2 and a local X offset of 2 puts the child at 14. Moving it under an unrotated unit-scale parent at X = 5 with keep-world makes the new local offset 9. Keep-local would put it at 7. A failed inverse changes neither child list.

## 06.4 Stream and transfer

Keep the party, campaign and transferable inventory in persistent scope. Stage the destination with its own identities. Validate the arrival capsule and required navigation. At the agreed barrier move each party member exactly once under one transition ID, invalidate scene-local paths, bind the new room, then release the old scope. A duplicate transition acknowledges the current destination. If memory forbids overlap, use a durable checkpoint and guarded loading screen with a route back.

**Check** — duplicate a two-part switch and door. Each switch must open its own leaf. Change the base opening speed and retain one instance's key override. Unload during a path request, reuse the slot and confirm that no event reaches the replacement. Fail a destination load and verify that the party still exists once.
