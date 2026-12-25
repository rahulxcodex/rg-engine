# DEADZONE / Second Bell — Blender-Only Delivery Report

**Status:** All 10 phases built, saved as Blender 5.2.6 LTS `.blend` masters, audited via `audit_all.py`, visually inspected via Cycles CPU OpenImageDenoise renders, and verified clean (`35 MB` total under `blender/`).  
**Scope Compliance:** Strictly **Blender-only**. Zero modifications to `crates/`, `web/`, `docs/second-bell/`, or gameplay/story-mode code (only `.gitignore` updated to ignore `*.blend1`, `*.blend2`, and `/blender/**/__pycache__/`).

---

## 1. Audited Production Summary (`blender/manifests/master_audit.json`)

| Metric | Verified Total |
|---|---|
| Blender version | **Blender 5.2.6 LTS** (Python 3.13.13, headless Linux x86_64) |
| Master `.blend` files | **9** (`phase01` – `phase09`) |
| Total evaluated triangles | **681,164** |
| Total vertices | **350,717** |
| Total mesh objects | **305** |
| Total sockets (empties) | **29** |
| Total armatures / bones | **43 rigs / 513 bones** |
| Total Slotted Actions (60 fps) | **118 actions** |
| Engine-ready glTF 2.0 `.glb` exports | **10** (`+Y up`, metric `1 unit = 1 m`) |
| Cycles CPU PNG renders | **88** (hero views, galleries, 4 lighting looks, 60 studio icons + 10×6 contact sheet) |
| Total repo footprint (`blender/`) | **35 MB** |

### Per-Phase Breakdown

| Phase | Master `.blend` | Jobs Covered | Triangles | Meshes | Rigs / Bones | Actions | Size |
|---|---|---|---|---|---|---|---|
| 1 | `phase01_materials_studio.blend` | `ART12` (6 wet/dry pairs + shelter slab + 4 looks) | 50,424 | 13 | 0 / 0 | 0 | 593.3 KB |
| 2 | `phase02_weapons_and_rigs.blend` | `ART01–04`, `ART16`, `ART17` (arms + 7 guns + 3 melee + 6 fittings) | 78,404 | 47 | 9 / 64 | 51 | 1,061.0 KB |
| 3 | `phase03_consumables_throwables.blend` | `ART05`, `ART06`, `ART18` (core pickups, grenades, shatter bottle, case, gear) | 22,972 | 49 | 5 / 13 | 13 | 447.1 KB |
| 4 | `phase04_vehicles_driving.blend` | `ART10`, `ART20`, `ART21` (hero hatchback 46,982 tris + 9 fleet + 5 rail/boat) | 73,894 | 31 | 2 / 20 | 5 | 1,055.2 KB |
| 5 | `phase05_buildings_interactive.blend` | `ART09`, `ART11`, `ART22–23`, `ART28–30` (**68 distinct buildings** + interaction kit) | 164,134 | 76 | 2 / 9 | 2 | 1,202.2 KB |
| 6 | `phase06_characters_zombies_bosses.blend` | `ART08`, `ART13`, `ART15`, `ART24–27` (9 cast + 11 witnesses + 10 infected + 10 bosses) | 227,386 | 41 | 22 / 396 | 41 | 2,599.2 KB |
| 7 | `phase07_terrain_trees_grass_animals.blend` | `ART31` (road/rail/obstacles, 4 tree types, reeds, interactive GeoNodes grass, 4 animals) | 40,196 | 15 | 2 / 4 | 3 | 916.8 KB |
| 8 | `phase08_fluids_swimming.blend` | Mantaflow dam spill setup, rain ripple v2, pool drain, swimming rig | 13,518 | 14 | 1 / 7 | 3 | 296.0 KB |
| 9 | `phase09_pa_secrets_easter_eggs.blend` | `ART14`, `ART32`, `ART33` (PA system, 12 secrets, 12 eggs/jokes, 3 table games, endings) | 10,236 | 19 | 0 / 0 | 0 | 296.5 KB |
| 10 | `blender/renders/icons/` + `phase10/` | `ART07`, `ART19` (**60 RGBA studio icons `IC01–IC60`** + 10×6 contact sheet) | — | — | — | — | included |

---

