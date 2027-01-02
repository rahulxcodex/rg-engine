# Second Bell — P2 Release Evidence & Full P0/P1/P2 Verification Report

Generated on `2027-01-02T05:21Z` on branch `feat/p2-release-evidence` (base `main` `4c856db`).

## Target Environment & Toolchain

| Component | Measured Version / Hardware |
|---|---|
| Host CPU | `Intel(R) Xeon(R) CPU @ 2.30GHz` (4 vCPUs, `x86_64`) |
| Memory / OS | `15 GiB RAM`, Ubuntu 24.04 (`Linux devbox 6.18.65`) |
| WebGL Renderer (headless) | `ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)` |
| Rust / WASM | `rustc 1.100.1` (`rust-toolchain.toml`), `wasm32-unknown-unknown`, `wasm-bindgen 0.2.130` |
| Node / npm | `Node v22.23.5`, `npm 12.2.2` |
| Blender / FFmpeg / NSIS | `Blender 4.0.2`, `FFmpeg 6.1.1-3ubuntu5`, `NSIS v3.09-4` |
| Git LFS | `git-lfs 3.4.1` (all GLB & 1,461 OGG assets resolved) |
| Browser / Desktop | `Google Chrome 158.0.8127.36`, `Electron v39.2.7` (Chromium `142.0.7444.235`) |

---

## Critical Bugs Found & Fixed During P2

1. **Release-blocking 3D launch crash (`staging.js`)** — Live Chromium and Electron runs caught `ReferenceError: Cannot access 'G' before initialization` in minified `pkg/valley-render.js`. Local `const rail = group(ladder);` (`staging.js:378`) shadowed the module-level `import rail from './data/phase2/route.json';` read at line 196, putting it in the Temporal Dead Zone. **Fix:** renamed local variable to `ladderRail`, rebuilt `pkg/valley-render.js`, restaged Electron, and rebuilt the Windows NSIS installer.
2. **Blender 4.0 baking compatibility (`bake_crown_atlas.py`)** — `BLENDER_EEVEE_NEXT` (introduced in Blender 4.2) failed on Blender 4.0.2. **Fix:** auto-detect `BLENDER_EEVEE_NEXT` / `BLENDER_EEVEE` when `DISPLAY` is set, otherwise bake via headless CPU `CYCLES` (`samples = 16`, `use_denoising = False`).
3. **Story Mode Display & Input controls (`index.html`, `valley.js`, `room.js`)** — Added accessible **Enlarged captions** (`1.35×` scaling: `15 px → 20.25 px`), **Reduced motion** toggle (honored in CSS and `showRanks()`), **Mute / Unmute** button (guarded until `walk` initializes), and **Remapped field keys** (`Interact`, `Alternate`, `Mute`, `Pause`, `Map`) with duplicate-bind prevention and old-default blocking. Mounted inside `#pause-menu` in Electron desktop mode and via `#a11y-toggle` (`z-index: 20`) / `#a11y-dialog` in browser Story Mode.

---

## Consolidated P0 + P1 + P2 Verification Matrix

### P0 · Authored Actions & Boss Encounters (`qa/p0-verify.mjs`)
- **Result: PASS** (`plan/P0-Verification-Report.md`)
- `160 / 160` authored main beat completions · `40 / 40` mission handoffs
- `10 / 10` boss encounters (`B01`–`B10`) live with **`±0` tick** tell accuracy at 60 Hz
- `43 / 43` sustained Phase 4–10 tasks (no 1-press bypass)
- `60 / 60` accessibility matrix checks (6 modes × 10 bosses)

### P1 · Cast/Props, Decisions/Sides, Departures/Ending & Audio (`qa/p1-verify.mjs`)
- **Result: PASS** (`plan/P1-Verification-Report.md`)
- Cast & props: `20 / 20` named bodies, `10 / 10` infected archetypes, `72 / 72` unique roster profiles, `3 / 3` animated opening GLBs, `0 cm` foot slide, `0 cm` hand-to-prop separation, `23.33 ms` median speech onset error, `0` duplicate transfer meshes
- Decisions & sides: `256 / 256` decision vectors, `144 / 144` side-story matrix (`24 × 6`), `8 / 8` cert combos + `10` tickets/duplicate, `R01–R09` order-independent, `12 / 12` bench marks, people routines & 4 follower orders
- Departures & ending: `3 / 3` independent Second Bell cable loads, hinged board (3 leaves / 48 holes / 4 groups / 3 clips), `3,600 / 3,600` closing scene ticks at 60 Hz, `6 / 6` branch × tap combos with separate albums surviving M38 return
- Audio: `1,461 / 1,461` takes accounted (`650` used, `804` variant, `7` alt music held), **`0` LUFS violations** (`-18 ± 2 LUFS`), **`0` true-peak violations** (`≤ -1.0 dBTP`), exact `6.000 s` M22 edit delta, `24 / 24` FFmpeg speaker samples, `dry`/`telephone`/`radio`/`pa` chains, `45` unmatched labels classified

