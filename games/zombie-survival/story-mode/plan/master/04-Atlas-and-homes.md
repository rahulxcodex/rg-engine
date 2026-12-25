# The scale of Karst Valley

Two public comparisons support an approximate benchmark. SocialCompare lists Kyrat as 6.77 by 6.77 km, about 45.83 km². GamingBolt describes Far Cry 4 as roughly the same area as its 46 km² predecessor. Neither establishes official walkable land. Map borders, water and steep ground can change what a player can reach.

Choose an 8 × 6 km planning rectangle, or 48 km². The 30 × 30 alternative covers 900 km², 18.75 times as much ground. Reserve 6 km² for cliffs, deep water and scenic edges. Target about 42 km² with traversal, including shallow water and skiff routes. Measure actual reachable area on the finished navigation mesh. Caves and interiors overlap the footprint.

## A street inside a much larger place

The production branch describes one 160 × 160 m arena, 0.0256 km². The proposed rectangle covers 1,875 such footprints. Keep Sector 07 centered at 1 km east, 1 km north. Add local X in kilometers to east and subtract local Z in kilometers from north. West Road spawn becomes (0.944, 0.964), the pad (1, 1) and the clinic center (0.959, 0.959). Preserve the clinic doors at local Z 36 and 46. Keep the original five-wave arena as a separate ruleset.

## Reading the atlas

The southwest corner is (0, 0). Each letter covers 2 × 2 km. North is up. Each numbered anchor has two entries, a reason to visit and a signature find in Locations.csv. The four anchors in each district connect in a walking loop 1–2–3–4–1 with a shorter 1–3 link earned when its main route is solved. Show shortcuts with a double stripe. Open a dry cot at each refuge. The district pages specify additional spaces between anchors.

Every 120–220 m on primary footpaths add a meaningful decision such as a locked yard, a sight line, tracks, a tool cache or an alternate crossing. Leave intentional long vistas on the ridge. Avoid repeat interiors on adjacent blocks. Audit each main travel leg in both directions with map pins off.

## Scale references

SocialCompare · Video Game Maps · socialcompare.com/en/comparison/video-game-maps

GamingBolt · The 50 Biggest Maps in Video Games of All Time · page 22 · 20 February 2019. Full links and revision references are in the source notes.

# Routes that remember

| Cross-district edge | Unlock and evidence in the world |
|---|---|
| I4–J1, J2–K1, K2–L1 | Open the clinic fence in M02, the coal passage in M05 and the freight gate in M08. New orange signs mark each. |
| L4–H1, H3–G1, G2–F1 | Raised bridge after M12, rooftop cable walk in M14, hotel shutters at M15. |
| F4–E2, E4–A1, A4–B1 | Survey trail in M17, dry shaft in M18, high path at M21. Each keeps a lower walk back after power loss. |
| B4–C1, C4–D1, D3–H4 | Firebreak in M23, crest bridge in M25, penstock in M26. High hotel footpath replaces exposed mud at spill warning. |
| G3–F3, F3–J4, J4–K3 | Witness route in M30, cart overpass in M31. Open both lanes for the return. |
| I2–E1, E1–A3, G2–K2 | M34 relief bypass and quarry lift. Exchange freight link starts with the trial train in M32. |

## Ways to travel

A foot crossing at 4.7 m/s takes about 28 minutes straight across eight kilometers before obstacles. A practical 1 km walk at 3 m/s is 5½ minutes. Give the first long return a shortcut. After M06 let Lev signal a rail cart K2–J1–I2. After M12 extend through L2 and H1. M32 joins all visited refuges via scheduled transfers. Show the vehicle and two lines of conversation, with a skip after boarding. Advance daylight by the route distance at its travel speed. Never skip an active pursuit or a loaded escort.

Road travel uses marked, continuous stretches of West Road, the southern market road and East Works bypass. Restrict heavy vehicles to roads with adequate clearance. The foot network works without fuel. The skiff uses L1, L2, L3 and L4 moorings. M37 opens a supervised cable staging transfer. A test car cannot evacuate passengers until all three safety conditions are met.

## Streaming proposal

Use 250 m sectors, 32 × 24 across the rectangle. Keep a 3 × 3 neighborhood live on foot and preview the next two along the velocity vector. Major interiors get vestibules and independent light data. Save moved crowds as count, type, destination and last crossing. Never unload an occupied car, active pursuit or a quest mechanism mid-motion. Treat the first nine sectors as a performance experiment. A whole-valley single file is an unproven packaging assumption.

