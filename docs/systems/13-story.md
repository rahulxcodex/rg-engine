# 13 · Story campaigns and cooperative play

[Systems index](README.md) · [Gameplay scripting](07-scripting.md) · [Sessions](09-multiplayer.md) · [Scenes](06-scenes.md) · [Algorithms and checks](../logic/13-story.md)

A game can launch directly into a local story, offer a multiplayer lobby, or let players continue a story together. The campaign owns continuity across scenes. A scene supplies places and actors. A session describes who is playing now. Leaving a session must not erase campaign history.

## What the creator authors

| Record | Designer-defined fields | Engine validation |
|---|---|---|
| Campaign | Stable ID, starting chapter, difficulty options, entry requirements and valid endings | A new slot can reach an entry point and at least one declared ending. |
| Chapter | Entry scene, available missions, transition points and fallback checkpoint | All required scenes and transition links resolve. |
| Mission or quest | Prerequisites, stages, optional tasks, failure policy, completion facts and rewards | Mandatory prerequisites cannot depend on their own completion. |
| Objective | Target identity or tag, accepted events, progress threshold and owner | Each event source exists and can be observed within the declared scope. |
| Dialogue | Speaker, localized line, voice cue, eligible responses and consequences | Missing audio has a text fallback. Every choice has a continuation or terminal state. |
| Story sequence | Camera, character, animation, sound and subtitle tracks, completion facts and skip rules | Skipping releases control and preserves required decisions. |
| Checkpoint | Safe spawn, world scope, graph version, restore policy and persistent facts | Required references survive a scene unload and restore. |

### Mission progression

A mission begins unavailable. Once prerequisites hold it becomes available. An accepted interaction or an automatic entry condition makes it active. An active mission can complete, fail or be suspended by an explicit rule. A retryable failure returns to a declared checkpoint or stage. A permanent failure needs an authored continuation. Optional tasks can expire without blocking a required ending.

For each committed world event, find active objectives interested in that event type. Check the source, target, party, stage and event identity. Apply progress once. Evaluate mandatory objectives together at the end of the tick. A branch can require all tasks or any one of several alternatives. Define a priority or request a decision when mutually exclusive outcomes qualify together.

Commit the chosen branch, completion fact, newly available missions and reward record as one transaction. Use a persistent grant identity scoped to the campaign, mission and reward. Loading an already completed stage cannot issue it again.

## Branches, merges and simultaneous choices

| Graph operation | Execution rule | State to preserve |
|---|---|---|
| Conditional branch | Evaluate permitted facts and select the first eligible edge by declared priority. Require an explicit fallback. | Chosen edge ID and graph revision |
| Exclusive choice | Accept one eligible response according to project policy. Resolve competing requests before committing costs. | Decision ID, selected response and commit tick |
| Parallel objectives | Activate all selected branches. Advance each independently and apply the declared all, any or threshold rule. | Active set and progress by stable objective ID |
| Merge | Enter the common successor once. Cancel unfinished branches only if the designer specified cancellation. | Completed predecessors, canceled waits and successor activation ID |
| Re-entry | Restart a repeatable stage with a new activation identity. Preserve one-time global grants. | Iteration number, local variables and persistent facts |

**Boundary test.** Two clients activate different exclusive edges in one tick. Both requests are initially valid. Commit only the winning edge and its cost. Restore the checkpoint after the merge. The chosen edge remains available to later conditions, and neither cost nor completion reward repeats.

## Dialogue and sequences

Display only responses permitted by current facts. Revalidate a selected response at commit in case conditions changed while the menu was open. Provide a fallback response if all choices disappear. Save stable line and choice IDs so a localization change cannot change the selected branch.

A sequence requests control of camera, movement, voice and animation for a bounded interval. Each track declares how to end early. Skipping must commit the same required story facts as ordinary completion, release input and camera ownership, and stop obsolete voices and subtitles. Skipping cannot invent an answer to a pending choice. Stop at that decision.

## Saves, checkpoints and restoration

1. **Capture at a safe boundary.** After a committed tick, capture campaign and schema versions, compatible manifest, chapter, mission stages, choices, reward ledger, party inventory, player state, persistent NPCs, changed world objects, timers and any random stream needed to continue.
2. **Separate durable and transient data.** Store stable identities and logical state. Rebuild physics handles, network seats, active audio voices, animation caches, path requests and GPU resources. Save preferences such as volume and bindings independently.
3. **Commit safely.** Write a new generation, validate it and then switch the active slot using an atomic file replacement or a transactional browser store. Keep a previous valid generation. Report success only after durable completion. On quota failure, retain the old slot and offer export or cleanup.
4. **Restore into a staged world.** Verify version and required content, migrate a copy if supported, instantiate scenes, restore facts before first-entry triggers, rebuild references and validate spawn clearance. Use an authored fallback spawn if a patch moved a wall.
5. **Resume deliberately.** Enter the restored stage, start appropriate ambience and hand control back. Never replay completed reward, dialogue or unlock events. If migration fails, preserve the original and explain the required version.

Offline play uses local slots with manual saves at permitted points and rotating autosaves. Checkpoint before risky transitions and after irreversible choices. For an interrupted sequence, restore its last stable decision boundary. Cloud synchronization is optional. On divergent saves present separate branches with timestamps and chapter summaries. Do not silently merge incompatible choices.

## Configurable co-op policies

The following defaults illustrate the policy options exposed to developers. A project can instead assign decisions to one participant, require consensus or give a choice personal scope. Declare the timeout and fallback for each shared decision before a session starts.

- **Ownership.** A campaign owner selects a shared slot. The authoritative server holds the sole write lease. Guests keep their personal controls and local solo saves. Party progress belongs to the shared campaign. Treat a solo-to-co-op conversion as a new slot copied from a compatible checkpoint.
- **Join.** Admit compatible guests at a safe boundary. Send current mission facts, revealed dialogue, inventory permissions and the current scene. Do not replay rewards. A guest arriving during a vote observes until the next decision.
- **Choices.** Freeze the eligible roster when voting starts. Accept one current ballot per seat. A strict majority resolves early. At timeout choose the most votes, with a tied choice decided by the session leader's eligible ballot if it is among the leaders, then the highest-priority option in the authored tie order. With no votes, use the stated safe default. Recheck eligibility before committing.
- **Disconnect.** Hold the seat for the reconnect window. An existing ballot remains attached to the seat. Rejoining cannot create another vote. Remove disconnected players from new decisions after expiry. Transfer session leadership if required without transferring save ownership.
- **Pause and transitions.** Personal menus disable local input. Pause the world only by shared agreement. Require all active players to agree to skip a shared sequence. At a chapter change, checkpoint and wait for readiness. Offer retry or return disconnected guests to the lobby before advancing.
- **Failure.** When the project signals a shared retry, restore the same committed checkpoint for everyone under a new session epoch. If the server fails, recover the latest durable generation after reacquiring exclusive ownership. Uncommitted progress may be lost. Never report an unconfirmed save as complete.

## Release tests

Run a two-branch test graph offline with network access disabled. Save before and after the merge, change language, skip a sequence and reopen each slot. Then repeat with two players triggering different paths, a tied vote, a disconnect, a late join and a shared retry. Interrupt a save and test a previous-version slot. Confirm one branch, one grant, valid spawn points, the correct next mission and unchanged guest solo progress.
