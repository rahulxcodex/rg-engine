# 09 · Networking and multiplayer sessions

[Systems index](README.md) · [Input](04-input.md) · [Campaign ownership](13-story.md) · [Algorithms and checks](../logic/09-multiplayer.md)

The same world can run locally, on a private session server or on a dedicated competitive host. Offline play must start without accounts, matchmaking or network libraries. A shared game has one authority for movement, combat, bots, objectives, votes and results.

## From lobby to play

| Stage | Decision | Failure policy |
|---|---|---|
| Party and lobby | Invite players, set privacy, select playlist or campaign slot, role constraints, region and input policy. Assign party leadership separately from world authority. | Transfer leadership on departure. Invalidate readiness if settings or membership change. |
| Matchmaking | For 4v4, first filter compatible build, content, region latency, party size and input policy. Fit intact parties into two teams of four, ranking viable combinations by skill balance and wait time. | Gradually widen skill tolerance within published limits. Never break parties or admit incompatible clients. A private co-op invitation bypasses ranked matching. |
| Allocation | Reserve the roster and a compatible host, then issue a short-lived ticket for each seat. | Expire abandoned reservations. Return an incomplete ranked group to the queue before play. |
| Connection | Exchange session descriptions over HTTPS. Establish WebRTC data channels directly to the host using ICE and STUN, with TURN relay fallback. | Offer retry on failure. A stale ticket cannot replace a different seat. |
| Synchronization | Match manifest and simulation versions, verify required resources, apply an authorized full state and acknowledge readiness. | Keep an unready player outside simulation. A late joiner gets the current state at a safe point. |
| Shutdown | Commit a result or durable campaign checkpoint once, return the party to its lobby and release the host. | Retry persistence using the same transaction identity. Report unconfirmed progress explicitly. |

## Decide what to replicate

| State class | Audience | Update strategy |
|---|---|---|
| Movement, stance, aim and visible actions | Relevant authorized observers | Frequent quantized snapshots with entity generation and tick |
| Personal inventory and pending actions | Owner, plus explicitly shared fields | Authoritative values, input acknowledgment and corrections |
| Round phase, mission flags and shared choices | Eligible participants | Reliable transitions with current values in the next baseline |
| Hidden objective or undiscovered quest | Only permitted recipients | Omit until disclosed. Remove temporary visibility when it expires. Restrict sounds and effects too. |
| Cosmetic particles, graphics options and raw devices | Local client | Reconstruct from allowed cues or local settings |

Build the recipient's authorized view **before** computing differences against its last acknowledged baseline. A baseline is a complete starting state. A delta contains changes relative to one identified baseline. Give each visibility grant a revision. Discard delayed updates from older grants after a removal. Do not let an obsolete packet recreate an object whose slot has been reused.

## Proposed timing and delivery

- **Simulation** runs at 60 Hz. Clients send recent sequenced input at 30 Hz with overlap to tolerate loss. The host processes each command once, bounds missing held input and never repeats a missing press. It sends snapshots initially at 20 Hz.
- **Fast delivery** uses unordered messages without retransmission for replaceable inputs and snapshots. Drop obsolete queued updates. If a referenced baseline is missing, request a current one instead of applying an invalid delta.
- **Reliable delivery** carries seat changes, phase boundaries, campaign choices, inventory grants and results. Include the session epoch, event identity and effective tick. Buffer dependencies across channels briefly, then resynchronize. Assets use a separate download path.
- **Clock alignment** estimates offset and round-trip delay from multiple observations. Correct drift gradually. Use a fresh baseline after long sleep or a discontinuity.

## Prediction, interpolation and latency compensation

Suppose a client has simulated commands 51 through 55. A server update confirms 53 and reports that a door stopped the player sooner than predicted. Restore the confirmed position, velocity, stance and relevant door state. Replay only 54 and 55 in order. Smooth a small visual offset without moving authoritative collision. Suppress duplicate footsteps and effects by action ID.

Display remote actors between buffered snapshots, initially about 100 ms behind at 20 Hz. Adapt within a bounded range to jitter. Limit extrapolation before holding the last valid position. A respawn or teleport discards obsolete history.

For eligible hitscan actions, derive a view tick from measured timing and interpolation. Limit historical queries to 150 ms initially, include moving cover and stop at spawn or round boundaries. Verify shooter eligibility, ammunition and cadence. Grenades advance on the server clock. A successful historical query cannot disclose a currently secret object.

## Rejoin and failure checks

Reserve a disconnected seat initially for 30 seconds. Stop stale controls. A competitive avatar remains vulnerable. Co-op follows the [story policy](13-story.md). Authenticate the returning player, invalidate the old connection and send a new filtered baseline. Do not replay old transactions or broadcast private dialogue.

Test eight clients under delay, loss and reordering. Disconnect during an inventory grant, join during a shared vote, revoke visibility before an old update arrives, and interrupt result storage. Require agreement on the final result, no duplicate rewards, no private-state exposure and successful recovery or an explicit failure. Measure queue delay, relay use, bytes, correction distance and resynchronization time.
