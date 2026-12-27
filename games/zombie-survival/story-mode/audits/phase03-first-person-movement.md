# Phase 03 — First-Person Movement Audit & Remediation Report

- **Plan:** `Second-Bell-AAA-9-Quality-Plan.md` · Phase 03 (`031`–`042`)
- **Audited commit:** `f37dd12` (PR #30, merged at `21603e7`)
- **Status:** Remediated & re-verified automatically (`UNVERIFIED` pending human review, reference GPU benchmarks, and full Three.js rig/IK animation hookups)

---

## 1. Audit Verdict on Prior Delivery (`f37dd12`)

The initial Phase 03 PR **did not meet 9/10 production quality** for the following concrete reasons:

1. **Zero live integration:** `src/systems/movement_p03.rs` and `movement-p03.js` were completely orphaned — zero imports or calls from `valley.js`, `valley-render.js`, `encounter.js`, `room.js`, or `browser.rs`.
2. **Real bugs & fake/hardcoded stubs:**
   - **`031` Locomotion:** Ignored `strafe_scale` and `backward_scale` (dead config fields) and had no `NaN`/`inf`/negative-speed guards.
   - **`032` Camera:** Breath offset leaked when `bob_enabled = false`, no `aim_drift_px` check, no reduced-motion hook in `valley-render.js`.
   - **`033` Hands:** `solve_offhand_grip` was a scalar `raw_error_m.abs().min(max_sep)` clamp with no 3D vector/socket math.
   - **`034` Full body:** `compute_full_body_visibility` ignored both `_pitch_rad` and `_crouched` and returned a hardcoded struct.
   - **`035` Jumping:** Semi-implicit Euler integration lost ~5.5% apex (`0.765 m` vs analytic `0.810 m`); no multi-FPS accumulator parity test (30/60/120 Hz); no `valley.js` integration.
   - **`036` Crouch & crawl:** Clamped `capsule_height_m` to `ceiling_clearance_m` **without clamping `eye_height_m`**, allowing the camera to poke through low ceilings.
   - **`037` Vaulting:** Bare boolean helper with no vault arc state machine, cancel support, or `NaN` guards.
   - **`038` Climbing:** Hardcoded `contact_error_m = 0.015`, ignored `rung_spacing_m`, and **overflowed past `top_y_m`** when `has_top_exit = false` with no `detach()`.
   - **`039` Stamina:** Divided regen by `burden_factor` (`0.5` doubled regen above base rate!), had no `Tuning.csv` 360-tick profile, and was unwired from `valley.js`.
   - **`040` Foot placement:** Hardcoded `max_stance_slide_m = 0.018` with no stance-lock slide measurement.
   - **`041` Object use:** Hardcoded `hand_miss_m = 0.012` with no cancel/interrupt support.
   - **`042` Injury feedback:** Pure lookup table with no HP mapping and no `valley.js` hook.
3. **Incomplete QA & missing ledger:** `qa/phase03_verify.mjs` skipped items `038`, `040`, and `041`; `tests/movement_p03.rs` bundled multiple items into trivial single-case tests; `qa/ledger.json` had **zero** Phase 03 entries.

---

## 2. Fixes & Live Integration Applied

- **Fixed [`src/systems/movement_p03.rs`](../src/systems/movement_p03.rs)** (`#![forbid(unsafe_code)]`):
  - `031`: Applied `strafe_scale` and `backward_scale` while keeping **0.000%** forward-diagonal parity; added `NaN`/`inf`/negative guards and `LocomotionConfig::tuning_csv()` (`4.7 / 7.8 / 2.75 m/s`).
  - `032`: Added `CameraRigConfig::reduced_motion()` and `aim_drift_px()`.
  - `033`: Implemented real 3D `solve_offhand_grip_vec()` across all 6 `HandAction` variants.
  - `034`: Implemented pitch/crouch-driven `pelvis_y_m`, `torso_pitch_rad`, `near_clip_safe`, and FP head mask.
  - `035`: Switched to trapezoidal integration (exact **0.810 m** apex) with coyote ticks, ledge-walkoff handling, and `FixedTickAccumulator` for 30/60/120 FPS parity.
  - `036`: Strictly clamped **both** `capsule_height_m` and `eye_height_m` (`<= clearance - 0.10 m`).
  - `037`: Added `VaultState` arc interpolation machine (`try_start`/`tick`/`cancel`) and `NaN`-safe probe validation.
  - `038`: Added rung-snapped contact error, `mount()`/`detach()`, and strict `top_y_m` clamping.
  - `039`: Clamped regen burden `>= 1.0`, added `StaminaConfig::tuning_csv()` (360-tick baseline).
  - `040`: Implemented `FootContact` locked-stance displacement solver (`<= 0.03 m`).
  - `041`: Implemented 3D hand-to-handle miss measurement and `cancel_object_use()` preserving single-commit semantics.
  - `042`: Added `severity_from_hp()` clearing cleanly to `1.0 / 0.0` at full health.
- **Upgraded [`movement-p03.js`](../movement-p03.js)** to 100% parity with Rust.
- **Wired live into the game:**
  - [`valley.js`](../valley.js): live `stepStamina` (with stationary regen), `computeInjuryFeedback(severityFromHp(...))`, `KeyC` crouch toggle with smooth stationary `stepPosture` blend, and `KeyJ` jump via `stepJump` (leaving `Space` shove/brake untouched).
  - [`valley-render.js`](../valley-render.js): live `sampleCameraOffsets` rig with `?nobob` reduced-motion support.
- **Upgraded tests & ledger:**
  - [`tests/movement_p03.rs`](../tests/movement_p03.rs): 10 focused Rust tests covering all 12 items (`031`–`042`), 30/60/120 FPS jump parity, 30 low passages, 30 vaults, 30 climbs, 10 stamina cycles, 30 object uses.
  - [`qa/phase03_verify.mjs`](../qa/phase03_verify.mjs): verifies **all 12 items (`031`–`042`)**.
  - [`qa/ledger.json`](../qa/ledger.json): added honest records for `031`–`042` validated via `qa/validate_ledger.mjs`.

---

## 3. Honest Remaining Scores & Certification Gaps

Automated simulation, parity, negative/boundary, and live wiring checks pass. Per `Second-Bell-AAA-9-Quality-Plan.md`, items cannot claim `9/10` or `PASS` without unforgeable external evidence:

| Items | Automated Checks | Honest Score | Remaining for 9/10 |
|---|---|---|---|
| `031, 032, 035, 036, 039, 042` | Checks `1–6, 9` PASS (live-wired) | **7 / 10** (`UNVERIFIED`) | Check 7 (Windows 11 RTX 3060 / GTX 1660 Super benchmarks), Check 8 (5-person human review), Check 10 (2nd GPU family) |
| `033, 034, 037, 038, 040, 041` | Checks `1, 3–6` PASS (sim complete) | **5 / 10** (`UNVERIFIED`) | Full Three.js animation-rig/IK hookups (Check 2/9), plus Checks 7, 8, 10 |

- Note: In this VM, `git-lfs`, `wasm-bindgen`, `blender`, and Playwright Chromium are not installed, so live browser WebGL2 replay (`opening.cjs`, `clinic.cjs`, `valley.cjs`) and `art02_ar30_rigged.glb` LFS inspection could not be re-run locally.
