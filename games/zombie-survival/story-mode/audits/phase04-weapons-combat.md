# Phase 04 — Weapons and Combat Audit & Remediation Report

- **Plan:** `Second-Bell-AAA-9-Quality-Plan.md` · Phase 04 (`043`–`057`)
- **Audited commit:** `e549161` (PR #31, merged at `e41272f`)
- **Status:** Remediated & re-verified automatically (`UNVERIFIED` pending LFS GLB inspection, human review, and reference GPU benchmarks)

---

## 1. Audit Verdict on Prior Delivery (`e549161`)

The initial Phase 04 PR **did not meet 9/10 production quality** for the following concrete reasons:

1. **Zero live integration:** `src/systems/combat_p04.rs` and `combat-p04.js` were completely orphaned — zero imports or calls from `encounter.js`, `valley.js`, `valley-render.js`, `weapons.rs`, `gear.rs`, `skills.rs`, or `browser.rs`.
2. **Severe JS omission:** `combat-p04.js` was only 54 lines and **omitted 11 of 15 items** (`043, 044, 046, 047, 049, 050, 051, 052, 053, 054, 055`). `qa/phase04_verify.mjs` only tested 4 items (`045, 048, 056, 057`).
3. **Real bugs & incomplete logic in `combat_p04.rs`:**
   - **`043` Weapon art:** `validate_weapon_art` accepted an **empty** `expected_sockets` map (`Ok(0.0)`) and didn't bridge to `weapons::REQUIRED_WEAPON_SOCKETS`.
   - **`044` Handling:** Allowed instant `Holstered -> Ready` snapping with no obstruction check.
   - **`045` Aiming:** Ignored ballistic gravity drop at zero distance (tautological algebra) and didn't use `Tuning.csv` FOV (`74°` / `48°`).
   - **`046` Recoil:** No seeded burst curve, no horizontal drift, no `AR-30` climb integration, no viewmodel hookup.
   - **`047` Reload (major bug):** Interrupting right after `commit_mag_remove()` **silently emptied the magazine to 0 rounds**, violating `weapons.rs` seat-commit semantics!
   - **`048` Ballistics:** Hardcoded to `+Z` only with no 3D arbitrary direction, material penetration, or ricochet limits.
   - **`049` Muzzle effects:** No duplicate `shot_id` rejection or socket positions.
   - **`050` Impact effects:** Static enum only; no tag normalization, unknown fallback, or deduplication.
   - **`051` Melee:** No geometric swept arc, reach cone, or melee phase tracking.
   - **`052` Hit detection:** Standing cylinder only; ignored target pose (`Crouched`, `Staggered`, `Prone`) and `NaN` inputs.
   - **`053` Damage:** No `NaN`/negative guards, no `Tuning.csv` `plateAbsorb = 0.75` default, and unwired from `encounter.js`.
   - **`054` Attachments:** No `gear::FittingId` bridge and missing from JS.
   - **`055` Switching (bug):** Requesting the active weapon while a swap was pending returned `false` **instead of cancelling the pending swap**; missing from JS.
   - **`056` Explosives:** No once-per-target dedup, fragments, ignition, or `NaN` guards.
   - **`057` Resonance:** Missing `Tuning.csv` timings (`180`-tick delay + `30`-tick interval = `210` ticks to first `+1`, `120`-tick shared lock), unlock gate, and zero-cost rejection.
4. **Missing ledger:** `qa/ledger.json` had **zero** Phase 04 entries.

---

## 2. Fixes & Live Integration Applied

- **Fixed [`src/systems/combat_p04.rs`](../src/systems/combat_p04.rs)** (`#![forbid(unsafe_code)]`):
  - Enforced all 6 `SocketKind` variants + finite check + `validate_named_weapon_sockets()` bridging to `weapons::REQUIRED_WEAPON_SOCKETS`.
  - Routed `Holstered -> Ready` through `Raising` and added muzzle wall obstruction hysteresis.
  - Added ballistic-aware `optic_zero_pitch_ballistic_rad()` & `reticle_impact_error_px_ballistic()` verified against the real **50 m / ~157 m dual-zero** curve (exact at 50 m, high at 100 m, low at 300 m) and `Tuning.csv` FOV/sensitivity constants (`74° / 48° / 0.55`).
  - Added deterministic seeded burst recoil (`apply_seeded_shot`) integrating `weapons::WeaponInstance::vertical_climb_factor`.
  - Fixed `ReloadState::interrupt()` to **restore `previous_mag_rounds`** when cancelled before seat commit and commit cleanly once after seat commit, plus zero-capacity guard.
  - Added arbitrary-3D `sweep_ballistic_to_distance()` and `resolve_surface_penetration()` (glass penetration, grazing steel ricochet, concrete stop).
  - Added `MuzzleEffectEmitter` dedup + socket origins, `lookup_impact_response_tag()` + `ImpactEffectDeduplicator`, `MeleeArc` geometric cone/reach sweep + `MeleePhase`, `classify_hit_zone_for_pose()`, `NaN`-safe `apply_damage()` (`PLATE_ABSORB_FRACTION = 0.75`), `fit_story_fitting()`/`strip_story_fittings()` bridge to `gear.rs`, `WeaponSwitcher` cancel-back fix, `BlastResolver` dedup + fragments + ignition, and full `Tuning.csv` `ResonanceLedger` (`180 + 30 = 210` ticks to first `+1`, unlock & zero-cost rejection).
- **Expanded [`combat-p04.js`](../combat-p04.js)** from 54 lines (4 items) to **full 100% parity across all 15 items (`043`–`057`)**.
- **Wired live into the game:**
  - [`encounter.js`](../encounter.js): `WeakMap` transient muzzle emitter (dry fire emits `null`, real shot emits unique `shotId`), `MeleeSwingTracker.trySweepHit`, `lookupImpactResponse('flesh')`, `classifyHitZone`, and `applyDamage` — preserving exact `restoreEncounter` save schema.
  - [`valley-render.js`](../valley-render.js): live `recoilRig` (triggered only on committed shots) and `handlingRig` driving viewmodel rifle motion.
- **Upgraded tests & ledger:**
  - [`tests/combat_p04.rs`](../tests/combat_p04.rs): 15 focused tests covering all 15 items (`043`–`057`) including real `weapons.rs`/`gear.rs` bridges, 30 rapid transitions, 100 shots/dedup, 50 geometric melee swings, 100 anatomical zone shots, 100 rapid swaps w/ cancel, 10×3 blast matrix, and 210-tick Resonance regen.
  - [`qa/phase04_verify.mjs`](../qa/phase04_verify.mjs): verifies **all 15 items (`043`–`057`) + live `encounter.js` integration**.
  - [`qa/ledger.json`](../qa/ledger.json): added honest records for `043`–`057` validated via `qa/validate_ledger.mjs`.

---

## 3. Honest Remaining Scores & Certification Gaps

| Items | Automated Checks | Honest Score | Remaining for 9/10 |
|---|---|---|---|
| `044–057` | Checks `1–6, 9` PASS (live-wired / engine-bridged) | **7 / 10** (`UNVERIFIED`) | Check 7 (Windows 11 RTX 3060 / GTX 1660 Super benchmarks), Check 8 (5-person human review), Check 10 (2nd GPU family) |
| `043` | Checks `1, 3–6` PASS (sim complete) | **5 / 10** (`UNVERIFIED`) | LFS `art02_ar30_rigged.glb` binary socket inspection (Check 2/9), plus Checks 7, 8, 10 |

- Follow-up live wiring completed on `feat/phase04-live-aiming-ballistics`:
  - **`045` Aiming:** [`valley.js`](../valley.js) tracks transient `p.ads` on right-mouse hold (`contextmenu` suppressed, cleared in `stop()`) and scales mouse sensitivity by `ADS_SENSITIVITY_SCALE` (`0.55`). [`valley-render.js`](../valley-render.js) smoothly blends `camera.fov` between `HIP_FOV_DEG` (`74°`) and `ADS_FOV_DEG` (`48°`), shifts the AR-30 viewmodel toward the ADS anchor, and applies `opticZeroPitchBallisticRad(0.06, 50, 850)`.
  - **`048` Ballistics:** [`encounter.js`](../encounter.js) routes fired shots through `sweepBallisticToDistance` with AR-30 muzzle velocity (`850 m/s`) and 50 m optic zero, exposing transient `lastBallistic` via `getLastCombatEffect()` without changing the `restoreEncounter` save schema.
- Note: In this VM, `git-lfs`, `wasm-bindgen`, `blender`, and Playwright Chromium are not installed, so live browser WebGL2 replay (`opening.cjs`, `clinic.cjs`, `valley.cjs`) and `art02_ar30_rigged.glb` LFS binary inspection remain pending.
