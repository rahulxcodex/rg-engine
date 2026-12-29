# D · Spill Crown

[Valley index](README.md) · [Phase 11 district sheet](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/blender/renders/phase11_map/district_sheets/D_SpillCrown.png) · Refuge **D1** · 3.15 km² target reach

Show the empty basin and inhabited road from opposite sides of three gantries. Stack the crest office, counterweights and penstock, then join the dry trench to the master relay.

Close the plunge basin and steep dam faces. Link protected gantry landings to the control rooms with lit maintenance paths.

White concrete arcs over a black basin. Warning lamps reflect in spray. Face D4 across moving grid gates. Connect the crest office above D2 to the penstock below. Three gantries converge on the final bell. M39 stills the lamps for the first time. A mass beyond the road obeys the PA.

Place a separate eight-lamp arrival hut beyond the skyline. Keep its return bell independent of the PA. M38 previews the decision. M39 cuts the loop. Keep all departures reversible until M40B.

## Landmark layout

East and north in metres from valley southwest. Walk D1 → D2 → D3 → D4 → D1. Earn D1 ↔ D3 after solving the route. Keep a dry cot behind the refuge threshold.

| Site | E, N · cell | Entry | Action and find | Shell and dressing |
| --- | --- | --- | --- | --- |
| D1 · Crest house | 6330, 5320 · X25Y21 | Footbridge or ridge path | Signal the departure / Plate | BLDG_D1_Crest_house · Frame far ridge in square window. Eight test drums in two fours. Hang separate brass return bell over platform. |
| D2 · Counterweight hall | 7140, 5650 · X28Y22 | Gallery or catwalk | Lock a moving arm / Scrap | BLDG_D2_Counterweight_hall · Expose weight runway behind mesh, keep inspection flags legible from both levels. Pin housing opens at rest. |
| D3 · Penstock stairs | 7610, 4420 · X30Y17 | Stairs or basket | Measure the load / Cell | BLDG_D3_Penstock_stairs · One hollow tread above a brass plaque, basket with folding lip. Dry bypass under overhead pressure pipes. |
| D4 · Master relay | 6620, 4650 · X26Y18 | Valve arch or dry trench | Stop Lev’s voice / Patch record | BLDG_D4_Master_relay · Fan three grated lanes around a relay cabinet. One thick lead reaches a hand-height patch bay. Leave room for Choir. |

**D5** (7420, 4420) · D3 west 190 m · Gauge shed / black float / spare battery / trench. Keep a rear gap and one salvage cabinet.

Pressure flags, inspection arm, power bus, crank, cylinder, needle, moving gates, two shutters, loose tape, physical striker and semaphore.

D1 drums, D3 model, D4 moving shutters.

## Connections

| Opens | Crossing | Gate | Return condition |
| --- | --- | --- | --- |
| M25 | C4-D1 | Crest bridge | Set a drum layby and a safe turn for the return crew. |
| M26 | D3-H4 | Penstock | Match stairs and basket landings. Preserve a lit service stair. |

## Infected and sound

Use `amb_dam_crest` outdoors. Fade at thresholds. Place the PA control at D1, facing the next numbered horn at D2. Keep other horns isolated until patched. Attach the cues below to their visible sources. See [audio register](Audio.csv) for voice and variant IDs.

Proposed first encounters. Pre-place each group in the named approach. The beat activates behavior once. Leave cleared routes empty until visible migration. Reserve boss space and keep refuge interiors safe.

| Site | Beat | Group | Points | Cue | Approach, trigger and bypass |
| --- | --- | --- | --- | --- | --- |
| D1 | M25A | 4 Walker | 4 | flag | Outer crest → rattling pressure flags. Use drum layby with Rafi. Keep the muster board and return lane sterile. |
| D2 | M25C | 2 Listener, 1 Walker | 5 | valve | Lower bypass → noisy wheel. Work remote controls from the fixed landing. Reserve high path for the fragment return. |
| D3 | M26B | 1 Listener, 3 Walker | 5 | basket | Service stair foot → inspection basket on landing. Throw to the lower trench and walk behind the rail. Hold new types until H4. |
| D4 | M39B | 10 Walker, 2 Runner | 14 | relay | Stage three groups of four at live horn, distant crowd behind shutters. Pause → bowl → gantries. Transfer this rank through B08 and leave evacuation road empty. |

