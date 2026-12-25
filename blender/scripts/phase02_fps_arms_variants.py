"""Phase 2 (ART01) — AAA Shared FPS Arms & 4 Geometrically Distinct Sleeve/Glove Variants.

Every variant differs in actual 3D geometry (NOT material clones):
1. BaseSleeve      — rolled canvas sleeve with thick cuff fold, buckle & armored knuckle glove
2. RainShell       — fitted storm-flap jacket sleeve, taped seam ridges, cinch tab & gauntlet collar
3. QuiltedJacket   — segmented puffy baffle-quilted forearm rings + knitted rib cuff + winter glove
4. MechanicGloves  — bare/rolled wrist with double strap, heavy rubber dorsal impact bars & grip pads

Built on the full 34-bone articulated dual-arm rig (UpperArm, Forearm, Hand, 5 digits x phalanges),
using CC0 image-backed PBR textures (survive GLB export 100%).
"""

from __future__ import annotations

import math
import sys
from pathlib import Path
from typing import Dict, List, Sequence, Tuple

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
    bm_add_torus,
    bm_add_tube_points,
    clear_scene,
    collection_stats,
    create_armature,
    create_socket,
    finalize_bmesh,
    get_or_create_collection,
    save_blend,
    set_pose_action_keys,
    write_manifest,
)
from blender.pipeline.studio_lookdev import compute_bounds_for_objects


def _arm_mats() -> List[bpy.types.Material]:
    return [
        get_cc0_material("fabric_olive", uv_scale=(2.5, 2.5)),      # 0 canvas olive sleeve
        get_cc0_material("leather", uv_scale=(3.0, 3.0)),           # 1 leather gloves
        get_cc0_material("rubber", uv_scale=(3.0, 3.0)),            # 2 rubber straps / impact ribs
        get_cc0_material("polymer_dark", uv_scale=(3.0, 3.0)),      # 3 knuckle armor shell
        get_cc0_material("brushed_steel", uv_scale=(2.5, 2.5)),     # 4 buckles / zippers
        get_cc0_material("painted_metal", uv_scale=(2.2, 2.2)),     # 5 rain shell dark coat
        get_cc0_material("polymer_fde", uv_scale=(2.8, 2.8)),       # 6 quilted tan/ochre jacket accents
        get_cc0_material("safety_orange", uv_scale=(2.0, 2.0)),     # 7 high-vis rescue strap / pull tab
        get_cc0_material("skin", uv_scale=(2.5, 2.5)),              # 8 exposed wrist skin
    ]


def _build_hand_core(bm: bmesh.types.BMesh, side: int, wx: float, wy: float, wz: float, glove_mat: int = 1, knuckle_style: str = "armored") -> None:
    # Contoured metacarpal palm
    bm_add_beveled_box(bm, (wx, wy + 0.032, wz - 0.004), (0.080, 0.088, 0.030), rot_euler=(0.06, side * 0.12, 0), bevel=0.012, segments=4, mat_idx=glove_mat)
    # Thumb base muscle pad (thenar eminence)
    bm_add_sphere(bm, (wx - side * 0.026, wy + 0.024, wz - 0.008), (0.022, 0.026, 0.018), u_segments=20, v_segments=14, mat_idx=glove_mat)
    # Knuckle protection style varies geometrically per variant!
    if knuckle_style == "armored":
        bm_add_beveled_box(bm, (wx, wy + 0.068, wz + 0.011), (0.076, 0.022, 0.014), bevel=0.005, segments=3, mat_idx=3)
        for k in range(4):
            kx = wx + (k - 1.5) * 0.0185
            bm_add_sphere(bm, (kx, wy + 0.070, wz + 0.015), (0.0085, 0.0085, 0.0055), u_segments=16, v_segments=12, mat_idx=2)
    elif knuckle_style == "mechanic":
        for k in range(4):
            kx = wx + (k - 1.5) * 0.0185
            # Distinct segmented rubber impact bars running along each metacarpal bone
            bm_add_beveled_box(bm, (kx, wy + 0.044, wz + 0.013), (0.008, 0.046, 0.006), bevel=0.002, segments=2, mat_idx=2)
            bm_add_beveled_box(bm, (kx, wy + 0.068, wz + 0.014), (0.011, 0.014, 0.008), bevel=0.0025, segments=2, mat_idx=7)
    elif knuckle_style == "winter":
        # Thick padded stitched pillow knuckles
        bm_add_beveled_box(bm, (wx, wy + 0.066, wz + 0.014), (0.082, 0.032, 0.018), bevel=0.008, segments=4, mat_idx=6)
        for k in range(3):
            kx = wx + (k - 1.0) * 0.022
            bm_add_beveled_box(bm, (kx, wy + 0.052, wz + 0.017), (0.004, 0.046, 0.005), bevel=0.001, segments=1, mat_idx=3)
    elif knuckle_style == "rain":
        # Sleek waterproof seam-welded knuckle ridge
        bm_add_beveled_box(bm, (wx, wy + 0.062, wz + 0.011), (0.074, 0.018, 0.009), bevel=0.004, segments=3, mat_idx=3)

    # 4 curled articulated digits (3 phalanges each) + fingertips
    for k in range(4):
        kx = wx + (k - 1.5) * 0.0185
        len_scale = [0.96, 1.04, 1.0, 0.84][k]
        f_pts = [
            (kx, wy + 0.073, wz + 0.002),
            (kx - side * 0.009, wy + 0.073 + 0.024 * len_scale, wz - 0.010),
            (kx - side * 0.024, wy + 0.073 + 0.017 * len_scale, wz - 0.026),
            (kx - side * 0.040, wy + 0.073 - 0.004 * len_scale, wz - 0.026),
        ]
        f_rads = [0.0095 - k * 0.0004, 0.0085, 0.0074, 0.0062]
        bm_add_tube_points(bm, f_pts, f_rads, segments=18, mat_idx=glove_mat)
        if knuckle_style == "mechanic":
            # Exposed rubberized grip pads on finger knuckles
            bm_add_beveled_box(bm, (kx - side * 0.006, wy + 0.088, wz - 0.003), (0.010, 0.008, 0.006), bevel=0.0015, segments=2, mat_idx=2)

    # Opposable thumb
    t_pts = [
        (wx - side * 0.036, wy + 0.020, wz + 0.004),
        (wx - side * 0.048, wy + 0.046, wz + 0.018),
        (wx - side * 0.036, wy + 0.070, wz + 0.024),
    ]
    bm_add_tube_points(bm, t_pts, [0.0112, 0.0092, 0.0078], segments=18, mat_idx=glove_mat)