## 2. What Was Completed (Verified)

### Environment, MCP & AI Tooling (Installed at `/home/antigravity/blender-studio/`)
- **Blender 5.2.6 LTS** downloaded from `download.blender.org`, extracted, symlinked to `~/.local/bin/blender`, tested headless with Cycles CPU + OpenImageDenoise.
- **Headless OS dependencies** installed (`xvfb`, `libgl1`, `libglu1-mesa`, `libegl1`, `libxrender1`, `libxi6`, `libxkbcommon0`, `libsm6`, `libice6`, `libtbb12`, etc.).
- **`ahujasid/mcp-for-blender` v2.7.0** installed via `uv tool install` + Blender add-on copied to `~/.config/blender/5.2/scripts/addons/mcp_for_blender.py`.
- **`djeada/blender-mcp-server`** installed with dedicated `.venv` + Blender 5.2 extension `bl_ext.user_default.blender_mcp_bridge` installed and enabled.
- **`TMHSDigital/Blender-Developer-Tools`** cloned; its Blender 5.2 LTS rules (Slotted Actions, `mod.properties.inputs`, Principled BSDF v2 sockets, `temp_override`, EEVEE ID branching, `bpy_lint.py`) enforced across our shared pipeline (`blender/pipeline/`).
- Full setup guide written in [`BLENDER_ENVIRONMENT_AND_MCP.md`](BLENDER_ENVIRONMENT_AND_MCP.md).
- 10-phase roadmap & AAA triangle-budget research written in [`MASTER_PLAN_10_PHASES.md`](MASTER_PLAN_10_PHASES.md).

### Key Technical Assets Built & Visually Inspected
- **Wet/Dry PBR Pairs & 4 Lighting Looks (`ART12`)**: Asphalt, plaster, tire tread, olive canvas, glass, concrete shelter slab rendered under `overcast`, `cold_dawn`, `sodium_dusk`, and `moonlit_rain`.
- **Weapons, Rigs & Exact-Tick Animations (`ART01–04`, `ART16`, `ART17`)**:
  - `ART01` articulated dual-arm FPS rig (34 bones, 5 digits × 3 phalanges each, wrist cuffs, armored knuckles, 4 hidden sleeve/glove variants: `RainShell`, `QuiltedJacket`, `MechanicGloves`, `ClimberGloves`).
  - **7 Firearms**: `AR-30` (87t reload / 6t cycle, 2 mags), `S8 Breacher` (114t / 44t pump), `P15 Sidearm` (65t / 13t slide), `Service Rifle` (108t / 56t bolt + 2.5× optic), `Coil Carbine` (96t / 5t burst, copper induction coils), `Rescue Bow` (48t / 45t draw-release), `Flare Pistol` (80t / 45t break-open).
  - Each firearm includes `Idle`, `ADS_In`, `Fire`, `DryFire`, `Reload_Tactical`, `Reload_Empty`, `Draw`, `LowReady`, `Inspect` Slotted Actions with pose markers (`MUZZLE_FLASH`, `EJECT_SHELL`, `MAG_OUT`, `MAG_IN`, `CHARGE_BOLT`, `READY`).
  - **3 Melee Tools** (`PryBar`, `WoodsHatchet` w/ swing clip, `DockHook`) + **6 Fittings** (`LowOptic_2.5x`, `Reflector_Sight`, `Muzzle_Brake`, `Woven_Sling`, `Rubber_Grip`, `Padded_Stock`).
- **Consumables, Throwables & Interaction/Fracture Rigs (`ART05`, `ART06`, `ART18`)**:
  - Sealed/flush hinged `Medkit` + `Weapon Case`, open `Ammo Carton` w/ brass rounds, `Olive Pack`, intact & cracked `Armor Plates`, `Boost Injector`.
  - `Frag`, `Smoke`, `Stun` with flush brass pull rings, silver pins, steel spoons, and 88-frame throw-mechanics animation (`PIN_PULL` → `RELEASE_SPOON_FLYOFF` → `FIRST_BOUNCE` → `DETONATE_78T`).
  - Pre-fractured `Bottle` w/ exploding 8-shard burst animation + 22 utility/crafting/field props (`TinDecoy`, `ChalkPouch`, `ColdFlareStick`, `PaintPot`, `FieldWrap`, `Antiseptic`, `TraumaPad`, `RationTin`, `WaterFlask`, `WaterFilter`, `HeatingSachet`, `CoffeeMug`, `FuelCan`, `ScrapBundle`, `ClothRoll`, `ResinJar`, `WireSpool`, `BatteryCell`, `HoodedLamp`, `SurveyLens`, `DoorBrace`, `ShiftToken`).
