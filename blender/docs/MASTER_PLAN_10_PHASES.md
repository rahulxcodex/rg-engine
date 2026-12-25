# DEADZONE / Second Bell — 10-Phase AAA Blender-Only Master Production Plan

> **Scope Mandate:** Strictly **Blender-only** asset, rig, animation, shader, simulation, and preview studio. No story-mode gameplay logic, Rust crates, or web client (`web/`, `crates/`) modifications. Everything authored in **Blender 5.2.6 LTS** using verified `bpy` / `bmesh` / Geometry Nodes / Principled BSDF / Slotted Actions / Mantaflow / Cloth / Armature APIs, linted with `Blender-Developer-Tools` (`bpy_lint.py`), and exported/cataloged cleanly under `blender/`.

---

## 1. Environment & AI-Blender Tooling Research

### How coders use AI to build in Blender (2025–2026)
| Tool / Workflow | Purpose | Installed Location |
|---|---|---|
| **Blender 5.2.6 LTS** (headless CPU + Cycles + OIDN + EEVEE via Xvfb/llvmpipe) | Primary authoring, simulation, baking, animation, glTF 2.0 export & Cycles look-dev | `/home/antigravity/blender-studio/blender` |
| **`ahujasid/mcp-for-blender`** (formerly `blender-mcp`) | Most widely used socket-based MCP server + Blender add-on for interactive AI scene manipulation, visual verification, and Python execution | `/home/antigravity/blender-studio/mcp/mcp-for-blender` + Blender add-on |
| **`djeada/blender-mcp-server`** | Typed-tool MCP server with 83 reviewed modeling/rigging/landscape/vehicle/texturing recipes, offline workflow guides, and headless pipeline support | `/home/antigravity/blender-studio/mcp/blender-mcp-server` |
| **`TMHSDigital/Blender-Developer-Tools`** | 26 skills, 26 Blender 5.2/4.5 rules, `tools/bpy_lint.py` linter, 80 API smoke-test examples, and 80 prop pipeline showcases preventing deprecated `bpy` calls | `/home/antigravity/blender-studio/skills/Blender-Developer-Tools` |
| **Deterministic Headless `bpy` Build Scripts** | Reproducible version-controlled `.py` generators that construct `.blend` masters, run topology/triangle/scale/rig assertions, bake/render contact sheets, and export `.glb` | `blender/scripts/` & `blender/pipeline/` |

*Why hybrid MCP + headless deterministic `bpy`?* Benchmarks and production pipelines show MCP excels at live interactive inspection/iteration (with Xvfb + add-on socket on port 9876), while deterministic headless `bpy` scripts excel at repeatable multi-asset factories, exact triangle budgets, Slotted Action baking, and CI validation.

---

## 2. AAA Game Triangle-Count Research & Budget Matrix

Based on published industry benchmarks (3D-Ace 2026, Polycount next-gen breakdowns, Naughty Dog / TLOU2, Uncharted 4, Call of Duty FPS viewmodels, Forza/realistic vehicles, Unreal Engine 5 non-Nanite vs LOD pipelines, plus `docs/second-bell/09-Art-and-production.md`):

