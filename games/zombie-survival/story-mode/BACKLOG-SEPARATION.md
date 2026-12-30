# Second Bell — Software-Solvable vs Hardware/Art Backlog Separation

> **Directive for the next Helium run:** Prioritize implementing every remaining **software-solvable** task below before producing another audit report. Hardware-dependent certification and genuinely unavailable artistic resources are tracked separately in Sections 2 and 3 so they **never block unrelated software or tooling development**.

---

## 1. Software-Solvable Work (Execute First)

| Area | Status / Next Concrete Action |
|---|---|
| Blender 4.3.2 & Asset Tooling | Installed & wired (`blender 4.3.2`, `git-lfs 3.4.1`, `wasm-bindgen 0.2.130`, `toktx v4.4.2`, `gltf-transform 4.5.1`, `gltf_validator 2.0.0-dev.3.10`). `export_valley.py --split-districts`, `export_cast.py`, `bake_crown_atlas.py`, `qa/rigs_p05.py`, `prepare_valley.py --ktx2`, and `qa/validate_glbs.py` run locally. |
| IC61–IC65 Weapon Upgrades | Upgraded `ic61`, `ic63`, `ic64`, `ic65` in `phase1_remaining_weapons.py` to 18.3k–21.3k FP tris and 13 animation clips matching `ic62_rainline_r18`. |
| Weapon Swap Gating | Enabled `readyForSwap: true` for weapons with verified complete `Fire`/`Reload_Empty`/`Reload_Tactical` clips (`AR30`, `S8`, `CoilCarbine`, `RescueBow`, `FlarePistol`, `TramClerk`, `Rainline`, `KilnBell`, `Snowglass`, `Ferryman`). Keep `P15` (`IC12`, missing `Reload_Empty`) and `ServiceRifle` (`IC13`, missing both reload clips) honestly gated until authored. |
| District GLB Streaming & KTX2 | `valley-render.js` loads split district chunks (`catalog_manifest.json` -> `districts/district_*.glb` + `homes_shared.glb`) with fallback to `catalog.glb`, and tries `pkg/ktx2/` compressed GLBs with fallback to raw GLBs. Offline Basis transcoder files staged in `pkg/basis/`. Electron `main.cjs` and `stage-desktop.sh` updated. |
| Campaign Phases M03–M40 (`src/phase2`, `src/phase3`, live M38–M40 host, `CompanionState` migration) | **Remaining software-solvable work:** Author mission definitions, dialogue hosts, encounter directors beyond M02, `CompanionState::issue` live wiring, and M38–M40 departure integration tests. |
| Rendered Browser Verification | Run `opening.cjs`, `clinic.cjs`, `valley.cjs`, `qa/cast_p06.mjs`, `qa/district-browser.cjs`, `qa/survival.cjs`, `qa/arena_p05.html`, and fix any runtime bugs discovered. |

## 2. Hardware-Dependent Certification (Do Not Block Software Work)

These require physical target hardware and must be tracked independently:
- **J6 / J7:** Physical 2 GB GPU measurements (`PresentMon`, `WPR/GPUView`, `Spector.js`) on the 8 route CSV entries (`<= 1,600 MiB`, median `<= 33.3 ms`, p95 `<= 50 ms`).
- **J8:** Windows 11 Ryzen 5 5600 + RTX 3060 12 GB (High) & GTX 1660 Super 6 GB (Low) 1080p benchmarks and 2-hour soak.
- **J9:** Clean Windows x64 machine offline verification of `KarstValley.exe` (`package-win.sh`) plus second clean-machine reproduction.
- **G2 / Audio mastering:** Physical room impulse measurements and blind headphone localization trials.

## 3. Genuinely Unavailable Artistic / Human Resources (Do Not Block Software Work)

These require bespoke creative content or human panels not present in the repository:
- **C7 (70 bespoke home interiors):** Only `I1` and `I01` have authored hero interiors; the remaining 70 homes adapt the 6 catalog archetypes with furnished ground floors until bespoke interior briefs and cleared assets are supplied.
- **P15 (`IC12`) & ServiceRifle (`IC13`) missing reload clips:** `art04_p15_sidearm_rigged.glb` lacks `Reload_Empty` and `art17_service_rifle_rigged.glb` lacks both `Reload_Empty` and `Reload_Tactical` (kept `readyForSwap: false`).
- **F8 / P06 (075, 076):** Approved human voice acting takes and corresponding lip-sync timing data (silent simulation-timed subtitles stay active).
- **J10 / P02-024 / P06-073 / P06-081:** Five independent blind human reviewers for visual readability, recognition, emotion, usability, and accessibility sign-off.
- **Strict release ledger (0/145 verified):** Stays red honestly until hardware, human, and rights gates are cleared.
