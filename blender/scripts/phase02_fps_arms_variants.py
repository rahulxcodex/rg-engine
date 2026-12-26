"""Phase 2 (ART01) — Upgraded Shared FPS Arms & 4 Geometrically Distinct Sleeve/Glove Variants.

Fixes every Round 1 QA defect:
- Realistic fine fabric weave UV scale (7.5x, zero giant rope mesh)
- Properly proportioned human-scale hands (1.28x larger palms/digits)
- Fitted integrated cuffs (NO floating torus donuts!)
- Smooth overlapping cylindrical quilted jacket baffles (NO snowman sphere chain!)
- Waterproof dark matte rain-shell fabric (NO rusted green metal!)
- Wide non-overlapping X spacing (ZERO clipping between variants!)
- Clean isolated base close-up (ZERO photobombing adjacent variant!).
"""

from __future__ import annotations

import math
import sys
from pathlib import Path
from typing import List, Sequence, Tuple

import bmesh
import bpy
from mathutils import Vector

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from blender.pipeline.pbr_materials_cc0 import get_cc0_material
from blender.pipeline.render_review import render_hdri_view
from blender.pipeline.scene_utils import (
    EXPORTS_DIR,
    MASTERS_DIR,
    RENDERS_DIR,
    bind_rigid_to_bone,
    bm_add_beveled_box,
    bm_add_cylinder,
    bm_add_sphere,
    bm_add_tube_points,
    clear_scene,
    collection_stats,
    create_armature,
    finalize_bmesh,
    get_or_create_collection,
    save_blend,
    set_pose_action_keys,
    write_manifest,
)
from blender.pipeline.studio_lookdev import compute_bounds_for_objects


def _arm_mats() -> List[bpy.types.Material]:
    return [
        get_cc0_material("fabric_olive", uv_scale=(7.5, 7.5)),      # 0 fine canvas weave
        get_cc0_material("leather", uv_scale=(4.5, 4.5)),           # 1 leather glove
        get_cc0_material("rubber", uv_scale=(4.0, 4.0)),            # 2 rubber straps / cuffs / impact bars
        get_cc0_material("polymer_dark", uv_scale=(4.5, 4.5)),      # 3 matte dark shell / armor
        get_cc0_material("blued_steel", uv_scale=(3.0, 3.0)),       # 4 dark buckles / hardware
        get_cc0_material("polymer_fde", uv_scale=(4.0, 4.0)),       # 5 tan quilted baffles
        get_cc0_material("safety_orange", uv_scale=(3.0, 3.0)),     # 6 rescue strap tab
        get_cc0_material("skin", uv_scale=(4.0, 4.0)),              # 7 realistic matte skin
    ]


def _build_hand_core(bm: bmesh.types.BMesh, side: int, wx: float, wy: float, wz: float, glove_mat: int = 1, knuckle_style: str = "armored") -> None:
    # Human-scale contoured metacarpal palm (larger, proportional to forearm!)
    bm_add_beveled_box(bm, (wx, wy + 0.040, wz - 0.004), (0.092, 0.104, 0.032), rot_euler=(0.06, side * 0.10, 0), bevel=0.013, segments=4, mat_idx=glove_mat)
    # Thenar thumb muscle pad
    bm_add_sphere(bm, (wx - side * 0.032, wy + 0.028, wz - 0.008), (0.025, 0.030, 0.019), u_segments=20, v_segments=14, mat_idx=glove_mat)

    if knuckle_style == "armored":
        bm_add_beveled_box(bm, (wx, wy + 0.084, wz + 0.013), (0.088, 0.024, 0.014), bevel=0.006, segments=3, mat_idx=3)
        for k in range(4):
            kx = wx + (k - 1.5) * 0.021
            bm_add_sphere(bm, (kx, wy + 0.086, wz + 0.017), (0.009, 0.009, 0.0055), u_segments=16, v_segments=10, mat_idx=2)
    elif knuckle_style == "mechanic":
        for k in range(4):
            kx = wx + (k - 1.5) * 0.021
            bm_add_beveled_box(bm, (kx, wy + 0.056, wz + 0.014), (0.009, 0.052, 0.006), bevel=0.002, segments=2, mat_idx=2)
            bm_add_beveled_box(bm, (kx, wy + 0.084, wz + 0.015), (0.012, 0.014, 0.007), bevel=0.002, segments=2, mat_idx=6)
    elif knuckle_style == "winter":
        bm_add_beveled_box(bm, (wx, wy + 0.082, wz + 0.015), (0.094, 0.034, 0.018), bevel=0.008, segments=4, mat_idx=5)
    elif knuckle_style == "rain":
        bm_add_beveled_box(bm, (wx, wy + 0.078, wz + 0.012), (0.086, 0.020, 0.009), bevel=0.004, segments=3, mat_idx=2)

    # 4 anatomically spaced articulated fingers (3 phalanges each, slightly curved natural rest pose)
    for k in range(4):
        kx = wx + (k - 1.5) * 0.021
        ls = [0.96, 1.05, 1.00, 0.84][k]
        f_pts = [
            (kx, wy + 0.088, wz + 0.002),
            (kx - side * 0.006, wy + 0.088 + 0.030 * ls, wz - 0.006),
            (kx - side * 0.016, wy + 0.088 + 0.050 * ls, wz - 0.022),
            (kx - side * 0.026, wy + 0.088 + 0.044 * ls, wz - 0.040),
        ]
        f_rads = [0.0108 - k * 0.0005, 0.0096, 0.0084, 0.0070]
        bm_add_tube_points(bm, f_pts, f_rads, segments=18, mat_idx=glove_mat)

    # Opposable thumb
    t_pts = [
        (wx - side * 0.042, wy + 0.022, wz + 0.004),
        (wx - side * 0.056, wy + 0.052, wz + 0.016),
        (wx - side * 0.046, wy + 0.082, wz + 0.022),
    ]
    bm_add_tube_points(bm, t_pts, [0.0128, 0.0108, 0.0090], segments=18, mat_idx=glove_mat)


