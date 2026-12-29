# L · Reed Port

[Valley index](README.md) · [Phase 11 district sheet](https://github.com/rahulxcodex/rg-engine/blob/5d1a2955cae061049e07e20f5b12167c427b8f7a/blender/renders/phase11_map/district_sheets/L_ReedPort.png) · Refuge **L2** · 3.10 km² target reach

Draw a channel loop around four visible moorings. Connect the market roof to the bow by ladders. Keep a dry walkway above the eel lock and a white ring visible from water level.

Keep deep water beyond navigable reeds. Shape channels into shallow shelves with a ladder or mooring visible from each bend.

Silver reeds, faded yellow pontoons, low roofs and tide paint. Use four moorings as corners of a channel loop. Link the market roof and the stranded bow by ladders. Keep dry edges in view. The low lock becomes walkable in M11. Shifting water hides bodies but leaves a tell.

Use one connected tide state for all four moorings. Restore the high catwalk before spawning a returning player. M12 opens the L4 bridge even when S08 is deferred.

## Landmark layout

East and north in metres from valley southwest. Walk L1 → L2 → L3 → L4 → L1. Earn L1 ↔ L3 after solving the route. Keep a dry cot behind the refuge threshold.

| Site | E, N · cell | Entry | Action and find | Shell and dressing |
| --- | --- | --- | --- | --- |
| L1 · Boathouse | 6220, 950 · X24Y03 | Siding or reed walk | Launch a skiff / Resin | BLDG_L1_Boathouse · Skiff rolls on sloped timber rails. Knot board and chipped oars face reed walk. Moor empty hull for joke. |
| L2 · Ferry market | 6850, 1500 · X27Y06 | Fish gate or pontoon | Set two moorings / Water | BLDG_L2_Ferry_market · Three pontoons form a broken rectangle around fish stalls. White rings, slack floats and ladders at corners. |
| L3 · Grounded boat | 7390, 560 · X29Y02 | Hatch or cabin | Inspect the hold / Smoke | BLDG_L3_Grounded_boat · Heel tug toward sandbar. Open skylight over compass and numbered drawers. Leave twin passages around mast. |
| L4 · Eel lock | 7710, 1280 · X30Y05 | Rack or lock wall | Read the tide / Filter | BLDG_L4_Eel_lock · Yellow teeth on tide dial, pivoting rack and dry locker. Retract water from plank before inviting crossing. |

**L5** (6675, 1500) · L2 west 175 m · Bait shop / cork crown / filter / plank walk. Keep a rear gap and one salvage cabinet.

Yellow pontoon joints, reed curtains, fish scale, lock dial, floating net, bilge hatch, compass locker, tow cleat and tide stripes.

L1 moving oars, L4 tide clock.

## Connections

| Opens | Crossing | Gate | Return condition |
| --- | --- | --- | --- |
| M08 | K2-L1 | Freight gate | Open a siding to the landing. Keep L1 beyond the Phase 1 test boundary until Phase 2. |
| M12 | L4-H1 | Raised road bridge | Give the tow a berth and a protected pedestrian edge. |

## Infected and sound

Use `amb_reed_port_lake` outdoors. Fade at thresholds. Place the PA control at L2, facing the next numbered horn at L3. Keep other horns isolated until patched. Attach the cues below to their visible sources. See [audio register](Audio.csv) for voice and variant IDs.

Proposed first encounters. Pre-place each group in the named approach. The beat activates behavior once. Leave cleared routes empty until visible migration. Reserve boss space and keep refuge interiors safe.

| Site | Beat | Group | Points | Cue | Approach, trigger and bypass |
| --- | --- | --- | --- | --- | --- |
| L1 | M09B | 3 Walker | 3 | oar | Boathouse steps → sound of hull on ramp. Push from the reed side and leave the dry landing open. Keep deep water empty until M10. |
| L2 | M12B | 2 Wader, 1 Walker | 5 | pontoon | Outer piles → loose floating joint. Use fixed planks to bypass. Stop the approach group before B02 takes the throat. |
| L3 | M10C | 2 Wader | 4 | deep | Two hems below bilge ladder. Show bubbles in order as the book lifts. Back out on the shallow shelf or climb to the cabin. |
| L4 | M11C | 2 Wader, 2 Walker | 6 | sluice | Open sluices → dial platform. Send one Wader per opening. Walkers stay on the lock wall. Retreat by eel racks. |

### B10 · The Wax Keeper · S08 · L3

`p5_boss_b10_waxkeeper.glb` · `b10_1` through `b10_3` · Optional hunt. Save before each phase.

A customs officer still crosses the deck to stamp packages. Two parallel gangways, a movable parcel trolley and a locked passenger door surround the mast.

1 · Time the officer’s stamping cycle, telegraphed by a raised red sleeve for 1.4 s. Slip a blank docket into the office tray. 2 · Roll the trolley under the mast to collect a packet. Lock the officer inside the office or split the blocking stamp board for 160 damage. A fall returns the packet to the trolley. Yara can now witness the cable or escort the workers.

### B02 · Net Mother · M12 · L2

`p5_boss_b02_netmother.glb` · `b02_1` through `b02_3` · Main route. Save before each phase.

A drowned dock worker trails cork floats and hooked nets in a broken rectangle of three pontoons. Give every corner a ladder. Keep one white lifering in view from water level.

1 · Follow a moving line of bubbles, then step off the marked plank before a 1.3 s upward sweep. 2 · Pull two different mooring handles after a missed sweep. Each exposes one side to a wader. S07 can seal a lane or add a recovery. 3 · Raise the taut net and cut it loose to drift away or hit the two float knots for 90 damage apiece.

A missed grapple costs 15 health and returns control at a ladder. Save at the second handle. Reward safe ferry transfers, the truck route and a belt of cold flare sticks.

## Mission staging

Pins show where the action resolves. Follow the full route between pins. Preserve travel dialogue and resume interrupted speech only when safe.

### M09 · No wake · K2–L1–L2

| Beat | Pin | Action |
| --- | --- | --- |
| M09B | L1 | Push a skiff through a boathouse and learn how a wake carries. |
| M09C | L1 | Cross reed channels, cutting a floating net or landing at a fish market to go around. |
| M09D | L2 | Match the receipt to a boat now serving as a roof over a shelter. |

### M10 · In the hold · L2–L3

| Beat | Pin | Action |
| --- | --- | --- |
| M10A | L2 | Talk a dock guard into opening the salvage cage or reach its skylight. |
| M10B | L3 | Traverse the grounded boat from cabin to bilge, lifting a hatch for light. |
| M10C | L3 | Identify the first waders by bubbles and salvage the sealed transfer book. Inez reads the first fever log. Only Lev stayed human on his intake sheet. A compass points to R03. |
| M10D | L3 | Press its clean pages against the glass. |

### M11 · Six feet of clearance · L3–L4

| Beat | Pin | Action |
| --- | --- | --- |
| M11A | L3 | Mark high water from three accessible posts. |
| M11B | L4 | Choose the exposed lock wall or the eel racks to carry the float key. |
| M11C | L4 | Turn a mechanical tide dial as waders climb through open sluices. |
| M11D | L4 | Rescue a lock hand who confesses that the receipt arrived by truck. |

### M12 · The ferry stands still · L4–L2

| Beat | Pin | Action |
| --- | --- | --- |
| M12A | L4 | Return at dusk across freshly exposed mud. |
| M12B | L2 | Assemble a crossing from two floating sections, with a chain as the loud option. |
| M12C | L2 | Clear B02, the Net Mother, from the pontoon throat. |
| M12D | L4 | Raise a road bridge for the settlement and take a tow to East Works. |

## Side stories and discoveries

### S07 · The borrowed net · Ota · L1–L4 after M09

**Field scene** · Find an eel net underwater by sound and haul it past the old fish scale.

**New prop and staging pass.** Float a slack net between two brass rings. Animate submerged weights against a scale post. Show the sealed lane or a coiled lifeline on each ladder.

**A** · Rig it as a pontoon barrier. Block one wader lane.

**B** · Cut it into rescue lines. Get a free recovery on a missed crossing.

### S08 · A name in wax · Yara · L3–L2 after M10

**Field scene** · Trace a sealed packet to the ferry mast. Defeat or trap B10 to recover its wax witness seal.

**New prop and staging pass.** Red wax catches a mast-shaped shadow. Transfer the recovered seal to a brass chain at Yara’s collar. Stamp the certificate or tie dock ribbon to the guide.

**A** · Ask Yara to countersign the rescue. Earn WITNESS.

**B** · Pledge dock autonomy. Ferry workers guide one group under cover.

**R03 · M10 · L3 · Grounded boat**
A compass leans toward an empty locker. Read the reflected number and open its matching drawer. Reach the dry cabin from the skylight. Reward · 1 facet.

**Features** · B02 Net Mother at L2 (M12)  /  B10 The Wax Keeper at L3 (S08)  /  R03 at L3 (M10)  /  Dry crossing at L4  /  Float test at L2

**Secret** · L4 · Tide clock. The lock mural shows a fish under a yellow tooth. Turn the dial until the tooth meets the fish and follow the exposed plank. Find a waterproof field notebook.

**Local joke** · L1 · Sit in the beached skiff and row in place. Ota calls out the shortest crossing on record.

Float test · L2 · Ota drops three sealed floats. Using two directional gates, guide at least two to the correct colored and numbered slip in one tide cycle. · The skiff gets a painted name. An untimed option advances one current step per input.

## Residential addresses

Approximate centers from atlas offsets. Reconcile with [script differences](Home-check.csv) before laying foundations.

| ID and resident | From threshold | E, N | Kit | Clue and action |
| --- | --- | --- | --- | --- |
| L01 · Dock witness | L2 · 90 m southwest | 6786, 1436 | Flood house · Authored | A jacket sleeve stitched with sealing wax hangs above a tide line. Compare wax impressions for the packet hunt and dry a witness card. |
| L02 · Net mender | L1 · 140 m east | 6360, 950 | Flood house · Adapted | A hairbrush is being used to space knots. Repair a snag to open an alternate exit onto the dock. |
| L03 · Ship cook | L3 · 110 m south | 7390, 450 | Flood house · Adapted | Spoons mark the water level along the kitchen skirting. Remove the noisiest before a wader crosses underneath. |
| L04 · Lock assistant | L4 · 180 m west | 7530, 1280 | Flood house · Adapted | A wooden fish on a bedroom mobile points toward the sluice. Spin it to see its painted yellow tooth and hear the lock clue. |
| L05 · Flood evacuees | L2 · 130 m north | 6850, 1630 | Flood house · Damaged | A bathtub is lashed into a makeshift cargo boat. Float a crate of blankets to the dry steps. |
| L06 · Lantern maker | L1 · 160 m southeast | 6333, 837 | Flood house · Damaged | Dented lamp shades cover a collapsed pantry window. Hang one over the jetty lamp to cut glare and reveal the waterline. |

## Equipment and transport

First placement or example stock. Preserve the signature finds above. Put supplies in matching storage, fittings at benches and protected gear at handoff points.

| Item | Place | Access |
| --- | --- | --- |
| IC07 · stun | L1 | local search |
| IC16 · flare pistol | L1 | local search |
| IC19 · dock hook | L2 | local search |
| IC27 · filter | L5 | local search |
| IC30 · line launcher | L3 | M10 · Ota |
| IC38 · flare refill | L1 | local search |
| IC44 · rubber grip | L2 | local search |
| IC49 · wading boots | L4 | local search |
| IC54 · cold flare stick | L2 | local search |
| IC65 · Ferryman F2 | L4 | after M12 · dry locker |

| Base | E, N | Vehicle or wildlife |
| --- | --- | --- |
| L1 | 6248, 936 | p6_art21_rowable_skiff.glb |
| L2 | 6874, 1482 | p6_art21_pontoon_mooring.glb |
| L2 | 6826, 1482 | p6_art21_pontoon_mooring.glb |
| L2 | 6874, 1518 | p6_art21_pontoon_mooring.glb |
| L2 | 6826, 1518 | p6_art21_pontoon_mooring.glb |
| L3 | 7390, 560 | p6_art21_grounded_tug.glb |
| L4 | 7722, 1266 | ANIM_RiverEel_L4.glb |

Complete the eight searchable vehicles at roadside pullouts. Count named vehicles of matching type above once. Keep drivable vehicles separate. Use stripped hatchback variants for both cars.

L1 delivery van · L2 car A · L3 car B · L4 taxi · L1 ambulance · L2 flatbed truck · L3 salvage truck · L4 maintenance jeep.

## Return and acceptance

M11 exposes mud and a low crossing. M12 raises the bridge. Keep the cabin skylight and the high rack route after the water changes.

Proposed shortcut    /    Boathouse ladder to the boat roof     •     Local event    /    Floating bags

Beach the loaded skiff at each pier, fall from the pontoon, then revisit at low water. Verify one cargo record, one witness seal and reachable mast.
