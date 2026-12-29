# Second Bell · Missing & Incomplete Assets Audit — Master Map, District A–H

Verified directly against repository files, Git LFS pointers, Blender scripts, GLB manifests, and scorecards in `rg-engine` (branch `main`, audited through commit `9e0e170`, incorporating Phase 12 commit `f05f9f8`, extended for Districts F–H).

**Zero-placeholder policy:** Assets marked **`CATALOG FALLBACK`**, **`EXTERIOR ONLY`**, **`NOT CREATED`**, or **`LFS PTR (UNPULLED)`** are **not** replaced with fake box buildings or dummy props. Uncreated hero landmarks/outposts/homes appear only as non-renderable Empty locators until authored in Blender.

> [!NOTE]
> **Generated & Removed from This List (Districts A & B + Shared Valley):**
> All previously missing District A, District B, A/B Equipment, Shared Karst Valley, `P10` split props, and 4 VFX flipbook/mask assets (**52 GLBs + 4 VFX textures = 56 assets**, `848,500` tris, `396.32 MiB` GLB footprint) have been **generated** in [`blender/exports/phase12_ab_assets/`](../../../../../blender/exports/phase12_ab_assets/) and audited in [`PHASE12_AB_AUDIT_SCORECARD.md`](../../../../../blender/exports/phase12_ab_assets/PHASE12_AB_AUDIT_SCORECARD.md) / [`phase12_ab_assets_manifest.json`](../../../../../blender/manifests/phase12_ab_assets_manifest.json), and previously verified `REAL GLB` entries (`IC18`, `IC57`, `P8_Tree_ScotsPine_Hero`, `P8_Tree_Birch`, `P8_Karst_Rocks`, `ANIM_ValleyDeer_B04`, `ANIM_CarrionCrow`, A/B infected/boss/vehicles/cast) have been removed from the active missing lists below.
>
> **Quality caveat:** In Phase 12's strict 2-iteration visual audit (`PASS >= 8.2 / 10.0`, mean `4.41 → 6.09`), **3 / 56** passed (`IC43_Sling`, `P10_SPLIT_A2_BrassGrille_Present`, `VFX_SoundPulse_Square_vs_Round`). The remaining **53 / 56** exist as valid `glTF` v2 / PNG assets marked `FINAL` and are **not** missing, and the original scores predate the Crown Mine rebuild.
>
> The [Crown Mine rebuild](../../../../../blender/scripts/phase11_map/CROWN_MINE.md) grounds the stripped hatchbacks, restores the hind rig and repairs the mesh, and reduces embedded texture sizes across 38 GLBs. The estimated decoded footprint assumes RGBA8 and excludes mipmaps and sharing. The visual scores above have not been reassessed.
>
> **Generated in Phase 13 (Districts C, D & E + VFX/Shaders):**
> All **52** District C/D/E GLBs (`14` C + `16` D + `17` E + `5` Equipment `IC31`/`IC32`/`IC36`/`IC51`/`IC53`, `98,616` tris, `391.65 MB`), **5** `1024×1024` 4×4 VFX flipbooks, and **4** WGSL shaders (`grass_bend.wgsl`, `snowdrift.wgsl`, `vfx_particles.wgsl`, `water_cde.wgsl`) have been generated in [`blender/exports/phase13_cde_assets/`](../../../../../blender/exports/phase13_cde_assets/) and audited across **2 iterations** via `cde_asset_auditor` (**mean `6.75 → 7.97 / 10.0`**, **19/61 PASS** `>= 8.2`, WGSL **4/4**, VFX **4/5**) in [`PHASE13_CDE_AUDIT_SCORECARD.md`](../../../../../blender/exports/phase13_cde_assets/PHASE13_CDE_AUDIT_SCORECARD.md) / [`phase13_cde_assets_manifest.json`](../../../../../blender/manifests/phase13_cde_assets_manifest.json). All **30** Section 5 unpulled Git LFS GLBs were also fetched and verified. *(Districts F, G, and H were intentionally left untouched.)*

---

## Status Legend

