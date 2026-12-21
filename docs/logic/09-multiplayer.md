# 09 · Sessions, prediction and replication

[Logic index](README.md) · [System brief](../systems/09-multiplayer.md) · [World order](00-world.md) · [Campaign lease](13-story.md) · [Disclosure](17-watchdog.md)

**Owners** — the lobby owns intent to play, the allocator reserves seats, the authority owns the world, each connection owns a filtered history and each client owns a disposable prediction. Offline profiles omit these services.

## 09.1 Form a session

1. Version the party roster, leader, privacy, mode or campaign, region and input policy. A change invalidates readiness. On departure choose the earliest joined eligible successor, breaking ties by seat. Leadership conveys no world or save authority.
2. For matchmaking take the oldest eligible party and a bounded window of compatible waiting parties. Filter exact protocol, simulation, content, input class, acceptable latency and indivisible team size. For each permitted region enumerate intact assignments by bounded backtracking, starting with the largest parties. Prune overflowing teams and branches without enough remaining seats. Suppress symmetric team swaps. Require the oldest party in the solution.
3. Minimize team skill gap within the published waiting-time tolerance, then worst latency, then favor older queues and stable party IDs. Widen only the allowed skill window on later attempts. Keep waiting if no fit. A party of three plus one can face two pairs. Two parties of three plus one pair cannot fill two fours intact. Direct private invitations bypass this search.
4. Reserve host capacity and roster against the same lobby revision with an expiry. Issue short-lived, seat-specific tickets. Release both reservations on conflict or expiry and preserve queue age. Backfill only if policy allows. Cancel an incomplete ranked start before play.

## 09.2 Connect and synchronize

Exchange authenticated session descriptions over HTTPS. Establish WebRTC data channels from each client to the authoritative host via ICE, STUN and TURN fallback. Validate ticket, seat, intended server, expiry, connection generation, protocol, gameplay hashes and manifest. Bound message sizes and per-peer work before admission. A relay failure returns a retryable reason.

Transfer a filtered baseline in bounded reliable chunks with an ID, epoch, tick, count and integrity check. Assemble off to the side and atomically install only when complete and current. Admit on acknowledgment of the same baseline and required gameplay, minimum graphics and cue readiness. Late joiners enter at a permitted barrier. Discard incomplete baselines on supersession or timeout.

| Delivery | Contents | Failure decision |
|---|---|---|
| Fast unordered, no retransmission | 60 Hz command samples sent at 30 Hz with recent overlap, 20 Hz state snapshots | Sequence and deduplicate. Replace obsolete queued state. Never chain against an unconfirmed receive. |
| Reliable ordered | Admission, control transfer, phase, grants, choices, revocations, result and baseline recovery | Carry effective tick and event identity. Acknowledge once. Hold dependent fast data briefly or request a baseline. |
| Content service | Immutable package variants | Verify independently before admission. No asset transfers on the simulation channels. |

Start at average payloads of 8 KiB/s up and 25 KiB/s down per client. At the stated rates these allow about 273 bytes per input packet and 1,280 per snapshot on average **before** reserving reliable traffic. Measure transport overhead and usable datagram size separately. Drop obsolete deltas and optional detail first. A sustained missing base triggers a fresh baseline.

## 09.3 Accept commands and publish differences

Distinguish the time an input was sampled from the tick on which the authority intends to process it. At admission map the first sequence to a future server tick. Set a bounded command lead from estimated one-way transit, packet batching and a jitter allowance, rounded up to whole ticks. Consecutive sequences then occupy consecutive ticks. Adjust lead only at an acknowledged boundary, without duplicating or reordering actions. At 30 sends per second bundle both new 60 Hz samples in order and repeat a bounded recent tail. Losing one packet can therefore be repaired before its processing deadline.

Map the seat to a controlled actor. Maintain a bounded receive window, out-of-order buffer and last finalized sequence. Reject wrong epochs, stale sequences, duplicate edges, invalid values, illegal rates and excessive future lead. Select at most one command for each intended tick. At its deadline substitute missing input. Proposed fallback holds movement for up to two ticks, clears fire, look deltas and all new edges, then goes neutral. Disconnect is immediately neutral. Finalize substitutions too. A late packet cannot reopen a finalized tick.

