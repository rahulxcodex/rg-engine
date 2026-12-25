"""Phase 3 (ART05, ART06, ART18) — Consumables, Throwables, Core Pickups, Gear & Throw/Use Mechanics.

Builds high-detail world, open/spent, and fracture/state masters for ALL consumables,
throwables, field gear, crafting components, and wearables in Second Bell, plus full
60 fps throw-arc / pin-pull / spoon-flyoff / shatter / medkit-open / plate-crack animations.
"""

from __future__ import annotations

import math
import sys
from pathlib import Path
from typing import Dict, List

import bmesh
import bpy

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from blender.pipeline.materials_lib import get_material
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
    export_glb,
    finalize_bmesh,
    get_or_create_collection,
    save_blend,
    set_obj_action_keys,
    set_pose_action_keys,
    write_manifest,
)
from blender.pipeline.studio_lookdev import render_asset_view


def _prop_mats():
    return [
        get_material("enamel_red"),      # 0
        get_material("ceramic_white"),   # 1
        get_material("steel"),           # 2
        get_material("gunmetal"),        # 3
        get_material("safety_orange"),   # 4
        get_material("canvas_olive"),    # 5
        get_material("cardboard"),       # 6
        get_material("rubber"),          # 7
        get_material("glass_green"),     # 8
        get_material("glass_amber"),     # 9
        get_material("glass_clear"),     # 10
        get_material("brass"),           # 11
        get_material("copper"),          # 12
        get_material("bandage"),         # 13
        get_material("leather"),         # 14
        get_material("polymer_dark"),    # 15
        get_material("paint_splash"),    # 16
        get_material("chalk"),           # 17
        get_material("emissive_cyan"),   # 18
        get_material("emissive_red"),    # 19
        get_material("enamel_green"),    # 20
        get_material("enamel_blue"),     # 21
        get_material("cloth_cream"),     # 22
        get_material("safety_yellow"),   # 23
        get_material("rain_shell"),      # 24
        get_material("timber"),          # 25
    ]


def build_medkit(col, mats, x: float, y: float):
    base = bmesh.new()
    bm_add_beveled_box(base, (0, 0, 0.065), (0.34, 0.24, 0.13), bevel=0.018, segments=4, mat_idx=0)
    bm_add_beveled_box(base, (0, -0.122, 0.068), (0.09, 0.008, 0.026), bevel=0.002, segments=2, mat_idx=1)
    bm_add_beveled_box(base, (0, -0.122, 0.068), (0.026, 0.008, 0.09), bevel=0.002, segments=2, mat_idx=1)
    # Interior molded compartments + bandages + antiseptic bottle
    bm_add_beveled_box(base, (-0.08, 0.0, 0.09), (0.11, 0.14, 0.06), bevel=0.008, segments=2, mat_idx=13)
    bm_add_cylinder(base, (0.07, 0.0, 0.095), 0.032, 0.032, 0.09, segments=20, mat_idx=9)
    for lx in (-0.11, 0.11):
        bm_add_beveled_box(base, (lx, -0.124, 0.128), (0.036, 0.016, 0.044), bevel=0.004, segments=2, mat_idx=2)

    lid = bmesh.new()
    bm_add_beveled_box(lid, (0, -0.12, 0.025), (0.348, 0.248, 0.052), bevel=0.014, segments=4, mat_idx=1)
    bm_add_beveled_box(lid, (0, -0.12, 0.053), (0.09, 0.028, 0.006), bevel=0.001, segments=2, mat_idx=0)
    bm_add_beveled_box(lid, (0, -0.12, 0.053), (0.028, 0.09, 0.006), bevel=0.001, segments=2, mat_idx=0)
    bm_add_tube_points(lid, [(-0.07, -0.02, 0.052), (-0.06, -0.02, 0.088), (0.06, -0.02, 0.088), (0.07, -0.02, 0.052)], [0.010, 0.012, 0.012, 0.010], segments=14, mat_idx=20)

    arm = create_armature("ART05_Medkit_Rig", [("Root", (0, 0, 0), (0, 0, 0.1), None), ("LidHinge", (0, 0.12, 0.13), (0, 0.12, 0.18), "Root")], col)
    arm.location = (x, y, 0.0)
    base_o = finalize_bmesh(base, "ART05_Medkit_Base", col, mats, auto_uv=True)
    base_o.location = (x, y, 0.0)
    lid_o = finalize_bmesh(lid, "ART05_Medkit_Lid", col, mats, auto_uv=True)
    lid_o.location = (x, y + 0.12, 0.13)
    bind_rigid_to_bone(base_o, arm, "Root")
    bind_rigid_to_bone(lid_o, arm, "LidHinge")
    set_pose_action_keys(arm, "ART05_Medkit_Use_Open", {
        1: {"LidHinge": (None, (0, 0, 0))},
        24: {"LidHinge": (None, (-1.85, 0, 0))},
        90: {"LidHinge": (None, (-1.85, 0, 0))},
        120: {"LidHinge": (None, (0, 0, 0))},
    })


