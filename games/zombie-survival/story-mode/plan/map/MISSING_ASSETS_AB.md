# Second Bell · Missing & Incomplete Assets Audit — Master Map, District A & District B

Verified directly against repository files, Git LFS pointers, Blender scripts, GLB node dumps, and manifests in `rg-engine` (branch `main`, base commit `f8202a5`).

**Zero-placeholder policy:** Assets marked **`CATALOG FALLBACK`**, **`EXTERIOR ONLY`**, **`NOT CREATED`**, or **`LFS NOT PULLED`** are **not** replaced with fake box buildings or dummy props in [`build_districts_ab_map.py`](../../../../../blender/scripts/phase11_map/build_districts_ab_map.py). Uncreated hero landmarks/outposts/homes appear only as non-renderable Empty locators inside `00_Missing_Hero_Asset_Anchors`.

---

## Status Legend

| Status | Meaning |
| --- | --- |
| **`REAL GLB`** | Binary `.glb` (`glTF` header) verified on disk and placed directly in the District A/B map scene. |
| **`EXTERIOR ONLY`** | Dedicated sculpted mesh exists in Blender script, but lacks walkable interior, doors/collision, or interactive props. |
| **`CATALOG FALLBACK`** | Only a generic randomized box-with-windows fallback exists in [`build_50plus_buildings_catalog.py`](../../../../../blender/scripts/phase07_buildings/build_50plus_buildings_catalog.py) (lines 524–571). Must be authored in Blender before production sign-off. |
| **`NOT CREATED`** | No dedicated `.blend`, `.glb`, or generator function exists anywhere in the repository. |
| **`LFS PTR (UNPULLED)`** | Exists in Git LFS on remote, currently a ~132-byte pointer in this checkout (pullable via `git lfs pull -I ...`). |
| **`ENGINE MISSING`** | Requires runtime/engine code outside Blender (physics, shaders, AI, audio occlusion). |

---

## 1. District A · Crown Mine — Landmarks, Outpost, Homes & Props

| Asset / Feature | ID / Location | Status | What Exists | What Must Still Be Created |
| --- | --- | --- | --- | --- |
| Extractor stairs | `A1` · `(550, 4310)` · `X02Y17` | **`CATALOG FALLBACK`** | Generic limestone box in `build_50plus_buildings_catalog.py` | Rock stair, compressed fan duct, twin deafening extractor fans, inward-pivoting grate, 3 frayed airflow ribbons, white-dust overhead Clinger roosts, rear return arrows |
| Gallery grille | `A2` · `(1230, 4600)` · `X04Y18` | **`CATALOG FALLBACK`** | Generic box; **placement note:** corrected to `160 m` lift base (was `190 m` in `terrain.rs`) | Mess hall, black grille with waist-height brass token slot & finger clearance both sides, token halves, rear mess light framing Ana, dead miner's tool-roll niche, **Thirteenth locker** secret (12 hooks / loose swinging hook / wall panel / hand-stitched glove finish) |
| Ridge shelter | `A3` · `(920, 5280)` · `X03Y21` | **`CATALOG FALLBACK`** | Generic box; real `P10_PA_System.glb` & `P4_Tavi_Moss.glb` placed nearby | Central **65 m freight lift shaft** (`160 → 225 m`), separate descending cage & ladder return, striped freight edge, tiered bunks, 24-bed annex behind flag curtains, `S18` closed fire-door bunk wing, fresh-air flaps, heat outlet, roof ladder lock, 3 pairs of muddy boots (local joke) |
| Listening post | `A4` · `(1690, 5540)` · `X06Y22` | **`CATALOG FALLBACK`** | Generic box; real `R00_Shard_Master.glb` placed at `R06` offset | Low snow-catching roof, listening chair with short caster & chalk scuff (`R06`), writing desk, meal tray, survey lens mount, downhill hatch, separate downhill service cabin |
| Fan hut (outpost) | `A5` · `(730, 4310)` · `X02Y17` | **`NOT CREATED`** | Reuses generic `HOME_Keeper_Cabin_Adapted` in valley loader | Dedicated 2-bay outpost: ribbon windsock, fan duct, spare filter mount, rear gap, salvage cabinet |
| `A01`–`A06` Homes | `Quarry_Terrace` (`A01`–`A06`) | **`CATALOG FALLBACK`** | Generic 3-state archetype (`Authored`/`Adapted`/`Damaged`) | Dedicated hero interiors & clue props: `A01` shortened sleeves & flag cloth, `A02` paper swallows & draft vent, `A03` stove & half-fit pan + 2 rations, `A04` limestone notebook & hollow wall niche, `A05` collapsed stair clothesline messages, `A06` hearing defenders & whistling stove |
| `S17` Twelve left boots | `A2`–`A3` | **`NOT CREATED`** | Audio takes (`vo_s17_*`) exist | 12 left work boots, lamp hooks, stitch-colored right boots, filled scout boots, folded stretcher cloth |
| `S18` A room of their own | `A3`–`A4` | **`NOT CREATED`** | Audio takes (`vo_s18_*`) exist | Salvage flag curtains across 2 empty frames, red-thread clinic key, white-duty-ribbon communal key |
| `R06` Short-caster chair | `A4` · `R06` | **`NOT CREATED`** | `R00_Shard_Master.glb` shard wedge exists | Authored rolling chair with 1 short caster, chalk scuff floor decal, empty recess decal |
| `B04` Arena rig & net | `A3` lift shaft | **`NOT CREATED`** | `p5_boss_b04_rigger.glb` (27 MB **`REAL GLB`**) | Two staggered lift decks, overhead counterline, central cage, two end platforms, safety catch levers at both ends, sweeping loose chain, fall-recovery net, projected drop-shadow indicator |
| `A2`/`A3` stripped cars | `A2` car A, `A3` car B | **`GENERIC STAND-IN`** | Generic `p6_art20_stripped_wreck.glb` (13.9 MB **`REAL GLB`**, tagged `AssetReadiness::GenericStandIn`) | Plan requires *"stripped hatchback variants for both cars"* derived from `ART10` (`p6_art10_west_road_hatchback.glb`, now pulled on disk — 64.77 MB `REAL GLB`) |

