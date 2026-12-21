# 07 · Typed rules and transactions

[Logic index](README.md) · [System brief](../systems/07-scripting.md) · [World phases](00-world.md) · [Campaign rules](13-story.md)

**Owner** — a rule instance owns declared variables and waits. It may read a permitted phase snapshot and submit typed requests. The destination system alone commits a change to inventory, a hinge, an objective, a camera or another component.

## 07.1 Validate a visual graph

Assign stable IDs to nodes, ports, branches and variables. Declare each variable's type, owner, audience, default, persistence and reset scope. Register each node's required capabilities, phase, read permission, maximum fan-out, cost and possible exits. Pin the graph revision for a running session.

| Pass | Algorithm | Reject or diagnose |
|---|---|---|
| Structure | Resolve edges and types, check units and required links, traverse from each entry | Missing branch, ambiguous priority, unreachable required event, seconds wired into ticks |
| Ownership | Compare required permissions and data sensitivity to the receiving scope | Client grant, secret input exposed to a public output, use of an unavailable module |
| Progress | Remove guaranteed positive waits or next-tick edges and find strongly connected components with Tarjan's algorithm | Multi-node cycle or self-loop in the remaining immediate graph. A zero-duration timer does not break a cycle. |
| Bounds | Topologically propagate worst-case cost on the immediate graph. Count all forks, maximum exclusive branch, bounded collection sizes and delayed work quotas. | Unbounded fan-out, excessive simultaneous waits or an activation exceeding its declared allowance |
| Recovery | Follow failure, timeout, missing-target and cancellation edges to an exit or valid waiting state | A critical action can strand the player, retain control or consume a resource with no outcome |

Use registered visual operations only. A new primitive needs a versioned engine capability, editor validation, replay semantics and target support. A different arrangement of existing nodes can travel as content.

## 07.2 Dispatch an activation

1. Bind graph revision, owner generation and activation ID. Restore saved variables and remaining waits before subscribing. Index entries by event type and scope. Deduplicate by activation, entry and fact so that two intended listeners can both react.
2. At the proper [phase](00-world.md) take the allowed input snapshot. Resolve pure queries in stable dependency order and cache them only within that snapshot. Missing optional links follow the unavailable edge. Select the first eligible ordered branch or explicit fallback.
3. Traverse ready nodes in authored order with stable IDs for ties. Charge work, output and wait budgets as nodes execute. Stage variable writes, request groups and cues privately until the activation reaches a yield or exit. A failed budget discards that uncommitted batch and records the last node and path.
4. For a request group, declare all touched records, expected versions, costs and success conditions. The authority sorts competing groups, checks current permissions and resulting balances, reserves required output capacity and validates every owner's change before committing any. On conflict re-evaluate the condition against the winner's state or take the failure branch. No cue may announce uncommitted success.
5. Resolve action owners in phase 3 and fact-driven outcomes in phase 5. A continuation resumes on a queued result at its next legal phase. An already committed stage stays committed if a later activation fails. Route critical failure to the declared checkpoint, safe phase or explicit match failure.

## 07.3 Wait and cancel

Order timers in a minimum heap by due tick, stable owner and creation sequence. Signal waits also register by signal key. Give each one a single pending token. At a boundary consume cancellation first, then an already eligible signal, then timeout. The winner retires all other registrations. New same-tick signals become eligible at the next dispatch boundary. Cancel scene timers and presentation tokens on retirement. Save campaign waits by stable node, iteration, remaining ticks and owner. Reject stale graph revisions without a migration.

## 07.4 Example transaction

Two actors reach the same locked door after movement. The party has one key. Each request checks chapter eligibility, range, contact, key and lock revision. For equal priority, actor 7 precedes 12. Commit the subtraction, lock change and unlock fact together for 7. Rechecking 12 finds an open lock, so return already unlocked with no additional cost. The hinge may still report a physical obstruction next tick. A retry moves it without another payment.

**Check** — repeat the winning request, deliver its fact twice, block the hinge, save, and restore before removing the obstruction. Expect one key debit, one mission credit and one eventual opening. Force a budget failure before the initial yield and expect all three counts to be zero. In local preview show trigger, visible inputs, visited ports, cost, conflict and outcome. Redact unavailable facts from clients.
