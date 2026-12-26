# Story Mode in five stages

Build a solo campaign that remembers where Lev sent a crowd, who answered his call and which 24 people still need a way out.

[All plans](README.md) · [PDF edition](story-mode.pdf) · [Master book](master/Second-Bell.pdf) · [Map](map/Karst-Valley-Map-Plan.md)

The [field guide](master/01-Field-guide.md), [survival rules](master/06-Survival-and-combat.md) and [Resonance chapter](master/10-Resonance.md) define the fiction and tuning. Implementation order, data ownership and test fixtures below are proposals. All performance and playtime figures are targets.

[Stage 1](#stage-1) · [Stage 2](#stage-2) · [Stage 3](#stage-3) · [Stage 4](#stage-4) · [Stage 5](#stage-5)

### What the player can start

From the title screen, keep the established survival run available even when campaign data is absent. The new menu must explain what carries between modes before a player starts.

#### Menu and profile rules

**Story** Offer New, Continue and Load. Show the last safe location, mission, current forecast and timestamp. Preview overwrite consequences. Preserve three manual profiles, three rolling checkpoints, a protected return per profile and a separate ending album.

**Survival and Endless** Keep South, West and East starts, the pack, five waves with 12-second breaks and the five-second pad hold. Declining evacuation continues the waves. Retain best-run records. Load no campaign powers, inventories or quest flags.

**Rehearsal** A resolved boss exposes a practice copy with the baseline loadout, slower warning option, phase selection and immediate retry. Record fastest containment, least damage and fewest rounds independently. Do not spend campaign stock or pay campaign rewards.

**Last shift** After credits, choose five cleared encounters. Share a bag across the attempt. Save between arenas. Failure ends that attempt. Completing all five without resupply awards the seat-tag finish once.

**Quiet valley** Restore the protected M38 world into a working copy. Keep its build and earlier decisions. Allow late jobs, fragment searches and a new departure. Never overwrite an existing album entry by replaying a branch.

#### First playable acceptance

**Player route** Begin Story, change the clinic battery owner, leave a cupboard half empty, trigger a diversion and quit. Play a full Survival run. Resume Story with all three world changes intact.

**Release record** Capture build, device, starting profile, save version, input method, optional flags, route and observed outcome. Keep art approval, functional results and hardware measurements separate.

> **Review**  Keep New Story disabled with a clear recovery action if its local pack is unavailable. Survival must still launch with its own local resources.

## Stage 1

**Give the clinic a memory**

M01–M08  /  West Road, Ration Row and Rail End. The player must recognize their own voice on the PA, hear or see the two taps and understand why moving walkers away from one door makes the next door dangerous.

#### Production sequence

**Engineering** Start from the WebGL 2 client and the current Rust rules boundary. Establish a separate Story profile and versioned objective records. Input requests an action, rules validate stock and timing, then animation, captions and audio display the accepted result. Retrying a tick cannot spend twice.

**Controls** Reproduce pointer lock, drag aim, touch, focus loss, empty and partial reload, deliberate release and quick throw. Resolve the 87, 114 and 65 tick reloads from one clock for AR-30, S8 and P15. Confirm that selection alone spends nothing.

**Level and audio** Build I1, the car, I2 pad, I01 cottage near I4 and two PA endpoints. Give every cone a box. Show direction, crowd estimate and nearest inhabited door before committing. Teach the square broadcast pulse and two round human taps in a muted run.

**Narrative** Use the wristband and pharmacy recovery as two entrances to the same intake event. Grant R01 and Knock once with 100 charge. Never require the first cast. Let the player walk through the drainage dip, sound the horn or redirect the crowd.

**World state** Walk from X03Y03 to X06Y05 with nine cells resident and two predicted. Save latch, pane, cupboard, alarm, meter, battery owner, car pose, cargo and crowd destination. Reload before drawing the room. Test the wet road and the broken door in both directions.

**Expansion** Reuse the working pattern at the pantry, transformer and yard. Store POWER at M04. Open the short cart after M06 and the freight gate after B01. Register S01–S06, two fragment sites and the first four infected types.

> **Review**  Run M01–M08 with all jobs skipped, then settled. On the dry four-walker fixture, two investigate, one keeps sight and one stays behind both walls. Death after the first carriage opens preserves actual supplies, rail levers and the same crowd count.

## Stage 2

**Make evidence travel**

M09–M16  /  Reed Port, East Works, Crosswire and Civic Steps. The port, works and city each offer a different way to find the same lie. A dropped call or a flooded shortcut must leave enough evidence to reach the hearing.

#### Production sequence

**Transport** Start with four moorings, a stranded boat and the tide dial. Keep one authority for passengers, vehicle and cargo. Beach a loaded skiff, reload at the dry pier and confirm one copy of each item. Extend the cart through L2 and H1 after M12.

**Threats** Introduce Waders with bubbles and exposed shallows, then Listeners with paired clicks and visible posture. Separate water level, local drainage and storm milestone. Keep an accessible ladder and a high return after each change.

**Communications** Link a numbered speaker at each new landmark. After M14 allow a discovered remote pair within one district for one cell. A local call takes five seconds, a manual crank ten and a cone cools for 45. A closed door changes hearing and the response on screen together.

**People** Route contacts to home bases by day, refuges at dusk and duty hatches at night. Allow one active companion with Wait, Come, Cover door and Return. An escort waits in safe cover after separation. Resume interrupted lines at the next quiet beat.

**Evidence** Track the transfer book, negative, stored call, disputed tag and receipt by unique proof IDs. Ensure M10 establishes immunity, M14 confirms Ana and M16 plays the full roll. Store NAMES only on confirmation and leave the publishing decision visible at F4.

**Content handoff** Integrate S07–S14 and the S04 callback. Stage B02, B03 and optional B10. Add R03 and R04. Show Hush at two unique sites and Recoil at four regardless of pickup order. A player who skipped all eight optional finds keeps Knock alone.

> **Review**  Prove a dry return from the bilge, a jammed press, a broken call and a confiscated crate. Finish the hearing with both name-wall states. The earliest valid certificate set can exist after M13 without unlocking passenger travel.

## Stage 3

**Keep the high path open**

M17–M24  /  Chalk Step, Crown Mine, Pine Line and Lake Vela. The player must reach the crew, uncover Lev’s edit and understand which shore will be underwater. Test the changed terrain before committing to final lighting.

#### Production sequence

**World and pathfinding** Provide walking alternatives at the quarry, a cradle ladder, pump pulses and a descending mine cage. Store lift deck, load and landing together. During movement keep the mechanism resident. Resume a fall on a safe net or ladder without repeating a payment.

**Character and sound** M19 temporarily removes the receiver. The sliver still vibrates. Ana accepts the token halves as proof. Give food tins and stripes the same information as airflow sound. At M20 move the 24 workers, including Ana, to shelter and restore the receiver.

**Progression** Issue one training mark on each even mission through M24. Give four tracks of four ranks. Twelve marks can complete three tracks. Keep eight potential facets from R02–R09 in their own ledger. At a rested bench preview refunds and storage space. Commit the entire refit or keep the old build.

**Truth and weather** Use the studio booth after broken glass. Record VOICE at M22. Insert the complete clause in route cards. Show the resort high route before M24 raises the spill warning. Draining the pool changes local collision without lowering the reservoir.

**Search and access** Add R05 at the mirror and R06 at the chair. Preserve the lower shelf and service cabin. Leave physical clues when effects and audio are off. Check the S15 hunt separately from the real dog trail. Establish the B04 and B05 rehearsal unlocks.

**Content handoff** Finish S15–S22. Reserve the B4 search recess and C4 load markers for the return. At each refuge supply a drink, cot, radio, chest and alternate door. Keep clinic, yard and ridge services usable before any upgrades.

> **Review**  Recover from a tipped cradle, a missed lift and a flooded medicine route. Compare saves either side of VOICE and the storm. Require twelve possible marks, one crew record per person and a complete no-cast run.

## Stage 4

**Put both lists in motion**

M25–M32  /  Spill Crown and the return through H, G, F, J and K. Electrical power, public authority and the physical rail limit now converge. A repaired car or an upgraded skill cannot create another seat.

#### Production sequence

**Infrastructure** At D1–D3 test the local wheel, two remote gates and a broken-wheel fallback. Carry the temporary rail feed to H4. Log each switch transition once. Keep a stair open beside the basket. Place R07 on the contrary flag.

**Combat** Use chain motion before the Bell carrier alerts and edge lighting before a Shadow leaps. At H3 separate heat, crane cover and coolant state. Record CREW at M27 and validate the matching brake rig on the M32 wagon.

**Witnesses** At G4 reserve a dry fire-stair return for R08. Restore the signed order if the live call is cut. Save TAG at M29. At F3 consume the guide or exhibit, then record CHAIR. Show the corresponding permit, platform record and interruption.

**Groups** Use group membership lists and rally flags for the bedding cart. One active companion remains commandable. Everyone else uses the escort route. Never skip an active pursuit or a loaded escort. Test the nearly 4.5 km F3–J4–K3 leg at loaded speed.

**Transport** Move the empty trial wagon independently of the 48-seat passenger coach. Test the hand brake and powered switch, plus S05 and S06 variations. Keep the second coach beyond the washout. At M32 offer scheduled transfers between visited refuges.

**Content handoff** Integrate S23 and S24 at the dam. Use late-job checks for the foundry, council, bedding and trial scenes. Reserve the three gantries, speaker override, shutters, high walk and manual bell for the final act.

> **Review**  Reload on both sides of the permit and the moving-train encounter. Inspect 48 resident IDs at the rail shelter and 24 workers under Ana. All 12 refuges remain usable. The two M34 bypass links are still closed.

## Stage 5

**Protect the choice and its cost**

M33–M40  /  The whole valley, from the blackout to the clinic return. Build a recoverable journey through the point of commitment. The player should know who goes where before touching a departure control.

#### Production sequence

**Rehearsal and winter** Run the blackout using lantern marks, regardless of POWER. Open the bypass and stock A3. STEWARD selects the resident supervisor if residents stay. Ana leads workers who stay. At B4 turn three horns toward the empty bowl and leave R09 accessible.

**Escorts** Apply SCOUT and guide one eight-person group through the high hotel before sending the next two. Record each crossing, rear guard and wait point. At M37 test ballast and make the fallback descent available even when the cable cannot carry passengers.

**M38 boundary** Preview stock, open jobs, fragments and missing certificates. Allow indefinite return. On consent, validate and save a free-roam snapshot before advancing the working state. Freeze side outcomes, issue a minimum kit and stage escorts. Never silently replace a protected slot.

**M39 commitment** Commit the storm and speaker order. Run the Choir with the visible gate warning, a high route, striker and semaphore. Only a manual stop ends the loop. Mute the PA bus alone. Preserve the last completed gate and stock on failure.

**M40 confirmation** Present both ordinary routes and the cable only when eligible. Confirm separately. Save the selected branch, roster and load number before advancing. Keep all three clinic versions playable. At the memorial disable casting. Hang the cup and leave room for a manual reply.

**After credits** Write a distinct ending entry. Offer Quiet valley from the M38 copy, boss practice and Last shift. Re-enter Survival and Endless with original records. Retain a readable checkpoint if an offline write, installation or pack check fails.

> **Review**  Run no jobs, every job, both sources of each certificate and every eligibility combination. Count 72 distinct passengers per ending. Verify M38 restoration, one-time rewards, a second album entry and all ten bosses without casting.

### A save that survives a second visit

Use a repeatable test from I1 to I4, J2 and back. Distinguish a fact that belongs to a person, an object or the whole campaign before wiring it into a scene.

#### Proposed save records

**Campaign** Profile ID, schema version, latest valid checkpoint, current act, mission and beat, world clock, storm milestone, eight decisions and the separate state of the M38 copy. Store an unset decision explicitly. Missing is different from a deliberate refusal.

**People** Keep stable IDs for 48 residents and 24 workers including Ana. Record current zone, group, last safe flag, planned destination and confirmed boarding separately. Keep Lev, Saye and other field staff on their own list.

**Places** A district record owns speaker timers, crowd movements, refuge upgrades, debts and container remnants. Moving a battery transfers its ID out of the car and into one socket. If two objects claim that ID, reject the draft save and retain the last readable state.

**Quests** Keep proof, route, field checkpoint, resolved choice, consumed scene and reward ID per job. A certificate records its qualifying sources. Save any duplicate payment beside the second source. A repeated delivery of the same source changes nothing.

**Player** Persist inventory, partial reloads, action recovery, current charge, remaining Hush time, cooldowns, discovered fragments, facet spending and training ranks. On load, clear raw input. Reconstruct the saved position and recheck every pending target before spending.

#### Fault injection

**Interrupt a grant** Restore immediately before the J2 gutter opens. Collect R02, interrupt the write and load again. Accept either an unopened gutter with one fragment or an opened gutter with two, one earned facet and Hush. Reject a half-award.

**Interrupt a transfer** Stop after the second cable load leaves. The manifest must show 16 workers delivered and eight remaining. Resume with the third load ready. Never create a second group of 16 or start the train again.

> **Review**  Export a test trace with the last committed event, active mission and changed IDs. Compare a continuous run with one restored at each boundary. Ignore cosmetic debris. Require identical ownership, clocks and story facts.

### Three playable departures

At the M38 planning board, show rail capacity, each group, power feeds and missing cable sources. At M40, state exactly who rides, who stays and what service is lost. Require a deliberate confirmation after the player inspects the roster.

#### Walk the outcome

**The list** Board the 48 residents. Have Lev stamp the last card beside Inez. Ana leads the other 23 workers to 24 winter beds at A3. Arrange beds on the clinic floor plan and use the intake tray to flatten it. The handcart brings salt and Ana’s note. CHAIR selects who signs the ration order.

**The swap** Board 24 workers and 24 residents with medical priority. Seal the other 24 residents’ trunks and escort a family to its bunks. Apply STEWARD to the winter room. Ana asks the authority to acknowledge each displaced person. In the schoolroom, pass a child the striker.

**Second bell** Require LINE, BRAKE and WITNESS. Send 48 residents by rail. Operate three worker lifts of eight, with a visible count after each. Ana rings from safety. The diverted generator leaves the clinic dark. Carry the last insulated medicine box uphill. Account for all 72.

**Last minute** At the memorial use the public statement or Ana’s annotated copy according to VOICE. CHAIR determines the official record. Let Lev return the cup to the hook. Offer the two taps by hand or a quiet exit. Keep the three-second doorway hold and roll credits.

#### Replay boundaries

**Fragment check** An all-nine profile completes the journal track and adds Inez’s intake note. Compare it with a profile that has only R01. The same certificates must offer the same departures and every route must allow a run without casting.

**Record check** Resume a chosen branch after quitting during its personal errand. Write the ending once. Restore M38, change a pending job and complete another route. Check both album entries and a clean five-wave start.

> **Review**  Maintain one destination per passenger. For The list and The swap, 48 travel and 24 stay. For Second bell, 48 travel by train and 24 by cable. No passenger belongs to two sets.

### What every stage must prove

Keep a build with fixed starting saves for the critical route, the supported route and recovery. Record the exact action that changed the state, then compare the same scene before and after a reload.

#### Regression suite

**Quest transactions** Identify records by profile, story ID, beat and event. Write choice, ownership, unique reward and destination together. Validate the new checkpoint before replacing the previous pointer. Restore time, action clocks, active room and safe position before accepting fresh input.

**Risk and rest** Keep 96 active minutes per world day. Dialogue and journal pause the clock. Sleep never advances the storm. At each expedition start offer a heal, 30 compatible rounds and an appropriate utility. Persist container rolls and partial stacks. Reset only marked depots at act changes.

**Enemy budget** Use 3–5 pressure points for a lesson, 6–10 for patrols and 11–16 for a focused assault. Keep at most 18 infected fully active including boss bodies. Promote distant crowds through visible paths. Log every diversion at both origin and destination.

**Readability** Run the 49 priority cases. Replay muted, at double subtitle size, in grayscale and with one-finger confirmation. Show refusal reasons. Verify a held aim after casting, a cancelled throw, interrupted reload and failed bench refund.

**Devices** Test three warm 1080p High runs on RTX 3060 with a p95 frame interval of 16.7 ms or better. Profile 15 minutes on Pixel 7 at 720p internal Low against 33.3 ms. Record temperature, stalls, memory and missed touch events. Check Windows packaging and offline reload independently.

**Sign-off** Narrative signs off knowledge and consequences. Level design records both exits and return paths. Engineering compares saves and grants. QA logs device traces and all remaining blockers. Revisit the stage after changing shared input, navigation or save rules.

> **Review**  Record target and measured time separately. Reach 40–42 hours median on Standard with optional content off. Investigate route detours and confusing objectives before altering encounter counts.
