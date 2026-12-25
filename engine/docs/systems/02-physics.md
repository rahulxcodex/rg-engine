# 02 · Physics and collision

[Systems index](README.md) · [Scenes](06-scenes.md) · [AI](08-ai.md) · [Algorithms and checks](../logic/02-physics.md)

Physics decides where an object can go and what it touches. Gameplay decides whether that contact should open a door, damage a target or advance a quest. Both an offline world and an online server use the same fixed step.

## Choose a body and a shape

| Kind | Who moves it | Example |
|---|---|---|
| Static | Scene loader, rebuilt when edited | Floor, terrain and walls with simplified collision meshes |
| Kinematic | A controller supplies intended motion, checked against the world | Swept player capsule, moving door or lift |
| Dynamic | A rigid-body solver integrates mass, inertia, forces and contacts | A rolling barrel or movable puzzle crate |
| Sensor | Follows its owner and reports overlap without pushing | Checkpoint, interaction region or objective zone |

Give each collider a layer, collision mask, surface material and owner. Define separate masks for movement, sight, hearing, interactions and weapon queries. A glass panel can block travel and allow sight. A checkpoint sensor should never stop a bullet. Use simplified primitives or convex shapes for moving bodies.

Use Parry for geometry queries. The proposed Rapier adapter handles optional dynamic bodies. A gameplay-critical crate must be simulated on the authority and included in saves and updates. Purely decorative debris may vary per client and cannot obstruct a route.

## One fixed step

1. Apply due impulses once. A given impulse changes a lighter body's velocity more than a heavy body's. Accumulate continuous forces over the tick, add gravity, update linear and angular velocity and predict motion. Clear transient accumulators after use.
2. Use a spatial index to find potentially intersecting bounds. Check layers before detailed shape tests. For a fast projectile, sweep to its earliest impact so it cannot jump over a thin surface.
3. Compute contact points, separation, normals and relative velocities. Solve normal impulses to prevent inward motion. Limit tangential impulses by friction and use restitution for bounce. Apply bounded penetration correction to avoid adding artificial energy.
4. Restrict solve iterations and substeps per tick. Flag unresolved contacts. Put settled bodies to sleep and wake them on force, support removal or contact with moving objects.
5. Publish corrected transforms, support surfaces and ordered enter, stay and exit events. Deduplicate shape pairs into one owner-level event where the rule expects one. Defer creation or deletion requested by callbacks until the world commits.

## Character motion and moving platforms

Convert intent to desired ground velocity. Apply acceleration and ground friction, then gravity when unsupported. Sweep the capsule and move to the safe distance before contact. Remove the inward part of remaining motion and slide along the face. At a corner, constrain movement along the common edge or stop. Bound repeated sweeps.

For a short obstacle, try up, forward and down in order. Reject a blocked head space, excessive height or steep landing. Check full standing clearance before leaving crouch. A lift contributes support displacement before voluntary movement. Walking distance excludes passive lift travel. A closing door that would trap a character stops or reopens according to its declared policy.

## Which query answers which question?

- **Raycast** for a narrow line of sight or aim probe. Use the nearest eligible hit with stable ordering for ties.
- **Shape cast** for clearance, moving capsules, melee and thick projectiles.
- **Overlap** for spawn occupancy and nearby interactables. Check facing and occlusion before accepting an interaction.
- **Historical query** for a time-bounded online hit. Read a stored pose and cover set without changing the current world.

Optional cloth and soft-body effects can follow rig anchors with distance constraints, damping and coarse body collision. Keep them cosmetic, cap solver work and fall back to a skinned mesh on low-power devices. Defer deformable gameplay geometry until navigation, saves and replication can represent it.

## Acceptance checks

Drop a crate onto a slope, change friction, remove its support and verify sleep and wake behavior. Hold forward against a closed door, ride a lift and walk down stairs. Only real strides emit steps. Cross a checkpoint with two colliders and receive one activation. Fire a fast test projectile at a thin wall at different display rates and compare the impact tick.
