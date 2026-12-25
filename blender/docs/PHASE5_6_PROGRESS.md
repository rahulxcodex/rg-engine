# Phase 5 & Phase 6 Asset Production Progress

**Branch:** `art/phase5-6-aaa-production` (branched from `main` at `08c87d2`)  
**Scope:** Strictly Master Prompt **Phase 5 (Zombies & Bosses)** and **Phase 6 (Vehicles & Driving Rig)** under `blender/`.  
**Out of Scope (untouched):** Phases 1–4, `crates/`, `web/`, `docs/second-bell/`.  
**Blender Version:** `5.2.6 LTS` (`~/.local/bin/blender`), MPFB2 v2.0.18 (CC0 MakeHuman assets), Poly Haven 2K CC0 textures/HDRIs/models.  
**QA Subagent:** `aaa_qa_auditor` (`b603078f2cb4edac7d3a2538b5a40ed3`, single mandated auditor).

---

## Summary Counts

| Category | Required | Built & Exported | Validated (`tex/rig/exp`) | Rendered | Strict AAA QA PASS |
|---|---:|---:|---:|---:|---:|
| **Phase 5 — Infected (`INF01–INF10`)** | 10 | 10 / 10 | 10 / 10 | 10 / 10 + lineup + silhouette + 1 MP4 | 0 / 10 (Readability silhouette **4.0**) |
| **Phase 5 — Bosses (`B01–B10`) + Arena Kits** | 10 | 10 / 10 | 10 / 10 | 10 / 10 + lineup + silhouette + 2 MP4s | **1 / 10 (`BOSS_B08_Choir` 2/2 PASS)** |
| **Phase 6 — Hero Vehicle (`ART10`)** | 1 | 1 / 1 | 1 / 1 | 14 PNGs + 1 MP4 | 0 / 1 |
| **Phase 6 — Fleet Vehicles (`ART20`)** | 9 | 9 / 9 | 9 / 9 | 9 / 9 + overview + silhouette | 0 / 9 |
| **Phase 6 — Rail & Maritime (`ART21`)** | 6 | 6 / 6 | 6 / 6 | 6 / 6 + overview + silhouette | 0 / 6 |
| **Total** | **36** | **36 / 36** | **36 / 36** | **114 files (PNG + 4 MP4)** | **1 hero boss PASS; 35 built & exported, NEEDS-POLISH** |

---

## Phase 5A — Infected (`INF01–INF10`)

| Asset ID | GLB Export | Size | Status | Key Upgrades / Notes |
|---|---|---:|---|---|
| `INF01_Walker` | `blender/exports/p5_inf01_walker.glb` | 14 MB | Exported, Validated | Distinct shambling `Idle` + curled fists, cataract eyes, `inf01_walk.mp4` |
| `INF02_Runner` | `blender/exports/p5_inf02_runner.glb` | 14 MB | Exported, Validated | Leaning sprint `Idle`, `shoes05` muted maroon tint |
| `INF03_Breaker` | `blender/exports/p5_inf03_breaker.glb` | 20 MB | Exported, Validated | Solid tapered plaster forearm casts + wire-clamped rebar splints |
| `INF04_Brute` | `blender/exports/p5_inf04_brute.glb` | 34 MB | Exported, Validated | Inward-tilted shoulder pauldrons, heavy broad stance |
| `INF05_Wader` | `blender/exports/p5_inf05_wader.glb` | 14 MB | Exported, Validated | Wet skin clearcoat shader, wading posture |
| `INF06_Listener` | `blender/exports/p5_inf06_listener.glb` | 12 MB | Exported, Validated | Cocked head listening stance; `pz=0.0` toe-ground fix on disk |
| `INF07_Sleeper` | `blender/exports/p5_inf07_sleeper.glb` | 15 MB | Exported, Validated | Distinct sleeper stance; `pz=0.0` toe-ground fix on disk |
| `INF08_Clinger` | `blender/exports/p5_inf08_clinger.glb` | 31 MB | Exported, Validated | Crouched cling pose + contoured chest harness |
| `INF09_BellCarrier` | `blender/exports/p5_inf09_bellcarrier.glb` | 20 MB | Exported, Validated | Diagonal orange strap + brass clasp |
| `INF10_Shadow` | `blender/exports/p5_inf10_shadow.glb` | 15 MB | Exported, Validated | Snug reflective eyepatch |

## Phase 5B — Bosses (`B01–B10`) & Arena Prop Kits

