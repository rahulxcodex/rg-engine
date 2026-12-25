# 04 · Input sampling and control ownership

[Logic index](README.md) · [System brief](../systems/04-input.md) · [Networking](09-multiplayer.md) · [Optics](14-equipment.md)

**Owner** — one input mapper per local seat. It converts device events into tick commands and a temporary look preview. The world validates actions. Store settings by profile and device independently of campaign saves.

## 04.1 Capture and normalize

Timestamp on a monotonic clock, order ties by a local event counter, assign the current seat, device and focus generation, then enqueue. Keep continuous readings separate from edges. Coalesce only relative motion for the same owner and interval. On overflow cancel ambiguous holds and report lost input.

| Device | Algorithm | Boundary |
|---|---|---|
| Keyboard | Subtract opposing digital axes. Normalize diagonals longer than one. Ignore operating-system repeats for presses. | Two physical bindings for the same action keep it held until both release. |
| Stick and trigger | For stick radius r beyond dead zone d, use direction times the clamped fraction (r − d) / (1 − d). Apply a response curve. Integrate angular rates over sample time. | At r = 0.6 and d = 0.2 a linear stick outputs 0.5. Use separate trigger press and release thresholds to avoid chatter. |
| Mouse | Sum relative distance times sensitivity and inversion per interval. Lock the pointer only from a permitted user gesture. | Losing lock cancels capture. Discard the first synthetic warp after recapture. |
| Touch | Hit-test the top eligible control in logical safe-area coordinates. Capture by contact ID. Normalize virtual-stick offset by radius. Integrate drag distance once. | A second thumb can aim while a third fires. Lifting the first finger cannot reassign the others. Rebuild anchors on rotation. |
| Gyroscope | Subtract stationary bias from explicit calibration, rotate rates to display axes and integrate over measured intervals. | Ignore invalid gaps on resume. Fall back to drag when unavailable. |

## 04.2 Route one edge

Use descending context priority — system prompt, modal menu, active editor capture or preview, dialogue, gameplay. Each owns a declared subset of actions. Look can remain available during a conversation that blocks walking. Deliver a release to its captured owner or cancel that owner on a context change. When an edge opens a new context consume it and suppress inherited held controls until neutral. A synthetic cancellation cannot release a charged attack as a real button-up would.

Combine multiple bindings with an active-source set. Emit a press on its first member and a release on its last. Evaluate hold thresholds in ticks, toggles on rising edges, and tap actions on a qualifying release. Where tap and hold share a button, crossing the hold threshold consumes the tap. Persist remaps only after checking conflicting bindings, reachable Cancel and restore-defaults. Support mirrored layouts, button size, zoom sensitivity and inversion.

## 04.3 Build and consume a command

1. Assign events to half-open time windows aligned to the fixed tick. A boundary event belongs to the new interval. Consume all ordered transitions, integrate continuous rates only over their active subintervals and record ending held state. Never retroactively mutate a sent command.
2. Clamp movement to the unit disk and apply the chosen zoom scale to angular deltas. Wrap yaw and clamp pitch to the profile range. Restrict input categories and assistance using the playlist. Default assistance off. When enabled, permit only capped adjustments toward eligible visible targets and record the applied correction.
3. Quantize once using the shared protocol grid, round nearest with a declared tie rule, and validate ranges after decoding. Use that same decoded value for local prediction. Carry fractional look residual locally to avoid losing small movements. Store edge order, category, sequence and predicted tick.
4. Present only look deltas beyond the last simulated sample. Retire each as simulation consumes it. Sending a network packet or replaying acknowledged state cannot reapply preview motion. Offline pause keeps UI time running. Online menus send neutral gameplay intent.

**Loss of ownership.** On focus loss, unplug, touch interruption, rotation or tab sleep, advance capture generation, clear affected holds, preview residue and pending gestures, signal cancellation and require a fresh gesture. After long suspension use the [session recovery path](09-multiplayer.md). Neutralize a disconnected seat at the host.

## 04.4 Test vectors

- Press Jump at 4 ms, release at 9 ms. The first 60 Hz command contains two ordered edges, final hold false and one jump request. Three catch-up ticks add no presses.
- A 12-unit mouse drag at 0.1° per unit adds 1.2° once. A 90°/s stick held for two 60 Hz ticks adds 3°. Run the same samples at 30, 60 and 120 display fps and compare decoded commands.
- Hold Interact to open dialogue, then change focus. No response, shot or release-triggered throw occurs. Verify a fresh confirm still works after focus returns.
