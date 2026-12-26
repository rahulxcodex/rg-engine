# QA Audit Log — Phase 1 Upgraded Weapons (`blender/phase1-weapons-art`)

**Auditor:** Independent fresh-context 3D QA Auditor (read-only audit; no files modified)  
**Branch:** `blender/phase1-weapons-art`  
**Blender:** `4.0.2`  
**Overall Verdict:** **0 / 5 PASS, 5 / 5 WEAK** — All 5 assets pass all 4 automated validators with 0 errors and 0 warnings, but **none** meet the visual quality gate (every visual score ≥ 4).

---

## 1. Documented Triangle-Budget Conflict

There is an active spec conflict between two documents/scripts in this repository:
- **Prompt / Audit Checklist target:** **40,000–80,000 tris** per firearm (`games/zombie-survival/blender/docs/AUDIT_CHECKLIST.md`; `games/zombie-survival/blender/scripts/phase1_aaa_weapons.py` comments state 40k–48k LOD0 master tier).
- **Equipment Atlas FP target:** **18,000–32,000 tris** per first-person weapon (`games/zombie-survival/blender/scripts/phase1_rainline_benchmark.py:598`).

Actual LOD0 triangle counts fall short of the 40k–80k prompt target on all 5 assets, and 3 of 5 also fall below the 18k–32k Atlas FP target:
- `ic61_tram_clerk_t6`: **24,308 tris** (inside 18k–32k Atlas FP; **below** 40k–80k)
- `ic63_kiln_bell_k4`: **18,544 tris** (barely inside 18k–32k Atlas FP; **well below** 40k–80k)
- `ic64_snowglass_s3`: **10,904 tris** (**below both** 18k–32k and 40k–80k)
- `ic65_ferryman_f2`: **10,560 tris** (**below both** 18k–32k and 40k–80k)
- `resonance_ceramic_reader`: **1,640 tris** (small 5.5 × 0.8 × 3.3 cm handheld prop/device, not a firearm)

---

## 2. Automated Validator Results

All 4 validators were run independently against the `.blend` masters and `.glb` exports under `games/zombie-survival/blender/{masters,exports}/second_bell_phase1/`:
- `validate_mesh.py -- --allow-open-edges`
- `validate_textures.py`
- `validate_rig.py -- --require-clips draw,idle,aim_in,aim_out,fire,last_round,empty_press,reload_partial,reload_empty,interrupt,sprint,lower,inspect`
- `validate_export.py -- <glb> --expected-prefix <asset_id>_`

| Asset ID | Mesh (`--allow-open-edges`) | Textures | Rig (13 req. clips) | Export (GLB) | GLB Size | LOD0 Tris | Mats / Imgs | MP4 Previews |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `ic61_tram_clerk_t6` | PASS (4 meshes, 0 err) | PASS (7/7 img, 0 warn/err) | PASS (1 arm, 13 act, 0 warn/err) | PASS (0 err) | 34,166.9 KB | 24,308 | 7 / 21 | Yes (3 MP4s) |
| `ic63_kiln_bell_k4` | PASS (4 meshes, 0 err) | PASS (7/7 img, 0 warn/err) | PASS (1 arm, 13 act, 0 warn/err) | PASS (0 err) | 33,945.3 KB | 18,544 | 7 / 21 | None |
| `ic64_snowglass_s3` | PASS (4 meshes, 0 err) | PASS (7/7 img, 0 warn/err) | PASS (1 arm, 13 act, 0 warn/err) | PASS (0 err) | 34,221.1 KB | 10,904 | 7 / 21 | None |
| `ic65_ferryman_f2` | PASS (4 meshes, 0 err) | PASS (7/7 img, 0 warn/err) | PASS (1 arm, 13 act, 0 warn/err) | PASS (0 err) | 33,661.5 KB | 10,560 | 7 / 21 | None |
| `resonance_ceramic_reader` | PASS (4 meshes, 0 err) | PASS (4/4 img, 0 warn/err) | PASS (1 arm, 13 act, 0 warn/err) | PASS (0 err) | 18,549.4 KB | 1,640 | 4 / 12 | None |

