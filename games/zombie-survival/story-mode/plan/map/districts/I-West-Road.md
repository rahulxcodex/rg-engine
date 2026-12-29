# I · West Road

[Valley index](README.md) · [Phase 11 district sheet](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/blender/renders/phase11_map/district_sheets/I_WestRoad.png) · Refuge **I1** · 3.75 km² target reach

Frame the green clinic sign through the empty car window. Branch the pad crossing into bumper cover and a drainage dip. Thread a grounded line through three blind garden windows to the cottage.

Use drainage banks and a tree belt to frame the road. Connect gardens with occupied yards, wash lines and a quiet south exit.

Wet slate asphalt, cream render, green clinic sign, double pines. Original Sector 07 at center. Widen outward to garden paths and the household power run. One safe exit goes south behind intake. Power changes window light. M33 reuses the street under blackout. Guard the quiet entrance.

Spawn at (944, 964). Preserve Z 36 and 46 door planes and pad center (1000, 1000). Prefer the atlas car at (940.5, 979) for the sight line. Phase 11 puts this same car at (941, 945). Test both before locking one. Use one Deni interior at I01 and the I4 porch as the line access. Test garden streaming across X03–06. A dead battery clicks. Defer the later car Runner until after M03C.

## Landmark layout

East and north in metres from valley southwest. Walk I1 → I2 → I3 → I4 → I1. Earn I1 ↔ I3 after solving the route. Keep a dry cot behind the refuge threshold.

| Site | E, N · cell | Entry | Action and find | Shell and dressing |
| --- | --- | --- | --- | --- |
| I1 · West Road clinic | 959, 959 · X03Y03 | North or south door | Pass the case / Medkit | ART09_I1_WestRoad_Clinic · Keep both clinic doors. Tray beneath shutter, cup cord, numbered bands and pharmacy slot on opposite approach. |
| I2 · Sector 07 pad | 1000, 1000 · X04Y04 | West or east gap | Wind the phone / Pack | BLDG_I2_Sector_07_pad · Retain painted H and three sight lanes. Field phone handle and folding cot behind low jersey barrier. |
| I3 · Blue laundry | 480, 1530 · X01Y06 | Garden or attic | Change the feed / Cloth | ART12_I3_Blue_Laundry · Three linked laundry drums, colored feed cord, icebox and an attic skylight over a sloping garden shed. |
| I4 · Line cottages | 1690, 1400 · X06Y05 | Porch or cellar | Trace the PA / Wire | ART11_I4_Deni_Cottage · Porch meter and cellar lead converge at patched wall. Copper thread on sewing table points upstairs. |

**I5** (660, 1530) · I3 east 180 m · Garden pump / white sheets / flask tap / drain. Keep a rear gap and one salvage cabinet.

Cream enamel, linen hatch, two cups, badge, handset, battery clamps, missing window, laundry drums, alarm line and split cuff.

I2 helicopter, I3 stitched hem and drum.

## Connections

| Opens | Crossing | Gate | Return condition |
| --- | --- | --- | --- |
| M02 | I4-J1 | Clinic fence | Paint the district arrow on the open leaf. Stage a garden lane for stretchers. |
| M34 | I2-E1 | Relief bypass | Open the three snags in sequence. Keep a walking path past each. |

## Infected and sound

Use `amb_west_road_clinic` outdoors. Fade at thresholds. Place the PA control at I1, facing the next numbered horn at I2. Keep other horns isolated until patched. Attach the cues below to their visible sources. See [audio register](Audio.csv) for voice and variant IDs.

Proposed first encounters. Pre-place each group in the named approach. The beat activates behavior once. Leave cleared routes empty until visible migration. Reserve boss space and keep refuge interiors safe.

| Site | Beat | Group | Points | Cue | Approach, trigger and bypass |
| --- | --- | --- | --- | --- | --- |
| I1 | M01A | 4 Walker | 4 | horn_short | Car bumper → enamel post. One Walker drags a foot, two face away until the horn. A fourth stays behind two solid walls. Slip through the drainage dip. Keep the intake hatch clear. |
| I2 | M01C | 3 Walker | 3 | field_phone | Reuse the three exposed Walkers from I1 at the east gap if they followed the horn. Otherwise keep them at their saved positions. Draw them to the far bay while Inez uses the west gap. Never add a replacement group. |
| I3 | S01 | 3 Walker | 3 | drum | Porch steps → wash line when a tray falls. Use the attic with the jar. Before M17 use resting Walkers for the script’s “porch sleepers”. |
| I4 | M02C | 4 Walker | 4 | pa_clear | Fence → ladder base. Alternate the two live boxes to lead the group into the empty garden, then isolate the wire. Keep the cellar return. |

