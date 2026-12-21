# 17 · Watchdog and hidden-objective validation

[Logic index](README.md) · [Blueprint §§16–17](../RG-Engine.md) · [Disclosure transport](09-multiplayer.md) · [Mode host](16-modes.md)

**Optional fixture.** The reusable primitive is a stationary, team-owned damageable object with an audience policy. The project supplies the puppy, hiding sockets and round rules. Only the authority knows both selected sockets. Candidate geometry is public.

## 17.1 Admit a layout

Each candidate declares a stable ID, side, zone, orientation, footprint, movement clearance, approach directions, interaction and hurt volumes. Store candidate metadata separately from live selections. Validate against the pinned map, door rules, permitted blockers and movement profiles.

1. Require at least six approved sockets per half for publication and two or more plausible candidates in every early hint zone. Reject overlapping geometry, out-of-bounds volumes, moving parents, protected spawns, invalid heights and any initial sightline from opposing spawn when play opens.
2. Bake using the largest legal capsule and the smallest common movement kit. Sample legal firing positions on reachable navigation polygons around the hurt volume. Retain distinct positions with an ordinary weapon in range, legal facing, muzzle clearance and a clear damage path. A special jump, scan or role skill cannot be essential.
3. Find two independent approaches from enemy staging. Split each choke into an entry and exit vertex joined by a capacity-one edge. Model all portals controlled by one door as the same bottleneck where appropriate. Connect distinct firing positions to a sink with unit capacity. Use a maximum-flow search stopping at two paths. Exempt common staging itself. Extract both routes, remove the primary choke and search again. Reject if the alternate still relies on the same physical blocker. Confirm both with actual capsule sweeps and firing traces.
4. Test every legal door state and supported deployable combination. For larger spaces reserve both approach corridors, firing volumes and critical openings. Enforce these exclusions on every placement and moving blocker. A map without exhaustive evidence or enforceable protected paths fails. Retest each role against the surviving paths.
5. Use shortest travel time over traversable edges including waits. Integrate exposed seconds along the actual paths under the same threat samples. Compare corresponding sides by absolute difference divided by the smaller measured value. Treat two zero values as equal and a single zero as a review flag. Above 10% flags review. For example, 20 s versus 22 s is exactly 10%, while 20 s versus 23 s flags.
6. Pair every legal left and right selection. For six per half there are 36 pairs. Cross each with all 225 opposing [role lineups](15-effects.md) for 8,100 rule cases per layout. Separately remove each candidate in turn. A six-socket side reduced to five fails new publication. During setup exclude invalid choices and verify an approved broader zone if an early hint would identify a unique socket. Without a safe hint policy abort setup. Never substitute an unvalidated location.

| Fixture | Candidate groups per half | Deliberate failure |
|---|---|---|
| Courtyard | Two each in workshop, arcade and garden | Gate opening exposes garden directly from enemy spawn |
| Split level | Two each in concourse, mezzanine and gallery | Ledge needs a special jump or both approaches rely on one lockable door |
| Loop | Two each in depot, service court and transit bay | Curved detour creates 15% travel asymmetry and triggers review |

Record failed socket, agent profile, blocker state, choke, route, first failed sweep and measured difference in the editor. Revalidate affected pairs after geometry or capability changes. Geometry does not prove balance. Measure search duration, first contact, selection distribution, draw rate and win rate by side before retiring a dominant socket in a new manifest.

## 17.2 Select and lock privately

For 25 seconds (1,500 ticks) restrict each team to its half. Freeze voting eligibility, accept one current valid ballot per seat and limit candidate previews, vote totals and feedback to that team. A strict majority locks early. Four eligible seats require three. At timeout choose the highest vote count. For tied leaders sample uniformly among them using a private, recorded server stream. With no ballots sample all valid choices. This differs from the campaign leader rule.

Recheck occupancy, reachability, clearance and hint ambiguity at lock. If invalid, privately select from revalidated alternatives, excluding failed choices. If either half has none, abort before activating either object. Keep early locks private and start both sides together. Clear previews, create both anchors at one barrier, open the map and enable combat on the first active tick. Physical anchors stay fixed until reset. Use nonblocking hurt volumes so movement, pathfinding and spawn probes cannot reveal a choice.