| Status | Meaning |
| --- | --- |
| **`REAL GLB`** | Binary `.glb` (`glTF` header) verified and tracked on GitHub / Git LFS. |
| **`EXTERIOR ONLY`** | Dedicated sculpted mesh exists, but lacks walkable interior, doors/collision, or interactive props. |
| **`CATALOG FALLBACK`** | Only a generic randomized box-with-windows fallback exists in [`build_50plus_buildings_catalog.py`](../../../../../blender/scripts/phase07_buildings/build_50plus_buildings_catalog.py) (lines 524–571). Must be authored in Blender before production sign-off. |
| **`NOT CREATED`** | No dedicated `.blend`, `.glb`, or generator function exists anywhere in the repository. |
| **`LFS PTR (UNPULLED)`** | Exists in Git LFS on remote, currently a ~132-byte pointer in local checkouts until `git lfs pull -I ...` is run. |
| **`ENGINE MISSING`** | Requires runtime/engine code outside Blender (physics, shaders, AI, audio occlusion). |

---

## 1. District A · Crown Mine — Missing Assets

**None remaining.** All 11 previously listed items (`A1`–`A5`, `A01`–`A06` homes, `S17`, `S18`, `R06`, `B04` arena rig, and `A2`/`A3` stripped `ART10` hatchbacks) have been generated in [`blender/exports/phase12_ab_assets/`](../../../../../blender/exports/phase12_ab_assets/) (`district_a/`, `homes/`, `vehicles_wildlife/`) and removed from this list.

---

## 2. District B · Pine Line — Missing Assets

**None remaining.** All 15 previously listed items (`B1`–`B5`, `B01`–`B06` homes, `S19`, `S20`, `ForkedPine_B3`, `DeadSnag`/`R09`, chair-line pylons & chairs, `B2`/`B3` stripped `ART10` hatchbacks, `B4` fallen tower, `ANIM_ValleyDeer_B04_Hind`, and `PROP_AB_StoryProps_Kit`) have been generated in [`blender/exports/phase12_ab_assets/`](../../../../../blender/exports/phase12_ab_assets/) (`district_b/`, `homes/`, `vehicles_wildlife/`) and removed from this list.

---

## 3. Equipment & Weapon Assets (Districts A & B) — Missing Assets

**None remaining.** `IC18` and `IC57` already existed as `REAL GLB`s; `IC22`, `IC37`, `IC43` (`PASS`), `IC45`, `IC47`, and `IC64` have been generated in [`blender/exports/phase12_ab_assets/equipment/`](../../../../../blender/exports/phase12_ab_assets/equipment/) and removed from this list.

---

## 4. Shared Karst Valley Environment & Prop Kits — Missing Assets

**None remaining.** `P8_Tree_ScotsPine_Hero`, `P8_Tree_Birch`, `P8_Karst_Rocks`, `ANIM_ValleyDeer_B04`, and `ANIM_CarrionCrow` already existed as `REAL GLB`s; `P8_Vegetation_Cards`, `P8_RoadModules`, `P8_Wayfinding_Signs_Markers`, `P10_PA_Outdoor_Horn_Mast_Plinth`, and the 4 `P10_SPLIT_*` standalone props (`P10_SPLIT_A2_BrassGrille_Present` `PASS`) have been generated in [`blender/exports/phase12_ab_assets/`](../../../../../blender/exports/phase12_ab_assets/) (`shared_valley/`, `p10_split/`) and removed from this list.

---

## 5. Remaining Unpulled Git LFS Assets (`LFS PTR (UNPULLED)`)

*(Already-verified `REAL GLB` assets used in Districts A/B, C/D/E, and F/G/H were removed from this list. Newly pulled & verified binary `glTF` files for F/G/H: `p5_boss_b03_usher.glb`, `p5_boss_b06_apron.glb`, `p5_inf04_brute.glb`, `p5_inf09_bellcarrier.glb`, `p5_inf10_shadow.glb`, `p6_art20_utility_van.glb`, `art17_coil_carbine_rigged.glb`, `art17_service_rifle_rigged.glb`.)*

- **Remaining Infected:** `p5_inf03_breaker.glb`
- **Remaining Bosses:** `p5_boss_b01_conductor.glb`, `p5_boss_b02_netmother.glb`, `p5_boss_b07_coupled.glb`, `p5_boss_b10_waxkeeper.glb`
- **Remaining Vehicles/Transport:** `p6_art21_*` (rail coach, cart, signals, tug, pontoon, skiff)
- **Weapons/Hands/Library/VFX:** `art01_fps_arms_rigged.glb`, `art16_prybar.glb`, `art17_ammo_box.glb`, `art17_flare_pistol_rigged.glb`, `FPSArms_V1..V4.glb`, `P1_Materials_Library.glb`, `P9_Swimming_Rig.glb`, `P9_VFX_Flipbooks.glb`
- **Blender toolchain note:** District A/B, C/D/E, and F/G/H map scenes were built & rendered using **Blender 4.0.2** (Ubuntu 24.04 apt package), whereas `ASSET_AUDIT_LEDGER.md` standardizes on **Blender 5.2.6 LTS** for layered-Action animated masters.

