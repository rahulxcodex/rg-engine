# C · Lake Vela

[Valley index](README.md) · [Phase 11 district sheet](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/blender/renders/phase11_map/district_sheets/C_LakeVela.png) · Refuge **C2** · 3.00 km² target reach

Align the promenade east to west. Give the hotel two dry roofs, a kitchen bypass and a luggage hoist above the pool rim. Expose parallel high walks before the spill warning.

Keep deep lake outside the high hotel route. Stitch dry terraces, service landings and luggage lifts above flooded shopfronts.

Turquoise drowned tile, pine needles and tilted umbrellas. East-west promenade with two dry roofs. Hotel kitchens link a raised pool rim to luggage lifts. Provide a high outer route past the lake. Spill warning covers the low promenade after M24. Waders occupy lit shallows.

C01, C03 and C06 fall inside the Phase 11 lake exclusion. Keep the atlas positions on raised or flooded foundations with dry upper connections. Use C3 upper floor as staging in M36D and C4 for the supervised M37 test. Separate pool drain from lake level. Fit the 3.6 × 2.4 m basket with eight marks. Check each landing against the cable path.

## Landmark layout

East and north in metres from valley southwest. Walk C1 → C2 → C3 → C4 → C1. Earn C1 ↔ C3 after solving the route. Keep a dry cot behind the refuge threshold.

| Site | E, N · cell | Entry | Action and find | Shell and dressing |
| --- | --- | --- | --- | --- |
| C1 · Resort gate | 4310, 4550 · X17Y18 | Lake tram or hotel ramp | Mark the high flood line / Cloth | BLDG_C1_Resort_gate · Blue flood ticks climb gate pillar. String canceled luggage tags across low entry. Roof flags mark high path. |
| C2 · Lake infirmary | 4640, 5300 · X18Y21 | Roof or luggage hoist | Lift medicine boxes / Medkit | BLDG_C2_Lake_infirmary · Divide linen beds from loading edge by a glass wall. Trolley handle flips, loose room digit rotates. |
| C3 · Drowned hotel | 5300, 5020 · X21Y20 | Pool balcony or kitchens | Drain the pool / Filter | BLDG_C3_Drowned_hotel · Build pool as empty tiled shell with stepped rim, twin intakes, high kitchen pass and movable water plane. |
| C4 · Cable landing | 5740, 5610 · X22Y22 | Promenade or service rail | Lift a ballast car / Brace | BLDG_C4_Cable_landing · Yellow cable stripe crosses passenger rail. Eight footprint pairs, ballast carriage, folding guard and load pointer. |

**C5** (4180, 4550) · C1 west 130 m · Lost luggage / red parasol / dry wrap / tram stairs. Keep a rear gap and one salvage cabinet.

Flood rulers, blistered tile, medical boxes, drain wheels, model town with relief copy, sheet guides, suitcases and a slipping ballast car.

C2 trolley, C3 duck, C4 basket.

## Connections

| Opens | Crossing | Gate | Return condition |
| --- | --- | --- | --- |
| M23 | B4-C1 | Firebreak | Show the hotel above the spill line before removing the mud route. |
| M25 | C4-D1 | Crest bridge | Set a drum layby and a safe turn for the return crew. |

## Infected and sound

Use `amb_reed_port_lake` outdoors. Fade at thresholds. Place the PA control at C2, facing the next numbered horn at C3. Keep other horns isolated until patched. Attach the cues below to their visible sources. See [audio register](Audio.csv) for voice and variant IDs.

Proposed first encounters. Pre-place each group in the named approach. The beat activates behavior once. Leave cleared routes empty until visible migration. Reserve boss space and keep refuge interiors safe.

| Site | Beat | Group | Points | Cue | Approach, trigger and bypass |
| --- | --- | --- | --- | --- | --- |
| C1 | M23B | 2 Wader, 1 Walker | 5 | trout | Waterline → fallen gauge board. Watch ripples from upper steps. Keep the high walkway clear after the warning. |
| C2 | M24A | 4 Walker | 4 | trolley | Flooded street edge → luggage cart. Enter above the wet line. Keep patients and staffed cot behind the dry doors. |
| C3 | M36B | 1 Wader, 1 Listener, 2 Walker | 6 | pool | Lower arcade → empty service stair on bell. Do not send Waders into the drained pool. Move eight above the arcade only after diversion. |
| C4 | M37B | 1 Listener, 1 Runner, 2 Walker | 6 | weight | Lower promenade → rolling ballast drum. Secure return line and climb by service rail. Lock the test lane before loading anyone. |

### B05 · The Bathers · M24 · C3

`p5_boss_b05_bathers.glb` · `b05_1` through `b05_3` · Main route. Save before each phase.

Three swimmers tethered to adjacent lane lines rise at different water levels. The chipped red tile and a depth number identify each lane. Add low ramps and a lifeguard chair with a sight line to every valve.

1 · Watch three lanes ripple in sequence, then walk the fourth. 2 · Turn two valves in either order. One body goes still and another moves faster as water falls. 3 · Drop the lane dividers to corral all three or break the three anchor floats, 75 damage each.

A whistle and lit number precede each rush by 1.5 s. Dry gutters give a safe reset. Drain the pool to discover the scale model and a new shore route.

## Mission staging

Pins show where the action resolves. Follow the full route between pins. Preserve travel dialogue and resume interrupted speech only when safe.

### M23 · The high-water mark · B4–C1–C2

| Beat | Pin | Action |
| --- | --- | --- |
| M23B | C1 | Read flood gauge shadows on a resort wall at two elevations. |
| M23C | C1 | Determine which maintenance walkway will stay above the surge, then shift the lakeside infirmary’s supplies. |
| M23D | C2 | Overlay the new flood line on the valley map. |