## Mission staging

Pins show where the action resolves. Follow the full route between pins. Preserve travel dialogue and resume interrupted speech only when safe.

### M01 · Take a number · I1–I2

| Beat | Pin | Action |
| --- | --- | --- |
| M01A | I1 | Play the opening on West Road. |
| M01B | I1 | Search intake by wristband number and free Inez through the linen hatch. Lift the wristband. R01 jumps into Lev’s palm and a distant tray buckles. Grant Knock. |
| M01C | I2 | Cross to the helipad through the parked cars or the drainage dip. Use a horn to split a group as Inez carries the case. |
| M01D | I2 | Wind the field phone and compare its voice with Lev’s badge. The same message is running on three lines. |

### M02 · Dead air · I2–I4

| Beat | Pin | Action |
| --- | --- | --- |
| M02A | I2 | Read the chalk weather board with line worker Deni. The line is dead but Lev feels it ring. Deni marks the meteorite’s path. |
| M02B | I4 | Follow a grounded cable through gardens, raising it or crawling under three blind windows. |
| M02C | I4 | Test two speakers while salvaging their route plates. Steer walkers away from a man on a ladder. |
| M02D | I4 | Isolate the loop locally. The voice restarts from the ration hall. |

### M04 · Half a street of light · J3–J4–I3

| Beat | Pin | Action |
| --- | --- | --- |
| M04D | I3 | Decide between clinic lights and market refrigeration. Walk back down through the chosen place. |

J4-I3 · Follow the feed west through J1 and the I4 fence. Start moving during the attic beat. Put the switch choice near the return end. The direct walk already takes 18.2 min. Do not leave the entire return to the 15-minute final beat.

### M05 · A bell with no rope · I3–J2–K1

| Beat | Pin | Action |
| --- | --- | --- |
| M05A | I3 | Track two metallic taps from the laundry. |

I3-J2 · Begin on the laundry roof. Follow the wire through I4 and J1. Keep gutter clues active along the way. Make listening and travel overlap. Keep R02 itself at J2 and a dry ladder to K1.

### M33 · The dark rehearsal · K4–J2–I2

| Beat | Pin | Action |
| --- | --- | --- |
| M33D | I2 | Let Inez show which bandages will spoil if the clinic loses power. |

J2-I2 · Take the marked shop route past J1 and the I4 fence. Stage the volunteer near the west end, then walk to the pad. No transfer while carrying. Rehearse with full stretcher width and both POWER states.

### M34 · A place for winter · I2–E1–A3

Transfer or branch visit. Open the bypass and fit the winter alcoves.

### M40 · Count them out · D1–K2–I1

| Beat | Pin | Action |
| --- | --- | --- |
| M40D | I1 | Return to the clinic for the final playable minute, its changed rooms and acknowledgements. Leave the sliver quiet. Tap the cup by hand and wait for a living reply. |

