# AAA QA Audit Log — Single Subagent (`aaa_qa_auditor`)

Per the user's requirement, **only 1 subagent** (`aaa_qa_auditor`, conversation ID `67ebc5db99d74d3fff6abb9a2aa6f789`, read-only) was created for the entire session. Every rendered PNG in Phases 1 and 2 was inspected **one by one** directly via `view_file` against a strict near-AAA bar (*The Last of Us Part II*, *Escape from Tarkov*, *Resident Evil 4 Remake*, *Stalker 2*, *Alan Wake 2*).

**Strict Gate Rule:** **PASS** requires every automated validator to pass AND every visual score ≥ 4/5. Otherwise marked **WEAK** with exact reasons.

---

## 1. Phase 1 — Round 1 Audit (Initial CC0 Build)

- **Verdict:** **0/6 PASS, 6/6 WEAK** (`1.0–1.5/5` overall realism).
- **Top defects caught by `aaa_qa_auditor`:**
  1. Floating swatch tray over stretched HDRI domes with no contact shadows.
  2. `moonlit_rain` HDRI looked warm/orange instead of cool blue night.
  3. `brown_photostudio_02` showed a living-room console, houseplant, and triangular ceiling light fixtures.
  4. `Skin_Dry` displayed a diagonal diamond sine-grid artifact.
  5. `caban` fabric read as bright safety-orange plastic.
  6. `art12_tiled_seam_test.png` showed obvious 3×3 repeating cracks, smudges, pale wood patches, and checkerboard seams.

**Fixes applied for Round 2:** Downloaded `clarens_night_01` (cool blue night), `studio_small_09` (clean studio), `asphalt_04`, `clay_plaster`, `concrete_wall_006`, `hessian_230`, `dark_wood`, `brown_mud_03`; grounded all renders on shadow-receiving floor planes with clean backdrops; removed sine-grid artifact from `pores`; pulled cameras tighter.

---

## 2. Phase 1 — Round 2 Audit (Grounded HDRI + Cleaner CC0 Scans)

- **Verdict:** **0/6 PASS, 6/6 WEAK** (huge jump to **3.0–4.0/5** on wide lighting sheets!).

| Image | Shape | Detail | Materials | Lighting | Overall | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `art12_overcast.png` | 3 | 3 | 3 | **4** | 3 | WEAK |
| `art12_cold_dawn.png` | 3 | 3 | 3 | **4** | 3 | WEAK |
| `art12_sodium_dusk.png` | 3 | 3 | 3 | **4** | 3 | WEAK |
| `art12_moonlit_rain.png` | 3 | 3 | 3 | 2 | 2 | WEAK (overexposed ice-rink floor) |
| `art12_closeup_macro.png` | 3 | 2 | 2 | 3 | 2 | WEAK (waxy `Skin_Dry`, glossy brick/wood) |
| `art12_tiled_seam_test.png` | 3 | 2 | 3 | 2 | 2 | WEAK (needs raking light + less banding) |

**Fixes applied for Round 3 (re-rendered & visually verified):**
- Dropped `moonlit_rain` exposure to `-1.25` and sun energy to `1.15` → dark moody survival-horror night over wet asphalt.
- Replaced `pores` sine-band math with pure isotropic random value noise → zero diagonal banding/swirls on `Skin_Dry` and weapon polymers.
- Switched `art12_tiled_seam_test.png` to directional `cold_dawn` raking lighting on a deep neutral backdrop.

---

## 3. Phase 2 — Full 15-Image Audit

- **Verdict:** **0/15 PASS, 15/15 WEAK** (strict AAA bar not yet met).

