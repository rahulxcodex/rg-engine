# Phase 7 & Phase 8 — Final Production & QA Report

**Branch:** `blender/phase-7-8-aaa`  
**Scope:** Master Prompt **Phase 7** (Buildings & Interactions) and **Phase 8** (Terrain, Nature & Rigged Animals) ONLY — isolated strictly under `blender/` to avoid conflicts with parallel Phase 1–4 work.  
**Toolchain:** Blender 5.2.6 LTS (CPU Cycles), `ffmpeg 6.1.1`, Python 3.12 (`pillow`, `numpy`), `git-lfs 3.4.1`.  
**QA Auditor:** Single independent subagent (`aaa_qa_auditor`, ID `d2ddffd202c62d41670eb014e7da1235`), auditing every asset render one by one against a strict near-AAA bar (1–5 scale).

---

## Final QA Scorecard (**6 / 6 PASSED**)

| # | Asset Pack | LOD0 Tris | Validators (`mesh / tex / rig / exp`) | Final Round | QA Scores (Shape / Detail / Materials / Lighting / Tech) | Verdict |
|---|---|---|---|---|---|---|
| 1 | `ART09_I1_WestRoad_Clinic` | 30,788 | `True / True / True / True` | Round 3 | `4 / 4 / 4 / 4 / 4` | **PASS** |
| 2 | `ART11_I4_Deni_Cottage` | 52,032 | `True / True / True / True` | Round 3 | `4 / 4 / 4 / 4 / 4` | **PASS** |
| 3 | `P7_ModularKit_And_Interactions` | 23,712 | `True / True / True / True` | Round 3 | `4 / 4 / 4 / 4 / 4` | **PASS** |
| 4 | `P7_66_Buildings_Catalog` *(48 landmarks + 18 home archetypes)* | 906,088 | `True / True / N/A / True` | Round 2 | `4 / 4 / 4 / 4 / 4` | **PASS** |
| 5 | `P8_Terrain_Trees_Grass` *(terrain, road, rail, flora, interactive grass)* | 91,908 | `True / True / N/A / True` | Round 3 | `4 / 4 / 4 / 4 / 4` | **PASS** |
| 6 | `P8_Valley_Animals` *(5 CC0-based rigged animals + rescue harness)* | 98,218 | `True / True / True / True` | Round 3 | `5 / 4 / 4 / 4 / 4` | **PASS** |

**Total Phase 7 distinct building types:** **68** (`48` landmarks `A1–L4` from `docs/second-bell/Locations.csv` + `18` home archetypes = `66` catalog + `2` dedicated hero story interiors `I1` West Road Clinic & `I4` Deni Cottage).

---

## Exported Standalone GLBs

All GLBs re-imported cleanly in an empty Blender scene (`validate_export`: `pass=True`, embedded images, zero leaked actions).

| GLB File | Size | Notes |
|---|---|---|
| `blender/exports/phase07_buildings/ART09_I1_WestRoad_Clinic.glb` | 29 MB | Double North/South articulated doors, `COL_ART09_Clinic_Shell`, interior furnishings, LOD0–3 |
| `blender/exports/phase07_buildings/ART11_I4_Deni_Cottage.glb` | 30 MB | Front/rear articulated doors, `COL_ART11_Cottage`, 4 furnished rooms + oil painting, LOD0–3 |
| `blender/exports/phase07_buildings/P7_ModularKit_And_Interactions.glb` | 20 MB | Snap walls/floors/roofs + hinged/sliding/locked/broken doors, windows, shutters, drawers, switches, valves, levers, lift, ladder, barricade, breakables |
| `blender/exports/phase07_buildings/BLDG_D4_Master_relay.glb` | 8.3 MB | Representative hero landmark GLB from 66-building catalog + `COL_BLDG_D4_Relay` |
| `blender/exports/phase08_nature/P8_Tree_ScotsPine_Hero.glb` | 5.5 MB | Unified dark-warm bark, layered drooping alpha-cutout needle sprays, LOD0–3 |
| `blender/exports/phase08_nature/P8_Tree_Birch.glb` | 390 KB | Silver birch bark + normal map, serrated leaf sprays, LOD0–3 |
| `blender/exports/phase08_nature/P8_Karst_Rocks.glb` | 5.2 MB | Karst limestone boulders/cliffs + per-boulder `COL_P8_Karst_Rocks` |
| `blender/exports/phase08_nature/ANIM_RescueDog_E1.glb` | 6.1 MB | CC0 German Shepherd + raycast-fitted tactical orange rescue harness, 16-bone rig, 4 clips |
| `blender/exports/phase08_nature/ANIM_ValleyDeer_B04.glb` | 2.2 MB | CC0 White-Tailed Deer Buck, 16-bone rig, 4 clips (`Idle`, `Move`, `React`, `Death`) |
| `blender/exports/phase08_nature/ANIM_CarrionCrow.glb` | 2.4 MB | CC0 Black Crow (folded-wing perched), 9-bone rig, 4 clips |
| `blender/exports/phase08_nature/ANIM_RiverEel_L4.glb` | 1.7 MB | CC0 European Eel, 8-bone curved spine, 4 clips |
| `blender/exports/phase08_nature/ANIM_RiverTrout.glb` | 2.8 MB | CC0 Rainbow Trout, 3-bone spine, 4 clips |