---

## 2. District B · Pine Line — Landmarks, Outpost, Homes & Props

| Asset / Feature | ID / Location | Status | What Exists | What Must Still Be Created |
| --- | --- | --- | --- | --- |
| Chair station | `B1` · `(2250, 5310)` · `X09Y21` | **`CATALOG FALLBACK`** | Generic timber box in `build_50plus_buildings_catalog.py` | Loading bay, paired numbered chairs, separate moving chair platform deck, suspended boot rack, brass level, toolbox hiding tape recorder |
| Lookout | `B2` · `(2600, 4540)` · `X10Y18` | **`EXTERIOR ONLY`** | Dedicated sculpted tower (`BLDG_B2_Lookout`, 8,108 verts / 8,260 polys) placed in scene | Walkable interior cab, fire-stairs collider & `IC64` Snowglass S3 mount, red beacon rig, 3 weather vanes + roofer's apology note (local joke), glass map case, signal flag, bare pine shelf |
| Radio studio | `B3` · `(3160, 5570)` · `X12Y22` | **`CATALOG FALLBACK`** | Generic timber box; real `P4_Sal_Mendel.glb` placed nearby | Two angled double-glass acoustic rooms framing forked pine twice, sealed sound booth, separate reel spindles, splice lever, frosted-window lamp, trash carousel, 3 grease-pencil tape fragments, studio mirror pair, hidden weather-report reel (`Clean room` secret) |
| Firebreak | `B4` · `(3700, 4720)` · `X14Y18` | **`CATALOG FALLBACK`** | Generic box; sculpted scorched limestone bowl carved in terrain | **3 turntable PA horns** overlooking scorched bowl, flat rear inspection plates (casting long shadows), shed ramp, fallen tower, scorched grass/ash rim dressing |
| Needle hut (outpost) | `B5` · `(2600, 4380)` · `X10Y17` | **`NOT CREATED`** | Reuses generic `HOME_Keeper_Cabin_Adapted` in valley loader | Dedicated 2-bay outpost: broken vane, bolt rack, pine shelf, rear gap, salvage cabinet |
| `B01`–`B06` Homes | `Keeper_Cabin` (`B01`–`B06`) | **`CATALOG FALLBACK`** | Generic 3-state archetype (`Authored`/`Adapted`/`Damaged`) | Dedicated hero interiors & clue props: `B01` circle-worn floor & rotating chair, `B02` blanket tent & kitchen mic, `B03` hanging cracked chair & high cupboard, `B04` deer canvas on swinging easel, `B05` 2 camp beds over single intact joist, `B06` scorched recording slate in ash pan |
| `S19` Weather permitting | `B2`–`B1` | **`NOT CREATED`** | Audio takes (`vo_s19_*`) exist | Storm pennants, 3 stepped snow caps, buried copper return conductor, ski-tow wheel & slack cable curve |
| `S20` A minute of silence | `B3`–`B4` | **`NOT CREATED`** | `extras/s20_reference.ogg`, `s20_altered.ogg`, `vo_s20_*` exist | Minute tape strip under glass, two waveform cards with identical bird marks, hunter's map pocket |
| `ForkedPine_B3` | `B3` sightline | **`NOT CREATED`** | Generic `P8_Tree_ScotsPine_Hero.glb` (**`REAL GLB`**) | Unique two-trunk hero pine silhouette framed twice in `B3` studio mirrors (`Clean room` secret) |
| `DeadSnag` / `R09` bark | `B4` · `R09` | **`NOT CREATED`** | `R00_Shard_Master.glb` shard wedge exists | Burned pine snag casting broken shadow across horn plate, peelable charred bark strip, empty recess decal |
| Chair-line pylons & chairs | `B1`–`B2` overhead | **`NOT CREATED`** | Steel cable catenary spline in Blender scene | Copper pylons, sheaves/bullwheels, suspended two-seat chair gondolas & cable-car hull for `M23` |
| `B2`/`B3` stripped cars | `B2` car A, `B3` car B | **`GENERIC STAND-IN`** | Generic `p6_art20_stripped_wreck.glb` (13.9 MB binary GLB, tagged `AssetReadiness::GenericStandIn`) | Plan requires *"stripped hatchback variants for both cars"* derived from `ART10` (`p6_art10_west_road_hatchback.glb`, now pulled on disk — 64.77 MB `REAL GLB`) |
| `B4` fallen tower | `B4` firebreak entry | **`NOT CREATED`** | Referenced in District B landmark table (`Shed ramp or fallen tower`) | Dedicated collapsed timber/steel lookout frame leading into B4 horn deck |
| `B4` deer hind variant | `B4` `(3727.5, 4742)` | **`GENERIC STAND-IN`** | Scene places 2nd `ANIM_ValleyDeer_B04.glb` scaled `0.88` for the hind (leaves buck antlers visible) | `systems/wildlife.rs` specifies *"pair on B4 tree line … hind animal has pale ear tip"* — needs dedicated antlerless pale-ear hind mesh/texture variant |
| Build-kit story props | `A1`–`A4`, `B1`–`B4` | **`NOT CREATED`** | Named props in district specs | Soup tins (`A`), dead miner's tool roll (`A2`), survey lens (`A4`/`B2`), sandbag (`B1`), toolbox + hidden tape recorder (`B1`), scorch strip (`B4`) |

