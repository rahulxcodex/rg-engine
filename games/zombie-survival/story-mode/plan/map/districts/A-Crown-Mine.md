# A · Crown Mine

[Valley index](README.md) · [Phase 11 district sheet](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/blender/renders/phase11_map/district_sheets/A_CrownMine.png) · Refuge **A3** · 3.25 km² target reach

Compress the fan tunnel between A1 and A2, then give the lift its full 65 m rise. Link A3 to A4 by roof spine. A descending cage and ladder protect the return.

Retain bare cliff and vent voids. Protect a low supply path and a return cage below a roof route with long valley views.

Cold limestone, rust hatches, pine frost. Vent towers above the cloud. A1 to A2 is a low tunnel. A lift rises 65 m to A3. Cross a roof spine to A4. Protect the return with a descending cage. Workers light the upper floor after M20. Clingers above white dust and unheated stairs below.

For S18 place three Sleepers in the unassigned bunk wing behind a closed fire door. Open the room to residents only after clearing it. Keep the 65 m lift and descending cage separate. Route M35 from the service cabin below A4 to B1 and B2.

## Landmark layout

East and north in metres from valley southwest. Walk A1 → A2 → A3 → A4 → A1. Earn A1 ↔ A3 after solving the route. Keep a dry cot behind the refuge threshold.

| Site | E, N · cell | Entry | Action and find | Shell and dressing |
| --- | --- | --- | --- | --- |
| A1 · Extractor stairs | 550, 4310 · X02Y17 | Rock stair or fan duct | Read airflow ribbons / Filter | BLDG_A1_Extractor_stairs · Hang three frayed ribbons over fan throat. Pivot grate inward. White dust reveals overhead clinger. |
| A2 · Gallery grille | 1230, 4600 · X04Y18 | Mess hall or supply slot | Pass a token through / Ration | BLDG_A2_Gallery_grille · Waist-height brass slot through black grille. Finger clearance both sides. Rear mess light frames Ana. |
| A3 · Ridge shelter | 920, 5280 · X03Y21 | Freight lift or ladder | Count the beds / Wrap | BLDG_A3_Ridge_shelter · Tier bunks around central lift, stripe freight edge. Clear a 24-bed annex behind flag curtains. |
| A4 · Listening post | 1690, 5540 · X06Y22 | Ice path or service cabin | Trace an echo / Cell | BLDG_A4_Listening_post · Low roof catches snow. Isolate short caster and chalk scuff from writing desk. Open downhill hatch. |

**A5** (730, 4310) · A1 east 180 m · Fan hut / ribbon windsock / spare filter / fan duct. Keep a rear gap and one salvage cabinet.

Fan ribbons, token halves, soup tins, supply slot, counterline, nets, taped bedding, air flaps, listening chair and chalk caster marks.

A2 locker, A3 boots.

## Connections

| Opens | Crossing | Gate | Return condition |
| --- | --- | --- | --- |
| M18 | E4-A1 | Dry shaft | Show falling water and paint return arrows below the fan duct. |
| M21 | A4-B1 | High path | Land below the chairs and keep the service cabin foot return. |
| M34 | E1-A3 | Quarry lift | Show dry switchbacks and the shelter heat outlet if the lift fails. |

## Infected and sound

Use `amb_chalk_crown_mine` outdoors. Fade at thresholds. Place the PA control at A3, facing the next numbered horn at A4. Keep other horns isolated until patched. Attach the cues below to their visible sources. See [audio register](Audio.csv) for voice and variant IDs.

Proposed first encounters. Pre-place each group in the named approach. The beat activates behavior once. Leave cleared routes empty until visible migration. Reserve boss space and keep refuge interiors safe.