### M24 · A town underwater · C2–C3–C4

| Beat | Pin | Action |
| --- | --- | --- |
| M24A | C3 | Enter the exposed upper floor of a submerged hotel. |
| M24B | C3 | Retrieve emergency plans across rooms connected by broken balconies. |
| M24C | C3 | Cross B05, the Bathers, inside the drained pool. |
| M24D | C4 | Turn a drowned model town upright to reveal an independent cable supply and a link to the dam. |

### M25 · Thin blue line · C4–D1–D2

Transfer or branch visit. Read the slack flag and seal the bypass.

### M36 · In single file · B4–C1–C3

| Beat | Pin | Action |
| --- | --- | --- |
| M36B | C3 | Walk a line of eight through the high hotel using bed sheets as a visual guide. |
| M36C | C3 | Send the next two groups on parallel walkways while holding a junction or diverting pursuit into the empty kitchen. |
| M36D | C3 | Count everyone into the cable staging room. |

### M37 · The other shore · C3–C4–D1

| Beat | Pin | Action |
| --- | --- | --- |
| M37A | C4 | Take Rafi to the upper cable landing. |
| M37B | C4 | Walk a ballast test using water drums and catch a slipping test car. |
| M37C | C4 | Set a manual fallback descent toward the train or the ridge. |

### M40 · Count them out · D1–K2–I1

Transfer or branch visit. Confirm the departure and return the cup.

Use the [departure matrix](README.md#departures) for branch-specific errands.

## Side stories and discoveries

### S21 · Vacancy · Eda · C2–C3 after M23

**Field scene** · Read old door tags and recover a guest book from the tilted roof of the pool annex.

**New prop and staging pass.** Hang a guest book by its ribbon over the pool. Hinge the lining separately. Let the wind pull the first luminous strip toward the correct turn.

**A** · Reopen the staff passage. Move one team through a dry corridor.

**B** · Leave the annex closed. Recover luminous sheets to mark every turn.

### S22 · No ballast · Rafi · C1–C4 after M24

**Field scene** · Find an abandoned luggage train and weigh recovered cases against fixed marks on the dock.

**New prop and staging pass.** Balance scuffed cases on an eight-mark scale. Make roller axles and a swinging test rope separate. Show reduced sway or an easier retrieval at C4.

**A** · Use weighted cases. The test car stays steady on its first ascent.

**B** · Put rollers under the drums. Winch the test load back without a climb.

**Features** · B05 The Bathers at C3 (M24)

**Secret** · C2 · No room 6. A guest register skips a number. Read the floor relief upside down and pull the room 9 trolley. Enter a dry linen cache with a trauma pad.

**Local joke** · C3 · Return a rubber duck to the marked high-water line. It floats past the same window in the last storm.

## Residential addresses

Approximate centers from atlas offsets. Reconcile with [script differences](Home-check.csv) before laying foundations.

| ID and resident | From threshold | E, N | Kit | Clue and action |
| --- | --- | --- | --- | --- |
| C01 · Lakeside orderly | C2 · 90 m southwest | 4576, 5236 | Flood house · Authored | Towels line the stairs above each former water level. Unroll a clean strip down the dry stair to guide an injured visitor. |
| C02 · Boat painter | C1 · 140 m east | 4450, 4550 | Flood house · Adapted | Sample boards float face down in the kitchen. Flip one for a reflective signal plate. |
| C03 · Wedding photographer | C3 · 110 m south | 5300, 4910 | Flood house · Adapted | Prints dry along the bedroom fan cord. Turn off the fan before opening a fragile album for the journal. |
| C04 · Holiday porter | C4 · 180 m west | 5560, 5610 | Flood house · Adapted | Luggage tags cover a tea chest used as a seat. Tilt it into position as a step onto the porch roof. |
| C05 · Retired lifeguard | C1 · 130 m north | 4310, 4680 | Flood house · Damaged | A split paddle braces a damaged wall. Take the spare line without pulling the brace or use the safer balcony. |
| C06 · Bath attendant | C3 · 160 m southeast | 5413, 4907 | Flood house · Damaged | A tilted bath still holds dry folded towels. Pull its plug to drain the entry and expose a fallen locker key. |

## Equipment and transport

First placement or example stock. Preserve the signature finds above. Put supplies in matching storage, fittings at benches and protected gear at handoff points.

| Item | Place | Access |
| --- | --- | --- |
| IC32 · descent kit | C4 | M24 |
| IC56 · antiseptic | C2 | local search |
| IC59 · trauma pad | C2 | local search |

| Base | E, N | Vehicle or wildlife |
| --- | --- | --- |
| C2 | 4662, 5284 | p6_art20_ambulance.glb |
| C1 | 4328, 4562 | ANIM_RiverTrout.glb |

Complete the eight searchable vehicles at roadside pullouts. Count named vehicles of matching type above once. Keep drivable vehicles separate. Use stripped hatchback variants for both cars.

C1 delivery van · C2 car A · C3 car B · C4 taxi · C1 flatbed truck · C2 salvage truck · C3 maintenance jeep.

## Return and acceptance

M24 closes exposed mud while the pool drains locally. At M36 move three groups of eight over the dry routes. M37 tests the car with ballast only.

Proposed shortcut    /    Hotel ramp to the pool balcony     •     Local event    /    Floating bags

**NAMES · M16** · Publish. A public memorial appears at F4. A crowd asks to escort workers at M36. / Seal. A quiet M36 staging room. Hand copies to families inside M38.

**SCOUT · M36** · Experienced leads travel first and open the kitchen. / Healthy volunteers hold the rear and bring up extra cover.

Interrupt a team at the service landing, reload and recount. Move all 24 via the kitchen without S21, recover missing supplies and repeat with the annex open.