def build_arm_variant(col: bpy.types.Collection, mats, variant: str, side: int, offset_x: float = 0.0) -> bpy.types.Object:
    bm = bmesh.new()
    wx = offset_x + side * 0.115
    wy = 0.22 if side > 0 else 0.30
    wz = -0.12
    shoulder = (offset_x + side * 0.24, wy - 0.34, wz - 0.16)
    elbow = (offset_x + side * 0.19, wy - 0.17, wz - 0.08)

    if variant == "BaseSleeve":
        pts, rads = [], []
        for i in range(18):
            t = i / 17.0
            p = Vector(shoulder).lerp(Vector(elbow), min(1.0, t * 1.4)) if t < 0.5 else Vector(elbow).lerp(Vector((wx, wy - 0.015, wz)), (t - 0.5) * 2.0)
            fold = 0.0032 * math.sin(t * 20.0)
            pts.append((p.x, p.y, p.z))
            rads.append(0.064 * (1.0 - t) + 0.036 * t + fold)
        bm_add_tube_points(bm, pts, rads, segments=32, mat_idx=0, scale_xy=(1.08, 0.94))
        # Fitted tight fabric cuff band (integrated smoothly, NO floating donut!)
        bm_add_cylinder(bm, (wx, wy - 0.028, wz), 0.043, 0.039, 0.038, segments=32, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.006)
        bm_add_cylinder(bm, (wx, wy - 0.006, wz), 0.037, 0.035, 0.028, segments=32, rot_euler=(math.pi / 2, 0, 0), mat_idx=2, bevel_cap=0.004)
        bm_add_beveled_box(bm, (wx + side * 0.034, wy - 0.006, wz + 0.004), (0.010, 0.020, 0.016), bevel=0.002, segments=2, mat_idx=4)
        _build_hand_core(bm, side, wx, wy, wz, glove_mat=1, knuckle_style="armored")

    elif variant == "RainShell":
        pts, rads = [], []
        for i in range(18):
            t = i / 17.0
            p = Vector(shoulder).lerp(Vector(elbow), min(1.0, t * 1.4)) if t < 0.5 else Vector(elbow).lerp(Vector((wx, wy - 0.010, wz)), (t - 0.5) * 2.0)
            pts.append((p.x, p.y, p.z))
            rads.append(0.068 * (1.0 - t) + 0.041 * t + 0.002 * math.sin(t * 14.0))
        # Dark matte waterproof shell fabric (NOT rusted metal!)
        bm_add_tube_points(bm, pts, rads, segments=32, mat_idx=3, scale_xy=(1.10, 0.95))
        seam_pts = [(p[0] + side * 0.004, p[1], p[2] + rads[i] * 0.92) for i, p in enumerate(pts)]
        bm_add_tube_points(bm, seam_pts, [0.0048] * len(seam_pts), segments=10, mat_idx=2)
        bm_add_cylinder(bm, (wx, wy - 0.012, wz), 0.044, 0.046, 0.044, segments=32, rot_euler=(math.pi / 2, 0, 0), mat_idx=3, bevel_cap=0.005)
        bm_add_beveled_box(bm, (wx + side * 0.040, wy - 0.010, wz + 0.006), (0.012, 0.042, 0.014), bevel=0.0025, segments=2, mat_idx=6)
        _build_hand_core(bm, side, wx, wy, wz, glove_mat=3, knuckle_style="rain")

    elif variant == "QuiltedJacket":
        # Smooth overlapping cylindrical quilted sleeve baffles (NOT snowman spheres!)
        for k in range(6):
            t0 = k / 6.0
            t1 = min(1.0, (k + 1.06) / 6.0)
            p0 = Vector(shoulder).lerp(Vector(elbow), min(1.0, t0 * 1.4)) if t0 < 0.5 else Vector(elbow).lerp(Vector((wx, wy - 0.028, wz)), (t0 - 0.5) * 2.0)
            p1 = Vector(shoulder).lerp(Vector(elbow), min(1.0, t1 * 1.4)) if t1 < 0.5 else Vector(elbow).lerp(Vector((wx, wy - 0.028, wz)), (t1 - 0.5) * 2.0)
            pm = (p0 + p1) * 0.5
            r_mid = 0.072 * (1.0 - (t0 + t1) * 0.5) + 0.046 * ((t0 + t1) * 0.5)
            r_end = r_mid * 0.88
            bm_add_tube_points(bm, [tuple(p0), tuple(pm), tuple(p1)], [r_end, r_mid, r_end], segments=28, mat_idx=5 if k % 2 == 0 else 0, scale_xy=(1.06, 0.94))
        bm_add_cylinder(bm, (wx, wy - 0.016, wz), 0.042, 0.038, 0.040, segments=32, rot_euler=(math.pi / 2, 0, 0), mat_idx=3, bevel_cap=0.006)
        _build_hand_core(bm, side, wx, wy, wz, glove_mat=1, knuckle_style="winter")

    elif variant == "MechanicGloves":
        pts, rads = [], []
        for i in range(16):
            t = i / 15.0
            p = Vector(shoulder).lerp(Vector(elbow), min(1.0, t * 1.4)) if t < 0.5 else Vector(elbow).lerp(Vector((wx, wy - 0.018, wz)), (t - 0.5) * 2.0)
            pts.append((p.x, p.y, p.z))
            rads.append(0.056 * (1.0 - t) + 0.032 * t)
        bm_add_tube_points(bm, pts, rads, segments=28, mat_idx=7, scale_xy=(1.04, 0.92))
        for dy in (-0.026, -0.006):
            bm_add_cylinder(bm, (wx, wy + dy, wz), 0.037, 0.036, 0.014, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=2, bevel_cap=0.003)
            bm_add_beveled_box(bm, (wx + side * 0.034, wy + dy, wz + 0.004), (0.010, 0.015, 0.015), bevel=0.0018, segments=2, mat_idx=4)
        _build_hand_core(bm, side, wx, wy, wz, glove_mat=3, knuckle_style="mechanic")

    return finalize_bmesh(bm, f"ART01_{variant}_{'R' if side > 0 else 'L'}_LOD0", col, materials=mats, smooth=True, auto_uv=True)