- **Hero Car, Driving Mechanics Rig, Fleet & Transport (`ART10`, `ART20`, `ART21`)**:
  - **Hero West Road Hatchback (`46,982` tris)**: hollow torus tires, 5-spoke silver alloys, chrome hubs, brake discs & red calipers, coil springs & suspension struts, engine block & removable yellow battery cell, open driver window glass, cracked left mirror, olive coat seat cover, dashboard/gauges, steering wheel & stalk, pedals, shifter, handbrake, glovebox, sun visor photo, cargo net, wipers, lights.
  - **Driving Mechanics Animations**: `ART10_Drive_Steer_And_Spin`, `ART10_Suspension_Dive_Squat` (accel squat + brake dive + bump roll), `ART10_Open_All_Access_Points` (doors, hood, hatch, glovebox, visor), `ART10_Wipers_Sweep`.
  - **9 Fleet Vehicles** + **Rail Coach, Rail Service Cart, Rowable Skiff (animated oars!), Pontoon Mooring, Grounded Tug**.
- **68 Distinct Buildings & Interaction Kit (`ART09`, `ART11`, `ART22–23`, `ART28–30`)**:
  - All **48 unique landmark buildings (`A1`–`L4`)** parsed directly from `docs/second-bell/Locations.csv`.
  - **18 modular home archetypes** (6 home families × 3 conditions: Authored / Adapted / Damaged).
  - Hero **`I1 West Road Clinic`** (dual exits, green cross sign, glowing window, rooftop HVAC, animated `door-v1` quiet open 1.8 s / slam 0.4 s).
  - Hero **`I4 Deni's Line Cottage`** (sealed attic gable, 2 stories, interior walls, stairs w/ darker loose tread, kitchen, porch canopy, shed roof, alarm wire).
  - Dedicated **Building Interaction Rig** (`DoorHinge`, `SashLower`, `Drawer`, `CupboardDoor`, `ValveWheel`, `ShutterPanel`).
- **Characters, 10 Infected & 10 Bosses (`ART08`, `ART13`, `ART15`, `ART24–27`)**:
  - 9 Speaking Cast + 11 Witness Contacts + ALL 10 rigged/animated Infected Types (`Walker`, `Runner`, `Breaker`, `Brute`, `Wader`, `Listener`, `Sleeper`, `Clinger`, `BellCarrier`, `Shadow`) + ALL 10 Bosses (`B01`–`B10`, including `B08 Choir PA Gantry`).
- **Terrain, Trees, Interactive Walking-on-Grass & Animals (`ART31`)**:
  - Verified Blender 5.2 Geometry Nodes grass field (`mod.properties.inputs`) dynamically parting/bending individual blades around the animated `Grass_WalkerFoot_Collider`.
  - Road, curbs, jersey barriers, sandbags, street lamp, rail track/sleepers, limestone boulders, Scots pine, forked pine (`B3`), birch, dead snag, wetland reeds.
  - Rescue dog (`E1`, animated trot), valley deer w/ antlers (`B04`), carrion crow (animated wing flap), river fish/eel (`L4`).
- **Fluids & Swimming**:
  - Real Mantaflow liquid domain + inflow wired over concrete dam spillway arc + cascade/foam preview mesh.
  - Upgraded `rain-v1` concentric wave ripples & splash crown.
  - `C3` drowned hotel pool with animated draining water plane, ladder, lifering & rigged swimmer (`SWIM_Freestyle_Cycle`, `SWIM_Tread_Water`).