| Asset ID | GLB Export | Size | Status | QA Verdict / Notes |
|---|---|---:|---|---|
| `BOSS_B01_Conductor` | `blender/exports/p5_boss_b01_conductor.glb` | 23 MB | Exported, Validated | NEEDS-POLISH; includes `boss_b01_telegraph.mp4` |
| `BOSS_B02_NetMother` | `blender/exports/p5_boss_b02_netmother.glb` | 23 MB | Exported, Validated | NEEDS-POLISH; lifebuoy orientation still vertical |
| `BOSS_B03_Usher` | `blender/exports/p5_boss_b03_usher.glb` | 22 MB | Exported, Validated | NEEDS-POLISH |
| `BOSS_B04_Rigger` | `blender/exports/p5_boss_b04_rigger.glb` | 27 MB | Exported, Validated | NEEDS-POLISH; upgraded swept open forged J-hook + latch |
| `BOSS_B05_Bathers` | `blender/exports/p5_boss_b05_bathers.glb` | 32 MB | Exported, Validated | NEEDS-POLISH; true trio w/ waist shackles + pool kit |
| `BOSS_B06_Apron` | `blender/exports/p5_boss_b06_apron.glb` | 22 MB | Exported, Validated | NEEDS-POLISH; quench grate + brass handwheels |
| `BOSS_B07_Coupled` | `blender/exports/p5_boss_b07_coupled.glb` | 30 MB | Exported, Validated | NEEDS-POLISH; true duo w/ waist shackles + rail kit |
| **`BOSS_B08_Choir`** | `blender/exports/p5_boss_b08_choir.glb` | **27 MB** | **Exported, Validated, Audited** | **PASS (4.0/4.0/4.0/4.0/4.5)**; streaked gunmetal steel PBR, clearcoat gauge bezel, brass gongs on chains, `boss_b08_telegraph.mp4` |
| `BOSS_B09_WhiteDog` | `blender/exports/p5_boss_b09_whitedog.glb` | 23 MB | Exported, Validated | NEEDS-POLISH; muted olive-chartreuse webbing, crouched feral prowl |
| `BOSS_B10_WaxKeeper` | `blender/exports/p5_boss_b10_waxkeeper.glb` | 28 MB | Exported, Validated | NEEDS-POLISH; fitted navy wool cap, crimson cuff, hardwood/brass stamp |

## Phase 6 — Vehicles & Transport (`ART10`, `ART20`, `ART21`)

| Asset ID | GLB Export | Size | Status | Notes |
|---|---|---:|---|---|
| `ART10_WestRoadHatchback` | `blender/exports/p6_art10_west_road_hatchback.glb` | 59 MB | Exported, Validated | 14 PNGs + `hatchback_bump_track.mp4`; bevel mat fix, raised gauges, `door_open_scale_check` ground fix on disk |
| `ART20_Ambulance` | `blender/exports/p6_art20_ambulance.glb` | 23 MB | Exported, Validated | Red-cross z-fighting fixed |
| `ART20_DeliveryVan` | `blender/exports/p6_art20_delivery_van.glb` | 22 MB | Exported, Validated | Recessed dark window gaskets |
| `ART20_FlatbedTruck` | `blender/exports/p6_art20_flatbed_truck.glb` | 33 MB | Exported, Validated | Side cab windows + widened camera |
| `ART20_MaintenanceJeep` | `blender/exports/p6_art20_maintenance_jeep.glb` | 22 MB | Exported, Validated | Bevel mat fix applied |
| `ART20_SalvageTruck` | `blender/exports/p6_art20_salvage_truck.glb` | 28 MB | Exported, Validated | Side cab windows + widened camera |
| `ART20_ServicePickup` | `blender/exports/p6_art20_service_pickup.glb` | 33 MB | Exported, Validated | Side cab windows + widened camera |
| `ART20_StrippedWreck` | `blender/exports/p6_art20_stripped_wreck.glb` | 14 MB | Exported, Validated | Bevel mat fix applied |
| `ART20_Taxi` | `blender/exports/p6_art20_taxi.glb` | 22 MB | Exported, Validated | Bevel mat fix applied |
| `ART20_UtilityVan` | `blender/exports/p6_art20_utility_van.glb` | 22 MB | Exported, Validated | Bevel mat fix applied |
| `ART21_GroundedTug` | `blender/exports/p6_art21_grounded_tug.glb` | 28 MB | Exported, Validated | Sealed bow/stern + dark-gasketed bridge glass |
| `ART21_PontoonMooring` | `blender/exports/p6_art21_pontoon_mooring.glb` | 12 MB | Exported, Validated | Bevel mat fix applied |
| `ART21_RailCoach` | `blender/exports/p6_art21_rail_coach.glb` | 10 MB | Exported, Validated | Uncropped in `fleet_transport_overview.png` |
| `ART21_RailCrossingSignals` | `blender/exports/p6_art21_rail_crossing_signals.glb` | 9.9 MB | Exported, Validated | White/red colors + uncropped framing fixed |
| `ART21_RailServiceCart` | `blender/exports/p6_art21_rail_service_cart.glb` | 20 MB | Exported, Validated | Bevel mat fix applied |
| `ART21_RowableSkiff` | `blender/exports/p6_art21_rowable_skiff.glb` | 22 MB | Exported, Validated | Sealed bow/stern + locked oar blades |
