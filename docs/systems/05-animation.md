# 05 · Animation and pose evaluation

[Systems index](README.md) · [Physics](02-physics.md) · [Rendering](01-rendering.md) · [Algorithms and checks](../logic/05-animation.md)

The simulation supplies stance, velocity relative to support, grounded state, action start tick, equipment, look direction and permitted facial cues. The animation system produces a visible pose, socket transforms and cosmetic markers. A simplified gameplay pose exists independently on the authority for hit queries.

## Rig and clip preparation

A skeleton is a parent-first hierarchy with a bind pose, stable joint names and attachment sockets. A clip contains timed local translations, rotations, scales and optional morph weights. Import checks reject cycles, invalid skin weights and missing required sockets. Retarget compatible characters by matching semantic bones, correcting rest orientations and scaling motion to limb length. Flag incompatible rigs before play.

### Locomotion state machine

| Current observation | Transition and blend | Exit condition |
|---|---|---|
| Grounded with little travel | Enter idle after a short settling interval | Sustained speed above the start threshold |
| Walking or running | Blend by forward and sideways speed. Match left and right support phases across clips. | Stop below the lower threshold, jump or lose support |
| Accepted jump or ledge departure | Play takeoff only for a jump, then airborne motion based on vertical velocity | A confirmed ground contact |
| Landing | Blend a light or heavy landing using impact speed | Return to grounded locomotion at the current speed |
| Stunned or eliminated | Override conflicting actions, clear grip targets and end interrupted loops | Explicit recovery or a new spawn generation |

Use separate start and stop thresholds to prevent jitter near zero velocity. Preserve normalized stride phase when changing speed. For lifts, use motion relative to the platform so a stationary passenger stays idle.

## Pose order for one frame

1. Sample and blend local poses. Interpolate translations and scales, use shortest-path rotation blending and normalize final orientations.
2. Apply a bone mask for actions such as reloading while walking. Give an exclusive action control of the affected joints. Apply bounded additive breathing, view recoil and aim offsets.
3. Propagate bone transforms through the hierarchy. Solve inverse kinematics for the support hand on a grip and planted feet on the floor. Limit reach and joint angles. Ease out unavailable targets instead of stretching a limb.
4. Update sockets, compute skinning transforms from the final pose and inverse bind data, then draw the deformed mesh. Apply facial morph targets in mesh space before skinning. Blend speech and expression weights with limits so the face stays valid.
5. Publish optional cosmetic markers once per action instance. If a frame skips a marker, process the crossed interval once. Replay and scrub previews can suppress sound.

## Who controls the character?

Normal movement is driven by the character motor. A story traversal clip may request root displacement through the same collision checks. If blocked, stop or transition to an authored fallback. Never slide the actor through a wall to finish a clip.

A first-person arm rig and the body seen by others share a single action clock. For a reload committed at tick 40 of the action, interrupting at tick 39 keeps the old inventory. Interrupting at tick 41 keeps the transfer. The animation can blend out in either case. A distant character may update fewer bones, but the server's hit pose and action timing stay unchanged.

## Acceptance checks

Blend from walking into a jump during a reload. Change weapons with a different grip, climb a sloped surface and skip a conversation mid-expression. Compare the first-person and observer views, equipment sockets, lip movement, inventory and foot contacts. Restoring a checkpoint must clear obsolete inverse-kinematics targets and restart only valid actions.