---

## 6. Audio, VFX & Engine Systems Not Yet Complete

### Audio (Verified in `games/zombie-survival/story-mode/assets/audio/second-bell/`)
- **Still pending production:** **All `1,454 / 1,454` rows in `manifest.tsv` carry `approval: pending`** (including ambience beds, boss/encounter SFX, and Piper TTS voice takes), plus runtime 3D spatialization & double-glass acoustic occlusion filter at `B3`.

### VFX & Shaders (**`NOT CREATED`** / **`ENGINE MISSING`**)
*(Generated flipbook/mask textures `VFX_Limestone_Dust_Grit_4x4`, `VFX_Frost_Breath_Mist_4x4`, `VFX_Magnetic_Shard_Dust_4x4`, and `VFX_SoundPulse_Square_vs_Round` [`PASS`] in [`blender/exports/phase12_ab_assets/vfx_textures/`](../../../../../blender/exports/phase12_ab_assets/vfx_textures/) have been removed as missing texture assets; runtime integration remains below.)*
- Interactive bending grass shader (`Interactive_Grass_Field` / `WalkerFoot_Collider`)
- Snowdrift accumulation shader/system (`A3`/`A4`) and runtime particle emitters/shaders driving the Phase 12 flipbook & sound-pulse textures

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

*(All District A & B items from the original priority order are now generated.)*

1. **District C hero landmarks & pool rig:** `BLDG_C3_Drowned_hotel` interior/pool shell, `BLDG_C1_Resort_gate`, `BLDG_C2_Lake_infirmary`, `BLDG_C4_Cable_landing`, `B05` pool arena rig
2. **District D hero landmarks & gantry rig:** `BLDG_D4_Master_relay` interior, `BLDG_D1_Crest_house`, `BLDG_D2_Counterweight_hall`, `BLDG_D3_Penstock_stairs`, separate 8-lamp Arrival Hut, `B08` choir gantry rig
3. **District E hero landmarks & structures:** `BLDG_E1_Spoil_camp`, `BLDG_E2_Survey_rim`, `BLDG_E3_White_pit`, `BLDG_E4_Sump_shaft`, `B09` pit rig & clasps, overhead rock cradle, rim bridge trestle
4. **C/D/E outposts (`C5`, `D5`, `E5`), 18 hero homes (`C01`–`C06`, `D01`–`D06`, `E01`–`E06`), side stories (`S15`, `S16`, `S21`–`S24`), and shard props (`R05`, `R07`)**
5. **C/D/E equipment GLBs (`IC32`, `IC36`, `IC31`, `IC51`, `IC53`)**
6. **Optional Phase 12 AAA polish pass** on `FINAL` (< 8.2/10) District A/B assets (especially `VEH_*` vertical bounds, `ANIM_ValleyDeer_B04_Hind` topology/UVs, and ORM texture packing)

---

## 8. Continuation — Districts C, D & E (NEW Missing Assets Only)

> **No-duplication rule:** Shared assets already tracked above in Sections 4–6 (such as `manifest.tsv` pending audio approval, grass-bend/snowdrift VFX, vehicle/swimming physics, streaming renderer, and acceptance walk) are **not repeated** here. Only assets newly missing in Districts C, D, and E are listed below.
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

---

## 9. Continuation — Districts F, G & H (NEW Missing Assets Only)

