# H · East Works

[Valley index](README.md) · [Phase 11 district sheet](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/blender/renders/phase11_map/district_sheets/H_EastWorks.png) · Refuge **H1** · 3.65 km² target reach

Use paper stacks to segment the west lane. Lead the convoy lamp to the press in H2. Overlook both hot bays from the coil loft and expose the silhouette on the high cable walk.

Fence hot slag beds and unstable walls. Route workers through cooling islands, paper stacks and a vehicle turnout.

Oxide red beams, blue shade, cold puddles beside furnace spill. Pressed-paper stacks break up the west lane. Coil store overlooks two casting bays. Keep the overhead route exposed to silhouettes. The crane moves after M28. Shadows travel with working lights. Heat blocks the direct lane.

For M29 retrace H1–H3 to the G1 cable walk, then G4. Do not create a new H1–G4 border gate.

## Landmark layout

East and north in metres from valley southwest. Walk H1 → H2 → H3 → H4 → H1. Earn H1 ↔ H3 after solving the route. Keep a dry cot behind the refuge threshold.

| Site | E, N · cell | Entry | Action and find | Shell and dressing |
| --- | --- | --- | --- | --- |
| H1 · Convoy gate | 6580, 2460 · X26Y09 | Truck line or underpass | Read a lamp number / Ammo | BLDG_H1_Convoy_gate · Offset trucks into a gate. One lamp number reflects in a puddle. Place pedestrian bypass behind inspection booth. |
| H2 · Paper press | 6430, 3290 · X25Y13 | Roller deck or office | Copy a seal / Resin | BLDG_H2_Paper_press · Raised roller bed with side wheel, paper catch tray and mirrored stamp. Show stopped state with falling red pennant. |
| H3 · Casting floor | 7390, 2740 · X29Y10 | Crane stair or bays | Cool an apron / Plate | BLDG_H3_Casting_floor · Two dark casting channels, an apron cooling rack and crane shadow. Pivot overhead hook away from stair on clear. |
| H4 · Coil store | 7660, 3740 · X30Y14 | Loft or penstock | Exchange a battery / Cell | BLDG_H4_Coil_store · Raised battery cradles with painted empty silhouettes. Cable tray drops to penstock. Isolate exchange lever. |

**H5** (6580, 2580) · H1 north 120 m · Tire bay / red jack / plate / truck gap. Keep a rear gap and one salvage cabinet.

Truck lamps, tagged windings, rollers, inspection drum, pay envelopes, crane carriage, coolant curtains, furnace shields and rail coupling.

H2 reversed type and wet reflection.

## Connections

| Opens | Crossing | Gate | Return condition |
| --- | --- | --- | --- |
| M12 | L4-H1 | Raised road bridge | Give the tow a berth and a protected pedestrian edge. |
| M14 | H3-G1 | Rooftop cable walk | Offer the service lift and an accessible landing if the roof is missed. |
| M26 | D3-H4 | Penstock | Match stairs and basket landings. Preserve a lit service stair. |

## Infected and sound

Use `amb_east_works_crosswire` outdoors. Fade at thresholds. Place the PA control at H1, facing the next numbered horn at H2. Keep other horns isolated until patched. Attach the cues below to their visible sources. See [audio register](Audio.csv) for voice and variant IDs.

Proposed first encounters. Pre-place each group in the named approach. The beat activates behavior once. Leave cleared routes empty until visible migration. Reserve boss space and keep refuge interiors safe.

| Site | Beat | Group | Points | Cue | Approach, trigger and bypass |
| --- | --- | --- | --- | --- | --- |
| H1 | M13A | 1 Runner, 3 Walker | 5 | crow | Truck gap → dropped socket. Pass through the idle convoy behind open doors. Stop at the staffed gate. |
| H2 | M13C | 2 Listener, 1 Walker | 5 | printer | Two Listeners at roller ends, Walker at ink feed. Restart the empty press to pull them off the inspection drum. Use office wheel. |
| H3 | M27C | 1 Listener, 1 Brute, 1 Walker | 7 | steam | Scrap ramp → furnace crossing. Draw the Listener to a cold island before moving crew behind the Brute. Suspend patrol for B06. |
| H4 | M26C | 1 Bell carrier, 1 Walker | 3 | lights | Chime strap at the first warehouse switch. Cut it or lure it to the dead row. After it clears, stage one Shadow on the next lit edge. Reveal with side lamps. |