Use the [departure matrix](README.md#departures) for branch-specific errands.

K2-I1 · After the chosen errand, use the staffed K2-J1-I2 rail link and walk to intake. Carry medicine uphill on the cable branch. The 21.9-minute direct walk exceeds the closing beat. Allow a skip only on eligible empty travel.

## Side stories and discoveries

### S01 · The last jar · Inez · I1–I3 after M01

**Field scene** · Follow cold condensation to a laundry fridge, balance two ice trays and ferry the last medicine jar past porch sleepers.

**New prop and staging pass.** Use the G03 resin jar shape with a new blue pharmacy lid. Frost retreats from two shallow trays as Lev balances them. At rehearsal show the treated person tying their own shoes.

**A** · Give it to Inez. A patient can walk the drill route.

**B** · Treat the volunteer. They pull the stretcher up the steps for Lev.

### S02 · No fixed address · Deni · I4–I3 after M02

**Field scene** · Match a dashboard portrait to a laundry line and trace the house alarm to the loft.

**New prop and staging pass.** Pin the visor photo beside a real checked sleeve under the skylight. Leave either a key spinning on a nail or an open garden gate with freshly cut grass.

**A** · Leave the key. Deni opens a roof crossing.

**B** · Hand it to the tenants. They clear the garden for the stretcher.

**R01 · M01 · I1 · Intake tray**
The tray hums through the split cuff. Lift the first wristband. A black chip sticks to Lev's palm. The pharmacy copy resolves the same intake event. Reward · Knock and 100 charge.

**Features** · R01 at I1 (M01)  /  The hollow horn at I1  /  Two taps at I1

**Secret** · I3 · Lost wash. An embroidered shirt has a numbered hem. Find the matching drum and turn the wheel to the stitched knot. Recover a family photo and 8 tickets.

**Local joke** · I2 · Stand on the quiet pad for exactly five seconds after M08. The dispatcher says “Too early.” A tiny paper helicopter drops from the board.

Two taps · I1 · Inez knocks a sequence of two to five long or short taps. Repeat by timing or choose matching symbols. Win three rounds before two misses. · First win decorates the opening cup. Later wins get a new reaction from the onlookers.

## Residential addresses

Approximate centers from atlas offsets. Reconcile with [script differences](Home-check.csv) before laying foundations.

| ID and resident | From threshold | E, N | Kit | Clue and action |
| --- | --- | --- | --- | --- |
| I01 · Deni’s line cottage | I4 · 90 m southwest | 1626, 1336 | Two-up cottage · Authored | Flour on a sill, wet boots and a trip line tied to a chair. Disarm the kitchen bell, inspect the meter and leave via the sewing room. |
| I02 · Clinic driver | I3 · 140 m east | 620, 1530 | Two-up cottage · Adapted | The face on a visor photograph appears on a wash-day calendar. Match the coat from the car to its owner in S02. |
| I03 · Airfield cleaner | I2 · 110 m south | 1000, 890 | Two-up cottage · Adapted | An entire kitchen drawer holds bent windsock clips. Clip up a red rag to see which way smoke will travel. |
| I04 · Night nurse | I1 · 180 m west | 779, 959 | Two-up cottage · Adapted | The freezer contains sealed medical jars beside melting peas. Recover a cold pack for the walk to the laundry. |
| I05 · Plasterer | I3 · 130 m north | 480, 1660 | Two-up cottage · Damaged | A drainpipe has punched through the back wall. Fit a bucket to slow the drip and hear a hidden walker. |
| I06 · Retired bus driver | I4 · 160 m southeast | 1803, 1287 | Two-up cottage · Damaged | A broken front room is full of route boards. Shift one to expose a safe crossing behind the garden. |

## Equipment and transport

First placement or example stock. Preserve the signature finds above. Put supplies in matching storage, fittings at benches and protected gear at handoff points.

| Item | Place | Access |
| --- | --- | --- |
| IC01 · ammo carton | I2 | local search |
| IC02 · medkit | I1 | local search |
| IC06 · smoke | I1 | local search |
| IC08 · olive pack | I1 | spawn bag |
| IC10 · AR-30 | I1 | M01 |
| IC12 · P15 | I1 | M01 |
| IC17 · pry bar | I1 | local search |
| IC21 · cloth | I3 | local search |
| IC23 · wire | I4 | local search |
| IC26 · water flask | I5 | local search |
| IC28 · patch lead | I4 | local search |
| IC35 · wrap | I3 | local search |
| IC46 · rain shell | I3 | local search |

| Base | E, N | Vehicle or wildlife |
| --- | --- | --- |
| I1 | 940.5, 979 | p6_art10_west_road_hatchback.glb |
| I4 | 1712, 1392 | p6_art20_utility_van.glb |

Complete the eight searchable vehicles at roadside pullouts. Count named vehicles of matching type above once. Keep drivable vehicles separate. Use stripped hatchback variants for both cars.

I1 delivery van · I2 car A · I3 car B · I4 taxi · I1 ambulance · I2 flatbed truck · I3 salvage truck · I4 maintenance jeep.

## Return and acceptance

Keep car position, broken latch and battery owner. M33 returns with lantern marks. At M40 use the same shutter and hook for all three clinic outcomes.

Proposed shortcut    /    Rear clinic path to the wash yard     •     Local event    /    Trapped driver

**POWER · M04** · Clinic. Lit shutter path in M33 and a free medkit per act. Market owners use lanterns. / Market. A ration cache at M31 and quiet refrigerator cover. Inez works under a lamp.

**VOICE · M22** · Admit the cut. Lose Saye’s introduction at M30, gain Ana as a live witness. Lev can face the council in person after departure. / Private. Bypass the gate with Saye. Ana insists the original play after departure. Lev hears it outside.

**STEWARD · M34** · Nara. Food line inside winter hall, clinic staff outside. / Inez. Infirmary by the hearth, dinner on the steps.

Take the battery to the shutters and try the horn. Revisit after a district load. Check the click, cable power, shifted walkers and missing cell together.
