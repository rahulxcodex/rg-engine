# 00 · The world contract

[Logic index](README.md) · [Blueprint §§4–6](../RG-Engine.md) · [Platform services](12-infrastructure.md)

**Owner** — the world host, whether local, headless, or an isolated editor preview. One authority advances a world. A predicting client owns a disposable copy of permitted state. Use this chapter when two blocks disagree on who acts first.

## 00.1 Resolve a launch profile

Start from the project's entry scene, supported targets, rule capabilities and required content. Traverse required dependencies in stable ID order. Use depth-first search with visiting and complete marks to report the exact cycle or missing dependency. Topologically order the result for startup. Optional links need a declared behavior when absent. A required dependency disabled by the author is an export error with the chain that requested it.

| Profile | Include | Check by subtraction |
|---|---|---|
| Small offline room | Local world, actions, collision, required presentation and selected equipment | No login, network transport, campaign or role table in the dependency closure |
| Offline story | Local world, interactions, mission graph and durable local slot | Remove the entire FPS package. A key can still open a door. |
| Competitive seat and host | Session, game rules, selected FPS capabilities and disclosure policy | Host needs gameplay poses and sound stimuli. It starts without GPU, audio output or local control devices. |
| Shared story | Session, campaign authority and one shared slot | Disable competitive scoring. A late join still gets the chosen branch. |

Freeze the resulting capability versions, simulation settings, content manifest, tick rate, numeric tolerances and graph versions for this run. Resolve identical gameplay data on every participant. Quality, language and bindings may differ.

## 00.2 Name the work

| Record | Key and lifetime | Consumer rule |
|---|---|---|
| Authored object | Project, scene, instance path, local object ID | Stable across save, rename and import. Resolve to a live instance at activation. |
| Live object | World generation, slot, generation of that slot | Every delayed reference checks all three. Network identity uses session epoch, entity ID and spawn generation instead. |
| Player command | Session epoch, connection generation, seat, sequence, intended tick | Carry ordered edges, final holds, movement and look. The host maps the seat to an actor. Reject duplicates before spending anything. |
| Action instance | World epoch, actor generation, initiating command and action ordinal | Repeated outputs add stage, occurrence and sub-index, e.g. burst shot 2, pellet 4. Authority-initiated actions use a recorded system sequence. |
| Committed fact | Epoch, tick, producing system and ordered occurrence | Carry cause action, allowed participants, value, audience and disclosure revision. Use a separate stable grant key for rewards that survive epochs. |
| Local cue | Action occurrence or fact plus cue kind and layer | Match predicted and confirmed occurrences through the cause. Multiple layers can share a shot. Replaying input cannot play the same layer twice. |

Use an explicit ordered list for simultaneous work. Preserve recorded admission order where the policy requires it, e.g. role picks. Otherwise use declared priority, stable actor ID, action ordinal, then target and sub-index. Store the order key in traces. Hash-table order, worker completion and draw order have no authority.

## 00.3 Advance one 60 Hz tick

Read the previous commit. Each phase may see the completed output of earlier phases. Within a phase, gather candidates from one snapshot, then let the owning system arbitrate competing writes. Schedulers, scripts and network handlers submit requests.

| Phase | Do in this order | Hand off |
|---|---|---|
| 1 · Intent | Apply connection and control changes, expire intervals, gather due timers, validate and deduplicate inputs. Resolve input restrictions and bot intent using previously known evidence. | One command per controlled actor or a bounded fallback. Due action milestones remain conditional on their action instance. |
| 2 · Motion | Advance supports and blockers, solve voluntary motion and bodies, update attachments, spatial indices, grounded travel, eye, gameplay muzzle and hit proxies. | A common post-motion query scene, overlap transitions and stride crossings |
| 3 · Actions | Process legal cancellations, surviving stage milestones, then new action requests. Recheck costs against remaining resources. Advance active projectiles, trace contacts and collect proposals. | Accepted costs and transfers, unique effect proposals, interaction transactions and rejected reasons |
| 4 · Effects | Resolve protection, damage, interrupts, permitted healing and terminal states in [15](15-effects.md). Finish all targets before announcing results. | Confirmed contacts, eliminations, destructions and changes, once per cause |
| 5 · Rules | Fold confirmed facts into objectives and scores. Evaluate terminal predicates before timeout. Resolve choices, queued spawns, activation and retirement at the structural barrier. | One next phase, outcome ledger and next-tick requests. Rebuild affected transforms and indices before publication. |
| 6 · Publish | Save the query history used by this tick, state after the barrier, replay record and any safe checkpoint request. Filter each view before computing deltas or presentation cues. | Immutable versions for readers. Clients may present multiple frames per version. |

**Boundary conventions proposed here.** Tick N represents one fixed interval. A duration of D ticks starting at N is active at N through N + D − 1. At N + D it has expired. An action milestone due on a tick runs after any permitted same-tick cancellation. A deadline limiting an input window excludes the end tick. A timed round checks timeout after effects on its last included tick. Never give a new round a combat tick during the old round's cleanup.

An action accepted at phase 3 can affect phase 4 this tick. Newly created blockers and ordinary structural changes participate in motion from the next tick. A projectile released now can check muzzle overlap immediately and starts full flight next tick. A fact generated by rules cannot recursively run an earlier phase. Queue it for the next valid phase. Destruction at phase 4 cannot cancel a shot already accepted at phase 3.

## 00.4 Make replay useful

Record the pinned profile, ordered accepted and substituted inputs, initial checkpoint, seeds, policy decisions and externally timed changes such as a disconnect or tile activation. Derive independent random streams from run seed, subsystem, stable owner and occurrence. Keep private placement choices server-side. Cosmetic draws cannot consume gameplay randomness.

At fixed checkpoints sort live records by stable simulation identity, write fields in declared order and units, include pending work, timers and stream positions, and compute a digest per owner and one for the world. Exclude allocator addresses, frame history, sound voices and wall time. For same-build disagreement, find the first differing checkpoint, restore the last matching one, then compare phase outputs tick by tick. For cross-device comparison require exact discrete facts and report continuous errors against the pinned quantization tolerances. Do not promise bit-identical floating point on all platforms.

## 00.5 Trace one edited doorway

| Tick | Given | Expected observation |
|---|---|---|
| 200 | Speed already 3 m/s, 2 cm open travel before margin, stride 1 m with 98 cm accumulated | Of 5 cm requested, 2 cm advance. One step on the current surface, zero stride remainder. |
| 201 | Hold forward and submit two authorized interactions against one party key | Zero advance, one unlock, one key spent, no step. Hinge starts moving next tick. |
| 202 | Partial opening still too narrow for the capsule | No passage. Sound may transmit more. A sight ray may already pass. |
| 203 | Fixture reaches full clearance before voluntary motion | Move 5 cm. Navigation sees the changed link. A late join gets an unlocked door and current pose without the old sound. |
| 204 | Restore a safe checkpoint captured after 203 into a fresh world | Retain the key expenditure and door state. Drop old-world jobs, timers tied to dead instances and prior cues. |

Replay with a stalled display, a muted output device and a headless host. Compare authoritative centimeters, facts and action IDs. This trace assumes no acceleration interval, no other blocker and a hinge deliberately timed for the example.