# The house in which time stopped

> First environmental prototype   /   I4, the line worker’s cottage. Give a stranger enough evidence to tell who lived here, what interrupted dinner and how to get out.

## A connected floor plan

Use a 10 × 12 m plaster cottage. North faces the yard. Enter from the south through a mudroom with wet boots, a raincoat, a fuse panel and a short bench. Left is a sitting room with a copper cup hanging by the radio. Right is a kitchen where the cooker is cold and two bowls have skins on the soup. A pair of low hatches connects the rooms across the mudroom bench. The rear hall joins the pantry to a bathroom and the back door. Stairs from the hall reach a bedroom, a narrow sewing room and a window onto the shed roof.

A ceramic patch on the kitchen floor matches shards under the table. One chair lies by the front door with a telephone line tied to its leg. Follow it upstairs to the bedroom. Its owner has rigged an inexpensive alarm and escaped across the roof, leaving a crescent of flour on the sill. A later visit finds fresh boot prints going in. Deni has come home.

## Five minutes of possible play

| Place | Quiet choice | Costly alternative and world change |
|---|---|---|
| Porch | Read a scratched bell plate and knock twice. | Force the swollen door. The latch can no longer keep walkers out until repaired. |
| Kitchen | Take the ladle off the line before opening a drawer. | Pull hard. Metal clatters and a sleeper outside approaches the window. |
| Sitting room | Turn the volume down to listen privately. | Leave it high as a decoy. An answering call comes from a different cottage. |
| Stair | Step across a loose tread by its darker nail heads. | Let it creak to draw an upstairs watcher down, then go out the serving hatch. |
| Bedroom | Return Deni’s meter to its case for a later repair. | Borrow it to reveal the shortcut now. Deni asks for it at the next meeting. |

## What stays changed

Persist each door angle band, latch, broken pane, open drawer, alarm, power state, meter owner, looted slot and refuge occupancy. Re-entry restores the room before the camera sees it. The final tableau depends on those facts. If the player took the meter, the repaired receiver sits unfinished beside a handwritten IOU.

# Build rooms around people

## Housing program

Target 72 fully enterable homes. Homes.csv specifies a household, location and interaction for each. Put six in every district as a mix of worker quarters, flats, cabins or family homes. Per district build one authored residence, three adapted homes and two damaged homes. Additional inaccessible shells need a visible reason such as collapse or flood. Mark occupied private space before entry. No repeated dead handle with a search prompt.

| Household and placement | Connected spaces and evidence | Action and alternate exit |
|---|---|---|
| Two-up cottage · I, J | Mudroom, kitchen, sitting room, pantry, bath, bedrooms. Hand-me-down gloves dry above the heater. | Read a meter, reset a bell or climb from the sewing room to the shed. |
| Rail lodging · K, H | Boot wash, shift kitchen, bunk aisles, lockers, washroom and back stoop. Only the night beds are still made. | Match locker stamps. Pull a folding partition into cover. Leave by coal ramp. |
| Flood house · L, C | Water line in a downstairs shop. Upstairs kitchen, net loft, sleeping alcove and deck. | Lower a dinghy, hang nets to slow pursuit or jump to the next deck. |
| Walk-up · F, G | Vestibule mail, distinct flat doors, galley, living room, bath, balcony and roof tanks. | Hear a neighbor through a vent. Trade on the landing. Climb the fire escape. |
| Quarry terrace · E, A | Shared wash yard, boiler, family room, pantry, bedroom and angled rock cellar. | Divert steam, shove the coal bin or take the cellar connection. |
| Keeper cabin · B, D | Weather vestibule, instrument desk, kitchen, paired bunks and underfloor store. | Pull storm shutters, light the porch or crawl beneath the generator grating. |

## Modular Blender kit

Work on 0.25 m snaps. Model interior and exterior faces, deep reveals, lintels, pipes, wiring, skirting, door leaves, window sashes, breaker boxes, stairs with under-stair volumes and weathered roof backs. Fit plumbing vertically. Each room gets one use, one human trace and a clear path. Vary occupation, income, repairs, season and interruption before swapping colors. Give each authored house a unique skyline and domestic object.

Aim for a 1.1 m clear opening, 1.25 m circulation and at least one 1.5 m turn near the exit. Verify the 0.43 m player radius, companions, wide enemies, sight rays, vault links, hands reaching both hinges and furniture collisions. Every occupied floor needs two exits, an accessible alternate route and cover that survives low detail.

