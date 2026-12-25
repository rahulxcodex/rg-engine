# 15 · Protection, damage, abilities and roles

[Logic index](README.md) · [Blueprint §§12 and 14](../RG-Engine.md) · [Equipment](14-equipment.md) · [Mode rules](16-modes.md)

See the [power and skill integration plan](../powers-and-skills.md) for progression, actor state, the Story host, worked traces and rollout gates.

**Optional gameplay systems.** An effect proposal identifies its cause, current target generation, source, tick, tags, magnitude, duration, stack policy and allowed feedback. The authority owns the ledger. The six role names below exercise combinations of reusable capabilities.

## 15.1 Resolve one batch of effects

The blueprint fixes protection order and simultaneous resolution. The following damage arithmetic and credit rules are proposed defaults for the test project. Pin coefficients, units, rounding, caps and tie policy in its rules.

1. Freeze valid recipients and defenses after motion and action acceptance. Check epoch, source permissions, target tags, friendly-fire policy, current life and unique contact ID. Accept world-owned delayed effects with their captured attribution even when the source has since died. Deduplicate before any arithmetic.
2. Apply previously active barriers and immunities. New persistent defenses placed this tick protect from the next tick. Sort remaining hits per recipient by action order and contact index. Use whole damage units with fixed-point coefficients. Round nonnegative scaled damage to nearest, halves up. Clamp invalid negatives to rejection.
3. For each accepted hit subtract the lesser of remaining damage and shield points. Armor absorbs its configured fraction of the remainder, rounded down and capped by remaining armor points. Deduct the absorbed amount from armor. The balance is health damage. Keep contributions for every contact in the batch. Do not retire a target while enumerating hits.
4. Sum health damage per recipient and clamp health to zero. A damaging hit interrupts channels according to their policy. In this fixture any positive loss to shield, armor or health interrupts a Medic's channel when the caster is hit. Cancel its due healing before applying heals. Apply remaining eligible healing only to survivors, capped at maximum health. Healing cannot rescue a lethal batch or repair a hidden objective.
5. For the reference scoring policy aggregate post-protection damage by eligible enemy source in the lethal batch, before clamping the final health bar. Credit the greatest contribution, with earliest canonical contact then source ID as ties. Use that source's highest-contributing eligible action for the cause, breaking equal totals by earliest contact. Track other recent qualifying contributors as assists within a declared tick window. Clear this history on respawn. Environmental, self and friendly causes follow the playlist policy.
6. After calculating all recipients and credit, commit once. Emit each damage fact and at most one elimination or destruction per target generation. Reciprocal lethal attacks can eliminate both actors. Stop canceled effects, remove invalid movement and queue structural cleanup. The HUD consumes authorized committed health, armor and shield values.

**Worked batch** — start with 10 shield, 8 armor, 20 health and 50% armor absorption. Hit A deals 18. Shield absorbs 10, armor absorbs 4 and health takes 4. Hit B deals 22. The last 4 armor points absorb 4, leaving 18 health damage. Final values are all zero, with one elimination credited to B. A queued heal of 5 cannot revive the target. Repeating contact B changes nothing.

## 15.2 Combine attributes and statuses

Start from the base attribute. Resolve exclusive replacements by highest priority then stable definition and source IDs. Add allowed flat changes, multiply percentage factors in stable order and clamp to the declared hard bounds. Recompute from active records when one expires. Never undo a percentage by subtracting a remembered display value.

| Policy | On a matching application | On removal |
|---|---|---|
| Unique | Ignore while active unless refresh was declared | Remove the one record |
| Refresh | Keep one magnitude, set expiry by the specified refresh rule with a maximum lifetime | Ignore obsolete expiry tokens |
| Stack | Add a source occurrence up to the cap. At cap use the declared reject or oldest-refresh behavior. | Expire each contribution independently |
| Replace | Compare priority and stable tie keys. Release the old effect only when replacement succeeds. | Recompute from surviving effects |

Index expiry by exclusive end tick and generation. Expire before intent. A 60-tick effect starting at 100 applies through 159. It cannot pulse at 160. Clear round-scoped effects, reservations, sensors, barriers and loops at reset. If capacity decreases, block further additions and resolve excess by the authored return or drop rule at a legal barrier. Never duplicate stock.

## 15.3 Run an active ability

Check eligibility, phase, cooldown, charges and target class. Reserve cost once and start wind-up. Re-evaluate range, line of sight, life, occupancy and permissions at commit. On pre-commit failure release the reservation once. On success consume it, start cooldown and publish the allowed onset. Persistent objects become queryable next tick. During the active interval recheck channel conditions at each due pulse. End on expiry, interruption or owner cleanup. The proposed default gives no post-commit refund. Every exception needs an explicit resource outcome.

| Fixture | Passive or action algorithm | Counter or failure check |
|---|---|---|
| Guardian | Bound extra protection and reduce sprint. A temporary frontal barrier blocks incoming paths intersecting its finite face from the protected direction. Test facing by dot product. | Side attacks pass. Reject a placement sealing a required firing approach. |
| Carrier | Increase total carrying budget within hard item caps. Move a limited quantity from a finite supply pool to a nearby eligible ally in one transaction. | Check recipient space, available pool and shared cooldown again. Reject self-transfer and concurrent overdraw. |
| Scout | Emit an audible scan, query a directional cone, filter authorized opponents by sight and grant a short team mark. | Remove on expiry or invalid generation. Exclude objective tags even at point-blank range. |
| Medic | Start a permitted ally channel. Each pulse checks caster, target, range, sight and interrupt ledger before applying bounded health restoration. | Broken range or caster damage cancels remaining pulses. No revive or objective repair. |
| Engineer | Check footprint, exclusion zones, route protection and ownership limit. Create a temporary destructible sensor and emit allowed crossing facts on entry. | Multiple colliders cause one crossing. Destruction, expiry and round reset remove its coverage. |
| Arcanist | Place a temporary bounded distortion field, announce its boundary and use the same path transmission as smoke. | No indefinite stacking or hidden-objective detection. Equal information at every quality tier. |

## 15.4 Share an obscuration rule

Represent each active field by a bounded gameplay shape, time envelope, density and owner. Intersect a sight segment with each volume, clamp the covered length to the segment and sum density times length times the envelope. Transmission is the exponential of the negative sum. Compare to the pinned visibility threshold. Use identical geometry, times and threshold for bots, disclosure and the minimum rendering mask. Rendering may add particles without creating holes. A visibility blocker affects damage only if it also has a damage mask.

**Check** — two overlapping fields with optical depths 0.4 and 0.6 yield transmission about 0.368. With a threshold of 0.5, sight fails. Remove the second and transmission rises to about 0.670. Repeat with particles disabled. A team mark already earned under [Watchdog](17-watchdog.md) follows its own persistence rule.

## 15.5 Reserve a roster

For the 4v4 fixture allow one of six roles per seat with no duplicate on its team. Validate team membership, unlocked phase and current roster revision. Apply requests serially in recorded server order. An accepted change releases the old role and reserves the new one together. A losing seat keeps any old selection and sees only remaining authorized options. Keep choices private until lock. Fill empty seats at timeout in stable seat order from remaining legal roles using the pinned fill policy. An impossible roster fails before spawn.

Enumerate four-role subsets without permutations. Six choose four yields 15. Pair both teams independently for 225 cases, including mirrors. For each check passive bounds, stock conservation, cooldown sharing and ability exclusions. Cross with the map tests in [17](17-watchdog.md). No lineup may require a particular role to reach, discover or damage the objective.
