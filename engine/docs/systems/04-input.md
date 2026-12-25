# 04 · Input and control ownership

[Systems index](README.md) · [Gameplay scripting](07-scripting.md) · [Multiplayer](09-multiplayer.md) · [Algorithms and checks](../logic/04-input.md)

An action has a name, value type, activation rule and owner. Projects bind gameplay to actions. Each player profile binds physical controls to those actions. This lets a creator design one interaction and supply keyboard, controller and phone layouts.

## Example bindings

| Action | Keyboard and mouse | Controller or joystick | Phone | Meaning |
|---|---|---|---|---|
| Move | WASD | Left stick | Virtual stick | Continuous two-axis direction with magnitude capped at one |
| Look | Relative mouse motion | Right stick | Drag or calibrated gyro | Angular change over a sample interval |
| Jump | Space | Lower face button | Jump button | One press, even when released before the next frame |
| Interact | E | Left face button | Context button | Press to select, hold for actions that need time |
| Aim | Secondary mouse button | Left trigger | Aim control | Hold or toggle by preference |
| Choose | Pointer or selection keys | Direction pad and confirm | Tap a choice | One selection belonging to the active dialogue |

## Resolve an input sample

1. Timestamp events with a monotonic clock and associate each device with its current player. Track each touch by contact ID. A finger that began on the stick keeps ownership until lifted or canceled, even if it crosses the look region.
2. Normalize axes. Remove a radial dead zone and rescale the surviving stick range. Clamp diagonal digital motion. Integrate stick rotation rates over elapsed time. Mouse and drag values already describe distance, so consume them once without multiplying them by the frame duration.
3. Route to the highest active context that owns the action. Platform prompts and modal menus take precedence over dialogue, which takes precedence over gameplay. An editor viewport captures navigation separately from its play preview.
4. Preserve ordered press and release transitions as well as the ending held state. At the tick boundary consume new transitions exactly once. A short tap has both edges even if it ends with the button up. Three catch-up ticks cannot triple a jump.
5. Quantize the permitted movement, aim and action transitions into a sequenced command. Keep unacknowledged local commands for reconciliation. Preview camera look immediately, and avoid applying the preview delta twice on confirmation.

## Switching contexts safely

**Example.** A player uses Interact to speak to a guide. Opening dialogue consumes that press. Holding the button cannot select the first response. Closing the panel consumes the confirmation and requires a fresh press before firing or interacting. A local story can pause while a menu is open. Online clients send neutral gameplay intent while the shared world continues.

On controller removal, focus loss, pointer unlock or interrupted touch, release affected controls and clear pending holds. Require a new gesture to recapture the browser pointer. After Android rotation, rebuild safe-area anchors and cancel old touches. Recenter the gyro only at an explicit calibration point.

## Remapping and accessibility

Support secondary bindings, inversion, sensitivity per zoom, trigger thresholds, hold duration, left-handed layouts and adjustable button sizes. Preview collisions within a context and offer swap or unbind. Always retain a route to cancel and restore defaults. Persist preferences locally per profile and device. A competitive playlist decides aim assistance and mixed-input eligibility independently of user preferences.

## Acceptance checks

Replay an identical action recording at 30, 60 and 120 display frames per second. Compare command order and resulting rotation. Test three simultaneous touches, a held trigger during disconnection, a dead-zone-edge joystick, and a tap that opens a menu over a fire control. None may produce an extra gameplay action.