# Cars with a history

The existing West Road car at local (−59.5, 21) has seats, fitted doors and stripped glass. Other cars use simpler box construction in world.js. The present interaction path targets nearby pickups. Preserve that car’s open window geometry. Make it a stranded clinic worker’s hatchback with a ferry chit, a cracked mirror, a coat used as a seat cover and one muddy rear wheel.

| Focus point | Player action and feedback | Persistent result |
|---|---|---|
| Driver door | Look through the missing window, reach in to lift the pin, ease open or kick it wide. Check swing space. | A soft click or loud impact. The swung door blocks the passage until moved. Fingers meet the actual handle. |
| Cab | Sit, look around, flip the visor for a photograph, open the glove box and read the duty card. | Find an address in I3. Dash clock shows when the car died. A spent compartment stays open or empty. |
| Wheel and stalk | Tap horn, hold for two seconds, flash lamps, run wipers, use hazards or play a stored radio call. | Charge drains. Lights draw attention at night. An outside survivor can reply. A flat battery clicks once. |
| Hood | Pull release from inside. Prop the hood, inspect condition, take or fit a cell, repair a belt with workshop parts. | Battery powers the PA or car, never both. Starting feedback distinguishes empty tank, missing part and dead battery. |
| Rear hatch | Use the duty key in the coat or pry the bent latch. Slide a first-aid box under the cargo net. | Pry noise carries 20 m. A broken lock cannot secure shared storage until repaired. Cargo persists by vehicle ID. |
| Outside | Brace at a push point and roll a stalled car downhill into a marked stop. Break intact side glass on other vehicles. | Route, sound, cover, shards and navigation update together. No repeated smash reward. |

## A small unscripted rescue

Take the car’s cell to power Inez’s shutters. A later horn attempt produces only a click. A runner enters the lane. Lev can roll the car across it, duck into the trunk’s open sight break or trade for a battery and use the horn. When Deni returns from I4 he recognizes the coat and asks who got the power. The player answers with the world they left behind.

# Driving and physical interactions

## Fleet rules

Place one recoverable hatchback at I1, a harder-to-repair utility van at H1 and a high-clearance service pickup at E1. Each needs its key or a signed handover, charge, fuel and working running gear. Eight additional searchable vehicles per district include a delivery van, two cars, a taxi, ambulance, flatbed, salvage truck and maintenance jeep. Mark stripped wrecks with removed wheels and an inspection label. All searchable cars support doors, storage and inspection. Dashboard functions require power.

| Vehicle | Tank and range target | Tradeoff |
|---|---|---|
| Hatchback | 12 units at 1/km · 12 km | 50 km/h cap, four cargo slots, easy parking, poor on flooded roads. |
| Van | 16 units at 2/km · 8 km | 42 km/h, ten slots, slow reverse, loud side door and a portable bench. |
| Pickup | 15 units at 1.5/km · 10 km | 45 km/h, six slots, climbs quarry grades, exposed cargo can rattle. |

Use progressive acceleration and braking, camera-independent steering, reverse lamps, suspension compression, seat-height views and a low-speed parking assist. Mud extends stopping distance, flat tires pull toward damage and engine heat brings smoke before failure. Collisions trade speed for damage. No instant car explosions. Reject exits facing walls, use the other front seat or roof hatch, and offer a safe recovery to the last turnout when genuinely wedged. Move cargo with the vehicle. No fast travel while pinned.

## Interaction language

At 1.8 m show one high-contrast verb. A tap performs a normal action. A held alternative slows a door or reveals force options with noise preview. Use reachable hand targets, object-specific sounds and material response. A locked door shows a chain, keyhole or live reader. Push chairs and light carts within bounded lanes. Carry a crate with both hands, lower it to shoot or hand it to an ally. Close curtains, open cupboards, turn taps, fill a flask, switch lights, mark danger, sit by a stove, patch a pane and barricade a door. Cosmetic books and dishes stay still unless deliberately authored as props.

## Proof before multiplying

Build one furnished cottage, one parked car, a 500 m wet road and a working turnoff. Have testers enter, loot, distract, repair, drive, reverse, store and return after a save. Check mirrors or a clear rear camera, day and night instrument contrast, bullets through empty panes, passengers, ramp contacts, stuck recovery and streaming during a turn. If driving fails its performance test, retain the interactions and fixed transfers while the road system is revised.
