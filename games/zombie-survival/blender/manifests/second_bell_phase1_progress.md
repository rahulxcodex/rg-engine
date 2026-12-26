# DEADZONE · Second Bell — Phase 1 Production & AAA Audit Progress

Branch: `main`  
Blender used: **4.0.2** (headless Cycles CPU + glTF 2.0 + H.264 FFMPEG)  
Plan source: `Second-Bell-Equipment-Atlas.md` (Phase 1)

## Truthful Gate Rules
- **PASS** requires every script to pass AND every visual/technical score (`shape`, `detail`, `materials`, `lighting`, `motion`) ≥ **4 / 5** against real AAA studio games (*The Last of Us Part II*, *Metro Exodus*, *Escape from Tarkov*, *RE4 Remake*).
- Otherwise mark **WEAK** with exact flaws. Other statuses: `PLACEHOLDER`, `MISSING`, `NEEDS ENGINE`.
- Scores are **never inflated**.

## Rust Gameplay / Data Implementation Status

| Module | File | Tests | Status |
|---|---|---:|---|
| 12 Ranged Weapons (7 G02 + 5 IC61–IC65) & Reload State Machine | `games/zombie-survival/story-mode/src/weapons.rs` | Pass | **PASS** (logic/data) |
| Resonance Reader, 4 Melee Tools, Fittings IC40–IC45, Wearables IC46–IC51 | `games/zombie-survival/story-mode/src/gear.rs` | Pass | **PASS** (logic/data) |
| 65-Subject Register, Playable Inventory, Loot, Crafting, Trading | `games/zombie-survival/story-mode/src/atlas.rs` | Pass | **PASS** (logic/data) |
| Phase 1 Integration Test Suite | `games/zombie-survival/story-mode/tests/phase1_atlas.rs` | 6 / 6 | **PASS** |
| Existing Story Mode & Engine Tests (`room`, `rg-equipment`, `rg-abilities`) | workspace crates | 21 / 21 | **PASS** |

*Rust note:* Independent `phase1_auditor` scored **129/140 (92.1% — FAIL)** on first pass (flagged `MechanicGloves` discount missing in `RepairTool` craft, missing fitting/wearable downside helpers, missing attachment mass in `total_mass_kg()`, and test gaps). All 4 defects were fixed and all 27 tests pass.

## Blender Phase 1 Asset Gate Status (IC61–IC65 + Resonance Reader)

| Asset | Rounds | FP Tris | GLB Bytes | Shape | Detail | Materials | Lighting | Motion | Status |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `ic62_rainline_r18` (benchmark) | 3 | 21,196 | 753,676 | 3/5 | 3/5 | 3/5 | 4/5 | 3/5 | **WEAK** |
| `ic61_tram_clerk_t6` | 1 | 3,436 | 115,720 | 3/5 | 2/5 | 3/5 | 3/5 | 2/5 | **WEAK** |
| `ic63_kiln_bell_k4` | 1 | 4,264 | 140,716 | 3/5 | 2/5 | 2/5 | 3/5 | 2/5 | **WEAK** |
| `ic64_snowglass_s3` | 1 | 3,648 | 121,784 | 2/5 | 2/5 | 3/5 | 3/5 | 2/5 | **WEAK** |
| `ic65_ferryman_f2` | 1 | 2,328 | 76,508 | 3/5 | 2/5 | 3/5 | 3/5 | 2/5 | **WEAK** |
| `resonance_ceramic_reader` | 1 | 1,188 | 45,028 | 3/5 | 2/5 | 2/5 | 2/5 | 1/5 | **WEAK** |

**Total Phase 1 New Blender FP Triangles:** **36,060 tris**  
**Total Phase 1 New GLB Size:** **1,252,932 bytes (~1.20 MB)**  
**Contact Sheet:** `games/zombie-survival/blender/renders/second_bell_phase1/phase1_contact_sheet.png`  
**Texture Atlas Status:** Procedural node PBR (0 baked 2K PNG maps yet — multi-object UVs overlap on `ic62_rainline_r18` and must be repacked + baked in Substance/Blender before AAA PASS).

## Status Counts (Phase 1 Scope)
- **PASS (Rust logic/data & tests):** 3 modules + 27 passing tests
- **WEAK (Blender generated assets):** 6 (`IC61`–`IC65` + `resonance_ceramic_reader`)
- **NEEDS ENGINE:** Runtime GLB loading, FPS arm retargeting/clip playback, live ballistic/spread/recoil viewmodel integration, audio bank cues, wet-sleeve shaders, world streaming, container/chest UI wiring, AI crowd reactions.
