#!/usr/bin/env python3
"""Bake calibrated PBR tints into packed PNGs for FPSArms V2, V3, V4 so glTF 2.0 exports preserve exact colors/roughness,
re-export isolated GLBs, and re-render contact sheets."""

from __future__ import annotations

import sys
from pathlib import Path

import bpy

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT / "blender" / "pipeline"))
sys.path.insert(0, str(REPO_ROOT / "blender" / "scripts" / "phase02_hands"))

from p12_core import setup_lookdev
from p12_render import make_contact_sheet, render_view
from polish_fps_arms_v1 import calibrate_material_for_gltf, clamp_max_influences

VARIANTS = {
    "V2_Mechanic": {
        "Sleeve": ((0.22, 0.24, 0.26), 1.30, 0.30, 0.62, 1.40, 0.0),      # dark charcoal work shirt
        "Cuff": ((0.30, 0.20, 0.14), 1.30, 0.30, 0.65, 1.35, 0.0),        # worn brown flannel
        "GloveMain": ((0.36, 0.28, 0.20), 1.25, 0.45, 0.44, 1.40, 0.0),   # tan oiled leather
        "GlovePalm": ((0.20, 0.18, 0.17), 1.25, 0.40, 0.50, 1.35, 0.0),   # dark reinforced palm
        "Accent": ((0.62, 0.26, 0.10), 1.20, 0.50, 0.42, 1.20, 0.05),     # rescue orange bumper
    },
    "V3_Climber": {
        "Sleeve": ((0.58, 0.24, 0.10), 1.25, 0.40, 0.48, 1.30, 0.0),      # weathered rescue orange softshell
        "Cuff": ((0.18, 0.19, 0.20), 1.25, 0.35, 0.58, 1.35, 0.0),        # dark storm tab
        "GloveMain": ((0.20, 0.22, 0.24), 1.25, 0.45, 0.44, 1.40, 0.0),   # charcoal belay glove
        "GlovePalm": ((0.18, 0.18, 0.17), 1.20, 0.40, 0.50, 1.35, 0.0),   # suede palm
        "Accent": ((0.26, 0.28, 0.29), 1.30, 0.45, 0.44, 1.25, 0.08),     # dark matte hardware
    },
    "V4_QuarryLeather": {
        "Sleeve": ((0.44, 0.41, 0.35), 1.25, 0.28, 0.66, 1.45, 0.0),      # dirty limestone linen
        "Cuff": ((0.30, 0.20, 0.13), 1.30, 0.42, 0.46, 1.40, 0.0),        # weathered leather gauntlet
        "GloveMain": ((0.28, 0.19, 0.12), 1.30, 0.45, 0.44, 1.45, 0.0),   # dark brown quarry leather
        "GlovePalm": ((0.20, 0.14, 0.09), 1.25, 0.42, 0.48, 1.40, 0.0),   # dark oiled palm
        "Accent": ((0.34, 0.29, 0.22), 1.25, 0.32, 0.62, 1.35, 0.0),      # dirty burlap bandage
    },
}


def process_variant(var: str, mats: dict) -> None:
    blend_path = REPO_ROOT / "blender" / "masters" / "phase02_hands" / f"FPSArms_{var}.blend"
    glb_path = REPO_ROOT / "blender" / "exports" / "phase02_hands" / f"FPSArms_{var}.glb"
    renders_dir = REPO_ROOT / "blender" / "renders" / "phase02_hands" / f"FPSArms_{var}"
    renders_dir.mkdir(parents=True, exist_ok=True)

    bpy.ops.wm.open_mainfile(filepath=str(blend_path))
    scene = bpy.context.scene

    for obj in sorted(bpy.data.objects, key=lambda o: o.name):
        if obj.type == "MESH" and obj.name.startswith(f"FPSArms_{var}"):
            clamp_max_influences(obj, 4)

    for suffix, (col_m, gam, r_m, r_b, n_str, met) in mats.items():
        calibrate_material_for_gltf(
            f"M_{var}_{suffix}",
            albedo_mult=col_m,
            albedo_gamma=gam,
            rough_mult=r_m,
            rough_bias=r_b,
            normal_strength=n_str,
            metallic_val=met,
        )

    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=str(blend_path))

    arm = bpy.data.objects[f"ARM_{var}"]
    lod0 = bpy.data.objects[f"FPSArms_{var}_LOD0"]
    sockets = [o for o in bpy.data.objects if o.name.startswith("SOCK_") and o.parent == arm]
    bpy.ops.object.select_all(action="DESELECT")
    for o in [arm, lod0] + sockets:
        o.hide_viewport = False
        o.select_set(True)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        use_selection=True,
        export_format="GLB",
        export_yup=True,
        export_apply=False,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_skins=True,
        export_animations=True,
        export_nla_strips=True,
        export_animation_mode="NLA_TRACKS",
        export_optimize_animation_size=True,
    )

    setup_lookdev(scene, "cold_dawn")
    for o in bpy.data.objects:
        if o.type == "MESH" and o.name.startswith(f"FPSArms_{var}"):
            o.hide_render = not o.name.endswith("_LOD0")
    scene.frame_set(1)
    render_view(scene, renders_dir / "first_person.png", cam_loc=(0.0, -0.05, 0.08), target=(0.0, 0.42, -0.04), lens=32.0, width=960, height=540, samples=24)
    render_view(scene, renders_dir / "three_quarter.png", cam_loc=(0.48, 0.06, 0.24), target=(0.02, 0.34, -0.05), lens=42.0, width=960, height=540, samples=24)
    render_view(scene, renders_dir / "closeup_hands.png", cam_loc=(0.30, 0.56, 0.14), target=(0.14, 0.44, -0.03), lens=65.0, width=960, height=540, samples=32)
    render_view(scene, renders_dir / "side.png", cam_loc=(0.68, 0.28, 0.02), target=(0.0, 0.28, -0.04), lens=42.0, width=960, height=540, samples=24)
    make_contact_sheet(
        [
            ("FIRST PERSON", renders_dir / "first_person.png"),
            ("THREE QUARTER", renders_dir / "three_quarter.png"),
            ("CLOSEUP HANDS", renders_dir / "closeup_hands.png"),
            ("SIDE PROFILE", renders_dir / "side.png"),
        ],
        renders_dir / "review_sheet.png",
        cols=2,
        tile_w=640,
        tile_h=360,
        title=f"PHASE 2 (HANDS) — {var} (Polished PBR + Clamped Weights)",
    )
    print(f"[DONE] {var}: {glb_path.stat().st_size / (1024*1024):.2f} MB")


def main() -> None:
    for var, mats in VARIANTS.items():
        process_variant(var, mats)


if __name__ == "__main__":
    main()