---

## 3. Equipment & Weapon Assets (Districts A & B)

| Code | Item | Site / Access | Status | Notes |
| --- | --- | --- | --- | --- |
| `IC18` | Hatchet | `B1` · local search | **`REAL GLB`** | `blender/exports/art16_hatchet.glb` (22.5 MB) placed in scene |
| `IC22` | Resin | `A2` · local search | **`NOT CREATED`** | No standalone `.glb` in `blender/exports/phase03/` |
| `IC37` | Bolt bundle | `B2` · local search | **`NOT CREATED`** | Atlas calls for *"New B2 bolt bundle"*; no GLB yet |
| `IC43` | Sling | `A3` · local search | **`NOT CREATED`** | Weapon fitting; no standalone `.glb` |
| `IC45` | Padded stock | `B1` · local search | **`NOT CREATED`** | Weapon fitting; no standalone `.glb` |
| `IC47` | Quilted jacket | `A3` · local search | **`NOT CREATED`** | Wearable item; no standalone `.glb` |
| `IC57` | Heating sachet | `B5` · local search | **`REAL GLB`** | `blender/exports/phase03/P3_HeatingSachet.glb` placed in scene |
| `IC64` | Snowglass S3 | `B2` · after M21 fire stairs | **`NOT CREATED`** | Weapon GLB absent from `blender/exports/` (only icon PNG exists) |

---

## 4. Shared Karst Valley Environment & Prop Kits

| Asset | Status | Notes |
| --- | --- | --- |
| `P8_Tree_ScotsPine_Hero.glb` | **`REAL GLB`** | 5.7 MB, 2,200 instanced placements across B conifer saddle & A ridges |
| `P8_Tree_Birch.glb` | **`REAL GLB`** | 399 KB, placed on lower approaches |
| `P8_Karst_Rocks.glb` | **`REAL GLB`** | 5.4 MB — multi-rock cliff slab split into individual pale-limestone boulders in `build_districts_ab_map.py` |
| `ANIM_ValleyDeer_B04.glb` | **`REAL GLB`** | 2.3 MB, buck + scaled hind pair at `B4 (3722, 4738)` / `(3727.5, 4742)` |
| `ANIM_CarrionCrow.glb` | **`REAL GLB`** | 2.5 MB — **ambient** crows placed at `A3` & `B4` (distinct from authored narrative perches `K2`, `H1`, `F4`) |
| `DryFescue`, `WetSedge`, `ShrubFernCards`, `ReedsCattails`, `G07_AltVegetation` | **`NOT CREATED`** | Referenced in `systems/terrain.rs`; no standalone GLBs |
| `P8_RoadModules` (curbs, puddles, viaducts, chevrons, washout ends) | **`NOT CREATED`** | Roads are currently skirted textured ribbon meshes in Blender |
| District wayfinding signs, painted trail/return arrows & orange route markers | **`NOT CREATED`** | Required for 78-link no-marker return tests |
| Outdoor PA horn poles, numbered horn cones & concrete plinth/post | **`NOT CREATED`** | `P10_PA_System.glb` holds the refuge cabinet/crank/handset/dial only — no outdoor mast horn or wall/post mount plinth |
| `P10_Discoveries_And_StoryProps.glb` split rigs | **PARTIAL** | 15.4 MB **`REAL GLB`** exists, but `P10_H2_A2_PrintBlock_CopperGrip_Hooks` and `P10_Journal_And_BrassGrille_Present` combine unrelated districts into single static meshes — must be split into standalone interactive props |

---