def build_arm_variant(col: bpy.types.Collection, mats, variant: str, side: int, offset_x: float = 0.0) -> bpy.types.Object:
    bm = bmesh.new()
    wx = offset_x + side * 0.095
    wy = 0.22 if side > 0 else 0.34
    wz = -0.14 if side > 0 else -0.12
    shoulder = (offset_x + side * 0.24, wy - 0.36, wz - 0.20)
    elbow = (offset_x + side * 0.19, wy - 0.19, wz - 0.11)

    if variant == "BaseSleeve":
        # Rolled olive canvas sleeve with cloth fold undulations
        pts, rads = [], []
        for i in range(18):
            t = i / 17.0
            p = Vector(shoulder).lerp(Vector(elbow), min(1.0, t * 1.4)) if t < 0.5 else Vector(elbow).lerp(Vector((wx, wy - 0.035, wz)), (t - 0.5) * 2.0)
            fold = 0.005 * math.sin(t * 24.0)
            pts.append((p.x, p.y, p.z))
            rads.append(0.070 * (1.0 - t) + 0.039 * t + fold)
        bm_add_tube_points(bm, pts, rads, segments=32, mat_idx=0, scale_xy=(1.08, 0.94))
        # Thick rolled fabric cuff ring
        bm_add_torus(bm, (wx, wy - 0.042, wz), 0.041, 0.009, major_seg=32, minor_seg=14, rot_euler=(math.pi / 2, 0, 0), mat_idx=0)
        # Wrist leather cuff + steel buckle
        bm_add_cylinder(bm, (wx, wy - 0.022, wz), 0.038, 0.037, 0.032, segments=32, rot_euler=(math.pi / 2, 0, 0), mat_idx=2, bevel_cap=0.004)
        bm_add_beveled_box(bm, (wx + side * 0.035, wy - 0.020, wz + 0.005), (0.012, 0.024, 0.018), bevel=0.002, segments=2, mat_idx=4)
        _build_hand_core(bm, side, wx, wy, wz, glove_mat=1, knuckle_style="armored")

    elif variant == "RainShell":
        # Sleeker waterproof shell sleeve with taped dorsal seam ridge + flared storm-flap gauntlet cuff
        pts, rads = [], []
        for i in range(18):
            t = i / 17.0
            p = Vector(shoulder).lerp(Vector(elbow), min(1.0, t * 1.4)) if t < 0.5 else Vector(elbow).lerp(Vector((wx, wy - 0.015, wz)), (t - 0.5) * 2.0)
            pts.append((p.x, p.y, p.z))
            rads.append(0.074 * (1.0 - t) + 0.044 * t + 0.002 * math.sin(t * 14.0))
        bm_add_tube_points(bm, pts, rads, segments=32, mat_idx=5, scale_xy=(1.12, 0.96))
        # Taped waterproof seam strip running along forearm
        seam_pts = [(p[0] + side * 0.004, p[1], p[2] + rads[i] * 0.92) for i, p in enumerate(pts)]
        bm_add_tube_points(bm, seam_pts, [0.0055] * len(seam_pts), segments=10, mat_idx=2)
        # Flared storm-flap cuff + rescue orange velcro cinch tab
        bm_add_cylinder(bm, (wx, wy - 0.020, wz), 0.047, 0.049, 0.046, segments=32, rot_euler=(math.pi / 2, 0, 0), mat_idx=5, bevel_cap=0.005)
        bm_add_beveled_box(bm, (wx + side * 0.042, wy - 0.016, wz + 0.008), (0.014, 0.048, 0.016), bevel=0.0025, segments=2, mat_idx=7)
        _build_hand_core(bm, side, wx, wy, wz, glove_mat=3, knuckle_style="rain")

    elif variant == "QuiltedJacket":
        # Distinct segmented puffy baffle-quilted rings (huge visual silhouette difference!)
        for k in range(7):
            t = k / 6.0
            p = Vector(shoulder).lerp(Vector(elbow), min(1.0, t * 1.4)) if t < 0.5 else Vector(elbow).lerp(Vector((wx, wy - 0.045, wz)), (t - 0.5) * 2.0)
            r_baffle = 0.078 * (1.0 - t) + 0.052 * t
            bm_add_sphere(bm, (p.x, p.y, p.z), (r_baffle * 1.05, 0.044, r_baffle * 0.96), u_segments=28, v_segments=18, mat_idx=6 if k % 2 == 0 else 0)
            # Recessed dark stitch band between baffles
            bm_add_torus(bm, (p.x, p.y + 0.022, p.z), r_baffle * 0.86, 0.005, major_seg=28, minor_seg=10, rot_euler=(math.pi / 2, 0, 0), mat_idx=3)
        # Thick ribbed wool storm cuff
        bm_add_cylinder(bm, (wx, wy - 0.024, wz), 0.044, 0.040, 0.042, segments=32, rot_euler=(math.pi / 2, 0, 0), mat_idx=3, bevel_cap=0.006)
        _build_hand_core(bm, side, wx, wy, wz, glove_mat=1, knuckle_style="winter")

    elif variant == "MechanicGloves":
        # Bare/exposed forearm skin tapering into double-strapped mechanic tactical glove
        pts, rads = [], []
        for i in range(16):
            t = i / 15.0
            p = Vector(shoulder).lerp(Vector(elbow), min(1.0, t * 1.4)) if t < 0.5 else Vector(elbow).lerp(Vector((wx, wy - 0.025, wz)), (t - 0.5) * 2.0)
            pts.append((p.x, p.y, p.z))
            rads.append(0.058 * (1.0 - t) + 0.032 * t)
        bm_add_tube_points(bm, pts, rads, segments=28, mat_idx=8, scale_xy=(1.04, 0.92))
        # Double heavy rubber wrist strap with dual steel buckles
        for dy in (-0.034, -0.014):
            bm_add_cylinder(bm, (wx, wy + dy, wz), 0.037, 0.036, 0.014, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=2, bevel_cap=0.003)
            bm_add_beveled_box(bm, (wx + side * 0.034, wy + dy, wz + 0.004), (0.010, 0.016, 0.016), bevel=0.0018, segments=2, mat_idx=4)
        # Orange hang loop on outer wrist
        bm_add_torus(bm, (wx + side * 0.036, wy - 0.044, wz - 0.012), 0.010, 0.003, major_seg=20, minor_seg=10, rot_euler=(0, math.pi / 2, 0), mat_idx=7)
        _build_hand_core(bm, side, wx, wy, wz, glove_mat=3, knuckle_style="mechanic")

    return finalize_bmesh(bm, f"ART01_{variant}_{'R' if side > 0 else 'L'}_LOD0", col, materials=mats, smooth=True, auto_uv=True)


