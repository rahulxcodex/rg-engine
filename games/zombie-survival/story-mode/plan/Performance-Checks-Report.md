# Second Bell — Performance Checks Verification Report

Verified against [`Second-Bell-Field-Inventory.md`](Second-Bell-Field-Inventory.md) (`## Performance checks`) and [`Second-Bell-Completion.md`](Second-Bell-Completion.md).

## Summary

| Check | Result | Details |
|---|---|---|
| Named cast source rigs & clips (`CAST_*` 9 + `WITNESS_*` 11) | **20 / 20 PASS** | `data/performance_checks_audit.json` (53 shared joints, 5 finger groups, grounded `0.0 cm` drift, height within `±3 cm`, ≥1K tex, 3 clips with real motion deltas) |
| Infected source rigs & clips (`INF01`–`INF10`) | **10 / 10 PASS** | `data/performance_checks_audit.json` (53 shared joints, grounded `0.0 cm` drift, 2K tex, 11 clips with real motion deltas, ≥4 moving channels per clip) |
| Blender 4.0.2 GLB import verification | **30 / 30 PASS** | `BLENDER_30_PASS: {"cast": "20/20", "infected": "10/10"}` — 53 bones, 3 actions (P4) / 11 actions (P5), zero import errors |
| Live binding test suite (`qa/performance-checks.test.mjs`) | **4 / 4 PASS** | Loads all 30 real GLB files; validates `conversation`, `traversal` (`_Walk`), `low_light`, Min Roe lens fallback (`translucent` ↔ `opaque_fallback`), Ana pre/post-admission sit, Inez formal→first-name + prop swaps, Deni low-light copper glint, Nara bowl flip, INF05 3-bone hem, INF09 severed strap swap, INF07 wake sequence, INF04 one-knee drop, INF08 widening shadow, INF10 elbows-before-spring, and ragdoll `collapse()` sleep |
| Headless Chromium WebGL contact sheets (`qa/performance_checks_render.py`) | **20 renders / 0 errors** | `cast_modes_sheet.png` (8 tiles) & `infected_tells_sheet.png` (12 tiles) rendered and visually inspected after fixes |
| Story Mode JS suite (`npm test`) | **138 / 138 PASS** | Includes Phase 03/04 verifications and ledger validation OK |

## Visual Inspection Fixes Caught & Resolved

1. **Prop socket alignment under non-unit armature scale (`1.08–1.22×`) & bone roll**: Initial WebGL renders showed props floating outside ears/waists/wrists because `bone.add()` applied offsets in Blender bone-local space. Switched both `performance-cast.js` and `performance-infected.js` to compute exact **model-space** coordinates relative to the bone's world position and attach via **`bone.attach()`**.
2. **SkinnedMesh cloning in render harness**: Replaced `raw.clone(true)` with `SkeletonUtils.clone(raw)` in `qa/performance_checks_render.py` and zeroed `*_Rig` lineup X/Z offsets so all 10 infected rigs animate and render centered.
3. **Mirrored leg bone flexion (Ana seated & Brute one-knee drop)**: Initial renders showed `thigh_l`/`thigh_r` rotating sideways from Blender's mirrored bone roll. Added model-space axis quaternion rotation (`rotateBoneModelAxis` / `rotateModelAxis`) and world-Y pelvis shifting so Ana sits cleanly with boots planted and Brute drops cleanly onto one knee.

## Files Added / Updated

- **New**: `performance-cast.js`, `performance-infected.js`, `qa/audit_performance_checks.py`, `qa/performance-checks.test.mjs`, `qa/performance_checks_render.py`, `data/performance_checks_audit.json`, `plan/Performance-Checks-Checklist.md`, `plan/Performance-Checks-Report.md`
- **Updated**: `district-cast.js` (added `CAST_Lev_Orra`, `_Walk`/`_Idle`/`_Talk_Gesture` blending, live perf binding & disposal), `body-p05.js` (auto-binding & live infected performance updates + `updateMatrixWorld(true)` before foot-plant read), `valley-render.js` (passing `castEnv`), `plan/Second-Bell-Field-Inventory.md` (30/30 checked)

## Transparent Environment & Follow-Up Notes

- **`.blend` master file version**: Both `blender/masters/phase04/P4_WestRoad_Cast.blend` (42 MB) and `blender/masters/p5_infected_10_master.blend` (201 MB) are materialized via Git LFS and use zstd-compressed Blender 5.0 header (`BLENDER17-01v050`). Ubuntu 24.04's packaged Blender `4.0.2` verified all 30 exported GLBs directly, while opening the `.blend` masters for re-export requires Blender 5.0+.
- **Pre-existing `qa/stride_p05.mjs` note**: Commit `58e205bc` intentionally added a `0.115 m` anti-stretch ankle clamp in `body-p05.js`. Additionally, `qa/stride_p05.mjs` does not apply `m.rotation.y = Math.PI - w.yaw` (unlike `staging.js`), so the pre-existing `worst <= 0.05` assertion reports `1.23–1.40 m` drift when run backward. Full root-motion / stride retargeting should be handled separately in a Blender 5.0 clip pass.
- **Pre-existing `tests/districts_ab.rs` LFS note**: `fleet_equipment_readiness_and_json_layout_export` requires unrelated `blender/exports/phase12_ab_assets/vehicles_wildlife/*.glb` LFS assets not touched by this task.