| Site | Beat | Group | Points | Cue | Approach, trigger and bypass |
| --- | --- | --- | --- | --- | --- |
| A1 | M19C | 2 Clinger | 4 | fan | One harness between each fan pair. Grit falls onto white stripes. Move forward under the first shadow, then wait for the next gap. |
| A2 | M20A | 1 Sleeper, 1 Clinger, 2 Walker | 5 | token | Niche floor and overhead rail → loose tool roll. Check collar and buckle before reaching in. Keep grille conversation safe. |
| A3 | M34C | 1 Listener, 1 Runner, 2 Walker | 6 | winter | Heat outlet → ringing empty duct. Send patrol downhill before opening bed alcoves. Keep the cage dock clear. B04 owns the earlier lift. |
| A4 | M21B | 2 Sleeper, 2 Walker | 4 | chair | Two collars under lookout benches, two Walkers by roof spine. Park the chair gently and leave via cabin. |

### B04 · The Rigger · M20 · A3

`p5_boss_b04_rigger.glb` · `b04_1` through `b04_3` · Main route. Save before each phase.

An ore worker hangs from a counterline above two staggered lift decks. A scattering of grit shows which deck will be hit. Use a central cage, two end platforms and a net beneath every player route.

1 · Move away from the projected shadow before the 1.4 s drop. On landing the hook sticks for four seconds. 2 · Transfer the counterweight to the other deck after a second miss. A loose chain sweeps shin height after two clanks. Duck into the cage or cross the raised boards. 3 · Pull the brake while it hangs over the empty cradle, or damage the hook pins for 180 total.

S15 supplies a catch or a fixed platform. A fall places Lev on a lower ladder. Repeated misses expose a manual safety catch at both ends. Reward the shelter and lift access.

## Mission staging

Pins show where the action resolves. Follow the full route between pins. Preserve travel dialogue and resume interrupted speech only when safe.

### M19 · Leave it here · E4–A1–A2

| Beat | Pin | Action |
| --- | --- | --- |
| M19B | A1 | Pick a way up the service galleries by airflow, touch and stripes. |
| M19C | A1 | Move between two pairs of deafening extractor fans without stirring the ceiling roost. |
| M19D | A2 | Stand at the grille with Ana, match the token halves and feed a dry line through. |

### M20 · The empty harness · A2–A3

| Beat | Pin | Action |
| --- | --- | --- |
| M20A | A2 | Get a dead miner’s tool roll from the gallery niche. |
| M20B | A2 | Rethread a freight lift from the service side. |
| M20C | A3 | Survive B04, the Rigger, on the swinging lift. |
| M20D | A3 | Lock a roof ladder open from above. Walk with Ana to the ridge muster shelter, where she refuses to board before her crew. |

### M21 · Lunch for a ghost · A3–A4–B1

| Beat | Pin | Action |
| --- | --- | --- |
| M21A | A4 | Carry a meal tray to Ana’s former listening post. A scrape under the empty chair marks R06. |
| M21B | A4 | Rebuild its view of the valley with the survey lens. |

### M34 · A place for winter · I2–E1–A3

| Beat | Pin | Action |
| --- | --- | --- |
| M34B | A3 | Fill bed alcoves under the ridge with crates from the quarry lift. |
| M34C | A3 | Divert a patrol around the shelter’s heat outlet, then check the fresh-air flaps from outside. |
| M34D | A3 | Sit down with Ana and decide who will be foreperson if people stay. |

### M35 · A sound check · A4–B2–B4

Transfer or branch visit. Turn the horns and watch the bowl fill.

A4-B2 · Follow the high path to B1 and pass under the chair line to B2. Turn east for B4. Do the echo test on approach. Preserve a path with the lookout unlit.

### M40 · Count them out · D1–K2–I1

| Beat | Pin | Action |
| --- | --- | --- |
| M40C | A3 | Carry out the selected departure’s personal errand. |

