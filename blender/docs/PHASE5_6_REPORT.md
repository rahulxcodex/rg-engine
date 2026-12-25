# Phase 5 & Phase 6 Production Report — `rg-engine`

**Branch:** `art/phase5-6-aaa-production` (branched from `main` at `08c87d2`)  
**Scope:** Strictly Master Prompt **Phase 5 (Zombies & Bosses)** and **Phase 6 (Vehicles & Driving Rig)** under `blender/`.  
**External Sources & Attribution:** See [LICENCES_P56.md](file:///home/antigravity/rahulxcodex/rg-engine/blender/docs/LICENCES_P56.md) and [p56_cc0_sources.json](file:///home/antigravity/rahulxcodex/rg-engine/blender/manifests/p56_cc0_sources.json) (strictly CC0 MPFB2/MakeHuman + Poly Haven 2K HDRIs/textures/models; zero real vehicle brands/logos).  
**QA Audit Log:** See [QA_AUDIT_LOG_P56.md](file:///home/antigravity/rahulxcodex/rg-engine/blender/docs/QA_AUDIT_LOG_P56.md)  
**Asset Matrix:** See [PHASE5_6_PROGRESS.md](file:///home/antigravity/rahulxcodex/rg-engine/blender/docs/PHASE5_6_PROGRESS.md)

---

## 1. Deliverables Produced

- **Masters (`blender/masters/`, 961 MB total — tracked via Git LFS):**
  - `p5_bosses_10_master.blend` (267 MB)
  - `p5_infected_10_master.blend` (201 MB)
  - `p6_all_vehicles_overview.blend` (350 MB)
  - `p6_art10_hatchback.blend` (137 MB)
- **Validated GLB Exports (`blender/exports/`, 816 MB total across 36 Phase 5/6 GLBs — tracked via Git LFS):**
  - 10 Infected (`p5_inf01_walker.glb` – `p5_inf10_shadow.glb`, 12–34 MB each)
  - 10 Bosses + Arena Kits (`p5_boss_b01_conductor.glb` – `p5_boss_b10_waxkeeper.glb`, 22–32 MB each)
  - 1 Hero Hatchback (`p6_art10_west_road_hatchback.glb`, 59 MB)
  - 9 Fleet Vehicles (`p6_art20_*.glb`, 14–33 MB each)
  - 6 Rail/Maritime Transport Assets (`p6_art21_*.glb`, 9.9–28 MB each)
- **Renders & Motion Previews (`blender/renders/`, 114 files):**
  - Lineups & silhouettes:
    - [infected_10_lineup_front.png](file:///home/antigravity/rahulxcodex/rg-engine/blender/renders/phase5_zombies/_lineup/infected_10_lineup_front.png)
    - [infected_10_silhouette_black.png](file:///home/antigravity/rahulxcodex/rg-engine/blender/renders/phase5_zombies/_lineup/infected_10_silhouette_black.png)
    - [bosses_10_lineup.png](file:///home/antigravity/rahulxcodex/rg-engine/blender/renders/phase5_bosses/_lineup/bosses_10_lineup.png)
    - [fleet_transport_overview.png](file:///home/antigravity/rahulxcodex/rg-engine/blender/renders/phase6_vehicles/_overview/fleet_transport_overview.png)
    - [vehicles_silhouette_black.png](file:///home/antigravity/rahulxcodex/rg-engine/blender/renders/phase6_vehicles/_overview/vehicles_silhouette_black.png)
  - Official PASS Hero Renders (`BOSS_B08_Choir`):
    - [three_quarter.png](file:///home/antigravity/rahulxcodex/rg-engine/blender/renders/phase5_bosses/BOSS_B08_Choir/three_quarter.png)
    - [front.png](file:///home/antigravity/rahulxcodex/rg-engine/blender/renders/phase5_bosses/BOSS_B08_Choir/front.png)
  - Animation Preview MP4s:
    - [inf01_walk.mp4](file:///home/antigravity/rahulxcodex/rg-engine/blender/renders/phase5_zombies/INF01_Walker/inf01_walk.mp4) (28 KB)
    - [boss_b01_telegraph.mp4](file:///home/antigravity/rahulxcodex/rg-engine/blender/renders/phase5_bosses/BOSS_B01_Conductor/boss_b01_telegraph.mp4) (28 KB)
    - [boss_b08_telegraph.mp4](file:///home/antigravity/rahulxcodex/rg-engine/blender/renders/phase5_bosses/BOSS_B08_Choir/boss_b08_telegraph.mp4) (43 KB)
    - [hatchback_bump_track.mp4](file:///home/antigravity/rahulxcodex/rg-engine/blender/renders/phase6_vehicles/ART10_Hatchback/hatchback_bump_track.mp4) (75 KB)
- **Pipeline & Builder Scripts (`blender/pipeline/`, `blender/scripts/`):**
  - `p56_core.py`, `p56_download_cc0.py`, `p56_validators.py` (`--self-test` passing, exit `0`)
  - `p5_mpfb_builder.py`, `p5_infected.py`, `p5_bosses.py`, `p5_lineup_and_silhouettes.py`
  - `p6_hatchback.py`, `p6_fleet_and_transport.py`

---

## 2. QA Audit Progression (`aaa_qa_auditor`, single mandated subagent)

| Round | Scope | Strict PASS | Highlights |
|---|---|---:|---|
| Round 1 | Phase 5 (25 PNGs) | 0 / 25 | Flagged cloned reaching pose, flat milky eyes, clean suits, flat overcast HDRI. Closest: `BOSS_B08_Choir` (`3.5/3.5/3.0/2.5/4.0`). |
| Round 2 | Phase 6 (26 PNGs) | 0 / 26 | Flagged `_bm_box` bevel artifacts, boxy `ART20` cabs, ambulance z-fighting, missing truck side windows, open boat hulls, waist-deep `door_open_scale_check.png`. |
| Round 3 | 20 updated PNGs | 0 / 20 (2 near-PASS) | `BOSS_B08_Choir` hit `4.0/4.0/3.5/4.0/4.5`; `infected_10_silhouette_black.png` Readability jumped `1.5 → 4.0`; ambulance z-fighting & truck side windows/crops fixed. |
| **Round 4** | **`BOSS_B08_Choir` (2 PNGs)** | **2 / 2 PASS** | **Official PASS (`4.0 / 4.0 / 4.0 / 4.0 / 4.5`)** on both `three_quarter.png` and `front.png` after directional streaked gunmetal steel PBR + clearcoat gauge bezel upgrade. |

---

## 3. Key Technical Fixes Implemented

1. **Global Bevel Material Fix (`p6_hatchback.py` / `p6_fleet_and_transport.py`):** `_bm_box()` previously failed to assign `mat_idx` to faces returned by `bmesh.ops.bevel(...)`, painting unwanted colored outlines onto bumpers, lugs, planks, and barriers across all 16 vehicles/transport assets.
2. **8 Distinct Archetype `Idle` Poses + Curled Fists (`p5_mpfb_builder.py`):** Replaced identical open-palm reaching poses with 8 survival-horror archetype stances and curled hands, lifting silhouette readability from `1.5` to `4.0`.
3. **Bloodshot Cataract Eyes & Matte Dry Skin (`p5_mpfb_builder.py`):** Replaced flat white milky spheres with darkened bloodshot sclera, hazy blue-grey cataract iris, dark pupil, and cornea clearcoat; removed glossy clearcoat from dry skin.
4. **LookDev Warm-Cool Contrast (`p56_core.py`):** Tightened `LD_SunKey` (`angle=2.2°`, warm key) and added cool rear `LD_RimBack` for grounded contact AO shadows and metallic rim separation.
5. **Hero Boss Overhaul (`BOSS_B08_Choir`):** Hollow flared compression megaphones with brass rims/phase plugs (removed glowing orange cones), riveted H-beam gussets, 512px clearcoat analog gauge dial, directional vertical rain-streak gunmetal steel PBR shader, brass gongs on chains, corrugated blast shutter.

---

## 4. Honest Remaining Gaps (`NEEDS-POLISH` / `NEEDS-ENGINE`)

To maintain strict honesty against the TLOU2 / RE4R / Forza benchmark:
- **Re-renders pending for on-disk fixes:**
  - `p5_mpfb_builder.py` `pz=0.0` (standing) / `-0.04` (crouched) toe-ground fix (solo renders for `INF06–INF10`).
  - `p6_hatchback.py` `door_open_scale_check.png` evaluated `min_z` grounding fix.
  - `bosses_10_lineup.png` & `bosses_10_silhouette_black.png` regenerated prior to Round 3 `B08`/`B09` rebuilds.
- **Asset polish still needed to reach strict 4.0+ universal AAA:**
  - `BOSS_B02_NetMother`: `lifebuoy` orientation still renders vertical (Poly Haven glTF axis rotation).
  - Infected & humanoid bosses: deeper cloth sculpting/folds, dried blood/mud roughness weathering masks, skin pores/bruising breakup, finer hair cards.
  - `ART10_Hatchback`: unified SubD body shell replacing panel-separated blocks, higher-detail engine bay hoses/accessories, sculpted tire tread.
  - `ART20` Fleet & `ART21` Transport: weighted-normal/beveled cab silhouettes to eliminate pillow shading, transmissive glass interiors, stenciled lettering on `rail_crossing_signals`, interior ribs on `rowable_skiff`, detailed bogies on `rail_coach`.
  - **Engine integration (`NEEDS-ENGINE`):** Runtime Rust/WebGPU shader tuning, LOD chain wiring, ragdoll/IK retargeting, and vehicle suspension physics hookup belong outside `blender/` in a later integration pass.