| Image | Shape | Detail | Materials | Lighting | Overall | Verdict | Key Defect |
| --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| `ar30_hero_3quarter.png` | 3 | 2 | 2 | 2.5 | 2 | WEAK | Glossy receiver; boxy optic; simple tan stock/stripes |
| `ar30_side_profile.png` | 2 | 2 | 2 | 2.5 | 2 | WEAK | Rail gap at barrel nut; thin over-curved mag |
| `ar30_closeup_receiver.png` | 2.5 | 2 | 1.5 | 2.5 | 2 | WEAK | Solid raised M-LOK bumps; flat chrome bolt catch |
| `ar30_first_person_ads.png` | 2 | 2 | 2 | 2 | 1.5 | WEAK | Rear iron sight blocks optic; no reticle graphic |
| `ar30_moonlit_rain.png` | 3 | 2 | 2 | 3 | 2 | WEAK | Missing water droplets/streaks on gun |
| `art01_4_variants_lineup.png` | 1 | 1 | 1 | 2 | 1 | WEAK | Tubular sleeves, sphere-chain puffer, green clips tan |
| `art01_base_closeup.png` | 1 | 1 | 1 | 2 | 1 | WEAK | Floating cuff torus; oversized burlap weave; green photobomb |
| `s8_breacher_hero.png` | 1 | 1 | 1.5 | 2 | 1 | WEAK | Boxy blockout; missing trigger guard, ejection port, sights |
| `p15_sidearm_hero.png` | 1 | 1 | 1 | 2 | 1 | WEAK | Blockout L-frame; floating front sight dot; no trigger guard |
| `service_rifle_hero.png` | 1 | 1 | 1 | 1.5 | 1 | WEAK | Floating scope; twisted stock wrist face; no trigger guard |
| `coil_carbine_hero.png` | 1 | 1 | 1.5 | 2 | 1 | WEAK | Floating copper torus rings on foam slab; no trigger guard |
| `rescue_bow_hero.png` | 1 | 1 | 1 | 2 | 1 | WEAK | Cropped tips; rod clips grip; missing fletching/rest/sight |
| `flare_pistol_hero.png` | 1 | 1 | 1 | 2 | 1 | WEAK | Primitive orange blocks; no trigger guard/hammer/hinge |
| `armory_lineup.png` | 1 | 1 | 1 | 2 | 1 | WEAK | Secondary guns read as blockouts; missing AR-30 for scale |
| `melee_fittings_ammo.png` | 1 | 1 | 1 | 2 | 1 | WEAK | Blocky placeholder fittings, bent-straw pry bar, soap-bar hatchet |

---

## 4. Honest Assessment & Next Steps to Reach Strict AAA PASS

Automated technical gates (**mesh topology, UVs, image-backed PBR textures surviving GLB export, isolated action exports, rigs & required clips, LOD0–3 tiers, collision hull**) are **PASS** on Phase 1, AR-30, and FPS Arms.

However, **visual AAA game quality (`≥ 4/5` across every metric)** requires dedicated high-poly hard-surface modeling, sculpted human hand/forearm anatomy, Substance-style layered edge-wear/grime/engraving PBR texturing, and real 4K bakes — **not** procedural `bmesh` assembly inside headless Python scripts alone. Every next pass should prioritize:
1. Rebuilding/sculpting `AR-30` to true Hero AAA benchmark quality (cut-out M-LOK voids, continuous Picatinny rail, realistic parkerized aluminum with edge wear & markings, detailed holo sight + clear reticle, folded rear sight in ADS).
2. Replacing secondary weapons (`S8`, `P15`, `Service Rifle`, `Coil Carbine`, `Rescue Bow`, `Flare Pistol`), melee tools, fittings, and ammo with full high-poly SubD/boolean models (or customized CC0 scans logged in `LICENCES.md`).
3. Replacing `ART01` procedural tube arms with anatomically sculpted hands/forearms and tailored garment sleeves.
4. Adding real puddle breakup + rain droplets to `moonlit_rain` shots and raking contrast/text labels to `tiled_seam_test`.

---

## 5. Final Re-Audit — Phase 1 (Round 5) & Phase 2 (Upgraded)

### Phase 1 (Round 5) — **4/6 STRICT AAA PASS, 2/6 WEAK**
| Image | Shape | Detail | Materials | Lighting | Overall | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `art12_overcast.png` | **4** | **4** | **4** | **4** | **4** | **PASS** |
| `art12_cold_dawn.png` | **4** | **4** | **4** | **4** | **4** | **PASS** |
| `art12_sodium_dusk.png` | **4** | **4** | **4** | **4.5** | **4** | **PASS** |
| `art12_moonlit_rain.png` | **4** | **4** | **4** | **4** | **4** | **PASS** |
| `art12_closeup_macro.png` | 4 | 4 | 3 | 4 | 3.5 | WEAK (walnut/brick base roughness, forest_floor symmetry) |
| `art12_tiled_seam_test.png` | 3 | 2 | 3 | 2.5 | 2.5 | WEAK (concrete_wall_006 3×3 bands + flat diffuse + no labels) |

### Phase 2 (Upgraded) — **0/14 PASS, 14/14 WEAK** (big bug fixes verified)
- **AR-30:** `2.5/5` overall (continuous rail, matte parkerized shader, folded rear sight, dark PMAG ribs; ADS reticle horseshoe warp fixed immediately after via `optic_lens` `ior=1.01`).
- **FPS Arms:** `1.5/5` overall (clipping fixed, fine `7.5×` weave, dark matte `RainShell`, fitted cuffs, photobomb removed; still needs sculpted anatomical hands/sleeves).
- **Secondary Armory (`S8`, `P15`, `Service Rifle`, `Coil Carbine`, `Rescue Bow`, `Flare Pistol`, melee, fittings, ammo):** `1.5–2/5` overall (trigger guards, side shell saddle, stock wrist hole fix, scope rings, uncropped bow, and solid cams added; post-audit fixes seated Coil Carbine optic flush on rail, seated Flare Pistol hammer into rear frame, and cleared Rescue Bow arrow to `x=+0.036`).

