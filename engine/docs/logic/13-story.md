# 13 · Campaigns, dialogue, saves and co-op

[Logic index](README.md) · [System brief](../systems/13-story.md) · [Rules](07-scripting.md) · [Sessions](09-multiplayer.md)

**Owner** — the campaign holds chapter, active missions, choices, durable facts, party inventory and reward ledger. A scene exposes objects and interactions. A session controls seats and permissions. Personal settings and solo slots remain separate.

## 13.1 Prove that a campaign can progress

Traverse forward from every allowed start and backward from declared endings, retry points and valid exits. Compare reachable stages with stages that can complete. Topologically sort mandatory prerequisites, flag self-dependencies and identify cycles with no escape. Validate target tags, scope, chapter links, localization fallbacks, decision defaults, stable IDs and restore points. A retry loop needs an explicit reset and exit.

For finite exclusive flags, explore reachable combinations of stage, branch and those flags. Keep a visited set to terminate repeated states. Test mutually exclusive prerequisites, merges and optional-task expiry. If the state space exceeds the validation budget, report which paths remain unverified and require targeted scenarios. Graph reachability alone cannot establish that a condition will be true.

## 13.2 Advance objectives in phase 5

| Current state | Condition | Result |
|---|---|---|
| Unavailable | Prerequisites now hold | Available. Publish only to eligible participants. |
| Available | Accepted start interaction or automatic trigger | Active with a fresh activation ID and initial objective set |
| Active | Matching confirmed event | Update each eligible objective once for this activation. Clamp counts to its threshold. |
| Active | Explicit interruption | Suspend with saved progress and declared timer policy. Resume only on an eligible event. |
| Active | Success, failure or expiry | Use authored simultaneous-outcome precedence. Enter completion, retry, permanent continuation or optional expiry. |
| Terminal | Explicit repeat or checkpoint retry | Use a new iteration ID. Keep durable one-time grant keys. |

Index active objectives by fact type. Filter source, target, owner, stage and event identity against the start-of-phase set. Accumulate the full tick before testing all, any or threshold joins. A stage activated by a fact cannot consume it again. For alternatives use explicit priority or a choice. At a merge record completed predecessors, cancel only declared unfinished branches and activate the successor once.

Commit the chosen edge, costs, completed facts, successor, newly available missions and reward entries together using [07](07-scripting.md). Key a one-time reward by campaign slot, mission, reward and beneficiary. Include an iteration only for explicitly repeatable grants. Keep the ledger and inventory in the same durable generation. Any external grant needs the same persistent idempotency key across retries.

## 13.3 Present choices and sequences

Resolve text from stable line IDs, locale fallback and optional voice. Re-evaluate response conditions at selection and again at commit. If all choices disappear use the authored recovery response. Record decision ID, eligible response, graph revision and commit tick. A language change must not change the answer.

A sequence acquires bounded control tokens for movement, camera, animation, subtitles and sound. Evaluate tracks against elapsed simulation ticks. On skip walk forward to the first unresolved decision or end. Apply only required intervening facts, deduplicated by sequence activation and marker. Release or transfer control tokens, stop old voices and clear pending cosmetic markers. Never select an answer by skipping. On interruption restore at the last stable decision boundary.

## 13.4 Resolve a shared decision

Freeze the eligible seats, permitted options, policy, deadline, safe default and authored tie order at opening. Personal choices touch only personal scope. A designated-decider policy accepts only that seat with a declared absence fallback. Consensus requires the same eligible response from all frozen voters or its declared timeout policy.

For majority voting retain the latest valid ballot per frozen seat by sequence. Rejoining replaces a connection, never a seat. In the half-open voting window count after processing the tick's eligible ballots. More than half of frozen seats wins early. At timeout exclude invalid options, tally remaining votes, prefer the leader's eligible ballot among tied leaders, then the first tied option in authored order. No votes uses the safe default. Revalidate the winner and costs at commit. If invalid, reopen under a new decision ID or follow the authored recovery without charging. Commit once.

**Example** — four eligible seats require three votes. Two select North, two South and the leader chose South. One North voter disconnects. Their ballot remains. A late joiner observes. At timeout South wins, one shared cost applies and the reconnect sees the committed result. Transfer session leadership as needed, independently of slot ownership.

## 13.5 Commit and restore a checkpoint

1. Capture after a committed tick, before risky transfers and after irreversible decisions. Rotate autosaves and allow manual saves at safe points. Include versions, manifest, slot generation, chapter, difficulty, mission activations, timers, waits, decision boundaries, object deltas and tombstones, persistent actors, party inventory, grants and simulation random state. Use stable identities.
2. Stage a new generation, check quota, write, verify integrity and references, then atomically replace the active pointer in durable storage or a browser transaction. Keep the previous good generation. On failure report unsaved progress and preserve the last good copy. Divergent cloud histories remain separate branches with chapter and time summaries.
3. Verify compatible content. Apply ordered schema migrations to a copy with explicit maps for renamed nodes, items and grants. Reject missing mappings for required state. Prepare a fresh world, apply saved state before subscriptions and entry triggers, rebuild handles, physics, paths and device resources. Validate spawn clearance or select the authored fallback.
4. Switch all participants at the boundary under a new epoch. Clear old inputs, callbacks and private baselines. Resume current ambience, active tasks and valid waits. No first-entry grants or old dialogue events. Retain the source save if validation fails.

## 13.6 Coordinate participation and failure

Copy a compatible solo checkpoint to a separate shared slot for conversion. The server acquires an exclusive write lease with a monotonically increasing ownership token. Each durable write compares that token and expected slot generation. A stale server cannot overwrite recovery. Guests never acquire save ownership through leadership.

Admit compatible guests at a safe boundary with permitted facts only. Exclude late arrivals from an open choice. After the reconnect window omit expired seats from new votes. Personal menus neutralize only that person's control. Shared pause and sequence skip require agreement of active participants. Use a control channel independent of paused simulation to collect resume decisions. At chapter change checkpoint and wait for readiness. Retry loading or return unavailable guests to the lobby.

On shared failure restore the same durable checkpoint for everyone. On host loss reacquire exclusive ownership first and disclose any uncommitted progress loss. Test an old host's late write, interrupted storage, a moved spawn, previous-version save, skip into a decision and both branches converging. Require one branch, one reward and unchanged guest solo progress.
