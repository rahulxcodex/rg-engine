# Phase 1 & Phase 2 (Hands Only) — Asset Progress Checklist

> **Scope:** Master Prompt **Phase 1 (Materials & Lighting)** and **Phase 2 (FPS Arms & Hands ONLY — zero weapons per user plan)**. All changes are strictly under `blender/` (plus Git LFS rules in `.gitattributes`).

## Summary Matrix

| Phase | Asset ID | Master `.blend` | Runtime `.glb` | LOD0 Tris | Materials / Clips | Automated Gate | Sub-Agent Visual QA |
|---|---|---|---|---:|---|---|---|
| Phase 1 | `P1_Materials_And_Lighting` | `blender/masters/phase01_materials/P1_Materials_And_Lighting.blend` | `blender/exports/phase01_materials/P1_Materials_Library.glb` (75.39 MB) | 49,548 | 32 PBR materials / 4 HDRI looks / 63 embedded imgs | **PASS** (`all_pass: true`) | **PASS** (`4.5 / 4.0 / 4.5 / 4.0`) |
| Phase 2 (Hands) | `FPSArms_V1_OliveField` | `blender/masters/phase02_hands/FPSArms_V1_OliveField.blend` | `blender/exports/phase02_hands/FPSArms_V1_OliveField.glb` (25.59 MB) | 14,232 | 39 bones / 8 clips / 4 sockets / LOD0–3 | **PASS** (`all_pass: true`) | **WEAK** (Round 3 art polish noted; tech PASS) |
| Phase 2 (Hands) | `FPSArms_V2_Mechanic` | `blender/masters/phase02_hands/FPSArms_V2_Mechanic.blend` | `blender/exports/phase02_hands/FPSArms_V2_Mechanic.glb` (27.52 MB) | 14,592 | 39 bones / 8 clips / 4 sockets / LOD0–3 | **PASS** (`all_pass: true`) | **WEAK** (Round 3 art polish noted; tech PASS) |
| Phase 2 (Hands) | `FPSArms_V3_Climber` | `blender/masters/phase02_hands/FPSArms_V3_Climber.blend` | `blender/exports/phase02_hands/FPSArms_V3_Climber.glb` (26.06 MB) | 15,256 | 39 bones / 8 clips / 4 sockets / LOD0–3 | **PASS** (`all_pass: true`) | **WEAK** (Round 3 art polish noted; tech PASS) |
| Phase 2 (Hands) | `FPSArms_V4_QuarryLeather` | `blender/masters/phase02_hands/FPSArms_V4_QuarryLeather.blend` | `blender/exports/phase02_hands/FPSArms_V4_QuarryLeather.glb` (14.81 MB) | 12,384 | 39 bones / 8 clips / 4 sockets / LOD0–3 | **PASS** (`all_pass: true`) | **WEAK** (Round 3 art polish noted; tech PASS) |

## Intentionally Excluded (Per User Request)
- All Phase 2 **weapons** (guns, melee, fittings, ammunition, weapon-specific reloads) were **not implemented** because the user will supply a separate weapon set plan.

## Phase 2 Hand Clips (Weapon-Agnostic)
All 4 FPS arms variants include clean NLA tracks verified to animate inside each isolated GLB with zero leaked clips:
`Idle`, `Fist_Brace`, `Shove`, `Grip_Pistol`, `Grip_Rifle`, `Inspect_Hands`, `PickUp_Reach`, `Open_Door`.

## Phase 2 Sockets (Empty Arrows Parented to Bones)
`SOCK_Grip_R`, `SOCK_Support_L`, `SOCK_Item_R`, `SOCK_Watch_L`.
