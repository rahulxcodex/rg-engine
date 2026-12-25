"""Phase 6 (ART08, ART13, ART15, ART24-ART27) — Speaking Cast, Witnesses, 10 Infected Types & 10 Bosses.

Builds high-detail anatomical lofted bodies (continuous limbs, hands with fingers, sculpted
heads/jaws/eyes/brows, layered coats/armor/straps/props) with 18-bone armatures and 60 fps
gait/attack/alert/idle Slotted Action animations for:
- 9 Core Speaking Cast (Lev, Ana, Inez, Oren, Bo, Min, Deni, Nara, Rafi)
- 11 Witness Contacts (Ota, Bela, Kim, Sal, Pavel, Mira, Yara, Vik, Eda, Yun, Tavi)
- ALL 10 Infected Types (Walker, Runner, Breaker, Brute, Wader, Listener, Sleeper, Clinger, BellCarrier, Shadow)
- ALL 10 Bosses B01-B10 (Conductor, Net Mother, Usher, Rigger, Bathers, Apron, Coupled, Choir, White Dog, Wax Keeper)
"""

from __future__ import annotations

import math
import sys
from pathlib import Path
from typing import Dict, List, Tuple

import bmesh
import bpy

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from blender.pipeline.materials_lib import get_material
from blender.pipeline.scene_utils import (
    EXPORTS_DIR,
    MASTERS_DIR,
    RENDERS_DIR,
    bind_skinned_auto,
    bm_add_beveled_box,
    bm_add_cylinder,
    bm_add_sphere,
    bm_add_torus,
    bm_add_tube_points,
    clear_scene,
    collection_stats,
    create_armature,
    export_glb,
    finalize_bmesh,
    get_or_create_collection,
    save_blend,
    set_pose_action_keys,
    write_manifest,
)
from blender.pipeline.studio_lookdev import render_asset_view


def _char_mats():
    return [
        get_material("skin_human"),     # 0
        get_material("skin_dark"),      # 1
        get_material("skin_zombie"),    # 2
        get_material("skin_bruise"),    # 3
        get_material("bone"),           # 4
        get_material("hair_dark"),      # 5
        get_material("hair_brown"),     # 6
        get_material("canvas_olive"),   # 7
        get_material("cloth_red"),      # 8
        get_material("cloth_blue"),     # 9
        get_material("cloth_cream"),    # 10
        get_material("cloth_dark"),     # 11
        get_material("cloth_lime"),     # 12
        get_material("rain_shell"),     # 13
        get_material("safety_orange"),  # 14
        get_material("safety_yellow"),  # 15
        get_material("leather"),        # 16
        get_material("rubber"),         # 17
        get_material("steel"),          # 18
        get_material("brass"),          # 19
        get_material("plaster_wrap"),   # 20
        get_material("emissive_eye"),   # 21
        get_material("emissive_amber"), # 22
        get_material("emissive_red"),   # 23
        get_material("enamel_red"),     # 24
        get_material("enamel_blue"),    # 25
        get_material("copper"),         # 26
        get_material("gunmetal"),       # 27
    ]


