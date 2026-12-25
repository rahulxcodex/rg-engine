# 14 · Equipment, aiming and attacks

[Logic index](README.md) · [Blueprint §§12–13](../RG-Engine.md) · [Effects](15-effects.md) · [Scoring](16-modes.md)

**Optional FPS package.** A definition describes actions and costs. An equipped instance owns its stage, start tick, occurrence count, reserved stock, magazine or chambers, selected mode, next legal time, zoom, heat and recoil. The project supplies the catalog. These records are behavioral fixtures for an expandable engine.

## 14.1 Validate and equip

Resolve stable ID, family, localization, allowed slots, item cost, attachment constraints, action references, ammunition pool, magazine and reserve limits, cadence, range curve, spread, recoil, optics, pose set, sockets and cue banks. Intersect allowed attachments by slot and capability, apply modifiers in declared order and revalidate the resulting definition. Reject duplicate IDs, conflicting attachments, missing muzzle, negative costs, impossible timing, unreachable ready state, unbounded burst, invalid zoom or a required presentation gap.

Inventory enforces slot compatibility, total capacity and per-item caps together. Revalidate the desired loadout before stowing. Transfer ownership only at the equip milestone. One instance cannot be active in two slots. A discarded or replaced item cancels uncommitted work by its instance generation.

| State | Accepted transition | Authoritative change |
|---|---|---|
| Stowed → drawing → ready | Authorized equip, enough capacity, draw elapsed | Set active instance at transfer. No shot before ready. |
| Ready ↔ aiming | Hold or toggle, compatible sight and stance | Blend aim fraction over declared ticks. Cancel or preserve on interruption per definition. |
| Ready or aimed → firing | Eligible trigger, legal time, ammo and heat | Debit each accepted shot once, assign occurrence, compute query and advance cadence. Empty attempt produces only a dry cue. |
| Firing → recover or cycle → ready | Recovery elapsed and required bolt or pump completed | Preserve earliest legal shot time across switching and interruption. |
| Ready → reloading → ready | Reserve available and magazine below capacity | Transfer only at declared milestones. Recheck inventory at each transfer. |
| Active → stowing → stowed | Legal swap or forced reset | Cancel uncommitted windows and release reservations. Retain committed costs. |

**Proposed tie rule** — process forced interruptions first, legal manual cancellation or swap second, surviving stage milestones third and new requests last. For simultaneous new requests use equip, reload, mode change, aim and attack in that order. A successful exclusive action blocks incompatible lower requests. A rejected request spends nothing. Terminal effects later this tick do not erase an accepted shot.

## 14.2 Schedule shots and resources

- **Semi-auto** requires a fresh press. **Automatic** continues while held and legal. **Burst** schedules a bounded count at the authored spacing, stops at empty or a declared cancellation and requires the specified reset between bursts. **Selectable fire** changes at ready and requires a new trigger edge. A **charge** records start, clamps elapsed charge on release and follows its cancellation policy on input loss.
- Store the ideal next shot time as a rational number of ticks. At 60 Hz the interval is 3,600 divided by rounds per minute. Fire on the first tick at or after that time and add the exact interval to the ideal time during continuous fire. After an idle gap restart from the actual shot, never bank missed shots. Reject definitions faster than the declared per-tick occurrence cap.
- At 800 rounds per minute the interval is 4.5 ticks. A legal hold from tick 0 fires at 0, 5, 9, 14, 18, 23, 27, 32, 36, 41, 45, 50, 54 and 59. Fourteen shots in the first 60 ticks with enough stock. Resetting the clock to each rounded tick would produce only twelve.
- A magazine transfer moves the lesser of empty slots and available reserve. Per-shell actions perform that check with a cap of one per milestone. Record the milestone ID. An interrupt before or on a cancelable transfer tick leaves it unspent. After transfer it remains spent. With 2 loaded, capacity 5 and reserve 2, a full transfer gives 4 and 0. Interrupt after one shell and retain 3 and 1.
- Cool by elapsed simulation ticks down to zero before testing the gate. Add heat per accepted shot, lock at the high threshold and unlock only below a lower threshold. Apply the same elapsed-time rule to stowed items. Reject configurations that can never cool or reset.

## 14.3 Resolve a shot