Treat substituted button loss as a cancellation. Never synthesize a release-triggered attack. Require a new accepted press to rearm that action. Keep a receipt for each finalized sequence so prediction can discard the right input even after substitution.

At publication, build the authorized set **before** spatial relevance, prioritization, compression and differencing. Include public phase, permitted actors and fields, owner state and input acknowledgment. Quantize positions as cell plus local offset with deterministic nearest rounding and explicit boundary carry. Compare sorted identities and fields against an acknowledged retained view. Emit creations, changed fields and removals tagged by epoch, generation, base, tick and grant revision. Cache reconstructed snapshots by ID. Allocate public occurrence numbers after filtering so gaps in an internal sequence cannot expose secret activity.

A revoke advances the grant revision and installs a tombstone even when the client never acknowledged the creation. Send it reliably as well as removing the item from current state. An older update cannot supersede a tombstone. A later permission needs a fresh full grant. If the base is missing or too old, request a new filtered baseline. Clear history on epoch or audience changes. Hidden changes must not affect message counts, priority or cache fetches before authorization.

## 09.4 Predict, align and correct

Estimate round trip from timestamp exchanges minus server processing. Estimate clock offset from the midpoint of send and receive times on both ends. Use the median of recent low-delay observations, reject spikes and slew the clock within a bound. Reset on prolonged sleep. Record the interpolation delay actually allowed by the host.

- **Local actor.** Predict decoded commands against known blockers. On acknowledgment restore position, velocity, stance, support, equipment timers and relevant cover. Drop finalized commands and replay later ones exactly once without repeating cues. Acknowledging 53 of 51–55 replays 54 and 55. Correct collision immediately, smooth only small display errors, snap on discontinuities.
- **Remote actors.** Sample initially 100 ms behind server time. Maintain a bounded delay from recent arrival jitter, increasing quickly on underrun and shrinking gradually. Interpolate bracketing poses, retain discrete fields until their effective tick. Extrapolate continuous motion at most one snapshot interval as a proposed starting limit, then hold and indicate trouble. Never interpolate across teleports or grants.
- **Hitscan.** Store at least the current and nine prior 60 Hz query scenes plus interpolation endpoints. Estimate view time using synchronized command time, observed one-way delay and allowed display delay. Use packet delay to validate the timestamp, avoiding double subtraction. Clamp to the last 150 ms and the current continuous life and round. Check shooter eligibility, costs and legal eye and muzzle on the host. Query historical targets and moving cover in a read-only scene. Reject missing or discontinuous target history. Recheck live target generation and disclosure. Projectiles use current server time.

**Example** — a sample from server-equivalent tick 597 arrives at 600 after 50 ms in transit. At 100 ms interpolation the shooter saw remote tick 591. If the command runs immediately, the nine-tick history limit permits 591. If buffered until 602, the oldest allowed query is 593. Count queue time against the cap. If the target respawned at 594, neither query can damage the replacement. See [shot resolution](14-equipment.md).

## 09.5 Disconnect and finish

On heartbeat expiry reserve the seat for 30 seconds initially, leave the competitive avatar vulnerable and follow the campaign policy for guests. Reauthenticate, invalidate the previous connection generation and issue a new current baseline. Reject old votes, holds and actions. On expiry release or replace the seat per policy. Spectators receive only an eligible teammate view. Restrict full replays until match end. Team pings carry only permitted information.

Persist a terminal result and outbox entry atomically under match ID and outcome revision. Retry until acknowledged with the same idempotency key. Consumers refuse conflicting second outcomes. Drain and release the host after handoff. A ranked interruption without a trustworthy result is void. Report pending delivery honestly.

**Check** — in the [impairment suite](18-validation.md) reorder a reveal behind a revoke, deliver a grant twice, drop an input packet and reconnect during final scoring. Require zero resurrected markers, one grant, one outcome and no command accepted from the old connection.
