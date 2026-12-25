# Karst Valley

A five-phase production plan for the entire Second Bell campaign. Blender world building and RG Engine rendering. Planning only. Contains spoilers.

Build the street where Lev first hears his own all-clear. Follow its wires to the railway, the drowned port, the quarry and the dam. Bring the player back to that same clinic after the evacuation, with every choice still visible.

Read the district letter with the landmark number. The atlas uses the southwest corner as its origin. See the companion PDF for the clickable valley and district diagrams.

North row A Crown Mine, B Pine Line, C Lake Vela, D Spill Crown. Middle row E Chalk Step, F Civic Steps, G Crosswire, H East Works. South row I West Road, J Ration Row, K Rail End, L Reed Port.

## How the work is divided

Each phase delivers one eight-hour act. The first four build the valley. The fifth changes how the player can move through it and where each person ends up.

| Phase | First build | Missions | Cells | Sites | Homes | Side jobs | Effort |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | I J K | M01-08 | 192 | 12 | 18 | 6 | 25% |
| 2 | L H G F | M09-16 | 256 | 16 | 24 | 8 | 23% |
| 3 | E A B C | M17-24 | 256 | 16 | 24 | 8 | 22% |
| 4 | D + returns | M25-32 | 64 | 4 | 6 | 2 | 16% |
| 5 | All revisited | M33-40 | 0 | 0 | 0 | 0 | 14% |
| Total | 12 districts | 40 | 768 | 48 | 72 | 24 | 100% |

### How to budget the work

The percentages are proposed shares of total team effort. Phase 1 pays for the tools and shared kits. Phases 2 and 3 build the most terrain. Phase 4 carries rail, dam and crowd simulation. Reserve the final 14% for changed rooms, escorts, endings and cross-map testing. Re-estimate after measuring the first working hour, one accepted home and one complete sector.

### How to read the quantities

A cell is a 250 m square address, including water and scenery. Each district contributes 64 cells, four landmarks, six homes, one refuge, eight searchable vehicles, two side stories, a secret and a joke. Count each item when first built. Return visits change the same objects. The 24 optional jobs add 14 hours to the 40-hour route.

### Where to find the work

03  Crossings and transport unlocks

04  The first playable street

05-09  Phase briefs and mission tests

10-21  District maps in build order

22  Ten journeys to prototype

23-24  Blender gaps and production schedule

25-26  Rendering, saves and Resonance

27-28  Departures and release tests

29  Valley crossing map

30  Land use by district

**Use the tracker alongside the atlas**

Start with Work and Gaps. Filter by phase, then locate the relevant rows in Landmarks, Homes and Cells. Record the build and a review link against each acceptance test. Only approve a district after a return visit from its neighbour.

## The 18 district crossings

Use four walking links per district in the order 1-2-3-4-1. After the local route is solved, open a double-striped 1-3 shortcut. The 48 links, 12 shortcuts and 18 crossings give 78 route checks.

| Opens | Link | Feature | What must remain possible |
| --- | --- | --- | --- |
| M02 | I4-J1 | Clinic fence | Paint the district arrow on the open leaf. Stage a garden lane for stretchers. |
| M05 | J2-K1 | Coal passage | Show the ladder above the flood line if the tunnel fills. |
| M08 | K2-L1 | Freight gate | Open a siding to the landing. Keep L1 beyond the Phase 1 test boundary until Phase 2. |
| M12 | L4-H1 | Raised road bridge | Give the tow a berth and a protected pedestrian edge. |
| M14 | H3-G1 | Rooftop cable walk | Offer the service lift and an accessible landing if the roof is missed. |
| M15 | G2-F1 | Hotel shutters | Open the laundry route for a denied front entrance. |
| M17 | F4-E2 | Survey trail | Stage Kim at E1 on the outward journey. Keep the low path in both directions. |
| M18 | E4-A1 | Dry shaft | Show falling water and paint return arrows below the fan duct. |
| M21 | A4-B1 | High path | Land below the chairs and keep the service cabin foot return. |
| M23 | B4-C1 | Firebreak | Show the hotel above the spill line before removing the mud route. |
| M25 | C4-D1 | Crest bridge | Set a drum layby and a safe turn for the return crew. |
| M26 | D3-H4 | Penstock | Match stairs and basket landings. Preserve a lit service stair. |
| M30 | G3-F3 | Witness route | Rejoin from the G1 detour. Keep a clear path to the delivery hatch. |
| M31 | F3-J4 | Cart approach | Stage the first green flag and a bus bypass. Leave both lanes open. |
| M31 | J4-K3 | Cart overpass | Reserve the second turn and regroup point outside baggage. |
| M32 | G2-K2 | Exchange freight link | Link safe stops when the trial resolves. Resume at the last complete stop. |
| M34 | I2-E1 | Relief bypass | Open the three snags in sequence. Keep a walking path past each. |
| M34 | E1-A3 | Quarry lift | Show dry switchbacks and the shelter heat outlet if the lift fails. |

### Transfer rules

After M06 run the K2-J1-I2 cart. After M12 extend to L2 and H1. After M32 connect visited refuges by scheduled transfers. M37 adds supervised cable staging. Board visibly, advance daylight by travel time and allow a skip only after boarding, without pursuit or a loaded escort. Keep passengers off the test cable.

**Build both ends**

Stage each gate with a departure point, a safe landing, a fallback and a return view. Test the K2 freight gate at M08, then test its full connection when L1 exists. The last two links stay closed until M34.

## Prove the street before expanding

Sector 07 is a 160 × 160 m starting area. Preserve its original survival rules and geometry. Add a separate story state that can persist beyond the square.

### Survey from the helipad

Use southwest (0, 0) in metres. East = 1000 + local X. North = 1000 - local Z. Spawn at (944, 964), place the pad at (1000, 1000) and center the clinic at (959, 959). Keep the two door planes at local Z 36 and 46.

### Test a moving window

I1 is in X03Y03. I2 sits on the X04Y04 boundary. I4 is at (1690, 1400), in X06Y05. A fixed three-cell span cannot include columns 3 and 6. Walk the garden line with a moving 3 × 3 window and preload the next two cells.

I01 is Deni’s house near I4. Its provisional center is (1626, 1336). Keep the full-size cottage in place for the streaming test.

| Test | Blender setup | RG Engine observation |
| --- | --- | --- |
| 1   Intake | Open glass at the stranded car, real latch, service hatch, patient tray, case, cup and a pharmacy alternate. | Take the pack. Try quiet and loud entries, then the pharmacy. Grant R01 and Knock exactly once. Recover a lost case below intake. |
| 2   Sound | Place cones at I1 and I2. Set up four walkers, a two-wall occlusion test, matching graphic pulses and a drainage dip. | One sees Lev, two investigate the noise and one stays behind both walls. Restore the moved crowd on return. Repeat muted and without powers. |
| 3   Cottage | Build a 10 × 12 m home with porch, kitchen alarm, two bowls, meter, bedroom, sewing room and shed roof. | Ask three first-time visitors to identify the resident from two clues and find two exits without prompts. Check the missing meter and damaged latch on reload. |
| 4   Drive | Put the hatchback at local (-59.5, 21). Make a 500 m wet road, a turnout, one stuck door and working storage. | Start with 45% charge and two fuel units. Test horn, battery removal, reverse, stuck recovery, cargo and wet braking across a cell seam. |

**Exit test**

Complete three out-and-back runs with no lost items, duplicate grants, visible gaps or collision changes. If driving is over budget, keep the searchable car and scheduled transfers while revising streaming. Never move I4 into the test street.

## West Road to the railway

Fix the grid, prove one street and follow the false all-clear to the train. The discrepancy between 72 meals and 48 seats must be visible before the roster explains it.

Phase 1   The wrong voice   M01-M08    /    480 min    /    25% proposed effort    /    IJK    /    192 new cells

### 1.1 Start with the whole valley / World design and technical art

Set the southwest datum and reserve all 768 cells in a light index. Mark the 48 anchors, scenic margins, rail grade, flood planes, crest, bowl and all 18 crossings before sculpting. Draw low-detail distant ridges and a blocked far end for each unfinished seam.

### 1.2 Prove one connected street / Environment and gameplay

Reproduce aim, throw and reload cases first. Build the clinic, parked hatchback, I2 pad, Deni’s I01 cottage near I4, one PA pair and a 500 m wet road with a turnoff. Test R01 and four walkers. Move the live window to the cottage. See page 04.

