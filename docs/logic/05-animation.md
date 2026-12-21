# 05 · Animation and inverse kinematics

[Logic index](README.md) · [System brief](../systems/05-animation.md) · [Scene transforms](06-scenes.md) · [Equipment clock](14-equipment.md)

**Owner** — the animation evaluator produces a visible pose, palette, sockets and cosmetic markers for an authorized actor generation. The world independently constructs simple hit proxies and action windows every tick. Distant animation may update less often.

## 05.1 Prepare a rig

Topologically sort joints parent first. Reject cycles, singular bind matrices, inconsistent inverse binds, missing required semantic bones, invalid weights and mismatched sockets. Normalize nonzero influence weights after truncation to the device limit. Convert clips to canonical coordinates once. Store increasing key times, clip duration, loop boundaries, left and right contacts, grip targets, facial curves and action markers.

Retarget by semantic bone correspondence. Express the source motion relative to its rest orientation, convert to the destination rest basis and scale root and reach translations by the relevant limb-length ratio. Validate both hands against the authored grip at the extremes. Use a compatible fallback clip or reject the pairing when required targets cannot be reached.

## 05.2 Choose and sample a pose

| Priority | Selection | Transition rule |
|---|---|---|
| 1 | Elimination, stun or exclusive scripted pose | Cancel incompatible layers and release planted targets. Exit on recovery, end token or new generation. |
| 2 | Accepted jump or loss of support | Jump plays takeoff once. Walking off an edge goes straight to airborne. Blend ascent and fall by vertical speed. |
| 3 | First regained contact | Use normal impact speed to blend light and heavy landing. Transition to the current grounded state after the recovery window. |
| 4 | Ground locomotion | Use speed relative to support. Enter movement above the start threshold and idle after remaining below a lower stop threshold for the settling window. |

Project support-relative velocity onto actor right and forward. Locate the enclosing triangle in an authored 2D blend space, weight its three clips by barycentric coordinates and project out-of-range samples to the nearest boundary. Preserve stride fraction through gait changes. Match contact intervals to the actual [step clock](03-audio.md). Idle on a moving lift.

Find bracketing clip keys by cached forward cursor or binary search after seeking. Clamp or wrap time as declared. Interpolate translation and scale linearly. Flip quaternion sign for a negative dot product, use spherical interpolation and normalize. For multiple clips align signs to the strongest sample and normalize the weighted sum. Crossfade by elapsed transition fraction. An interrupted transition starts from the displayed pose.

## 05.3 Layer and solve

1. Overlay upper-body actions by per-bone mask and priority. Give an exclusive reload control of its hand chain. Apply bounded additive aim, breathing and cosmetic recoil relative to a reference pose. A weapon swap replaces grip targets at the agreed marker.
2. Compute model transforms parent first. Plant a foot on a legal ground probe during its support interval. Store the target relative to a moving support. Release on lift-off, missing support or teleport. Bound pelvis correction before solving both legs.
3. Solve each two-bone chain analytically. Clamp target distance between the difference and sum of segment lengths with a small margin. Use the cosine rule for bend angles and the pole vector for elbow or knee direction. Reuse the last valid bend plane when collinear. Enforce limits and fade unreachable targets. Place the primary hand before solving the support hand against its weapon socket.
4. Recompute changed descendants, compose sockets and form each skin matrix from final model pose and inverse bind. Apply bounded expression and speech morphs in mesh space before skinning. Sample face and voice on the same line time. Stop both on skip.
5. Evaluate once per actor and presentation timestamp. Reuse the body result for shadows and other views. The first-person arms have their own rig and share the body's action start tick, duration and occurrence ID.

## 05.4 Markers and recovery

Process markers strictly after the previous sample through the current sample, splitting at each loop boundary. Key them by action, loop, marker and layer. Fire a start marker only on entry. Scrubbing, correction and restoration rebuild pose at the destination without replaying side effects. A root-motion traversal submits the difference between successive root samples as a motor request. Remove that translation from the rendered pose. On obstruction use the authored stop or fallback.

**Check** — for an action with transfer at elapsed tick 40, a permitted cancel at 39 keeps old ammunition. A cancel at 41 retains the transfer. Skipping from 38 to 42 crosses marker 40 once. Compare hands and observer rig while jumping during this action. Restore at 42 and verify zero repeated sounds, inventory transfers or obsolete foot locks.