> **No-duplication rule:** Nothing already tracked in Sections 1–8 (Phase 12 A/B generated assets, `P10_SPLIT_H2_PrintBlock.glb`, `P10_PA_Outdoor_Horn_Mast_Plinth.glb`, `P8_RoadModules.glb`, `P8_Vegetation_Cards.glb`, `P8_Wayfinding_Signs_Markers.glb`, pending `manifest.tsv` audio review, grass-bend/snowdrift VFX, wheeled driving physics, native streaming renderer, or acceptance walk) is repeated below. **Only assets newly missing in Districts F, G, and H are listed.**
>
> **Real GLBs verified & pulled on disk for F/G/H:** `p5_boss_b03_usher.glb` (21.86 MB), `p5_boss_b06_apron.glb` (21.96 MB), `p5_inf01_walker.glb`, `p5_inf02_runner.glb`, `p5_inf04_brute.glb` (33.93 MB), `p5_inf06_listener.glb`, `p5_inf09_bellcarrier.glb` (19.50 MB), `p5_inf10_shadow.glb` (14.17 MB), `p6_art20_utility_van.glb` (21.86 MB), `p6_art20_{ambulance,delivery_van,flatbed_truck,maintenance_jeep,salvage_truck,taxi}.glb`, `p6_art10_west_road_hatchback.glb` (stand-in pending stripped hatchback skins), `art17_service_rifle_rigged.glb` (78.41 MB), `art17_coil_carbine_rigged.glb` (7.96 MB), `P3_ArmorPlate.glb`, `P3_FuelCan.glb`, `R00_Shard_Master.glb`, `P10_PA_System.glb`, `P10_SPLIT_H2_PrintBlock.glb` (Phase 12), `ANIM_CarrionCrow.glb`, `P8_Tree_ScotsPine_Hero.glb`, `P8_Tree_Birch.glb`, `P8_Karst_Rocks.glb`, and all 7 cast NPCs (`P4_Sal_Mendel`, `P4_Pavel_Din`, `P4_Ana_Orra`, `P4_Min_Roe`, `P4_Eda_Noll`, `P4_Vik_Leto`, `P4_Bela_Ilyan`).
>
> **Stripped hatchback note:** Phase 12 generated `VEH_A2/A3/B2/B3_Stripped_Hatchback_*.glb` (unpulled LFS pointers in this checkout). Decide whether to reuse/re-skin those for `F2`/`F3`/`G2`/`G3`/`H2`/`H3` `CarA`/`CarB` (`GenericStandIn` in `districts_fgh.rs`) rather than creating 6 duplicate car meshes.
>
> **Audio verified on disk (still pending review in `manifest.tsv` — Section 6):** `amb_civic_steps.wav`, `amb_east_works_crosswire.wav`, `b03_1..3.wav`, `b06_1..3.wav`, `s11_cup_1..6.wav`, all encounter cues (`key`, `book`, `steam`, `feedback`, `lift_cage`, `phone_one`, `kettle`, `patch`, `crow`, `printer`, `lights`), and `vo_s09..vo_s14_*` takes.

### 9.1 District F · Civic Steps — New Missing Landmarks, Outpost, Homes & Props

| Asset / Feature | ID / Location | Status | What Exists | What Must Still Be Created |
| --- | --- | --- | --- | --- |
| Shelter hotel | `F1` · `(3540, 2680)` · `X14Y10` | **`CATALOG FALLBACK`** | Empty locator only; real `P4_Sal_Mendel.glb`, `P10_PA_System.glb`, `p6_art20_taxi.glb` placed | Faded plum plaster & cream canvas colonnade court, **48 numbered hooks in 6 groups**, laundry hatch trolley passage, fresh unpainted wall strip, dry cot behind threshold |
| Registry | `F2` · `(2910, 3410)` · `X11Y13` | **`CATALOG FALLBACK`** | Empty locator only; real `P4_Pavel_Din.glb`, `P10_PA_Outdoor_Horn_Mast_Plinth.glb` placed | Lobby/dumbwaiter, reversed queue rails into sorting desk, twin tag trays, chained seal under green lamp, **49th disputed tag** prop, rear service hatch |
| Public baths | `F3` · `(3680, 3670)` · `X14Y14` | **`CATALOG FALLBACK`** | Empty locator only; outdoor green bath-tile divider stubs placed | Skylight/deliveries, steam curtains between waist-high green tile dividers, brass vent rods, folding walls, dry chair + **towel-boat joke prop**, ceiling exit light |
| Hearing hall | `F4` · `(2310, 2940)` · `X09Y11` | **`CATALOG FALLBACK`** | Empty locator only; curved brass/timber perimeter rail, stage deck, timber lectern, real `p5_boss_b03_usher.glb`, `P4_Ana_Orra.glb`, `art17_service_rifle_rigged.glb`, `ANIM_CarrionCrow.glb` placed | Horseshoe stalls, removable lectern, induction loop + movable live mic stations, velvet acoustic curtains clear of two aisles, **hinged seat `B12`** + ticket secret + projection booth, memorial/sealed wall state swap, `M16D` dented tray |
| Copy booth (outpost) | `F5` · `(2910, 3240)` · `X11Y12` | **`NOT CREATED`** | Empty locator only | 2-bay outpost: violet stamp flag, blank tags, laundry court, rear gap, salvage cabinet |
| `F01`–`F06` Homes | `Walk-up` (`F01`–`F06`) | **`CATALOG FALLBACK`** | Empty locators only (3 `Home-check.csv` mismatches reconciled: `F02`, `F03`, `F04`) | Dedicated interiors & clue props: `F01` bag-drawing roster & umbrella desk, `F02` dining-table miniature theatre with working curtain, `F03` date stamp in flattened loaf & evac slip, `F04` folded uniform over vent wheel, `F05` rolling dress form blocking exit, `F06` fallen ceiling pigeonholes & 3 cards |
| `S13` All rise | `F1`–`F4` | **`NOT CREATED`** | Audio takes (`vo_s13_*`) exist | Charcoal profile cloakroom ticket, hearing aid nested in collar fold |
| `S14` Stamp duty | `F2`–`F3` | **`NOT CREATED`** | Audio takes (`vo_s14_*`) exist | Forged seal dissolving dish, chipped tile stone impression beneath baths |
| `B03` Hearing hall arena rig | `F4` stalls | **`NOT CREATED`** | `p5_boss_b03_usher.glb` (21.86 MB **`REAL GLB`**) | Breakaway aisle rails, twin stage-drop catches, **2 × 100 dmg breakable rope buckles**, memorial chair for cane |
| Civic steps & laundry lift kit | `F` square / `F1 ↔ F3` | **`NOT CREATED`** | Terraced heightfield & stone step risers | Sculpted plum colonnade arches, hotel-to-baths interior laundry lift |