### 1.3 Extend west to east / Level design and narrative

Complete I3, open the clinic fence, then build the J1 pantry, freezer and attic power choice. Connect the J2 coal chute to K1. Open a K2 cart after M06. Build K3 and K4 before animating the Conductor’s yard. Test the freight gate to the L1 boundary.

### 1.4 Prepare the next act / Art and QA

Dress 18 homes and 24 searchable vehicles plus the hatchback. Deliver the first four infected, R01 and R02, S01-S06, two table games and B01. Reserve K1 moving-car sockets, the K2 departure board and blackout versions of the clinic lights.

| Mission | Route | Min | Key change to build and test |
| --- | --- | --- | --- |
| M01  Take a number | I1-I2 | 45 | Frame the car, linen hatch and wind-up phone. |
| M02  Dead air | I2-I4 | 55 | Run the garden cable to two working cones. |
| M03  Someone else’s dinner | J1-J3 | 60 | Open the pantry through awnings and freezer glass. |
| M04  Half a street of light | J3-J4-I3 | 65 | Switch one feed and revisit the chosen room. |
| M05  A bell with no rope | I3-J2-K1 | 55 | Match the two taps, gutter and chute ladder. |
| M06  Uncoupled | K1-K2 | 70 | Release brakes and provide a tug bypass. |
| M07  Blue pencil | K3-K4 | 60 | Match 48 tags to the roster and call Saye. |
| M08  Mind the gap | K4-K2 | 70 | Clear the yard and expose the freight receipt. |

**Phase 1 acceptance**

Finish M01-M08 with S01-S06 skipped, then completed. Require both power states, one successful environmental B01 solution and reliable return saves. Stop replication if door pursuit, the moving nine-cell test or input parity fails.

## The flooded town

Follow the missing fares across the water, through the mill and into the hearing. Ana answers the call. The city must change in response to the decision to publish or seal 24 names.

Phase 2   Second shift   M09-M16    /    480 min    /    23% proposed effort    /    LHGF    /    256 new cells

### 2.1 Test water before the port / Environment and physics

Start at the K2 freight gate. Build L1-L4 as one height-controlled water test, with four landings, one dry rescue ladder per danger point and independent tide states. Prove the skiff, B10 packet recovery and the B02 pontoon before decorating reeds.

### 2.2 Carry evidence into the mill / Level design and art

Open the raised bridge and extend the cart through L2 to H1 after M12. Match lamp sockets to the convoy. Give H2 both an operable drum and a jammed negative. Reserve rail coupling clearance at H3 and fit the service van at H1.

### 2.3 Connect the upper streets / Gameplay and audio

Load roofs, lift landings and interiors together along H3-G1. Patch three exchanges at G2. Test one-cell remote routing between discovered speakers in the same district. Keep the stored call spool after a drop. Stage the 49th tag at F1-F2.

### 2.4 Hold the hearing / Narrative and QA

Resolve the Usher at F4 with or without the clerk. Change the name wall and crowd, leave the projection key and reserve a dry service exit to E. Finish 24 homes, 32 search vehicles, R03-R04, S07-S14 and the L2 float game. Introduce Wader and Listener.

| Mission | Route | Min | Key change to build and test |
| --- | --- | --- | --- |
| M09  No wake | K2-L1-L2 | 55 | Join submerged rails to the first two piers. |
| M10  In the hold | L2-L3 | 60 | Search the cabin and provide dry bilge recovery. |
| M11  Six feet of clearance | L3-L4 | 65 | Expose lock mud and a manual tide scale. |
| M12  The ferry stands still | L4-L2 | 60 | Rig pontoon handles and raise the road bridge. |
| M13  Paper mill | H1-H2 | 50 | Match lamp, forms and inspection drum. |
| M14  Call waiting | H3-G1-G2 | 65 | Climb to the exchange and preserve a dropped call. |
| M15  Forty-eight hooks | G2-F1-F2 | 55 | Place a disputed tag beside the 48 hooks. |
| M16  Public hearing | F2-F4 | 70 | Move the microphone and change the name wall. |

**Phase 2 acceptance**

Complete the boat, mill and hearing on foot or by required local transport without a repaired road vehicle. Recover every missed crossing, hear or read Ana, revisit all four districts and preserve both NAMES variants. Check the first complete cable eligibility set.

## The quarry and high country

Find the workers, recover the missing words and identify a second way out. Build the low route and its high replacement together so that the spill warning changes a familiar journey.

Phase 3   The cut   M17-M24    /    480 min    /    22% proposed effort    /    EABC    /    256 new cells

### 3.1 Cut the pit in section / Terrain and level design

Block F4 to E1 and the E2 survey line first. Pin the fall scars to real sight lines visible in rain. Test two foot grades and a lift around E3. Place a recoverable pickup at E1. Build the optional B09 kennel before testing the E4 pump and dry shaft.

### 3.2 Find all 24 workers / Animation and gameplay

At A1 remove the receiver. Let ribbons, stripes and soup tins carry the route. Give A2 enough sight and standing room for the whole crew. Run the 65 m lift and B04 with nets. Move the workers once to A3 and restore the receiver.

### 3.3 Rebuild the voice / Audio and narrative

Carry the tray to A4, find the chair clue, then move over the high path to B1. Align the studio double glass, rear editing booth and forked pine. Keep both VOICE outcomes working with broken glass and no sound. Reserve B4 horn arcs for M35.

### 3.4 Raise the return path / Environment and QA

Show the upper walk from C1 before carrying medicine. Drain C3 during B05 without changing the lake level. Advance to spill warning, preserve the kitchen and two dry roofs, and expose C4. Deliver 24 homes, 32 search vehicles, R05-R06, S15-S22, Sleeper and Clinger.

| Mission | Route | Min | Key change to build and test |
| --- | --- | --- | --- |
| M17  Chalk country | F4-E1-E2 | 50 | Align mirror marks from the spoil camp. |
| M18  Everything goes down | E2-E3-E4 | 65 | Balance the cradle and drain the shaft. |
| M19  Leave it here | E4-A1-A2 | 60 | Cross the fan galleries and pass the token. |
| M20  The empty harness | A2-A3 | 65 | Raise two decks and open the roof ladder. |
| M21  Lunch for a ghost | A3-A4-B1 | 50 | Move the chair and reveal the recorder. |
| M22  Room tone | B1-B3 | 70 | Splice the order behind two panes of glass. |
| M23  The high-water mark | B4-C1-C2 | 55 | Compare two flood lines and lift medicine. |
| M24  A town underwater | C2-C3-C4 | 65 | Drain the pool and turn the model upright. |

**Phase 3 acceptance**

Replay M17-M24 without casting. Lose a cradle, break the studio glass, change the water and revisit every earlier secret. All 24 workers must move once. The high hotel path must support a later eight-person escort.

## The dam and the return routes

Connect power to the railway, settle authority and bring residents to muster. One new district unlocks a second use for the factory, flats, baths, market and rail yard.

Phase 4   Two lists   M25-M32    /    480 min    /    16% proposed effort    /    D    /    64 new cells

### 4.1 Close the last district / World and technical art

Connect C4 to D1. Build D2 slack controls, R07 recess and a lower wheel fallback. Run a basket and stair down D3 into H4. Lay out D4, all three gantries and the basin now. Fit six homes, eight search vehicles, S23-S24 and the Bell carrier and Shadow.

### 4.2 Recommission the works / Animation and gameplay

Route rail power through the coil store. Stage the CREW choice, then run the H3 quench bays with and without the S09 crane. Recover a dropped coupling by catch rail. The changed crane exposes the private line used to reach G4 and R08.

### 4.3 Turn streets into an escort route / Narrative and level design

Give G3 both the guide and evidence path. Cross via G1 and the witness link into F3. Stage the CHAIR decision with a steam fallback. Test bedding carts past shops and buses from F3 through J4 to K3. Place green regroup flags before each crossing.

### 4.4 Prove the limit of the train / Transport and QA

Load 48 numbered beds at the rail shelter. Run B07 in an empty trial wagon at K1 using both M27 brakes. Show the stranded coach beyond the broken bridge from K4. Activate G2-K2 and scheduled transfers to visited refuges. Keep escorted travel physical.