Use the [departure matrix](README.md#departures) for branch-specific errands.

## Side stories and discoveries

### S17 · Twelve left boots · Ana · A2–A3 after M20

**Field scene** · Pair lamp numbers to discarded work boots and make a dry walking set from the spares.

**New prop and staging pass.** Arrange twelve left boots around lamp hooks. Pair right boots by stitch color. Leave filled scout boots at the front or folded stretcher cloth at the rear.

**A** · Fit the scouts. They find a shorter high route.

**B** · Fit the injured. The rear group can walk without a stretcher.

### S18 · A room of their own · Tavi · A3–A4 after M20

**Field scene** · Reclaim a bunk room from nesting sleepers, fix the curtains and assign a night steward.

**New prop and staging pass.** Pin salvage flags across two empty frames. Add sleepy collar movement behind one. Award a red thread to the clinic key or a white duty ribbon to the communal key.

**A** · Give it to the clinic. Set up the winter infirmary immediately.

**B** · Keep it communal. A volunteer crew tends the intake flaps.

**R06 · M21 · A4 · Listening post**
The empty chair leaves a fourth scrape. Roll the chair onto chalk and check the short caster. Climb from the service cabin with the chair parked. Reward · 1 facet.

**Features** · B04 The Rigger at A3 (M20)  /  R06 at A4 (M21)

**Secret** · A2 · Thirteenth locker. Twelve hooks cast thirteen shadows. Swing the loose hook into the beam and open the wall panel. Find a hand-stitched glove finish.

**Local joke** · A3 · Straighten three pairs of muddy boots. Tavi quietly turns one pair backward on the next visit.

## Residential addresses

Approximate centers from atlas offsets. Reconcile with [script differences](Home-check.csv) before laying foundations.

| ID and resident | From threshold | E, N | Kit | Clue and action |
| --- | --- | --- | --- | --- |
| A01 · Shift seamstress | A3 · 90 m southwest | 856, 5216 | Quarry terrace · Authored | A dozen shortened sleeves hang by length. The last still has pins. Hang spare flag cloth between bunks and reveal the caretaker’s note about quiet hours. |
| A02 · Fan keeper | A1 · 140 m east | 690, 4310 | Quarry terrace · Adapted | Paper swallows point at a grille. Open a vent for direction. The draft slams an unsecured door. |
| A03 · Night cook | A2 · 110 m south | 1230, 4490 | Quarry terrace · Adapted | The last pan fits only half the stove. Slide it aside to find two dry rations for the gallery. |
| A04 · Rock inspector | A4 · 180 m west | 1510, 5540 | Quarry terrace · Adapted | A thumb-smoothed notebook holds limestone chips. Tap a hollow wall and uncover a tool niche. |
| A05 · Sisters in adjoining rooms | A3 · 130 m north | 920, 5410 | Quarry terrace · Damaged | A clothesline of messages crosses a collapsed stair. Pull the line to read one last reply and recover cloth. |
| A06 · Retired blaster | A1 · 160 m southeast | 663, 4197 | Quarry terrace · Damaged | Hearing defenders still warm beside a kettle. Cut the whistling stove before the sleepers turn. |

## Equipment and transport

First placement or example stock. Preserve the signature finds above. Put supplies in matching storage, fittings at benches and protected gear at handoff points.

| Item | Place | Access |
| --- | --- | --- |
| IC22 · resin | A2 | local search |
| IC43 · sling | A3 | local search |
| IC47 · quilted jacket | A3 | local search |

Complete the eight searchable vehicles at roadside pullouts. Count named vehicles of matching type above once. Keep drivable vehicles separate. Use stripped hatchback variants for both cars.

A1 delivery van · A2 car A · A3 car B · A4 taxi · A1 ambulance · A2 flatbed truck · A3 salvage truck · A4 maintenance jeep.

## Return and acceptance

M20 brings all 24 workers upstairs. M34 stocks winter alcoves. M40 assigns those beds to workers or displaced residents, or sends everyone out.

Proposed shortcut    /    Extractor service climb to shelter     •     Local event    /    Cold front

**STEWARD · M34** · Nara. Food line inside winter hall, clinic staff outside. / Inez. Infirmary by the hearth, dinner on the steps.

Leave the receiver with Kim and follow the tins. Recover from a missed deck. Return with the workers upstairs and count the occupied beds against unique IDs.
