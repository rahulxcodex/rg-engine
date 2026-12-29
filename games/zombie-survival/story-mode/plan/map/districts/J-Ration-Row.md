# J · Ration Row

[Valley index](README.md) · [Phase 11 district sheet](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/blender/renders/phase11_map/district_sheets/J_RationRow.png) · Refuge **J1** · 3.85 km² target reach

Step the awnings down a sloping shop lane. Link the coal grate to the attic circuit. Separate the freezer sight line from the refuge and leave two cart turning bays.

Close unsafe roof backs with collapsed trusses. Place trading alcoves and trolley bays between the food and power routes.

Dull orange awnings, bread flour, painted freezer doors. Stagger shops along a central sloping lane. A low alley connects the coal grate to linked attics. Give the cart two turning bays. M31 changes the tight shopping street into a marked evacuation path. Cold motors attract runners.

Route M04D and M05A via J1–I4 to I3. In M33 take the volunteer from J1 through I4 to I2 on foot.

## Landmark layout

East and north in metres from valley southwest. Walk J1 → J2 → J3 → J4 → J1. Earn J1 ↔ J3 after solving the route. Keep a dry cot behind the refuge threshold.

| Site | E, N · cell | Entry | Action and find | Shell and dressing |
| --- | --- | --- | --- | --- |
| J1 · Ration hall | 2360, 1190 · X09Y04 | Awnings or queue | Sort date stamps / Ration | BLDG_J1_Ration_hall · Orange awnings show through flour haze. Separate date wheels, bread drawer and two queue gates. |
| J2 · Tin alley | 2880, 440 · X11Y01 | Tunnel or arcade | Tap a pipe / Scrap | BLDG_J2_Tin_alley · Pin a loose gutter above coal chute. Cut a reachable elbow. Sorted bottle bin at arcade ladder foot. |
| J3 · Cold store | 3230, 1560 · X12Y06 | Roof or storeroom | Start the freezer / Boost | BLDG_J3_Cold_store · Frosted doors hide a blue pilot light. Slide crate between freezer bays. Hand release on both faces. |
| J4 · Transformer row | 3700, 880 · X14Y03 | Attics or court | Choose a live feed / Cell | BLDG_J4_Transformer_row · Expose two feed paddles under separate ceramic symbols. Link attics by removable plank above cart lane. |

**J5** (3395, 1560) · J3 east 165 m · Milk stop / striped churn / ration / rear awning. Keep a rear gap and one salvage cabinet.

Date stamps, 72-meal ledger, scale, glass partitions, three shutters, pipe striker, freezer motors, switchgear and a jammed trolley.

J1 hinged loaf, J2 bottle bin.

## Connections

| Opens | Crossing | Gate | Return condition |
| --- | --- | --- | --- |
| M02 | I4-J1 | Clinic fence | Paint the district arrow on the open leaf. Stage a garden lane for stretchers. |
| M05 | J2-K1 | Coal passage | Show the ladder above the flood line if the tunnel fills. |
| M31 | F3-J4 | Cart approach | Stage the first green flag and a bus bypass. Leave both lanes open. |
| M31 | J4-K3 | Cart overpass | Reserve the second turn and regroup point outside baggage. |

## Infected and sound

Use `amb_ration_rail_yard` outdoors. Fade at thresholds. Place the PA control at J1, facing the next numbered horn at J2. Keep other horns isolated until patched. Attach the cues below to their visible sources. See [audio register](Audio.csv) for voice and variant IDs.

Proposed first encounters. Pre-place each group in the named approach. The beat activates behavior once. Leave cleared routes empty until visible migration. Reserve boss space and keep refuge interiors safe.