def build_ammo_carton(col, mats, x: float, y: float):
    bm = bmesh.new()
    bm_add_beveled_box(bm, (0, 0, 0.085), (0.30, 0.19, 0.17), bevel=0.008, segments=3, mat_idx=6)
    bm_add_beveled_box(bm, (0, 0, 0.175), (0.308, 0.198, 0.036), rot_euler=(-0.18, 0, 0), bevel=0.005, segments=2, mat_idx=22)
    bm_add_beveled_box(bm, (0, -0.098, 0.082), (0.16, 0.006, 0.075), bevel=0.001, segments=1, mat_idx=1)
    for tx in (-0.105, 0.105):
        bm_add_beveled_box(bm, (tx, 0, 0.092), (0.022, 0.20, 0.178), bevel=0.003, segments=2, mat_idx=5)
    # Visible brass rows peeking under lifted flap
    for rx in range(5):
        for ry in range(3):
            bm_add_cylinder(bm, (-0.06 + rx * 0.03, -0.04 + ry * 0.035, 0.165), 0.006, 0.006, 0.036, segments=12, mat_idx=11)
    obj = finalize_bmesh(bm, "ART05_AmmoCarton_Open", col, mats, auto_uv=True)
    obj.location = (x, y, 0.0)


def build_olive_pack(col, mats, x: float, y: float):
    bm = bmesh.new()
    bm_add_beveled_box(bm, (0, 0, 0.25), (0.38, 0.23, 0.50), bevel=0.055, segments=5, mat_idx=5)
    bm_add_beveled_box(bm, (0, -0.13, 0.13), (0.31, 0.11, 0.22), bevel=0.032, segments=4, mat_idx=5)
    bm_add_beveled_box(bm, (0, -0.125, 0.36), (0.30, 0.08, 0.15), bevel=0.024, segments=4, mat_idx=5)
    bm_add_beveled_box(bm, (0, -0.10, 0.48), (0.36, 0.24, 0.09), bevel=0.03, segments=4, mat_idx=7)
    for sx in (-0.11, 0.11):
        bm_add_beveled_box(bm, (sx, -0.165, 0.34), (0.04, 0.024, 0.28), bevel=0.005, segments=2, mat_idx=7)
        bm_add_beveled_box(bm, (sx, -0.180, 0.30), (0.052, 0.022, 0.048), bevel=0.005, segments=2, mat_idx=2)
        bm_add_beveled_box(bm, (sx, 0.13, 0.26), (0.075, 0.055, 0.42), bevel=0.022, segments=3, mat_idx=7)
    for sx in (-0.21, 0.21):
        bm_add_beveled_box(bm, (sx, 0.0, 0.17), (0.085, 0.19, 0.25), bevel=0.026, segments=4, mat_idx=5)
    bm_add_tube_points(bm, [(-0.07, 0.0, 0.50), (-0.06, 0.0, 0.56), (0.06, 0.0, 0.56), (0.07, 0.0, 0.50)], [0.014, 0.014, 0.014, 0.014], segments=12, mat_idx=7)
    obj = finalize_bmesh(bm, "ART05_OlivePack", col, mats, auto_uv=True)
    obj.location = (x, y, 0.0)