## 5. Vehicles, Infected, Bosses, Cast & Weapons Audit

### Verified **`REAL GLB`** on Disk (used directly in District A/B scene)
- **Boss:** `p5_boss_b04_rigger.glb` (27.5 MB)
- **Infected (A/B encounters):** `p5_inf01_walker.glb` (14.6 MB), `p5_inf02_runner.glb` (13.6 MB), `p5_inf06_listener.glb` (11.8 MB), `p5_inf07_sleeper.glb` (15.4 MB), `p5_inf08_clinger.glb` (31.7 MB)
- **Vehicles:** `p6_art20_delivery_van.glb` (22.6 MB), `p6_art20_ambulance.glb` (23.9 MB), `p6_art20_flatbed_truck.glb` (33.6 MB), `p6_art20_salvage_truck.glb` (29.3 MB), `p6_art20_taxi.glb` (22.7 MB), `p6_art20_maintenance_jeep.glb` (22.4 MB), plus `p6_art20_stripped_wreck.glb` (13.9 MB, flagged **`GenericStandIn`** for the 4 `ART10` stripped hatchback slots)
- **Equipment / Shards / Props:** `art16_hatchet.glb` (22.5 MB), **21 GLBs in `phase03/`** (`19` `P3_*.glb` + `R00_Shard_Master.glb` 7.5 MB [filtered to `R00_Shard_LOD0` in map builder] + `C4_Suspended_Basket.glb` 7.1 MB for District C), `phase07_buildings/P7_ModularKit_And_Interactions.glb` (20.0 MB), `phase09_water_vfx/P9_Water_Systems.glb` (25.5 MB), `phase10_props_icons/P10_PA_System.glb` (14.2 MB), `phase10_props_icons/P10_Discoveries_And_StoryProps.glb` (15.4 MB)
- **Named Cast (all 21 exist as **`REAL GLB`**; note `ASSET_AUDIT_LEDGER.md` flags P4 meshes as rigged proxies needing sculpted anatomy & facial shape keys for AAA):** `P4_Ana_Orra.glb`, `P4_Tavi_Moss.glb`, `P4_Deni.glb`, `P4_Sal_Mendel.glb`, `P4_Lev_Orra.glb`, `P4_Kim_Quill.glb`, `P4_Nara_Pham.glb`, `P4_Inez.glb`, `P4_Oren_Saye.glb`
- **Icons:** 68 PNG renders verified in `blender/renders/phase10/icons/` (`IC01`–`IC60` + variants)
- **Blender toolchain note:** District A/B map scene was built & rendered using **Blender 4.0.2** (Ubuntu 24.04 apt package), whereas `ASSET_AUDIT_LEDGER.md` standardizes on **Blender 5.2.6 LTS** for layered-Action animated masters.

### **`LFS PTR (UNPULLED)`** — Remaining Unpulled LFS Assets (After Pulling C/D/E Set)
- **Remaining Infected:** `p5_inf03_breaker.glb`, `p5_inf04_brute.glb`, `p5_inf09_bellcarrier.glb`, `p5_inf10_shadow.glb`
- **Remaining Bosses:** `p5_boss_b01_conductor.glb` .. `p5_boss_b03_usher.glb`, `p5_boss_b06_apron.glb`, `p5_boss_b07_coupled.glb`, `p5_boss_b10_waxkeeper.glb`
- **Remaining Vehicles/Transport:** `p6_art20_utility_van.glb`, `p6_art21_*` (rail coach, cart, signals, tug, pontoon, skiff)
- **Weapons/Hands/Library/VFX:** `art01_fps_arms_rigged.glb`, `art16_prybar.glb`, `art17_ammo_box.glb`, `art17_coil_carbine_rigged.glb`, `art17_flare_pistol_rigged.glb`, `art17_service_rifle_rigged.glb`, `FPSArms_V1..V4.glb`, `P1_Materials_Library.glb`, `P9_Swimming_Rig.glb`, `P9_VFX_Flipbooks.glb`

---

## 6. Audio, VFX & Engine Systems Not Yet Complete

### Audio (Verified in `games/zombie-survival/story-mode/assets/audio/second-bell/`)
- **Present on disk:** `masters/amb_chalk_crown_mine.wav`, `masters/amb_pine_radio_studio.wav`, `masters/b04_1.wav`–`b04_3.wav`, `masters/fan.wav`, `masters/token.wav`, `masters/winter.wav`, `masters/chair.wav`, `masters/radio.wav`, `masters/wind.wav`, `masters/carousel.wav`, `masters/false_horn.wav`, `extras/s20_reference.ogg`, `extras/s20_altered.ogg`, all `masters/inf_*_{alert,attack,fall,idle,impact}_{1..3}.wav`, `masters/vo_s17_*`, `masters/vo_s18_*`, `masters/vo_s19_*`, `masters/vo_s20_*`.
- **Still pending production:** **All `1,454 / 1,454` rows in `manifest.tsv` carry `approval: pending`** (including ambience beds, boss/encounter SFX, and Piper TTS voice takes), plus runtime 3D spatialization & double-glass acoustic occlusion filter at `B3`.