### P2 · Build, Core Suites, Coverage & Field QA
| Suite / Check | Target | Measured | Result |
|---|---|---|---|
| `npm ci` | Exit 0 | 3 packages installed cleanly | PASS |
| `bash build.sh` | Exit 0, all `pkg/` artifacts | Exit 0 (`pkg/` `684M`, GLB fallback staged) | PASS |
| `cargo test --locked -p second-bell` | 100% pass (0 failed) | **`232 / 232` passed** across 39 suites | PASS |
| `npm test` | 100% pass (0 failed) | **`124 / 124` passed** + Phase 03/04 + ledger OK | PASS |
| `node qa/campaign-coverage.mjs` | 160 beats, 24 jobs, 2,400 min | `{ beats: 160, jobs: 24, mapped: 513, review: 325 }` | PASS |
| `node qa/campaign-integration.mjs` | 10 boss rigs, 46 waves, 8 directors | PASS (46 waves, 8 directors, 10/10 boss rigs/clips) | PASS |
| 6 Field QA suites | `6 / 6` pass | `phase1`, `rail-port`, `phase4-5`, `phase6-7`, `phase8-9`, `phase10` all PASS | PASS |
| `cargo fmt --all -- --check` | Informational | Minor pre-existing wrap diffs in `src/browser.rs` & `src/phase10/mod.rs` (no P2 Rust edits) | NOTE |

---

## Packaged Electron Verification (`qa/p2-electron-verify.cjs`)

- Staged via `bash stage-desktop.sh /tmp/second-bell-desktop-stage` (**`748M`**, `1,461` OGG files, `176` district GLBs).
- Launched in **Electron `v39.2.7`** (`contextIsolation: true`, `sandbox: true`, `nodeIntegration: false`) over `karst://valley/index.html`:
  - Served assets: **`95`** · Missing assets (404): **`0`**
  - Console errors: **`0`** · Uncaught page errors: **`0`**
  - Staged audio archive: voice `vo_m01_booth_0_12_lev_153_2.ogg` **`200` (`31,459 B`)**, effect `booth_air.ogg` **`200` (`155,034 B`)**
  - Title screen, `Start Game`, live field init (`"I1 · West Road clinic · 16 m · 19 m ASL · 0°"`), pause menu (`KeyP`), `#a11y-panel` (enlarged captions, reduced motion, mute, remap), save/reload roundtrip: **ALL PASS**
  - All 3 departure branches inside Electron: `TheList` (`72`), `TheSwap` (`72`), `SecondBell` (`72`): **ALL PASS**
  - Evidence screenshots: `plan/p2-evidence/electron-title.png`, `plan/p2-evidence/electron-field.png`

---

## Windows Installer Build (`installer.sh`)

- Cross-built on Linux with NSIS `v3.09-4` and SHA-256-verified `electron-v39.2.7-win32-x64.zip` (`OK`), **rebuilt after the `staging.js` TDZ fix**:
  - Size: **`614M`**
  - Format: `PE32 executable (GUI) Intel 80386 (stripped to external PDB), for MS Windows, Nullsoft Installer self-extracting archive, 7 sections`
  - SHA-256: **`94f9b449574b7c7ee66873aaee5735a51c635bbd082c8792ca615f214b388651`**
- *Honest note:* Native Windows installation/execution requires a Windows host; the existing LFS pointer `Second-Bell-Setup.exe` in git was intentionally not overwritten in this Linux branch commit.

---

## Chromium Browser Matrix, Save Recovery, Frame Times & Memory (`qa/p2-release-verify.mjs`)

- Total cold-cache HTTP requests: **`707`**
- Missing assets (`≥400` / 404): **`0`** · Failed requests: **`0`**
- Console errors: **`0`** · Uncaught page errors: **`0`**
- **Accessibility & Input**:
  - Enlarged captions: `15 px → 20.25 px` (**`1.35×`**)
  - Reduced motion: `body.reduced-motion` applied cleanly
  - Muted audio: `'Muted'`, subtitles remain visible independently
  - Remapped input: `mute` remapped `KeyM → KeyK`; old `KeyM` blocked, new `KeyK` toggled `'Sound on'`
  - Save recovery: corrupt checkpoint fallback to previous save **PASS**
- **3-Choice × Input Matrix (`9 / 9 PASS`)**:
  - `TheList`, `TheSwap`, `SecondBell` × `keyboard`, `mouse`, `remapped`: all `72` unique people, `albumPersisted: true`, `m38Recovered: true`
- **Frame Times** (`179` rAF samples on **CPU-only SwiftShader**):
  - `p50 = 33.3 ms` · `p95 = 50.0 ms` · `p99 = 50.1 ms` · `max = 183.4 ms`
  - *Honest verdict:* exceeds proposed `p95 ≤ 16.7 ms` target on CPU software WebGL (`SwiftShader`). Dedicated GPU profiling on target desktop hardware remains open before retail 60 fps sign-off.
- **Memory Curve** (3 identical district-travel loops: `I1 → E2 → A1 → L2 → I1`):
  - Baseline: **`133.61 MB`**
  - Loop 1: **`120.50 MB`**
  - Loop 2: **`120.52 MB`**
  - Loop 3: **`120.52 MB`**
  - Delta: **`-13.09 MB`** — **zero sustained memory growth**
- Evidence screenshots & raw JSON: `plan/p2-evidence/browser-initial.png`, `plan/p2-evidence/browser-a11y-dialog.png`, `plan/p2-evidence/browser-overview-large-captions.png`, `plan/p2-evidence/browser-metrics.json`, `plan/p2-evidence/electron-metrics.json`

---

## Remaining Retail Sign-Off Items (Outside Automated Linux Devbox Scope)

1. Dedicated desktop GPU profiling to verify `p95 ≤ 16.7 ms` (60 fps) outside software `SwiftShader`.
2. Native Windows install, audio output, and uninstall check on the rebuilt `Second-Bell-Setup.exe`.
3. Subjective human audition of the 7 held alternative music tracks and final mix on headphones/speakers.
4. Full human playtest pacing check (vs scripted 2,400 main + 840 optional minutes).
5. Optional `cargo fmt` cleanup of the two minor pre-existing wrap diffs in `src/browser.rs` and `src/phase10/mod.rs`.