def build_grenade_rig(col, mats, name: str, kind: str, x: float, y: float):
    body = bmesh.new()
    if kind == "frag":
        # M67-style segmented pineapple/fragmentation sphere body
        bm_add_sphere(body, (0, 0, 0.075), (0.044, 0.044, 0.056), u_segments=28, v_segments=20, mat_idx=5)
        for ri in range(4):
            z = 0.042 + ri * 0.020
            r = 0.045 * math.sin((ri + 1.0) / 5.0 * math.pi)
            bm_add_torus(body, (0, 0, z), r, 0.0045, major_seg=24, minor_seg=8, mat_idx=3)
        bm_add_cylinder(body, (0, 0, 0.132), 0.018, 0.016, 0.032, segments=20, mat_idx=2)
    elif kind == "smoke":
        bm_add_cylinder(body, (0, 0, 0.095), 0.036, 0.036, 0.19, segments=28, mat_idx=20, bevel_cap=0.004)
        for z in (0.012, 0.178):
            bm_add_cylinder(body, (0, 0, z), 0.0385, 0.0385, 0.012, segments=28, mat_idx=2)
        bm_add_cylinder(body, (0, 0, 0.095), 0.0372, 0.0372, 0.048, segments=28, mat_idx=1)
        bm_add_cylinder(body, (0, 0, 0.198), 0.016, 0.016, 0.028, segments=20, mat_idx=3)
    else:  # stun
        bm_add_cylinder(body, (0, 0, 0.085), 0.030, 0.030, 0.17, segments=28, mat_idx=3, bevel_cap=0.004)
        for vi in range(6):
            ang = vi * math.pi / 3.0
            bm_add_cylinder(body, (math.cos(ang) * 0.031, math.sin(ang) * 0.031, 0.085), 0.006, 0.006, 0.012, segments=10, rot_euler=(math.pi / 2, 0, ang + math.pi / 2), mat_idx=1)
        bm_add_cylinder(body, (0, 0, 0.178), 0.016, 0.016, 0.026, segments=20, mat_idx=2)

    spoon = bmesh.new()
    top_z = 0.21 if kind == "smoke" else (0.19 if kind == "stun" else 0.148)
    bm_add_beveled_box(spoon, (0.024, 0, top_z), (0.056, 0.018, 0.006), bevel=0.0015, segments=2, mat_idx=2)
    bm_add_beveled_box(spoon, (0.048, 0, top_z - 0.052), (0.006, 0.018, 0.102), rot_euler=(0, 0.06, 0), bevel=0.0015, segments=2, mat_idx=2)

    pin = bmesh.new()
    bm_add_torus(pin, (-0.028, 0, top_z - 0.010), 0.018, 0.0024, major_seg=24, minor_seg=10, rot_euler=(math.pi / 2, 0, 0), mat_idx=11)
    bm_add_cylinder(pin, (-0.006, 0, top_z - 0.010), 0.0025, 0.0025, 0.032, segments=12, rot_euler=(0, math.pi / 2, 0), mat_idx=2)

    arm = create_armature(f"{name}_Rig", [("Body", (0, 0, 0), (0, 0, 0.12), None), ("Pin", (-0.02, 0, top_z - 0.01), (-0.05, 0, top_z - 0.01), "Body"), ("Spoon", (0.02, 0, top_z), (0.05, 0, top_z), "Body")], col)
    arm.location = (x, y, 0.0)
    for mesh_bm, part_name, bname in ((body, "Body", "Body"), (spoon, "Spoon", "Spoon"), (pin, "Pin", "Pin")):
        po = finalize_bmesh(mesh_bm, f"{name}_{part_name}", col, mats, auto_uv=True)
        po.location = (x, y, 0.0)
        bind_rigid_to_bone(po, arm, bname)

    # Full throw mechanics clip: Preview hold -> pin pull -> release -> spoon flyoff -> parabolic bounce!
    set_pose_action_keys(arm, f"{name}_Throw_Mechanics", {
        1: {"Body": ((0, 0, 0), (0, 0, 0)), "Pin": ((0, 0, 0), (0, 0, 0)), "Spoon": ((0, 0, 0), (0, 0, 0))},
        18: {"Pin": ((-0.12, -0.04, 0.03), (0, 0.8, 0))},
        28: {"Body": ((0, -0.18, 0.14), (-0.55, 0, 0))},
        36: {"Body": ((0, 0.45, 0.42), (0.65, 0, 0.2)), "Spoon": ((0.28, -0.20, 0.25), (3.2, 1.4, 0))},
        56: {"Body": ((0, 1.65, 0.85), (2.4, 0.5, 0.8)), "Spoon": ((0.55, -0.42, -0.10), (7.5, 3.0, 0))},
        74: {"Body": ((0, 2.55, 0.02), (4.8, 1.2, 1.4))},
        78: {"Body": ((0, 2.82, 0.18), (5.9, 1.8, 1.7))},
        88: {"Body": ((0, 3.05, 0.02), (6.28, 2.0, 2.1))},
    }, markers={18: "PIN_PULL", 36: "RELEASE_SPOON_FLYOFF", 74: "FIRST_BOUNCE", 78: "DETONATE_78T"})