*Note: Only `ic61_tram_clerk_t6` has rendered MP4 videos (`anim_fire.mp4` 33 KB, `anim_reload_empty.mp4` 99 KB, `anim_inspect.mp4` 101 KB). The other 4 audited assets have `"videos": {}` in their `*_aaa_report.json` manifests.*

---

## 3. Visual & Motion QA Scores (1–5)

Renders inspected via `view_file`: `three_quarter.png`, `side.png`, and `closeup.png` for all 5 assets (plus `front.png` for `resonance_ceramic_reader`).  
**Pass rule:** PASS only if all 4 scripts pass **AND** every visual score ≥ 4.

| Asset ID | Shape | Detail | Materials | Lighting | Motion | Verdict |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| `ic61_tram_clerk_t6` | 2 | 3 | 2 | 3 | 3 | **WEAK** |
| `ic63_kiln_bell_k4` | 2 | 2 | 2 | 3 | 2 | **WEAK** |
| `ic64_snowglass_s3` | 1 | 2 | 2 | 3 | 2 | **WEAK** |
| `ic65_ferryman_f2` | 2 | 2 | 2 | 3 | 2 | **WEAK** |
| `resonance_ceramic_reader` | 1 | 1 | 1 | 1 | 2 | **WEAK** |

---

## 4. Per-Asset Honest Critique

### `ic61_tram_clerk_t6` — **WEAK**
- **Shape (2/5):** Blocky rectangular slab pistol silhouette; square trigger guard, flat brick-like grip, boxy front/rear sight blocks, and overly chunky side-mounted cream ticket-strip housing.
- **Detail (3/5):** Strongest of the 5 (top/bottom rail teeth, slide serrations, slotted brass screw, grip studs, 6 recessed ceramic tiles: 1 orange + 5 blue). Still lacks ergonomic chamfers, ejection port, contoured trigger, and a hollow barrel bore (solid cylinder muzzle tip).
- **Materials (2/5):** Heavy blotchy/velvety procedural noise across steel, brass, ceramic, and rubber makes the weapon read like speckled stone/felt/foam rather than machined gunmetal, glazed ceramic, and crisp rubber.
- **Lighting (3/5):** Flat overcast studio HDRI with low contrast and weak specular separation between metal and non-metal surfaces.
- **Motion (3/5):** All 13 clips pass `validate_rig.py` and 3 MP4 previews exist (`anim_fire.mp4`, `anim_reload_empty.mp4`, `anim_inspect.mp4`). Video playback was not inspected frame-by-frame in this image audit, so capped conservatively pending playback QA.

### `ic63_kiln_bell_k4` — **WEAK**
- **Shape (2/5):** Very boxy brick-like receiver, flat rectangular stock bar with rectangular buttpad, straight tilted slab grip, and solid capped cylinder barrel.
- **Detail (2/5):** Has brass rivet row, 4 top cream blocks, 4 side mag squares, nameplate with 3 dashes, barrel ribs, and buttpad teeth, but lacks trigger, trigger guard, charging handle, sights, and hollow muzzle bore.
- **Materials (2/5):** Same sponge/felt-like blotchy noise across all surfaces; orange receiver reads like fuzzy sandstone or carpet rather than kiln steel or glazed ceramic-enamel.
- **Lighting (3/5):** Neutral flat overcast HDRI with weak key/rim separation and muted metallic sheen.
- **Motion (2/5):** All 13 clips pass `validate_rig.py`, but **no MP4 videos exist**.

