# Phase 1 & Phase 2 (Hands Only) Production Report — `rg-engine`

**Branch:** `feat/phase1-materials-phase2-hands` (branched from `main` at `cf02983`)  
**Toolchain:** Blender `4.0.2`, `ffmpeg 6.1.1`, `git-lfs 3.4.1`, `python3-numpy 1.26.4`, `python3-pil 10.2.0`  
**Scope:** Strictly **Phase 1 (Materials & Lighting)** and **Phase 2 (FPS Arms & Hands ONLY — NO weapons)**. Zero game code, web app, or story files touched.  
**Licences & CC0 Provenance:** [PHASE_1_2_LICENCES.md](file:///home/antigravity/rahulxcodex/rg-engine/blender/docs/PHASE_1_2_LICENCES.md) and [p12_cc0_sources.json](file:///home/antigravity/rahulxcodex/rg-engine/blender/manifests/p12_cc0_sources.json)  
**Asset Matrix:** [PHASE_1_2_PROGRESS.md](file:///home/antigravity/rahulxcodex/rg-engine/blender/docs/PHASE_1_2_PROGRESS.md)

---

## 1. Deliverables Produced

### Pipeline & Validation (`blender/pipeline/`)
- `p12_fetch_cc0.py` — Fetches missing CC0 1K PBR sets from ambientCG (`Metal009`, `Leather026`, `Leather030`, `Rubber004`, `Plastic013A`, `Fabric036`, `Fabric061`, `Fabric024`, `Moss002`, `Ground054`) and logs provenance.
- `p12_make_textures.py` — Generates seamless periodic PBR maps (`skin`, `water_normal/roughness`, `rain_glass_normal/roughness`, `puddle_mask`, `plastic_micro`, `foliage_cluster`, `stitch`, and 512px `watch_dial`).
- `p12_core.py` — Shared Blender 4.0.2 lookdev core (4 CC0 HDRI looks with tint/exposure control, glossy firefly clamping, image-backed Principled BSDF factory, isolated GLB exporter).
- `p12_render.py` — Standard review camera, multi-look batch renderer, and `draw.textbbox()` contact-sheet compositor.
- `p12_validators.py` — Reusable `validate_mesh`, `validate_textures`, `validate_rig`, and `validate_export` suite. **`--selftest` PASS** ([p12_validator_selftest.json](file:///home/antigravity/rahulxcodex/rg-engine/blender/manifests/p12_validator_selftest.json)): proved all 4 validators catch deliberately broken assets.

### Phase 1: Materials & Lighting Studio (`141 MB` master + `72 MB` GLB + `17 MB` renders)
- **32 image-backed Principled BSDF PBR materials** across all 17 Master Prompt categories (metal, painted metal, wood, concrete, asphalt, plaster, brick, glass, rubber, plastic, fabric, leather, skin, foliage, soil, mud, water) including **dry, wet, rusty, and damaged variants**.
- **Pole-free subdivided quad-spheres** on **smooth revolved lathe plinth rings** over a **curved studio infinity cyclorama**.
- **6 seamless tiled planes** (`asphalt dry/wet`, `concrete`, `brick`, `wood planks`, `wet mud`) framed completely uncropped with zero visible grid seams.
- **4 distinct CC0 HDRI lighting looks** (`overcast`, `cold_dawn`, `sodium_dusk`, `moonlit_rain`).
- **Validation ([phase01_materials.json](file:///home/antigravity/rahulxcodex/rg-engine/blender/manifests/phase01_materials.json)):** `all_pass: true` — 49,548 LOD0 tris, 63 embedded images, 0 mesh/texture/export issues, clean empty-scene GLB re-import (`glb_reimport_verify.png`).

### Phase 2: FPS Arms & Hands Only — Zero Weapons (`197 MB` masters + `90 MB` GLBs + `33 MB` renders)
- **4 geometrically distinct sleeve & glove variants** (`LOD0`–`LOD3`, 39-bone symmetric rig, 0 unweighted verts, max 4 bone influences, 4 named sockets `SOCK_Grip_R`, `SOCK_Support_L`, `SOCK_Item_R`, `SOCK_Watch_L`, 8 weapon-agnostic hand animations + `inspect_hands.mp4` preview video per variant):
  1. `FPSArms_V1_OliveField` (14,232 tris, 25.59 MB GLB) — Olive ripstop field jacket, ribbed knit cuff, button tab, hard-knuckle polymer domes & finger armor pods.
  2. `FPSArms_V2_Mechanic` (14,592 tris, 27.52 MB GLB) — Charcoal work shirt, folded brown flannel cuff, brass snap, exposed wrist skin, tan/dark mechanic gloves with rescue-orange knuckle bumper pods & pull loop.
  3. `FPSArms_V3_Climber` (15,256 tris, 26.06 MB GLB) — Rescue-orange softshell sleeve with flush taped seams & velcro storm tab, left-wrist field watch (`watch_dial.png` with luminous indices, hands, orange second hand), half-finger belay gloves with exposed distal phalanges & fingernails, right-cuff carabiner loop.
  4. `FPSArms_V4_QuarryLeather` (12,384 tris, 14.81 MB GLB) — Neutral linen work sleeve cinched with helical burlap bandage & steel clip pin, flared leather gauntlet cuff with lacing, raised dorsal stitched tendon welt seams.
- **Validation ([phase02_hands.json](file:///home/antigravity/rahulxcodex/rg-engine/blender/manifests/phase02_hands.json)):** `variants_count: 4`, **`all_pass: true`** — 0 non-manifold edges, 0 duplicate verts, 0 unweighted verts, 8/8 animated clips, 0 leaked clips across all 4 isolated GLBs.

---

## 2. Independent Sub-Agent QA Audit Progression (`asset_qa_auditor`)

### Phase 1 (`P1_Materials_And_Lighting`)
| Round | Verdict | Scores (Shape / Detail / Materials / Lighting) | Key Fixes Applied |
|---|---|---|---|
| Round 1 | FAIL | `3.0 / 2.5 / 2.5 / 2.5` | Fixed weak `sodium_dusk`, overexposed `moonlit_rain` + green horizon strip, UV pole ring, bevel-pinch pedestal ticks, horizon cutoff, cropped tiled planes, pale material overlap, label pill clipping. |
| Round 2 | FAIL | `4.0 / 3.5 / 4.0 / 4.0` | Re-rendered `moonlit_rain` at 64 samples, dynamically framed `Glass_Clear`/`Glass_Rain` (`closeup_glass_pair.png`) and `Water_Rippled` (`closeup_organic_glass_water.png`), widened `tiled_seams` framing (`lens=20`). |
| **Round 3** | **PASS** | **`4.5 / 4.0 / 4.5 / 4.0`** | **Official QA PASS + `all_pass: true`.** |

### Phase 2 Hands (All 4 Variants)
| Round | Tech / Manifest Gate | Visual Art Gate | Key Fixes Applied |
|---|---|---|---|
| Round 1 (early self-check) | Canceled before finish | — | Deepened pale ambientCG material tints (`tint_strength=0.78–0.96`), replaced blocky knuckle bars with sculpted dome pods, added thenar thumb-web mound. |
| Round 2 (sub-agent audit) | FAIL (V3/V4 non-manifold, V1/V2 missing from manifest) | FAIL (`1.5–3.0`) | Fixed **right-thumb bend-axis mirroring bug** (all 4 variants), snapped V3 forearm straps/watch flush, replaced flat watch disks with solid cylinder, joined V3 finger halves seamlessly (`0` non-manifold), fixed V4 dorsal z-fighting and green `fabric_knit` bleed, sealed sleeve caps + `remove_doubles`, regenerated full 4/4 manifest. |
| **Round 3 (sub-agent audit)** | **PASS (4/4 `all_pass: true`)** | **WEAK (`2.0–3.5`)** | All technical, rig, manifold, mirroring, clipping, green-bleed, and watch-dial blockers **verified FIXED**. |

---

## 3. Honest Remaining Gaps (`WEAK` / `NEEDS-ENGINE`)
- **Phase 2 Visual Polish (for a future high-poly sculpting pass):** The QA auditor accurately noted that while all 4 FPS hands variants pass every technical/pipeline gate cleanly with verified distinct silhouettes and fixed animations, upgrading them from procedural lofted sleeves/hands to **strict AAA 4.0+** visual craft would benefit from a sculpted continuous anatomical hand mesh (eliminating slab-palm/pipe-finger joints), directional cloth seam/hem/wear masks, finer skin tendon/vein/hair breakup, and hemmed fingerless glove openings on `V3_Climber`.
- **Phase 1 Minor Notes:** Faint residual grain on the dark `moonlit_rain` cyclorama wall at 64 samples (Ubuntu's apt `blender 4.0.2` omits OpenImageDenoise).
- **Weapons (Excluded):** Intentionally skipped per user request; future weapon set can attach directly to `SOCK_Grip_R` and `SOCK_Support_L`.
- **Engine Integration (`NEEDS-ENGINE`):** Runtime Rust/WebGPU shader tuning, LOD chain switching, and animation blending hookups live outside `blender/`.