| Mission | Route | Min | Key change to build and test |
| --- | --- | --- | --- |
| M25  Thin blue line | C4-D1-D2 | 60 | Read the slack flag and seal the bypass. |
| M26  Borrowed current | D2-D3-H4 | 55 | Chase the alternating lights to the coil store. |
| M27  Work to rule | H4-H2-H3 | 65 | Lead the crew back and choose the brake. |
| M28  Pouring floor | H3-H1 | 60 | Move the coupling across two cooling bays. |
| M29  Party line | H1-G4-G3 | 55 | Trace the handset and resolve the tag. |
| M30  The long table | G3-G1-F3 | 65 | Clear steam and transfer the seal or retain Saye. |
| M31  What we can carry | F3-J4-K3 | 55 | Escort the bedding cart to 48 marked beds. |
| M32  Do not lean out | K3-K1-K4 | 65 | Ride the trial train to the washout view. |

**Phase 4 acceptance**

Reach all 12 refuges, restore the trial run and count 48 residents at muster. Repeat both brake paths, both authorities and a failed cart crossing. Traverse all 16 crossings available by M32. Keep the two M34 links gated.

## Evacuation and the three endings

Bring the two groups to safety through the valley the player changed. Reopen every district for late business, then protect the departure decision and play its cost back at the clinic.

Phase 5   Roll call   M33-M40    /    480 min    /    14% proposed effort    /    12 districts revisited

### 5.1 Rehearse in the dark / Level design and encounters

Return to the pad with the stretcher via rail and lantern cues. Cut three snags on I2-E1 and stock A3 by lift or foot. Apply STEWARD. Turn the B4 horns toward the empty bowl, expose R09 and leave a way back after the horns move.

### 5.2 Move the workers / Gameplay and animation

Use SCOUT to send one group of eight, then two more, through C1 and the high hotel. Persist each service landing and recount at C4. Test ballast and a fallback descent at M37. Enable supervised rail, ridge and cable staging, with no passengers on a test car.

### 5.3 Freeze the right state / Narrative and systems

At D1-D3-D4 expose every missing certificate and fragment before the M38 prompt. Allow free return until confirmation. Write a protected, resumable pre-commit copy, then lock side outcomes and issue minimum equipment on the live branch. Defer the actual departure choice to M40.

### 5.4 End at the same door / Audio, rendering and QA

Run the Choir with a high walkway, manual striker and semaphore. Remove the loop by hand. Mute only PA. Return to K2 with the escort, confirm one valid outcome and play its errand. Change I1, hang the cup and allow the final reply or a quiet exit. Verify all district packs offline.

| Mission | Route | Min | Key change to build and test |
| --- | --- | --- | --- |
| M33  The dark rehearsal | K4-J2-I2 | 55 | Carry a volunteer through the blackout. |
| M34  A place for winter | I2-E1-A3 | 65 | Open the bypass and fit the winter alcoves. |
| M35  A sound check | A4-B2-B4 | 60 | Turn the horns and watch the bowl fill. |
| M36  In single file | B4-C1-C3 | 60 | Count three groups along high hotel walks. |
| M37  The other shore | C3-C4-D1 | 50 | Test ballast and show missing certificates. |
| M38  Last requests | D1-D3-D4 | 60 | Print the plan and preserve a return save. |
| M39  The voice of Karst | D4-D2-D1 | 75 | Release the gates and silence the voice. |
| M40  Count them out | D1-K2-I1 | 55 | Confirm the departure and return the cup. |

**Phase 5 acceptance**

Finish with zero side jobs and without casting. Prove all eight certificate combinations and three playable departures, 72 unique destinations, protected return and independent endings. Pass performance, recovery, accessibility and survival checks on pages 27-28.

## I   /   West Road

Wet slate asphalt, cream render, green clinic sign, double pines.

District I     Phase 1     Refuge I1

### Ground plan

Frame the green clinic sign through the empty car window. Branch the pad crossing into bumper cover and a drainage dip. Thread a grounded line through three blind garden windows to the cottage.

### Return visit

Keep car position, broken latch and battery owner. M33 returns with lantern marks. At M40 use the same shutter and hook for all three clinic outcomes.

Proposed shortcut    /    Rear clinic path to the wash yard     •     Local event    /    Trapped driver

| Landmark | E / N (m) | Two entrances | Interaction | Find |
| --- | --- | --- | --- | --- |
| I1  West Road clinic | 959 / 959 | North or south door | Pass the case | Medkit |
| I2  Sector 07 pad | 1000 / 1000 | West or east gap | Wind the phone | Pack |
| I3  Blue laundry | 480 / 1530 | Garden or attic | Change the feed | Cloth |
| I4  Line cottages | 1690 / 1400 | Porch or cellar | Trace the PA | Wire |

### Six homes    /    Two-up cottage

I01  Deni’s line cottage near I4. Flour on a sill, wet boots and a trip line tied to a chair. Disarm the kitchen bell, inspect the meter and leave via the sewing room.

Build kit    /    Cream enamel, linen hatch, two cups, badge, handset, battery clamps, missing window, laundry drums, alarm line and split cuff.

| Placement | Story and interaction register |
| --- | --- |
| Side jobs | S01 The last jar (M01 to M33)  /  S02 No fixed address (M02 to M33) |
| Features | R01 at I1 (M01)  /  The hollow horn at I1  /  Two taps at I1 |
| Secret | I3 · Lost wash. An embroidered shirt has a numbered hem. Find the matching drum and turn the wheel to the stitched knot. Recover a family photo and 8 tickets. |
| Local joke | I2 · Stand on the quiet pad for exactly five seconds after M08. The dispatcher says “Too early.” A tiny paper helicopter drops from the board. |

**District test**

Take the battery to the shutters and try the horn. Revisit after a district load. Check the click, cable power, shifted walkers and missing cell together.

## J   /   Ration Row

Dull orange awnings, bread flour, painted freezer doors.

District J     Phase 1     Refuge J1

### Ground plan

Step the awnings down a sloping shop lane. Link the coal grate to the attic circuit. Separate the freezer sight line from the refuge and leave two cart turning bays.

### Return visit

POWER leaves one service dim. At M31 move stalls aside for bedding. At M33 replace mains guidance with shutter symbols and lamp marks.

Proposed shortcut    /    Pantry service lane to cold storage     •     Local event    /    Midnight queue

| Landmark | E / N (m) | Two entrances | Interaction | Find |
| --- | --- | --- | --- | --- |
| J1  Ration hall | 2360 / 1190 | Awnings or queue | Sort date stamps | Ration |
| J2  Tin alley | 2880 / 440 | Tunnel or arcade | Tap a pipe | Scrap |
| J3  Cold store | 3230 / 1560 | Roof or storeroom | Start the freezer | Boost |
| J4  Transformer row | 3700 / 880 | Attics or court | Choose a live feed | Cell |

### Six homes    /    Two-up cottage

J01  Baker’s upstairs flat near J1. A tiny bread oven feeds the adjoining kitchen through a hatch. Send a warm ration to the queue or use the hatch to retrieve the baker’s ledger clue.

Build kit    /    Date stamps, 72-meal ledger, scale, glass partitions, three shutters, pipe striker, freezer motors, switchgear and a jammed trolley.

| Placement | Story and interaction register |
| --- | --- |
| Side jobs | S03 Cold supper (M03 to M31)  /  S04 The rain register (M04 to M15) |
| Features | R02 at J2 (M05)  /  Two for one at J3 |
| Secret | J1 · Missing loaf. The baker’s ledger is one loaf short every Thursday. Weigh the display loaf against a tin. A hidden bread drawer contains the stove’s coffee mug finish. |
| Local joke | J2 · Throw an empty bottle into the sorted glass bin. A handwritten scorecard updates from zero to one. |

**District test**

Shatter the cold room glass. Escape via its shutter, recover the ledger in the till, then take the bedding cart past both corners without clipping the decoy.

## K   /   Rail End

Galvanized sheds, red baggage, black wheel grease.

District K     Phase 1     Refuge K2

### Ground plan

Place the dispatch perch above parallel tracks, a diagonal bridge and a short underpass. Keep reversing lights visible while crouched. Separate the moving siding from the boarding queue.

### Return visit

M08 moves the train and opens freight. Reserve the K1 moving test car for M32. M40 reuses the platform, crew aisle and seat board.

Proposed shortcut    /    Ticket chute to the baggage back lane     •     Local event    /    A rail bell rings

| Landmark | E / N (m) | Two entrances | Interaction | Find |
| --- | --- | --- | --- | --- |
| K1  Ticket office | 4300 / 680 | Chute or street | Unlock the window | Flare |
| K2  Coach shed | 4890 / 1190 | Apron or undercarriage | Release a brake | Ammo |
| K3  Baggage room | 5220 / 1660 | Carousel or back alley | Copy the roster | Pack |
| K4  Dispatch perch | 5630 / 940 | Tracks or bridge | Set the points | Stun |