| Asset Class | Industry AAA Reference | Our Master (LOD0) Target | LOD1 Target | LOD2 / Proxy Target | Notes |
|---|---|---|---|---|---|
| **FPS Weapon + Rigged Arms (Hero Viewmodel)** | 20k–65k tris (CoD Ultra 20k–50k gun + 15k–25k hands) | **35,000 – 65,000 tris** | 16k – 32k | 4k – 6k world pickup | Real chamfered rails, moving bolt/slide/pump/mag/trigger, optics, springs, articulated 5-digit gloved hands |
| **Melee Weapons** | 5k–15k tris (hero viewmodel) | **8,000 – 18,000 tris** | 3k – 6k | 1k – 2k | Beveled steel heads, grain wood handles, wrapped tape, rivets |
| **Hero Consumables / Throwables / Props** | 2k–12k tris (first-person inspectable) | **4,000 – 15,000 tris** | 1.5k – 4k | 400 – 1k | Separate pins, spoons, caps, flaps, fracture shards (bottle), crack states (plate) |
| **Drivable Hero Vehicle (Exterior + Full Interior)** | 75k–200k tris (AAA open-world 60k–150k; Forza 350k+) | **80,000 – 150,000 tris** | 28k – 45k | 6k – 10k | Separate hinged doors, hood, hatch, suspension wishbones/coils, engine bay, battery, dashboard, wheel/stalk, seats, wipers, treads |
| **Fleet / Rail / Boat Vehicles** | 40k–120k tris | **40,000 – 95,000 tris** | 15k – 30k | 4k – 8k | Van, pickup, taxi, ambulance, flatbed, salvage truck, jeep, wreck, rail coach, test wagon, skiff, tug/boat |
| **Named Characters / Speaking Cast** | 40k–120k tris (TLOU2 Ellie head alone ~20k polys) | **45,000 – 90,000 tris** | 18k – 28k | 6k – 8k | Continuous anatomical body, sculpted face/jaw/eyes, clothing folds, accessories, rigged skeleton |
| **Infected (10 Types)** | 18k–45k tris (common horde 18k–30k; special/brute 45k–65k) | **20,000 – 55,000 tris** | 7k – 18k | 2k – 5k | Distinct silhouette per type readable at 30 m without color |
| **Bosses (B01–B10)** | 50k–120k tris | **50,000 – 110,000 tris** | 20k – 35k | 6k – 12k | Hero armor/tethers/props, exposed weak points, arena interaction rigs |
| **Hero Buildings (Enterable, Full Interior + Interactions)** | 40k–150k+ tris per full building | **35,000 – 120,000 tris** | 12k – 35k | 3k – 8k | Interior + exterior walls, reveals, stairs, plumbing, doors, sashes, drawers, alarms, breaker boxes |
| **Modular Architectural Pieces** | 1k–8k tris per module | **2,000 – 8,000 tris** | 800 – 2.5k | 200 – 600 | 0.25 m snap grid |
| **Trees (Hero Branching Conifer / Deciduous)** | 15k–60k tris | **18,000 – 55,000 tris** | 6k – 15k | 1.5k – 3k | Branching trunks, limbs, layered needle/leaf frond clusters |
| **Grass Clumps (Interactive GeoNodes Field)** | 300–2,000 tris/clump (instanced) | **400 – 1,800 tris/clump** | 120 – 400 | 40 – 100 | Dynamic foot-bend Geometry Nodes field |
| **Animals (Dog, Deer, Crow, Fish/Eel)** | 12k–45k tris | **12,000 – 38,000 tris** | 4k – 12k | 1k – 3k | Full quadruped/avian/aquatic rigs + idle/walk/run/fly/swim cycles |

*Note:* Procedural Cycles previews keep clean smooth-shaded topology, beveled edges, UV maps (`Smart UV Project` / procedural box-mapped PBR baking), and accurate real-world metric scale (`1 unit = 1 meter`, camera eye height `1.62 m`, glTF `+Y up`).

---

## 3. The 10 Production Phases (Mapping Every Second Bell Requirement)

### Phase 1 — Blender Environment, MCP Setup, Pipeline & Look-Dev Studio (`ART00`, `ART12`, `ART34`)
- Install **Blender 5.2.6 LTS** + headless GL/Xvfb/TBB dependencies.
- Install & configure **`ahujasid/mcp-for-blender`**, **`djeada/blender-mcp-server`**, and **`TMHSDigital/Blender-Developer-Tools`** (rules + `bpy_lint.py`).
- Build shared `blender/pipeline/`:
  - `scene_utils.py` (Blender 5.2 safe context overrides, Slotted Actions keyframing, modifier sockets, glTF `+Y` export, UV unwrapping, collision hull generation, triangle/manifold auditing).
  - `materials_lib.py` (realistic procedural PBR shaders: weathered steel, blued steel, parkerized gunmetal, oiled walnut, polymer grip, painted enamel, chipped plaster, wet asphalt, red brick, limestone, concrete, rusted iron, woven canvas, rubber tread, leather, wet skin, glass/cracked glass, muddy paint, bark, needles, water/foam, blood/bruise, emissive sodium/incandescent/LED).
  - `studio_lookdev.py` (4 Second Bell lighting rigs: `overcast`, `cold_dawn`, `sodium_dusk`, `moonlit_rain`, plus neutral studio icon rig).
  - `validate_and_render.py` (batch triangle count, bounds, rig/bone, action clip, collision check, JSON manifest generator, multi-angle contact sheets).