def build_bottle_shatter(col, mats, x: float, y: float):
    """Pre-fractured glass bottle with intact & shatter animation."""
    bm = bmesh.new()
    pts = [(0, 0, 0.0), (0, 0, 0.01), (0, 0, 0.12), (0, 0, 0.175), (0, 0, 0.255), (0, 0, 0.265)]
    bm_add_tube_points(bm, pts, [0.038, 0.041, 0.040, 0.021, 0.015, 0.017], segments=24, mat_idx=8)
    bm_add_cylinder(bm, (0, 0, 0.10), 0.0412, 0.0412, 0.068, segments=24, mat_idx=22)
    obj = finalize_bmesh(bm, "ART18_Bottle_Intact", col, mats, auto_uv=True)
    obj.location = (x, y, 0.0)

    # Exploding glass shards ring for impact shatter demo
    for si in range(8):
        ang = si * math.pi / 4.0
        sbm = bmesh.new()
        bm_add_beveled_box(sbm, (0, 0, 0), (0.022, 0.005, 0.038), rot_euler=(0.3, si * 0.4, ang), bevel=0.0005, segments=1, mat_idx=8)
        so = finalize_bmesh(sbm, f"ART18_BottleShard_{si}", col, mats, auto_uv=True)
        so.location = (x + math.cos(ang) * 0.08, y + math.sin(ang) * 0.08, 0.018)
        set_obj_action_keys(so, f"ART18_Shard_{si}_Burst", {
            1: {"location": (x + math.cos(ang) * 0.09, y + math.sin(ang) * 0.09, 0.018)},
            14: {"location": (x + math.cos(ang) * 0.35, y + math.sin(ang) * 0.35, 0.02)},
        })