### Six homes    /    Rail lodging

K01  Brake crew near K2. A service uniform has two left gloves sewn into its belt. Trace a thumb patch to Bo and hear why he no longer wears one.

Build kit    /    Coach with 48 numbered seats, punched tickets, rail tug, signals, route drum, brake car and a stranded second coach beyond the washout.

| Placement | Story and interaction register |
| --- | --- |
| Side jobs | S05 A brakeman’s thumb (M06 to M32)  /  S06 Green flags (M07 to M32) |
| Features | B01 The Conductor at K4 (M08)  /  B07 The Coupled at K1 (M32)  /  Ghost train at K4  /  Short line at K4 |
| Secret | K3 · Unclaimed. A suitcase tag names a platform that never opened. Set the carousel to the rail plan’s dotted spur. Retrieve an unused ticket and a luggage patch. |
| Local joke | K4 · Stamp an empty practice card five times. Bo asks if the card survived all five waves. |

**District test**

Reverse a wagon while the crawl is occupied. Restore midway, run the trial and show that neither the brake car nor the stranded coach adds a seat.

## L   /   Reed Port

Silver reeds, faded yellow pontoons, low roofs and tide paint.

District L     Phase 2     Refuge L2

### Ground plan

Draw a channel loop around four visible moorings. Connect the market roof to the bow by ladders. Keep a dry walkway above the eel lock and a white ring visible from water level.

### Return visit

M11 exposes mud and a low crossing. M12 raises the bridge. Keep the cabin skylight and the high rack route after the water changes.

Proposed shortcut    /    Boathouse ladder to the boat roof     •     Local event    /    Floating bags

| Landmark | E / N (m) | Two entrances | Interaction | Find |
| --- | --- | --- | --- | --- |
| L1  Boathouse | 6220 / 950 | Siding or reed walk | Launch a skiff | Resin |
| L2  Ferry market | 6850 / 1500 | Fish gate or pontoon | Set two moorings | Water |
| L3  Grounded boat | 7390 / 560 | Hatch or cabin | Inspect the hold | Smoke |
| L4  Eel lock | 7710 / 1280 | Rack or lock wall | Read the tide | Filter |

### Six homes    /    Flood house

L01  Dock witness near L2. A jacket sleeve stitched with sealing wax hangs above a tide line. Compare wax impressions for the packet hunt and dry a witness card.

Build kit    /    Yellow pontoon joints, reed curtains, fish scale, lock dial, floating net, bilge hatch, compass locker, tow cleat and tide stripes.

| Placement | Story and interaction register |
| --- | --- |
| Side jobs | S07 The borrowed net (M09 to M12)  /  S08 A name in wax (M10 to M36) |
| Features | B02 Net Mother at L2 (M12)  /  B10 The Wax Keeper at L3 (S08)  /  R03 at L3 (M10)  /  Dry crossing at L4  /  Float test at L2 |
| Secret | L4 · Tide clock. The lock mural shows a fish under a yellow tooth. Turn the dial until the tooth meets the fish and follow the exposed plank. Find a waterproof field notebook. |
| Local joke | L1 · Sit in the beached skiff and row in place. Ota calls out the shortest crossing on record. |

**District test**

Beach the loaded skiff at each pier, fall from the pontoon, then revisit at low water. Verify one cargo record, one witness seal and reachable mast.

## H   /   East Works

Oxide red beams, blue shade, cold puddles beside furnace spill.

District H     Phase 2     Refuge H1

### Ground plan

Use paper stacks to segment the west lane. Lead the convoy lamp to the press in H2. Overlook both hot bays from the coil loft and expose the silhouette on the high cable walk.

### Return visit

M26 lights alternate rows from the penstock. M27 assigns the brake crew. M28 moves the crane and cools a lane, revealing the private phone.

Proposed shortcut    /    Truck underpass to casting bays     •     Local event    /    Trapped driver

| Landmark | E / N (m) | Two entrances | Interaction | Find |
| --- | --- | --- | --- | --- |
| H1  Convoy gate | 6580 / 2460 | Truck line or underpass | Read a lamp number | Ammo |
| H2  Paper press | 6430 / 3290 | Roller deck or office | Copy a seal | Resin |
| H3  Casting floor | 7390 / 2740 | Crane stair or bays | Cool an apron | Plate |
| H4  Coil store | 7660 / 3740 | Loft or penstock | Exchange a battery | Cell |

### Six homes    /    Rail lodging

H01  Mill steward near H2. Signed wages dry over a cold iron. Take a rubbing of a pay envelope and give it to Vik.

Build kit    /    Truck lamps, tagged windings, rollers, inspection drum, pay envelopes, crane carriage, coolant curtains, furnace shields and rail coupling.

| Placement | Story and interaction register |
| --- | --- |
| Side jobs | S09 Copper saints (M13 to M28)  /  S10 Night wages (M13 to M27) |
| Features | B06 The Apron at H3 (M28)  /  R04 at H2 (M13) |
| Secret | H2 · Negative space. A print block has a backwards tree. Press it onto a clean scrap and follow the arrow to the pulp bin. Recover a rare copper grip finish. |
| Local joke | H1 · Flash a parked truck’s lights at its reflection. The security mirror reveals a tiny painted driver waving. |

**District test**

Jam the press and recover the negative. Revisit with and without the crane repair. Retrieve a dropped coupling while keeping the cool conveyor passable.

## G   /   Crosswire

Blue ceramic insulators and peach apartment interiors.

District G     Phase 2     Refuge G2

### Ground plan

Make the upper balconies a figure eight above a complete street loop. Run wires through usable conduits between the exchange and the flats. Offer the stairs when a cage is elsewhere.

### Return visit

M14 enables lifts and discovered local pairs. M29 exposes the duplicate seat. M30 needs a guide or an exhibit. M32 joins G2 to K2.

Proposed shortcut    /    Exchange stair to the flat balconies     •     Local event    /    A rail bell rings

| Landmark | E / N (m) | Two entrances | Interaction | Find |
| --- | --- | --- | --- | --- |
| G1  Exchange lift | 5680 / 3050 | Roof or cage | Call a floor | Wire |
| G2  Phone bank | 4640 / 2470 | Cable alley or foyer | Match three callers | Cell |
| G3  Balcony flats | 4350 / 3660 | Fire escape or kitchen | Hang a listening line | Cloth |
| G4  Relay tenement | 5240 / 3590 | Roof gap or stairwell | Intercept a promise | Boost |

### Six homes    /    Walk-up

G01  Two estranged tenants near G3. Two chairs face opposite sides of the same plugged vent. Remove the cloth and listen to both sides of S12.

Build kit    /    Blue ceramic insulators, dead receiver, twin vent chairs, party line, six switch bells, lift indicators, fire stairs and listening wire.

| Placement | Story and interaction register |
| --- | --- |
| Side jobs | S11 The wrong number (M14 to M29)  /  S12 A wall between us (M14 to M30) |
| Features | R08 at G4 (M29)  /  Warm window at G3 |
| Secret | G2 · Nobody home. A switch tag lists the same extension twice. Connect the two ends through G4. A cupboard clicks open on the landing. Find a tenant’s route map. |
| Local joke | G3 · Ring the door marked “bell out of order” twice. A hand changes the card to “intermittent.” |

**District test**

Cut the line during the call. Find the carbon order, leave by stairs and return for the chipped insulator. Reverse the court lights and test the shadow again.

## F   /   Civic Steps

Faded plum hotel plaster, cream canvas, green bath tiles.

District F     Phase 2     Refuge F1

### Ground plan

Wrap a colonnade around the square. Route hotel deliveries below the registry and carry the lift up to the baths. Separate testimony seating from the theatre escape aisles.

### Return visit

M16 publishes names on the wall or keeps the gallery quiet. M30 changes authority in the baths. M31 opens the cart descent at the hatch.

Proposed shortcut    /    Hotel laundry lift to the baths     •     Local event    /    Midnight queue

| Landmark | E / N (m) | Two entrances | Interaction | Find |
| --- | --- | --- | --- | --- |
| F1  Shelter hotel | 3540 / 2680 | Courtyard or laundry | Read numbered hooks | Ration |
| F2  Registry | 2910 / 3410 | Lobby or dumbwaiter | Dispute a tag | Seal |
| F3  Public baths | 3680 / 3670 | Skylight or deliveries | Vent the steam | Wrap |
| F4  Hearing hall | 2310 / 2940 | Stage door or stalls | Break the sound loop | Ammo |