### B06 · The Apron · M28 · H3

`p5_boss_b06_apron.glb` · `b06_1` through `b06_3` · Main route. Save before each phase.

Heavy overlapping plates hang from a foundry worker. Build a figure eight around two quench bays with a third overhead crossing. 1 · Read orange reflection on the floor before a 1.7 s sweeping blow. Lead the worker over a cooling grate. 2 · Release one coolant curtain. Steam hides the body while an exposed boot scrapes. Listen or track the floor vibration. 3 · Use the opposite bay and close its outer gate, or hit exposed rivet clusters for 260 damage.

Bela’s crane from S09 provides high cover. An empty reservoir refills on a return circuit. The inner lever reopens a mistaken closure. Reward the rail coupling and coil carbine.

## Mission staging

Pins show where the action resolves. Follow the full route between pins. Preserve travel dialogue and resume interrupted speech only when safe.

### M13 · Paper mill · H1–H2

| Beat | Pin | Action |
| --- | --- | --- |
| M13A | H1 | Locate the convoy by lamp socket. |
| M13B | H2 | Follow a roll of spoiled passenger forms across a shuttered floor. |
| M13C | H2 | Stop and restart press rollers to separate listeners from their flock. A crescent dent leads to R04 in the inspection drum. |
| M13D | H2 | Feed a clean strip into the impression drum. The order originated at the civic hall. |

### M14 · Call waiting · H3–G1–G2

| Beat | Pin | Action |
| --- | --- | --- |
| M14A | H3 | Follow an overhead trunk cable between factory roofs. |

### M26 · Borrowed current · D2–D3–H4

| Beat | Pin | Action |
| --- | --- | --- |
| M26C | H4 | Track a voltage drop by alternating rows of warehouse lights while a moving shadow follows the lit side. |
| M26D | H4 | Meet Bela at the stolen winding. |

### M27 · Work to rule · H4–H2–H3

| Beat | Pin | Action |
| --- | --- | --- |
| M27A | H4 | Hear opposing repair crews over a shared meal. |
| M27B | H2 | Match timecards to a blocked tool cage and find who walked off shift. |
| M27C | H3 | Lead the missing crew home across furnace islands with smoke or a cold conveyor. |
| M27D | H3 | Assign them to a quiet hand brake or a powered switch. |

### M28 · Pouring floor · H3–H1

| Beat | Pin | Action |
| --- | --- | --- |
| M28A | H3 | Lock out the crane and find the replacement rail coupling. |
| M28B | H3 | Roll it across a casting pit, taking cover whenever a chain moves. |
| M28C | H3 | Beat B06, the Apron, using the foundry’s two cooling bays. |
| M28D | H1 | Deliver the coupling to the freight lift and follow a stolen call sign to the exchange. |

### M29 · Party line · H1–G4–G3

| Beat | Pin | Action |
| --- | --- | --- |
| M29A | H1 | Pick out a second voice on a supervised call. |

H1-G4 · Start the call en route via H3-G1. Continue on the tenement stair to G4, then G3. Use the stored receiver order on a break. Leave the G4 fire stair open.

## Side stories and discoveries

### S09 · Copper saints · Bela · H2–H4 after M13

**Field scene** · Sort recovered windings by tag and recover a carved saint hidden in a cold furnace.

**New prop and staging pass.** Vary three winding tags by cutout. Fit an 8 cm limewood figure in the darkest coil. Hang it on either the return spool or the crane console.

**A** · Rebuild the cable return. Earn LINE.

**B** · Restore the casting crane. It carries the coupling across the pit.

### S10 · Night wages · Vik · H1–H3 after M13

**Field scene** · Follow pay packets to a foreman’s truck and negotiate a safe exchange on the roof.