### VFX & Shaders (**`NOT CREATED`** / **`ENGINE MISSING`**)
- Overhead falling grit & white limestone dust particles (Clinger tells at `A1`/`A2`/`B2`)
- Frost/breath mist & snowdrift accumulation (`A3`/`A4`)
- Sound-pulse visualization: square broadcast pulse vs two round living-reply marks
- Interactive bending grass shader (`Interactive_Grass_Field` / `WalkerFoot_Collider`)
- Magnetic shard dust VFX

### Engine Runtime Systems (**`ENGINE MISSING`** — tracked with `valley_bridge.rs`)
- Wheeled vehicle suspension & driving physics on `rg_physics::Dynamics`
- Moving 65 m freight lift & separate descending cage (`A2 ↔ A3`) and chair-line deck (`B1 ↔ B2`)
- `B04 The Rigger` 3-phase combat state machine, hook-pin damage (180), sweeping chain & safety catch
- `B3` destructible double-glass acoustic boundary tied to `M22` gate (data-level gate implemented in `districts_ab::b3_acoustic_state`; live glass physics & audio filter still pending)
- `B4` turntable horn rotation & deterministic crowd redirection into limestone bowl (persisted across reload)
- Buoyancy / swimming physics, native desktop streaming renderer for full 8 × 6 km `32 × 24` cells
- Acceptance walk enforcement in 3D renderer (zero-side-story vs full-certificate routes, 78 bidirectional links, 72-person departure accounting)

---

## 7. Recommended Next Blender Authoring Order (Highest Impact First)

1. **`BLDG_A1_Extractor_stairs` + `A1–A2` compressed fan tunnel** (sets M19 teaching space & Clinger ceiling roosts)
2. **`BLDG_A2_Gallery_grille` + `BLDG_A3_Ridge_shelter`** (65 m lift, descending cage, `B04` arena, `S18` wing, 24-bed annex)
3. **`BLDG_B3_Radio_studio` + `ForkedPine_B3`** (double-glass acoustic boundary, `M22`, `S20`, `Clean room` secret)
4. **`BLDG_B4_Firebreak` + `DeadSnag` (`R09`) + turntable PA horn trio + fallen tower** (`M35` crowd redirect showcase)
5. **`BLDG_B1_Chair_station` + overhead pylons/chairs** (`M21`–`M23` vertical sightline)
6. **`BLDG_A4_Listening_post` + `R06` short-caster chair**, **`A5` Fan hut**, **`B5` Needle hut**, and `B2` interior/vanes upgrade
7. **Equipment GLBs (`IC64` Snowglass S3, `IC37` bolt bundle, `IC22`, `IC43`, `IC45`, `IC47`)**, **12 Hero home clue kits (`A01`–`A06`, `B01`–`B06`)**, **PA mast/plinth**, and **`ART10` stripped hatchback variants**

---

## 8. Continuation — Districts C, D & E (NEW Missing Assets Only)

> **No-duplication rule:** Shared assets already flagged above in Sections 1–6 (such as `DryFescue`, `WetSedge`, `ShrubFernCards`, `P8_RoadModules`, wayfinding signs/arrows, outdoor PA horn poles/plinths, `P10_Discoveries_And_StoryProps.glb` static splitting, `P4_*` rig/facial upgrade, `manifest.tsv` pending audio approval, grass-bend/sound-pulse/shard VFX, vehicle/swimming physics, streaming renderer, and acceptance walk) are **not repeated** here. Only assets newly missing in Districts C, D, and E are listed below.
>
> **Real GLBs verified & pulled on disk for C/D/E (no longer unpulled LFS pointers):** `BLDG_D4_Master_relay.glb` (8.64 MB), `C4_Suspended_Basket.glb` (7.12 MB — 3.6 × 2.4 m, 8 footprint pairs), `p5_boss_b05_bathers.glb` (35.14 MB), `p5_boss_b08_choir.glb` (28.11 MB), `p5_boss_b09_whitedog.glb` (23.38 MB), `p5_inf05_wader.glb` (13.95 MB), `p6_art10_west_road_hatchback.glb` (64.77 MB), `p6_art20_service_pickup.glb` (33.81 MB), `art17_rescue_bow_rigged.glb` (3.90 MB), `P9_Water_Systems.glb` (25.51 MB), `P10_PA_System.glb` (14.22 MB), `P10_Discoveries_And_StoryProps.glb` (15.44 MB), `ANIM_RiverTrout.glb` (2.85 MB), `ANIM_RescueDog_E1.glb` (6.36 MB), `P3_Antiseptic.glb` (2.64 MB), `P3_TraumaPad.glb` (2.74 MB), `P3_WaterFilter.glb` (2.77 MB), `P3_WaterBottle.glb` (1.95 MB).
>
> **Audio verified on disk (still pending review in `manifest.tsv`):** `amb_reed_port_lake.wav`, `amb_dam_crest.wav`, `b05_1..3.wav`, `b08_1..3.wav`, `b09_1..3.wav`, encounter cues (`trout`, `trolley`, `pool`, `weight`, `flag`, `valve`, `basket`, `relay`, `dog`, `stake`, `chain`, `pump`), and 7 `.wav` takes each for `vo_s15_`, `vo_s16_`, `vo_s21_`, `vo_s22_`, `vo_s23_`, `vo_s24_`.

