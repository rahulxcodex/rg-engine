# 07 · Gameplay scripting and rules

[Systems index](README.md) · [AI](08-ai.md) · [Story and co-op](13-story.md) · [Algorithms and checks](../logic/07-scripting.md)

A creator should be able to make a locked door, an enemy response, a quest or a match rule without modifying platform or simulation code. The first scripting interface is a **typed visual graph**. Designers connect events, conditions and actions, inspect their values, and test the result on a phone or desktop. A text language can be evaluated later against the same capabilities.

## What a script can express

| Element | Creator decision | Runtime contract |
|---|---|---|
| Entry event | On interaction, room entry, timer expiry, actor elimination, signal or objective change | Receive a typed payload with a tick, source, audience and unique identity. |
| Query or condition | Has a key, owns an item, sees a target, is in a phase, meets a quest requirement | Read permitted state for the current phase. A missing optional target returns unavailable. |
| Variable | Local lever state, party objective, checkpoint flag, session score or preference | Declare type, default, owner, persistence, visibility and reset point. |
| Action request | Move, spend, equip, unlock, start dialogue, change goal or award score | Submit to the owning system for validation, then follow success or failure. |
| Flow control | Branch, select, wait for a signal, start a timer or complete | Bound work per activation. Give every wait a cancellation rule and every critical path a recovery route. |
| Presentation | Highlight an item, play a cue or show a choice | Use authorized events. Presentation completion cannot grant an item or decide a hit. |

An offline host executes world rules locally. Multiplayer clients may handle menus and permitted prediction. Only the authoritative world can change shared inventory, committed choices, health or scores. A bot uses its perception and the same command interface as a player.

## Evaluate in a defined order

1. Bind the graph to an entity, scene, campaign or match. Resolve required references before enabling it. Restore saved variables and waits before subscribing to new events.
2. Process due timers and intent in the input phase. Movement rules supply allowed speeds and action restrictions. Interaction conditions involving distance use the resolved pose in the action phase.
3. Gather requests against the same phase snapshot. Order competing requests by the declared rule, then stable actor and action IDs. Revalidate costs and targets when committing. Group related changes so partial success cannot spend a key without unlocking its door.
4. Evaluate confirmed facts such as an elimination or completed task in the rule phase. Commit terminal outcomes together. Schedule follow-up gameplay requests for the next legal phase. Prevent same-stack event recursion.
5. Record the triggering event, graph version, traversed branches, decisions and committed results in a development trace. Cancel waits belonging to an unloaded scene. Preserve campaign waits by stable IDs and remaining simulation ticks.

## Worked rule · one key, two players

The creator selects an interaction target, requires an unlocked story chapter, requires one party key and sets the success action to unlock the selected door. A denied attempt displays a reason without revealing an unknown quest.

Two players interact on the same tick. Both pass the distance check. The first accepted transaction consumes the key and changes the lock. The second observes an already unlocked door and spends nothing. One unlock fact advances the mission. The hinge controller then attempts to open the door. If a crate blocks it, the door stays unlocked and reports obstruction. The party can retry without another key.

The same system lets a match consume one eligible elimination to advance a weapon stage, or lets a companion request a regroup after a rescue. Neither behavior belongs inside rendering or input.

## Safety and debugging

Validate node types, missing exits, zero-delay cycles, undeclared writes and unsupported platform features before export. Each graph has a work limit. On exhaustion, discard its pending requests, stop that activation and log the node path. A critical story graph offers recovery to the last valid checkpoint. Online hosts use the mode's declared failure policy.

Expose only registered operations. No arbitrary filesystem, device or socket access. Pin graph versions for a running session. A new primitive requires an engine capability release. A new arrangement of supported nodes only requires a validated content package.

## Acceptance checks

Test missing keys, simultaneous requests, interrupted waits, duplicate events, cancellation on scene unload and a saved graph migrated to a later version. Inspect why each branch ran. Changing frame rate or replaying an acknowledgment must never duplicate a grant.