| Site | Beat | Group | Points | Cue | Approach, trigger and bypass |
| --- | --- | --- | --- | --- | --- |
| J1 | M03A | 3 Walker | 3 | cart | Queue backs → dropped trolley below awnings. Leave the roof crossing clear. Once fed, keep the queue behind its gates. |
| J2 | M05C | 1 Runner, 3 Walker | 5 | gutter_run | Coal landing → ringing elbow. Pin the gutter and take the arcade ladder before dropping into the tunnel. Clear for the M33 stretcher after diversion. |
| J3 | M03C | 1 Runner, 1 Walker | 3 | freezer | Red coat at glass bend, Walker outside the ledger room. Start the freezer from the side bay. Let the Runner commit before crossing. |
| J4 | M04C | 1 Breaker, 1 Walker | 4 | fuse | Breaker at court door, Walker under the feed. Lead residents behind the hinge on the third strike. Preserve the attic plank. |

## Mission staging

Pins show where the action resolves. Follow the full route between pins. Preserve travel dialogue and resume interrupted speech only when safe.

### M03 · Someone else’s dinner · J1–J3

| Beat | Pin | Action |
| --- | --- | --- |
| M03A | J1 | Push a trolley across a gap in the market awnings. |
| M03B | J1 | Haggle with Nara or sort three returned tins against their stamps. |
| M03C | J3 | Use a noisy freezer to bait the first runner out of a glass corridor and get the ledger. |
| M03D | J1 | Read the discrepancy over a hot meal. Seventy-two suppers, forty-eight seats. |

### M04 · Half a street of light · J3–J4–I3

| Beat | Pin | Action |
| --- | --- | --- |
| M04A | J3 | Find the failed transformer from lit windows. |
| M04B | J4 | Walk its line across a row of connected attics. |
| M04C | J4 | Reconnect one feed and lead residents past the first breaker without waking the courtyard. |

J4-I3 · Follow the feed west through J1 and the I4 fence. Start moving during the attic beat. Put the switch choice near the return end. The direct walk already takes 18.2 min. Do not leave the entire return to the 15-minute final beat.

### M05 · A bell with no rope · I3–J2–K1

| Beat | Pin | Action |
| --- | --- | --- |
| M05B | J2 | Silence loose gutters to hear the real reply. The last gutter hides R02. Its scrape differs from Ana’s taps. |
| M05C | J2 | Descend a coal chute, crossing an occupied service tunnel by timing blows on a pipe. |

I3-J2 · Begin on the laundry roof. Follow the wire through I4 and J1. Keep gutter clues active along the way. Make listening and travel overlap. Keep R02 itself at J2 and a dry ladder to K1.

### M31 · What we can carry · F3–J4–K3

| Beat | Pin | Action |
| --- | --- | --- |
| M31B | J4 | Choose a route for the bedding cart through shops or past a line of stalled buses. |

### M33 · The dark rehearsal · K4–J2–I2

| Beat | Pin | Action |
| --- | --- | --- |
| M33B | J2 | Switch off the neighborhood PA and find a way through by lantern marks alone. |
| M33C | J1 | Carry a volunteer playing a casualty from the ration shop to the helipad. |

K4-J2 · Board empty at the yard via K2. Alight by J1 and walk down the alley before the carry. Use the rail segment for the conversation. Start the blackout on foot.

J2-I2 · Take the marked shop route past J1 and the I4 fence. Stage the volunteer near the west end, then walk to the pad. No transfer while carrying. Rehearse with full stretcher width and both POWER states.

## Side stories and discoveries

### S03 · Cold supper · Nara · J1–J3 after M03

**Field scene** · Trace a cold-room leak through three shutters and carry intact tins into the queue.

**New prop and staging pass.** Three linked shutter handles shiver in sequence. Mark good tins with a shallow date wheel. Show a moving crowd parting or two porters taking the handles.

**A** · Share out early. Residents clear the shopping arcade.

**B** · Reserve tins for escorts. Two porters move the cart while Lev scouts.

### S04 · The rain register · Pavel · J4–J2 after M04

**Field scene** · Follow washed ink into a drain and dry a census sheet using the bakery vents.

**New prop and staging pass.** Ink runs in a narrow blue vertex mask. Show the wet sheet turning translucent against a slatted rack. Hang it outside or slide it into a dry folio.

