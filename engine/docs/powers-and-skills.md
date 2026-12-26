# Powers and skills in RG Engine

**Implementation status** · [Optional runtime](../crates/abilities/src/lib.rs) and [West Road reference host](../../games/zombie-survival/story-mode/README.md). The delivery and playtest gates below remain the design targets.

[Engine](../README.md) · [Campaign design](../../games/zombie-survival/story-mode/plan/master/10-Resonance.md) · [Game tuning](../../games/zombie-survival/story-mode/plan/master/Tuning.csv) · [Research](#12-research-and-decisions)

**Decision.** Give a character an optional set of abilities that can come from training, a permanent discovery, equipment or a temporary condition. Let a game define the fantasy, rules and numbers. Keep execution, costs, timing, effects and progress consistent across games. Prove the first version in a single offline room before building a general editor.

**First playable question.** At West Road, can a player pull two walkers toward a parked car, understand why a third keeps coming and live with the new danger beside the car? Repeat the same rescue with a horn. If the power always wins or the world forgets the choice, change the tuning or encounter before adding another power.

## 1. What belongs where

| Responsibility | Engine | Zombie Survival / Second Bell |
|---|---|---|
| Identity | Stable definition, source, actor and activation identities. Versioned catalog and validation. | Lev, a medical record, a shard at I1 and the fictional cause of his immunity. |
| Progression | One-time grants, ordered ranks, prerequisite graph, budgets, loadout and refunds. | Twelve training marks, four disciplines, nine fragment sites and two separate balances. |
| Action | Availability queries, target policies, reservations, commit, cancellation, resource clocks and cooldown groups. | Which surface rings, how much noise a step makes and how long a runner staggers. |
| Outcomes | Bounded effect operations, attributes, statuses, interruptions, audience-filtered facts and cue IDs. | Hearing preferences, protected characters, narrative exclusions, feedback, difficulty and dialogue. |
| Persistence | Stable save records, restore validation, migration and replay rules. | Save slots, the M38 return point, boss checkpoints, ending album and zero transfers to wave mode. |
| Presentation | Read-only action state, input actions, semantic cues and authoring diagnostics. | Cuff pose, tray model, single clang, human reply, captions and controller layout. |

Keep the engine usable with the module disabled. A neutral test character can use a workshop skill and an equipped lamp that consumes battery. A second game must be able to give it a different name, resource and input binding without editing engine definitions. Use that fixture to catch hard-coded references to Lev, firearms, infection, campaign missions or fragments.

### Evidence in the current repository

This assessment uses the code at [08c87d2](https://github.com/rahulxcodex/rg-engine/tree/08c87d29443215b6eb94e3b539dfaa98f6f443f6) with links below following the directory move. A design chapter describes intended behavior. A library that implements one operation still needs a host to connect it.

| Existing surface | Reuse | Missing work to plan |
|---|---|---|
| [World contract](logic/00-world.md), [release review](release-review.md) | Six ordered phases, 60 Hz, stable identities, replay and a reference room. | Wire a complete action-to-save loop in a Story host. The demo alone does not schedule all systems. |
| [Ability examples](../crates/effects/src/abilities.rs), [status](../crates/effects/src/status.rs), [batch](../crates/effects/src/batch.rs) | Role-specific queries, roster selection, stack policies, expiry, tags and damage/heal resolution. | Separate granted powers from the six role IDs. Add a general action lifecycle and explicit recipients for non-damage operations. Isolate modifiers per attribute. |
| [Equipment](../crates/equipment/src/state.rs), [input](../crates/input/src/), [animation](../crates/animation/src/) | Weapon stages, ordered command edges, held state and markers. | One owner for hand conflicts across powers and gear. Animation observes the decision. |
| [Story](../crates/story/src/campaign.rs), [checkpoint](../crates/story/src/checkpoint.rs), [storage](../crates/infra/src/vfs.rs) | Phase 5 completion, reward identity, copy migration, write leases and recoverable slot commits. | Typed progression and in-flight state. Existing checkpoint fields cover missions, grants, facts and RNG. Prove browser durability and recovery separately. |
| [Asset IDs](../crates/assets/src/id.rs), [validators](../crates/tools/src/validators.rs), [validation](logic/18-validation.md) | Identity, compatibility, graph checks, test scenarios and comparable-run guidance. | Add ability-specific references, numeric bounds, progression reachability and cue fallbacks. |
| [Current run](../crates/modes/src/survival.rs), [Wasm example](../crates/modes/examples/outbreak.rs), [web client](../../games/zombie-survival/web/outbreak/game.js) | Existing survival regression case with Rust counters and browser world queries. | A separate Story entry and consistent authoritative world queries. The old scalar interface does not carry campaign entities, geometry or durable abilities. |

## 2. Architecture and alternatives

Prefer a small optional engine module, provisionally **rg-abilities**, with a narrow dependency on core identities and effect contracts. Split it into immutable definitions, actor state, action evaluation and progression. Start as a module if that avoids a premature crate boundary. Extract only when dependency direction and test isolation are clear.

1. The game host chooses modules, loads a validated catalog, maps content IDs and supplies read-only spatial, actor and inventory views.
2. Ability evaluation requests a hand slot and resource reservation. A single actor action arbiter resolves competing requests. Resource owners commit or release reservations with the action, never in a UI callback.
3. Accepted actions submit typed effects. Existing combat, hearing, movement, inventory and objective owners decide what they can accept. Only committed facts drive rewards and presentation.
4. The game host feeds mission facts back as grant requests at the structural barrier. Story serializes the resulting state. Engine ability logic never reads a mission script, browser DOM, artwork or save file directly.

| Alternative | Where it helps | Limit and decision |
|---|---|---|
| Put three powers directly in the web client | Shortest visual mock-up | Duplicates simulation clocks and save logic. Reject for rules. Use mock-up views only for legibility trials. |
| Extend the six role fixtures with a permanent hero role | Reuses roster code | Exclusive team roles conflict with learning multiple independent skills. Keep fixtures as regression tests. |
| Let every power run a custom graph | Flexible unusual effects | Harder to bound cost, cycles and restore behavior. Start with typed operations. Admit new operations only when a second use or a measured gap justifies them. |
| Optional engine module with game-owned catalog | One set of invariants across actors and games | Needs host integration. Limit the first pass to self, visible surface and short cone targets, plus passive modifiers and confirmed-event triggers. |

**Out of scope for the first slice.** Free-form scripting, procedural skill trees, network prediction, competitive availability, a general visual graph editor, destructible terrain and cross-game progression. Leave room for future channels and persistent fields by giving actions explicit end and cleanup semantics.

## 3. Records a designer and programmer can agree on

Use stable namespaced identities. Display text, file location, array position, translated names and transient entity slots may all change. Each record below is a proposed contract, not a new file format.

| Record | Minimum fields and invariants |
|---|---|
| Ability definition | Stable ID, revision, allowed owners and modes, trigger, input slot, required and blocked tags, action locks, target definition, timing, costs, cooldown groups, interruption policy, effect list and cue references. |
| Target definition | Origin socket, aim source, shape, distance, half-angle, category, team rule, line-of-sight mask, smoke policy, cardinality, tie break and recheck policy. Explicit decision for zero targets. |
| Effect definition | Operation, recipient, units, magnitude, duration, pulse cadence if applicable, stacking identity, cap, overflow, removal rules, permitted audience and source attribution. Reject ambiguous units. |
| Resource definition | Pool ID, integer minimum, maximum, initial stock, reservation owner, recharge delay and cadence, gain source, pause and death rules. Distinguish reusable charge from expendable currency. |
| Skill node | Stable track and rank, prerequisite IDs, required entitlement, wallet, exact cost per step, modifier or granted actions, incompatibilities, maximum rank and refund policy. |
| Grant | Stable source occurrence, owner, beneficiary, eligibility, issued items, acquisition reason, scope and expiration. Two sources can grant the same ability. Removing one leaves the other intact. |
| Character state | Learned ranks, entitlement sources, selected slot, current and held resources, next recharge tick, personal and shared ready ticks, statuses, encounter limits and grant ledger. Derive totals from verified sources. |
| Action instance | World epoch, actor generation, command sequence, action ordinal, definition revision, selected target or aim, start and due ticks, reservations, state, applied occurrence IDs and end reason. |
| Display view | Available, blocked or active, one primary reason, relevant costs, timers, charge, permitted preview, action phase and unique cue references. Never expose candidate lists or hidden target counts. |

**Data ownership.** Designers specify curves, exclusions and cue references in a versioned game catalog. The cooker resolves references, normalizes units, checks bounds and produces an immutable runtime revision. Pin it at launch and checkpoint. Derive previews and final calculations from the same rules. Apply gameplay edits at a safe load boundary. An icon replacement can reuse the gameplay revision.

**Source conflicts.** A trained ability and a borrowed item can both grant access. Keep source sets and use the highest valid rank unless the definition explicitly combines them. An equipment restriction can block use without destroying ownership. Unequipping during wind-up releases that source and cancels if no entitlement remains. Removing the final source ends dependent effects, releases locks and retains cooldown history until expiry to prevent equip cycling.

## 4. One authoritative action from press to cleanup

Follow [world phases](logic/00-world.md#003-advance-one-60-hz-tick), [equipment](logic/14-equipment.md) and [effect rules](logic/15-effects.md#153-run-an-active-ability). Treat all intervals as inclusive at start and exclusive at end. Use integer ticks for gameplay time. A render hitch may skip a hand pose but cannot skip a spend, expiry or interruption.

| Phase | Responsibilities | Output and failure rule |
|---|---|---|
| 1. Intent | Apply pause and control changes. Expire statuses. Process due recharge. Deduplicate device edges and command sequences. AI uses previously disclosed observations. | One ordered request list. A held key, second finger or replay cannot imply another press. A duplicate returns the recorded decision. |
| 2. Motion | Resolve supports and movement. Finalize the eye, hand, collision scene, smoke and hit proxies. Collect foot contacts for later sound evaluation. | A shared post-motion view for range, occlusion and actual action checks. A predicted preview may now be wrong. |
| 3. Actions | Process loss of control, legal cancellations, accepted swaps, surviving milestones and then new requests. In Story use reload, throw, power, fire precedence. Check eligibility, reserve, revalidate at commit and consume once. | One accepted hand action. Invalid high-priority requests leave lower legal requests eligible. Stage accepted effects and sound facts. A same-tick cancel beats the due cast. |
| 4. Effects | Resolve simultaneous damage and protection, allowed interrupts, healing and final state. Apply eligible status changes and end incompatible effects. | No retroactive cancellation of a committed shot or clang. A lethal hit prevents future pulses. Reject duplicate contacts by action, occurrence and target generation. |
| 5. Rules | Apply confirmed objectives, encounter-limited triggers, persistent rewards and structural changes. Resolve sound evidence after any Hush break. | Queue reactions for the next valid phase. No recursive ability execution inside an effect handler. New abilities become usable next tick. |
| 6. Publish | Seal a read-only state, safe save request, replay record and filtered cues. | A render frame can read the result repeatedly without reissuing it. Show a save confirmation only after durable storage acknowledges it. |

### Lifecycle

- **Select or preview.** Check mode, ownership and controls without spending. Expose geometric hints only. On confirm, check actor life, locks, tags, individual and group cooldowns, available stock and the permitted target. Use deterministic reason priority. A failed request never queues itself for later.
- **Reserve and wind up.** Hold the cost once against a unique action. Available equals current minus held. Reserve every required pool and hand together or none. A competing spend sees only unreserved stock. Do not spend on selection or let a failed animation start grant a free effect.
- **Commit.** Recheck actor generation, source, legality, target, range, visibility, stock and any effect capacity after motion. Accept cost, clocks and proposals in one transaction. A pre-commit failure releases everything once. A successful commit owns its cost even if the world later changes.
- **Active and recovery.** Separate the hand lock, cooldown group and active status. A hand can return to a weapon while Hush remains active. A future channel must specify pulse dates, per-pulse cost, interruption conditions and maximum lifetime. Expiration wins over a pulse due at the same tick.
- **End.** Release reservations, pending timers, owned tags, looped cues and temporary objects exactly once. Actor retirement invalidates old handles. Preserve already committed independent world events. Clear controls on resume. Reset only state owned by the ending mode.

### Worked trace for a deterministic test

At tick 100 Lev has 55 charge, no recharge pending, no locks and a visible car door. A Knock request reserves 20, leaving 35 available and 55 current. A duplicate at 101 does nothing. At 106 the six-tick wind-up is due.

| Change one thing | Expected result |
|---|---|
| Door is still visible | Charge becomes 35. Emit one sound at the surface. Hand ready at 130, group at 226, Knock at 466. First new point at 316, giving 36. |
| A shutter blocks the door in phase 2 of tick 106 | Release the 20. Current and available both return to 55. No new clock, cue or sound. No automatic retarget to the shutter. |
| Swap accepted on tick 106 | Cancel before the milestone. Same refund. A swap at 107 instead faces hand recovery and cannot undo the clang. |
| Fatal hit in phase 4 of tick 106 | The accepted sound still exists. No second debit. Restore the entire prior checkpoint on retry, including the pre-hit world. |
| Save at end of tick 150 after success | Relative to next tick 151, 315 ticks remain to Knock readiness, 75 to group readiness and 165 to recharge. Restoring cannot replay the clang. |

## 5. Targeting, effects and sensory rules

Choose the cheapest query that gives the agreed result. The game defines the numbers in [Tuning.csv](../../games/zombie-survival/story-mode/plan/master/Tuning.csv). The rules below are the first integration fixture, not engine constants.

| Case | How it resolves | Observable counterplay |
|---|---|---|
| Knock | First eligible visible surface under the reticle, up to 14 m. A nearer solid obstruction blocks the ray. Store surface ID, generation and local contact. Recheck that point after motion, including smoke and interaction permissions. | A departing car can leave range. An intervening door can spoil the cast. A legal strike in an empty room still costs 20. |
| Hush | Apply a unique self modifier for 300 ticks. Multiply walk and crouch sound radius by 0.40. End on sprint, gunfire, injury or a different power committing. | A step on glass still creates an independent break event. Landing, companion, cargo, reload and alarm sounds survive. No invisibility or memory reset. |
| Recoil | Query a 4 m sphere in front of the caster, keep targets within 35 degrees of the forward axis, check visible center and eligible category, then sort by quantized distance and stable ID. Deduplicate colliders, keep three. Recompute from the current forward axis at commit. | Reject an empty valid set before payment with a generic unavailable cue. Sixty ticks of stagger, no physical displacement. A 300-tick per-target resistance starts on the hit. Allied, protected, boss and scripted actors are excluded. |
| Footwork brace | Confirm a timed brace, then grant a single-use free shove for the next legal shove in the current encounter. Propose expiry on encounter exit. Start a 1,200-tick cooldown on grant. | One brace with multiple contact colliders cannot stockpile shoves. A free shove still needs a valid action and target. |
| Field care | A confirmed ally rescue can request a bounded 10 HP heal once per encounter, scheduled for the next legal effects phase. | A duplicate rescue, new target or refit cannot reset the encounter key. A dead beneficiary cannot be revived. |

**Effect order.** Separate modifiers by attribute and units. Choose any exclusive base replacement by declared priority and stable source, add flats, multiply factors in canonical order and clamp once. A final override must be explicitly marked and validated against hard bounds. The existing status accumulator operates on one value at a time. Never mix climb drain, sound radius and carry capacity in one accumulator. Removing a modifier rebuilds the value from source records. Test rounding at both endpoints.

**Stacking.** Declare unique, refresh, capped independent stacks or priority replacement per effect. Define whether identity includes source. Do not extend a unique Hush by reapplying it. Reject overflow before commit if the effect is mandatory. If two actors would stagger the same target on one tick, evaluate the same snapshot and merge to one stagger and one resistance window. Both valid emissions keep their independently committed costs. Discard stale expiration tokens.

**Hearing.** The simulation sends stimulus ID, position, time, type, source and effective radius to the normal hearing owner. Apply action modifiers, halve distance per solid wall and multiply by 0.75 in heavy rain. In dry air a Knock behind two walls reaches 4.5 m. Contact outranks sight, then recent sound. Keep the existing 12-second memory and use the next intent phase for reactions. Sound mixing, subtitles, frame rate and particle quality never determine AI awareness.

**Narrative safety.** Filter out protected receivers, quest switches, mission bells and the PA control network before effect application. Sound can distract nearby free agents. Only an authored human reply or mechanical control satisfies a story gate. A discovery hint can identify a prop without displaying unseen infected or other occupants. Towers, callers and crowds retain their own facts.

## 6. Progression, builds and the economy

Treat learning, equipping and casting as separate transactions. Owning Hush makes it selectable. Selecting it changes the shortcut. Using it consumes charge. Refitting changes the build without rewriting the discovery ledger.

| Source | What changes in Second Bell | Conservation check |
|---|---|---|
| Completed even missions M02 through M24 | One training mark on first success. Each rank costs one mark. Four sequential ranks in each of Dispatch, Field care, Workshop and Footwork. | Unspent marks plus purchased ranks equal the count of qualifying completed missions, maximum 12 of 16. |
| R01 at intake | First contact enables Knock and initializes charge at 100 once. Scene skip and the pharmacy entrance deliver the same grant. | One discovery, no facet. Revisit never heals, refills or repeats a tutorial. |
| Any optional site R02 through R09 | One facet each. Hush at two total discoveries and Recoil at four. Thresholds count distinct IDs including R01. | Unspent facets plus purchased costs equal the count of optional discoveries, maximum eight. No charge gain on pickup. |
| Rested bench | Select a track or power, preview a legal redistribution, compare before and after, confirm once. Base powers remain learned. | Each upgrade pair costs one then two facets. Six upgrades cost nine so the player must leave at least one unbought. No conversion between wallets. |
| Adventure time | A shared 100-point pool. After 180 ticks without a committed cast, recover one point for each further 30 active ticks. A commit restarts both intervals. | Cap gains. At zero it takes 780 ticks, or 13 seconds, to regain a 20-point Knock. Paused time, menus and offline time give zero. |

### What each skill asks of the engine

| Track | First two ranks | Third and fourth ranks | Failure to prevent |
|---|---|---|---|
| Dispatch | Draw a discovered speaker’s radius. Preview the likely route using permitted observations. | Schedule a relay five seconds later. Coordinate two discovered horns as one diversion. | Never reveal hidden actors or evade cell costs, wiring or the 45-second per-speaker reset. Reserve both destinations together. |
| Field care | Permit walking during wraps. Expose calls from injured allies. | Raise effective kit capacity by one after pack bonuses. Trigger the rescue heal. | Recompute capacity on load or refit. A call communicates its reported location subject to disclosure. |
| Workshop | Inspect a vehicle within 5 m. Add one scrap per eligible dismantled fixture. | Allow camp fitting. Allow repair of a stalled vehicle away from a garage. | Validate ownership, consumables and unique fixture ID. Removing and reinstalling a rank cannot regenerate loot. |
| Footwork | Scale climb drain by 0.85. Reduce dry landing noise. | Keep two-handed cargo through shallow water. Grant the timed-brace shove. | Do not multiply a landing by Hush. Preserve cargo restrictions on casting. Never consume an extra shove on refusal. |

**Prerequisites and refunds.** Resolve prerequisites as a directed acyclic graph. Check rank continuity, cost, exclusivity, source ownership, wallet totals and equipment effects before accepting an edit. Preview dependent reversals in reverse order. If losing a kit slot, move the exact excess to a named available chest in the same transaction. When no space exists, show the deficit and preserve the old build. Refits require a safe bench, no active channel, no held transaction and no unresolved temporary power. Preserve remaining cooldowns and per-encounter usage. Recalculate future casts from the new ranks.

**Why the numbers create a choice.** With 100 charge, base Recoil then Hush leaves 5 if used at the earliest group opening. Knock now needs another 15 points, 630 ticks after Hush. Taking the cheaper Hush rank leaves 15, so Knock becomes affordable 330 ticks after Hush. Compare the recovered time against the choice to invest in a quieter Recoil. Recheck the math if delay, costs or group locks change. The full [campaign chapter](../../games/zombie-survival/story-mode/plan/master/10-Resonance.md) includes two M14 builds.

**Protect the survival loop.** A car horn reaches 80 m and a PA reaches 150 m. A base Knock reaches only 18 m from a visible metal target. Stun equipment can stop exposed common infected for 300 ticks versus Recoil’s 60. Keep the distinct benefits of throwables, stealth, human assistance and ordinary routes. No kill XP, randomized shard drops, mandatory grinding, paid refits or power checks on endings.

## 7. Persistence and recovery

### One save owns the whole consequence

1. The host receives a confirmed interaction at a site. Validate chapter, owner, access, live generation, inspect distance and reachability. Normalize alternate props to the same authored site ID.
2. Look up the durable key consisting of campaign slot, beneficiary, source kind, stable source ID and reward ID. Never include the world epoch, visit or attempt in a permanent reward key. Deduplicate transient action events separately.
3. In one candidate state mark the prop taken, add the grant, update discovery totals and wallets, derive thresholds and unlocks, and advance the journal. Enforce all conservation checks before publishing.
4. Capture that state and the world at one phase 6 barrier. Write with the active slot lease, retain the previous valid generation and verify the new generation before marking progress durable. On failure show unsaved progress, allow retry from memory and block irreversible departure until the save succeeds.
5. Restore from one verified generation, bump the world epoch, validate references and rebuild derived data. Clear stale input, transient previews and presentation deduplication history as appropriate. Never replay one-shot cues from restored facts.

| Save group | Required state | Restore rule |
|---|---|---|
| Identity | Schema, game and mode, gameplay catalog revision, save generation, actor and slot IDs, branch ancestry | Refuse incompatible newer data without changing the original slot. Cosmetic changes alone do not revoke progress. |
| Progress | Discovery IDs, completed missions, grant keys, ranks, selected slot, wallet balances, protected flags and unique encounter grants | Reconstruct entitlements and recompute both totals. Reject impossible ranks, duplicate grants or mismatched balances. |
| Timed state | Current charge, recharge delay and phase, personal and group clocks, status sources, remaining durations, resistance, hand recovery and cue cursor | Count from the first restored tick. Preserve time to the next pulse. Never grant elapsed wall time. |
| World | Altered props, inventory, chest holdings, hearing memory, enemy state, committed gate changes, boss phase and relevant RNG streams | Restore before control. No collected fragment reappears on a fallback prop. No replayed stimulus starts a second pursuit. |

**Safe boundaries.** Defer a manual checkpoint during an unresolved wind-up until it commits or cancels. For forced suspension cancel uncommitted reservations at a safe boundary. If storage is unavailable, retain the prior durable save and show the recovery point. Save active committed statuses with remaining time. On a browser, prove atomic replacement, quota failure and a competing-tab lease with a persistent adapter. The in-memory storage fixture alone cannot establish this.

**Migration example.** An older Story save after M10 has no Resonance records. Migrate a copy. Derive earned marks from the completed mission set, retain valid purchased ranks and credit only the missing balance. Credit R01 once for completed intake, add the missed explanation to the journal and leave optional sites available. For removed nodes use an explicit ID map or return the historical paid cost once. Unknown mappings stop migration and preserve the source. Repeat migration to prove idempotence. Never convert a survival best score into progress.

**Branch points.** Preserve a return state just before the final M38 lock, separate from the active committed departure. Freeze that run’s discoveries and refit selection at confirmation. M39 checkpoints preserve the chosen build and actual stock. Restoring the protected copy starts a new branch without rewriting the old ending. Quiet valley uses that copy. Practice, Last shift and wave profiles start from their own permitted kits, ledgers and clocks.

## 8. Connecting the first game

**Host boundary.** Keep five-wave Deadzone under its current interface. Plan a dedicated Story host in the game folder that composes engine crates. Begin with a headless room sharing the same rule definitions as the future browser host. Expose commands, tick advancement, compact display snapshots, event cursors and checkpoint results. Avoid moving the whole scene or making one cross-language call per target per frame.

**World queries are the first technical risk.** The existing web client supplies important positions, collisions and hits. Export one small authoritative set of car, door, wall and actor proxies for the Story room. Use the same units, axis conventions, IDs and door fractions in Rust and browser previews. Compare contact points, ray hits and occlusion on a recorded path. If the two scenes disagree, fix the transform or ownership issue before tuning any ability. Browser effects cannot declare a target legal.

**Input and display.** Provide separate remappable select, next, activate, confirm and cancel actions. Offer direct press and preview-then-confirm. Touch owns one contact per control through release or cancellation. A menu-dismissal touch cannot activate a power. Hand occupancy must never consume the ADS release edge. The view reports available charge, reserved segment, remaining cooldown, usable reason and target shape. Use names, distinct symbols and optional narration. Keep hearing simulation active with all sound output disabled.

**Cues.** Emit a cue only after a matching authoritative occurrence. Key each layer by action, occurrence and cue type. The hand pose, world sound, caption and optional vibration can therefore play independently once. Bind impact to the commit tick. A skipped pose catches up without moving the hit. Distinguish one irregular metal strike from a pair of confirmed human taps even in mono, at low frame rates and with all flashing disabled.

**Future shared play.** If a later game opts in, send intent to the authoritative host. Validate seat ownership, sequence, actor generation, profile and current target there. Predict only reversible local presentation initially. Reconcile a denial by dropping the matching cue and returning the displayed hold. Replicate granted state and remaining clocks only to permitted recipients. Define ownership of shared discoveries before enabling co-op. A reconnect loads the authority's ledger. No player can import a campaign build into a competitive profile.

## 9. Authoring and production

Design the first catalog as reviewable data. Start with a definition inspector, a prerequisite view, a target preview and a replayable test encounter. A full node editor can follow evidence that designers need it. Each validation failure should show the bad field, affected ID, dependency chain and a repair suggestion.

| Review | Block publication when | Test the diagnostic |
|---|---|---|
| Definition integrity | Missing or duplicate ID, unresolved tag, wrong profile, unknown operation, missing required cue or asset dependency | Rename a surface category and remove the only fallback for its icon. Report both callers. |
| Timing and costs | Negative or non-finite value, nonexistent wallet, cost above cap, zero pulse interval, unbounded stack, missing end policy or cooldown group | Give Hush a cost of 101. Point to its 100-point pool and the rank that introduced it. |
| Progression | Prerequisite cycle, orphan rank, mutually required exclusive nodes, missing refund rule or mandatory node beyond the guaranteed budget | Require rank two before rank one. Report the cycle and the affected track. |
| Reactive behavior | Same-tick recursive triggers, an unbounded chain, an effect with no cleanup owner, or a rule awarding itself | Simulate two on-hit triggers feeding each other. Reject the cycle or require an explicit once-per-cause guard and finite bound. |
| Scene and endings | Mandatory traversal needs an optional power, certificate can be bypassed, or all routes to a fragment disappear after a choice | Remove the dry route to L3 after flooding. Report the affected site, story state and missing alternative. |
| Disclosure | Preview reveals an unobserved target or sound, a protected bell accepts Knock, or a cosmetic effect can change collision | Compare paired rooms differing only by a concealed actor. The pre-cast UI must match. |

Use validation budgets that fail visibly as **unverified** when state exploration is incomplete. Enumerate all 256 subsets of the eight optional sites with R01 granted. For skills, enumerate four ranks plus zero in each of four disciplines, at most 625 vectors before pruning by mark budget. For powers, enumerate three ranks including zero per power, 27 vectors before pruning by unlocks and cost. Test narrative gates independently of these vectors, then run representative combined routes and every discovered edge case in the playable room.

**Asset handoff.** Keep asset scope separate from grant scope. A reusable sound renderer is an engine capability even when the sound recording is specific to one game. The [asset review policy](../../games/README.md#asset-ownership) covers the later split. Submit the new [production requests](../../games/zombie-survival/story-mode/plan/master/10-Resonance.md#what-to-prove-at-the-clinic) against existing masters and the 60-icon register before ordering additional work. A missing particle effect can use a static shape. A missing collision proxy, required caption or simulation marker blocks the relevant build.

## 10. Test and tune before expansion

Use identical seeds, content revisions, hardware, input recordings and start states for comparable runs. Capture the first differing owner and tick. Preserve a no-powers recording permanently. [Priority tests](../../games/zombie-survival/story-mode/plan/master/Priority-tests.csv) include a dozen campaign checks.

| Test family | Exercise | Required result |
|---|---|---|
| State machine | Every wind-up tick, cancel on due tick, interrupt after, menu, blur, death, swap, conflicting throw and reload | One spend or one release. Zero stranded hand locks, negative pools, extra reloads or repeated casts. |
| Spatial boundaries | Just inside, exactly on and just outside range and cone. Two colliders, moving doors, smoke, retired actor ID and tied distances. | Boundaries inclusive. Single contact per target, deterministic order and no stale hit. |
| Cooldowns | At expiry minus one, at expiry and after. Recharge interrupted halfway. Simultaneous personal and shared locks. | Accept only when both are ready. Rehearse the section 4 trace exactly at 30, 60 and 120 render fps and headlessly. |
| Persistence | Lose storage at each write stage, compete for the lease, load a stale revision, restore mid-effect and replay an earned site | One complete generation survives. No mixed prop and wallet, free refill, lost kit or duplicate grant. |
| Accessibility | No sound, no color, static effects, keyboard only, single contact, gamepad, left-handed touch and remapped cancel | Same permitted information and simulation. Primer, controls and human reply are understandable without an extra sensory channel. |
| Story integrity | No casts through M40, all legal powers, both approaches to each boss, all eight certificate combinations, both M22 choices | All 72 destinations reconcile. Only three valid certificates enable the cable. No power replaces a testimony, brake or witness. |
| Separation | Start Story, finish a wave run, return to Story, start a neutral game with abilities disabled | Original score, wave timings, inventory and settings persist. No imported grants or new dependency on game content. |

### Performance and balance experiments

- **Baseline and stress.** Run West Road with zero, four and the existing limit of 18 active infected, then repeated cone queries, simultaneous contacts and overlapping sounds. Start with one spatial query per cast stage and reuse the scene index. Measure candidate count, rays, allocations, Wasm crossings, status count, frame stalls and save bytes. Bound scratch storage at cook time. Do not silently drop a valid target to improve a frame.
- **Provisional budget.** Aim for under 0.5 ms p95 and 1 ms p99 additional CPU time per Story tick on the baseline device at 18 actors. Measure against the same recording with the module disabled. Repeat after 20 minutes on physical hardware. Keep [existing frame and memory targets](logic/18-validation.md#182-decide-whether-a-profile-fits) as outer limits. These are proposed gates, not measured results. Degrade optional rendering first.
- **First-read trial.** In a formative group of ten new players, aim for eight who can explain the difference between a clang and a human answer and predict which walkers will turn. Repeat with no audio. If they fail, improve the lesson, labels and scene layout before changing power range.
- **Counterbalanced route trial.** Rotate horn-only, base Knock and upgraded builds across players and matched streets. Track time exposed, hits, ammo, alternate routes, return visits and voluntary casts. Separate input and comprehension failures from balance. If one option beats the others on time, damage and supplies across every layout, change one cost, noise radius or target restriction and replay.
- **Pacing and progression.** Log time between meaningful choices, discovery order, unspent marks, free refits, dead inputs, interrupted casts and waits for charge. Start investigation if more than a quarter of players wait for recharge at the same doorway. Add a legible physical route before increasing regen. Recheck all five act medians and the 40–42 hour overall target without optional hunts. Use local test IDs and consented playtest notes only.

## 11. Delivery sequence and stop conditions

| Order and owner | Work and dependencies | Evidence required to advance |
|---|---|---|
| 0 · Design and QA | Freeze the existing wave run, aim, throw and reload traces. Agree on the authority boundary, tags, units, one neutral test and a clinic floor plan. | Signed-off interaction table and comparable baseline. Stop if basic hand actions are unreliable. |
| 1 · Runtime | Establish the room host, source grants, hand arbitration, one pool, one target query, one effect and the neutral lamp scenario. | Headless trace for success, blocked target and cancellation, module-off run and stable replay. No game IDs in engine logic. |
| 2 · Story and storage | Add R01, the R02 test prop, M02 training mark, bench preview and complete save round trip. | Duplicate, interruption, quota, migration, reload and rollback tests pass before collecting more sites. |
| 3 · Game and UX | Wire the small browser room, Knock, physical alternatives, hearing, touch, captions and accessible presentation. | Four-walker result, matching browser and headless geometry, normal and muted first-read trials. Stop if a cast leaks hidden information. |
| 4 · Systems and tools | Add Hush, Recoil, two ranks each and all skill triggers. Run catalog validation, respec trials and performance checks. | All progression vectors checked within stated bounds. Every rejected state has a useful reason. No unbounded queue or stuck action. |
| 5 · Campaign and art | Place optional sites and returns, then integrate the remaining mission beats, bosses and departures. Replace placeholders following art review. | No-cast and upgraded runs, every gate combination, supported device evidence and a successful return to M38. |
| 6 · Release | Freeze gameplay and save revisions. Test clean install and upgrade, first with opt-in Story only. | Survival parity, recoverable old saves, versioned evidence and rollback drill. A failed save or duplicate grant blocks rollout. |

**Rollback.** Keep the previous compatible game catalog, executable and pre-upgrade save together. Disable admission to the affected Story revision on a critical failure. Offer recovery from the compatible copy and preserve the newer slot for repair. Never roll an old executable directly onto a newer save or discard paid ranks to make a load succeed.

**Decisions to revisit after the clinic test.** Does the first clang read as Lev’s deliberate action? Can a player describe the permanent benefit of a shard versus the temporary cost of casting? Does choosing a quiet route still save something important? Keep the proposed values until a named test identifies a failure. Postpone wider campaign production if the answers remain unclear.

## 12. Research and decisions

These sources informed design choices. RG retains its Rust workspace and its own timing, scope and gameplay rules. The game numbers and playtest thresholds above are proposals.

| Source reviewed | Finding applied to RG |
|---|---|
| Epic Games, [Using Gameplay Abilities](https://dev.epicgames.com/documentation/en-us/unreal-engine/using-gameplay-abilities-in-unreal-engine) | Eligibility, commit, cancellation and completion are distinct points. Reserve before commit, spend once and make cleanup explicit on every exit. |
| Epic Games, [Gameplay Effects](https://dev.epicgames.com/documentation/en-us/unreal-engine/gameplay-effects-for-the-gameplay-ability-system-in-unreal-engine) | Distinguish one-time, active and periodic effects. Require a stacking and overflow policy. Keep cosmetic cues separable from gameplay. |
| Robert Nystrom, [Component](https://gameprogrammingpatterns.com/component.html) and [Event Queue](https://gameprogrammingpatterns.com/event-queue.html) | Isolate actor capabilities and restrict queued work. Carry occurrence identity and snapshot details so delayed handlers cannot manufacture new actions or read a reused actor slot. |
| Glenn Fiedler, [Fix Your Timestep!](https://gafferongames.com/post/fix_your_timestep/) | Separate display cadence from simulation and leave headroom. Use RG’s existing fixed tick and replay the same inputs at different frame rates. |
| Michael Booth, Valve, [The AI Systems of Left 4 Dead](https://cdn.akamai.steamstatic.com/apps/valve/2009/ai_systems_of_l4d_mike_booth.pdf), dramatic pacing section | Separate frequency of pressure from encounter difficulty. Make time for quiet searches. Evaluate pressure after a loud escape before increasing enemy health or counts. |
| Microsoft, [Xbox Accessibility Guideline 107 — Input](https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/107) | Remapping alone can leave timing and combination barriers. Pair direct activation with a sequential confirm option and avoid mandatory chords. |
| Game Accessibility Guidelines, [Avoid essential information conveyed by color alone](https://gameaccessibilityguidelines.com/ensure-no-essential-information-is-conveyed-by-a-colour-alone/) | Give charge, interruption and the human reply distinct shapes and readable labels. Check them in grayscale. |