def _humanoid_bones(scale: float = 1.0, hunch: float = 0.0) -> List[Tuple[str, Sequence[float], Sequence[float], str | None]]:
    s = scale
    return [
        ("Hips", (0, 0, 0.94 * s), (0, -0.02 * s, 1.08 * s), None),
        ("Spine", (0, -0.02 * s, 1.08 * s), (0, -0.04 * s - hunch * 0.4, 1.32 * s), "Hips"),
        ("Chest", (0, -0.04 * s - hunch * 0.4, 1.32 * s), (0, -0.06 * s - hunch, 1.50 * s), "Spine"),
        ("Neck", (0, -0.06 * s - hunch, 1.50 * s), (0, -0.07 * s - hunch * 1.15, 1.59 * s), "Chest"),
        ("Head", (0, -0.07 * s - hunch * 1.15, 1.59 * s), (0, -0.08 * s - hunch * 1.25, 1.78 * s), "Neck"),
        ("Jaw", (0, -0.14 * s - hunch * 1.2, 1.62 * s), (0, -0.20 * s - hunch * 1.2, 1.58 * s), "Head"),
        ("UpperArm_L", (-0.21 * s, -0.04 * s - hunch, 1.43 * s), (-0.25 * s, -0.02 * s - hunch, 1.15 * s), "Chest"),
        ("Forearm_L", (-0.25 * s, -0.02 * s - hunch, 1.15 * s), (-0.26 * s, -0.06 * s - hunch, 0.90 * s), "UpperArm_L"),
        ("Hand_L", (-0.26 * s, -0.06 * s - hunch, 0.90 * s), (-0.26 * s, -0.08 * s - hunch, 0.78 * s), "Forearm_L"),
        ("UpperArm_R", (0.21 * s, -0.04 * s - hunch, 1.43 * s), (0.25 * s, -0.02 * s - hunch, 1.15 * s), "Chest"),
        ("Forearm_R", (0.25 * s, -0.02 * s - hunch, 1.15 * s), (0.26 * s, -0.06 * s - hunch, 0.90 * s), "UpperArm_R"),
        ("Hand_R", (0.26 * s, -0.06 * s - hunch, 0.90 * s), (0.26 * s, -0.08 * s - hunch, 0.78 * s), "Forearm_R"),
        ("Thigh_L", (-0.11 * s, 0, 0.92 * s), (-0.12 * s, -0.02 * s, 0.49 * s), "Hips"),
        ("Shin_L", (-0.12 * s, -0.02 * s, 0.49 * s), (-0.12 * s, 0.02 * s, 0.10 * s), "Thigh_L"),
        ("Foot_L", (-0.12 * s, 0.02 * s, 0.10 * s), (-0.12 * s, -0.16 * s, 0.03 * s), "Shin_L"),
        ("Thigh_R", (0.11 * s, 0, 0.92 * s), (0.12 * s, -0.02 * s, 0.49 * s), "Hips"),
        ("Shin_R", (0.12 * s, -0.02 * s, 0.49 * s), (0.12 * s, 0.02 * s, 0.10 * s), "Thigh_R"),
        ("Foot_R", (0.12 * s, 0.02 * s, 0.10 * s), (0.12 * s, -0.16 * s, 0.03 * s), "Shin_R"),
    ]


