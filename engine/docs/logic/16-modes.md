# 16 · Match phases, scoring and respawn

[Logic index](README.md) · [Blueprint §§14–16](../RG-Engine.md) · [Effects](15-effects.md) · [Watchdog](17-watchdog.md)

**Owner** — each mode supplies a phase graph, affiliations, accepted facts, score and progression ledgers, spawn policy, tie rules and result schema. The engine supplies a fixed-tick reducer that consumes confirmed facts and submits bounded changes. No mode reads raw controls or decides what a network peer receives directly.

## 16.1 Enter a match and advance a phase

Validate reachable phases, timers, allowed actions, required spawns, legal equipment, eligible participants and a terminal path. Reject a mode with an undefined tie, unsupported objective or cyclic instantaneous phase changes. Create a match identity, seed, roster and round counter. Pin policy and content until finish.

| Phase | Enable | Exit and failure |
|---|---|---|
| Admission | Compatibility, readiness, seat reservations | Complete roster proceeds. Retry or cancel a failed allocation. |
| Selection and setup | Team policy, optional role lock, loadout and allowed private placement | Validate locks and spawn plans. No combat during setup. |
| Active | Commands, movement, eligible effects, mode-specific timers and respawns | Resolve the whole final tick first. A pending next-round spawn cannot escape a terminal outcome. |
| Resolution | Immutable result, confirmed score and permitted presentation | Commit exactly one round entry, cancel pending respawns and close active permissions. |
| Reset or finish | Clean temporary scopes and rotate sides where declared | Increment round generation and re-enter setup, or deliver one [match result](09-multiplayer.md). |

At phase 5 collect eligible facts from the current epoch, round and phase. Reject duplicate event IDs. For eliminations require the correct victim generation and cause. Exclude practice targets, suicides and friendly kills from positive score and progression. Group credited events by actor, team and triggering action as appropriate. Evaluate all proposed changes against the same pre-batch stage, then commit the whole ledger. Only after that evaluate victory, ties, timeout and surviving respawn requests.

## 16.2 Select a spawn

1. Schedule by absolute due tick and the retired life ID. Validate the seat still belongs to the current round, is eligible and has no live replacement. Process simultaneous requests by due tick then stable seat ID. Reserve accepted volumes before evaluating the next seat.
2. Filter team, phase, map bounds, legal floor, capsule clearance, blocked exits, other reservations, forbidden zones and dangerous enemy sightlines. Use actual movement and sight masks. Never use an undisclosed objective as a spawn-ranking input.
3. For surviving points compute nearest-enemy path distance capped at a safety radius, recent-death exposure with time and distance decay, and proximity to living teammates outside their personal space. Normalize each to zero through one. A proposed score is twice enemy safety plus teammate proximity minus twice death exposure. Prefer the highest score, then least recently used point and stable spawn ID. Omit teammate weight in free-for-all.
4. Retry if none are safe. After a bounded number of attempts request a verified protected fallback room. Recheck clearance there too. If unavailable, remain pending and report a map fault. Never force a capsule inside another body. Remove fallback protection at the earliest of attack, exit or expiry. Resolve the attack after removing protection.
5. Create the new generation once at the barrier, attach the correct current loadout, clear stale input, contact, aim, assist and rewind history, and publish a fresh identity. First voluntary movement belongs to the next tick.

**Check** — two simultaneous respawns prefer the same point. The second takes the next safe point or waits. A late hit against the old life cannot damage either new generation.

## 16.3 Deathmatch

Use team affiliation or make every other active seat an opponent for free-for-all. Award the declared points per eligible elimination. Record assists separately. Apply the configured short respawn delay while the match remains live. At score cap or final timer tick compare totals after all awards. A unique highest eligible total wins. For a tied highest result use the declared draw or enter a bounded sudden-death phase with its own expiry. In sudden death compare after a full tick, including reciprocal eliminations. A still-tied expiry draws.

**Example** — at 9–9 with cap 10 both teams score once on the final tick. Publish 10–10 and the selected tie outcome. Reversing fact arrival order cannot produce an earlier winner. At 9–9 with two valid eliminations against one, publish 11–10 and one winning side.

## 16.4 Relay Rack

Validate an ordered nonempty list of legal stages ending in the designated knife action. Assign each seat stage zero on initial spawn. Preserve stage across deaths for the reference policy. Record the stage and equipped instance at attack acceptance to classify delayed events.

For each confirmed enemy elimination require the correct current stage, authorized cause and stage at attack. Group all credited victims by triggering action. Award at most one progression per action. For the proposed fixture also cap progress to one stage per seat per tick so two old-stage actions cannot skip a new weapon. Maintain independent kill statistics for all valid victims.

A nonfinal advance requests one inventory replacement at the barrier. Cancel old reloads and reservations through [14](14-equipment.md). If the actor died in the same batch, equip the new stage on respawn. A delayed hit from a previous stage cannot advance the new one. At the last stage require a valid knife elimination, not merely receiving the knife. Aggregate simultaneous finishers by the configured individual or team policy and use its explicit tie rule. Ordinary kill totals cannot override a valid finish. Define a timeout outcome before launch, such as highest stage with draws for ties.

**Example** — a shotgun action eliminates two enemies at stage 3. Credit two kills, one transition to 4 and one replacement. Replaying either event adds nothing. A punch at the knife stage gives zero progression. Two opposing qualifying knife finishes on the same tick draw under the draw policy.

## 16.5 Reset without leakage

Cancel prior timers, ability objects, projectiles and pending replacements. Clear round-scoped grants, prediction buffers and rule waits. Carry only declared match totals and persistent roster entries. On a side swap bind each team to its new spawn and disclosure scope. A duplicate terminal event reads the already recorded result. A late prior-round timer cannot reopen the old phase.

The [hidden-objective fixture](17-watchdog.md) uses the same machinery with a different terminal predicate. Player eliminations there affect respawn and statistics only.
