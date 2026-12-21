# 02 · Collision, movement and dynamics

[Logic index](README.md) · [System brief](../systems/02-physics.md) · [World order](00-world.md) · [Aim and traces](14-equipment.md)

**Owner** — physics resolves bodies, supports, travel segments and contacts. Gameplay supplies allowed speed, stance, jump and scripted displacement. Physics reports actual motion. Use Parry for shape queries and the optional Rapier adapter for rigid bodies.

## 02.1 Prepare the query scene

Bake static collision into per-cell triangle BVHs. Maintain a refittable dynamic AABB tree for moving shapes. Expand candidate bounds over the whole proposed displacement, including rotation where relevant. Filter layer, query mask, self and dead generations before narrow phase. Use ray–triangle or primitive tests for rays, convex distance and conservative advancement for swept shapes, and overlap tests for occupancy. Choose the earliest valid time of impact, group contacts within a pinned tolerance and break ties by collider and feature IDs. At coincident cover and hurt surfaces resolve solid cover first.

| Query | Include | Example exception |
|---|---|---|
| Movement and spawn | World, legal bodies, closed parts of moving doors, other blocking actors | Checkpoint and objective sensors exert no force. |
| Sight and perception | Visual blockers and gameplay obscurants | Transparent solid glass may pass sight. |
| Weapon and melee | Current or historical solid cover plus eligible hurt proxies | Glass can stop a shot. Ignore cosmetic debris. |
| Interaction and hearing | Tagged interactables with reach and occlusion, or acoustic barriers with transmission | A hearing path can cross a closed door at reduced strength. |

Keep the tolerance for safe separation smaller than the thinnest allowed gameplay gap. Reject invalid dimensions and non-finite motion. For initial overlap attempt bounded minimum-translation corrections, recomputing after each push. On failure restore the last legal pose or refuse the spawn and report the blocking pair.

## 02.2 Move the character

1. Advance lifts and doors by their permitted sweep. Apply the support's change of pose at the saved contact point before voluntary motion. Sweep this carry too. A door that would trap an actor stops or reopens per policy. Resolve simultaneous kinematic moves in a pinned order against already accepted poses. Check that a lift cannot push its rider through a ceiling.
2. Check crouch and stand using a feet-fixed capsule. Shrink on a legal crouch. Test the entire proposed taller shape before standing. Derive the eye from the accepted stance and sweep toward its target to prevent clipping. Deny sprint when the profile forbids the current stance or action.
3. Restrict the movement vector to the unit disk. Rotate it by yaw on the ground plane. Scale by the stance, gait and bounded attribute modifiers. Approach this target velocity by at most acceleration times the tick interval. With no input reduce ground speed by friction down to zero. On walkable ground project the direction onto the support plane and renormalize to the requested travel speed.
4. Consume a fresh legal jump once, clear support and set upward velocity. Use the square root of twice gravity magnitude times desired height as the starting speed, then validate discrete apex height. In air limit lateral acceleration and apply gravity once per tick. Integrate with updated velocity. A ledge departure has no takeoff impulse.
5. Sweep the capsule along displacement. Advance no farther than first impact minus the separation margin. Project the untraveled remainder and inward velocity off the contact normal. Two independent planes restrict motion to their cross-product direction if safe. A third blocking plane, negligible progress or the sweep cap stops the remainder. A steep slope cannot convert horizontal pushing into an upward climb.
6. When grounded and a low face blocks the path, compare the slide result with an up–forward–down sweep from the pre-impact pose. Require free headroom, legal rise, stable support, a landing normal whose upward component meets the cosine of the maximum slope, and more forward progress. Keep the slide on failure. Probe down a bounded distance on descent unless jumping.
7. Publish position, corrected velocity, support ID and material, stance, impact speed and ordered ground segments. Exclude lift transport, teleports, separation corrections and airborne distance from strides. Pass the segments to [03](03-audio.md). Rebuild simplified hit volumes from stance and aim before actions.

Start with four slide sweeps per actor and tick as a tunable limit. Log the residual when exhausted. The host and predictor share that limit, masks and tolerances.

## 02.3 Advance rigid bodies and sensors

For each awake body add impulses divided by mass once, integrate force and gravity over the tick, and apply torque through inverse inertia. Clear consumed accumulators. Use fixed-step semi-implicit Euler with normalized orientations. Generate contact manifolds from broad-phase pairs. Solve with bounded sequential impulses, clamping normal impulses to prevent attraction and tangential magnitude to friction times normal impulse. Use restitution only above a closing-speed threshold. Limit positional correction for residual penetration. Sweep fast bodies or substep at a bounded count. Stop unresolved travel at the safe hit.

Treat kinematic targets as prescribed motion. If characters can push crates, queue a bounded impulse for the next body step, keyed by contact, and test against the resulting authoritative crate pose. Sleep after sustained low motion on stable support and wake on force, moving contact or support loss. Save gameplay body poses, velocities and rest state. Decorative bodies never enter gameplay masks.

Reduce current overlaps to owner pairs with reference counts. Compare against the previous set. New pairs enter, retained pairs stay and absent pairs exit once. A swept crossing entirely within a tick emits ordered enter and exit for continuous sensors. On unload remove pairs and subscriptions without targeting a reused slot. Commit structural responses at the barrier.

For optional cloth use pinned rig points, damped Verlet integration, bounded distance-constraint iterations and coarse body projections. Reset on teleport. Under pressure use a skinned fallback.

## 02.4 Checks for the implementer

- At 60 Hz and steady 3 m/s, a wall with 2 cm legal travel consumes 2 of 5 cm. On the next tick holding into it adds zero. Ride a translating lift for 2 m and record zero walking distance.
- A stair at the height limit passes only with headroom and a walkable landing. Add a low beam and keep the actor crouched. A thin wall catches a fast projectile even when both endpoints are clear.
- Remove one of two overlapping child colliders. The checkpoint stays occupied until the last one leaves. Remove support from a sleeping crate and observe a wake on the next solve.
