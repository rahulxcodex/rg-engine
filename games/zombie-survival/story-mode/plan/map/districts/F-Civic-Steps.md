# F · Civic Steps

[Valley index](README.md) · [Phase 11 district sheet](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/blender/renders/phase11_map/district_sheets/F_CivicSteps.png) · Refuge **F1** · 3.85 km² target reach

Wrap a colonnade around the square. Route hotel deliveries below the registry and carry the lift up to the baths. Separate testimony seating from the theatre escape aisles.

Close damaged rear wings. Keep the square, laundry stairs, covered market and dry baths accessible during a hearing.

Faded plum hotel plaster, cream canvas, green bath tiles. A terraced square fits between registry and theatre. Street colonnade and interior lift lead up to the baths. Names appear on the hearing hall wall after publication. A crowd narrows the market exit.

Run the public hearing on a separate circuit from the shelter hotel. After M16 leave the memorial or sealed wall visible from the survey trail.

## Landmark layout

East and north in metres from valley southwest. Walk F1 → F2 → F3 → F4 → F1. Earn F1 ↔ F3 after solving the route. Keep a dry cot behind the refuge threshold.

| Site | E, N · cell | Entry | Action and find | Shell and dressing |
| --- | --- | --- | --- | --- |
| F1 · Shelter hotel | 3540, 2680 · X14Y10 | Courtyard or laundry | Read numbered hooks / Ration | BLDG_F1_Shelter_hotel · Number 48 hooks in six groups. Laundry hatch frames a trolley passage. One strip of fresh unpainted wall beyond. |
| F2 · Registry | 2910, 3410 · X11Y13 | Lobby or dumbwaiter | Dispute a tag / Seal | BLDG_F2_Registry · Queue rails reverse into a sorting desk. Twin tag trays and chained seal under green lamp. Service hatch at rear. |
| F3 · Public baths | 3680, 3670 · X14Y14 | Skylight or deliveries | Vent the steam / Wrap | BLDG_F3_Public_baths · Steam curtains between waist-high tile dividers. Brass vent rods and a dry chair. Light ceiling exit through haze. |
| F4 · Hearing hall | 2310, 2940 · X09Y11 | Stage door or stalls | Break the sound loop / Ammo | BLDG_F4_Hearing_hall · Horseshoe stalls around removable lectern. Hinged seat B12. Hang acoustic curtains clear of two aisle exits. |

**F5** (2910, 3240) · F2 south 170 m · Copy booth / violet stamp flag / blank tags / laundry court. Keep a rear gap and one salvage cabinet.

Forty-eight hooks plus a disputed tag, dumbwaiter, induction loop, mic, velvet curtain, folding walls, seal press and numbered seats.

F3 towel boat, F4 B12.

## Connections

| Opens | Crossing | Gate | Return condition |
| --- | --- | --- | --- |
| M15 | G2-F1 | Hotel shutters | Open the laundry route for a denied front entrance. |
| M17 | F4-E2 | Survey trail | Stage Kim at E1 on the outward journey. Keep the low path in both directions. |
| M30 | G3-F3 | Witness route | Rejoin from the G1 detour. Keep a clear path to the delivery hatch. |
| M31 | F3-J4 | Cart approach | Stage the first green flag and a bus bypass. Leave both lanes open. |

## Infected and sound

Use `amb_civic_steps` outdoors. Fade at thresholds. Place the PA control at F1, facing the next numbered horn at F2. Keep other horns isolated until patched. Attach the cues below to their visible sources. See [audio register](Audio.csv) for voice and variant IDs.

Proposed first encounters. Pre-place each group in the named approach. The beat activates behavior once. Leave cleared routes empty until visible migration. Reserve boss space and keep refuge interiors safe.