def main() -> None:
    scene = clear_scene()
    col_rig = get_or_create_collection("ART01_Arms_Rig_LOD0")
    col_vars = get_or_create_collection("ART01_Sleeve_Variants_Showcase")
    mats = _arm_mats()

    # Shared 34-bone articulated rig
    bone_defs: List[Tuple[str, Sequence[float], Sequence[float], str | None]] = [
        ("CameraRoot", (0.0, 0.0, 0.0), (0.0, 0.06, 0.0), None),
        ("WeaponRoot", (0.0, 0.25, -0.10), (0.0, 0.35, -0.10), "CameraRoot"),
    ]
    for s, sname in ((1, "R"), (-1, "L")):
        wx = s * 0.095
        wy = 0.22 if s > 0 else 0.34
        wz = -0.14 if s > 0 else -0.12
        bone_defs.extend([
            (f"UpperArm_{sname}", (s * 0.28, -0.14, -0.34), (s * 0.20, 0.05, -0.22), "CameraRoot"),
            (f"Forearm_{sname}", (s * 0.20, 0.05, -0.22), (wx, wy - 0.02, wz), f"UpperArm_{sname}"),
            (f"Hand_{sname}", (wx, wy - 0.02, wz), (wx, wy + 0.065, wz), f"Forearm_{sname}"),
        ])
        for f_idx, fname in enumerate(("Index", "Middle", "Ring", "Pinky")):
            kx = wx + (f_idx - 1.5) * 0.0185
            bone_defs.append((f"{fname}1_{sname}", (kx, wy + 0.072, wz), (kx - s * 0.01, wy + 0.095, wz - 0.012), f"Hand_{sname}"))
            bone_defs.append((f"{fname}2_{sname}", (kx - s * 0.01, wy + 0.095, wz - 0.012), (kx - s * 0.024, wy + 0.088, wz - 0.026), f"{fname}1_{sname}"))
            bone_defs.append((f"{fname}3_{sname}", (kx - s * 0.024, wy + 0.088, wz - 0.026), (kx - s * 0.040, wy + 0.068, wz - 0.026), f"{fname}2_{sname}"))
        bone_defs.append((f"Thumb1_{sname}", (wx - s * 0.036, wy + 0.020, wz + 0.004), (wx - s * 0.048, wy + 0.046, wz + 0.018), f"Hand_{sname}"))
        bone_defs.append((f"Thumb2_{sname}", (wx - s * 0.048, wy + 0.046, wz + 0.018), (wx - s * 0.036, wy + 0.070, wz + 0.024), f"Thumb1_{sname}"))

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

    # Build the 3 additional geometrically distinct variants side-by-side for showcase render!
    variant_names = ["BaseSleeve", "RainShell", "QuiltedJacket", "MechanicGloves"]
    variant_stats = {"BaseSleeve": collection_stats(col_rig)}
    for idx, vname in enumerate(variant_names[1:], start=1):
        ox = idx * 0.62
        vr = build_arm_variant(col_vars, mats, vname, 1, offset_x=ox)
        vl = build_arm_variant(col_vars, mats, vname, -1, offset_x=ox)
        variant_stats[vname] = {
            "tris": sum(max(0, len(p.vertices) - 2) for o in (vr, vl) for p in o.data.polygons),
        }

    blend_path = MASTERS_DIR / "phase02_fps_arms_variants.blend"
    save_blend(blend_path)

    # Render side-by-side lineup proving ALL 4 variants differ in actual 3D geometry!
    all_objs = [o for o in list(col_rig.objects) + list(col_vars.objects) if o.type == "MESH"]
    ctr, sz, _ = compute_bounds_for_objects(all_objs)
    out_dir = RENDERS_DIR / "phase02" / "arms"
    out_dir.mkdir(parents=True, exist_ok=True)
    render_hdri_view(
        scene,
        out_dir / "art01_4_variants_lineup.png",
        center=ctr,
        size=sz,
        azimuth_deg=-24.0,
        elevation_deg=28.0,
        lens_mm=48.0,
        width=1280,
        height=720,
        samples=36,
        look="studio",
        distance_mult=1.28,
    )
    render_hdri_view(
        scene,
        out_dir / "art01_base_closeup.png",
        center=(0.0, 0.24, -0.13),
        size=(0.38, 0.42, 0.22),
        azimuth_deg=-32.0,
        elevation_deg=24.0,
        lens_mm=65.0,
        width=1280,
        height=720,
        samples=36,
        look="studio",
        distance_mult=1.25,
    )

    # Export BaseSleeve GLB isolated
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

    write_manifest(
        "phase02_fps_arms_variants",
        {
            "phase": 2,
            "job": "ART01",
            "blend": str(blend_path.relative_to(MASTERS_DIR.parent.parent)),
            "glb": str(glb_path.relative_to(MASTERS_DIR.parent.parent)),
            "variant_stats": variant_stats,
        },
    )


if __name__ == "__main__":
    main()
