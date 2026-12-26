# Main quests in five stages

40 linked missions • 160 timed beats • 2,400 active minutes on Standard. The studio can build, replay and review each eight-mission sequence independently.

[All plans](README.md) · [PDF edition](main-quests.pdf) · [Master book](master/Second-Bell.pdf) · [Map](map/Karst-Valley-Map-Plan.md)

Story beats and recovery come from the [critical path](master/Critical-path.csv) and [campaign](master/02-Campaign.md). Staging, tests and build order are proposals. Use the [boss designs](master/07-Infected-and-bosses.md) for exact tells, damage alternatives and recovery points.

[Stage 1](#stage-1) · [Stage 2](#stage-2) · [Stage 3](#stage-3) · [Stage 4](#stage-4) · [Stage 5](#stage-5)

### How to build a mission

The route is a sequence of story obligations. An early visitor may inspect a room and leave. An early visit alone must never unlock the next conversation or pay the reward.

#### Repeat for each of the five stages

**Entry** Start M01 from a new Story profile. Every later mission requires its predecessor’s resolved record. Load the world changes, completed jobs and equipment that actually arrived. Confirm route endpoints in the atlas before scripting dialogue.

**Authoring** Make each timed beat a playable objective with a visible destination, a completion event and a safe return. Attach a recovery to each lost prop or missed crossing. Checkpoint at every join and every 6–8 active minutes inside longer beats. Keep each hands-off scene under 90 seconds.

**Quest state** Start a mission once, update the current beat, save the effect and only then expose the next objective. Optional outcomes are read at the affected scene. A later job changes future acknowledgements without rewinding a scene. Protect rewards with profile and quest IDs.

**Encounters** Checkpoint phase, cache and entry stock together. After a second failure display a tell and an environmental solution. Offer slower warnings after a third. Containment, evasion where authored and defeat satisfy the same obligation. A discarded practice copy never changes the campaign.

**Completion** Save proof, branch and onward travel as one transition. Re-enter from the opposite route. Restore halfway through each timed sequence, then die after its payoff. The journal, inventory and cast must agree on the last complete action.

**Timing review** Log active time, travel, dialogue skips, resource deficits and recovery separately for new and returning players. Exclude optional jobs, deaths, menus and credits. If a route is long, trim repeated travel first. Show a new choice on a four-minute return.

> **Review**  For every stage keep a baseline save with no optional jobs, a supported save, one interrupted checkpoint and an end-state roster. The checks below add mission-specific failure cases.

## Stage 1

**The wrong voice**

M01–M08  /  480 minutes. A familiar recording sends walkers toward the clinic. Follow it to a train that cannot hold everyone.

#### Production dependencies

**Narrative order** Preserve the first case, two PA endpoints and the wrong dinner count. Leave the seat offer unanswered or refuse it. Both paths reach the freight receipt.

**Level and prop handoff** Clinic entrance and field phone, pantry and freezer, linked attic feeds, coal chute, brake rig and K4 yard. Use the first 500 m drive to validate streaming before extending the rail line.

**Decisions and progression** POWER changes the present room, the M31 cache and the M33 drill. Grant training marks at M02, M04, M06 and M08.

**Route rehearsal** Map the M04 feed walk during the attic search. Its final leg alone takes about 18 minutes on foot. Begin M05 listening before the alley. Start the K2–J1–I2 cart only after M06.

#### What the next team receives

**World** West Road, Ration Row and Rail End. Train sheltered, parallel freight receipt, yard refuge, rising storm and a working cart.

**Optional effects in this act** No earlier job is required. Register S01–S06 and confirm each future callback remains pending.

**Review owners** Narrative checks when Lev learns each fact. Level design runs the travel test. Systems verifies state after a crash. QA replays the branch from the previous act save.

> **Review**  At K2 a tester can point to 48 seats, explain the 24 missing fares and find the route to L1. Repeat under both feeds with no casts or jobs.

### M01 and M02

#### M01   Take a number   /   45 min

**Route** I1 West Road clinic → I2 Sector 07 pad. R01

**Stage the scene** Stage the wrong recording before showing Lev’s badge. Keep a pharmacy-side path to the tray.

**A  /  10 min** Play the opening on West Road.

**B  /  10 min** Search intake by wristband number and free Inez through the linen hatch. Lift the wristband. R01 jumps into Lev’s palm and a distant tray buckles. Grant Knock.

**C  /  15 min** Cross to the helipad through the parked cars or the drainage dip. Use a horn to split a group as Inez carries the case.

**D  /  10 min** Wind the field phone and compare its voice with Lev’s badge. The same message is running on three lines.

**Outcome and recovery** Inez gives the pocket receiver and marks a dry cot. A blocked hatch opens from the pharmacy. A lost case turns up under the intake desk. Preserve the horn’s last crowd position.

**Test** Enter through the pharmacy, skip the scene and return through intake. Check exactly one receiver, R01 and base power.

#### M02   Dead air   /   55 min

**Route** I2 Sector 07 pad → I4 Line cottages. training mark

**Stage the scene** Make the second speaker audible from the ladder. Use Deni’s storm board to anchor the next search.

**A  /  10 min** Read the chalk weather board with line worker Deni. The line is dead but Lev feels it ring. Deni marks the meteorite’s path.

**B  /  15 min** Follow a grounded cable through gardens, raising it or crawling under three blind windows.

**C  /  20 min** Test two speakers while salvaging their route plates. Steer walkers away from a man on a ladder.

**D  /  10 min** Isolate the loop locally. The voice restarts from the ration hall.

**Outcome and recovery** Issue the two-channel patch lead. A failed diversion strands Deni on the roof until the player opens the adjoining attic. His repair lesson comes over radio either way.

**Test** Miss the diversion. Rescue Deni from the adjoining attic. Check the radio lesson, patch lead and open I4 fence.

### M03 and M04

#### M03   Someone else’s dinner   /   60 min

**Route** J1 Ration hall → J3 Cold store

**Stage the scene** Give the freezer a sight line to the glass and place a matching ledger copy in the till.

**A  /  15 min** Push a trolley across a gap in the market awnings.

**B  /  15 min** Haggle with Nara or sort three returned tins against their stamps.

**C  /  20 min** Use a noisy freezer to bait the first runner out of a glass corridor and get the ledger.

**D  /  10 min** Read the discrepancy over a hot meal. Seventy-two suppers, forty-eight seats.

**Outcome and recovery** Open the communal pantry and field cooking. If the glass breaks, the shutter becomes cover and the cool room becomes the exit. The ledger survives in the till.

**Test** Break the glass before baiting the runner. Reach the till and explain the 72-to-48 discrepancy.

#### M04   Half a street of light   /   65 min

**Route** J3 Cold store → J4 Transformer row → I3 Blue laundry. POWER · training mark

**Stage the scene** Show both affected windows at the choice. Save the live circuit and bind the other room to lanterns.

**A  /  10 min** Find the failed transformer from lit windows.

**B  /  20 min** Walk its line across a row of connected attics.

**C  /  20 min** Reconnect one feed and lead residents past the first breaker without waking the courtyard.

**D  /  15 min** Decide between clinic lights and market refrigeration. Walk back down through the chosen place.

**Outcome and recovery** Record POWER. Inez or Nara gives the first workshop key. A missed roof crossing drops Lev into a traversable laundry. No repeat climb required.

**Test** Miss the roof, climb from the laundry and change the feed. Reload and verify that exactly one room gets mains power.

### M05 and M06

#### M05   A bell with no rope   /   55 min

**Route** I3 Blue laundry → J2 Tin alley → K1 Ticket office. R02

**Stage the scene** Separate the loose gutter scrape from the answering taps. Keep the token independent of R02.

**A  /  10 min** Track two metallic taps from the laundry.

**B  /  15 min** Silence loose gutters to hear the real reply. The last gutter hides R02. Its scrape differs from Ana’s taps.

**C  /  20 min** Descend a coal chute, crossing an occupied service tunnel by timing blows on a pipe.

**D  /  10 min** Find a brass second-shift token wired onto the other end. Lev knows the stamped initials.

**Outcome and recovery** Grant the pipe striker. A hearing-independent vibration line shows both beats. If the tunnel fills, climb a fixed ladder to the ticket office. The first tap on return is now answered.

**Test** Leave the chip, fill the tunnel and use the ladder. Verify the token remains usable at M19.

#### M06   Uncoupled   /   70 min

**Route** K1 Ticket office → K2 Coach shed. training mark

**Stage the scene** Separate the physical brake releases from the tug fallback. Label the removed car sockets.

**A  /  15 min** Meet conductor Bo and locate the coach by wheel stencil.

**B  /  20 min** Traverse its windows from outside or crawl under a stationary carriage.

**C  /  20 min** Release two manual brakes as a brute rips open the baggage cage.

**D  /  15 min** Roll the coach into shelter and inspect the passenger racks.

**Outcome and recovery** Bo unlocks a short rail shuttle and the Breacher case. If the coach stalls, take the yard tug around the north loop. The empty sockets prove cars were removed deliberately.

**Test** Stall after the first brake. Recover by tug. Check that Bo opens one shuttle and one Breacher case.

### M07 and M08

#### M07   Blue pencil   /   60 min

**Route** K3 Baggage room → K4 Dispatch perch

**Stage the scene** Offer the same phone through impression, lunch chit or dropped punch. Let silence end Saye’s offer.

**A  /  15 min** Copy a duty roster by taking impressions of its carbon sheet.

**B  /  15 min** Compare it with 48 tags in a baggage room.

**C  /  20 min** Shadow a courier through the switchyard or trade him a forged lunch chit supplied by Bo.

**D  /  10 min** Call the signature on the tags. Saye answers and offers Lev a place on the train if he stops asking.

**Outcome and recovery** Take the switch key. A spotted courier bolts, dropping a route punch. Follow its shape to the same phone. Refuse the seat in Lev’s own words or let the dial tone do it.

**Test** Lose the courier, follow the shape and let the call expire. Keep a single switch key.

#### M08   Mind the gap   /   70 min

**Route** K4 Dispatch perch → K2 Coach shed. B01 · training mark

**Stage the scene** Set the Conductor’s two impact stops, carriage loop, safe crawl and brass cage in a 60 × 34 m yard.

**A  /  10 min** Walk Bo to the control perch.

**B  /  20 min** Set a route while avoiding moving wagons and a ringing service cage.

**C  /  25 min** Face the Conductor in B01.

**D  /  15 min** Pull the coach clear and compare the dispatch drum with the roster. A freight boat signed for the 24 missing fares.

**Outcome and recovery** The yard becomes a refuge and freight travel opens. Restore at the perch if caught between cars. Preserve lever positions. The storm board turns from dry to rising.

**Test** Save at the open carriage. Restore points and cage position. Contain B01 without a shot and find the freight receipt.

## Stage 2

**Second shift**

M09–M16  /  480 minutes. A boat signed for people it never moved. Use the hearing to restore the missing names.

#### Production dependencies

**Narrative order** Let the log prove Lev’s immunity at M10. Give Ana a private question at M14. Reserve the full roll of 24 for M16. Never reveal the uncut instruction here.

**Level and prop handoff** Four moorings, dry engine room, float dial, pontoon, impression drum, exchange spool, hotel hooks and auditorium. Confirm the S04 entrance before layering S07 and S13 assistance.

**Decisions and progression** NAMES controls the F4 wall, M36 staging and the hand copies at M38. The tray disclosure changes the pause before the roll call. Give marks at M10, M12, M14 and M16.

**Route rehearsal** After M12 open the raised bridge and cart extension. Use H3–G1 roofs and the service lift. At G2 introduce remote routing within a discovered pair. Preserve a laundry fallback at F1.

#### What the next team receives

**World** Reed Port, East Works, Crosswire and Civic Steps. Published or sealed roster, live exchange, service rifle and access plan.

**Optional effects in this act** M12 uses S07, M15 uses S04, M16 uses S13

**Review owners** Narrative checks when Lev learns each fact. Level design runs the travel test. Systems verifies state after a crash. QA replays the branch from the previous act save.

> **Review**  A muted run can identify Ana and the wrong manifest. Both hearing decisions open the quarry lead. Test no dock assistance, both S07 options and a damaged auditorium exit.

### M09 and M10

#### M09   No wake   /   55 min

**Route** K2 Coach shed → L1 Boathouse → L2 Ferry market

**Stage the scene** Establish one cargo owner and show a traversable market bypass around the net.

**A  /  10 min** Survey flooded rails with ferryman Ota.

**B  /  15 min** Push a skiff through a boathouse and learn how a wake carries.

**C  /  20 min** Cross reed channels, cutting a floating net or landing at a fish market to go around.

**D  /  10 min** Match the receipt to a boat now serving as a roof over a shelter.

**Outcome and recovery** Earn fixed mooring crossings. Beaching the boat returns the player to the nearest pier with its cargo. Faint lights move beneath the landing.

**Test** Beach with a loaded hold. Reload at the pier and confirm cargo once and the correct mooring.

#### M10   In the hold   /   60 min

**Route** L2 Ferry market → L3 Grounded boat. R03 · training mark

**Stage the scene** Let bubbles forecast the first breach. Separate the fever log, transfer proof and optional compass search.

**A  /  10 min** Talk a dock guard into opening the salvage cage or reach its skylight.

**B  /  20 min** Traverse the grounded boat from cabin to bilge, lifting a hatch for light.

**C  /  20 min** Identify the first waders by bubbles and salvage the sealed transfer book. Inez reads the first fever log. Only Lev stayed human on his intake sheet. A compass points to R03.

**D  /  10 min** Press its clean pages against the glass.

**Outcome and recovery** Reveal the boat never moved. Ota gives a line launcher for marked crossings. Being pulled under washes Lev into the dry engine room with a wound and a ladder back.

**Test** Fall into the bilge, miss R03 and climb the ladder. Read the log and later recover the chip from the skylight.

### M11 and M12

#### M11   Six feet of clearance   /   65 min

**Route** L3 Grounded boat → L4 Eel lock

**Stage the scene** Place all three high-water marks above the initial flood and keep a manual gauge by the stairs.

**A  /  15 min** Mark high water from three accessible posts.

**B  /  15 min** Choose the exposed lock wall or the eel racks to carry the float key.

**C  /  20 min** Turn a mechanical tide dial as waders climb through open sluices.

**D  /  15 min** Rescue a lock hand who confesses that the receipt arrived by truck.

**Outcome and recovery** Set the lock refuge and unlock low-water shortcuts. A broken float can be read manually from the stairs. The hand gives a stamped truck lamp to identify the convoy.

**Test** Break the float. Read the manual tide, release the worker and leave by the new low shortcut.

#### M12   The ferry stands still   /   60 min

**Route** L4 Eel lock → L2 Ferry market. B02 · S07 · training mark

**Stage the scene** Show both net handles, the white ring and three pontoon corners with ladders. Offer a net cut after raising it.

**A  /  10 min** Return at dusk across freshly exposed mud.

**B  /  15 min** Assemble a crossing from two floating sections, with a chain as the loud option.

**C  /  25 min** Clear B02, the Net Mother, from the pontoon throat.

**D  /  10 min** Raise a road bridge for the settlement and take a tow to East Works.

**Outcome and recovery** Save after the first mooring. If the chain snaps use the pontoon’s inspection walkway. The boat archive shows Saye’s transfer stamp a day before the flood.

**Test** Snap the chain after the first mooring. Restore at the right handle and finish B02 with the inspection walk.

### M13 and M14

#### M13   Paper mill   /   50 min

**Route** H1 Convoy gate → H2 Paper press. R04

**Stage the scene** Align the convoy lamp and press seal. Keep the negative independent of the R04 inspection drum.

**A  /  10 min** Locate the convoy by lamp socket.

**B  /  15 min** Follow a roll of spoiled passenger forms across a shuttered floor.

**C  /  15 min** Stop and restart press rollers to separate listeners from their flock. A crescent dent leads to R04 in the inspection drum.

**D  /  10 min** Feed a clean strip into the impression drum. The order originated at the civic hall.

**Outcome and recovery** Unlock carbon copies for evidence. A jammed press yields a readable negative on its pad. Supervisor Bela recognizes Ana’s countermark.

**Test** Jam the press before the clean strip. Recover proof from the pad and test the external wheel later.

#### M14   Call waiting   /   65 min

**Route** H3 Casting floor → G1 Exchange lift → G2 Phone bank. training mark

**Stage the scene** Set three distinct call signs and caption Ana’s answer. Keep a separate spool for a dropped line.

**A  /  15 min** Follow an overhead trunk cable between factory roofs.

**B  /  15 min** Trade access with operator Min or reroute a service lift.

**C  /  20 min** Patch three exchanges using call signs while dead phone banks ring in sequence.

**D  /  15 min** Hold a live call long enough for a woman to answer a private family question.

**Outcome and recovery** Grant remote routing between discovered PA pairs. The woman says, “Your birthday is on the wrong day again.” A dropped call resumes from a stored exchange spool. Lev finally knows Ana lives.

**Test** Cut the call after the family question. Resume on the last completed exchange and grant remote routing once.

### M15 and M16

#### M15   Forty-eight hooks   /   55 min

**Route** G2 Phone bank → F1 Shelter hotel → F2 Registry. S04

**Stage the scene** Number all 48 wall hooks and carry one extra tag. Give the receipt the same proof value as the crate.

**A  /  10 min** Enter a hotel converted into a shelter.

**B  /  15 min** Pair absent guests’ keys with their room ledgers.

**C  /  20 min** Take a crate of blank tags quietly down a dumbwaiter or openly through the dining room past frightened guards.

**D  /  10 min** Put a 49th tag on the wall in front of Saye.

**Outcome and recovery** Unlock the public seat board. If stopped at the dining room, surrender the crate and receive a signed confiscation receipt that proves the same point.

**Test** Trigger confiscation at dinner. Meet Saye with the receipt and check that the board unlocks once.

#### M16   Public hearing   /   70 min

**Route** F2 Registry → F4 Hearing hall. NAMES · B03 · S13 · training mark

**Stage the scene** Create three aisle loops, microphone stations and two curtain catches. Keep a seat occupancy check active.

**A  /  15 min** Set chairs to break long sight lines before the meeting.

**B  /  15 min** Read both manifests in a hall with a live induction loop.

**C  /  25 min** Contain B03, the Usher, when the loop calls the dead through the stalls.

**D  /  15 min** Hear Ana’s full roll of 24 over the restored wire. Choose to publish the names or seal them for now. Show the dented tray or put it away before the roll call.

**Outcome and recovery** Record NAMES. Secure a gallery access plan and the service rifle. Restart the hearing from the last witness, preserving every statement. The crowd responds with either handwritten signs or suspicious silence.

**Test** Tear the side passage, then contain B03. Hide the tray and still hear 24 names. Restore both publication choices.

## Stage 3

**The cut**

M17–M24  /  480 minutes. Reach Ana, recover the deleted clause and make the rising water legible before it blocks a route.

#### Production dependencies

**Narrative order** Withhold the receiver for the fan galleries. Make Lev use the token. Let Ana disagree with him. The recording must restore “after a second bell from the far end” before VOICE can be set.

**Level and prop handoff** Survey mirror, ballast cradle, pulse pump, supply slot, two lift decks, chair recorder, splice bench, high flood line and drained model town. Distinguish local pool water from the lake.

**Decisions and progression** At M20 relocate the 24 workers together. At M22 preserve a public admission or Ana’s private copy. Award the last four training marks at M18, M20, M22 and M24.

**Route rehearsal** Branch from the F4 survey trail to Kim before the E2 mirror. Leave the lower walk, roof ladder and dry kitchen open. Test the high hotel path with an eight-person group before final dressing.

#### What the next team receives

**World** Chalk Step, Crown Mine, Pine Line and Lake Vela. Workers upstairs, full message, spill warning, shore descent and independent cable clue.

**Optional effects in this act** M20 uses S15

**Review owners** Narrative checks when Lev learns each fact. Level design runs the travel test. Systems verifies state after a crash. QA replays the branch from the previous act save.

> **Review**  A complete no-cast route restores the receiver, leaves a playable return to the studio and exposes the cable supply. A broken balcony or a lost crate cannot erase proof.

### M17 and M18

#### M17   Chalk country   /   50 min

**Route** F4 Hearing hall → E1 Spoil camp → E2 Survey rim. R05

**Stage the scene** Stage Kim before the optional glint. Project the survey line at any time of day.

**A  /  10 min** Meet quarry surveyor Kim beneath the spoil heaps.

**B  /  15 min** Walk a sight line through a pine stand and set a mirror. Kim aligns the fall scars. A stray glint marks R05.

**C  /  15 min** Use the reflected beam to spot the old gallery trail past a field of sleepers.

**D  /  10 min** Trace boot chalk on the survey table. The trail ends high above a recent slide.

**Outcome and recovery** Gain the survey lens and a route to the quarry rim. If the sleepers wake, retreat up the scree using the anchored handrail. Rain reveals the same chalk beneath the ledge.

**Test** Wake the sleepers, take the handrail and find the chalk in rain without collecting R05.

#### M18   Everything goes down   /   65 min

**Route** E2 Survey rim → E3 White pit → E4 Sump shaft. training mark

**Stage the scene** Provide two landings, a weight scale and a usable ladder after cradle failure.

**A  /  15 min** Balance a descending rock cradle with filled baskets.

**B  /  15 min** Ride it over a shuttered pit, choosing an early catwalk or a deeper landing.

**C  /  20 min** Locate the emergency pump and direct three pulses of water past a nest.

**D  /  15 min** Mark the tunnel with return arrows and take a call from Ana.

**Outcome and recovery** Unlock a lift shortcut. A tipped cradle leaves a usable escape ladder. Ana instructs Lev to bring a hand line and leave his receiver behind when he enters.

**Test** Tip the cradle, save after pulse two and resume. Confirm the third pulse opens the dry shaft once.

### M19 and M20

#### M19   Leave it here   /   60 min

**Route** E4 Sump shaft → A1 Extractor stairs → A2 Gallery grille

**Stage the scene** Hand the receiver to Kim before fan noise masks speech. Place soup tins behind the stripe route.

**A  /  10 min** Hand the radio to Kim. The vibration stays with Lev. Ana still wants the token.

**B  /  20 min** Pick a way up the service galleries by airflow, touch and stripes.

**C  /  15 min** Move between two pairs of deafening extractor fans without stirring the ceiling roost.

**D  /  15 min** Stand at the grille with Ana, match the token halves and feed a dry line through.

**Outcome and recovery** Establish the first secure supply hatch. Losing the stripes reveals a trail of soup tins. The player sees all 24 at dinner as one group for the first time.

**Test** Ignore the stripes, approach by the slot and match the token. A power cannot replace Ana’s check.

#### M20   The empty harness   /   65 min

**Route** A2 Gallery grille → A3 Ridge shelter. B04 · S15 · training mark

**Stage the scene** Mark grit, chain sweeps and the empty cradle. Tie the manual brake to the counterweight position.

**A  /  10 min** Get a dead miner’s tool roll from the gallery niche.

**B  /  15 min** Rethread a freight lift from the service side.

**C  /  25 min** Survive B04, the Rigger, on the swinging lift.

**D  /  15 min** Lock a roof ladder open from above. Walk with Ana to the ridge muster shelter, where she refuses to board before her crew.

**Outcome and recovery** Move the workers to shelter under Ana’s care and restore the receiver. A missed lift lands in a safety net. The workers can now appear upstairs in subsequent scenes.

**Test** Fall into a net and contain B04 with no harness aid. Count 24 upstairs, zero at dinner and one returned receiver.

### M21 and M22

#### M21   Lunch for a ghost   /   50 min

**Route** A3 Ridge shelter → A4 Listening post → B1 Chair station. R06

**Stage the scene** Separate the caster chip from the chair weight that exposes the recorder. Provide a fixed sandbag.

**A  /  10 min** Carry a meal tray to Ana’s former listening post. A scrape under the empty chair marks R06.

**B  /  10 min** Rebuild its view of the valley with the survey lens.

**C  /  20 min** Follow an answering call through a cable station, using a toolbox on the empty chair to reveal a recorder.

**D  /  10 min** Listen to the lead-in of Lev’s original message.

**Outcome and recovery** Obtain the master spool. A dropped box can be replaced with a fixed sandbag. Ana asks why Lev stopped speaking after the word “clear.”

**Test** Lose the toolbox and skip R06. Recover the spool without revealing the missing words early.

#### M22   Room tone   /   70 min

**Route** B1 Chair station → B3 Radio studio. VOICE · training mark

**Stage the scene** Make the grease-pencil dates readable and stage an alternate splice station behind the booth.

**A  /  15 min** Escort archivist Sal to a soundproofed forest studio.

**B  /  20 min** Find three pieces of a cut tape in the trash carousel by date and grease pencil.

**C  /  20 min** Reassemble the phrase while watching a crowd through the double glass.

**D  /  15 min** Play it for Ana. Admit making the cut publicly or send only her a copy. Lev opens his scarred hand. He cannot take the words back.

**Outcome and recovery** Record VOICE. Give Sal a duplicate for preservation. If the glass breaks, finish at the remote editing booth with captions. The complete instruction is now visible on every route card.

**Test** Break the glass, splice with captions and reload after each VOICE choice. The uncut clause stays on the route card.

### M23 and M24

#### M23   The high-water mark   /   55 min

**Route** B4 Firebreak → C1 Resort gate → C2 Lake infirmary

**Stage the scene** Give both gauge shadows a matching elevation mark. Keep a dumbwaiter above the landing.

**A  /  10 min** Cross a forest firebreak behind an empty cable car.

**B  /  15 min** Read flood gauge shadows on a resort wall at two elevations.

**C  /  20 min** Determine which maintenance walkway will stay above the surge, then shift the lakeside infirmary’s supplies.

**D  /  10 min** Overlay the new flood line on the valley map.

**Outcome and recovery** Gain flood overlays and an emergency descent to the shore. If the lower path floods mid-carry, a dumbwaiter lifts the boxes. The railway has one safe departure window.

**Test** Flood the lower leg mid-carry. Verify one set of medicine arrives and the overlay points to the dry walk.

#### M24   A town underwater   /   65 min

**Route** C2 Lake infirmary → C3 Drowned hotel → C4 Cable landing. B05 · training mark

**Stage the scene** Number the four lanes, light each valve and keep one dry gutter. Release dividers to corral the trio.

**A  /  10 min** Enter the exposed upper floor of a submerged hotel.

**B  /  15 min** Retrieve emergency plans across rooms connected by broken balconies.

**C  /  25 min** Cross B05, the Bathers, inside the drained pool.

**D  /  15 min** Turn a drowned model town upright to reveal an independent cable supply and a link to the dam.

**Outcome and recovery** Issue descent gear for marked drops. The model has a relief duplicate on the wall. The storm board advances to spill warning. Ana asks for a way out for everybody.

**Test** Reverse valve order and contain B05. Use the relief copy. Only the pool drains as the external spill warning rises.

## Stage 4

**Two lists**

M25–M32  /  480 minutes. Keep the works running long enough to expose the duplicate tag and the true rail limit.

#### Production dependencies

**Narrative order** Rafi introduces the limits of the cable. Let the family see the duplicate seat before the council votes. Saye shows the stranded coach in person. Both authorities release the permit.

**Level and prop handoff** Load flags, basket and stairs, winding cage, two cooling bays, private phone, disputed tag, steam partitions, bedding cart, mail car and the washout vista.

**Decisions and progression** CREW controls the M32 brake. TAG selects a guide or exhibit in M30. CHAIR affects platform checks and the M39 interruption. Keep the rail permit independent of side jobs.

**Route rehearsal** Reuse H3–G1 to reach G4. Continue from G1 via the G3 witness path to F3. Time the full bedding route with two stops. J4 needs a cart turn before the overpass.

#### What the next team receives

**World** Spill Crown and the return through H, G, F, J and K. Coupling permit, trial record, 48 beds, timetable, known rail limit and cable alternative.

**Optional effects in this act** M27 uses S10, M28 uses S09, M29 uses S11, M30 uses S12 / S14, M31 uses S03, M32 uses S05 / S06

**Review owners** Narrative checks when Lev learns each fact. Level design runs the travel test. Systems verifies state after a crash. QA replays the branch from the previous act save.

> **Review**  Compare the trial with both brake types. Uncoupling must cost only the test wagon. Count 48 occupied resident places at muster, 24 workers at the ridge and no invented passenger seats.

### M25 and M26

#### M25   Thin blue line   /   60 min

**Route** C4 Cable landing → D1 Crest house → D2 Counterweight hall. R07

**Stage the scene** Contrast the slack flags with R07 and show both the remote gates and local wheel.

**A  /  15 min** Walk the crest with engineer Rafi and count pressure flags.

**B  /  15 min** Get below a line of swinging counterweights by moving on the slack stroke. A contrary flag marks R07. Lev cannot hold the cable up.

**C  /  20 min** Seal the bypass through a noisy local wheel or two remote gates.

**D  /  10 min** Test how long the backup bus can feed the railway.

**Outcome and recovery** Unlock crest travel. The sealed bypass protects the yard but draws sleepers out of the valve hall. A failed wheel breaks free and opens the lower controls.

**Test** Break the wheel, operate the lower controls and leave the flag intact for a later chip search.

#### M26   Borrowed current   /   55 min

**Route** D2 Counterweight hall → D3 Penstock stairs → H4 Coil store

**Stage the scene** Give basket and stair users the same meter. Link the changing row lights to the moving threat.

**A  /  10 min** Pull a portable meter off the old cable feed.

**B  /  15 min** Descend the penstock steps or ride an inspection basket.

**C  /  20 min** Track a voltage drop by alternating rows of warehouse lights while a moving shadow follows the lit side.

**D  /  10 min** Meet Bela at the stolen winding.

**Outcome and recovery** Secure a temporary railway feed. Falling behind the shadow triggers a short running fight. Bela wants the clinic’s battery reserved if the cable is ever run.

**Test** Lose the Shadow, recover on foot and find Bela without duplicating the portable meter or rail feed.

### M27 and M28

#### M27   Work to rule   /   65 min

**Route** H4 Coil store → H2 Paper press → H3 Casting floor. CREW · S10

**Stage the scene** Make the cold conveyor and heat islands meet at a shielded rally point. Show the brake tradeoff before choosing.

**A  /  15 min** Hear opposing repair crews over a shared meal.

**B  /  15 min** Match timecards to a blocked tool cage and find who walked off shift.

**C  /  20 min** Lead the missing crew home across furnace islands with smoke or a cold conveyor.

**D  /  15 min** Assign them to a quiet hand brake or a powered switch.

**Outcome and recovery** Record CREW. Gain access to the foundry office. A worker who panics waits behind a marked heat shield. Recover them there or send the safe signal from the exit.

**Test** Split the crew and signal from the exit. Log the chosen brake once and verify matching fittings in M32.

#### M28   Pouring floor   /   60 min

**Route** H3 Casting floor → H1 Convoy gate. B06 · S09

**Stage the scene** Keep both quench valves accessible after the crane moves. Put a catch rail below the coupling.

**A  /  10 min** Lock out the crane and find the replacement rail coupling.

**B  /  15 min** Roll it across a casting pit, taking cover whenever a chain moves.

**C  /  25 min** Beat B06, the Apron, using the foundry’s two cooling bays.

**D  /  10 min** Deliver the coupling to the freight lift and follow a stolen call sign to the exchange.

**Outcome and recovery** The hot shop becomes traversable and the coil carbine case opens. A dropped coupling rolls to the nearest catch rail. The last movement of the crane reveals Saye’s private telephone.

**Test** Drop the coupling, refill coolant and contain B06 using the other bay. Check one case and the revealed phone.

### M29 and M30

#### M29   Party line   /   55 min

**Route** H1 Convoy gate → G4 Relay tenement → G3 Balcony flats. TAG · S11 · R08

**Stage the scene** Give the duplicate tag to a family or retain it for the hearing. Protect the G4 search after the call.

**A  /  10 min** Pick out a second voice on a supervised call.

**B  /  20 min** Cross occupied balconies to find a spare receiver without breaking the line. A loose insulator hides R08. Resonance cannot recover speech.

**C  /  15 min** Play the intercepted order to a family offered the same seat as another.

**D  /  10 min** Decide whether to give them the original tag or leave it as evidence.

**Outcome and recovery** The family sends a delegate either way. Giving the tag earns a guide through M30. Keeping it puts a document on the hearing table. A cut line leaves a carbon order in the receiver.

**Test** Sever the wire and retrieve the carbon order. Confirm the delegate appears in both branches.

#### M30   The long table   /   65 min

**Route** G3 Balcony flats → G1 Exchange lift → F3 Public baths. CHAIR · S12 · S14

**Stage the scene** Block the dry meeting room with folding walls. Leave a clear path from the lamp to the delivery hatch.

**A  /  15 min** Bring a council together in the municipal baths.

**B  /  15 min** Find a dry meeting space by clearing steam and moving folding walls.

**C  /  20 min** Take testimony, including the double-booked seat, while watching a silent alarm lamp.

**D  /  15 min** Let Saye retain command under observation or hand the seal to the council.

**Outcome and recovery** Record CHAIR. Both authorities release the coupling permit. An ignored alarm costs the easiest exit. The bath’s old delivery hatch stays open to the street.

**Test** Ignore the alarm. Use the hatch and verify both authorities issue exactly one permit with different platform checks.

### M31 and M32

#### M31   What we can carry   /   55 min

**Route** F3 Public baths → J4 Transformer row → K3 Baggage room. S03

**Stage the scene** Fit one flag at each stop and a marked fallback outside baggage. Treat the decoy as a separate movable cart.

**A  /  10 min** Pair vulnerable passengers with volunteer guides.

**B  /  15 min** Choose a route for the bedding cart through shops or past a line of stalled buses.

**C  /  20 min** Stop twice to scout a crossing, signal the group and pull its decoy cart clear.

**D  /  10 min** Number 48 beds at the rail shelter.

**Outcome and recovery** Set the residents’ muster point. Separated groups fall back to the last green flag. A volunteer who has to turn back sends the cart on with Lev.

**Test** Separate the lead group after flag one. Rejoin without teleporting through the buses. Verify exactly 48 bed numbers.

#### M32   Do not lean out   /   65 min

**Route** K3 Baggage room → K1 Ticket office → K4 Dispatch perch. B07 · S05 · S06

**Stage the scene** Keep the mail car clear, mark the tightening cable and expose the freight hook at slack.

**A  /  10 min** Inspect Bo’s coupling under a stationary train.

**B  /  15 min** Ride a slow empty trial run and identify the sound following the wheels.

**C  /  25 min** Survive B07, the Coupled, on the return leg.

**D  /  15 min** Set the departure clock. Saye demonstrates that the second coach is physically stranded beyond the washout.

**Outcome and recovery** Earn the final timetable and unrestricted safe-stop travel. If a railcar is overrun the team uncouples the test wagon, leaving the passenger coach intact. Show two winter plans and the cable alternative.

**Test** Test both CREW brakes with no side aid. Catch both bodies in B07 and verify the passenger coach survives uncoupling.

## Stage 5

**Roll call**

M33–M40  /  480 minutes. Take the wrong voice off the air and let the passenger list determine the final tasks.

#### Production dependencies

**Narrative order** Keep both winter plans visible through M38. Show the cost of cable power before confirming. Keep the last deliberate tap human even with every Resonance upgrade.

**Level and prop handoff** Lantern and stretcher, bypass snags, ridge bed alcoves, three horns, high walk, ballast rig, forecast board, gantry controls, striker, semaphore, tags and three clinic dressings.

**Decisions and progression** STEWARD changes the winter layout if residents stay. SCOUT sets the order of escort groups. Track M38 return, M39 commitment and M40 departure as different operations.

**Route rehearsal** Do the M33 rail travel before picking up the casualty. Resolve M35 via B1. Prototype a visible crest-to-yard convoy for M40. A direct walk alone would take 24 minutes against a ten-minute beat.

#### What the next team receives

**World** The whole valley, from the blackout to the clinic return. Confirmed roster, playable aftermath, protected return, album and post-credit modes.

**Optional effects in this act** M33 uses S01 / S02, M34 uses S16 / S18, M35 uses S19 / S20, M36 uses S08 / S17 / S21, M37 uses S22, M39 uses S23 / S24

**Review owners** Narrative checks when Lev learns each fact. Level design runs the travel test. Systems verifies state after a crash. QA replays the branch from the previous act save.

> **Review**  Interrupt the cable between loads two and three. Reload into the chosen outcome with the correct people and power. Repeat both ordinary endings from the protected copy and preserve all album entries.

### M33 and M34

#### M33   The dark rehearsal   /   55 min

**Route** K4 Dispatch perch → J2 Tin alley → I2 Sector 07 pad. S01 · S02

**Stage the scene** Light a low lantern line visible below stretcher height. Separate the rail arrival from the loaded crossing.

**A  /  10 min** Return by rail with an empty stretcher.

**B  /  15 min** Switch off the neighborhood PA and find a way through by lantern marks alone.

**C  /  20 min** Carry a volunteer playing a casualty from the ration shop to the helipad.

**D  /  10 min** Let Inez show which bandages will spoil if the clinic loses power.

**Outcome and recovery** Grant a hooded lamp. If the drill fails, replay only the failed crossing. The volunteer’s notes are available as a map overlay for the final transfer.

**Test** Fail the second crossing. Retry it alone. Test lit and unlit clinic approaches and retain the casualty notes.

#### M34   A place for winter   /   65 min

**Route** I2 Sector 07 pad → E1 Spoil camp → A3 Ridge shelter. STEWARD · S16 · S18

**Stage the scene** Mark three bypass snags, alternate crate grades and the heat outlet that attracts a patrol.

**A  /  15 min** Walk the new evacuation bypass, cutting three snags.

**B  /  15 min** Fill bed alcoves under the ridge with crates from the quarry lift.

**C  /  20 min** Divert a patrol around the shelter’s heat outlet, then check the fresh-air flaps from outside.

**D  /  15 min** Sit down with Ana and decide who will be foreperson if people stay.

**Outcome and recovery** Grant the ridge store. An exposed shelter gets a second perimeter of noise traps. Ana leads if the workers remain. Otherwise the selected resident steward, Nara or Inez, supervises as a member of the rear guard.

**Test** Lose the outside perimeter and complete both repairs. Put the selected steward on the resident plan only.

### M35 and M36

#### M35   A sound check   /   60 min

**Route** A4 Listening post → B2 Lookout → B4 Firebreak. S19 · S20 · R09

**Stage the scene** Separate the false signals, allow lower controls and preserve a sight line from the shed ramp to the burned pine.

**A  /  10 min** Test the lookout’s echo.

**B  /  20 min** Traverse the telephone forest following the gap between two false signals.

**C  /  20 min** Point three horns at the empty limestone bowl and watch the dead move out of the rail corridor. A broken shadow points to R09 in a burned pine.

**D  /  10 min** Discover the original all-clear is overriding every remote switch.

**Outcome and recovery** Earn one coordinated district diversion for M39. A misplaced horn can be turned from below. Mark the safe edge of the bowl for the next group.

**Test** Misdirect a horn and correct it from below. Confirm one coordinated diversion plus the automatic override.

#### M36   In single file   /   60 min

**Route** B4 Firebreak → C1 Resort gate → C3 Drowned hotel. SCOUT · S08 · S17 · S21

**Stage the scene** Assign stable group IDs before the first eight enter. Show sheets or kitchen wayfinding from both junctions.

**A  /  15 min** Choose which worker team scouts and which stays with the injured.

**B  /  15 min** Walk a line of eight through the high hotel using bed sheets as a visual guide.

**C  /  20 min** Send the next two groups on parallel walkways while holding a junction or diverting pursuit into the empty kitchen.

**D  /  10 min** Count everyone into the cable staging room.

**Outcome and recovery** Save the route of each group. A cut-off team uses a service landing and waits for an all-clear. Ana returns the token, now punched with a fresh hole.

**Test** Strand group two on the service landing and reload. Count eight per group, 24 unique arrivals and one token.

### M37 and M38

#### M37   The other shore   /   50 min

**Route** C3 Drowned hotel → C4 Cable landing → D1 Crest house. S22

**Stage the scene** Keep drums and passengers on different controls. Expose the certificate board and manual descent together.

**A  /  10 min** Take Rafi to the upper cable landing.

**B  /  15 min** Walk a ballast test using water drums and catch a slipping test car.

**C  /  15 min** Set a manual fallback descent toward the train or the ridge.

**D  /  10 min** Review brake, witness and return-line certificates. Show exactly where any missing ones can still be earned.

**Outcome and recovery** Open transfers between the rail, ridge and cable staging points. The empty test car is always safe to retrieve. A failed test earns a spare drum and a shorter repeat.

**Test** Slip the test car at zero certificates. Recover the spare, inspect missing sources and return to the ridge.

#### M38   Last requests   /   60 min

**Route** D1 Crest house → D3 Penstock stairs → D4 Master relay

**Stage the scene** Separate Print, Review and Proceed. Preview missed fragments, route consequences and minimum equipment.

**A  /  10 min** Meet the elected authority.

**B  /  15 min** Walk the valve hall to isolate public and service lines.

**C  /  20 min** Play a final answer from each group and set the speaker order using the completed map.

**D  /  15 min** Print the muster plan, inspect the consequences and choose when to proceed. List missed fragments and preview the final loadout before confirming.

**Outcome and recovery** Write a permanent return save only after confirmation. Allow indefinite free travel before it. At commitment freeze side outcomes, issue a minimum field kit and put both escorts on standby. No departure has yet been chosen.

**Test** Interrupt the protected write. Keep free travel and the prior readable save. Retry without choosing an ending.

### M39 and M40

#### M39   The voice of Karst   /   75 min

**Route** D4 Master relay → D2 Counterweight hall → D1 Crest house. B08 · S23 · S24

**Stage the scene** Show the active cone, falling needle, gate warnings and alternate high walk. Use the hand lever after carrying the tape.

**A  /  15 min** Enter the relay under the crest and find the master playing on a mechanical loop.

**B  /  15 min** Interrupt it at a pause, drawing the crowd into the empty bowl.

**C  /  30 min** Fight B08, the Choir, from the gantries to the bell platform. Use powers on loose pursuers or take the high walkway. Only the team can signal.

**D  /  15 min** Disconnect Lev’s voice by hand. Ana rings from the far end. The train signal finally clears.

**Outcome and recovery** Commit the quiet valley and start escorted travel back to the platforms. If the bell line is lost use the visible semaphore. Restore boss phase, prior commitments and the party’s actual stock together.

**Test** Miss a gate, lose the bell line and switch to semaphore. Restore the same stock and gate progress. No power ends B08.

#### M40   Count them out   /   55 min

**Route** D1 Crest house → K2 Coach shed → I1 West Road clinic

**Stage the scene** Build a staffed ride, visible roster and separate confirmation. Preserve the selected errand and manual cup interaction.

**A  /  10 min** Travel with the escort and read the chalkboard.

**B  /  15 min** Confirm a departure, then route the two groups to train and ridge or operate the cable in three loads by radio.

**C  /  15 min** Carry out the selected departure’s personal errand.

**D  /  15 min** Return to the clinic for the final playable minute, its changed rooms and acknowledgements. Leave the sliver quiet. Tap the cup by hand and wait for a living reply.

**Outcome and recovery** No surprise attack after confirmation. An accessible hold or a single press seals the doors. Resume from the chosen branch if interrupted. Save the ending separately from M38.

**Test** Quit after boarding. Resume the chosen branch, account for 72 unique destinations and append one ending without modifying M38.