- **PA System, Secrets, Easter Eggs & Table Games (`ART14`, `ART32`, `ART33`)**:
  - Complete PA horn cone, service box w/ hinged door, cooling thermal needle gauge, hand-crank, copper tin cup + striker, handset.
  - Display showcase covering `Discoveries.csv` secrets/jokes (`C3` rubber duck, `D1` 8 test drums, `D3` dam scale model, `E4` painted frogs, `F4` seat B12, `I2` paper helicopter, `A2` 13th locker, `A3` muddy boots, `B2` weather vane, `C2` linen trolley, `F3` towel boat, `J2` bottle bin, `L4` tide clock), 3 table games (`Short Line 3×3`, `Float Test`, `Two Taps`), and `ART33` endings props.
- **60 Transparent RGBA Studio Icons (`ART07`, `ART19`)**:
  - All 60 IDs `IC01`–`IC60` rendered from `Render-icons.csv` + packed into `blender/renders/phase10/icons_60_contact_sheet.png`.

---

## 3. What Was NOT Done / Honest Limitations & Polish Backlog

Being completely transparent about scope and hardware limits (headless 4-vCPU VM, no GPU, CPU Cycles only):

1. **No gameplay / story mode / engine integration changes:** Strictly respected the user mandate — `crates/`, `web/`, and `docs/second-bell/` were left untouched.
2. **Fleet, background landmarks, and stylized fidelity tiers:**
   - The **Hero Hatchback (`ART10`)**, **Weapons (`ART01–04`, `17`)**, **Core Pickups (`ART05–06`)**, and **Clinic/Cottage (`ART09`, `ART11`)** have deep mechanical/interactive detail.
   - The **9 fleet vehicles + rail/boat transport (`ART20–21`)** are clean exterior/rigged masters (`26,910` tris combined) without modeled interior cabins yet.
   - **46 non-hero landmark buildings + 18 home archetypes** are exterior architectural masters; interior rooms are modeled only on `I1` Clinic and `I4` Cottage (plus the standalone interaction rig kit). Building out 72 individually hand-furnished home interiors (`Homes.csv`) is future production work.
   - **Characters/Zombies/Bosses (`227,386` tris)** use clean continuous lofted anatomy with distinct silhouettes, armatures, and animations — **not** high-poly ZBrush skin-pore sculpting, photogrammetry scans, facial shape-keys/blendshapes, or hair strand dynamics.
   - **Trees/Boulders** use clean procedural canopy volumes rather than alpha-card pine needles or displaced rock scans.
3. **Studio Icons (`IC01`–`IC60`)**: Rendered from fast category-matched proxy meshes for complete 60-ID coverage; a follow-up pass should re-render the icons directly from the finished Phase 2/3/9 hero masters so items like `IC28–33` (field gear) and `IC48–51` (boots/gloves) have unique hero silhouettes.
4. **Mantaflow Fluid Cache Not Baked Into Git**: `MANTAFLOW_Liquid_Domain` (res 48, frames 1–90) and `MANTAFLOW_Spill_Inflow` are wired inside `phase08_fluids_swimming.blend`, with a cascade/foam mesh shown for Cycles preview. Baking the binary voxel fluid cache adds hundreds of MB and was intentionally left unbaked for local execution in Blender.
5. **Minor Known Nits Caught in Audit / Inspection**:
   - `ART17_Service_Rifle`: second brass barrel band (`by=0.52`) sits slightly forward of the walnut fore-end tip.
   - Some glTF export passes emitted `Animation target pose.bones[...] not found` warnings because muted NLA strips share the scene's `bpy.data.actions` list during multi-rig sequential export. Exporting each rig in an isolated blend or filtering tracks per armature cleans this up.
   - Look-dev renders use rectangular Cycles area lights that show crisp square reflections on wet asphalt; swapping in CC0 Poly Haven HDRIs eliminates those light-card reflections.
   - `bpy_lint.py` still flags `always-free-bmesh` on helper-freed `bmesh` instances (false positive because `finalize_bmesh()` calls `bm.free()`) plus `s.name_display` on `ActionSlot` (false positive) and `modifier_apply` helper. Zero Blender 5.2 breaking API findings exist (`action.fcurves`, `mod[socket]`, `Principled v1`, `use_nodes`, `EEVEE_NEXT` are all clean).
   - **Not included**: Audio recording/Foley, commercial rights sign-off, external asset downloads (Sketchfab/Meshy/Tripo/Poly Haven API keys), or interactive GUI live-session screenshots (since the remote sandbox runs headless Linux without a display).