## 17.3 Compute knowledge before replication

Sample sight once after motion and before action queries each active tick. This allows the first clear shot immediately. Apply timed hints using the same active clock. Keep the resulting permission decisions for phase 6, discarding expired or reset scopes first. Bot commands for this tick still depend on the evidence they had at intent time.

Maintain separate facts for owning team, individual current sight, uninterrupted qualifying streak by observer and target, shared team marker, zone hint and timed exact reveal. Compute from the authoritative eye, permitted field of view, target sample points, current cover and shared obscuration. A direct sighting authorizes that observer immediately. The 18 m limit applies to earning the team marker. No extra wait is required to damage a visible target.

| Relative active time | Authorization | On loss or reconnect |
|---|---|---|
| Before sight | Owners know their own anchor. Opponents receive public candidates only. | Do not include any selected ID in an opponent baseline. |
| Current sight | Send the observing player an individual grant. Count consecutive sight ticks at distance at most 18 m. | Lost sight removes the temporary grant and resets the streak. Leaving range resets the streak even if still visible. |
| 30 consecutive qualifying ticks | Commit a persistent attacking-team marker at the end of sample 30. | Keep it until round reset. Do not combine shorter streaks from different players. |
| Elapsed 75 s, tick offset 4,500 | Send a coarse region containing multiple plausible choices unless a stronger grant exists. | Rebuild the same permitted zone on rejoin. Never downgrade an earned marker. |
| Elapsed 120 s, offset 7,200 | Grant both attacking teams exact locations. | Persist through resolution and clear on reset. |

Use sample offsets starting at zero. Offsets 10–38 give 29 qualifying ticks. Losing sight at 39 yields no marker. Maintaining sight through 39 grants it. A disconnect breaks personal continuity. Reconnect recomputes current sight and reads existing team facts. Each change advances the grant revision. Revoke before building new [deltas](09-multiplayer.md). An already seen position may be remembered by the person playing.

Filter transform, health, exact audio, captions, hit response, shadows, reflections, particles, pings, minimap, spectator view, bot feed, debug output and reconnect state together. Grant only fields the current policy permits. Preload candidate resources uniformly. A public phase or timer cannot reveal which side locked first. A spectator inherits the selected teammate's permitted view, never the union of all views.

## 17.4 Damage and decide

Use 150 seconds of active time (9,000 ticks) and initially 300-tick player respawns. No relocation, friendly damage, repair, healing or ability-based reveal. Require a clear damage path for direct and radial attacks. A proposed policy allows blind splash with a valid path but suppresses all identifying hit feedback until authorized. A private volume must not change public projectile motion or impact effects. Intersect authorized direct attacks with the fixed hurt volume separately from blocking geometry.

For a direct attack require current personal sight or an earned exact team grant and test the actual weapon path. A coarse hint alone never authorizes a precise target. Compare the hurt intersection with the nearest solid impact. A wall at 6 m blocks an objective at 8 m even after the exact reveal. A clear shot at 8 m on the first sight tick can deal damage before the team earns its marker.

Resolve all damage in phase 4. Evaluate this table once in phase 5, including offset 8,999. Ignore arrivals in the next round.

| Team A object | Team B object | Outcome |
|---|---|---|
| Destroyed | Intact | Team B wins |
| Intact | Destroyed | Team A wins |
| Destroyed | Destroyed | Draw, regardless of processing order |
| Intact | Intact | Continue until the last active tick, then draw |

Write one round result, cancel pending respawns, clear all private scopes and swap sides. Across six trial rounds count wins only. Equal totals draw. Player eliminations alone never decide a round.

**Paired secrecy test** — record two otherwise identical runs with different occupied sockets outside all opposing sight and attack paths. Before a permitted difference, compare opposing packet fields, sizes, update cadence, fetches, cues, bot decisions, pings, spectator and reconnect views. At 75 seconds two sockets in one zone still look identical. Different zones disclose only their allowed labels. Inject a late individual reveal after revocation. At 120 seconds expect exact markers. Finally destroy both on the last included tick and expect one draw.