**A** · Post it. Residents recognize the shelter list and open the front entrance.

**B** · Return it. Pavel gives the laundry key and vouches privately.

**R02 · M05 · J2 · Tin alley**
One gutter keeps ringing after the wind drops. Pin the loose gutter and slide the chip out of its elbow. Use the arcade ladder above the chute. Reward · 1 facet.

**Features** · R02 at J2 (M05)  /  Two for one at J3

**Secret** · J1 · Missing loaf. The baker’s ledger is one loaf short every Thursday. Weigh the display loaf against a tin. A hidden bread drawer contains the stove’s coffee mug finish.

**Local joke** · J2 · Throw an empty bottle into the sorted glass bin. A handwritten scorecard updates from zero to one.

## Residential addresses

Approximate centers from atlas offsets. Reconcile with [script differences](Home-check.csv) before laying foundations.

| ID and resident | From threshold | E, N | Kit | Clue and action |
| --- | --- | --- | --- | --- |
| J01 · Baker’s upstairs flat | J1 · 90 m southwest | 2296, 1126 | Two-up cottage · Authored | A tiny bread oven feeds the adjoining kitchen through a hatch. Send a warm ration to the queue or use the hatch to retrieve the baker’s ledger clue. |
| J02 · Freezer mechanic | J3 · 140 m east | 3370, 1560 | Two-up cottage · Adapted | A desk fan chills a row of bottled drinks. Take a boost or switch the fan to cover quiet movement. |
| J03 · Bottle collector | J2 · 110 m south | 2880, 330 | Two-up cottage · Adapted | Every wall has a different color of sorted glass. Pull one intact bottle without disturbing the metal rack. |
| J04 · Electrician | J4 · 180 m west | 3520, 880 | Two-up cottage · Adapted | A toy village lights up with the street circuits. Preview how M04 will change one street or the other. |
| J05 · Market singer | J1 · 130 m north | 2360, 1320 | Two-up cottage · Damaged | Loose awning cloth has fallen through an upstairs shop. Tighten a cord to make a dry entry into the arcade. |
| J06 · Produce sellers | J4 · 160 m southeast | 3813, 767 | Two-up cottage · Damaged | A cracked window has been packed with orange crates. Lift the top crate to reveal a family evacuation arrow. |

## Equipment and transport

First placement or example stock. Preserve the signature finds above. Put supplies in matching storage, fittings at benches and protected gear at handoff points.

| Item | Place | Access |
| --- | --- | --- |
| IC04 · boost | J3 | local search |
| IC20 · scrap | J2 | local search |
| IC24 · cell | J4 | local search |
| IC25 · ration | J1 | local search |
| IC34 · tin decoy | J1 | local search |
| IC52 · bottle | J2 | local search |

| Base | E, N | Vehicle or wildlife |
| --- | --- | --- |
| J3 | 3208, 1548 | p6_art20_delivery_van.glb |
| J1 | 2378, 1178 | p6_art21_rail_service_cart.glb |

Complete the eight searchable vehicles at roadside pullouts. Count named vehicles of matching type above once. Keep drivable vehicles separate. Use stripped hatchback variants for both cars.

J1 car A · J2 car B · J3 taxi · J4 ambulance · J1 flatbed truck · J2 salvage truck · J3 maintenance jeep.

## Return and acceptance

POWER leaves one service dim. At M31 move stalls aside for bedding. At M33 replace mains guidance with shutter symbols and lamp marks.

Proposed shortcut    /    Pantry service lane to cold storage     •     Local event    /    Midnight queue

**POWER · M04** · Clinic. Lit shutter path in M33 and a free medkit per act. Market owners use lanterns. / Market. A ration cache at M31 and quiet refrigerator cover. Inez works under a lamp.

Shatter the cold room glass. Escape via its shutter, recover the ledger in the till, then take the bedding cart past both corners without clipping the decoy.