### 8.1 District C · Lake Vela — New Missing Landmarks, Outpost, Homes & Props

| Asset / Feature | ID / Location | Status | What Exists | What Must Still Be Created |
| --- | --- | --- | --- | --- |
| Resort gate | `C1` · `(4310, 4550)` · `X17Y18` | **`CATALOG FALLBACK`** | Generic box in catalog; real `ANIM_RiverTrout.glb` placed in nearby Lake Vela shallows (note: atlas coord `(4328, 4562)` lies on dry shore; needs carved inlet cove if kept exact) | Gate pillars with climbing blue flood ticks, strung canceled luggage tags across low entry, roof flags marking high path, fallen gauge board, lake tram landing |
| Lake infirmary | `C2` · `(4640, 5300)` · `X18Y21` | **`CATALOG FALLBACK`** | Generic box; real `P10_PA_System.glb`, `P4_Eda_Noll.glb`, `P3_Antiseptic.glb`, `P3_TraumaPad.glb`, `p6_art20_ambulance.glb` placed | Refuge glass wall separating linen beds from loading edge, flipping-handle trolley, loose rotating room digit `6`/`9` (`No room 6` secret + dry linen cache), dry cot behind doors |
| Drowned hotel | `C3` · `(5300, 5020)` · `X21Y20` | **`EXTERIOR ONLY`** | Sculpted 3-story `BLDG_C3_Drowned_hotel` (balconies, portico, flooded band, pool terrace, tilted umbrellas) + `P9_Pool_Drain_Basin` + `P10_C3_RubberDuck` | Walkable interior, **two dry roofs**, **high kitchen bypass**, luggage hoist above pool rim, empty tiled pool shell with stepped rim & twin intakes, **independent movable pool water plane** (decoupled from 152 m lake), cable staging room (`M36D`), **bed-sheet visual guide strips** (`M36B`), drowned **model town with relief copy** (`M24D`) |
| Cable landing | `C4` · `(5740, 5610)` · `X22Y22` | **`CATALOG FALLBACK`** | Generic shell; real **`C4_Suspended_Basket.glb`** (3.6 × 2.4 m, 8 footprint pairs) + `P4_Rafi_Pell.glb` placed | Yellow cable stripe across passenger rail, rolling ballast carriage, folding guard, load pointer, water-drum ballast racks (`M37B`), manual fallback descent rigging (`M37C`) |
| Lost luggage (outpost) | `C5` · `(4180, 4550)` · `X16Y18` | **`NOT CREATED`** | Empty locator only | 2-bay outpost: lost luggage pile, red parasol, dry wrap, tram stairs, rear gap, salvage cabinet |
| `C01`–`C06` Homes | `Flood_House` (`C01`–`C06`) | **`CATALOG FALLBACK`** | Stone/timber piling pier markers placed under lake-exclusion homes **`C01`, `C03`, `C06`** (`ld < 1.15`) | Dedicated interiors, dry upper walkway bridges for `C01`/`C03`/`C06`, and clue props: `C01` stair flood towels, `C02` floating boat-painter sample boards, `C03` fan-cord drying prints & fragile album, `C04` tag-covered tea chest step, `C05` split paddle wall brace & spare line, `C06` tilted bath plug drain & locker key |
| `S21` Vacancy | `C2`–`C3` | **`NOT CREATED`** | Audio takes (`vo_s21_*`) exist | Hanging guest book on ribbon over pool with separately hinged lining, wind-pulled luminous guide strip, annex staff passage |
| `S22` No ballast | `C1`–`C4` | **`NOT CREATED`** | Audio takes (`vo_s22_*`) exist | Abandoned luggage train, eight-mark balance scale, scuffed weighted cases, separate roller axles, swinging test rope |
| `B05` Pool arena rig | `C3` pool | **`NOT CREATED`** | `p5_boss_b05_bathers.glb` (35.14 MB **`REAL GLB`**) | Chipped red tile & depth numbers for 4 lanes, twin valves (either order), lifeguard chair with full valve sightlines, droppable lane dividers, 3 breakable anchor floats (`75` dmg each), dry gutter reset ledges |

### 8.2 District D · Spill Crown — New Missing Landmarks, Outpost, Homes & Props

