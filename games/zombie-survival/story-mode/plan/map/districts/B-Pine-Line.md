# B · Pine Line

[Valley index](README.md) · [Phase 11 district sheet](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/blender/renders/phase11_map/district_sheets/B_PineLine.png) · Refuge **B2** · 3.55 km² target reach

Hang the chair line above a fire road and silhouette the forked pine against amber glass. Build two studio rooms, a rear booth and a clear gap between the false horn bearings.

Place steep forest beyond the fire road. Use clearings for pennants, false tracks and the audible gaps between horns.

Copper pylons in a dark conifer saddle. Amber studio glass. Chair line runs above a fire road. Studio has two glazed rooms and a rear booth. A suspended cable guides the player back to the tower. After M35 the horns turn away from the railway. Listeners track metal paths.

Use the studio double glass as an acoustic boundary. Before M22 suppress every isolated splice and S20 comparison. After M22 use extras/s20_reference.ogg and s20_altered.ogg only during the comparison.

## Landmark layout

East and north in metres from valley southwest. Walk B1 → B2 → B3 → B4 → B1. Earn B1 ↔ B3 after solving the route. Keep a dry cot behind the refuge threshold.

| Site | E, N · cell | Entry | Action and find | Shell and dressing |
| --- | --- | --- | --- | --- |
| B1 · Chair station | 2250, 5310 · X09Y21 | Loading bay or chair line | Balance the chair / Wire | BLDG_B1_Chair_station · Number paired chairs, suspended boot rack and a brass level. Make chair platform a separate moving deck. |
| B2 · Lookout | 2600, 4540 · X10Y18 | Fire stairs or pine shelf | Check a signal flag / Bolt bundle | BLDG_B2_Lookout · Wrap fire stairs around red beacon. Three vane pivots above a glass map case. Bare pine shelf below. |
| B3 · Radio studio | 3160, 5570 · X12Y22 | Glass hall or sound booth | Splice an order / Tape copy | BLDG_B3_Radio_studio · Forked pine framed twice in angled glass. Separate reel spindles, splice lever and lamp behind frosted window. |
| B4 · Firebreak | 3700, 4720 · X14Y18 | Shed ramp or fallen tower | Turn three horns / Flare | BLDG_B4_Firebreak · Three turntable horns above a scorched bowl. Flat rear inspection plates cast long shadows. Peelable bark at ramp. |

**B5** (2600, 4380) · B2 south 160 m · Needle hut / broken vane / bolts / pine shelf. Keep a rear gap and one salvage cabinet.

Suspended chairs, sandbag, tow conductor, splice deck, duplicate reel, safe glass, three horns, pennants, scorch strip and a service ramp.

B2 vane, B3 mirrors, B4 snag.

## Connections

| Opens | Crossing | Gate | Return condition |
| --- | --- | --- | --- |
| M21 | A4-B1 | High path | Land below the chairs and keep the service cabin foot return. |
| M23 | B4-C1 | Firebreak | Show the hotel above the spill line before removing the mud route. |

## Infected and sound

Use `amb_pine_radio_studio` outdoors. Fade at thresholds. Place the PA control at B2, facing the next numbered horn at B3. Keep other horns isolated until patched. Attach the cues below to their visible sources. See [audio register](Audio.csv) for voice and variant IDs.

Proposed first encounters. Pre-place each group in the named approach. The beat activates behavior once. Leave cleared routes empty until visible migration. Reserve boss space and keep refuge interiors safe.

| Site | Beat | Group | Points | Cue | Approach, trigger and bypass |
| --- | --- | --- | --- | --- | --- |
| B1 | M21C | 1 Listener, 3 Walker | 5 | radio | Chair queue → answering call. Divert to empty return chairs. Keep pre-roll clean and the splice hidden. |
| B2 | M35A | 1 Clinger, 3 Walker | 5 | wind | Lookout crossbeam → test echo. Watch grit at the fire stairs. Leave the heated hut by its rear door. |
| B3 | M22C | 2 Listener, 3 Walker | 7 | carousel | Outside double glass → live bin rattle. Keep the booth sealed. Wait for the crowd to settle before playing the edit. |
| B4 | M35C | 6 Walker, 2 Runner | 10 | false_horn | Rail cut → limestone bowl as the three horns turn. Show the same eight leaving the corridor. Keep deer clear before the test. |

## Mission staging

Pins show where the action resolves. Follow the full route between pins. Preserve travel dialogue and resume interrupted speech only when safe.

### M21 · Lunch for a ghost · A3–A4–B1

| Beat | Pin | Action |
| --- | --- | --- |
| M21C | B1 | Follow an answering call through a cable station, using a toolbox on the empty chair to reveal a recorder. |
| M21D | B1 | Listen to the lead-in of Lev’s original message. |

### M22 · Room tone · B1–B3

| Beat | Pin | Action |
| --- | --- | --- |
| M22A | B1 | Escort archivist Sal to a soundproofed forest studio. |
| M22B | B3 | Find three pieces of a cut tape in the trash carousel by date and grease pencil. |
| M22C | B3 | Reassemble the phrase while watching a crowd through the double glass. |
| M22D | B3 | Play it for Ana. Admit making the cut publicly or send only her a copy. Lev opens his scarred hand. He cannot take the words back. |

### M23 · The high-water mark · B4–C1–C2

| Beat | Pin | Action |
| --- | --- | --- |
| M23A | B4 | Cross a forest firebreak behind an empty cable car. |