### Six homes    /    Walk-up

F01  Volunteer teacher near F1. Children’s absent names have been replaced by drawings of their bags. Match an umbrella to a desk for a handwritten shelter route.

Build kit    /    Forty-eight hooks plus a disputed tag, dumbwaiter, induction loop, mic, velvet curtain, folding walls, seal press and numbered seats.

| Placement | Story and interaction register |
| --- | --- |
| Side jobs | S13 All rise (M15 to M16)  /  S14 Stamp duty (M16 to M30) |
| Features | B03 The Usher at F4 (M16) |
| Secret | F4 · Balcony B. The usher’s map shows one extra seat. Fold seat B12 and inspect the ticket underneath. Open the projection booth to view the town before the storm. |
| Local joke | F3 · Leave a damp towel on the reserved chair. The baths return it folded into the shape of a boat. |

**District test**

Have guards confiscate the crate, prove the claim by receipt and leave a live seat occupied. The curtain must wait. Keep the side exit and post-fight key usable.

## E   /   Chalk Step

Exposed bench quarry, lemon survey poles, narrow shadows.

District E     Phase 3     Refuge E1

### Ground plan

Cut two switchbacks around the white pit. Keep the survey rim readable from the camp. Provide two walking grades, a lift, a cradle and a lit sump opening. Break steep views with benches.

### Return visit

M18 drains the sump and opens the shaft. At M34 clear three snags on the relief route and carry crates up by lift or switchback.

Proposed shortcut    /    Camp ramp to the near pit ledge     •     Local event    /    False tracks

| Landmark | E / N (m) | Two entrances | Interaction | Find |
| --- | --- | --- | --- | --- |
| E1  Spoil camp | 670 / 2460 | Trail or chalk ramp | Open the bypass | Water |
| E2  Survey rim | 1410 / 3140 | Pines or cradle rail | Align a mirror | Lens case |
| E3  White pit | 1670 / 2420 | Cradle or scree | Balance ballast | Scrap |
| E4  Sump shaft | 510 / 3680 | Pump walk or drain | Route water pulses | Resin |

### Six homes    /    Quarry terrace

E01  Quarry medic near E1. Every household jar bears a handwritten injury date. Compare the labels to find a sealed trauma pad behind a cracked jar.

Build kit    /    Fall scars, lemon stakes, mirror, bent pine, ballast baskets, kennel grille, pulse wheels, rescue harness and accessible ladder.

| Placement | Story and interaction register |
| --- | --- |
| Side jobs | S15 The white dog (M17 to M20)  /  S16 Measure twice (M18 to M34) |
| Features | B09 White Dog at E3 (S15)  /  R05 at E2 (M17)  /  Free lift at E3 |
| Secret | E2 · Long noon. Two survey stakes have arrows pointing away from the pit. Align their sight line at any hour using the lens projection. Lift a stone under the bent pine for a brass sight finish. |
| Local joke | E4 · Turn both idle handwheels to point at the painted frog. A second painted frog appears on the drain cover. |

**District test**

Tip the cradle, wake a sleeper and take the ladder to the handrail. Recover the survey clue in rain. Walk winter cargo up the long grade with no governor.

## A   /   Crown Mine

Cold limestone, rust hatches, pine frost. Vent towers above the cloud.

District A     Phase 3     Refuge A3

### Ground plan

Compress the fan tunnel between A1 and A2, then give the lift its full 65 m rise. Link A3 to A4 by roof spine. A descending cage and ladder protect the return.

### Return visit

M20 brings all 24 workers upstairs. M34 stocks winter alcoves. M40 assigns those beds to workers or displaced residents, or sends everyone out.

Proposed shortcut    /    Extractor service climb to shelter     •     Local event    /    Cold front

| Landmark | E / N (m) | Two entrances | Interaction | Find |
| --- | --- | --- | --- | --- |
| A1  Extractor stairs | 550 / 4310 | Rock stair or fan duct | Read airflow ribbons | Filter |
| A2  Gallery grille | 1230 / 4600 | Mess hall or supply slot | Pass a token through | Ration |
| A3  Ridge shelter | 920 / 5280 | Freight lift or ladder | Count the beds | Wrap |
| A4  Listening post | 1690 / 5540 | Ice path or service cabin | Trace an echo | Cell |

### Six homes    /    Quarry terrace

A01  Shift seamstress near A3. A dozen shortened sleeves hang by length. The last still has pins. Hang spare flag cloth between bunks and reveal the caretaker’s note about quiet hours.

Build kit    /    Fan ribbons, token halves, soup tins, supply slot, counterline, nets, taped bedding, air flaps, listening chair and chalk caster marks.

| Placement | Story and interaction register |
| --- | --- |
| Side jobs | S17 Twelve left boots (M20 to M36)  /  S18 A room of their own (M20 to M34) |
| Features | B04 The Rigger at A3 (M20)  /  R06 at A4 (M21) |
| Secret | A2 · Thirteenth locker. Twelve hooks cast thirteen shadows. Swing the loose hook into the beam and open the wall panel. Find a hand-stitched glove finish. |
| Local joke | A3 · Straighten three pairs of muddy boots. Tavi quietly turns one pair backward on the next visit. |

**District test**

Leave the receiver with Kim and follow the tins. Recover from a missed deck. Return with the workers upstairs and count the occupied beds against unique IDs.

## B   /   Pine Line

Copper pylons in a dark conifer saddle. Amber studio glass.

District B     Phase 3     Refuge B2

### Ground plan

Hang the chair line above a fire road and silhouette the forked pine against amber glass. Build two studio rooms, a rear booth and a clear gap between the false horn bearings.

### Return visit

M22 preserves a public statement or private duplicate. M35 turns all three horns into an empty limestone bowl and reveals the override.

Proposed shortcut    /    Chair service trail to studio booth     •     Local event    /    False tracks

| Landmark | E / N (m) | Two entrances | Interaction | Find |
| --- | --- | --- | --- | --- |
| B1  Chair station | 2250 / 5310 | Loading bay or chair line | Balance the chair | Wire |
| B2  Lookout | 2600 / 4540 | Fire stairs or pine shelf | Check a signal flag | Bolt bundle |
| B3  Radio studio | 3160 / 5570 | Glass hall or sound booth | Splice an order | Tape copy |
| B4  Firebreak | 3700 / 4720 | Shed ramp or fallen tower | Turn three horns | Flare |

### Six homes    /    Keeper cabin

B01  Fire watcher near B2. A chair has worn a complete circle into the floor. Rotate to a pencilled bearing and mark a clear ridge path.

Build kit    /    Suspended chairs, sandbag, tow conductor, splice deck, duplicate reel, safe glass, three horns, pennants, scorch strip and a service ramp.

| Placement | Story and interaction register |
| --- | --- |
| Side jobs | S19 Weather permitting (M21 to M35)  /  S20 A minute of silence (M22 to M35) |
| Features | R09 at B4 (M35) |
| Secret | B3 · Clean room. A reel label shows a tree with two trunks. Line up the studio mirrors with the forked pine. Slide out the hidden reel for Ana’s first weather report. |
| Local joke | B2 · Aim the survey lens at all three weather vanes in a storm. One points down at a handwritten apology from the roofer. |

**District test**

Break the studio glass, finish the edit with captions, move the horns from below and return by ramp to the last fragment after the shadow changes.

## C   /   Lake Vela

Turquoise drowned tile, pine needles and tilted umbrellas.

District C     Phase 3     Refuge C2

### Ground plan

Align the promenade east to west. Give the hotel two dry roofs, a kitchen bypass and a luggage hoist above the pool rim. Expose parallel high walks before the spill warning.

### Return visit

M24 closes exposed mud while the pool drains locally. At M36 move three groups of eight over the dry routes. M37 tests the car with ballast only.

Proposed shortcut    /    Hotel ramp to the pool balcony     •     Local event    /    Floating bags

| Landmark | E / N (m) | Two entrances | Interaction | Find |
| --- | --- | --- | --- | --- |
| C1  Resort gate | 4310 / 4550 | Lake tram or hotel ramp | Mark the high flood line | Cloth |
| C2  Lake infirmary | 4640 / 5300 | Roof or luggage hoist | Lift medicine boxes | Medkit |
| C3  Drowned hotel | 5300 / 5020 | Pool balcony or kitchens | Drain the pool | Filter |
| C4  Cable landing | 5740 / 5610 | Promenade or service rail | Lift a ballast car | Brace |

