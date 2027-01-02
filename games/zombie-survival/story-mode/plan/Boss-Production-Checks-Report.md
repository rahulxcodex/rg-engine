# Second Bell — Boss Production Checks Verification Report

Verified against [`Second-Bell-Field-Inventory.md`](Second-Bell-Field-Inventory.md) (`## Boss production checks`) and [`07-Infected-and-bosses.md`](master/07-Infected-and-bosses.md).

## Summary

| Check | Result | Details |
|---|---|---|
| Real P5 boss GLB source audit (`B01`–`B10`) | **10 / 10 PASS** | `data/boss_production_audit.json` (22–34 MB real GLBs; 53 bones / 15 clips on single humanoids, 4 bones / 4 clips on B05 trio & B07 duo, 3 bones / 4 clips on B08 gantry; real keyframe motion deltas verified) |
| Headless Blender 4.0.2 GLB import verification | **10 / 10 PASS** | `BLENDER_10_BOSS_PASS: 10/10` — 88k–140k triangles per boss, zero import errors |
| B03 matching cane tap audio (`wood` vs `tile`) | **PASS** | `cane_tap_wood.ogg` (`7,154 bytes`, spectral centroid `523.8 Hz`) & `cane_tap_tile.ogg` (`6,192 bytes`, spectral centroid `2007.1 Hz`) — 48 kHz mono Ogg Vorbis sharing the exact same brass-ferrule cane transient |
| Live boss binding & field suite (`qa/boss-production-checks.test.mjs`) | **4 / 4 PASS** | Loads all 10 real GLBs; validates every required part, phase transition (1→2→3), 3-fail checkpoint recovery (kit/cache preserved + tell diagram + slower telegraphs), non-damage containment/evasion resolution, B03 audio, and clean `dispose()` |
| Headless Chromium WebGL contact sheets (`qa/boss_production_render.py`) | **20 frames / 0 errors** | `boss_sheet_1.png` (B01, B10, B02, B03, B09) & `boss_sheet_2.png` (B04, B05, B06, B07, B08 + B08 high-walkway sightline) rendered and visually inspected across multiple fix passes |
| Story Mode JS suite (`npm test`) | **142 / 142 PASS** | Includes Phase 03/04 verifications and ledger validation OK |

## Visual Inspection Fixes Caught & Resolved

1. **Skinned GLB `Box3` sink artifact & grounding**: Initial renders sank bosses mid-thigh (and B09 completely underground) because `Box3().setFromObject()` included negative bind-pose bounds from Blender exports. Switched to direct floor grounding at `y = 0` after binding and removed B09's negative `-0.32` sink offset.
2. **Double-scaled prop offsets in `attachModelSpace()`**: Converted bone anchor coordinates via `model.worldToLocal(anchorWorld)` instead of mixing world deltas under non-unit model scale, eliminating floating visors/collars/gloves.
3. **B01 hand assignment & cap visor**: Swapped `hinged_lantern` → `hand_r` (matching the real GLB lantern mesh) and `punch_jaw` → `hand_l`, and seated `torn_cap_visor` directly against `BOSS_B01_Conductor_Cap`.
4. **B05 & B07 multi-body centering**: Re-centered B05's off-center swimmer rig (`+2.30` X) so all three real swimmers (`base`, `base001`, `base002`) sit framed together with teal/crimson/ochre striped caps, lane bibs `1–3`, ripples, and dropping lane ropes. Centered B07's unequal coats (`coat_long_l` at `-0.53, 0.02`; `coat_short_r` at `+0.52, -0.19`) directly over both real worker bodies (`base002`, `base003`) with the deforming safety line and V-pin capture hook.
5. **B08 dial needle pivot & camera**: Lowered `gauge_needle` pivot from `y = 2.35` down onto the exact `BOSS_B08_GaugeDial_LOD0` center (`y = 1.44, z = 0.88`) and framed the `high_path` shot to show the split horn mouth, alternating white bars, dial, feed plug, shutters, tension chain, and 12 instanced crowd silhouettes together.
6. **Silhouette polish (B02, B03, B04, B06, B10)**: Refined B02 collar/skirt to hug her waist/neck cleanly; seated B03 ticket-white gloves & ferrule cane tip flush on `hand_r` (preventing drift during rotated clips); opened the front of B04's chalk hood so his face remains readable; tucked B06's 6 charred leather skirt plates & boosted telegraph floor glow; replaced B10's barrel cylinder with a tailored open-shoulder wax-dripped front smock and coaxial vermilion sleeve.

## Files Added / Updated

- **New**: `performance-bosses.js`, `qa/audit_boss_production_checks.py`, `qa/generate_b03_cane_audio.py`, `qa/boss-production-checks.test.mjs`, `qa/boss_production_render.py`, `data/boss_production_audit.json`, `assets/audio/second-bell/staging/cane_tap_wood.ogg`, `assets/audio/second-bell/staging/cane_tap_tile.ogg`, `plan/Boss-Production-Checks-Checklist.md`, `plan/Boss-Production-Checks-Report.md`
- **Updated**: `rail-port-stage.js` (live binding & disposal for B01–B10), `boss-encounters.js` (B03 `audioTellAlt: 'cane_tap_tile'`), `plan/Second-Bell-Field-Inventory.md` (10/10 bosses checked)

## Transparent Environment Notes

- **`.blend` master file version**: `blender/masters/p5_bosses_10_master.blend` (267 MB) is materialized via Git LFS and carries a zstd-compressed Blender 5.0 header (`BLENDER17-01v050`). Ubuntu 24.04's packaged Blender `4.0.2` verified all 10 exported GLBs directly, while opening the `.blend` master for re-export requires Blender 5.0+.