| Asset / Feature | ID / Location | Status | What Exists | What Must Still Be Created |
| --- | --- | --- | --- | --- |
| Crest house | `D1` · `(6330, 5320)` · `X25Y21` | **`CATALOG FALLBACK`** | Generic box; real `P10_PA_System.glb`, `P4_Oren_Saye.glb`, `ARCH_D_CrestConcreteArc` placed | Refuge square window framing far ridge, **8 test drums in two fours** + `"still eight"` test board (local joke), separate **brass return bell** over platform (independent of PA), drum layby & safe turn for `C4–D1` crew, muster/certificate board |
| Counterweight hall | `D2` · `(7140, 5650)` · `X28Y22` | **`CATALOG FALLBACK`** | Generic box; real `R00_Shard_Master.glb` (`R07`) placed | Exposed swinging counterweight runway behind mesh, inspection flags legible from both levels, slack pin housing (`R07` contrary flag), noisy bypass wheel + two remote gates, backup railway power bus |
| Penstock stairs | `D3` · `(7610, 4420)` · `X30Y17` | **`CATALOG FALLBACK`** | Generic box; real `P4_Mira_Kale.glb`, `P10_D3_DamModel_Diorama` placed | One **hollow tread** above underside brass plaque (`A dry note` secret), folding-lip inspection basket, dry bypass beneath overhead pressure pipes, isolated public/service valve hall (`M38B`), lit `D3–H4` service stair |
| Master relay | `D4` · `(6620, 4650)` · `X26Y18` | **`REAL GLB` (EXTERIOR)** | **`BLDG_D4_Master_relay.glb`** (8.64 MB, wing buttresses, trash-rack grilles, lattice masts, triple PA horns) + `P9_Dam_Spillway_Structure` + `p5_boss_b08_choir.glb` + `P4_Inez.glb` placed | Interior 3-grated-lane relay cabinet fan, hand-height thick-lead patch bay, **2 closing shutters**, loose mechanical-loop tape, audible-gap manual stop lever, **muster plan printer** (`M38D`), physical striker |
| Separate Arrival Hut | Beyond D skyline `(7860, 5480)` | **`NOT CREATED`** | Empty locator (`MISSING_D_ARRIVAL_HUT_8Lamps`) | Standalone 8-lamp arrival hut with independent return bell (completely decoupled from D4/D1 PA loop) |
| Gauge shed (outpost) | `D5` · `(7420, 4420)` · `X29Y17` | **`NOT CREATED`** | Empty locator only | 2-bay outpost: black float, spare battery, trench entry, rear gap, salvage cabinet |
| `D01`–`D06` Homes | `Keeper_Cabin` (`D01`–`D06`) | **`CATALOG FALLBACK`** | Empty locators only | Dedicated interiors & clue props: `D01` colored string meter wall, `D02` coat-hook rope seat & floor hatch, `D03` stopped diversion clock & plate, `D04` circular valve-wheel table & pantry shutter handle, `D05` bent balcony scaffold, `D06` cracked upside-down brass diver mask |
| `S23` The red stripe | `D1`–`D3` | **`NOT CREATED`** | Audio takes (`vo_s23_*`) exist | Three-pane window wipe-mask red emergency stripe, lookout silhouettes, reflective retreat tape |
| `S24` The spare voice | `D2`–`D4` | **`NOT CREATED`** | Audio takes (`vo_s24_*`) exist | Deeply scratched speech cylinder, crank missing wooden grip, horn separate shutter, blank-air interrupt lamp |
| `R07` Contrary flag | `D2` · `R07` | **`NOT CREATED`** | `R00_Shard_Master.glb` LOD0 placed | Locking inspection arm & opening slack flag housing above bypass |
| `B08` Choir gantry rig | `D4`–`D1` | **`NOT CREATED`** | `p5_boss_b08_choir.glb` (28.11 MB **`REAL GLB`**) | Three converging steel gantries, moving grid gates with warning lamp + chain tension (`2.0 s` reversal telegraph), vibrating live horn cone with alternating white bars & falling red needle, semaphore arm |

### 8.3 District E · Chalk Step — New Missing Landmarks, Outpost, Homes & Props