### Six homes    /    Flood house

C01  Lakeside orderly near C2. Towels line the stairs above each former water level. Unroll a clean strip down the dry stair to guide an injured visitor.

Build kit    /    Flood rulers, blistered tile, medical boxes, drain wheels, model town with relief copy, sheet guides, suitcases and a slipping ballast car.

| Placement | Story and interaction register |
| --- | --- |
| Side jobs | S21 Vacancy (M23 to M36)  /  S22 No ballast (M24 to M37) |
| Features | B05 The Bathers at C3 (M24) |
| Secret | C2 · No room 6. A guest register skips a number. Read the floor relief upside down and pull the room 9 trolley. Enter a dry linen cache with a trauma pad. |
| Local joke | C3 · Return a rubber duck to the marked high-water line. It floats past the same window in the last storm. |

**District test**

Interrupt a team at the service landing, reload and recount. Move all 24 via the kitchen without S21, recover missing supplies and repeat with the annex open.

## D   /   Spill Crown

White concrete arcs over a black basin. Warning lamps reflect in spray.

District D     Phase 4     Refuge D1

### Ground plan

Show the empty basin and inhabited road from opposite sides of three gantries. Stack the crest office, counterweights and penstock, then join the dry trench to the master relay.

### Return visit

M25 seals the bypass. M26 powers rail. M38 prints the muster plan. M39 stills the lamps and cuts the automatic voice. Keep the high path open.

Proposed shortcut    /    Crest office stair to basket landing     •     Local event    /    Cold front

| Landmark | E / N (m) | Two entrances | Interaction | Find |
| --- | --- | --- | --- | --- |
| D1  Crest house | 6330 / 5320 | Footbridge or ridge path | Signal the departure | Plate |
| D2  Counterweight hall | 7140 / 5650 | Gallery or catwalk | Lock a moving arm | Scrap |
| D3  Penstock stairs | 7610 / 4420 | Stairs or basket | Measure the load | Cell |
| D4  Master relay | 6620 / 4650 | Valve arch or dry trench | Stop Lev’s voice | Patch record |

### Six homes    /    Keeper cabin

D01  Pressure reader near D1. A wall of colored string connects the windows to meter sketches. Follow one to a blind corner that overlooks the lower floodgate.

Build kit    /    Pressure flags, inspection arm, power bus, crank, cylinder, needle, moving gates, two shutters, loose tape, physical striker and semaphore.

| Placement | Story and interaction register |
| --- | --- |
| Side jobs | S23 The red stripe (M25 to M39)  /  S24 The spare voice (M26 to M39) |
| Features | B08 The Choir at D4 (M39)  /  R07 at D2 (M25) |
| Secret | D3 · A dry note. One stair rings hollow underfoot. Read the underside plate from the basket and open its matching inspection door. Unlock the old dam model for the journal. |
| Local joke | D1 · Count eight test drums twice without moving them. Rafi writes “still eight” on the test board. |

**District test**

Break the local wheel, use lower controls and miss a reversal. Restore only that loop, carry the tape and stop it manually. Verify footsteps and speech survive PA silence.

## Ten journeys to prototype

The mission ledger names endpoints. Ten inter-district legs do not correspond to a direct atlas crossing. Preserve the story gates and try these connections before commissioning additional roads.

| Beat | Leg | Min* | Proposed staging | What to check |
| --- | --- | --- | --- | --- |
| M04 | J4-I3 | 18.2 | Follow the feed west through J1 and the I4 fence. Start moving during the attic beat. Put the switch choice near the return end. | The direct walk already takes 18.2 min. Do not leave the entire return to the 15-minute final beat. |
| M05 | I3-J2 | 14.6 | Begin on the laundry roof. Follow the wire through I4 and J1. Keep gutter clues active along the way. | Make listening and travel overlap. Keep R02 itself at J2 and a dry ladder to K1. |
| M17 | F4-E1 | 9.5 | Take the first section of the survey trail and fork toward Kim before E2. Rejoin the rim by the pines. | Allow the camp conversation while approaching. Do not require the mirror before meeting Kim. |
| M29 | H1-G4 | 9.7 | Start the call en route via H3-G1. Continue on the tenement stair to G4, then G3. | Use the stored receiver order on a break. Leave the G4 fire stair open. |
| M30 | G1-F3 | 11.6 | From the exchange return by G3 and its M30 witness link, or use G2-F1 and the civic loop. | Route the guide toward the dry hatch. Keep the seal decision independent of TAG. |
| M33 | K4-J2 | 15.5 | Board empty at the yard via K2. Alight by J1 and walk down the alley before the carry. | Use the rail segment for the conversation. Start the blackout on foot. |
| M33 | J2-I2 | 10.9 | Take the marked shop route past J1 and the I4 fence. Stage the volunteer near the west end, then walk to the pad. | No transfer while carrying. Rehearse with full stretcher width and both POWER states. |
| M35 | A4-B2 | 7.5 | Follow the high path to B1 and pass under the chair line to B2. Turn east for B4. | Do the echo test on approach. Preserve a path with the lookout unlit. |
| M40 | D1-K2 | 24.3 | Stage a supervised physical convoy from the crest via D3-H4 and the freight network to K2. Keep the group visible on board. | Walking needs at least 24.3 min against a 10-minute beat. Time a continuous ride, with no escort skip. |
| M40 | K2-I1 | 21.9 | After the chosen errand, use the staffed K2-J1-I2 rail link and walk to intake. Carry medicine uphill on the cable branch. | The 21.9-minute direct walk exceeds the closing beat. Allow a skip only on eligible empty travel. |

* Minutes at 3 m/s on a straight, level walk. These are lower bounds for that pace. Actual paths add height and detours. A moving conversation can overlap travel. An unskippable escort still needs to fit its beat.

**Also time the cart**

M31 links F3-J4-K3 directly in the atlas, yet the two straight legs total about 4.50 km. That is roughly 25 minutes at 3 m/s before stops or obstacles. Prototype both escort lanes, measure laden speed and begin route selection while moving.

## What needs to be added

The attached Blender brief sets a quality bar and a production sequence. The story adds placement, animation, persistence and recovery needs. The tracker separates 34 existing ART jobs from 21 proposed additions.

### Reconcile two art snapshots

The Blender audit carried in the story revision records 242 checks. It rates 83 weak, 129 placeholders, 24 missing, six requiring runtime work and zero passed. Only two of 68 building meshes had rooms. The separate art branch at 7dbe706 reports revised validation, materials and arms, with visual quality still weak. Compare its masters and licences before reusing or replacing anything. These are recorded results, pending a fresh art review.

### The 24 recorded omissions

| Rows | First need | Add to the build |
| --- | --- | --- |
| 8 | P1-P3 | Patch lead, striker, line launcher, descent kit, bolt bundle, flare refill, quiet soles and wading boots. Match IC28, 29, 30, 32, 37, 38, 48 and 49 to pickup and use states. |
| 4 | P1 onward | Rail crossing signals, the 72 furnished households, a modular set for 71 passengers in addition to Ana, and ten arena prop kits. Each is one audit row, with multiple deliverables. |
| 7 | P1-P3 | Secret props at I3 numbered hem, J1 bread drawer, K3 suitcase, H2 print block, G2 phone tag, E2 stakes and B3 hidden reel. |
| 4 | P1-P2 | Joke props at K4 practice stamp, L1 beached skiff, H1 waving driver and G3 door card. Check the other eight for distinct silhouettes and working triggers. |
| 1 | P1-P3 | Six physical tricks. Make the I1 horn brace, J3 bottle trolley, K4 cart broadcast, L4 floating crate, G3 lit window and E3 cradle shadow behave consistently on return. |

### New requests beyond the old audit

Add the nine fragment recesses, chip and palm motion, pressure effects, charge strip and region sketch. Add route barriers with state changes, safe-zone boundaries, four-weather light sets, water recovery volumes, navigation links, room audio portals and transfer markers. Use separate change sets for the three clinic endings. Track technical and visual work independently.

**Building count**

The Structures tab proposes 51 types against a minimum of 50. It counts a structural design once. A new floor plan, section, silhouette and circulation pattern must justify each type. Replace a rejected type with a distinct design before closing the list. The 72 homes require individual furnishing and playtests even when they share a kit.

