# Phase 9 & Phase 10 Production Progress Matrix

**Branch:** `blender/phase-9-10-aaa`  
**Scope:** Strictly Master Prompt **Phase 9 (Water, Swimming & Effects)** and **Phase 10 (PA System, Secrets, Story Props & 60 Studio Icons)** under `blender/`.  
**Toolchain:** Blender `5.2.6 LTS` (CPU Cycles + OpenImageDenoise + AgX), `ffmpeg 6.1.1`, `git-lfs 3.4.1`, Python 3.12 (`numpy`, `pillow`).  
**QA Auditor:** Single independent subagent (`aaa_qa_auditor`, ID `5fed81a7a6fcdc78c56a04af324f6bd7`).

---

## Phase 9: Water, Swimming & Effects

| Item | Deliverable | Master `.blend` / Textures | Export `.glb` | Validators (`mesh / tex / rig / exp`) | QA Status |
|---|---|---|---|---|---|
| Dam spillway & waterfall | Concrete spillway chute, weir gate, brass handwheels, foaming plunge pool | `masters/phase09_water_vfx/P9_Water_Systems.blend` | `exports/phase09_water_vfx/P9_Water_Systems.glb` (22.4 MB) | `True / True / N/A / True` | `WEAK` (needs valley bank terrain & layered spray) |
| Pool drain basin | Tiled basin (`pool_tile`), concrete outer casing, brass grate & ladder, vortex funnel | `masters/phase09_water_vfx/P9_Water_Systems.blend` | included above | `True / True / N/A / True` | `WEAK` (needs grime/algae/aeration bubbles) |
| Still water & flowing river | Karst river bed, limestone boulders, flowing river surface, radial-faded foam wake | `masters/phase09_water_vfx/P9_Water_Systems.blend` | included above | `True / True / N/A / True` | `WEAK` (needs carved embankments & irregular boulders) |
| Rain streaks | Angled rain curtain & moonlit rain look | `masters/phase09_water_vfx/P9_Water_Systems.blend` | included above | `True / True / N/A / True` | `WEAK` (needs denser volumetric drizzle) |
| Swimmer rig (8 clips) | 22-bone armature: `Enter`, `Tread`, `Freestyle`, `Breaststroke`, `Dive`, `Surface`, `ClimbOut`, `Wading` | `masters/phase09_water_vfx/P9_Swimming_Rig.blend` | `exports/phase09_water_vfx/P9_Swimming_Rig.glb` (276 KB) | `True / True / True / True` | `WEAK` (functional rig; needs anatomical sculpted mesh) |
| VFX flipbooks (8 × 4×4 RGBA) | `fire`, `smoke`, `sparks`, `dust`, `muzzle`, `explosion`, `splash`, `ripple_foam` (1024px) | `textures/phase09/flipbooks/*.png` + `P9_VFX_Flipbooks.blend` | `exports/phase09_water_vfx/P9_VFX_Flipbooks.glb` (8.2 MB) | `True / True / N/A / True` | `WEAK` (all 16 frames populated; Round 2 upgraded) |
| Looping preview videos | `water_loop.mp4`, `swimming_loop.mp4`, `vfx_loop.mp4` | `renders/phase09/**/` | — | Verified encoded via `ffmpeg` | Done |

---

## Phase 10: PA System, Discoveries, Story Props & 60 Studio Icons

| Item | Deliverable | Master `.blend` | Export `.glb` | Validators (`mesh / tex / rig / exp`) | QA Status |
|---|---|---|---|---|---|
| ART14 Second Bell PA System | Enamel cabinet, corner rivets, hollow horn + brass phase plug, brass bell + striker, hinged door, crank, aged VU dial, Bakelite handset + coiled cord, flanged indicator bezels (3 clips: `PA_Idle`, `PA_DoorOpenClose`, `PA_SignalPulse`) | `masters/phase10_props_icons/P10_PA_System.blend` | `exports/phase10_props_icons/P10_PA_System.glb` (6.6 MB) | `False (open horn rim/rivets)* / True / True / True` | **Closest to PASS** (Round 3 polish in progress) |
| Secrets & Fragments | `R01_BlackChip_Wristband`, `L4_TideClock_Dial`, `D3_DamModel_Diorama`, `H2_PrintBlock_CopperGrip`, `A2_ThirteenthLocker_Hook`, `K3_UnclaimedSuitcase` | `masters/phase10_props_icons/P10_Discoveries_And_StoryProps.blend` | `exports/phase10_props_icons/P10_Discoveries_And_StoryProps.glb` (6.3 MB) | `True / True / N/A / True` | `WEAK` (needs higher-poly weathered hero detailing) |
| Easter Eggs & Table Games | `C3_RubberDuck`, `E4_PaintedFrog_Handwheel`, `K4_ShortLine_TrackBoard` (3×3 elbow rails), `L2_FloatTest_SealedFloats`, `I1_TwoTaps_OpeningCup` | included above | included above | `True / True / N/A / True` | `WEAK` (needs weathered paint & welded elbow joints) |
| Ending & Dedication Props | `K2_Backlit_SeatBoard` (12-district glowing map), `Punched_Journal_12Letters`, `Brass_Receiver_Grille_Present` | included above | included above | `True / True / N/A / True` | `WEAK` (needs sculpted pages/handwriting/engravings) |
| All 60 Studio Icons (`IC01`–`IC60`) | 60 distinct 512×512 RGBA PNGs matching every row of `Render-icons.csv` + 6 category sheets + master grid + grayscale check | `masters/phase10_props_icons/P10_60_Icons_Studio.blend` | `renders/phase10/icons/IC01..IC60.png` | **60/60 UNIQUE SHA-256** (0 clones) | `WEAK` (framing & exposure fixed; needs weathered hero meshes) |

*\*`P10_PA_Cabinet` reports open-edge count from the hollow flared acoustic horn (`cap_ends=False`) and welded flange seam intersections.*