**New prop and staging pass.** Make a shallow tin with twelve folded packet edges. Move the lid between speakers to signal who holds the floor. Light lamps or unfold matching coats.

**A** · Return wages. The missing team leaves a lit path home.

**B** · Buy thermal coats. Workers take the cold conveyor without a pause.

**R04 · M13 · H2 · Paper press**
A blank sheet has a crescent dent. Stop the rollers and turn the inspection drum by hand. Use the exterior service wheel behind the office. Reward · 1 facet.

**Features** · B06 The Apron at H3 (M28)  /  R04 at H2 (M13)

**Secret** · H2 · Negative space. A print block has a backwards tree. Press it onto a clean scrap and follow the arrow to the pulp bin. Recover a rare copper grip finish.

**Local joke** · H1 · Flash a parked truck’s lights at its reflection. The security mirror reveals a tiny painted driver waving.

## Residential addresses

Approximate centers from atlas offsets. Reconcile with [script differences](Home-check.csv) before laying foundations.

| ID and resident | From threshold | E, N | Kit | Clue and action |
| --- | --- | --- | --- | --- |
| H01 · Mill steward | H2 · 90 m southwest | 6366, 3226 | Rail lodging · Authored | Signed wages dry over a cold iron. Take a rubbing of a pay envelope and give it to Vik. |
| H02 · Crane operator | H3 · 140 m east | 7530, 2740 | Rail lodging · Adapted | A coat pocket is full of tiny paper cranes. Follow the paper trail to a viewing hatch over the hot floor. |
| H03 · Convoy driver | H1 · 110 m south | 6580, 2350 | Rail lodging · Adapted | One wall is a map made from postcards. Pin the dashboard chit to the route to learn an early shortcut. |
| H04 · Battery technician | H4 · 180 m west | 7480, 3740 | Rail lodging · Adapted | A dinner lamp runs off a charged spare. Take the cell or spend the night in a lit room. |
| H05 · Printer | H2 · 130 m north | 6430, 3420 | Rail lodging · Damaged | A fallen roller blocks the only dry mattress. Push it into its cradle to open a warm cot. |
| H06 · Furnace worker | H3 · 160 m southeast | 7503, 2627 | Rail lodging · Damaged | Ash coats everything except two fresh sets of boot prints. Follow the second pair to a clean coat under the stairs. |

## Equipment and transport

First placement or example stock. Preserve the signature finds above. Put supplies in matching storage, fittings at benches and protected gear at handoff points.

| Item | Place | Access |
| --- | --- | --- |
| IC03 · plate | H5 | local search |
| IC14 · coil carbine | H1 | M28 |
| IC42 · muzzle brake | H3 | local search |
| IC50 · mechanic gloves | H4 | local search |
| IC60 · fuel can | H5 | local search |
| IC63 · Kiln Bell K4 | H3 | after M28 · cooled bay |

| Base | E, N | Vehicle or wildlife |
| --- | --- | --- |
| H1 | 6604, 2450 | p6_art20_utility_van.glb |
| H3 | 7364, 2758 | p6_art20_flatbed_truck.glb |
| H1 | 6552, 2474 | p6_art20_salvage_truck.glb |
| H1 | 6568, 2476 | ANIM_CarrionCrow.glb |

Complete the eight searchable vehicles at roadside pullouts. Count named vehicles of matching type above once. Keep drivable vehicles separate. Use stripped hatchback variants for both cars.

H1 delivery van · H2 car A · H3 car B · H4 taxi · H1 ambulance · H2 maintenance jeep.

## Return and acceptance

M26 lights alternate rows from the penstock. M27 assigns the brake crew. M28 moves the crane and cools a lane, revealing the private phone.

Proposed shortcut    /    Truck underpass to casting bays     •     Local event    /    Trapped driver

**CREW · M27** · Hand brake. No motor noise during B07. Manually work two separate locks. / Powered. One lever sets both locks. Draw a second pair of runners.

Jam the press and recover the negative. Revisit with and without the crane repair. Retrieve a dropped coupling while keeping the cool conveyor passable.
