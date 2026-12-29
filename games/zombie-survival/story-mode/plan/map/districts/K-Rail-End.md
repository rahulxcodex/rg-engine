# K · Rail End

[Valley index](README.md) · [Phase 11 district sheet](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/blender/renders/phase11_map/district_sheets/K_RailEnd.png) · Refuge **K2** · 3.70 km² target reach

Place the dispatch perch above parallel tracks, a diagonal bridge and a short underpass. Keep reversing lights visible while crouched. Separate the moving siding from the boarding queue.

Reserve the washout and rail cut. Put shelters and switch refuges along the remaining embankment and maintenance sidings.

Galvanized sheds, red baggage, black wheel grease. Parallel tracks, diagonal passenger bridge, short underpass. Hold a clear yard sight line from K4 with warning lights above every moving route. The coach moves in M08. The return run opens a freight platform. Rail noise masks fast steps.

M32 powered brake adds a second pair of Runners from the empty siding. Manual brake uses two locks. Preserve the trial train as a separate state of the same coach.

## Landmark layout

East and north in metres from valley southwest. Walk K1 → K2 → K3 → K4 → K1. Earn K1 ↔ K3 after solving the route. Keep a dry cot behind the refuge threshold.

| Site | E, N · cell | Entry | Action and find | Shell and dressing |
| --- | --- | --- | --- | --- |
| K1 · Ticket office | 4300, 680 · X17Y02 | Chute or street | Unlock the window / Flare | BLDG_K1_Ticket_office · Hinged ticket pane faces two approach lanes. Place card punch on tether. Hide coal chute behind schedule board. |
| K2 · Coach shed | 4890, 1190 · X19Y04 | Apron or undercarriage | Release a brake / Ammo | BLDG_K2_Coach_shed · Mark 48 coach seats as six bays of eight. Brake car sight window looks into occupied mechanism space. |
| K3 · Baggage room | 5220, 1660 · X20Y06 | Carousel or back alley | Copy the roster / Pack | BLDG_K3_Baggage_room · Carousel bends around a copy desk. Dotted spur switch and a low lost-property drawer beneath red suitcase. |
| K4 · Dispatch perch | 5630, 940 · X22Y03 | Tracks or bridge | Set the points / Stun | BLDG_K4_Dispatch_perch · Elevate sight booth over both points. Twin striped stops, crawl gap, opposite signal levers and rehearsal board. |

**K5** (4890, 1050) · K2 south 140 m · Signal hut / crossed boards / smoke / bridge. Keep a rear gap and one salvage cabinet.

Coach with 48 numbered seats, punched tickets, rail tug, signals, route drum, brake car and a stranded second coach beyond the washout.

K3 five-state stamp, K4 dotted dial.

## Connections

| Opens | Crossing | Gate | Return condition |
| --- | --- | --- | --- |
| M05 | J2-K1 | Coal passage | Show the ladder above the flood line if the tunnel fills. |
| M08 | K2-L1 | Freight gate | Open a siding to the landing. Keep L1 beyond the Phase 1 test boundary until Phase 2. |
| M31 | J4-K3 | Cart overpass | Reserve the second turn and regroup point outside baggage. |
| M32 | G2-K2 | Exchange freight link | Link safe stops when the trial resolves. Resume at the last complete stop. |

## Infected and sound

Use `amb_ration_rail_yard` outdoors. Fade at thresholds. Place the PA control at K2, facing the next numbered horn at K3. Keep other horns isolated until patched. Attach the cues below to their visible sources. See [audio register](Audio.csv) for voice and variant IDs.

Proposed first encounters. Pre-place each group in the named approach. The beat activates behavior once. Leave cleared routes empty until visible migration. Reserve boss space and keep refuge interiors safe.

| Site | Beat | Group | Points | Cue | Approach, trigger and bypass |
| --- | --- | --- | --- | --- | --- |
| K1 | M06A | 1 Runner, 3 Walker | 5 | stamp | Ticket grille → stencil queue on dropped punch. Enter via staff side. Close this lane during the M32 trial. |
| K2 | M06C | 1 Brute, 1 Walker | 5 | brake_hand | Brute behind baggage cage, Walker by the second brake. Crawl below the stationary coach. Seal yard from cot before opening transfers. |
| K3 | M07C | 1 Runner, 4 Walker | 6 | seat | Tag racks → courier lane when glass breaks. Follow the carbon shelf or trade at the side hatch. Leave bed delivery clear in M31. |
| K4 | M08B | 2 Walker | 2 | points | Far platform → open carriage in B01 phase two. Hold this pair behind the barrier until then. Reserve the underpass for escape. |

### B01 · The Conductor · M08 · K4

`p5_boss_b01_conductor.glb` · `b01_1` through `b01_3` · Main route. Save before each phase.

A brass punch clicks from a luggage cage before you see the former inspector. Place a train down the center of a 60 × 34 m yard, two service platforms, a refuge under the control booth and visible reversing lights at either end.