1. Read legal eye, aim, stance and gameplay muzzle from the [post-motion pose](02-physics.md). Advance aim fraction toward the requested step. Use [the lens formula](01-rendering.md) for magnification and per-zoom sensitivity. Aim affects spread only as declared. Keep authoritative recoil separate from optional camera shake.
2. Evaluate bounded spread and recoil curves by stance, motion, aim fraction and shot index. Use the previous accumulated recoil for this shot and add the new impulse for following shots. Decay toward neutral on simulation time. Seed a dedicated stream by action occurrence and pellet index. For a uniform disk use square root of a uniform sample for radius and a second uniform sample for azimuth. Scale by the cone tangent in the aim basis and normalize.
3. Trace the resulting eye ray to its first eligible surface or range limit. Check the path from the body's legal weapon anchor to the muzzle so the muzzle cannot start beyond a wall. Trace from the validated muzzle toward the chosen point, capped by weapon reach. First solid interception wins. Reject a backward or embedded muzzle path as obstructed. A shot blocked by cover still consumes its accepted round.
4. For eligible online hitscan use the [historical query](09-multiplayer.md) for targets and moving cover, preserving current shooter legality and the live near-wall constraint. Revalidate hit generation and objective permissions. No penetration or arbitrary geometry destruction. Use piecewise-linear falloff between ordered distance knots, clamping at endpoints. Apply valid hit-region scaling and the declared rounding policy once per pellet.
5. Record one proposal per unique shot, pellet and target. Aggregate only the permitted feedback per target per shot. Resolve protection and eliminations in [15](15-effects.md). Preserve the triggering action across all pellets and later consequences for [Relay Rack](16-modes.md).

## 14.4 Sweep melee and simulate throwables

**Punch and knife.** Wind-up, active and recovery windows are independent per definition. During active ticks sweep a sphere or capsule between consecutive gameplay socket poses, subdividing curved travel within a pinned bound. Filter reach, facing, team, wall obstruction and target generation. Order by earliest contact then stable ID. Maintain one hit set per swing across all samples and ticks. A miss plays only the swing.

**Throwable.** On start move one item from available to reserved. Validate aim, clear release volume and phase at release. Cancel before release returns that reservation once. Successful release consumes it and creates a world-owned projectile with source attribution, initial velocity, effect, fuse and occurrence. Resolve initial overlap immediately. Later death cannot recall or refund it.

Use updated velocity after gravity each tick. Sweep a sphere to earliest impact, advance to contact, separate normal and tangential velocity, reverse and scale the inward normal by material restitution and damp the tangent by friction. Sweep remaining time with a bounce cap. Settle at low speed or stop residual travel on exhaustion. Detonate once at the first legal impact or fuse expiry. If both coincide use one detonation ID. Test splash from the actual burst point on the current server tick.

| Effect | Resolution |
|---|---|
| Fragmentation | Query radius, deduplicate target owners, test clear damage paths and evaluate the falloff curve. Suppress unauthorized feedback. |
| Smoke | Create a timed shared density volume with bounded build-up and dissipation. [15](15-effects.md) defines transmission. |
| Flash | Require range and unobstructed view. Scale bounded intensity and duration by distance and facing. A comfort setting changes the visual treatment while preserving the information restriction. |

## 14.5 Exercise the whole catalog

Each row specifies a distinct record and the observation required from the common action model. No capability depends on the family name.

| ID | Behavior to configure | Check |
|---|---|---|
| P1 | Semi-auto | One long hold consumes one round. |
| P2 | Heavy recovery | Early second press fails without debit. |
| P3 | Burst sidearm | One press schedules the configured burst and stops at empty. |
| P4 | Low-report compact | Reduced authored hearing range affects the stimulus independently of the sound mix. |
| A1 | Balanced automatic | Sustained fire preserves fractional cadence. |
| A2 | Controlled burst | Holding cannot skip the inter-burst recovery. |
| A3 | Slow heavy automatic | Slower schedule advances the heavier recoil curve once per accepted shot. |
| A4 | Fast light automatic | Fast schedule uses the same tick budget and exact ammo count. |
| A5 | Selectable fire | Switching during a burst cannot generate a free shot. |
| S1 | Quick draw | First permissible fire is at draw completion. |
| S2 | High cadence | Counts match across display rates and repeated inputs. |
| S3 | Extended magazine | Attachment enlarges capacity without creating ammunition. |
| S4 | Quiet close range | Hearing and distance falloff follow separate curves. |
| L1 | Belt reload | Long multi-stage action has one defined belt transfer. |
| L2 | Magazine support | Partial magazine reload conserves shared stock. |
| L3 | Sustained heat | Heat locks and cools through different thresholds, including while stowed. |
| R1 | Manual bolt | A fresh press cannot bypass the bolt cycle. |
| R2 | Semi-auto marksman | Aimed follow-up needs recovery and a new press. |
| R3 | Fixed high zoom | Only the declared optical step is available. |
| R4 | Variable zoom | Step through supported levels without moving the center ray. |
| H1 | Pump and per-shell | One cycle per shot. Cancel after a shell and keep exactly that transfer. |
| H2 | Semi-auto pellets | One shell produces multiple indexed rays and one feedback group per struck target. |
| H3 | Two-shot break action | Track two chambers. A third shot requires a transfer. |
| H4 | Magazine-fed pellets | Reload obeys the magazine rule regardless of pellet count. |

First exercise P1, A1 and R1 with separate punch, knife and throwable tests. Then load all 24, a 25th using existing primitives and 100 synthetic definitions. Verify a small project strips unreferenced records. A cosmetic skin or another zoom step never counts as another action definition.