| Asset / Feature | ID / Location | Status | What Exists | What Must Still Be Created |
| --- | --- | --- | --- | --- |
| Spoil camp | `E1` · `(670, 2460)` · `X02Y09` | **`CATALOG FALLBACK`** | Generic box; real `P10_PA_System.glb`, `P4_Kim_Quill.glb`, `ANIM_RescueDog_E1.glb`, `art17_rescue_bow_rigged.glb`, `P3_WaterBottle.glb` placed | Refuge road-sign windbreak, blue bowl, rescue lead beside canvas survey table, visible bypass through tent, **3 sequential relief-route snags** (`M34A`) |
| Survey rim | `E2` · `(1410, 3140)` · `X05Y12` | **`CATALOG FALLBACK`** | Generic box; real `P4_Yun_Bale.glb`, `R00_Shard_Master.glb` (`R05`) placed | Twin-axis pivoting silver mirror (shielded from noon washout), **lemon survey stakes** with arrows, split rock & pale crescent, bent pine & `Long noon` stone |
| White pit | `E3` · `(1670, 2420)` · `X06Y09` | **`CATALOG FALLBACK`** | Generic box; pale limestone terraced pit & boulders + `p5_boss_b09_whitedog.glb` placed | Chalk-white chute framing 2 bins, sliding kennel grille, whistle cord on dark cleat, shadowed return ladder, rock-cradle ballast baskets & low conveyor (`B09`) |
| Sump shaft | `E4` · `(510, 3680)` · `X02Y14` | **`CATALOG FALLBACK`** | Generic box; real `P10_E4_PaintedFrog_Handwheel` placed | Two differently striped handwheels, wet-wall painted frog + hidden second frog on drain cover (local joke), animated falling water bands revealing yellow footholds, tunnel return arrows |
| Lime weighbridge (outpost) | `E5` · `(1670, 2570)` · `X06Y10` | **`NOT CREATED`** | Empty locator only | 2-bay outpost: yellow scale, chalk heaps, scree approach, rear gap, salvage cabinet |
| `E01`–`E06` Homes | `Quarry_Terrace` (`E01`–`E06`) | **`CATALOG FALLBACK`** | Empty locators only | Dedicated interiors & clue props: `E01` dated medical jars & cracked jar trauma pad, `E02` overlapping transparent holiday/survey map pages, `E03` fluttering cellar-seam blanket, `E04` homemade chess set missing rook & hidden drawer, `E05` half-dry bed & stretch tarp, `E06` limestone-jammed dog flap |
| `S15` The white dog | `E1`–`E3` | **`NOT CREATED`** | Audio takes (`vo_s15_*`) + `ANIM_RescueDog_E1.glb` exist | Staggered clawed vs square chalk print trails, detachable flat-settling rescue harness, split kennel trail |
| `S16` Measure twice | `E2`–`E4` | **`NOT CREATED`** | Audio takes (`vo_s16_*`) exist | Misaligned range poles (yellow/black caps + sliding vernier), flexing load witness mark |
| `R05` Mirror glint stone | `E2` · `R05` | **`NOT CREATED`** | `R00_Shard_Master.glb` LOD0 placed | Liftable cracked stone & pine-shelf return decal |
| `B09` Pit rig & clasps | `E3` pit | **`NOT CREATED`** | `p5_boss_b09_whitedog.glb` (23.38 MB **`REAL GLB`**) | Fresh white handprint decals on hopper lip, empty conveyor diversion, hanging bowl, 2 breakable side clasps (`80` dmg each) |
| Overhead rock cradle | `E2`–`E3` | **`NOT CREATED`** | Yellow cable spline (`E2_E3_CradleOverhead`) | Suspended rock cradle car, ballast baskets, pulleys & early-catwalk landing |
| Rim bridge trestle | `E1`–`E2` over `E3`–`E4` | **`NOT CREATED`** | Grade-separated route crossing (`35.59 m` vertical clearance at `(1046.1, 3011.8)`) | Timber/steel trestle deck spanning above the lit `E3–E4` lower pit gallery |

### 8.4 New Equipment GLBs Missing in Districts C, D & E

| Code | Item | Site / Access | Status | Notes |
| --- | --- | --- | --- | --- |
| `IC32` | Descent kit | `C4` · `M24` | **`NOT CREATED`** | 25 cm slate canvas bag, 3 orange rope turns, silver oval clip & web belt |
| `IC36` | Brace | `D3` · local search | **`NOT CREATED`** | Adapt `DoorBrace`: yellow scuffed bar with rubber feet extending to frame |
| `IC31` | Survey lens | `E2` · `M17` | **`NOT CREATED`** | Adapt `SurveyLens`: brass rim, crosshair & separate focus collar |
| `IC51` | Climber gloves | `E2` · local search | **`NOT CREATED`** | World/3P pair matching `P2 V3` reinforced palm |
| `IC53` | Chalk pouch | `E5` · local search | **`NOT CREATED`** | Standalone chalk-dust pouch GLB |

### 8.5 New VFX & Engine Runtime Items Specific to Districts C, D & E

- **Independent C3 pool drain plane & B05 state machine** (separate `pool_level_m` vs `152 m` Lake Vela datum, 1.5 s whistle telegraph, 3 × 75 dmg anchor floats, lane divider drop)
- **M24 spill warning flood-line swap** covering low east-west promenade while keeping high walks dry
- **M36 three-groups-of-eight escort staging** (24 people moved over dry hotel walkways / kitchen bypass, bed-sheet visual guides, interrupt & recount recovery)
- **M37 C4 ballast-only test car physics** (water drums / S22 weighted cases / rollers, slipping car catch, manual fallback descent, passengers prohibited on test cable)
- **B08 Choir state machine & M38/M39/M40B reversibility** (moving grid gates with 2.0 s warning, live horn vibrating cone, closing shutters, loose tape, S24 blank-air override, D1-K2 unskipped convoy)
- **B09 White Dog & E4 animated sump water-band drain** (0.9 s pounce windup, 2 × 80 dmg clasps, 3 sequential water pulses exposing yellow footholds, S15 suppression of E3 M18B)
- **District C/D/E environmental VFX:** shoreline ripples & trout dart, dam spillway mist/spray lamps, red/amber Choir warning lamps, chalk dust clouds, wet-wall sump water bands