## When each Blender set is needed

Keep the brief’s asset numbers 0-10 distinct from the five map phases. Request one benchmark in each family early. Replace grey geometry as approvals arrive. Finish one asset at a time inside each production queue.

| Brief | First use | Delivery to the map |
| --- | --- | --- |
| 0  Setup | P1 | Check versions, paths, licences, pipeline and clone recovery. Prove each validator rejects a broken example. Keep masters, caches, previews and exports together. |
| 1  Surfaces | P1 | Qualify the 17 material families. Start with wet asphalt, glass and cream plaster. Add quay algae, chalk dust, furnace oxide and wet concrete as districts open. |
| 2  Hands | P1-P4 | Establish AR-30 and four sleeve variants. Test P15, pry bar and S8 in the south. Add flare pistol, dock hook and service rifle in P2, bow and hatchet in P3, coil carbine in P4. Include six fittings. |
| 3  Pickups | P1-P5 | Nine core objects first. Build the remaining field, medical, clothing, utility and throwable states by first use. Test stair, wall and slope contacts plus one-time collection. |
| 4  People | P1-P5 | Lev, Inez and Deni first. Schedule all nine leads and eleven witnesses by encounter. Attach face, costume, seat, luggage, escort and destination to each passenger ID. |
| 5  Infected | P1-P5 | Introduce common types in groups of 4, 2, 2, 2 and 0. Deliver B01, then B02/B03/B10, B04/B05/B09, B06/B07 and B08. Review all ten sets on the Arenas sheet. |
| 6  Vehicles | P1-P5 | Hatchback and rail first. Follow with the boat kit, van and pickup. Author contact points for all moving doors, cargo and boarding. Finish the three-load cable sequence in P5. |
| 7  Buildings | P1-P4 | Review 14, 17, 17 and 3 proposed types in successive phases. Pair each with an exterior, floor plan, clearance pass, furnished walkthrough and collision capture. |
| 8  Landscape | P1-P4 | Set slopes, roads, rails, culverts and boundary silhouettes. Add conifers, birch, dead trees, reeds, grass, rock, dog, deer, crow and fish or eel. Test wind and foot contact. |
| 9  Water / FX | P1-P5 | Rain and smoke first. Then wakes, swimming, lock flow, drains, furnace steam, spill spray, sparks and fire. Package portable loops or flipbooks. Verify a clean import. |
| 10  Story | P1-P5 | Advance the PA pair, cups and core icons into P1. Feed discoveries to each district. Finish 60 inventory icons, the dedication, ending props and final review in P5. |

**Before approval**

Apply metric transforms, clean the mesh and UVs, bake PBR maps, inspect rigs and sockets, reimport an isolated GLB and review all four lighting looks at gameplay scale. Require all validators and at least 4/5 for shape, detail, materials, lighting and motion. Log weak work with defects, a reviewer and a retest.

## From a Blender cell to a live street

Use the current Deadzone Three.js and WebGL 2 client with its fixed 60 Hz Rust rules over WebAssembly as the first integration target. The engine reference room demonstrates pieces of this work. Campaign streaming and persistent crowds still need engineering.

| Handoff | Blender delivery | Runtime and proof |
| --- | --- | --- |
| World space | Model at 1 unit per metre on a 0.25 m snap. Use east, north and elevation locally. Export each cell relative to its southwest origin. | Convert axes once. In the game, X points east, Y up and -Z north. Round-trip the I1 doors, seat positions and four boundary corners. |
| Scene files | Use linked collections for kits. Separate terrain, shells, interior rooms, props, actors and state variants. Give cross-border objects a single owning cell. | A district manifest points to versioned cells, collision, portals, light data, IDs and dependencies. Validate before activation, keep the previous load on failure and retry safely. |
| Streaming | Give an interior a vestibule, bounds, light set, blockers, alternate exit, navigation links and a safe restore point. Match height and normals across every seam. | Use nine live cells on foot and predict two ahead. Keep an occupied car, active pursuit, escort and moving mechanism loaded. Test fast turns and reverse travel before enlarging the window. |
| Motion | Bake deform clips and name contacts for doors, wheels, hoists, steering, flags and swimmer exits. Supply separate shot, interaction and collision proxies. | Drive motion from accepted simulation actions. Rebuild affected paths when gates move. Physics owns braking, flotation and grass response. Scripts own rewards and recovery. |
| Persistence | Keep placement IDs independent of mesh versions. For example, home.I01.meter, boss.B01.cage, frag.R01.tray and qa.R01 belong to different registries. | Save hinges, glass, alarm, meter owner, cells, fuel, cargo, partial loot, crowd type/count/destination and last crossing. Restore before camera or AI activation. |
| Distribution | Keep working files under games/zombie-survival/blender in the revised tree. Provide a dependency list, source rights, LODs and a preview for each approved export. | Load a shared base and district packs. Check storage first, version content with saves, verify availability offline and hold at the prior safe stop if a required pack is missing. |

### Desktop masters and runtime limits

Keep master detail in Blender. A story building may use 100-300k triangles across its modules and a drivable master 150-300k. Export LOD1-3 and profile by screen coverage. Initial runtime ceilings are 75/28/6k for a car, 48/20/6k for a named actor, 18/7/2k per crowd member and 6/2/0.4k per module. Keep usable handles, exits, cover and warning silhouettes at every tier.

**First technical test**

Publish the clinic, car, a working door and a PA box as an isolated pack. Hide a dependency, retry the load, then restore an occupied doorway and a moved battery. Reject any version that changes ownership or traps an actor.

## Signals, fragments and safe returns

Each of the 48 anchors needs a numbered horn and a service box. Show the inhabited door that will inherit danger. Players must be able to solve the same route without casting a power or relying on sound.

### A circuit needs a consequence

Give a local call a five-second operation, a flat box a ten-second hand crank and each cone a 45-second cooling needle. After M14 a remote call spends one cell within a discovered district pair. Reserve the multi-district diversion for M35 and M39. Show a square pulse for a broadcast and two round marks for a human reply. Persist the crowd at its last crossing.

### Nine sites in existing landmarks

| Site | Lead | At | Action | Way back |
| --- | --- | --- | --- | --- |
| R01 | M01 | I1 | Lift the first wristband. A black chip sticks to Lev's palm. | The pharmacy copy resolves the same intake event. |
| R02 | M05 | J2 | Pin the loose gutter and slide the chip out of its elbow. | Use the arcade ladder above the chute. |
| R03 | M10 | L3 | Read the reflected number and open its matching drawer. | Reach the dry cabin from the skylight. |
| R04 | M13 | H2 | Stop the rollers and turn the inspection drum by hand. | Use the exterior service wheel behind the office. |
| R05 | M17 | E2 | Align two marks on the mirror and lift the cracked stone. | Return by the lower pine shelf. |
| R06 | M21 | A4 | Roll the chair onto chalk and check the short caster. | Climb from the service cabin with the chair parked. |
| R07 | M25 | D2 | Lock the inspection arm at slack and open the flag housing. | Use the fixed landing above the bypass. |
| R08 | M29 | G4 | Trace the scuff across balconies to a chipped insulator. | Take the fire stairs after the call ends. |
| R09 | M35 | B4 | Sight along the plate and peel a strip of charred bark. | Use the shed ramp after the horns move. |

### Keep the chip separate from the rescue

R01 is automatic at intake. All eight later finds are optional and may arrive out of order. Reserve G4 and B4 sockets during construction, then cue them at M29 and M35. Offer an 8 m direction cue, a text hint after 30 active seconds and a 1.8 m inspect action. A broken host exposes a recess with the same grant ID. One, two and four unique fragments unlock Knock, Hush and Recoil. Eight facets stay separate from twelve training marks.

**Discovery rules**

Keep 12 secrets, 12 jokes, three games and six physical tricks separate from the fragments. After all 12 punches, backlight the journal at K2 and trace I1 to A2 for Bo’s dedication. Leave roof, ladder or shelter copies after flooding. No discovery gives a seat, certificate or fourth ending.

## One roster, three departures

Tag 48 residents and 24 workers, including Ana, once each. Lev, Saye and field staff are rear guard. Keep both standard departures available with all side jobs skipped. The cable opens only with all three independent certificates.