### B08 · The Choir · M39 · D4 to D1

`p5_boss_b08_choir.glb` · `b08_1` through `b08_3` · Main route. Save before each phase.

The final boss is the PA network and the crowd it keeps collecting. The “voice” is Lev. Show three connected gantries with an empty basin on one side and the evacuation road on the other. Killing the first rank cannot end this fight.

1 · Identify the live horn by a vibrating cone and alternating white bars. Cut its local feed when the red needle falls. 2 · Direct three groups of four across moving gates. A warning lamp and chain tension precede a reversal by two seconds. Use the M35 diversion or the manual striker. S23 marks the correct side. 3 · Support the bell team, use S24’s result or handle the interruption, then carry the loose tape past two closing shutters. Reach for the stop lever during an audible gap.

Missed timing reopens the last loop and never resets prior gates. A high walkway remains viable without ammo. Finally the tape winds down with Lev’s recorded breath still audible. There is no victory fanfare. Wait for Ana’s two taps.

## Mission staging

Pins show where the action resolves. Follow the full route between pins. Preserve travel dialogue and resume interrupted speech only when safe.

### M25 · Thin blue line · C4–D1–D2

| Beat | Pin | Action |
| --- | --- | --- |
| M25A | D1 | Walk the crest with engineer Rafi and count pressure flags. |
| M25B | D2 | Get below a line of swinging counterweights by moving on the slack stroke. A contrary flag marks R07. Lev cannot hold the cable up. |
| M25C | D2 | Seal the bypass through a noisy local wheel or two remote gates. |
| M25D | D2 | Test how long the backup bus can feed the railway. |

### M26 · Borrowed current · D2–D3–H4

| Beat | Pin | Action |
| --- | --- | --- |
| M26A | D2 | Pull a portable meter off the old cable feed. |
| M26B | D3 | Descend the penstock steps or ride an inspection basket. |

### M37 · The other shore · C3–C4–D1

| Beat | Pin | Action |
| --- | --- | --- |
| M37D | D1 | Review brake, witness and return-line certificates. Show exactly where any missing ones can still be earned. |

### M38 · Last requests · D1–D3–D4

| Beat | Pin | Action |
| --- | --- | --- |
| M38A | D1 | Meet the elected authority. |
| M38B | D3 | Walk the valve hall to isolate public and service lines. |
| M38C | D4 | Play a final answer from each group and set the speaker order using the completed map. |
| M38D | D4 | Print the muster plan, inspect the consequences and choose when to proceed. List missed fragments and preview the final loadout before confirming. |

### M39 · The voice of Karst · D4–D2–D1

| Beat | Pin | Action |
| --- | --- | --- |
| M39A | D4 | Enter the relay under the crest and find the master playing on a mechanical loop. |
| M39B | D4 | Interrupt it at a pause, drawing the crowd into the empty bowl. |
| M39C | D2 | Fight B08, the Choir, from the gantries to the bell platform. Use powers on loose pursuers or take the high walkway. Only the team can signal. |
| M39D | D1 | Disconnect Lev’s voice by hand. Ana rings from the far end. The train signal finally clears. |

### M40 · Count them out · D1–K2–I1

Transfer or branch visit. Confirm the departure and return the cup.