1 · A 1.6 s lantern swing telegraphs a straight charge. Lure it into a striped baggage stop to dislodge the first shoulder plate. 2 · Open a carriage door to cut a loop as a pair of walkers crosses the far platform. Use the lever opposite the lit lamp. 3 · Bait a second impact and shut the cage or hit the exposed harness for 240 total damage.

Mismatched points ring a warning before motion. An under-platform crawl is always safe from moving cars. Save at the open carriage. Reward the route punch, the yard refuge and a view of the false freight receipt.

### B07 · The Coupled · M32 · K1

`p5_boss_b07_coupled.glb` · `b07_1` through `b07_3` · Main route. Save before each phase.

Two infected connected by a safety cable straddle a moving test wagon. 1 · Stay on one side of the painted centerline during a 1.2 s tightening gesture. 2 · Cross through the mail car while slack, then work the brake chosen in M27. S05 and S06 change car access and warnings. 3 · Catch the cable in a freight hook and isolate both bodies, or deal 140 damage to each shackle.

A push toward the edge catches Lev on a handrail. Use a single input to climb back. The safe route is always visible through the carriage windows. Reward the full transfer timetable and the train limit revealed beyond the washed-out bridge.

## Mission staging

Pins show where the action resolves. Follow the full route between pins. Preserve travel dialogue and resume interrupted speech only when safe.

### M05 · A bell with no rope · I3–J2–K1

| Beat | Pin | Action |
| --- | --- | --- |
| M05D | K1 | Find a brass second-shift token wired onto the other end. Lev knows the stamped initials. |

### M06 · Uncoupled · K1–K2

| Beat | Pin | Action |
| --- | --- | --- |
| M06A | K1 | Meet conductor Bo and locate the coach by wheel stencil. |
| M06B | K2 | Traverse its windows from outside or crawl under a stationary carriage. |
| M06C | K2 | Release two manual brakes as a brute rips open the baggage cage. |
| M06D | K2 | Roll the coach into shelter and inspect the passenger racks. |

### M07 · Blue pencil · K3–K4

| Beat | Pin | Action |
| --- | --- | --- |
| M07A | K3 | Copy a duty roster by taking impressions of its carbon sheet. |
| M07B | K3 | Compare it with 48 tags in a baggage room. |
| M07C | K4 | Shadow a courier through the switchyard or trade him a forged lunch chit supplied by Bo. |
| M07D | K4 | Call the signature on the tags. Saye answers and offers Lev a place on the train if he stops asking. |

### M08 · Mind the gap · K4–K2

| Beat | Pin | Action |
| --- | --- | --- |
| M08A | K4 | Walk Bo to the control perch. |
| M08B | K4 | Set a route while avoiding moving wagons and a ringing service cage. |
| M08C | K4 | Face the Conductor in B01. |
| M08D | K2 | Pull the coach clear and compare the dispatch drum with the roster. A freight boat signed for the 24 missing fares. |

### M09 · No wake · K2–L1–L2

| Beat | Pin | Action |
| --- | --- | --- |
| M09A | K2 | Survey flooded rails with ferryman Ota. |

### M31 · What we can carry · F3–J4–K3

| Beat | Pin | Action |
| --- | --- | --- |
| M31C | K3 | Stop twice to scout a crossing, signal the group and pull its decoy cart clear. |
| M31D | K3 | Number 48 beds at the rail shelter. |

### M32 · Do not lean out · K3–K1–K4

| Beat | Pin | Action |
| --- | --- | --- |
| M32A | K3 | Inspect Bo’s coupling under a stationary train. |
| M32B | K1 | Ride a slow empty trial run and identify the sound following the wheels. |
| M32C | K1 | Survive B07, the Coupled, on the return leg. |
| M32D | K4 | Set the departure clock. Saye demonstrates that the second coach is physically stranded beyond the washout. |

### M33 · The dark rehearsal · K4–J2–I2

| Beat | Pin | Action |
| --- | --- | --- |
| M33A | K4 | Return by rail with an empty stretcher. |

K4-J2 · Board empty at the yard via K2. Alight by J1 and walk down the alley before the carry. Use the rail segment for the conversation. Start the blackout on foot.

### M40 · Count them out · D1–K2–I1

| Beat | Pin | Action |
| --- | --- | --- |
| M40A | K2 | Travel with the escort and read the chalkboard. |
| M40B | K2 | Confirm a departure, then route the two groups to train and ridge or operate the cable in three loads by radio. |

