# DEADZONE / Second Bell — Forensic Blender Audit & Complete Item Checklist

> **Audit stance:** All prior work and earlier claims in [`DELIVERY_REPORT.md`](file:///home/antigravity/rahulxcodex/rg-engine/blender/docs/DELIVERY_REPORT.md) were treated as **unverified** and audited directly against the actual `.blend` files, `.glb` exports, raw glTF JSON headers, `/tmp` fluid cache, git repository state, and `docs/second-bell/` source files using [`forensic_audit.py`](file:///home/antigravity/rahulxcodex/rg-engine/blender/pipeline/forensic_audit.py) → [`forensic_audit.json`](file:///home/antigravity/rahulxcodex/rg-engine/blender/manifests/forensic_audit.json).
>
> **Scope compliance:** Strictly **Blender-only** (`blender/`). Zero edits to `crates/`, `web/`, or `docs/second-bell/`.
>
> **Hard stop gate:** **Do not start modeling or fixing any asset** until the user approves the **`AR-30` rifle pre-modeling specification** (and provides/confirms reference images). Category fix order after approval: **guns & arms → characters & zombies → car → buildings → nature → fluids → props & icons**.

---

## 1. Forensic Summary — Checking Every Claim in `DELIVERY_REPORT.md`

| # | Audit Item | Verified Fact from Files & Scripts | Status |
|---|---|---|---|
| 1 | **Git branch, commit, push & fresh clone** | Branch: `main`, HEAD commit (prior push): `c9b1ef3d93a391064f63bb6137d4c94ca315048e`. Fresh shallow clone at `/home/antigravity/blender-studio/fresh-clone-test` matches HEAD and contains all 9 `.blend` files; all 9 opened cleanly (`missing_imgs=[]`, `libs=[]`) **only because zero image textures exist**. New audit files (`forensic_audit.py`, `forensic_audit.json`, `AUDIT_CHECKLIST.md`) are committed/listed in this audit turn. **`git-lfs` is NOT installed** (`git: 'lfs' is not a git command`); `.gitattributes` only has `*.ppm binary`. `ffmpeg` is also **NOT installed** (required later for animation preview videos). | **PARTIAL / LFS MISSING** |
| 2 | **Counts: `305` vs `307` & gun actions** | Actual mesh object count across all 9 `.blend` files is **`305`** (`sum_scene_meshes = 305`, `sum_bpy_data_mesh_objs = 305`: `13+47+49+31+76+41+15+14+19 = 305`). `307` was an unverified draft typo in an earlier edit of `DELIVERY_REPORT.md`. Totals: `680,116` base tris / `681,164` eval tris / `350,717` verts / `43` armatures / `513` bones / `118` Slotted Actions. **Gun action claim is FALSE for 2 of 7 guns:** only 5 firearms (`AR-30`, `S8`, `P15`, `Service Rifle`, `Coil Carbine`) have 9 actions each; **`Rescue Bow` has 2**, **`Flare Pistol` has 2**. Furthermore, `Idle`, `ADS_In`, `Draw`, `LowReady`, and `Inspect` only keyframe `Root` (6 fcurves — no hand/bolt/mag/selector motion). | **FAILED / INCOMPLETE** |
| 3 | **Triangle detail & LODs** | **Zero assets meet the user's AAA LOD0 targets** and **0 LOD1/LOD2/LOD3 meshes exist anywhere**. `AR-30`: `15,064` (vs `60k`), `S8`: `7,636`, `P15`: `3,980`, `Service Rifle`: `3,524`, `Coil Carbine`: `8,212`, `Bow`: `1,660`, `Flare`: `1,220`, `ART01` single sleeve/glove pair: `6,720` (vs `30k–50k`), Hero Hatchback: `46,982` (vs `150k–300k`), `I1` Clinic: `4,336` / `I4` Cottage: `4,588` (vs `100k+`), Characters/Infected: `5,512–6,448` (vs `30k–60k` / `60k–100k`), Bosses: `5,820–7,164` (vs `80k–150k`). | **FAILED** |
| 4 | **UVs, PBR maps & GLB export** | **`sum_mats_with_img_tex = 0`**, **`sum_mats_procedural_only = 197`**, **`glbs_with_embedded_images = 0`**. No procedural materials were baked into PBR texture maps, so exported `.glb` files lose all procedural surface detail. Five `phase07` meshes lack UVs (`ANIM_Crow_Body`, `Wing_L`, `Wing_R`, `ART31_GrassBlade_Proto`, `Grass_WalkerFoot_Collider`). **GLB action leak bug:** `art02_ar30_rigged.glb`, `art03_s8_breacher_rigged.glb`, and `art04_p15_sidearm_rigged.glb` each export **all 51 Phase 2 actions**; `art08_walker_rigged.glb` exports **all 41 Phase 6 actions**. *(Note: `Icosphere` 80 tris seen when re-importing into Blender is NOT inside the `.glb` JSON — raw JSON confirms 5 meshes in `art02_ar30_rigged.glb`; Blender's glTF importer auto-generates `Icosphere` as a bone display shape.)* | **FAILED** |
| 5 | **Characters, NPCs, zombies & bosses** | Only **3 of 9** speaking cast are rigged (`Lev`, `Ana`, `Inez` — `Walk_Gait` only). **6 speaking cast + all 11 witnesses = 17 NPCs unrigged / 0 actions**. All 11 witnesses are identical `5,512`-tri copies. All 10 infected + 9/10 bosses (`B08` gantry is static/unrigged) have **only `Walk_Gait` + `Attack_Lunge`** — missing `Idle`, `Hit`, `Death`, and boss-specific phase/telegraph clips. `INF01/02/05/06/07` share identical `5,820` tris. **Zero boss arena prop kits exist.** | **FAILED** |
| 6 | **Buildings & interiors** | Only **2 of 68** buildings (`I1` Clinic `4,336` tris, `I4` Cottage `4,588` tris) have interior rooms — far below `100k+`. All 46 other `BLDG_*` and 18 `HOME_*` are exterior box shells with **exact repeated triangle counts** (`1,628` for all 6 Authored & 6 Adapted homes, `1,716` for all 6 Damaged; `1,420/1,512/1,672/1,780/2,396/2,488/2,648/2,756/3,372/3,464/3,624/3,732` across `BLDG_*`). **50 building meshes** (`31` pitched `BLDG_*` + `ART11_Cottage_I4_Full` + `18` `HOME_*`) have **12 non-manifold edges each** (plus `LD_Floor` = 51 total in `phase05`). `ART09_Clinic_Shell_Interior` has `56` exact duplicate verts; `ART11_Cottage_I4_Full` has `8`. | **FAILED** |
| 7 | **Vehicles & interiors** | Hero Hatchback (`ART10`) has a basic interior shell (`19,594` tris chassis/interior, `46,982` total) and **12 non-manifold edges** on `ART10_Body_Interior_Chassis`, far below `150k–300k`. All **9 fleet vehicles** (`ART20_*`: `1,028–2,808` tris) and **rail/maritime** (`ART21_*`: `160–2,996` tris) lack modeled interiors; `ART21_Skiff_Hull` has **12 non-manifold edges**. | **FAILED** |
| 8 | **Placeholders, fluids, nature, secrets & icons** | **Icons (`IC01–IC60`):** rendered from fast category proxy meshes, not real hero assets. **Mantaflow fluid cache (`phase08`):** `MANTAFLOW_Liquid_Domain` points to ephemeral `//../../../../../../tmp/blender_5XS6iB/cache_fluid_4b85f272` (**only frame 1** baked: `116 KB` total, frames 2–90 missing, broken on any fresh clone!) and has **unapplied scale `[4.0, 3.8, 3.2]`**. **Nature (`phase07`):** `ART31_Interactive_Grass_Field` evaluates to `0` mesh tris (`112` boundary/non-manifold edges); `Tree_ScotsPine_Hero` (`20` dup verts) & `Tree_ForkedPine_B3` (`2` dup verts); animals are `136–1,108` tris (`Deer` and `Eel` unrigged, `Dog` has only 1 `Root` bone). **Discoveries (`phase09`):** only **5/12 secrets** and **8/12 jokes** exist (**7 secrets + 4 jokes MISSING**). | **FAILED** |
| 9 | **AR-30 reference images** | **No reference images were attached** (`/home/antigravity/upload/` does not exist on the VM). Pre-modeling spec cites real-world M4A1/HK416A5 14.5" + MIL-STD-1913 references and existing `web/outbreak/assets/ar30-v1.glb` (`12,160` tris, 12-bone skin, 0 anims, 0 images). | **BLOCKED ON USER INPUT** |

### Per-`.blend` Verified Inventory (`forensic_audit.json`)

| Master `.blend` | Size | Meshes | Base Tris | Eval Tris | Rigs / Bones | Actions | Img / Proc Mats | Key Geometry / Export Issues |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| `phase01_materials_studio.blend` | 593.3 KB | 13 | 50,424 | 50,424 | 0 / 0 | 0 | 0 / 16 | Procedural-only mats; no HDRIs; rectangular light-card reflections |
| `phase02_weapons_and_rigs.blend` | 1,061.0 KB | 47 | 78,404 | 78,404 | 9 / 64 | 51 | 0 / 16 | Procedural-only; low tris; `Bow`/`Flare` missing 7/9 actions; `Root`-only pose clips; GLB exports leak all 51 actions; `Service Rifle` band protrudes |
| `phase03_consumables_throwables.blend` | 447.1 KB | 49 | 22,972 | 22,972 | 5 / 13 | 13 | 0 / 26 | Procedural-only; low tris; generic repeated cylinders (`188`/`408` tris) for many `ART18` props |
| `phase04_vehicles_driving.blend` | 1,055.2 KB | 31 | 73,894 | 73,894 | 2 / 20 | 5 | 0 / 27 | `ART10_Body_Interior_Chassis` (12 nm), `ART21_Skiff_Hull` (12 nm), `LD_Floor` (4 nm, no UV); `ART20`/`21` no interiors |
| `phase05_buildings_interactive.blend` | 1,202.2 KB | 76 | 164,134 | 164,134 | 2 / 9 | 2 | 0 / 27 | **51 non-manifold meshes** (50 buildings × 12 nm + `LD_Floor` × 4 nm); `ART09` 56 dup verts, `ART11` 8 dup verts; cloned shell tris; no interiors on 66/68 |
| `phase06_characters_zombies_bosses.blend` | 2,599.2 KB | 41 | 227,386 | 227,386 | 22 / 396 | 41 | 0 / 30 | 17 NPCs unrigged; `B08` unrigged; missing `Idle`/`Hit`/`Death` clips; `LD_Floor` (4 nm, no UV); `art08` GLB leaks all 41 actions |
| `phase07_terrain_trees_grass_animals.blend` | 916.8 KB | 15 | 41,764 | 40,196 | 2 / 4 | 3 | 0 / 22 | `ART31_Interactive_Grass_Field` (`0` eval tris, 112 nm); 5 no-UV meshes; `ScotsPine` 20 dup / `ForkedPine` 2 dup; `Deer`/`Eel` unrigged |
| `phase08_fluids_swimming.blend` | 296.0 KB | 14 | 10,902 | 13,518 | 1 / 7 | 3 | 0 / 11 | Mantaflow cache in `/tmp/blender_5XS6iB/` (frame 1 only, 116 KB); unapplied scale `[4.0,3.8,3.2]`; `LD_Floor` (4 nm, no UV) |
| `phase09_pa_secrets_easter_eggs.blend` | 296.5 KB | 19 | 10,236 | 10,236 | 0 / 0 | 0 | 0 / 22 | Only 5/12 secrets & 8/12 jokes; 0 rigs/animations for levers/wheels/hinges |
| **Total (9 masters)** | **~8.5 MB** | **305** | **680,116** | **681,164** | **43 / 513** | **118** | **0 / 197** | **0 baked PBR maps, 0 LOD1–3 meshes** |

### GLB Re-Import Audit (all 10 exports in `blender/exports/`)

| GLB | Size | Meshes | Tris | Rigs / Bones | Mats | Embedded Images | Imported Actions | Defect |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| `art02_ar30_rigged.glb` | 677.1 KB | 5* | 15,064* | 1 / 4 | 13 | **0** | **51** | No baked textures; leaks all Phase 2 actions; no LODs |
| `art03_s8_breacher_rigged.glb` | 435.0 KB | 5* | 7,636* | 1 / 5 | 9 | **0** | **51** | No baked textures; leaks all Phase 2 actions; no LODs |
| `art04_p15_sidearm_rigged.glb` | 280.7 KB | 4* | 3,980* | 1 / 4 | 10 | **0** | **51** | No baked textures; leaks all Phase 2 actions; no LODs |
| `art08_walker_rigged.glb` | 530.0 KB | 1* | 5,820* | 1 / 18 | 11 | **0** | **41** | No baked textures; leaks all Phase 6 actions; no LODs |
| `art09_west_road_clinic.glb` | 178.0 KB | 3 | 4,676 | 1 / 2 | 10 | **0** | 2 | No baked textures; includes demo rig action; low detail |
| `art10_west_road_hatchback.glb` | 1,719.0 KB | 14* | 46,982* | 1 / 17 | 21 | **0** | 5 | No baked textures; leaks `ART21_Skiff_Row`; low detail vs 150–300k |
| `art11_deni_cottage_i4.glb` | 173.5 KB | 1 | 4,588 | 0 / 0 | 11 | **0** | 0 | No baked textures; 12 nm edges; no rigs/anims |
| `art12_materials_pairs.glb` | 1,411.6 KB | 13 | 50,424 | 0 / 0 | 16 | **0** | 0 | Procedural mats lost on export |
| `art14_pa_system.glb` | 68.2 KB | 1 | 1,488 | 0 / 0 | 10 | **0** | 0 | No baked textures; static (no crank/door/needle rig) |
| `phase03_core_pickups.glb` | 518.0 KB | 23 | 14,620 | 5 / 13 | 15 | **0** | 5 | No baked textures; low detail |

*\*Raw glTF JSON verified: Blender's glTF importer spawns an extra 80-tri `Icosphere` bone display-shape mesh on rigged imports; the `.glb` files themselves do not store `Icosphere`.*

---

## 2. AAA Triangle Budgets & LOD Plan (Sourced)

> Note on **dual tiers**: `docs/second-bell/09-Art-and-production.md` targets WebGL 2 / Pixel 7 budgets (e.g. `65k` combined FPS arms+gun LOD0, `75k` vehicle LOD0), while the user's audit directive sets **desktop AAA LOD0 hero targets** (with `LOD1–LOD3` scaling down for runtime). Below, **LOD0** meets the user's hero desktop bar and **LOD1–LOD3** step down cleanly to cover engine/WebGL/mobile tiers.

| Asset Category | User AAA LOD0 Target | LOD1 (~45–50%) | LOD2 (~20%) | LOD3 / World Proxy (~5–10%) | Sourced Industry & Repo References |
|---|---:|---:|---:|---:|---|
| Hero Rifle (`AR-30`) | **~60,000** (range 40k–80k) | ~28,000 | ~12,000 | ~4,500 | User target; `09-Art-and-production.md` (65k combined w/ arms -> 32k -> 6k proxy); [Tripo PC/Console guide](https://www.tripo3d.ai/blog/poly-count-for-game-assets-how-to-prepare-ai-3d-models) |
| Other Firearms (`S8`, `P15`, `Service`, `Coil`, `Bow`, `Flare`) | **40,000–80,000** | 18k–36k | 8k–16k | 2.5k–6k | User target; scoped to weapon complexity (pistol/flare ~40k–45k, rifle/shotgun ~55k–65k) |
| FPS Arms + Sleeve/Gloves (`ART01`) | **30,000–50,000** | 14k–24k | 6k–10k | — (1P only) | User target (per equipped sleeve/glove pair, articulated digits & skin creases) |
| Drivable Vehicle w/ Interior (`ART10`, `ART20`) | **150,000–300,000** | 65k–130k | 25k–55k | 6k–15k | User target; [80.lv Modeling Vehicles for AAA Games](https://80.lv/articles/modeling-vehicles-for-aaa-games) (cut-edge reduction + smoothing groups); `09-Art-and-production.md` (75k/28k/6k for WebGL2 LOD1–3) |
| Main / Named Character (`Lev`, `Ana`, `Inez`, etc.) | **60,000–100,000** | 28k–45k | 12k–20k | 4k–6k | User target; `09-Art-and-production.md` (48k/20k/6k WebGL2) |
| NPC / Standard Infected | **30,000–60,000** | 14k–26k | 6k–12k | 2k–4k | User target; [Tripo PC/Console NPC 20K–50K](https://www.tripo3d.ai/blog/poly-count-for-game-assets-how-to-prepare-ai-3d-models); [3D-Ace polygon budgets](https://3d-ace.com/blog/polygon-count-in-3d-modeling-for-game-assets/) |
| Boss (`B01–B10`) | **80,000–150,000** | 38k–70k | 16k–30k | 6k–10k | User target (distinct sculpted silhouette, breakable armor/harness parts) |
| Story-Key Building w/ Interior | **100,000+** | 45k–75k | 18k–30k | 4k–8k | User target (furnished interior rooms, trim, working doors/sashes/props) |
| Reusable Prop / Pickup / Melee / Fitting | **2,000–12,000** | 1k–5k | 400–2k | 150–600 | [Tripo PC/Console small prop 2K–10K](https://www.tripo3d.ai/blog/poly-count-for-game-assets-how-to-prepare-ai-3d-models); `09-Art-and-production.md` (6k/2k/400) |
| Environment Trees / Hero Rocks / Animals | **8,000–50,000** (alpha-card canopies, sculpted animals) | 4k–22k | 1.5k–10k | 300–2k | [Tripo Environment 5K–50K](https://www.tripo3d.ai/blog/poly-count-for-game-assets-how-to-prepare-ai-3d-models) |

*(Subdivision alone does not count: triangles must improve silhouette, mechanical detail, bevels, fasteners, deformation loops, and close-up realism.)*

---

## 3. Per-Gun Action Matrix (Proving `phase02_weapons_and_rigs.blend` — 51 Total Actions)

Non-gun actions in `phase02`: `ART01_Idle_Breathe` (1–90f, `Forearm_L/R`) + `ART16_Hatchet_Swing` (1–42f, `Root`) = **2 actions**. Remaining **49** firearm actions:

| Gun | Idle | ADS_In | Fire | DryFire | Reload_Tactical | Reload_Empty | Draw | LowReady | Inspect | Count | Notes |
|---|---|---|---|---|---|---|---|---|---|---:|---|
| `AR-30` | ✅ (120f, Root) | ✅ (12f, Root) | ✅ (6f, Bolt/Root/Trig) | ✅ (10f, Trig) | ✅ (87f, Mag/Root) | ✅ (87f, Bolt/Mag/Root) | ✅ (18f, Root) | ✅ (14f, Root) | ✅ (96f, Root) | **9/9** | No hands/fingers, no charging handle/dust cover/selector/release anim |
| `S8 Breacher` | ✅ (120f, Root) | ✅ (12f, Root) | ✅ (44f, Bolt/Pump/Root/Trig) | ✅ (10f, Trig) | ✅ (114f, Mag/Root) | ✅ (114f, Bolt/Mag/Root) | ✅ (18f, Root) | ✅ (14f, Root) | ✅ (96f, Root) | **9/9** | Root-only on 5 clips; no hands/fingers |
| `P15 Sidearm` | ✅ (120f, Root) | ✅ (12f, Root) | ✅ (13f, Root/Slide/Trig) | ✅ (10f, Trig) | ✅ (65f, Mag/Root) | ✅ (65f, Mag/Root/Slide) | ✅ (18f, Root) | ✅ (14f, Root) | ✅ (96f, Root) | **9/9** | Root-only on 5 clips; no slide lock/thumb |
| `Service Rifle` | ✅ (120f, Root) | ✅ (12f, Root) | ✅ (56f, Bolt/Root/Trig) | ✅ (10f, Trig) | ✅ (108f, Mag/Root) | ✅ (108f, Bolt/Mag/Root) | ✅ (18f, Root) | ✅ (14f, Root) | ✅ (96f, Root) | **9/9** | Root-only on 5 clips; brass band protrudes |
| `Coil Carbine` | ✅ (120f, Root) | ✅ (12f, Root) | ✅ (5f, Bolt/Root/Trig) | ✅ (10f, Trig) | ✅ (96f, Mag/Root) | ✅ (96f, Bolt/Mag/Root) | ✅ (18f, Root) | ✅ (14f, Root) | ✅ (96f, Root) | **9/9** | Root-only on 5 clips; 3-rd burst pause unmodeled |
| `Rescue Bow` | ❌ | ❌ | `Draw_Release` (54f) | ❌ | `Reload` (48f) | ❌ | ❌ | ❌ | ❌ | **2/9** | Missing 7 clips claimed by `DELIVERY_REPORT.md` |
| `Flare Pistol` | ❌ | ❌ | `Flare_Fire` (45f) | ❌ | `Reload_BreakOpen` (80f) | ❌ | ❌ | ❌ | ❌ | **2/9** | Missing 7 clips claimed by `DELIVERY_REPORT.md` |

---

## 4. Complete Item-by-Item Audit Checklist (All 10 Phases)

Status legend:
- **PASS**: Meets AAA silhouette/topology/UV/baked-PBR/rig/animation/LOD/export bar and verified by script + render. *(Currently **0** items qualify.)*
- **WEAK**: Exists with recognizable concept/rig/action, but fails one or more major gates (low tris, 0 baked PBR textures, missing LODs, missing actions, non-manifold edges, missing interior, GLB action leak).
- **PLACEHOLDER**: Primitive/proxy/cloned shell or generic repeated mesh standing in for real hero asset.
- **MISSING**: Not modeled/rigged/baked anywhere in `blender/`.
- **NOT POSSIBLE IN BLENDER**: Gameplay runtime, engine physics controller, AI/navmesh, audio runtime, or save/load persistence.

### Phase 1 — Materials, Wet/Dry Pairs & Lighting Studio (`ART12`)
| Item | File | Object(s) | Eval Tris | Verification Notes | Status |
|---|---|---|---:|---|---|
| Asphalt wet/dry pair | `phase01_materials_studio.blend` | `ART12_Asphalt_Dry`, `ART12_Asphalt_Wet` | 8,328 | UVs ok; 0 nm; procedural-only mats lost on GLB export; no baked PBR | WEAK |
| Plaster wet/dry pair | `phase01_materials_studio.blend` | `ART12_Plaster_Dry`, `ART12_Plaster_Wet` | 8,328 | UVs ok; 0 nm; procedural-only mats lost on GLB export | WEAK |
| Tire tread wet/dry pair | `phase01_materials_studio.blend` | `ART12_Tread_Dry`, `ART12_Tread_Wet` | 8,328 | UVs ok; 0 nm; procedural-only mats lost on GLB export | WEAK |
| Olive cloth wet/dry pair | `phase01_materials_studio.blend` | `ART12_Cloth_Dry`, `ART12_Cloth_Wet` | 8,328 | UVs ok; 0 nm; procedural-only mats lost on GLB export | WEAK |
| Glass wet/dry pair | `phase01_materials_studio.blend` | `ART12_Glass_Dry`, `ART12_Glass_Wet` | 8,328 | UVs ok; 0 nm; procedural-only mats lost on GLB export | WEAK |
| Shelter concrete wet/dry pair + slab | `phase01_materials_studio.blend` | `ART12_ShelterConcrete_Dry/Wet`, `Shelter_Test_Slab` | 8,784 | UVs ok; 0 nm; procedural-only mats lost on GLB export | WEAK |
| 4 lighting looks (overcast, cold dawn, sodium dusk, moonlit rain) | `phase01_materials_studio.blend` | Studio lights (`studio_lookdev.py`) | — | Rect area lights show hard square cards on wet asphalt; no CC0 HDRI | WEAK |

### Phase 2 — FPS Arms, Firearms, Melee & Fittings (`ART01–04`, `ART16`, `ART17`)
| Item | File | Object(s) | Eval Tris | Verification Notes | Status |
|---|---|---|---:|---|---|
| FPS Arms — Base sleeve pair | `phase02_weapons_and_rigs.blend` | `ART01_BaseSleeve_L/R`, `ART01_Arms_Rig` (36b) | 6,720 | Way below 30k–50k; 0 baked PBR; 1 idle clip only; no weapon grip poses | WEAK |
| FPS Arms — Rain shell variant | `phase02_weapons_and_rigs.blend` | `ART01_RainShell_L/R` | 6,720 | Identical 6,720-tri clone; procedural mat; no distinct folds/seams | PLACEHOLDER |
| FPS Arms — Quilted jacket variant | `phase02_weapons_and_rigs.blend` | `ART01_QuiltedJacket_L/R` | 6,720 | Identical 6,720-tri clone; procedural mat; no quilting geometry | PLACEHOLDER |
| FPS Arms — Mechanic gloves variant | `phase02_weapons_and_rigs.blend` | `ART01_MechanicGloves_L/R` | 6,720 | Identical 6,720-tri clone; procedural mat | PLACEHOLDER |
| FPS Arms — Climber gloves variant | `phase02_weapons_and_rigs.blend` | `ART01_ClimberGloves_L/R` | 6,720 | Identical 6,720-tri clone; procedural mat | PLACEHOLDER |
| Gun 1: AR-30 rifle | `phase02_weapons_and_rigs.blend` | `ART02_AR30_*` (5 objs), `ART02_AR30_Rig` (4b) | 15,064 | Target ~60k + 3 LODs; 0 baked 4K PBR; no hands/grip clips; GLB leaks 51 actions | WEAK |
| Gun 2: S8 Breacher shotgun | `phase02_weapons_and_rigs.blend` | `ART03_S8_Breacher_*` (5 objs), Rig (5b) | 7,636 | Target 40k–80k + LODs; 0 baked PBR; Root-only poses; GLB leaks 51 actions | WEAK |
| Gun 3: P15 Sidearm | `phase02_weapons_and_rigs.blend` | `ART04_P15_Sidearm_*` (4 objs), Rig (4b) | 3,980 | Target 40k–80k + LODs; 0 baked PBR; no slide lock/thumb; GLB leaks 51 actions | WEAK |
| Gun 4: Service rifle | `phase02_weapons_and_rigs.blend` | `ART17_Service_Rifle_*` (4 objs), Rig (4b) | 3,524 | Target 40k–80k + LODs; protruding brass band; 0 baked PBR | WEAK |
| Gun 5: Coil carbine | `phase02_weapons_and_rigs.blend` | `ART17_Coil_Carbine_*` (4 objs), Rig (4b) | 8,212 | Target 40k–80k + LODs; 0 baked PBR; no coil FX/burst pose | WEAK |
| Gun 6: Rescue bow | `phase02_weapons_and_rigs.blend` | `ART17_Bow_*` (3 objs), Rig (3b) | 1,660 | Target 40k–80k + LODs; only 2/9 actions; 0 baked PBR | WEAK |
| Gun 7: Flare pistol | `phase02_weapons_and_rigs.blend` | `ART17_Flare_*` (3 objs), Rig (3b) | 1,220 | Target 40k–80k + LODs; only 2/9 actions; 0 baked PBR | WEAK |
| Legacy `carbine.glb` (reference only) | `web/outbreak/assets/carbine.glb` | outside catalog | 11,976 | Documented outside live catalog pending owner retirement decision | NOT POSSIBLE IN BLENDER |
| Melee 1: Pry bar | `phase02_weapons_and_rigs.blend` | `ART16_PryBar` | 224 | Static, unrigged, 0 swing/pry anims, procedural-only | WEAK |
| Melee 2: Woods hatchet | `phase02_weapons_and_rigs.blend` | `ART16_WoodsHatchet`, `ART16_Hatchet_Swing_Rig` (1b) | 624 | 1-bone swing only; low detail; procedural-only | WEAK |
| Melee 3: Dock hook | `phase02_weapons_and_rigs.blend` | `ART16_DockHook` | 512 | Static, unrigged, 0 swing/drag anims, procedural-only | WEAK |
| Fitting 1: Low optic 2.5× | `phase02_weapons_and_rigs.blend` | `ART17_Fitting_LowOptic_2.5x` | 424 | Low detail; no lens/reticle/baked PBR | WEAK |
| Fitting 2: Reflector sight | `phase02_weapons_and_rigs.blend` | `ART17_Fitting_Reflector_Sight` | 232 | Low detail; no glass/emitter/baked PBR | WEAK |
| Fitting 3: Muzzle brake | `phase02_weapons_and_rigs.blend` | `ART17_Fitting_Muzzle_Brake` | 332 | Low detail; procedural-only | WEAK |
| Fitting 4: Woven sling | `phase02_weapons_and_rigs.blend` | `ART17_Fitting_Woven_Sling` | 560 | Static; unrigged; procedural-only | WEAK |
| Fitting 5: Rubber grip | `phase02_weapons_and_rigs.blend` | `ART17_Fitting_Rubber_Grip` | 300 | Low detail; procedural-only | WEAK |
| Fitting 6: Padded stock | `phase02_weapons_and_rigs.blend` | `ART17_Fitting_Padded_Stock` | 300 | Low detail; procedural-only | WEAK |

### Phase 3 — Consumables, Throwables, Core Pickups & Field Gear (`ART05`, `ART06`, `ART18`)
| Item | File | Object(s) | Eval Tris | Verification Notes | Status |
|---|---|---|---:|---|---|
| Ammo carton (IC01) + spent/empty insert | `phase03_consumables_throwables.blend` | `ART05_AmmoCarton_Open` | 1,216 | Open only; no closed/empty insert variants; 0 baked PBR | WEAK |
| Medkit (IC02) + spent state | `phase03_consumables_throwables.blend` | `ART05_Medkit_Base/Lid`, Rig (2b) | 1,540 | Hinged open anim exists; no spent variant; 0 baked PBR | WEAK |
| Armor plate intact + cracked (IC03) | `phase03_consumables_throwables.blend` | `ART06_ArmorPlate_Intact/Cracked` | 992 | Static; low detail; 0 baked PBR; no apply anim | WEAK |
| Boost injector (IC04) | `phase03_consumables_throwables.blend` | `ART06_Boost_Injector` | 468 | Static; 0 inject anim; 0 baked PBR | WEAK |
| Frag grenade (IC05) | `phase03_consumables_throwables.blend` | `ART06_Frag_*`, Rig (3b) | 3,416 | Has 88f pin/spoon/bounce anim; 0 baked PBR; no FPS hand throw | WEAK |
| Smoke grenade (IC06) + spent state | `phase03_consumables_throwables.blend` | `ART05_Smoke_*`, Rig (3b) | 1,472 | Has 88f anim; no spent/smoke plume mesh; 0 baked PBR | WEAK |
| Stun grenade (IC07) | `phase03_consumables_throwables.blend` | `ART06_Stun_*`, Rig (3b) | 1,364 | Has 88f anim; 0 baked PBR; no FPS hand throw | WEAK |
| Olive pack (IC08) + open/straps state | `phase03_consumables_throwables.blend` | `ART05_OlivePack` | 2,828 | Closed static only; no open state/buckle rig; 0 baked PBR | WEAK |
| Weapon case (IC09) | `phase03_consumables_throwables.blend` | `ART06_WeaponCase_Base/Lid`, Rig (2b) | 924 | Has 28f lid anim; low detail; 0 baked PBR | WEAK |
| Bottle intact + shatter shards (IC52) | `phase03_consumables_throwables.blend` | `ART18_Bottle_Intact`, `Shard_0..7` | 728 | Simple 8-shard 14f burst; 0 baked PBR | WEAK |
| Scrap bundle (IC20) | `phase03_consumables_throwables.blend` | `ART18_ScrapBundle` | 188 | Generic 188-tri proxy block | PLACEHOLDER |
| Cloth roll (IC21) | `phase03_consumables_throwables.blend` | `ART18_ClothRoll` | 408 | Generic 408-tri cylinder proxy | PLACEHOLDER |
| Resin jar (IC22) | `phase03_consumables_throwables.blend` | `ART18_ResinJar` | 408 | Generic 408-tri cylinder proxy | PLACEHOLDER |
| Wire spool (IC23) | `phase03_consumables_throwables.blend` | `ART18_WireSpool` | 672 | Low detail; 0 baked PBR | WEAK |
| Battery cell (IC24) | `phase03_consumables_throwables.blend` | `ART18_BatteryCell` | 188 | Generic 188-tri proxy block | PLACEHOLDER |
| Ration tin (IC25) | `phase03_consumables_throwables.blend` | `ART18_RationTin` | 188 | Generic 188-tri proxy block | PLACEHOLDER |
| Water flask (IC26) | `phase03_consumables_throwables.blend` | `ART18_WaterFlask` | 408 | Generic 408-tri cylinder proxy | PLACEHOLDER |
| Water filter (IC27) | `phase03_consumables_throwables.blend` | `ART18_WaterFilter` | 408 | Generic 408-tri cylinder proxy | PLACEHOLDER |
| Patch lead (IC28) | — | — | 0 | Not modeled in Phase 3 or 9 | MISSING |
| Striker (IC29) | `phase09_pa_secrets_easter_eggs.blend` | inside `ART14`? | — | No standalone pickup asset | MISSING |
| Line launcher (IC30) | — | — | 0 | Not modeled | MISSING |
| Survey lens (IC31) | `phase03_consumables_throwables.blend` | `ART18_SurveyLens` | 408 | Generic 408-tri cylinder proxy | PLACEHOLDER |
| Descent kit (IC32) | — | — | 0 | Not modeled | MISSING |
| Hooded lamp (IC33) | `phase03_consumables_throwables.blend` | `ART18_HoodedLamp` | 408 | Generic 408-tri cylinder proxy | PLACEHOLDER |
| Tin decoy (IC34) | `phase03_consumables_throwables.blend` | `ART18_TinDecoy` | 408 | Generic cylinder; no throw/rattle anim | PLACEHOLDER |
| Field wrap (IC35) | `phase03_consumables_throwables.blend` | `ART18_FieldWrap` | 408 | Generic 408-tri cylinder proxy | PLACEHOLDER |
| Door brace (IC36) | `phase03_consumables_throwables.blend` | `ART18_DoorBrace` | 188 | Generic 188-tri proxy block | PLACEHOLDER |
| Bolt bundle (IC37) | — | — | 0 | Not modeled standalone (only 1 bow arrow) | MISSING |
| Flare refill (IC38) | — | — | 0 | Not modeled | MISSING |
| Shift token (IC39) | `phase03_consumables_throwables.blend` | `ART18_ShiftToken` | 408 | Generic 408-tri cylinder proxy | PLACEHOLDER |
| Quiet soles boots (IC48) | — | — | 0 | Not modeled | MISSING |
| Wading boots (IC49) | — | — | 0 | Not modeled | MISSING |
| Chalk pouch (IC53) | `phase03_consumables_throwables.blend` | `ART18_ChalkPouch` | 188 | Generic 188-tri proxy block | PLACEHOLDER |
| Cold flare stick (IC54) | `phase03_consumables_throwables.blend` | `ART18_ColdFlareStick` | 408 | Generic 408-tri cylinder proxy | PLACEHOLDER |
| Paint pot (IC55) | `phase03_consumables_throwables.blend` | `ART18_PaintPot` | 408 | Generic 408-tri cylinder proxy | PLACEHOLDER |
| Antiseptic (IC56) | `phase03_consumables_throwables.blend` | `ART18_Antiseptic` | 408 | Generic 408-tri cylinder proxy | PLACEHOLDER |
| Heating sachet (IC57) | `phase03_consumables_throwables.blend` | `ART18_HeatingSachet` | 188 | Generic 188-tri proxy block | PLACEHOLDER |
| Coffee mug (IC58) | `phase03_consumables_throwables.blend` | `ART18_CoffeeMug` | 732 | Low detail; 0 baked PBR; no consume anim | WEAK |
| Trauma pad (IC59) | `phase03_consumables_throwables.blend` | `ART18_TraumaPad` | 188 | Generic 188-tri proxy block | PLACEHOLDER |
| Fuel can (IC60) | `phase03_consumables_throwables.blend` | `ART18_FuelCan` | 408 | Generic 408-tri cylinder proxy (not jerrycan shape) | PLACEHOLDER |

### Phase 4 — Hero Car, Driving Mechanics Rig, Fleet & Transport (`ART10`, `ART20`, `ART21`)
| Item | File | Object(s) | Eval Tris | Verification Notes | Status |
|---|---|---|---:|---|---|
| Hero West Road Hatchback + driving rig | `phase04_vehicles_driving.blend` | `ART10_*` (14 objs), Rig (17b, 4 acts) | 46,982 | Target 150k–300k; 12 nm edges on chassis; 0 baked PBR; no LODs; GLB leaks `ART21_Skiff_Row` | WEAK |
| Fleet: Ambulance | `phase04_vehicles_driving.blend` | `ART20_Ambulance` | 2,700 | Exterior shell only, no interior, unrigged, 0 baked PBR | PLACEHOLDER |
| Fleet: Delivery van | `phase04_vehicles_driving.blend` | `ART20_DeliveryVan` | 2,484 | Exterior shell only, no interior, unrigged | PLACEHOLDER |
| Fleet: Flatbed truck | `phase04_vehicles_driving.blend` | `ART20_FlatbedTruck` | 2,592 | Exterior shell only, no interior, unrigged | PLACEHOLDER |
| Fleet: Maintenance jeep | `phase04_vehicles_driving.blend` | `ART20_MaintenanceJeep` | 2,404 | Exterior shell only, no interior, unrigged | PLACEHOLDER |
| Fleet: Salvage truck | `phase04_vehicles_driving.blend` | `ART20_SalvageTruck` | 2,636 | Exterior shell only, no interior, unrigged | PLACEHOLDER |
| Fleet: Service pickup | `phase04_vehicles_driving.blend` | `ART20_ServicePickup` | 2,808 | Exterior shell only, no interior, unrigged | PLACEHOLDER |
| Fleet: Stripped wreck | `phase04_vehicles_driving.blend` | `ART20_StrippedWreck` | 1,028 | Exterior shell only, unrigged | PLACEHOLDER |
| Fleet: Taxi | `phase04_vehicles_driving.blend` | `ART20_Taxi` | 2,592 | Exterior shell only, no interior, unrigged | PLACEHOLDER |
| Fleet: Utility van | `phase04_vehicles_driving.blend` | `ART20_UtilityVan` | 2,484 | Exterior shell only, no interior, unrigged | PLACEHOLDER |
| Transport: Rail coach | `phase04_vehicles_driving.blend` | `ART21_RailCoach` | 2,996 | Exterior shell only; no interior/doors/bogie rig | PLACEHOLDER |
| Transport: Rail service cart | `phase04_vehicles_driving.blend` | `ART21_RailServiceCart` | 584 | Simple unrigged cart | PLACEHOLDER |
| Transport: Rowable skiff + oars | `phase04_vehicles_driving.blend` | `ART21_Skiff_Hull`, `Oar_L/R`, Rig (3b, 1 act) | 662 | Hull has 12 nm edges; very low tris; 0 baked PBR | WEAK |
| Transport: Pontoon mooring | `phase04_vehicles_driving.blend` | `ART21_Pontoon_Mooring` | 380 | Simple dock box | PLACEHOLDER |
| Transport: Grounded tug | `phase04_vehicles_driving.blend` | `ART21_GroundedTug` | 560 | Low-poly hull blockout | PLACEHOLDER |
| Transport: Rail crossing signals | — | — | 0 | Listed in `ART21` (`Blender-worklist.csv`); not modeled | MISSING |

### Phase 5 — 48 Landmark Buildings (`A1–L4`), 18 Home Archetypes (72 Homes) & Interaction Kit
| Item | File | Object(s) | Eval Tris | Verification Notes | Status |
|---|---|---|---:|---|---|
| Hero `I1` West Road clinic + `door-v1` | `phase05_buildings_interactive.blend` | `ART09_Clinic_Shell_Interior`, `ART09_Door_v1_Leaf`, Rig (2b) | 4,596 | Target 100k+; 56 dup verts; sparse interior; 0 baked PBR; no damaged door variant | WEAK |
| Hero `I4` Deni's line cottage | `phase05_buildings_interactive.blend` | `ART11_Cottage_I4_Full` | 4,588 | Target 100k+; 12 nm edges, 8 dup verts; sparse interior; unrigged | WEAK |
| Interaction kit (6 props + rig) | `phase05_buildings_interactive.blend` | `Interact_*` (6 objs), `BuildingInteractions_Rig` (7b, 1 act) | 1,032 | Demo animation only; low tris; 0 baked PBR | WEAK |
| `A1` Extractor stairs | `phase05_buildings_interactive.blend` | `BLDG_A1_Extractor_stairs` | 1,420 | Cloned shell tris; no interior; 0 baked PBR | PLACEHOLDER |
| `A2` Gallery grille | `phase05_buildings_interactive.blend` | `BLDG_A2_Gallery_grille` | 2,396 | Cloned shell tris; no interior; 0 baked PBR | PLACEHOLDER |
| `A3` Ridge shelter | `phase05_buildings_interactive.blend` | `BLDG_A3_Ridge_shelter` | 3,372 | Cloned shell tris; no interior; 0 baked PBR | PLACEHOLDER |
| `A4` Listening post | `phase05_buildings_interactive.blend` | `BLDG_A4_Listening_post` | 1,420 | Cloned shell tris; no interior; 0 baked PBR | PLACEHOLDER |
| `B1` Chair station | `phase05_buildings_interactive.blend` | `BLDG_B1_Chair_station` | 2,756 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `B2` Lookout | `phase05_buildings_interactive.blend` | `BLDG_B2_Lookout` | 3,732 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `B3` Radio studio | `phase05_buildings_interactive.blend` | `BLDG_B3_Radio_studio` | 1,780 | 12 nm edges; cloned shell; no interior (story-key!) | PLACEHOLDER |
| `B4` Firebreak | `phase05_buildings_interactive.blend` | `BLDG_B4_Firebreak` | 2,756 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `C1` Resort gate | `phase05_buildings_interactive.blend` | `BLDG_C1_Resort_gate` | 3,624 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `C2` Lake infirmary | `phase05_buildings_interactive.blend` | `BLDG_C2_Lake_infirmary` | 1,672 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `C3` Drowned hotel | `phase05_buildings_interactive.blend` | `BLDG_C3_Drowned_hotel` | 2,428 | Exterior shell only; no interior (story-key B05!) | PLACEHOLDER |
| `C4` Cable landing | `phase05_buildings_interactive.blend` | `BLDG_C4_Cable_landing` | 3,624 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `D1` Crest house | `phase05_buildings_interactive.blend` | `BLDG_D1_Crest_house` | 1,512 | Cloned shell; no interior (story-key!) | PLACEHOLDER |
| `D2` Counterweight hall | `phase05_buildings_interactive.blend` | `BLDG_D2_Counterweight_hall` | 2,488 | Cloned shell; no interior (story-key!) | PLACEHOLDER |
| `D3` Penstock stairs | `phase05_buildings_interactive.blend` | `BLDG_D3_Penstock_stairs` | 3,464 | Cloned shell; no interior | PLACEHOLDER |
| `D4` Master relay | `phase05_buildings_interactive.blend` | `BLDG_D4_Master_relay` | 1,512 | Cloned shell; no interior (story-key B08!) | PLACEHOLDER |
| `E1` Spoil camp | `phase05_buildings_interactive.blend` | `BLDG_E1_Spoil_camp` | 2,396 | Cloned shell; no interior | PLACEHOLDER |
| `E2` Survey rim | `phase05_buildings_interactive.blend` | `BLDG_E2_Survey_rim` | 3,372 | Cloned shell; no interior | PLACEHOLDER |
| `E3` White pit | `phase05_buildings_interactive.blend` | `BLDG_E3_White_pit` | 1,420 | Cloned shell; no interior (B09 quarry!) | PLACEHOLDER |
| `E4` Sump shaft | `phase05_buildings_interactive.blend` | `BLDG_E4_Sump_shaft` | 2,396 | Cloned shell; no interior | PLACEHOLDER |
| `F1` Shelter hotel | `phase05_buildings_interactive.blend` | `BLDG_F1_Shelter_hotel` | 3,624 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `F2` Registry | `phase05_buildings_interactive.blend` | `BLDG_F2_Registry` | 1,672 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `F3` Public baths | `phase05_buildings_interactive.blend` | `BLDG_F3_Public_baths` | 2,648 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `F4` Hearing hall | `phase05_buildings_interactive.blend` | `BLDG_F4_Hearing_hall` | 3,624 | 12 nm edges; cloned shell; no interior (story-key B03!) | PLACEHOLDER |
| `G1` Exchange lift | `phase05_buildings_interactive.blend` | `BLDG_G1_Exchange_lift` | 1,672 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `G2` Phone bank | `phase05_buildings_interactive.blend` | `BLDG_G2_Phone_bank` | 2,648 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `G3` Balcony flats | `phase05_buildings_interactive.blend` | `BLDG_G3_Balcony_flats` | 3,624 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `G4` Relay tenement | `phase05_buildings_interactive.blend` | `BLDG_G4_Relay_tenement` | 1,672 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `H1` Convoy gate | `phase05_buildings_interactive.blend` | `BLDG_H1_Convoy_gate` | 2,396 | Cloned shell; no interior | PLACEHOLDER |
| `H2` Paper press | `phase05_buildings_interactive.blend` | `BLDG_H2_Paper_press` | 3,372 | Cloned shell; no interior | PLACEHOLDER |
| `H3` Casting floor | `phase05_buildings_interactive.blend` | `BLDG_H3_Casting_floor` | 1,420 | Cloned shell; no interior (story-key B06!) | PLACEHOLDER |
| `H4` Coil store | `phase05_buildings_interactive.blend` | `BLDG_H4_Coil_store` | 2,396 | Cloned shell; no interior | PLACEHOLDER |
| `I1` West Road clinic (district copy) | `phase05_buildings_interactive.blend` | `BLDG_I1_West_Road_clinic` | 3,624 | Duplicate of hero `ART09` w/ 12 nm edges; no interior | PLACEHOLDER |
| `I2` Sector 07 pad | `phase05_buildings_interactive.blend` | `BLDG_I2_Sector_07_pad` | 1,672 | 12 nm edges; wrong building template for helipad | PLACEHOLDER |
| `I3` Blue laundry | `phase05_buildings_interactive.blend` | `BLDG_I3_Blue_laundry` | 2,648 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `I4` Line cottages (district copy) | `phase05_buildings_interactive.blend` | `BLDG_I4_Line_cottages` | 3,624 | Duplicate of hero `ART11` w/ 12 nm edges; no interior | PLACEHOLDER |
| `J1` Ration hall | `phase05_buildings_interactive.blend` | `BLDG_J1_Ration_hall` | 1,672 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `J2` Tin alley | `phase05_buildings_interactive.blend` | `BLDG_J2_Tin_alley` | 2,648 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `J3` Cold store | `phase05_buildings_interactive.blend` | `BLDG_J3_Cold_store` | 3,624 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `J4` Transformer row | `phase05_buildings_interactive.blend` | `BLDG_J4_Transformer_row` | 1,672 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `K1` Ticket office | `phase05_buildings_interactive.blend` | `BLDG_K1_Ticket_office` | 2,756 | 12 nm edges; cloned shell; no interior (story-key B07!) | PLACEHOLDER |
| `K2` Coach shed | `phase05_buildings_interactive.blend` | `BLDG_K2_Coach_shed` | 3,732 | 12 nm edges; cloned shell; no interior (story-key!) | PLACEHOLDER |
| `K3` Baggage room | `phase05_buildings_interactive.blend` | `BLDG_K3_Baggage_room` | 1,780 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `K4` Dispatch perch | `phase05_buildings_interactive.blend` | `BLDG_K4_Dispatch_perch` | 2,756 | 12 nm edges; cloned shell; no interior (story-key B01!) | PLACEHOLDER |
| `L1` Boathouse | `phase05_buildings_interactive.blend` | `BLDG_L1_Boathouse` | 3,624 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| `L2` Ferry market | `phase05_buildings_interactive.blend` | `BLDG_L2_Ferry_market` | 1,672 | 12 nm edges; cloned shell; no interior (story-key B02!) | PLACEHOLDER |
| `L3` Grounded boat | `phase05_buildings_interactive.blend` | `BLDG_L3_Grounded_boat` | 2,648 | 12 nm edges; building box instead of grounded vessel! (B10!) | PLACEHOLDER |
| `L4` Eel lock | `phase05_buildings_interactive.blend` | `BLDG_L4_Eel_lock` | 3,624 | 12 nm edges; cloned shell; no interior | PLACEHOLDER |
| Home: Flood house (Auth/Adapt/Dmg) | `phase05_buildings_interactive.blend` | `HOME_Flood_House_*` (3) | 4,972 | 12 nm edges each; cloned tris (1628/1628/1716); no interior kit | PLACEHOLDER |
| Home: Keeper cabin (Auth/Adapt/Dmg) | `phase05_buildings_interactive.blend` | `HOME_Keeper_Cabin_*` (3) | 4,972 | 12 nm edges each; cloned tris; no interior kit | PLACEHOLDER |
| Home: Quarry terrace (Auth/Adapt/Dmg) | `phase05_buildings_interactive.blend` | `HOME_Quarry_Terrace_*` (3) | 4,972 | 12 nm edges each; cloned tris; no interior kit | PLACEHOLDER |
| Home: Rail lodging (Auth/Adapt/Dmg) | `phase05_buildings_interactive.blend` | `HOME_Rail_Lodging_*` (3) | 4,972 | 12 nm edges each; cloned tris; no interior kit | PLACEHOLDER |
| Home: Two-up cottage (Auth/Adapt/Dmg) | `phase05_buildings_interactive.blend` | `HOME_TwoUp_Cottage_*` (3) | 4,972 | 12 nm edges each; cloned tris; no interior kit | PLACEHOLDER |
| Home: Walk-up flat (Auth/Adapt/Dmg) | `phase05_buildings_interactive.blend` | `HOME_WalkUp_Flat_*` (3) | 4,972 | 12 nm edges each; cloned tris; no interior kit | PLACEHOLDER |
| 72 unique `Homes.csv` furnished interiors | — | — | 0 | Only 18 empty archetype shells exist; 0/72 unique domestic sets modeled | MISSING |

### Phase 6 — Cast (9), Witnesses (11), Infected (10), Bosses (10) & Boss Arenas (`ART08`, `ART13`, `ART15`, `ART24–27`)
| Item | File | Object(s) | Eval Tris | Verification Notes | Status |
|---|---|---|---:|---|---|
| Cast: Lev Orra (player) | `phase06_characters_zombies_bosses.blend` | `CAST_Lev_Orra`, Rig (18b) | 5,512 | Target 60k–100k; Walk only (no Idle/Hit/Death/Interact); 0 baked PBR | WEAK |
| Cast: Ana Orra | `phase06_characters_zombies_bosses.blend` | `CAST_Ana_Orra`, Rig (18b) | 5,800 | Target 60k–100k; Walk only; 0 baked PBR | WEAK |
| Cast: Inez Tal | `phase06_characters_zombies_bosses.blend` | `CAST_Inez_Tal`, Rig (18b) | 5,512 | Target 60k–100k; Walk only; 0 baked PBR | WEAK |
| Cast: Bo Ender | `phase06_characters_zombies_bosses.blend` | `CAST_Bo_Ender` | 5,620 | **Unrigged**, 0 actions, 0 baked PBR | WEAK |
| Cast: Deni Vale | `phase06_characters_zombies_bosses.blend` | `CAST_Deni_Vale` | 5,620 | **Unrigged**, 0 actions, 0 baked PBR | WEAK |
| Cast: Min Roe | `phase06_characters_zombies_bosses.blend` | `CAST_Min_Roe` | 5,512 | **Unrigged**, 0 actions, 0 baked PBR | WEAK |
| Cast: Nara Pham | `phase06_characters_zombies_bosses.blend` | `CAST_Nara_Pham` | 5,512 | **Unrigged**, 0 actions, 0 baked PBR | WEAK |
| Cast: Oren Saye | `phase06_characters_zombies_bosses.blend` | `CAST_Oren_Saye` | 5,512 | **Unrigged**, 0 actions, 0 baked PBR | WEAK |
| Cast: Rafi Pell | `phase06_characters_zombies_bosses.blend` | `CAST_Rafi_Pell` | 5,620 | **Unrigged**, 0 actions, 0 baked PBR | WEAK |
| Witness: Ota Fen (`L1`) | `phase06_characters_zombies_bosses.blend` | `WITNESS_Ota_Fen` | 5,512 | **Unrigged**, 0 actions, cloned 5,512 tris | PLACEHOLDER |
| Witness: Bela Ilyan (`H2`) | `phase06_characters_zombies_bosses.blend` | `WITNESS_Bela_Ilyan` | 5,512 | **Unrigged**, 0 actions, cloned 5,512 tris | PLACEHOLDER |
| Witness: Kim Quill (`E1`) | `phase06_characters_zombies_bosses.blend` | `WITNESS_Kim_Quill` | 5,512 | **Unrigged**, 0 actions, cloned 5,512 tris | PLACEHOLDER |
| Witness: Sal Mendel (`B3`) | `phase06_characters_zombies_bosses.blend` | `WITNESS_Sal_Mendel` | 5,512 | **Unrigged**, 0 actions, cloned 5,512 tris | PLACEHOLDER |
| Witness: Pavel Din (`F2`) | `phase06_characters_zombies_bosses.blend` | `WITNESS_Pavel_Din` | 5,512 | **Unrigged**, 0 actions, cloned 5,512 tris | PLACEHOLDER |
| Witness: Mira Kale (`K4`) | `phase06_characters_zombies_bosses.blend` | `WITNESS_Mira_Kale` | 5,512 | **Unrigged**, 0 actions, cloned 5,512 tris | PLACEHOLDER |
| Witness: Yara Severn (`L2`) | `phase06_characters_zombies_bosses.blend` | `WITNESS_Yara_Severn` | 5,512 | **Unrigged**, 0 actions, cloned 5,512 tris | PLACEHOLDER |
| Witness: Vik Leto (`H1`) | `phase06_characters_zombies_bosses.blend` | `WITNESS_Vik_Leto` | 5,512 | **Unrigged**, 0 actions, cloned 5,512 tris | PLACEHOLDER |
| Witness: Eda Noll (`G3`) | `phase06_characters_zombies_bosses.blend` | `WITNESS_Eda_Noll` | 5,512 | **Unrigged**, 0 actions, cloned 5,512 tris | PLACEHOLDER |
| Witness: Yun Bale (`E2`) | `phase06_characters_zombies_bosses.blend` | `WITNESS_Yun_Bale` | 5,512 | **Unrigged**, 0 actions, cloned 5,512 tris | PLACEHOLDER |
| Witness: Tavi Moss (`A3`) | `phase06_characters_zombies_bosses.blend` | `WITNESS_Tavi_Moss` | 5,512 | **Unrigged**, 0 actions, cloned 5,512 tris | PLACEHOLDER |
| Modular 71 passengers template | — | — | 0 | Listed in `ART24`; not modeled | MISSING |
| Infected 1: Walker | `phase06_characters_zombies_bosses.blend` | `INF01_Walker`, Rig (18b) | 5,820 | Target 30k–60k; missing `Idle`/`Hit`/`Death`; GLB leaks 41 acts; 0 baked PBR | WEAK |
| Infected 2: Runner | `phase06_characters_zombies_bosses.blend` | `INF02_Runner`, Rig (18b) | 5,820 | Cloned 5,820-tri base; missing `Idle`/`Hit`/`Death`; 0 baked PBR | WEAK |
| Infected 3: Breaker | `phase06_characters_zombies_bosses.blend` | `INF03_Breaker`, Rig (18b) | 6,244 | Target 30k–60k; missing `Idle`/`Hit`/`Death`; 0 baked PBR | WEAK |
| Infected 4: Brute | `phase06_characters_zombies_bosses.blend` | `INF04_Brute`, Rig (18b) | 6,448 | Target 30k–60k; missing `Idle`/`Hit`/`Death`; 0 baked PBR | WEAK |
| Infected 5: Wader | `phase06_characters_zombies_bosses.blend` | `INF05_Wader`, Rig (18b) | 5,820 | Cloned 5,820-tri base; missing `Idle`/`Hit`/`Death`; 0 baked PBR | WEAK |
| Infected 6: Listener | `phase06_characters_zombies_bosses.blend` | `INF06_Listener`, Rig (18b) | 5,820 | Cloned 5,820-tri base; missing `Idle`/`Hit`/`Death`; 0 baked PBR | WEAK |
| Infected 7: Sleeper | `phase06_characters_zombies_bosses.blend` | `INF07_Sleeper`, Rig (18b) | 5,820 | Cloned 5,820-tri base; missing `Idle`/`Hit`/`Death`; 0 baked PBR | WEAK |
| Infected 8: Clinger | `phase06_characters_zombies_bosses.blend` | `INF08_Clinger`, Rig (18b) | 6,132 | Target 30k–60k; missing `Idle`/`Hit`/`Death`; 0 baked PBR | WEAK |
| Infected 9: Bell carrier | `phase06_characters_zombies_bosses.blend` | `INF09_BellCarrier`, Rig (18b) | 6,240 | Target 30k–60k; missing `Idle`/`Hit`/`Death`; 0 baked PBR | WEAK |
| Infected 10: Shadow | `phase06_characters_zombies_bosses.blend` | `INF10_Shadow`, Rig (18b) | 5,988 | Target 30k–60k; missing `Idle`/`Hit`/`Death`; 0 baked PBR | WEAK |
| Boss B01: The Conductor | `phase06_characters_zombies_bosses.blend` | `BOSS_B01_Conductor`, Rig (18b) | 5,988 | Target 80k–150k; missing `Idle`/`Hit`/`Death`/charge telegraph; 0 baked PBR | WEAK |
| Boss B02: Net Mother | `phase06_characters_zombies_bosses.blend` | `BOSS_B02_NetMother`, Rig (18b) | 7,164 | Target 80k–150k; missing `Idle`/`Hit`/`Death`/sweep; 0 baked PBR | WEAK |
| Boss B03: The Usher | `phase06_characters_zombies_bosses.blend` | `BOSS_B03_Usher`, Rig (18b) | 6,312 | Target 80k–150k; missing `Idle`/`Hit`/`Death`/dash; 0 baked PBR | WEAK |
| Boss B04: The Rigger | `phase06_characters_zombies_bosses.blend` | `BOSS_B04_Rigger`, Rig (18b) | 6,220 | Target 80k–150k; missing `Idle`/`Hit`/`Death`/drop; 0 baked PBR | WEAK |
| Boss B05: The Bathers | `phase06_characters_zombies_bosses.blend` | `BOSS_B05_Bathers`, Rig (18b) | 5,820 | Only 1 body (doc specifies 3 tethered swimmers!); missing anims | WEAK |
| Boss B06: The Apron | `phase06_characters_zombies_bosses.blend` | `BOSS_B06_Apron`, Rig (18b) | 6,360 | Target 80k–150k; missing `Idle`/`Hit`/`Death`/sweep; 0 baked PBR | WEAK |
| Boss B07: The Coupled | `phase06_characters_zombies_bosses.blend` | `BOSS_B07_Coupled`, Rig (18b) | 5,856 | Only 1 body (doc specifies 2 tethered infected!); missing anims | WEAK |
| Boss B08: The Choir (PA gantry) | `phase06_characters_zombies_bosses.blend` | `BOSS_B08_The_Choir_Gantry` | 836 | **Unrigged** static prop, 0 anims, needs 3 gantries + gates + shutters | PLACEHOLDER |
| Boss B09: White Dog | `phase06_characters_zombies_bosses.blend` | `BOSS_B09_WhiteDog`, Rig (18b) | 5,928 | Target 80k–150k; missing `Idle`/`Hit`/`Death`/pounce; 0 baked PBR | WEAK |
| Boss B10: The Wax Keeper | `phase06_characters_zombies_bosses.blend` | `BOSS_B10_WaxKeeper`, Rig (18b) | 5,896 | Target 80k–150k; missing `Idle`/`Hit`/`Death`/stamp; 0 baked PBR | WEAK |
| Boss arena prop kits (B01–B10) | — | — | 0 | Missing brass cage, 3 pontoons/lifering, auditorium/curtain, lift decks/net, crane/quench bays, test wagon/mail car, chalk pit/conveyor, ship gangways/trolley | MISSING |

### Phase 7 — Terrain, Obstacles, Trees, Interactive Grass & Animals (`ART31`)
| Item | File | Object(s) | Eval Tris | Verification Notes | Status |
|---|---|---|---:|---|---|
| Terrain, road, rail & obstacles | `phase07_terrain_trees_grass_animals.blend` | `ART31_Terrain_Road_Rail_Obstacles` | 7,544 | Combined static lump; 0 baked PBR; no modular obstacles | WEAK |
| Tree: Scots pine (hero) | `phase07_terrain_trees_grass_animals.blend` | `ART31_Tree_ScotsPine_Hero` | 24,788 | 20 dup verts; procedural canopy volumes (no alpha-card needles); 0 baked PBR | WEAK |
| Tree: Forked pine (`B3`) | `phase07_terrain_trees_grass_animals.blend` | `ART31_Tree_ForkedPine_B3` | 1,732 | 2 dup verts; simple canopy; 0 baked PBR | WEAK |
| Tree: Birch | `phase07_terrain_trees_grass_animals.blend` | `ART31_Tree_Birch` | 2,140 | Simple canopy; 0 baked PBR | WEAK |
| Tree: Dead snag | `phase07_terrain_trees_grass_animals.blend` | `ART31_Tree_DeadSnag` | 96 | Primitive stick mesh | PLACEHOLDER |
| Wetland reeds | `phase07_terrain_trees_grass_animals.blend` | `ART31_Wetland_Reeds` | 920 | Simple reeds; 0 baked PBR | WEAK |
| Interactive grass + foot collider | `phase07_terrain_trees_grass_animals.blend` | `ART31_Interactive_Grass_Field`, `GrassBlade_Proto`, `Foot_Collider` | 0 (eval) | `0` realized tris, `112` nm/boundary edges; 2 meshes lack UVs; GeoNodes bend demo only | WEAK |
| Animal: Rescue dog (`E1`) | `phase07_terrain_trees_grass_animals.blend` | `ANIM_RescueDog_E1`, Rig (1b `Root`) | 1,108 | 1-bone rigid bob only; low-poly silhouette; 0 baked PBR | PLACEHOLDER |
| Animal: Valley deer (`B04`) | `phase07_terrain_trees_grass_animals.blend` | `ANIM_ValleyDeer_B04` | 976 | **Unrigged**, 0 anims, low-poly, 0 baked PBR | PLACEHOLDER |
| Animal: Carrion crow | `phase07_terrain_trees_grass_animals.blend` | `ANIM_Crow_Body/Wing_L/R`, Rig (3b) | 376 | **No UVs** on all 3 meshes; simple flap; low-poly | PLACEHOLDER |
| Animal: River fish / eel (`L4`) | `phase07_terrain_trees_grass_animals.blend` | `ANIM_RiverFish_Eel_L4` | 136 | **Unrigged**, 0 anims, primitive shape | PLACEHOLDER |

### Phase 8 — Fluids & Swimming Rig
| Item | File | Object(s) | Eval Tris | Verification Notes | Status |
|---|---|---|---:|---|---|
| Mantaflow dam spill simulation | `phase08_fluids_swimming.blend` | `MANTAFLOW_Liquid_Domain`, `Spill_Inflow`, `Cascade_Foam`, `ConcreteArc` | 6,936 | Cache in `/tmp/blender_5XS6iB/` (**only frame 1**, 116 KB, broken on clone!); unapplied scale `[4.0,3.8,3.2]` | WEAK |
| Rain ripples v2 (`rain-v1` upgrade) | `phase08_fluids_swimming.blend` | `FLUID_RainRipple_Splash_v2` | 4,468 | Static mesh, no feather mask texture or baked anim | WEAK |
| C3 hotel pool & animated drain | `phase08_fluids_swimming.blend` | `FLUID_C3_HotelPool`, `PoolWater_AnimatedDrain` | 1,264 | Flat water plane translate only; 0 baked PBR; no wake | WEAK |
| Swimming character rig & clips | `phase08_fluids_swimming.blend` | `SWIM_*` (6), `SWIM_Character_Rig` (7b, 2 acts) | 848 | Primitive capsule/box mannequin; only freestyle + tread | PLACEHOLDER |

### Phase 9 — PA System, 12 Secrets, 12 Easter Eggs/Jokes, Table Games & Ending (`ART14`, `ART32`, `ART33`)
| Item | File | Object(s) | Eval Tris | Verification Notes | Status |
|---|---|---|---:|---|---|
| PA System (`ART14`) | `phase09_pa_secrets_easter_eggs.blend` | `ART14_PA_System_Complete` | 1,488 | Static, unrigged (no hinged door, crank, needle, handset anim); 0 baked PBR | WEAK |
| Secret `A2` Thirteenth locker | `phase09_pa_secrets_easter_eggs.blend` | `SEC_A2_ThirteenthLocker` | 216 | Simple static prop; no swing hook/panel rig | PLACEHOLDER |
| Secret `B3` Hidden reel (forked pine) | — | — | 0 | Not modeled | MISSING |
| Secret `C2` Linen trolley (room 9) | `phase09_pa_secrets_easter_eggs.blend` | `SEC_C2_LinenTrolley` | 260 | Simple static prop | PLACEHOLDER |
| Secret `D3` Dam scale model | `phase09_pa_secrets_easter_eggs.blend` | `SEC_D3_DamScaleModel` | 260 | Simple static prop | PLACEHOLDER |
| Secret `E2` Survey stakes (lens sight) | — | — | 0 | Not modeled | MISSING |
| Secret `F4` Seat B12 | `phase09_pa_secrets_easter_eggs.blend` | `SEC_F4_SeatB12` | 324 | Simple static prop; no fold hinge | PLACEHOLDER |
| Secret `G2` Switch tag / extension | — | — | 0 | Not modeled | MISSING |
| Secret `H2` Backwards-tree print block | — | — | 0 | Not modeled | MISSING |
| Secret `I3` Numbered hem shirt / drum | — | — | 0 | Not modeled | MISSING |
| Secret `J1` Baker's loaf / hidden drawer | — | — | 0 | Not modeled | MISSING |
| Secret `K3` Unclaimed suitcase / tag | — | — | 0 | Not modeled | MISSING |
| Secret `L4` Tide clock / fish tooth | `phase09_pa_secrets_easter_eggs.blend` | `SEC_L4_TideClock_FishTooth` | 260 | Simple static prop; no rotating dial | PLACEHOLDER |
| Joke `A3` Three pairs of muddy boots | `phase09_pa_secrets_easter_eggs.blend` | `EGG_A3_ThreePairsBoots` | 432 | Simple static prop | PLACEHOLDER |
| Joke `B2` Weather vanes | `phase09_pa_secrets_easter_eggs.blend` | `EGG_B2_WeatherVane` | 196 | Only 1 vane (doc says 3); static | PLACEHOLDER |
| Joke `C3` Rubber duck | `phase09_pa_secrets_easter_eggs.blend` | `EGG_C3_RubberDuck` | 1,132 | Low detail; 0 baked PBR | WEAK |
| Joke `D1` Eight test drums | `phase09_pa_secrets_easter_eggs.blend` | `EGG_D1_EightTestDrums` | 588 | Very low-poly cylinders | PLACEHOLDER |
| Joke `E4` Painted frogs | `phase09_pa_secrets_easter_eggs.blend` | `EGG_E4_PaintedFrogs` | 812 | Simple prop; missing paired handwheels | PLACEHOLDER |
| Joke `F3` Towel boat | `phase09_pa_secrets_easter_eggs.blend` | `EGG_F3_TowelBoat` | 216 | Simple static prop | PLACEHOLDER |
| Joke `G3` "Bell out of order" door/card | — | — | 0 | Not modeled | MISSING |
| Joke `H1` Security mirror / tiny waving driver | — | — | 0 | Not modeled | MISSING |
| Joke `I2` Paper helicopter | `phase09_pa_secrets_easter_eggs.blend` | `EGG_I2_PaperHelicopter` | 240 | Simple static prop | PLACEHOLDER |
| Joke `J2` Sorted glass score bin | `phase09_pa_secrets_easter_eggs.blend` | `EGG_J2_GlassScoreBin` | 276 | Simple static prop | PLACEHOLDER |
| Joke `K4` Practice card + stamp | — | — | 0 | Not modeled | MISSING |
| Joke `L1` Beached skiff / Ota crossing | — | — | 0 | No egg variant prop (skiff exists in phase04) | MISSING |
| Table game: Two taps (`I1`) | `phase09_pa_secrets_easter_eggs.blend` | `GAME_I1_TwoTapsCup` | 236 | Static prop; 0 animations | PLACEHOLDER |
| Table game: Short line 3×3 (`K4`) | `phase09_pa_secrets_easter_eggs.blend` | `GAME_K4_ShortLine_3x3` | 1,728 | Static prop; 0 rotatable elbow tiles | WEAK |
| Table game: Float test (`L2`) | `phase09_pa_secrets_easter_eggs.blend` | `GAME_L2_FloatTest` | 972 | Static prop; 0 gate rigs | WEAK |
| Ending props (`ART33`) + journal punch/dedication | `phase09_pa_secrets_easter_eggs.blend` | `ART33_BrassReceiver_Plaque`, `Named_SeatTag_Bag` | 600 | Missing hand punch, punched journal, backlit K2 seat board, 3 platform tableaux | WEAK |
| 6 Shortcut props (`08-Exploration.md`) | — | — | 0 | Missing J3 trolley, E3 rock cradle, L4 cargo crate, horn brace setup | MISSING |

### Phase 10 — 60 Studio Equipment Icons (`ART07`, `ART19` / `IC01–IC60`)
| Item | File | Object(s) | Eval Tris | Verification Notes | Status |
|---|---|---|---:|---|---|
| Icons `IC01–IC09` (Core inventory, `ART07`) | `blender/renders/icons/` | Proxy-rendered PNGs | — | Rendered from fast proxy shapes instead of finished hero `ART05–06` assets | PLACEHOLDER |
| Icons `IC10–IC19` (Armory, `ART19`) | `blender/renders/icons/` | Proxy-rendered PNGs | — | Rendered from proxy shapes instead of hero `ART02–04/16/17` assets | PLACEHOLDER |
| Icons `IC20–IC27` (Components, `ART19`) | `blender/renders/icons/` | Proxy-rendered PNGs | — | Rendered from proxy shapes; several source meshes are placeholders | PLACEHOLDER |
| Icons `IC28–IC39` (Field gear, `ART19`) | `blender/renders/icons/` | Proxy-rendered PNGs | — | Rendered from proxy shapes; several source meshes missing | PLACEHOLDER |
| Icons `IC40–IC45` (Fittings, `ART19`) | `blender/renders/icons/` | Proxy-rendered PNGs | — | Rendered from proxy shapes | PLACEHOLDER |
| Icons `IC46–IC51` (Clothing, `ART19`) | `blender/renders/icons/` | Proxy-rendered PNGs | — | Rendered from proxy shapes; boots missing | PLACEHOLDER |
| Icons `IC52–IC60` (Utilities, `ART19`) | `blender/renders/icons/` | Proxy-rendered PNGs | — | Rendered from proxy shapes | PLACEHOLDER |

### Engine / Gameplay Items Explicitly Outside Blender
| Item | Reason | Status |
|---|---|---|
| Playable shooting, raycasts, recoil recovery, ammo economy | Blender has no built-in runtime game engine; Blender delivers rigged meshes, animations, markers, muzzle/eject sockets & collision hulls | NOT POSSIBLE IN BLENDER |
| Playable car driving, steering, braking (13 m dry / 21 m wet), battery drain | Needs engine physics controller (e.g. Rapier / Bullet / Chaos / Three.js) using exported wheel/suspension rig & collision | NOT POSSIBLE IN BLENDER |
| Playable swimming buoyancy & shallow-water wading drag | Needs runtime buoyancy & volume triggers; Blender delivers swim rig, clips & water meshes | NOT POSSIBLE IN BLENDER |
| Playable interactive grass bending at runtime | Blender GeoNodes only drives Blender playback/bake; runtime needs vertex shader + actor-position buffer | NOT POSSIBLE IN BLENDER |
| Infected AI, spawning, crowd transfer, bosses, save/load, PA audio/Foley | Requires engine runtime code, audio mastering & QA (explicitly out of scope) | NOT POSSIBLE IN BLENDER |

---

## 5. Checklist Status Count Summary (Verified by Script)

| Status | Row Count |
|---|---:|
| **PASS** | 0 |
| **WEAK** | 83 |
| **PLACEHOLDER** | 129 |
| **MISSING** | 24 |
| **NOT POSSIBLE IN BLENDER** | 6 |
| **Total Checklist Rows** | **242** |

*(Row counts above are verified directly by parsing every markdown table row in Section 4.)*

---

## 6. Next Action — Hard Stop Gate

1. **STOP here before editing/modeling any `.blend` file.**
2. Present the **`AR-30` rifle pre-modeling specification** (parts list, real-world dimensions, moving parts/bones/sockets, `~60k` LOD0 + `LOD1/2/3` triangle budget, `4K` baked PBR maps, animations, grip/no-clip plan).
3. **Wait for user OK + reference images** (explicitly noting none were attached; offer M4A1/HK416A5 14.5" + MIL-STD-1913 + existing `ar30-v1.glb` fallback if user approves proceeding without custom images).
4. Note that **`git-lfs`** and **`ffmpeg`** are not currently installed on the VM and ask whether to install them when moving into asset builds and preview videos.