def build_core_and_utility_props(col, mats) -> None:
    # Armor plate (intact + cracked state)
    for idx, (label, crack) in enumerate((("Intact", False), ("Cracked", True))):
        bm = bmesh.new()
        bm_add_beveled_box(bm, (0, 0, 0.18), (0.25, 0.028, 0.31), bevel=0.014, segments=4, mat_idx=3)
        bm_add_beveled_box(bm, (0, 0, 0.18), (0.22, 0.032, 0.28), bevel=0.006, segments=2, mat_idx=5)
        if crack:
            for ci in range(4):
                bm_add_beveled_box(bm, (-0.04 + ci * 0.025, -0.018, 0.15 + ci * 0.02), (0.008, 0.008, 0.085), rot_euler=(0, 0.55 - ci * 0.3, 0), bevel=0.001, segments=1, mat_idx=1)
        o = finalize_bmesh(bm, f"ART06_ArmorPlate_{label}", col, mats, auto_uv=True)
        o.location = (-0.85 + idx * 0.34, 0.65, 0.0)

    # Boost injector
    bm = bmesh.new()
    bm_add_cylinder(bm, (0, 0, 0.075), 0.018, 0.018, 0.145, segments=24, mat_idx=1, bevel_cap=0.004)
    bm_add_cylinder(bm, (0, 0, 0.155), 0.019, 0.015, 0.032, segments=24, mat_idx=4)
    bm_add_cylinder(bm, (0, 0, 0.085), 0.019, 0.019, 0.045, segments=24, mat_idx=18)
    o = finalize_bmesh(bm, "ART06_Boost_Injector", col, mats, auto_uv=True)
    o.location = (-0.12, 0.65, 0.0)

    # Weapon Case (hinged lid, twin latches, foam interior)
    cbase = bmesh.new()
    bm_add_beveled_box(cbase, (0, 0, 0.075), (0.96, 0.36, 0.15), bevel=0.018, segments=4, mat_idx=4)
    bm_add_beveled_box(cbase, (0, 0, 0.12), (0.90, 0.30, 0.06), bevel=0.006, segments=2, mat_idx=7)
    for lx in (-0.30, 0.30):
        bm_add_beveled_box(cbase, (lx, -0.184, 0.12), (0.07, 0.022, 0.056), bevel=0.004, segments=2, mat_idx=15)
    clid = bmesh.new()
    bm_add_beveled_box(clid, (0, -0.18, 0.026), (0.965, 0.365, 0.052), bevel=0.016, segments=4, mat_idx=4)
    carm = create_armature("ART06_WeaponCase_Rig", [("Root", (0, 0, 0), (0, 0, 0.1), None), ("Lid", (0, 0.18, 0.15), (0, 0.18, 0.2), "Root")], col)
    carm.location = (0.72, 0.65, 0.0)
    cb_o = finalize_bmesh(cbase, "ART06_WeaponCase_Base", col, mats, auto_uv=True)
    cb_o.location = (0.72, 0.65, 0.0)
    cl_o = finalize_bmesh(clid, "ART06_WeaponCase_Lid", col, mats, auto_uv=True)
    cl_o.location = (0.72, 0.65 + 0.18, 0.15)
    bind_rigid_to_bone(cb_o, carm, "Root")
    bind_rigid_to_bone(cl_o, carm, "Lid")
    set_pose_action_keys(carm, "ART06_WeaponCase_Open", {1: {"Lid": (None, (0, 0, 0))}, 28: {"Lid": (None, (-1.9, 0, 0))}})

    # Row of ART18 Consumables, Throwables, Crafting & Field Gear
    items = [
        ("TinDecoy", 0, "cyl", 2, (0.04, 0.11)),
        ("ChalkPouch", 1, "box", 17, (0.11, 0.12)),
        ("ColdFlareStick", 2, "cyl", 18, (0.015, 0.22)),
        ("PaintPot", 3, "cyl", 16, (0.058, 0.125)),
        ("FieldWrap", 4, "cyl", 13, (0.036, 0.08)),
        ("Antiseptic", 5, "cyl", 9, (0.028, 0.11)),
        ("TraumaPad", 6, "box", 13, (0.14, 0.035)),
        ("RationTin", 7, "box", 5, (0.14, 0.065)),
        ("WaterFlask", 8, "cyl", 21, (0.044, 0.20)),
        ("WaterFilter", 9, "cyl", 15, (0.032, 0.13)),
        ("HeatingSachet", 10, "box", 4, (0.11, 0.022)),
        ("CoffeeMug", 11, "mug", 20, (0.042, 0.095)),
        ("FuelCan", 12, "can", 0, (0.18, 0.34)),
        ("ScrapBundle", 13, "box", 3, (0.14, 0.08)),
        ("ClothRoll", 14, "cyl", 22, (0.055, 0.16)),
        ("ResinJar", 15, "cyl", 9, (0.042, 0.11)),
        ("WireSpool", 16, "torus", 12, (0.065, 0.022)),
        ("BatteryCell", 17, "box", 23, (0.18, 0.16)),
        ("HoodedLamp", 18, "cyl", 23, (0.062, 0.22)),
        ("SurveyLens", 19, "cyl", 11, (0.038, 0.14)),
        ("DoorBrace", 20, "box", 2, (0.28, 0.045)),
        ("ShiftToken", 21, "cyl", 11, (0.024, 0.008)),
    ]
    for name, idx, shape, midx, dims in items:
        row = idx // 8
        ci = idx % 8
        px = -1.4 + ci * 0.42
        py = -0.65 - row * 0.42
        bm = bmesh.new()
        if shape == "cyl":
            r, h = dims
            bm_add_cylinder(bm, (0, 0, h * 0.5), r, r, h, segments=28, mat_idx=midx, bevel_cap=min(0.004, h * 0.1))
            bm_add_cylinder(bm, (0, 0, h + 0.01), r * 0.55, r * 0.55, 0.022, segments=20, mat_idx=2)
        elif shape == "box":
            w, h = dims
            bm_add_beveled_box(bm, (0, 0, h * 0.5), (w, w * 0.78, h), bevel=min(0.010, h * 0.2), segments=3, mat_idx=midx)
        elif shape == "mug":
            r, h = dims
            bm_add_cylinder(bm, (0, 0, h * 0.5), r, r, h, segments=28, mat_idx=midx, bevel_cap=0.004)
            bm_add_torus(bm, (r + 0.015, 0, h * 0.52), 0.024, 0.006, major_seg=20, minor_seg=10, rot_euler=(math.pi / 2, 0, 0), mat_idx=midx)
        elif shape == "can":
            w, h = dims
            bm_add_beveled_box(bm, (0, 0, h * 0.5), (w, w * 0.65, h), bevel=0.018, segments=4, mat_idx=midx)
            bm_add_beveled_box(bm, (0, 0, h + 0.02), (w * 0.65, 0.032, 0.036), bevel=0.006, segments=2, mat_idx=2)
        elif shape == "torus":
            r, mr = dims
            bm_add_torus(bm, (0, 0, mr + 0.02), r, mr, major_seg=28, minor_seg=12, mat_idx=midx)
        o = finalize_bmesh(bm, f"ART18_{name}", col, mats, auto_uv=True)
        o.location = (px, py, 0.0)