- **ART12** wet/dry material pairs: asphalt, plaster, rubber tread, cloth, glass, sheltered transitions (`blender/masters/phase01_materials_studio.blend`).

### Phase 2 — Shared FPS Arm Rig, Firearms, Melee, Fittings & Full Firing/Reload Animations (`ART01–ART04`, `ART16`, `ART17`)
- **ART01 Shared First-Person Arm Master (`Lev`)**: Full forearm + wrist + palm + 5 articulated fingers (3 phalanges each, deformable knuckles/wrists, proper grip/support IK sockets), sleeve/glove wardrobe variants (base overshirt, `rain_shell`, `quilted_jacket`, `mechanic_gloves`, `climber_gloves`).
- **7 Firearms** (each with moving receiver/slide/bolt/pump/trigger/mag/hammer/bowstring + attachments sockets + **60 fps animation clips**: `idle`, `ads_in`, `ads_idle`, `fire`, `dry_fire`, `reload_tactical`, `reload_empty`, `draw`, `low_ready`, `inspect`):
  - **ART02 `AR-30`** (87-tick reload, 6-tick fire cycle, 2 mags, reciprocating bolt, Picatinny rail, charging handle, selector, muzzle brake socket, sling swivels)
  - **ART03 `S8 Breacher`** (114-tick reload, 44-tick pump cycle, sliding fore-end, shell port, detachable box/tube, sights)
  - **ART04 `P15 Sidearm`** (65-tick reload, 13-tick semi cycle, slide lock, mag release, thumb action, hammer)
  - **ART17 `Service Rifle`** (108-tick reload, 56-tick bolt action, low optic 2.5×, oiled wood stock, brass bolt handle)
  - **ART17 `Coil Carbine`** (96-tick reload, 5-tick 3-round burst, copper induction coils, side battery mag, recoil piston)
  - **ART17 `Rescue Bow`** (48-tick reload, 45-tick draw/release, flexible limbs, bowstring deformation, arrow/bolt with fletching & recovery tip)
  - **ART17 `Flare Pistol`** (80-tick reload, 45-tick cycle, break-action hinge, hammer, flare cartridge, bright flare plume)
- **3 Melee Tools (ART16)** (with `idle`, `swing_light`, `swing_heavy`, `pry/utility`, `block/shove`, `inspect` clips):
  - `Pry bar`, `Woods hatchet`, `Dock hook`
- **6 Weapon Fittings**: `Low optic 2.5×`, `Reflector sight`, `Muzzle brake`, `Woven sling`, `Rubber grip`, `Padded stock`.

### Phase 3 — Consumables, Throwables, Field Gear, Crafting Materials & Complete Interaction/Physics Rigs (`ART05`, `ART06`, `ART18`)
- **All 9 Core Pickups** (`ART05`, `ART06`) with world, open, and spent states: `Ammo carton`, `Medkit`, `Armor plate` (intact / cracked / shattered), `Boost injector`, `Frag grenade`, `Smoke canister`, `Stun grenade`, `Olive pack` (openable straps/flap), `Weapon case` (hinged lid, twin latches, foam cutout).
- **Throwables with Complete Throw Mechanics Animations & Physics** (`preview_hold`, `cancel_return`, `pin_pull`, `throw_release`, `spoon_flyoff`, `bounce_arc`, `detonate/shatter/deploy`): `Frag`, `Smoke`, `Stun`, `Tin decoy`, `Glass bottle` (pre-fractured shatter rig!), `Chalk pouch`, `Cold flare stick`, `Paint pot` (splash decal).
- **Consumables & Use Animations** (`equip`, `use_loop`, `finish`, `spent_state`): `Medkit`, `Field wrap`, `Armor plate`, `Boost`, `Coffee mug`, `Antiseptic`, `Trauma pad`, `Ration tin`, `Water flask`, `Water filter`, `Heating sachet`.
- **Crafting Components, Tools & Wearables (`ART18`)**: `Scrap`, `Cloth`, `Resin`, `Wire`, `Battery cell`, `Fuel can`, `Bolt bundle`, `Flare refill`, `Patch lead`, `Striker`, `Line launcher`, `Survey lens`, `Descent kit`, `Hooded lamp`, `Door brace`, `Shift token`, `Rain shell`, `Quilted jacket`, `Quiet soles`, `Wading boots`, `Mechanic gloves`, `Climber gloves`.