---

## Key Technical Fixes & Lessons

1. **UV-Skip Bug in `bm_wall_with_openings` (`blender/pipeline/p78_geom.py`):** Changed `bm.loops.layers.uv.verify()` → `bm.loops.layers.uv.active` so `finalize_bm` runs metric `box_uv` on all floors, desks, tiles, and furniture in shared meshes.
2. **Alpha-Cutout Black Patches (`blender/pipeline/p78_render.py`):** Raised `scene.cycles.transparent_max_bounces` from `10 → 32`, eliminating pure-black rays on stacked grass and pine foliage cards.
3. **LOD Generation Bugs (`blender/pipeline/p78_geom.py`):**
   - Removed destructive `bmesh.ops.recalc_face_normals` after `DECIMATE COLLAPSE` to preserve outward normals on intersecting multi-box meshes.
   - Added `bpy.context.view_layer.update()` before copying `src_obj.matrix_world` in `make_lod_tiers` so `LOD1` inherits the exact object location.
   - Fixed `D4` LOD render loop (`lods_d4[k].hide_render = True`) so `LOD0` never stays visible and Z-fights with `LOD2`.
4. **glTF Quaternion Rotation (`build_animals_rigged.py`):** Blender's glTF importer defaults objects to `QUATERNION` mode; explicitly set `obj.rotation_mode = "XYZ"` before applying `rot_z=math.pi` so all 5 animals face `+Y` forward and the dog harness raycasts cleanly onto the chest/sternum.
5. **Manifold & Duplicate-Vertex Cleanliness:** Closed 8mm manifold clinic clock disc, butt-jointed door glazing frames, inset E/W `COL_` wall boxes (zero corner Z-fighting), continuous `D4` lattice corner legs, trimmed `B2` catwalk rails, 2mm staggered `K3` bargeboards, and post-GLB rig pose resets so exterior rear views render doors closed.

---

## Provenance & CC0 Sources

See [PHASE_7_8_LICENCES.md](./PHASE_7_8_LICENCES.md) and [`blender/manifests/phase78_cc0_sources.json`](../manifests/phase78_cc0_sources.json):
- **4 Poly Haven 1K HDRIs** (CC0 1.0)
- **22 ambientCG 1K-JPG PBR sets** (CC0 1.0 Universal)
- **5 Mint Free 3D Models animal base meshes** (CC0 1.0 Universal, AI-generated originals under `blender/assets_cc0/animals/`), subsequently normalized, rigged, animated, LOD-tiered, and harness-fitted inside Blender.

---

## `NEEDS ENGINE` Items (Runtime Integration Notes)

- **Grass Wind & Foot-Bending Shader:** Connect interactive grass vertex groups/weights to a runtime vertex shader driven by player/AI capsule positions and global wind vectors.
- **Sector Streaming & Instancing:** Stream the 68 building archetypes across 250m sectors; default mid-distance wildlife spawns to `LOD1`/`LOD2` (`5–11k tris`).
- **Persistent Interactions & Physics:** Hook articulated doors/windows/shutters/drawers/switches/valves/levers/lifts/ladders/barricades/breakables to save/load state, lock/key logic, audio cues, and shatter physics.
- **Animal AI, Audio & Sky-Flock Crows:** Wire `Idle`/`Move`/`React`/`Death` clips to fauna state machines and audio; pair a separate open-wing spread CC0 crow mesh for soaring sky flocks (`ANIM_CarrionCrow.glb` is folded-wing perched).
- **Lighting & Post-Processing:** Tune night porch sconce bounce, underwater wetness/refraction shader for `ANIM_RiverEel_L4`/`ANIM_RiverTrout`, rain streaks, and valley depth mist.
- **Texture Optimization & Batch Export:** Consider downsampling/repacking embedded textures inside `ART09`, `ART11`, and `P7_ModularKit` GLBs toward `<15 MB` for web/distribution builds; run batch GLB export across the remaining 65 catalog buildings during engine ingestion.
- **Additional World Colliders:** Add engine-side box colliders for road K-rails, utility poles, and tree trunks during level assembly alongside the exported `COL_P8_Karst_Rocks`.
- **Minor Benign glTF Note:** Export logs emit `More than one shader node tex image used for a texture` from the AO multiply `ShaderNodeMix`; safe to ignore (all textures export cleanly).

---

## Cleanup & Git LFS Note

- Removed `*.blend1`, `_tmp_*.png`, and rendered frame directories (`_walk_frames/`, `_grass_frames/`, `_fly_frames/`, `_motion_frames/`), keeping all `.blend` masters, `.glb` exports, review PNGs, and final `.mp4` videos (`blender/` total: `391 MB`).
- Git LFS (`git-lfs 3.4.1`) is available; check `.gitattributes` to track large binary assets cleanly without bloating git pack history.