def main() -> None:
    scene = clear_scene()
    col = get_or_create_collection("Phase03_Consumables_Throwables")
    mats = _prop_mats()

    build_medkit(col, mats, -1.0, 0.0)
    build_ammo_carton(col, mats, -0.48, 0.0)
    build_olive_pack(col, mats, 0.08, 0.0)
    build_grenade_rig(col, mats, "ART06_Frag", "frag", 0.58, 0.0)
    build_grenade_rig(col, mats, "ART05_Smoke", "smoke", 0.88, 0.0)
    build_grenade_rig(col, mats, "ART06_Stun", "stun", 1.18, 0.0)
    build_bottle_shatter(col, mats, 1.54, 0.0)
    build_core_and_utility_props(col, mats)

    stats = collection_stats(col)
    print("PHASE03_STATS:", stats)

    render_asset_view(
        scene,
        RENDERS_DIR / "phase03" / "consumables_throwables_gallery.png",
        center=(0.15, -0.25, 0.16),
        size=(3.5, 2.5, 0.65),
        azimuth_deg=-22.0,
        elevation_deg=32.0,
        lens_mm=42.0,
        width=1280,
        height=720,
        samples=16,
        look="studio",
        distance_mult=1.22,
    )
    render_asset_view(
        scene,
        RENDERS_DIR / "phase03" / "throwables_closeup.png",
        center=(0.98, 0.0, 0.12),
        size=(1.15, 0.45, 0.35),
        azimuth_deg=-30.0,
        elevation_deg=18.0,
        lens_mm=55.0,
        width=960,
        height=540,
        samples=20,
        look="studio",
        distance_mult=1.35,
    )

    blend_path = MASTERS_DIR / "phase03_consumables_throwables.blend"
    save_blend(blend_path)
    export_glb(EXPORTS_DIR / "phase03_core_pickups.glb", [o for o in col.all_objects if "ART05" in o.name or "ART06" in o.name])
    write_manifest("phase03_consumables_throwables", {"phase": 3, "jobs": ["ART05", "ART06", "ART18"], "stats": stats})


if __name__ == "__main__":
    main()