### Phase 4 — Hero Car, Complete Driving Mechanics Rig, Fleet Vehicles & Transport (`ART10`, `ART20`, `ART21`)
- **ART10 Hero West Road Hatchback** (AAA 100k+ tris master):
  - Full sculpted exterior body panels, bumpers, wheel arches, roof rails, gutters, grille, headlights/taillights/reverse/hazards, side mirrors (one cracked!), missing driver window glass, intact windshields + wipers.
  - Full interior: dashboard, instrument cluster, speedometer/fuel/battery gauges, steering wheel + column + stalk, pedals (clutch/brake/throttle), gear shifter, handbrake, front & rear seats (driver coat seat cover!), sun visor w/ photograph, openable glove box w/ duty card, center console, floor mats.
  - Full mechanical undercarriage & engine bay: hood prop rod, engine block, radiator, belts, removable battery cell, suspension double-wishbones, coiled springs, dampers, brake discs/calipers, steering knuckles, exhaust pipe, 4 detailed treaded wheels (one muddy rear wheel!).
  - **Complete Driving Mechanics Rig & Animated Actions**: `drive_idle`, `accel_squat`, `brake_dive`, `steer_left_full`, `steer_right_full`, `wheel_spin_loop`, `suspension_bump`, `door_driver_open_quiet`, `door_driver_kick_wide`, `visor_flip`, `glovebox_open`, `hood_open_battery_swap`, `hatch_open_cargo`, `wipers_sweep`, `push_roll_downhill`, `headlights_hazards_reverse`.
- **ART20 Fleet Vehicles** (9 more distinct builds): `Utility van`, `Service pickup`, `Delivery van`, `Taxi`, `Ambulance`, `Flatbed truck`, `Salvage truck`, `Maintenance jeep`, `Stripped wreck` (missing wheels + blocks).
- **ART21 Rail & Maritime Transport**: `Passenger rail coach` (seats/windows/doors/bogies), `Brake car / test wagon`, `Rail service cart`, `Grounded tug / ferry boat`, `Rowable skiff` (with oars + rowing animation!), `Pontoons & mooring bollards`.

### Phase 5 — 50+ Distinct Buildings with Complete Interior/Exterior & Building Interactions (`ART09`, `ART11`, `ART22`, `ART23`, `ART28`, `ART29`, `ART30`)
- **Target exceeded: 66 distinct buildings** (all **48 key story landmarks `A1`–`L4`** from `Locations.csv` + **18 modular housing archetypes**: 6 home families × 3 conditions: Authored / Adapted / Damaged from `Homes.csv`).
- **Complete Building Interaction Rig Library** (every building wired with articulated pivots, states & animation demos):
  - Swing doors (`shut`, `cracked`, `open`, `slammed`, `barricaded`, `broken_latch`, door handle, chain lock, peep/enamel frame `door-v1` upgrade)
  - Sash & casement windows (`intact`, `cracked`, `shattered`, `cleared`, `boarded`)
  - Kitchen drawers, cupboards, lockers, safes, ovens, sinks/taps, curtains, breaker/fuse boxes, trip-line alarms, folding partitions, skylights, storm shutters, dumbwaiters, freight lifts, crane arms, sluice gates, valve wheels, PA horn boxes (`ART14`).
- **District Batches:**
  - **I1–I4 West Road**: Clinic (`ART09`), Sector 07 Helipad + Tower, Blue Laundry, Deni's Line Cottage (`ART11`, full room-by-room floorplan, mudroom, kitchen, sitting room, pantry, bath, stairs w/ loose tread, bedroom, sewing room, shed roof!).
  - **J1–J4 Ration Row**: Ration Hall, Tin Alley Arcade, Cold Store, Transformer Row.
  - **K1–K4 Rail End**: Ticket Office, Coach Shed, Baggage Room (carousel!), Dispatch Perch.
  - **L1–L4 Reed Port**: Boathouse, Ferry Market, Grounded Boat Berth, Eel Lock.
  - **A1–A4 Crown Mine**: Extractor Stairs, Gallery Grille, Ridge Shelter, Listening Post.
  - **B1–B4 Pine Line**: Chair Station, Lookout Tower, Radio Studio, Firebreak Shed.
  - **C1–C4 Lake Vela**: Resort Gate, Lake Infirmary, Drowned Hotel (with pool!), Cable Landing.
  - **D1–D4 Spill Crown**: Crest House, Counterweight Hall, Penstock Stairs, Master Relay (`ART30`).
  - **E1–E4 Chalk Step**: Spoil Camp, Survey Rim, White Pit, Sump Shaft.
  - **F1–F4 Civic Steps**: Shelter Hotel, Registry, Public Baths, Hearing Hall (horseshoe auditorium!).
  - **G1–G4 Crosswire**: Exchange Lift, Phone Bank, Balcony Flats, Relay Tenement.
  - **H1–H4 East Works**: Convoy Gate, Paper Press, Casting Floor, Coil Store.
  - **6×3 Home Archetypes (`ART22`)**: Two-up cottage, Rail lodging, Flood house, Walk-up, Quarry terrace, Keeper cabin (each in Authored, Adapted, Damaged states).