| Site | Beat | Group | Points | Cue | Approach, trigger and bypass |
| --- | --- | --- | --- | --- | --- |
| F1 | M15A | 4 Walker | 4 | key | Hotel forecourt → service bell. Go through laundry when shutters close. Keep guests behind reception. |
| F2 | M15C | 1 Listener, 3 Walker | 5 | book | Shelving ends → dumbwaiter thud. Lower tags slowly or draw the Listener to the return chute. |
| F3 | M30B | 2 Listener, 1 Walker | 5 | steam | Vent mouths → first open steam pipe. Stage the meeting on dry tile behind a closed door. Keep the cart exit quiet. |
| F4 | M16C | 6 Walker | 6 | feedback | Two groups of three enter from opposite aisles only in B03 phase two. Move the microphone away from occupied rows. Preserve curtain path. |

### B03 · The Usher · M16 · F4

`p5_boss_b03_usher.glb` · `b03_1` through `b03_3` · Main route. Save before each phase.

A torn velvet rope trails behind the Usher. It follows the loudest seat in a horseshoe auditorium. The stage, ticket corridor and upper gallery make three concentric routes, each reached by two aisles.

1 · Listen for a cane strike before a 1 s aisle dash. Guide the first dash into a free-standing rail. 2 · Move a live microphone between stations to lead two packs of three walkers away from occupied rows. S13 changes the crew available. 3 · Trip both stage catches while the Usher is behind the curtain or break its two rope buckles, 100 damage each.

The curtain will not drop on an occupied seat. A failed dash tears a new side passage. Clear the stage for Ana’s speech. Leave the cane on a memorial chair.

## Mission staging

Pins show where the action resolves. Follow the full route between pins. Preserve travel dialogue and resume interrupted speech only when safe.

### M15 · Forty-eight hooks · G2–F1–F2

| Beat | Pin | Action |
| --- | --- | --- |
| M15A | F1 | Enter a hotel converted into a shelter. |
| M15B | F1 | Pair absent guests’ keys with their room ledgers. |
| M15C | F2 | Take a crate of blank tags quietly down a dumbwaiter or openly through the dining room past frightened guards. |
| M15D | F2 | Put a 49th tag on the wall in front of Saye. |

### M16 · Public hearing · F2–F4

| Beat | Pin | Action |
| --- | --- | --- |
| M16A | F2 | Set chairs to break long sight lines before the meeting. |
| M16B | F4 | Read both manifests in a hall with a live induction loop. |
| M16C | F4 | Contain B03, the Usher, when the loop calls the dead through the stalls. |
| M16D | F4 | Hear Ana’s full roll of 24 over the restored wire. Choose to publish the names or seal them for now. Show the dented tray or put it away before the roll call. |

### M17 · Chalk country · F4–E1–E2

Transfer or branch visit. Align mirror marks from the spoil camp.

F4-E1 · Take the first section of the survey trail and fork toward Kim before E2. Rejoin the rim by the pines. Allow the camp conversation while approaching. Do not require the mirror before meeting Kim.

### M30 · The long table · G3–G1–F3

| Beat | Pin | Action |
| --- | --- | --- |
| M30A | F3 | Bring a council together in the municipal baths. |
| M30B | F3 | Find a dry meeting space by clearing steam and moving folding walls. |
| M30C | F3 | Take testimony, including the double-booked seat, while watching a silent alarm lamp. |
| M30D | F3 | Let Saye retain command under observation or hand the seal to the council. |

G1-F3 · From the exchange return by G3 and its M30 witness link, or use G2-F1 and the civic loop. Route the guide toward the dry hatch. Keep the seal decision independent of TAG.

### M31 · What we can carry · F3–J4–K3

| Beat | Pin | Action |
| --- | --- | --- |
| M31A | F3 | Pair vulnerable passengers with volunteer guides. |

## Side stories and discoveries

### S13 · All rise · Sal · F1–F4 after M15

**Field scene** · Identify a clerk from a sketch, recover her hearing aid and walk her to the side gallery.

**New prop and staging pass.** Trace a charcoal profile on the cloakroom ticket. Nest a hearing aid in the collar fold. Use a careful two-finger lift and show the clerk at her assigned post.

**A** · Seat her at the loop control. She kills one feedback surge.

**B** · Escort her to the aisle. She ushers people through a side exit.

### S14 · Stamp duty · Pavel · F2–F3 after M16

**Field scene** · Wash away a forged seal and compare it to a stone impression beneath the baths.