### 9.2 District G · Crosswire — New Missing Landmarks, Outpost, Homes & Props

| Asset / Feature | ID / Location | Status | What Exists | What Must Still Be Created |
| --- | --- | --- | --- | --- |
| Exchange lift | `G1` · `(5680, 3050)` · `X22Y12` | **`CATALOG FALLBACK`** | Empty locator only; real `P4_Min_Roe.glb` placed | Perforated-floor lift cage, mechanical floor drum, counterlamp, sill-aligned gates, accessible stair landing |
| Phone bank | `G2` · `(4640, 2470)` · `X18Y09` | **`CATALOG FALLBACK`** | Empty locator only; real `P10_PA_System.glb` placed | 3 numbered cords on operator shelf, privacy screen, distinct plug profiles, dead bell & 2 keyed plugs, ringing kiosks, double-listed switch tag & clicking cupboard route map (secret), dry cot |
| Balcony flats | `G3` · `(4350, 3660)` · `X17Y14` | **`CATALOG FALLBACK`** | Empty locator only; real `P4_Eda_Noll.glb`, `P10_PA_Outdoor_Horn_Mast_Plinth.glb` placed | Peach apartment interiors, open kitchen hatch to fire stair, sagging washing line, painted escape arrows, *"intermittent"* doorbell card (joke) |
| Relay tenement | `G4` · `(5240, 3590)` · `X20Y14` | **`CATALOG FALLBACK`** | Empty locator only; real `R00_Shard_Master.glb` (`R08`) + `p5_inf10_shadow.glb` placed | Chipped blue ceramic insulator, loose receiver on dented cradle, balcony door scrape trace, rear fire stair |
| Splice kiosk (outpost) | `G5` · `(5540, 3050)` · `X22Y12` | **`NOT CREATED`** | Empty locator only | 2-bay outpost: hanging blue loop, wire, cage stairs, rear gap, salvage cabinet |
| `G01`–`G06` Homes | `Walk-up` (`G01`–`G06`) | **`CATALOG FALLBACK`** | Empty locators only (3 `Home-check.csv` mismatches reconciled: `G01`, `G03`, `G06`) | Dedicated interiors & clue props: `G01` twin chairs at opposite sides of plugged vent, `G02` knotted cable-offcut coasters, `G03` slippers & call-button wedge, `G04` cup-on-string kitchen phone, `G05` broken roof glazing tomatoes & rolling tank, `G06` scorched press card |
| `S11` The wrong number | `G1`–`G4` | **`NOT CREATED`** | Audio takes (`vo_s11_*`, `s11_cup_1..6.wav`) exist | Staggered strip of **6 bell cups** (dead cup #5 rocking half-stroke), green landing shade & cracked latch |
| `S12` A wall between us | `G3`–`G2` | **`NOT CREATED`** | Audio takes (`vo_s12_*`) exist | Opposite vent leaves with paired envelopes, 3-hook overhead curtain & twin chairs |
| `R08` Insulator housing | `G4` · `R08` | **`NOT CREATED`** | `R00_Shard_Master.glb` LOD0 placed | Chipped blue ceramic insulator mount & scuffed cradle wall plate |
| Hero figure-eight balcony truss | `G1 ↔ G3` over `G2 ↔ G4` | **`EXTERIOR ONLY`** | Solid-soffit steel box-truss skywalk, 4-leg lattice pylons & ribbed blue ceramic insulators in `.blend` (`+9.97 m` clearance) | Full architectural **two-lobe figure-eight** balcony tie-ins, sagging catenary wire conduits, stairwell landings, and empty floor-free cable conduits |

### 9.3 District H · East Works — New Missing Landmarks, Outpost, Homes & Props

| Asset / Feature | ID / Location | Status | What Exists | What Must Still Be Created |
| --- | --- | --- | --- | --- |
| Convoy gate | `H1` · `(6580, 2460)` · `X26Y09` | **`CATALOG FALLBACK`** | Empty locator only; real `P4_Vik_Leto.glb`, `P10_PA_System.glb`, `art17_coil_carbine_rigged.glb`, `ANIM_CarrionCrow.glb`, utility van + salvage truck placed | Offset gate trucks, inspection booth & pedestrian bypass, lamp-number puddle reflection decal, security mirror waving driver (joke), freight lift, dry cot |
| Paper press | `H2` · `(6430, 3290)` · `X25Y13` | **`CATALOG FALLBACK`** | Empty locator only; real **`P10_SPLIT_H2_PrintBlock.glb`** (Phase 12!), `R00_Shard_Master.glb` (`R04`), `P10_PA_Outdoor_Horn_Mast_Plinth.glb` placed | Raised roller bed, side wheel, paper catch tray, mirrored stamp, falling red pennant, exterior service wheel, spoiled passenger form rolls, pulp bin |
| Casting floor | `H3` · `(7390, 2740)` · `X29Y10` | **`CATALOG FALLBACK`** | Empty locator only; lattice oxide-red gantry crane, twin concrete casting channels w/ glowing slag strips, real `p5_boss_b06_apron.glb`, flatbed truck placed | Full interior foundry roof/bays, furnace shields, cold conveyor & cooling islands, high cable-walk access stair |
| Coil store | `H4` · `(7660, 3740)` · `X30Y14` | **`CATALOG FALLBACK`** | Empty locator only; real `P4_Bela_Ilyan.glb`, `p5_inf09_bellcarrier.glb` placed | Raised battery cradles with painted empty silhouettes, cable tray drop to penstock, isolated exchange lever, tagged copper windings |
| Tire bay (outpost) | `H5` · `(6580, 2580)` · `X26Y10` | **`NOT CREATED`** | Empty locator only; real `P3_ArmorPlate.glb` (`IC03`) & `P3_FuelCan.glb` (`IC60`) placed | 2-bay outpost: red jack, truck gap, rear gap, salvage cabinet |
| `H01`–`H06` Homes | `Rail lodging` (`H01`–`H06`) | **`CATALOG FALLBACK`** | Empty locators only (5 `Home-check.csv` mismatches reconciled: `H01`, `H02`, `H03`, `H05`, `H06`) | Dedicated interiors & clue props: `H01` signed wages over cold iron, `H02` paper cranes trail to viewing hatch, `H03` postcard map wall & dashboard chit pin, `H04` spare-battery dinner lamp, `H05` fallen press roller blocking mattress, `H06` ash floor dual boot-print trails |
| `S09` Copper saints | `H2`–`H4` | **`NOT CREATED`** | Audio takes (`vo_s09_*`) exist | 3 cutout-varied winding tags, **8 cm carved limewood saint figure**, return spool / crane console mount |
| `S10` Night wages | `H1`–`H3` | **`NOT CREATED`** | Audio takes (`vo_s10_*`) exist | Shallow tin with **12 folded pay packets** & movable lid, unfoldable thermal coats |
| `R04` Inspection drum | `H2` · `R04` | **`NOT CREATED`** | `R00_Shard_Master.glb` LOD0 placed | Crescent-dented blank sheet & hand-cranked inspection drum housing |
| `B06` Casting floor arena rig | `H3` bays | **`NOT CREATED`** | `p5_boss_b06_apron.glb` (21.96 MB **`REAL GLB`**) | Twin quench bays with outer/inner reopen gates, overhead coolant curtains, **260 dmg rivet clusters**, moving crane high cover, replacement rail coupling |
| Industrial lane & underpass kit | `H1–H2` / `H1–H3` / `H3–G1` | **`EXTERIOR ONLY`** | Aligned concrete box-girder bridge over `6.50 m` sunken underpass & `H3_G1` copper truss skywalk in `.blend` | Pressed-paper stack lane dividers, concrete portal walls & sodium lamps, industrial pipe racks, wet puddle decal shader |

### 9.4 New Equipment 3D World GLBs Missing in Districts F, G & H (9 of 13)

*(`IC03` plate, `IC13` service rifle, `IC14` coil carbine, and `IC60` fuel can already exist as `REAL GLB`s. Note `IC40/41/42/48/50/55/58` have 2D icons only; `IC62` & `IC63` lack both 3D GLBs and `build_60_icons.py` entries — `IC63` also needs `icon_512_matte.png` per `Missing-Assets-and-Audio.md`.)*

| Code | Item | Site / Access | Status | Notes |
| --- | --- | --- | --- | --- |
| `IC40` | Low optic | `F2` · local search | **`NOT CREATED`** | Adapt `ART16 LowOptic`: black tube, flip cover, separate lens |
| `IC48` | Quiet soles | `F1` · local search | **`NOT CREATED`** | Ankle canvas shoes, pale felt tread, frayed heel tabs |
| `IC58` | Coffee | `F3` · local search | **`NOT CREATED`** | Standalone ration/coffee container GLB |
| `IC41` | Reflector | `G2` · local search | **`NOT CREATED`** | Adapt `Reflector`: sloped glass, enamel dot, dark frame |
| `IC55` | Paint pot | `G3` · local search | **`NOT CREATED`** | Standalone paint pot prop GLB |
| `IC62` | Rainline R18 | `G1` · after M14 lift cage | **`NOT CREATED`** | Signature weapon GLB (icon + matte exist; 3D mesh missing) |
| `IC42` | Muzzle brake | `H3` · local search | **`NOT CREATED`** | Adapt `Muzzle Brake`: three dark lateral cuts, nose mount |
| `IC50` | Mechanic gloves | `H4` · local search | **`NOT CREATED`** | World/3P pair matching `P2 V2` reinforced knuckle seams |
| `IC63` | Kiln Bell K4 | `H3` · after M28 cooled bay | **`NOT CREATED`** | Signature weapon GLB + missing `icon_512_matte.png` |

### 9.5 New VFX & Engine Runtime Items Specific to Districts F, G & H

- **`B03` The Usher state machine & `M16` `NAMES` choice** (1.0 s cane-dash telegraph, live mic relocation pulling 2 × 3 walkers, curtain drop safety lock while `seat_occupied == true`, 2 × 100 dmg rope buckles, memorial vs sealed wall swap)
- **`F3` dynamic steam curtain venting & folding walls (`M30`)** + `CHAIR` (`KeepSaye` / `Council`) departure-card state
- **`G1` sill-aligned exchange lift cage & `G2` 3-line patch board** (stair fallback when cage elsewhere, `S11` 6-bell isolation, `Nobody home` duplicate-extension cupboard unlock, `M29` party-line receiver interception & `TAG` evidence handoff)
- **`B06` The Apron state machine & `M27` `CREW` brake logic** (1.7 s orange sweep floor reflection, coolant curtain steam hiding body + scraping-boot vibration audio, twin bay closure + inner reopen lever, 260 dmg rivet clusters, moving crane post-`M28`, hand-brake vs powered switch lock noise flowing into `B07`)
- **`H2` reversible press roller / inspection drum (`M13` / `R04`)** & **`H4` alternating warehouse row lighting voltage drop (`M26`)** driving `INF10` Shadow movement
- **District F/G/H environmental VFX:** bath/coolant steam curtains, puddle lamp/truck reflections & furnace slag glow, overhead cable-walk silhouette lighting, phone-bank ringing lamp sequences