### Phase 6 — Speaking Cast, Civilian NPCs, All 10 Infected Types & All 10 Bosses (`ART08`, `ART13`, `ART15`, `ART24–ART27`)
- **ART13 / ART24 Human Characters**: Full anatomical base meshes, rigs, faces/jaws/eyes, hair, distinctive silhouettes & wardrobe props for the **9 Core Speaking Cast** (`Lev Orra`, `Ana Orra`, `Inez Tal`, `Oren Saye`, `Bo Ender`, `Min Roe`, `Deni Vale`, `Nara Pham`, `Rafi Pell`) + **11 Witness Contacts** (`Ota`, `Bela`, `Kim`, `Sal`, `Pavel`, `Mira`, `Yara`, `Vik`, `Eda`, `Yun`, `Tavi`) + modular passenger template. Animations: `idle`, `walk`, `talk_gesture`, `wave`, `crouch_cover`, `hatch_pass`, `swim`.
- **ART08 / ART15 / ART26 All 10 Infected Types** (distinct silhouette readable at 30 m + full armature + `idle`, `walk/gait`, `alert`, `attack`, `hit_stagger`, `death` clips):
  1. `Walker` (dragging sole, tattered coat, articulated jaw/hands)
  2. `Runner` (lean sprint posture, red coat, forward hunch)
  3. `Breaker` (plaster-wrapped massive forearms, door-ram animation)
  4. `Brute` (broad improvised steel plate armor, heavy shoulder charge)
  5. `Wader` (bloated waterlogged coat hem, low breach pose)
  6. `Listener` (twisted bare-head ear silhouette, bare feet, click twitch)
  7. `Sleeper` (curled resting posture, breathing collar rise animation)
  8. `Clinger` (ceiling/work harness straps, drop pounce pose)
  9. `Bell Carrier` (chains + dangling brass shop chimes rig)
  10. `Shadow` (angular dark coat, reflective eye patch, crouching leap)
- **ART25 / ART27 All 10 Bosses + Key Arena Rigs**: `B01 Conductor` (+ brass cage & punch), `B02 Net Mother` (+ cork floats & hooked net), `B03 Usher` (+ velvet rope & cane), `B04 Rigger` (+ ore harness & counterweight hook), `B05 Bathers` (+ tethered trio & anchor floats), `B06 Apron` (+ overlapping foundry steel plates), `B07 Coupled` (+ two bodies joined by safety cable), `B08 Choir` (+ multi-horn PA gantry tower), `B09 White Dog` (+ hunched lime crawling harness), `B10 Wax Keeper` (+ customs stamp paddle & coat).

### Phase 7 — Terrain, Obstacles, Roads, Branching Trees, Interactive Walking-on-Grass & Animals (`ART31`)
- **Karst Valley Terrain & Obstacles**: Limestone ridge chunks, terraced quarry cut, wet asphalt road segment (500 m style module with curbs, gutters, manholes, markings, potholes), gravel footpath, timber footbridge, rail track + sleepers + points, concrete jersey barriers, sandbags, chain-link fences, wooden barricades, street lamps, utility poles/wires.
- **Realistic Trees & Foliage**: Branching `Scots Pine` (hero tall + mid + wind-bent), `Forked Pine` (B3 secret landmark!), `Deciduous Birch/Alder`, `Dead Snag`, `Forest Shrub/Fern`, `Wetland Reeds & Cattails`, `Limestone Boulders`, `Ground Debris/Leaf Litter`.
- **Grass & Walking-on-Grass Dynamic Interaction**: Dense meadow grass clumps + **Geometry Nodes interactive bending system** driven by an animated walking actor foot/sphere proximity empty (blades bend smoothly outward/downward as feet pass through, with spring-back recovery + wind wave noise!).
- **Animals & Fauna** (full rigs + animations): `Rescue Dog` (E1/B09 reference, walk/trot/bark/sit), `Valley Deer` (B04 canvas reference, idle/graze/bound), `Carrion Crow` (flapping wing flight + perch/peck), `River Fish / Eel` (swimming spine S-curve rig).