def main() -> None:
    scene = clear_scene()
    col_rig = get_or_create_collection("ART01_Arms_Rig_LOD0")
    col_vars = get_or_create_collection("ART01_Sleeve_Variants_Showcase")
    mats = _arm_mats()

    bone_defs: List[Tuple[str, Sequence[float], Sequence[float], str | None]] = [
        ("CameraRoot", (0.0, 0.0, 0.0), (0.0, 0.06, 0.0), None),
        ("WeaponRoot", (0.0, 0.25, -0.10), (0.0, 0.35, -0.10), "CameraRoot"),
    ]
    for s, sname in ((1, "R"), (-1, "L")):
        wx = s * 0.115
        wy = 0.22 if s > 0 else 0.30
        wz = -0.12
        bone_defs.extend([
            (f"UpperArm_{sname}", (s * 0.24, -0.12, -0.28), (s * 0.19, 0.05, -0.20), "CameraRoot"),
            (f"Forearm_{sname}", (s * 0.19, 0.05, -0.20), (wx, wy - 0.02, wz), f"UpperArm_{sname}"),
            (f"Hand_{sname}", (wx, wy - 0.02, wz), (wx, wy + 0.08, wz), f"Forearm_{sname}"),
        ])
        for f_idx, fname in enumerate(("Index", "Middle", "Ring", "Pinky")):
            kx = wx + (f_idx - 1.5) * 0.021
            bone_defs.append((f"{fname}1_{sname}", (kx, wy + 0.088, wz), (kx - s * 0.006, wy + 0.118, wz - 0.006), f"Hand_{sname}"))
            bone_defs.append((f"{fname}2_{sname}", (kx - s * 0.006, wy + 0.118, wz - 0.006), (kx - s * 0.016, wy + 0.138, wz - 0.022), f"{fname}1_{sname}"))
            bone_defs.append((f"{fname}3_{sname}", (kx - s * 0.016, wy + 0.138, wz - 0.022), (kx - s * 0.026, wy + 0.132, wz - 0.040), f"{fname}2_{sname}"))
        bone_defs.append((f"Thumb1_{sname}", (wx - s * 0.042, wy + 0.022, wz + 0.004), (wx - s * 0.056, wy + 0.052, wz + 0.016), f"Hand_{sname}"))
        bone_defs.append((f"Thumb2_{sname}", (wx - s * 0.056, wy + 0.052, wz + 0.016), (wx - s * 0.046, wy + 0.082, wz + 0.022), f"Thumb1_{sname}"))

    arm_obj = create_armature("ART01_Arms_Rig", bone_defs, col_rig)
    r_base = build_arm_variant(col_rig, mats, "BaseSleeve", 1, offset_x=0.0)
    l_base = build_arm_variant(col_rig, mats, "BaseSleeve", -1, offset_x=0.0)
    bind_rigid_to_bone(r_base, arm_obj, "Hand_R")
    bind_rigid_to_bone(l_base, arm_obj, "Hand_L")

    set_pose_action_keys(arm_obj, "ART01_Idle_Breathe", {
        1: {"Forearm_R": (None, (0, 0, 0)), "Forearm_L": (None, (0, 0, 0))},
        45: {"Forearm_R": ((0, 0, 0.004), (0.015, 0, 0)), "Forearm_L": ((0, 0, 0.003), (0.012, 0, 0))},
        90: {"Forearm_R": (None, (0, 0, 0)), "Forearm_L": (None, (0, 0, 0))},
    })

    # Wider spacing (0.85m) so ZERO clipping occurs between pairs!
    variant_names = ["BaseSleeve", "RainShell", "QuiltedJacket", "MechanicGloves"]
    variant_stats = {"BaseSleeve": collection_stats(col_rig)}
    for idx, vname in enumerate(variant_names[1:], start=1):
        ox = idx * 0.85
        vr = build_arm_variant(col_vars, mats, vname, 1, offset_x=ox)
        vl = build_arm_variant(col_vars, mats, vname, -1, offset_x=ox)
        variant_stats[vname] = {"tris": sum(max(0, len(p.vertices) - 2) for o in (vr, vl) for p in o.data.polygons)}

    blend_path = MASTERS_DIR / "phase02_fps_arms_variants.blend"
    save_blend(blend_path)

    out_dir = RENDERS_DIR / "phase02" / "arms"
    out_dir.mkdir(parents=True, exist_ok=True)

    # 1. Lineup of all 4 distinct variants
    all_objs = [o for o in list(col_rig.objects) + list(col_vars.objects) if o.type == "MESH"]
    ctr, sz, _ = compute_bounds_for_objects(all_objs)
    render_hdri_view(
        scene,
        out_dir / "art01_4_variants_lineup.png",
        center=ctr,
        size=sz,
        azimuth_deg=-18.0,
        elevation_deg=26.0,
        lens_mm=48.0,
        width=1280,
        height=720,
        samples=36,
        look="studio",
        distance_mult=1.22,
    )

    # 2. Isolated BaseSleeve close-up (HIDE col_vars so ZERO photobombing!)
    for o in col_vars.objects:
        o.hide_render = True
    b_ctr, b_sz, _ = compute_bounds_for_objects([r_base, l_base])
    render_hdri_view(
        scene,
        out_dir / "art01_base_closeup.png",
        center=b_ctr,
        size=b_sz,
        azimuth_deg=-26.0,
        elevation_deg=24.0,
        lens_mm=58.0,
        width=1280,
        height=720,
        samples=36,
        look="studio",
        distance_mult=1.24,
    )
    for o in col_vars.objects:
        o.hide_render = False

    # Export isolated BaseSleeve GLB
    glb_path = EXPORTS_DIR / "art01_fps_arms_rigged.glb"
    bpy.ops.object.select_all(action="DESELECT")
    for o in col_rig.objects:
        o.select_set(True)
    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_animations=True,
        export_animation_mode="ACTIONS",
        export_nla_strips=False,
        export_materials="EXPORT",
    )

    write_manifest("phase02_fps_arms_variants", {"phase": 2, "job": "ART01", "blend": str(blend_path.relative_to(MASTERS_DIR.parent.parent)), "glb": str(glb_path.relative_to(MASTERS_DIR.parent.parent)), "variant_stats": variant_stats})


if __name__ == "__main__":
    main()