### `ic64_snowglass_s3` — **WEAK**
- **Shape (1/5):** Primitive gray-box kitbash of sharp-edged rectangular bars and a thin cylinder barrel; solid-looking boxy optic cube, flat rectangular stock with green blocks, and stick grip.
- **Detail (2/5):** Basic handguard vent slots, 4 brass rivets, and small cream/brass side plates. Missing trigger, trigger guard, bolt handle, magazine/feed port, hollow muzzle/device, cheek rest shaping, and optic lens cavity. Below both triangle budgets (10,904 tris).
- **Materials (2/5):** Speckled low-specularity noise pattern across receiver, barrel, grip, and green blocks; weak differentiation between painted metal, glass, polymer, and felt.
- **Lighting (3/5):** Flat overcast lighting; weak contrast and muted highlights.
- **Motion (2/5):** All 13 clips pass `validate_rig.py`, but **no MP4 videos exist**.

### `ic65_ferryman_f2` — **WEAK**
- **Shape (2/5):** Two parallel ochre cylinders attached to a blunt rectangular receiver box, angled slab grip, and a blue cylinder tacked onto the back of the grip. Missing trigger, trigger guard, hammers, break-action lever, stock/forend, and sights.
- **Detail (2/5):** Only two cream barrel bands, two slotted brass screws, two small cream top squares, and a flat bottom plate. Barrels are solid capped cylinders (no bores). Below both triangle budgets (10,560 tris).
- **Materials (2/5):** Same blotchy sandstone/felt noise on barrels and receiver with weak PBR roughness/metallic contrast.
- **Lighting (3/5):** Flat overcast HDRI; silhouette is legible, highlights on brass/steel are weak.
- **Motion (2/5):** All 13 clips pass `validate_rig.py`, but **no MP4 videos exist**.

### `resonance_ceramic_reader` — **WEAK**
- **Shape (1/5):** Very simple chamfered slab with a raised diagonal block and cream inset face (1,640 tris).
- **Detail (1/5):** Nearly unreadable in renders; `front.png` shows only a stark black silhouette with 3 tiny bumps. No visible screen markings, dial, or fine mechanical fasteners.
- **Materials (1/5):** Crushed pitch-black ceramic face with zero visible surface detail or specular response against noisy matte cream backing.
- **Lighting (1/5):** **Render camera/framing defect:** `side.png` and `closeup.png` are **completely blank** (sky/background only — camera misses the asset entirely), and `three_quarter.png` / `front.png` crush the dark face into pure black.
- **Motion (2/5):** All 13 clips pass `validate_rig.py`, but **no MP4 videos exist**.

---

## 5. Priority Recommendations Before Re-Audit

1. **Resolve the budget spec:** Officially align `AUDIT_CHECKLIST.md`, `phase1_aaa_weapons.py`, and `phase1_rainline_benchmark.py` on one authoritative LOD0 triangle target (18k–32k FP vs. 40k–80k).
2. **Fix `resonance_ceramic_reader` render cameras & dark ceramic albedo/lighting:** Reframe `side.png` and `closeup.png` to target the asset bounds, and lift dark ceramic value/roughness so it doesn't crush to pure black.
3. **Replace primitive box silhouettes:** Add proper sculpted/beveled receivers, triggers + trigger guards, hollow barrel bores, optics apertures, sights, ejection ports, and charging/break-action hardware (especially `ic64_snowglass_s3`, `ic65_ferryman_f2`, and `ic63_kiln_bell_k4`).
4. **Fix PBR material maps:** Tone down blotchy low-frequency noise/velvet look in `blender/textures/second_bell_phase1/*`; add crisp directional brushed steel, clearcoat/low-roughness glazed ceramic, sharp metallic specular highlights on brass, and cleaner roughness contrast.
5. **Render MP4 motion previews** (`anim_fire.mp4`, `anim_reload_empty.mp4`, `anim_inspect.mp4`) for `ic63`, `ic64`, `ic65`, and `resonance_ceramic_reader`.
6. **Check GLB texture bloat:** At ~34 MB per weapon for 7 materials / 21 images (18.5 MB for the tiny 1,640-tri reader), compress or downscale texture maps for runtime web/WebGPU delivery.