### Phase 8 — Fluid Mechanics, Rain, Water Surfaces, Pool Drain & Swimming (`ART12` ext.)
- **Mantaflow Fluid Simulation & Baked Preview Assets**:
  - Dam spill / pouring chute fluid sim (domain, inflow, obstacle concrete arc, baked mesh frames + foam/spray shader).
  - Puddle & raindrop ripple system (upgraded `rain-v1`, multi-layer ripple ring waves, splash crown mesh, wet roughness transition mask).
  - Drowned hotel pool drain simulation (C3 animated water plane lowering + vortex mesh + exposed floor tile wet gradient).
  - Boat/skiff wake & buoyant rocking water plane.
- **Swimming Mechanics Rig**: Full human character swimming animations (`tread_water`, `freestyle_swim`, `wade_shallow`, `ladder_exit_climb`) interacting with animated water surface ripples & splash droplets.

### Phase 9 — PA System, Easter Eggs, 12 Secrets, 12 Jokes, 3 Table Games & Endings Props (`ART14`, `ART32`, `ART33`)
- **ART14 Complete PA System**: Horn speaker cone (`A1–L4` stencil), mounting bracket, wire conduit, service box w/ hinged door, cooling thermal needle gauge, hand-crank generator, copper tin cup + striker cord, handset receiver, switch internals.
- **All 12 Secrets + 12 Easter Eggs/Jokes** from `Discoveries.csv`: Thirteenth locker, Mirror-aligned reel, Room 6/9 trolley, Rubber duck (`C3`), Eight test drums (`D1`), Dam scale model (`D3`), Painted frogs (`E4`), Folding seat B12 (`F4`), "Intermittent" doorbell card (`G3`), Backwards tree print block (`H2`), Tiny waving painted truck driver (`H1`), Tiny paper helicopter (`I2`), Embroidered shirt & drum (`I3`), Display bread loaf & scale (`J1`), Glass bottle scoring bin (`J2`), Unclaimed suitcase carousel (`K3`), Practice punch card (`K4`), Tide clock fish/yellow tooth mural (`L4`), Beached skiff oars (`L1`), Muddy boots (`A3`), Weather vanes (`B2`), Folded towel boat (`F3`).
- **3 Interactive Table Games**: `Two Taps` (cup + striker board), `Short Line` (3×3 rotatable elbow track tiles), `Float Test` (2 gates + 3 colored sealed floats + channel).
- **ART33 Ending Props**: Named seat-tag luggage bags, brass receiver grille dedication plaque, platform memorial boards, winter shelter cot/stove tableau.

### Phase 10 — All 60 Studio Icon Renders (`ART07`, `ART19`), Final Contact Sheets, Validation Audit & Git Push
- Render **all 60 equipment icons (`IC01`–`IC60`)** from `Render-icons.csv` in a consistent neutral Cycles studio (transparent RGBA 512×512 PNG + grayscale readability contact sheet!).
- Run complete automated QA audit (`blender/pipeline/audit_all.py`): verify every `.blend` opens cleanly, check triangle counts vs AAA budget table, check zero NaN/degenerate meshes, check bone counts & Slotted Actions, verify `.glb` exports (`+Y up`, metric scale).
- Generate comprehensive showcase renders (hero close-ups, 4-angle turnarounds, wireframe overlays, lighting-look comparisons: overcast / cold dawn / sodium dusk / moonlit rain).
- Write honest **Final Delivery Report** documenting **exact** completed assets, triangle counts, verified renders, animations, simulations, AND clearly noting **what was completed vs deferred/simplified/not done** (e.g., high-res photogrammetry scans, facial blendshape mocap, or external audio/engine integration which are out of scope).
- Commit and push cleanly to GitHub (excluding large local Blender installation binaries/caches).