### M35 · A sound check · A4–B2–B4

| Beat | Pin | Action |
| --- | --- | --- |
| M35A | B2 | Test the lookout’s echo. |
| M35B | B4 | Traverse the telephone forest following the gap between two false signals. |
| M35C | B4 | Point three horns at the empty limestone bowl and watch the dead move out of the rail corridor. A broken shadow points to R09 in a burned pine. |
| M35D | B4 | Discover the original all-clear is overriding every remote switch. |

A4-B2 · Follow the high path to B1 and pass under the chair line to B2. Turn east for B4. Do the echo test on approach. Preserve a path with the lookout unlit.

### M36 · In single file · B4–C1–C3

| Beat | Pin | Action |
| --- | --- | --- |
| M36A | B4 | Choose which worker team scouts and which stays with the injured. |

## Side stories and discoveries

### S19 · Weather permitting · Deni · B2–B1 after M21

**Field scene** · Read storm pennants and recover a buried return conductor with an abandoned ski tow.

**New prop and staging pass.** Expose the copper line under three stepped snow caps. Rig the tow wheel and slack curve. Show the chosen tower or return lamp from the same viewpoint.

**A** · String the cable circuit. Earn LINE.

**B** · Light the lookout. The true signal stays visible through fog.

### S20 · A minute of silence · Sal · B3–B4 after M22

**Field scene** · Locate the source of an unexplained minute on the tape and record the forest at the same spot.

**New prop and staging pass.** Pin a minute strip under glass. Draw two waveform cards with identical bird marks. Stack the cards for the broadcast or tuck one into a hunter’s map.

**A** · Play the difference. One imitation horn is identified on entry.

**B** · Keep the silence. Hunters walk Lev around the false fork.

**R09 · M35 · B4 · Firebreak**
A pine casts a broken shadow across the horn plate. Sight along the plate and peel a strip of charred bark. Use the shed ramp after the horns move. Reward · 1 facet.

**Features** · R09 at B4 (M35)

**Secret** · B3 · Clean room. A reel label shows a tree with two trunks. Line up the studio mirrors with the forked pine. Slide out the hidden reel for Ana’s first weather report.

**Local joke** · B2 · Aim the survey lens at all three weather vanes in a storm. One points down at a handwritten apology from the roofer.

## Residential addresses

Approximate centers from atlas offsets. Reconcile with [script differences](Home-check.csv) before laying foundations.

| ID and resident | From threshold | E, N | Kit | Clue and action |
| --- | --- | --- | --- | --- |
| B01 · Fire watcher | B2 · 90 m southwest | 2536, 4476 | Keeper cabin · Authored | A chair has worn a complete circle into the floor. Rotate to a pencilled bearing and mark a clear ridge path. |
| B02 · Voice actor | B3 · 140 m east | 3300, 5570 | Keeper cabin · Adapted | A blanket tent encloses a kitchen microphone. Duck inside to take a private radio call. |
| B03 · Chairlift mechanic | B1 · 110 m south | 2250, 5200 | Keeper cabin · Adapted | A cracked chair hangs from exposed rafters. Lower it for a step to a high medicine cupboard. |
| B04 · Wildlife painter | B4 · 180 m west | 3520, 4720 | Keeper cabin · Adapted | An unfinished canvas places a deer on the fire road. Swing the easel to hide the lit window. |
| B05 · Twin apprentices | B2 · 130 m north | 2600, 4670 | Keeper cabin · Damaged | Two camp beds stand over one intact floor joist. Shift a bed to cross the rotten boards safely. |
| B06 · Overnight producer | B3 · 160 m southeast | 3273, 5457 | Keeper cabin · Damaged | A scorched recording slate sits in an ash pan. Wipe the slate to reveal the studio’s alternate entry sign. |

## Equipment and transport

First placement or example stock. Preserve the signature finds above. Put supplies in matching storage, fittings at benches and protected gear at handoff points.

| Item | Place | Access |
| --- | --- | --- |
| IC18 · hatchet | B1 | local search |
| IC37 · bolt bundle | B2 | local search |
| IC45 · padded stock | B1 | local search |
| IC57 · heating sachet | B5 | local search |
| IC64 · Snowglass S3 | B2 | after M21 · fire stairs |

| Base | E, N | Vehicle or wildlife |
| --- | --- | --- |
| B2 | 2618, 4554 | p6_art20_maintenance_jeep.glb |
| B4 | 3722, 4738 | ANIM_ValleyDeer_B04.glb |

Complete the eight searchable vehicles at roadside pullouts. Count named vehicles of matching type above once. Keep drivable vehicles separate. Use stripped hatchback variants for both cars.

B1 delivery van · B2 car A · B3 car B · B4 taxi · B1 ambulance · B2 flatbed truck · B3 salvage truck.

## Return and acceptance

M22 preserves a public statement or private duplicate. M35 turns all three horns into an empty limestone bowl and reveals the override.

Proposed shortcut    /    Chair service trail to studio booth     •     Local event    /    False tracks

**VOICE · M22** · Admit the cut. Lose Saye’s introduction at M30, gain Ana as a live witness. Lev can face the council in person after departure. / Private. Bypass the gate with Saye. Ana insists the original play after departure. Lev hears it outside.

**SCOUT · M36** · Experienced leads travel first and open the kitchen. / Healthy volunteers hold the rear and bring up extra cover.

Break the studio glass, finish the edit with captions, move the horns from below and return by ramp to the last fragment after the shadow changes.