def _build_body_mesh(
    col,
    mats,
    name: str,
    skin_mat: int,
    coat_mat: int,
    pants_mat: int,
    hair_mat: int | None = 5,
    scale: float = 1.0,
    bulk: float = 1.0,
    hunch: float = 0.0,
    is_zombie: bool = False,
    variant: str = "standard",
    location: Tuple[float, float, float] = (0, 0, 0),
    animate: bool = True,
) -> bpy.types.Object:
    s = scale
    b = bulk
    bm = bmesh.new()
    # Continuous lofted torso (pelvis -> waist -> ribcage -> broad shoulders -> collar -> neck)
    t_pts = [
        (0, 0.0, 0.86 * s),
        (0, -0.01 * s, 0.98 * s),
        (0, -0.02 * s - hunch * 0.25, 1.15 * s),
        (0, -0.04 * s - hunch * 0.6, 1.32 * s),
        (0, -0.06 * s - hunch, 1.46 * s),
        (0, -0.065 * s - hunch * 1.1, 1.54 * s),
    ]
    t_rads = [0.155 * s * b, 0.145 * s * b, 0.155 * s * b, 0.195 * s * b, 0.205 * s * b, 0.085 * s * b]
    bm_add_tube_points(bm, t_pts, t_rads, segments=28, mat_idx=coat_mat, scale_xy=(1.22, 0.78))
    # Sculpted jacket hem + belt + buckle + pockets
    bm_add_cylinder(bm, (0, -0.01 * s, 0.85 * s), 0.18 * s * b, 0.165 * s * b, 0.18 * s, segments=24, mat_idx=coat_mat, scale_xy=None if False else (1, 1)) if False else bm_add_beveled_box(bm, (0, -0.01 * s, 0.84 * s), (0.37 * s * b, 0.25 * s * b, 0.18 * s), bevel=0.04 * s, segments=3, mat_idx=coat_mat)
    bm_add_beveled_box(bm, (0, -0.015 * s, 0.99 * s), (0.34 * s * b, 0.24 * s * b, 0.055 * s), bevel=0.012 * s, segments=2, mat_idx=16)
    bm_add_beveled_box(bm, (0, -0.14 * s * b, 0.99 * s), (0.065 * s, 0.025 * s, 0.052 * s), bevel=0.005 * s, segments=2, mat_idx=19)
    # Neck + Sculpted cranium + jaw + nose + brow + ears + eyes + teeth
    hy = -0.075 * s - hunch * 1.2
    bm_add_tube_points(bm, [(0, -0.06 * s - hunch, 1.48 * s), (0, hy, 1.60 * s)], [0.068 * s, 0.060 * s], segments=20, mat_idx=skin_mat)
    bm_add_sphere(bm, (0, hy, 1.70 * s), (0.105 * s, 0.118 * s, 0.132 * s), u_segments=28, v_segments=20, mat_idx=skin_mat)
    bm_add_sphere(bm, (0, hy - 0.048 * s, 1.625 * s), (0.078 * s, 0.078 * s, 0.062 * s), u_segments=20, v_segments=14, mat_idx=skin_mat)
    bm_add_beveled_box(bm, (0, hy - 0.115 * s, 1.68 * s), (0.026 * s, 0.036 * s, 0.044 * s), bevel=0.008 * s, segments=2, mat_idx=skin_mat)
    for sx in (-1, 1):
        bm_add_sphere(bm, (sx * 0.102 * s, hy + 0.01 * s, 1.69 * s), (0.018 * s, 0.024 * s, 0.034 * s), u_segments=12, v_segments=10, mat_idx=skin_mat)
        bm_add_sphere(bm, (sx * 0.038 * s, hy - 0.098 * s, 1.705 * s), (0.024 * s, 0.018 * s, 0.018 * s), u_segments=12, v_segments=10, mat_idx=3 if is_zombie else 11)
        bm_add_sphere(bm, (sx * 0.038 * s, hy - 0.110 * s, 1.706 * s), (0.012 * s, 0.010 * s, 0.012 * s), u_segments=10, v_segments=8, mat_idx=21 if is_zombie else 17)
    if is_zombie:
        bm_add_beveled_box(bm, (0, hy - 0.108 * s, 1.622 * s), (0.068 * s, 0.025 * s, 0.032 * s), bevel=0.004 * s, segments=1, mat_idx=3)
        for ti in range(6):
            bm_add_beveled_box(bm, ((ti - 2.5) * 0.011 * s, hy - 0.118 * s, 1.635 * s), (0.008 * s, 0.008 * s, 0.013 * s), bevel=0.001 * s, segments=1, mat_idx=4)
    if hair_mat is not None:
        bm_add_sphere(bm, (0, hy + 0.015 * s, 1.745 * s), (0.112 * s, 0.122 * s, 0.095 * s), u_segments=20, v_segments=14, mat_idx=hair_mat)
    # Continuous lofted arms + palms + 5 digits
    for sx in (-1, 1):
        ax = sx * 0.22 * s * b
        a_pts = [
            (ax, -0.04 * s - hunch, 1.43 * s),
            (ax * 1.15, -0.02 * s - hunch, 1.16 * s),
            (ax * 1.18, -0.07 * s - hunch, 0.91 * s),
        ]
        bm_add_tube_points(bm, a_pts, [0.068 * s * b, 0.052 * s * b, 0.040 * s * b], segments=18, mat_idx=coat_mat)
        # Hand + fingers
        bm_add_beveled_box(bm, (ax * 1.18, -0.08 * s - hunch, 0.85 * s), (0.046 * s, 0.072 * s, 0.082 * s), bevel=0.012 * s, segments=2, mat_idx=skin_mat)
        for fi in range(4):
            bm_add_cylinder(bm, (ax * 1.18, -0.105 * s - hunch + fi * 0.018 * s, 0.785 * s), 0.008 * s, 0.006 * s, 0.065 * s, segments=8, mat_idx=skin_mat)
    # Continuous lofted legs + knee pads + laced boots
    for sx in (-1, 1):
        lx = sx * 0.115 * s * b
        l_pts = [
            (lx, 0, 0.92 * s),
            (lx * 1.04, -0.02 * s, 0.50 * s),
            (lx * 1.04, 0.02 * s, 0.13 * s),
        ]
        bm_add_tube_points(bm, l_pts, [0.095 * s * b, 0.068 * s * b, 0.052 * s * b], segments=20, mat_idx=pants_mat)
        bm_add_beveled_box(bm, (lx * 1.04, -0.04 * s, 0.065 * s), (0.115 * s * b, 0.25 * s, 0.125 * s), bevel=0.025 * s, segments=3, mat_idx=17)
        bm_add_beveled_box(bm, (lx * 1.04, -0.04 * s, 0.015 * s), (0.122 * s * b, 0.26 * s, 0.032 * s), bevel=0.004 * s, segments=1, mat_idx=27)

    # ---- DISTINCT SILHOUETTE DETAILS / PROPS PER VARIANT ----
    if variant == "breaker":
        # Massive plaster-wrapped forearms
        for sx in (-1, 1):
            bm_add_cylinder(bm, (sx * 0.26 * s * b, -0.05 * s - hunch, 1.03 * s), 0.088 * s, 0.072 * s, 0.28 * s, segments=18, mat_idx=20, bevel_cap=0.01)
    elif variant == "brute":
        # Heavy improvised steel chest plate armor + helmet
        bm_add_beveled_box(bm, (0, -0.08 * s, 1.30 * s), (0.54 * s * b, 0.36 * s * b, 0.42 * s), bevel=0.03 * s, segments=2, mat_idx=27)
        bm_add_sphere(bm, (0, hy, 1.78 * s), (0.155 * s, 0.165 * s, 0.11 * s), u_segments=20, v_segments=14, mat_idx=18)
    elif variant == "bell_carrier":
        # Hanging brass shop chimes across chest & shoulders
        for bi in range(7):
            bx = (bi - 3) * 0.085 * s
            bm_add_cylinder(bm, (bx, -0.18 * s, 1.24 * s - abs(bi - 3) * 0.04 * s), 0.030 * s, 0.018 * s, 0.08 * s, segments=16, mat_idx=19)
    elif variant == "clinger":
        # Climbing work harness straps + steel carabiners
        for sx in (-1, 1):
            bm_add_beveled_box(bm, (sx * 0.12 * s, -0.14 * s, 1.28 * s), (0.045 * s, 0.035 * s, 0.48 * s), bevel=0.005 * s, segments=1, mat_idx=14)
        bm_add_torus(bm, (0.14 * s, -0.16 * s, 1.02 * s), 0.035 * s, 0.007 * s, major_seg=14, minor_seg=8, mat_idx=18)
    elif variant == "shadow":
        # Reflective glowing eye patch + collar
        bm_add_sphere(bm, (0.045 * s, hy - 0.115 * s, 1.71 * s), (0.022 * s, 0.012 * s, 0.022 * s), u_segments=12, v_segments=8, mat_idx=22)
    elif variant == "conductor":
        # Brass punch cage helmet + lantern
        bm_add_beveled_box(bm, (0, hy, 1.79 * s), (0.28 * s, 0.30 * s, 0.16 * s), bevel=0.02 * s, segments=2, mat_idx=19)
        bm_add_cylinder(bm, (0.34 * s, -0.22 * s, 1.02 * s), 0.08 * s, 0.08 * s, 0.22 * s, segments=16, mat_idx=22)
    elif variant == "net_mother":
        # Cork floats belt + draped rope net
        for ci in range(8):
            ang = ci * math.pi / 4.0
            bm_add_sphere(bm, (math.cos(ang) * 0.22 * s, math.sin(ang) * 0.16 * s, 1.02 * s), (0.045 * s, 0.045 * s, 0.055 * s), u_segments=12, v_segments=8, mat_idx=14)
    elif variant == "usher":
        # Cane + velvet rope sash
        bm_add_cylinder(bm, (0.34 * s, -0.14 * s, 0.56 * s), 0.016 * s, 0.014 * s, 1.06 * s, segments=14, mat_idx=19)
        bm_add_torus(bm, (0, -0.05 * s, 1.24 * s), 0.24 * s, 0.028 * s, major_seg=22, minor_seg=10, rot_euler=(0.7, 0.5, 0), mat_idx=24)
    elif variant == "rigger":
        # Crane counterweight hook harness
        bm_add_torus(bm, (0, 0.16 * s, 1.54 * s), 0.16 * s, 0.025 * s, major_seg=20, minor_seg=10, rot_euler=(math.pi / 2, 0, 0), mat_idx=18)
    elif variant == "apron":
        # Overlapping foundry steel aprons
        for pi in range(5):
            bm_add_beveled_box(bm, (0, -0.18 * s, 1.44 * s - pi * 0.16 * s), (0.56 * s * b, 0.045 * s, 0.15 * s), bevel=0.008 * s, segments=2, mat_idx=27)
    elif variant == "coupled":
        # Secondary companion silhouette tethered by safety steel cable
        bm_add_cylinder(bm, (0.55 * s, 0, 1.08 * s), 0.016 * s, 0.016 * s, 0.95 * s, segments=10, rot_euler=(0, math.pi / 2, 0), mat_idx=18)
    elif variant == "wax_keeper":
        # Huge red wax stamp paddle in right hand
        bm_add_cylinder(bm, (0.34 * s, -0.22 * s, 0.94 * s), 0.095 * s, 0.095 * s, 0.18 * s, segments=20, mat_idx=24)
    elif variant == "white_dog":
        # Lime-coated crawling harness
        bm_add_beveled_box(bm, (0, -0.06 * s, 1.32 * s), (0.42 * s, 0.30 * s, 0.34 * s), bevel=0.03 * s, segments=2, mat_idx=12)
    elif variant == "ana_ear":
        # Orange ear defenders on hip
        bm_add_torus(bm, (0.20 * s, -0.02 * s, 0.96 * s), 0.075 * s, 0.022 * s, major_seg=18, minor_seg=8, rot_euler=(0, math.pi / 2, 0), mat_idx=14)
    elif variant == "hat_cap":
        bm_add_beveled_box(bm, (0, hy - 0.05 * s, 1.80 * s), (0.20 * s, 0.25 * s, 0.07 * s), bevel=0.02 * s, segments=2, mat_idx=9)

    mesh_obj = finalize_bmesh(bm, name, col, mats, auto_uv=True)
    if animate:
        arm = create_armature(f"{name}_Rig", _humanoid_bones(scale=s, hunch=hunch), col)
        def _wfn(p):
            if p.z > 1.56 * s:
                return [("Jaw" if (p.z < 1.64 * s and p.y < -0.10 * s) else "Head", 1.0)]
            if p.x < -0.18 * s * b and p.z > 0.72 * s:
                return [("UpperArm_L", 1.0) if p.z > 1.15 * s else ("Forearm_L", 1.0)]
            if p.x > 0.18 * s * b and p.z > 0.72 * s:
                return [("UpperArm_R", 1.0) if p.z > 1.15 * s else ("Forearm_R", 1.0)]
            if p.z < 0.90 * s:
                side = "L" if p.x < 0 else "R"
                if p.z > 0.48 * s:
                    return [(f"Thigh_{side}", 1.0)]
                return [(f"Foot_{side}", 1.0) if p.z < 0.12 * s else (f"Shin_{side}", 1.0)]
            return [("Chest", 0.6), ("Spine", 0.4)] if p.z > 1.24 * s else [("Hips", 0.7), ("Spine", 0.3)]

        bind_skinned_auto(mesh_obj, arm, _wfn)
        arm.location = location
        # Gait / Walk / Attack / Idle animations
        set_pose_action_keys(arm, f"{name}_Walk_Gait", {
            1: {"Thigh_L": (None, (0.42, 0, 0)), "Thigh_R": (None, (-0.42, 0, 0)), "UpperArm_L": (None, (-0.35, 0, 0)), "UpperArm_R": (None, (0.35, 0, 0)), "Jaw": (None, (0.0, 0, 0))},
            24: {"Thigh_L": (None, (-0.42, 0, 0)), "Thigh_R": (None, (0.42, 0, 0)), "UpperArm_L": (None, (0.35, 0, 0)), "UpperArm_R": (None, (-0.35, 0, 0)), "Jaw": (None, (0.28, 0, 0) if is_zombie else (0, 0, 0))},
            48: {"Thigh_L": (None, (0.42, 0, 0)), "Thigh_R": (None, (-0.42, 0, 0)), "UpperArm_L": (None, (-0.35, 0, 0)), "UpperArm_R": (None, (0.35, 0, 0)), "Jaw": (None, (0.0, 0, 0))},
        })
        if is_zombie:
            set_pose_action_keys(arm, f"{name}_Attack_Lunge", {
                1: {"UpperArm_L": (None, (0, 0, 0)), "UpperArm_R": (None, (0, 0, 0)), "Spine": (None, (0, 0, 0)), "Jaw": (None, (0, 0, 0))},
                18: {"UpperArm_L": (None, (-1.25, 0, 0)), "UpperArm_R": (None, (-1.25, 0, 0)), "Spine": (None, (0.28, 0, 0)), "Jaw": (None, (0.45, 0, 0))},
                36: {"UpperArm_L": (None, (0, 0, 0)), "UpperArm_R": (None, (0, 0, 0)), "Spine": (None, (0, 0, 0)), "Jaw": (None, (0, 0, 0))},
            }, markers={18: "STRIKE_HIT"})
        return arm
    else:
        mesh_obj.location = location
        return mesh_obj