| Certificate | First source | Second source | In-world test |
| --- | --- | --- | --- |
| BRAKE | S05 / K1-K4 | S16 / E2-E4 | Choose cable braking or the rebuilt governor. Test the spare under ballast. |
| WITNESS | S08 / L3-L2 | S14 / F2-F3 | Use Yara’s countersignature or file the declaration at the baths. |
| LINE | S09 / H2-H4 | S19 / B2-B1 | Repair the return winding or string the conductor. Show continuity at C4. |

### Keep the choice reversible until the prompt

Warn before the last source of a missing certificate is spent elsewhere. A duplicate yields 10 tickets. Late work still supplies certificates, a kit and thanks, without reopening scenes. M37 shows what is missing. M38 offers free travel, a loadout review and a protected return. M39 commits the quiet valley. M40 requires a separate departure confirmation.

| Departure | Rail seats | Other 24 | Playable consequence |
| --- | --- | --- | --- |
| The list | 48 residents | Workers winter at the ridge with Ana. | Stamp the last card, make a 24-bed plan and weigh it down with the intake tray. Leave Ana’s salt note underneath. |
| The swap | 24 workers and 24 medical-priority residents | Other residents winter at the ridge. | Seal trunks and walk a family to its bunks. Turn the clinic into a schoolroom. Let the child use the striker. |
| Second bell | 48 residents | Workers ride the cable in three groups of eight. | Show each load and the diverted generator. Carry medicine uphill from the dark clinic. Count all 72 outside the valley. |

### Eight flags must leave visible evidence

POWER changes J and I lighting. NAMES alters the hall and staging area. VOICE determines the memorial record and Lev’s position. CREW changes the trial brake. TAG supplies a guide or exhibit. CHAIR changes signatures and interruptions. STEWARD changes winter services. SCOUT changes who leads the high walk. Save on both sides of each decision.

**Final acceptance**

Run all eight truth combinations for LINE, BRAKE and WITNESS, both sources per condition, duplicate completions and an interrupted boarding. Restore the correct platform, count 72 unique destinations and preserve the album. At the memorial disable casting, hang the cup and allow a hand tap or departure.

## How to accept the map

These are proposed release tests. The present deliverables are a plan and tracker. Reachable area, playtime, visual quality and device performance require a playable build.

| Owner | Evidence required before approval |
| --- | --- |
| World design | Measure the union of reachable ground, shallows and skiff lanes within the 48 km² boundary. Target about 42 km², leaving about 6 km² for scenery, cliffs and deep water. Count stacked rooms once. Explain any gap district by district. |
| Level art | Enter both ways, leave by the alternate route and return after a state change. Check every occupied floor for two exits, a 1.1 m opening, 1.25 m circulation and a 1.5 m turning point with player radius 0.43 m. Keep sight lines clear at 1.62 m eye height. |
| Gameplay | Keep a decision every 120-220 m on primary paths and a changed problem or conversation on four-minute returns. Put a heal, 30 compatible rounds and utility at expedition starts. Persist partial loot. Resupply only marked depots at act changes. |
| AI and audio | Use 3-5 pressure points to teach, 6-10 on patrol and 11-16 for a deliberate assault. Cap fully active infected at 18 including boss bodies. Keep distant crowds separate. Check visible warning cues, low effects, muted audio and double-size text. |
| Narrative QA | Time all 160 beats separately, with and without side routes. Target 40-42 hours median on Standard with optional work off. Checkpoint at joins and every 6-8 minutes in long beats. Keep passive scenes under 90 seconds. Replay all arena solutions without casting. |
| Rendering | On RTX 3060, target 1080p High with warm p95 frame interval at most 16.7 ms over three runs. On Pixel 7, target 720p internal Low at most 33.3 ms over 15 minutes. Measure dense rooms, 18 infected, smoke, rain and moving vehicles. Log memory, heat, stalls and touch misses. |
| Release QA | Pass the 49 priority cases. Test three manual profiles, rotating checkpoints, interrupted writes, protected returns, missing packs and fresh offline loads. Replay the original five waves, five-second pad hold and Endless with separate records. Require zero progression blockers. |

### Source record and decisions

The campaign and counts come from the meteorite revision at 3a9208d. Use the revised game paths when comparing the older art branch. Effort shares, building types, shortcut alignments, terrain staging, additional X jobs and proposed transfer solutions are planning decisions. Validate them during blockout.

[Story revision and CSV registers](https://github.com/rahulxcodex/rg-engine/tree/3a9208d32ce18a88d4c4765317373582eb66ba62/games/zombie-survival/docs/second-bell)

[Blender audit at 3a9208d](https://github.com/rahulxcodex/rg-engine/blob/3a9208d32ce18a88d4c4765317373582eb66ba62/games/zombie-survival/blender/docs/AUDIT_CHECKLIST.md)

[Separate art progress at 7dbe706](https://github.com/rahulxcodex/rg-engine/blob/7dbe706fd82ab5e1063120c87e1b697b77157b52/blender/docs/PROGRESS.md)

[World implementation and limits](https://github.com/rahulxcodex/rg-engine/blob/3a9208d32ce18a88d4c4765317373582eb66ba62/engine/docs/world-implementation.md)

Asset reference    /    Master prompt for rg-engine Blender asset production, 25 December 2026. Category sequence, master tiers, validation and visual review requirements.

## How the districts connect

Solid lines show the 18 district crossings, colored by unlock phase. Survey each alignment for road curves, grade and elevation.

A crossing on paper creates no new junction. Resolve overlapping routes in section, especially the upper and lower paths at Crosswire and the lift at Crown Mine.

### Which way the valley opens

First move east from I through J and K to L. Head north into H, then west across G and F. Climb through E and A and turn east through B and C to D. The penstock returns to H. Witness, cart and freight links shorten the return through town. M34 finally connects I to the ridge via E.

**Sign off a boundary from both sides**

The teams on each side must agree on position, elevation, surface, visibility, sound loss, navigation width and gate ownership. Test one closed approach, one opened crossing and one return after a save. Use the exact mission unlocks on page 03.

## What goes between the landmarks

This proposed land budget allocates the 6 km² scenic reserve to terrain that can explain a boundary. It gives each district a survey target. The final measurement must come from connected, playable space.

| District | Scenic km² | Reach km² | Terrain and route treatment |
| --- | --- | --- | --- |
| I  West Road | 0.25 | 3.75 | Use drainage banks and a tree belt to frame the road. Connect gardens with occupied yards, wash lines and a quiet south exit. |
| J  Ration Row | 0.15 | 3.85 | Close unsafe roof backs with collapsed trusses. Place trading alcoves and trolley bays between the food and power routes. |
| K  Rail End | 0.30 | 3.70 | Reserve the washout and rail cut. Put shelters and switch refuges along the remaining embankment and maintenance sidings. |
| L  Reed Port | 0.90 | 3.10 | Keep deep water beyond navigable reeds. Shape channels into shallow shelves with a ladder or mooring visible from each bend. |
| H  East Works | 0.35 | 3.65 | Fence hot slag beds and unstable walls. Route workers through cooling islands, paper stacks and a vehicle turnout. |
| G  Crosswire | 0.20 | 3.80 | Bound the district with collapsed courtyards. Alternate street-level safe turns with visible balcony and rooftop alternatives. |
| F  Civic Steps | 0.15 | 3.85 | Close damaged rear wings. Keep the square, laundry stairs, covered market and dry baths accessible during a hearing. |
| E  Chalk Step | 0.65 | 3.35 | Use unstable quarry faces as edges. Place a rest shelf, tracks or a mirror sight line at each major bend of the climb. |
| A  Crown Mine | 0.75 | 3.25 | Retain bare cliff and vent voids. Protect a low supply path and a return cage below a roof route with long valley views. |
| B  Pine Line | 0.45 | 3.55 | Place steep forest beyond the fire road. Use clearings for pennants, false tracks and the audible gaps between horns. |
| C  Lake Vela | 1.00 | 3.00 | Keep deep lake outside the high hotel route. Stitch dry terraces, service landings and luggage lifts above flooded shopfronts. |
| D  Spill Crown | 0.85 | 3.15 | Close the plunge basin and steep dam faces. Link protected gantry landings to the control rooms with lit maintenance paths. |
| Valley | 6.00 | 42.00 | 48 km² total footprint. Count overlapping floors, tunnels and bridges once. |

**Sector review**

Classify each of the 768 cells as playable, scenic, water or mixed. Map the actual fractional area within each. Follow the roads on foot without fuel. Preserve intentional quiet ridgelines. If a route is empty, add an observation, shortcut, domestic trace or choice before adding another enemy.