Use the [departure matrix](README.md#departures) for branch-specific errands.

D1-K2 · Stage a supervised physical convoy from the crest via D3-H4 and the freight network to K2. Keep the group visible on board. Walking needs at least 24.3 min against a 10-minute beat. Time a continuous ride, with no escort skip.

## Side stories and discoveries

### S23 · The red stripe · Mira · D1–D3 after M25

**Field scene** · Follow a faded emergency stripe, clean three windows and signal back across the spillway.

**New prop and staging pass.** Reveal a red stripe in three wipe masks. Each clean pane frames a little more of the far gate. Place lookout silhouettes or reflective tape on the chosen side.

**A** · Station observers. They call the Choir’s next approach.

**B** · Leave a reflective trail. It marks a dry retreat between pulses.

### S24 · The spare voice · Inez · D2–D4 after M26

**Field scene** · Collect a discarded speech cylinder, repair the crank and record a spoken warning with the clinic.

**New prop and staging pass.** Give the cylinder a deep scratch, the crank a missing wooden grip and the horn a separate shutter. Blank air still turns the reel. Show the warning crew waiting or the interrupt lamp dying.

**A** · Use the warning. A frightened team waits outside the bell lane.

**B** · Record blank air. Saye cannot interrupt the final override.

**R07 · M25 · D2 · Counterweight hall**
One flag rises against the stroke. Lock the inspection arm at slack and open the flag housing. Use the fixed landing above the bypass. Reward · 1 facet.

**Features** · B08 The Choir at D4 (M39)  /  R07 at D2 (M25)

**Secret** · D3 · A dry note. One stair rings hollow underfoot. Read the underside plate from the basket and open its matching inspection door. Unlock the old dam model for the journal.

**Local joke** · D1 · Count eight test drums twice without moving them. Rafi writes “still eight” on the test board.

## Residential addresses

Approximate centers from atlas offsets. Reconcile with [script differences](Home-check.csv) before laying foundations.

| ID and resident | From threshold | E, N | Kit | Clue and action |
| --- | --- | --- | --- | --- |
| D01 · Pressure reader | D1 · 90 m southwest | 6266, 5256 | Keeper cabin · Authored | A wall of colored string connects the windows to meter sketches. Follow one to a blind corner that overlooks the lower floodgate. |
| D02 · Basket operator | D3 · 140 m east | 7750, 4420 | Keeper cabin · Adapted | The coat hook carries a homemade rope seat. Lower supplies through the kitchen floor instead of using the stairs. |
| D03 · Night announcer | D4 · 110 m south | 6620, 4540 | Keeper cabin · Adapted | A breakfast plate sits under a stopped clock. Wind it for a ten-second mechanical diversion. |
| D04 · Gate mechanic | D2 · 180 m west | 6960, 5650 | Keeper cabin · Adapted | Old valve wheels make a circular table. Unclip a spare handle to open the pantry shutter. |
| D05 · Window washer | D3 · 130 m north | 7610, 4550 | Keeper cabin · Damaged | A bent scaffold crosses a broken balcony. Pin it to the sill and use the outside return path. |
| D06 · Rescue diver | D1 · 160 m southeast | 6443, 5207 | Keeper cabin · Damaged | A cracked brass mask reflects the room upside down. Use it to inspect a blind stair without leaning over. |

## Equipment and transport

First placement or example stock. Preserve the signature finds above. Put supplies in matching storage, fittings at benches and protected gear at handoff points.

| Item | Place | Access |
| --- | --- | --- |
| IC36 · brace | D3 | local search |

Complete the eight searchable vehicles at roadside pullouts. Count named vehicles of matching type above once. Keep drivable vehicles separate. Use stripped hatchback variants for both cars.

D1 delivery van · D2 car A · D3 car B · D4 taxi · D1 ambulance · D2 flatbed truck · D3 salvage truck · D4 maintenance jeep.

## Return and acceptance

M25 seals the bypass. M26 powers rail. M38 prints the muster plan. M39 stills the lamps and cuts the automatic voice. Keep the high path open.

Proposed shortcut    /    Crest office stair to basket landing     •     Local event    /    Cold front

**NAMES · M16** · Publish. A public memorial appears at F4. A crowd asks to escort workers at M36. / Seal. A quiet M36 staging room. Hand copies to families inside M38.

**CHAIR · M30** · Keep Saye. Faster platform check. A personal order intrudes during M39 unless S24 supplies silence. / Council. Three initialed departure cards. A recorded Saye objection can still interrupt once.

Break the local wheel, use lower controls and miss a reversal. Restore only that loop, carry the tape and stop it manually. Verify footsteps and speech survive PA silence.