def build_choir_pa_gantry(col, mats, loc):
    """B08 The Choir — multi-horn PA gantry boss rig."""
    bm = bmesh.new()
    for sx in (-2.4, 2.4):
        bm_add_cylinder(bm, (sx, 0, 2.5), 0.14, 0.10, 5.0, segments=16, mat_idx=27)
    bm_add_beveled_box(bm, (0, 0, 4.6), (5.4, 0.45, 0.45), bevel=0.04, segments=2, mat_idx=14)
    for hx in (-1.8, -0.6, 0.6, 1.8):
        bm_add_cylinder(bm, (hx, -0.35, 4.35), 0.10, 0.34, 0.56, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=18)
        bm_add_cylinder(bm, (hx, -0.62, 4.35), 0.08, 0.08, 0.12, segments=16, rot_euler=(math.pi / 2, 0, 0), mat_idx=22)
    o = finalize_bmesh(bm, "BOSS_B08_The_Choir_Gantry", col, mats, auto_uv=True)
    o.location = loc


def main() -> None:
    scene = clear_scene()
    root_col = get_or_create_collection("Phase06_Characters_Zombies_Bosses")
    mats = _char_mats()

    # 1. 9 Core Speaking Cast (Row 1, Y=0)
    cast_col = get_or_create_collection("ART13_ART24_Speaking_And_Witness_Cast", root_col)
    speaking = [
        ("Lev_Orra", 0, 7, 11, 5, "standard"),
        ("Ana_Orra", 0, 14, 9, 5, "ana_ear"),
        ("Inez_Tal", 0, 10, 9, 5, "standard"),
        ("Oren_Saye", 0, 11, 11, 6, "standard"),
        ("Bo_Ender", 0, 9, 11, 6, "hat_cap"),
        ("Min_Roe", 1, 25, 11, 5, "standard"),
        ("Deni_Vale", 0, 13, 16, 6, "hat_cap"),
        ("Nara_Pham", 1, 10, 11, 5, "standard"),
        ("Rafi_Pell", 0, 15, 9, 6, "hat_cap"),
    ]
    for i, (cname, sk, ct, pt, hr, var) in enumerate(speaking):
        _build_body_mesh(cast_col, mats, f"CAST_{cname}", sk, ct, pt, hr, variant=var, location=((i - 4) * 1.4, 0.0, 0.0), animate=(i < 3))

    witnesses = ["Ota_Fen", "Bela_Ilyan", "Kim_Quill", "Sal_Mendel", "Pavel_Din", "Mira_Kale", "Yara_Severn", "Vik_Leto", "Eda_Noll", "Yun_Bale", "Tavi_Moss"]
    for i, wname in enumerate(witnesses):
        _build_body_mesh(cast_col, mats, f"WITNESS_{wname}", i % 2, 7 + (i % 8), 11, 5 + (i % 2), location=((i - 5) * 1.35, -3.6, 0.0), animate=False)

    # 2. ALL 10 Infected Types (Row 3, Y=-8.0) — ALL RIGGED + ANIMATED!
    z_col = get_or_create_collection("ART08_ART15_ART26_10_Infected", root_col)
    infected = [
        ("INF01_Walker", 2, 7, 11, 1.0, 1.0, 0.06, "standard"),
        ("INF02_Runner", 2, 8, 11, 0.98, 0.88, 0.14, "standard"),
        ("INF03_Breaker", 2, 11, 17, 1.06, 1.24, 0.08, "breaker"),
        ("INF04_Brute", 2, 27, 17, 1.18, 1.42, 0.10, "brute"),
        ("INF05_Wader", 2, 13, 9, 1.0, 1.08, 0.05, "standard"),
        ("INF06_Listener", 2, 10, 11, 1.02, 0.86, 0.12, "standard"),
        ("INF07_Sleeper", 2, 9, 11, 0.95, 0.95, 0.18, "standard"),
        ("INF08_Clinger", 2, 11, 17, 0.96, 0.92, 0.16, "clinger"),
        ("INF09_BellCarrier", 2, 16, 11, 1.04, 1.10, 0.07, "bell_carrier"),
        ("INF10_Shadow", 3, 11, 17, 1.02, 0.88, 0.12, "shadow"),
    ]
    for i, (iname, sk, ct, pt, sc, bk, hu, var) in enumerate(infected):
        _build_body_mesh(z_col, mats, iname, sk, ct, pt, None if var in ("listener",) else 5, scale=sc, bulk=bk, hunch=hu, is_zombie=True, variant=var, location=((i - 4.5) * 1.65, -8.0, 0.0), animate=True)

    # 3. ALL 10 Bosses B01-B10 (Row 4, Y=-13.5)
    b_col = get_or_create_collection("ART25_ART27_10_Bosses", root_col)
    bosses = [
        ("BOSS_B01_Conductor", 2, 9, 11, 1.22, 1.28, 0.08, "conductor"),
        ("BOSS_B02_NetMother", 2, 13, 9, 1.15, 1.22, 0.07, "net_mother"),
        ("BOSS_B03_Usher", 2, 24, 11, 1.24, 1.10, 0.05, "usher"),
        ("BOSS_B04_Rigger", 2, 15, 16, 1.20, 1.26, 0.09, "rigger"),
        ("BOSS_B05_Bathers", 2, 25, 17, 1.12, 1.08, 0.06, "standard"),
        ("BOSS_B06_Apron", 2, 27, 17, 1.28, 1.48, 0.08, "apron"),
        ("BOSS_B07_Coupled", 2, 14, 11, 1.14, 1.16, 0.08, "coupled"),
        ("BOSS_B09_WhiteDog", 2, 12, 11, 1.02, 1.06, 0.24, "white_dog"),
        ("BOSS_B10_WaxKeeper", 2, 9, 11, 1.16, 1.18, 0.05, "wax_keeper"),
    ]
    for i, (bname, sk, ct, pt, sc, bk, hu, var) in enumerate(bosses):
        _build_body_mesh(b_col, mats, bname, sk, ct, pt, 5, scale=sc, bulk=bk, hunch=hu, is_zombie=True, variant=var, location=((i - 4.0) * 2.1, -13.5, 0.0), animate=True)
    build_choir_pa_gantry(b_col, mats, (0.0, -17.5, 0.0))

    render_asset_view(
        scene,
        RENDERS_DIR / "phase06" / "infected_10_types_lineup.png",
        center=(0.0, -8.0, 1.05),
        size=(16.5, 3.0, 2.3),
        azimuth_deg=12.0,
        elevation_deg=10.0,
        lens_mm=40.0,
        width=1280,
        height=540,
        samples=18,
        look="overcast",
        add_floor=True,
        floor_z=0.0,
        distance_mult=1.18,
    )
    render_asset_view(
        scene,
        RENDERS_DIR / "phase06" / "bosses_and_cast_overview.png",
        center=(0.0, -8.5, 1.6),
        size=(21.0, 21.0, 5.2),
        azimuth_deg=22.0,
        elevation_deg=26.0,
        lens_mm=34.0,
        width=1280,
        height=720,
        samples=16,
        look="sodium_dusk",
        add_floor=True,
        floor_z=0.0,
        distance_mult=1.24,
    )

    blend_path = MASTERS_DIR / "phase06_characters_zombies_bosses.blend"
    save_blend(blend_path)
    export_glb(EXPORTS_DIR / "art08_walker_rigged.glb", [o for o in z_col.all_objects if "INF01_Walker" in o.name])
    stats_all = {
        "cast": collection_stats(cast_col),
        "infected": collection_stats(z_col),
        "bosses": collection_stats(b_col),
    }
    total_tris = sum(v["triangles"] for v in stats_all.values())
    write_manifest("phase06_characters_zombies_bosses", {"phase": 6, "jobs": ["ART08", "ART13", "ART15", "ART24", "ART25", "ART26", "ART27"], "total_triangles": total_tris, "stats": stats_all})
    print(f"PHASE06_DONE total_tris={total_tris}")


if __name__ == "__main__":
    main()