**New prop and staging pass.** Under a wash of warm light let the false border dissolve in a shallow dish. Align the chipped outline on a stone tile. Keep the original away from the duplicate.

**A** · File a sworn declaration. Earn WITNESS.

**B** · Give the seal to the families. They challenge Saye’s statement directly.

**Features** · B03 The Usher at F4 (M16)

**Secret** · F4 · Balcony B. The usher’s map shows one extra seat. Fold seat B12 and inspect the ticket underneath. Open the projection booth to view the town before the storm.

**Local joke** · F3 · Leave a damp towel on the reserved chair. The baths return it folded into the shape of a boat.

## Residential addresses

Approximate centers from atlas offsets. Reconcile with [script differences](Home-check.csv) before laying foundations.

| ID and resident | From threshold | E, N | Kit | Clue and action |
| --- | --- | --- | --- | --- |
| F01 · Volunteer teacher | F1 · 90 m southwest | 3476, 2616 | Walk-up · Authored | Children’s absent names have been replaced by drawings of their bags. Match an umbrella to a desk for a handwritten shelter route. |
| F02 · Stage carpenter | F4 · 140 m east | 2450, 2940 | Walk-up · Adapted | The dining table doubles as a tiny model theatre. Test a working miniature stage curtain before the hearing. |
| F03 · Retired clerk | F2 · 110 m south | 2910, 3300 | Walk-up · Adapted | A date stamp lies in a flattened loaf. Check the impression against an evacuation slip. |
| F04 · Sauna attendant | F3 · 180 m west | 3500, 3670 | Walk-up · Adapted | A folded uniform covers a ventilation wheel. Turn it to clear the steam between two flats. |
| F05 · Wedding tailor | F1 · 130 m north | 3540, 2810 | Walk-up · Damaged | A dress form blocks a fire exit in a damaged flat. Roll it aside or move it to the window to cast a misleading shadow. |
| F06 · Post collector | F2 · 160 m southeast | 3023, 3297 | Walk-up · Damaged | Pigeonholes have fallen through the ceiling. Sort three cards to find a letter signed before the evacuation. |

## Equipment and transport

First placement or example stock. Preserve the signature finds above. Put supplies in matching storage, fittings at benches and protected gear at handoff points.

| Item | Place | Access |
| --- | --- | --- |
| IC13 · service rifle | F4 | M16 |
| IC40 · low optic | F2 | local search |
| IC48 · quiet soles | F1 | local search |
| IC58 · coffee | F3 | local search |

| Base | E, N | Vehicle or wildlife |
| --- | --- | --- |
| F1 | 3556, 2660 | p6_art20_taxi.glb |
| F4 | 2324, 2932 | ANIM_CarrionCrow.glb |

Complete the eight searchable vehicles at roadside pullouts. Count named vehicles of matching type above once. Keep drivable vehicles separate. Use stripped hatchback variants for both cars.

F1 delivery van · F2 car A · F3 car B · F4 ambulance · F1 flatbed truck · F2 salvage truck · F3 maintenance jeep.

## Return and acceptance

M16 publishes names on the wall or keeps the gallery quiet. M30 changes authority in the baths. M31 opens the cart descent at the hatch.

Proposed shortcut    /    Hotel laundry lift to the baths     •     Local event    /    Midnight queue

**NAMES · M16** · Publish. A public memorial appears at F4. A crowd asks to escort workers at M36. / Seal. A quiet M36 staging room. Hand copies to families inside M38.

**VOICE · M22** · Admit the cut. Lose Saye’s introduction at M30, gain Ana as a live witness. Lev can face the council in person after departure. / Private. Bypass the gate with Saye. Ana insists the original play after departure. Lev hears it outside.

**TAG · M29** · Give the tag. Family guide at M30. / Keep it. Clerk accepts a physical exhibit.

**CHAIR · M30** · Keep Saye. Faster platform check. A personal order intrudes during M39 unless S24 supplies silence. / Council. Three initialed departure cards. A recorded Saye objection can still interrupt once.

Have guards confiscate the crate, prove the claim by receipt and leave a live seat occupied. The curtain must wait. Keep the side exit and post-fight key usable.