Use the [departure matrix](README.md#departures) for branch-specific errands.

D1-K2 · Stage a supervised physical convoy from the crest via D3-H4 and the freight network to K2. Keep the group visible on board. Walking needs at least 24.3 min against a 10-minute beat. Time a continuous ride, with no escort skip.

K2-I1 · After the chosen errand, use the staffed K2-J1-I2 rail link and walk to intake. Carry medicine uphill on the cable branch. The 21.9-minute direct walk exceeds the closing beat. Allow a skip only on eligible empty travel.

## Side stories and discoveries

### S05 · A brakeman’s thumb · Bo · K1–K4 after M06

**Field scene** · Compare stopping marks at two slopes and ride a test trolley to certify a spare brake.

**New prop and staging pass.** Paint twin stop lines five fingers apart. Rig a trolley pointer that scratches the second mark. Stamp its governor plate or latch the coach.

**A** · Fit it to the cable cradle. Earn BRAKE.

**B** · Fit it to the test train. Start the return leg with one car sealed.

### S06 · Green flags · Mira · K3–K2 after M07

**Field scene** · Recover signal cloth from disputed luggage and teach three frightened volunteers two flag signs.

**New prop and staging pass.** Pack two folded flags under a white shoe. Give each volunteer a different initial mistake. Show correct height in silhouette on the next pass.

**A** · Issue high flags. They stay visible through steam on the trial run.

**B** · Issue low flags. Volunteers reveal the undercarriage ambush early.

**Features** · B01 The Conductor at K4 (M08)  /  B07 The Coupled at K1 (M32)  /  Ghost train at K4  /  Short line at K4

**Secret** · K3 · Unclaimed. A suitcase tag names a platform that never opened. Set the carousel to the rail plan’s dotted spur. Retrieve an unused ticket and a luggage patch.

**Local joke** · K4 · Stamp an empty practice card five times. Bo asks if the card survived all five waves.

Short line · K4 · Play Bo on a 3 × 3 track board. Alternate turning one elbow piece by 90°. Connect west to east before he connects north to south. Twelve moves is a draw. · Stamp the first winning route on the practice card. A draw lets the player go first.

## Residential addresses

Approximate centers from atlas offsets. Reconcile with [script differences](Home-check.csv) before laying foundations.

| ID and resident | From threshold | E, N | Kit | Clue and action |
| --- | --- | --- | --- | --- |
| K01 · Brake crew | K2 · 90 m southwest | 4826, 1126 | Rail lodging · Authored | A service uniform has two left gloves sewn into its belt. Trace a thumb patch to Bo and hear why he no longer wears one. |
| K02 · Ticket inspector | K1 · 140 m east | 4440, 680 | Rail lodging · Adapted | A paper chain stretches over the bunk beds. Unfold it to learn the coach numbering system. |
| K03 · Flag stitcher | K4 · 110 m south | 5630, 830 | Rail lodging · Adapted | An old railway map backs the sewing table. Slide the lamp to locate a dry crawl path beneath the rails. |
| K04 · Porter’s family | K3 · 180 m west | 5040, 1660 | Rail lodging · Adapted | There are luggage scales where the bathroom mat should be. Weigh a pack to preview its load limit before a long escort. |
| K05 · Wagon cleaner | K2 · 130 m north | 4890, 1320 | Rail lodging · Damaged | A collapsing coal rack leans on the rear gate. Shovel a narrow opening to unlock the gate from outside. |
| K06 · Telegraph clerk | K1 · 160 m southeast | 4413, 567 | Rail lodging · Damaged | A dead receiver clicks whenever a cart passes the damaged window. Jam its plate with a folded note to prevent repeated noise. |

## Equipment and transport

First placement or example stock. Preserve the signature finds above. Put supplies in matching storage, fittings at benches and protected gear at handoff points.

| Item | Place | Access |
| --- | --- | --- |
| IC05 · frag | K3 | local search |
| IC09 · weapon case | K1 | local search |
| IC11 · S8 | K2 | M06 |
| IC29 · striker | K1 | local search |
| IC33 · hooded lamp | K4 | M33 |
| IC39 · shift token | K1 | M05 → A2 → M36 |
| IC61 · Tram Clerk T6 | K3 | after M07 · lost property |

| Base | E, N | Vehicle or wildlife |
| --- | --- | --- |
| K1 | 4282, 696 | p6_art20_stripped_wreck.glb |
| K2 | 4890, 1162 | p6_art21_rail_coach.glb |
| K4 | 5610, 926 | p6_art21_rail_crossing_signals.glb |
| K2 | 4898, 1168 | ANIM_CarrionCrow.glb |

Complete the eight searchable vehicles at roadside pullouts. Count named vehicles of matching type above once. Keep drivable vehicles separate. Use stripped hatchback variants for both cars.

K1 delivery van · K2 car A · K3 car B · K4 taxi · K1 ambulance · K2 flatbed truck · K3 salvage truck · K4 maintenance jeep.

## Return and acceptance

M08 moves the train and opens freight. Reserve the K1 moving test car for M32. M40 reuses the platform, crew aisle and seat board.

Proposed shortcut    /    Ticket chute to the baggage back lane     •     Local event    /    A rail bell rings

**CREW · M27** · Hand brake. No motor noise during B07. Manually work two separate locks. / Powered. One lever sets both locks. Draw a second pair of runners.

**CHAIR · M30** · Keep Saye. Faster platform check. A personal order intrudes during M39 unless S24 supplies silence. / Council. Three initialed departure cards. A recorded Saye objection can still interrupt once.

Reverse a wagon while the crawl is occupied. Restore midway, run the trial and show that neither the brake car nor the stranded coach adds a seat.
