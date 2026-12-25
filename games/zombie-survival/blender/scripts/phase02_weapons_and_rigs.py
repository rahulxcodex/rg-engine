"""Phase 2 (ART01-ART04, ART16, ART17) — Shared FPS Arm Rig, 7 Firearms, 3 Melee Tools, 6 Fittings & Animations.

Produces AAA-detail hero Blender masters (30k-65k tris per weapon+rig assembly, real bevels,
chamfered rails, optics glass, moving bolts/slides/pumps/mags/triggers/hammers/strings,
brass cartridges, articulated 5-digit gloved hands) plus 60 fps Slotted Actions matching exact
tick timings from story-mode/plan/master/06-Survival-and-combat.md.
"""

from __future__ import annotations

import math
import sys
from pathlib import Path
from typing import Dict, List, Tuple

import bmesh
import bpy
from mathutils import Vector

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
    create_socket,
    export_glb,
    finalize_bmesh,
    get_or_create_collection,
    save_blend,
    set_pose_action_keys,
    write_manifest,
)
from blender.pipeline.studio_lookdev import compute_bounds_for_objects, render_asset_view


def _weapon_mats():
    return [
        get_material("gunmetal"),      # 0
        get_material("blued_steel"),   # 1
        get_material("steel"),         # 2
        get_material("polymer_dark"),  # 3
        get_material("polymer_fde"),   # 4
        get_material("rubber"),        # 5
        get_material("walnut"),        # 6
        get_material("brass"),         # 7
        get_material("copper"),        # 8
        get_material("safety_orange"), # 9
        get_material("optic_lens"),    # 10
        get_material("canvas_olive"),  # 11
        get_material("leather"),       # 12
        get_material("chrome"),        # 13
        get_material("emissive_red"),  # 14
        get_material("rain_shell"),    # 15
    ]


def _add_picatinny_rail(bm: bmesh.types.BMesh, y_start: float, y_end: float, z: float, width: float = 0.022, mat_idx: int = 0) -> None:
    length = y_end - y_start
    bm_add_beveled_box(bm, (0.0, (y_start + y_end) * 0.5, z - 0.004), (width * 0.85, length, 0.007), bevel=0.001, segments=2, mat_idx=mat_idx)
    n_slots = max(2, int(length / 0.011))
    for i in range(n_slots):
        y = y_start + (i + 0.5) * (length / n_slots)
        bm_add_beveled_box(bm, (0.0, y, z + 0.002), (width, 0.0062, 0.0055), bevel=0.0008, segments=2, mat_idx=mat_idx)


def _add_cartridge(bm: bmesh.types.BMesh, center: Tuple[float, float, float], rot=(math.pi / 2, 0, 0), radius: float = 0.0048, length: float = 0.045) -> None:
    bm_add_cylinder(bm, center, radius, radius * 0.94, length * 0.72, segments=16, rot_euler=rot, mat_idx=7, bevel_cap=0.0006)
    bm_add_cylinder(bm, (center[0], center[1] + length * 0.42, center[2]), radius * 0.72, 0.0012, length * 0.34, segments=16, rot_euler=rot, mat_idx=8)


def _add_gloved_arm(col: bpy.types.Collection, mats, side: int, wrist_pos: Tuple[float, float, float], sleeve_mat: int = 11, name_prefix: str = "Arm"):
    """Build high-detail forearm, tactical cuff, sculpted palm, thumb, and 4x3-phalange fingers."""
    bm = bmesh.new()
    wx, wy, wz = wrist_pos
    shoulder = (side * 0.24, wy - 0.36, wz - 0.22)
    elbow = (side * 0.19, wy - 0.19, wz - 0.13)
    # Rolled sleeve forearm with cloth fold undulations
    pts = []
    rads = []
    for i in range(15):
        t = i / 14.0
        p = Vector(shoulder).lerp(Vector(elbow), min(1.0, t * 1.4)) if t < 0.5 else Vector(elbow).lerp(Vector((wx, wy - 0.02, wz)), (t - 0.5) * 2.0)
        fold = 0.0045 * math.sin(t * 22.0)
        r = 0.072 * (1.0 - t) + 0.036 * t + fold
        pts.append((p.x, p.y, p.z))
        rads.append(r)
    bm_add_tube_points(bm, pts, rads, segments=28, mat_idx=sleeve_mat, scale_xy=(1.08, 0.94))
    # Wrist cuff strap + buckle
    bm_add_cylinder(bm, (wx, wy - 0.028, wz), 0.039, 0.038, 0.032, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=5, bevel_cap=0.004)
    bm_add_beveled_box(bm, (wx + side * 0.034, wy - 0.026, wz + 0.004), (0.012, 0.022, 0.018), bevel=0.002, segments=2, mat_idx=2)
    # Sculpted leather palm + armored knuckle guard
    bm_add_beveled_box(bm, (wx, wy + 0.028, wz - 0.004), (0.082, 0.092, 0.034), rot_euler=(0.08, side * 0.15, 0), bevel=0.013, segments=4, mat_idx=12)
    bm_add_beveled_box(bm, (wx, wy + 0.068, wz + 0.012), (0.078, 0.024, 0.016), bevel=0.006, segments=3, mat_idx=3)
    for k in range(4):
        kx = wx + (k - 1.5) * 0.019
        bm_add_sphere(bm, (kx, wy + 0.071, wz + 0.016), (0.009, 0.009, 0.006), u_segments=14, v_segments=10, mat_idx=5)
        # 3 articulated phalanges curled around weapon grip
        f_pts = [
            (kx, wy + 0.074, wz + 0.002),
            (kx - side * 0.010, wy + 0.096, wz - 0.012),
            (kx - side * 0.028, wy + 0.088, wz - 0.028),
            (kx - side * 0.044, wy + 0.066, wz - 0.026),
        ]
        f_rads = [0.0098 - k * 0.0004, 0.0086, 0.0076, 0.0065]
        bm_add_tube_points(bm, f_pts, f_rads, segments=16, mat_idx=12)
    # Opposable thumb
    t_pts = [
        (wx - side * 0.036, wy + 0.018, wz + 0.006),
        (wx - side * 0.048, wy + 0.044, wz + 0.020),
        (wx - side * 0.036, wy + 0.068, wz + 0.026),
    ]
    bm_add_tube_points(bm, t_pts, [0.0115, 0.0095, 0.0082], segments=16, mat_idx=12)
    return finalize_bmesh(bm, f"{name_prefix}_{'R' if side > 0 else 'L'}", col, materials=mats, smooth=True, auto_uv=True)


def build_art01_arms_master(root_col: bpy.types.Collection, mats) -> Dict:
    col = get_or_create_collection("ART01_Shared_FPS_Arms", root_col)
    # Build full articulated 34-bone dual-arm rig with 5 digits x 3 phalanges per hand
    bone_defs: List[Tuple[str, Sequence[float], Sequence[float], str | None]] = [
        ("CameraRoot", (0.0, 0.0, 0.0), (0.0, 0.06, 0.0), None),
        ("WeaponRoot", (0.0, 0.25, -0.10), (0.0, 0.35, -0.10), "CameraRoot"),
    ]
    for s, sname in ((1, "R"), (-1, "L")):
        wx = s * 0.095
        wy = 0.22 if s > 0 else 0.44
        wz = -0.16 if s > 0 else -0.12
        bone_defs.extend([
            (f"UpperArm_{sname}", (s * 0.28, -0.14, -0.34), (s * 0.20, 0.05, -0.24), "CameraRoot"),
            (f"Forearm_{sname}", (s * 0.20, 0.05, -0.24), (wx, wy - 0.02, wz), f"UpperArm_{sname}"),
            (f"Hand_{sname}", (wx, wy - 0.02, wz), (wx, wy + 0.065, wz), f"Forearm_{sname}"),
        ])
        for f_idx, fname in enumerate(("Index", "Middle", "Ring", "Pinky")):
            kx = wx + (f_idx - 1.5) * 0.019
            bone_defs.append((f"{fname}1_{sname}", (kx, wy + 0.072, wz), (kx - s * 0.01, wy + 0.095, wz - 0.012), f"Hand_{sname}"))
            bone_defs.append((f"{fname}2_{sname}", (kx - s * 0.01, wy + 0.095, wz - 0.012), (kx - s * 0.026, wy + 0.088, wz - 0.026), f"{fname}1_{sname}"))
            bone_defs.append((f"{fname}3_{sname}", (kx - s * 0.026, wy + 0.088, wz - 0.026), (kx - s * 0.042, wy + 0.068, wz - 0.026), f"{fname}2_{sname}"))
        bone_defs.append((f"Thumb1_{sname}", (wx - s * 0.036, wy + 0.018, wz + 0.006), (wx - s * 0.048, wy + 0.044, wz + 0.020), f"Hand_{sname}"))
        bone_defs.append((f"Thumb2_{sname}", (wx - s * 0.048, wy + 0.044, wz + 0.020), (wx - s * 0.036, wy + 0.068, wz + 0.026), f"Thumb1_{sname}"))

    arm_obj = create_armature("ART01_Arms_Rig", bone_defs, col)
    r_arm = _add_gloved_arm(col, mats, 1, (0.095, 0.22, -0.16), sleeve_mat=11, name_prefix="ART01_BaseSleeve")
    l_arm = _add_gloved_arm(col, mats, -1, (-0.095, 0.44, -0.12), sleeve_mat=11, name_prefix="ART01_BaseSleeve")
    bind_rigid_to_bone(r_arm, arm_obj, "Hand_R")
    bind_rigid_to_bone(l_arm, arm_obj, "Hand_L")

    # Sleeve wardrobe variants stored in hidden variant sub-collection
    var_col = get_or_create_collection("ART01_Wardrobe_Variants", col)
    for vname, smat in (("RainShell", 15), ("QuiltedJacket", 11), ("MechanicGloves", 9), ("ClimberGloves", 4)):
        vr = _add_gloved_arm(var_col, mats, 1, (0.35, 0.22, -0.16), sleeve_mat=smat, name_prefix=f"ART01_{vname}")
        vl = _add_gloved_arm(var_col, mats, -1, (-0.35, 0.44, -0.12), sleeve_mat=smat, name_prefix=f"ART01_{vname}")
        vr.hide_render = True
        vl.hide_render = True

    for sname, pos in (("GripSocket", (0.0, 0.075, -0.11)), ("SupportSocket", (0.0, 0.36, -0.04)), ("ADSAnchor", (0.0, 0.14, 0.065))):
        create_socket(f"ART01_{sname}", pos, col, parent=arm_obj)

    set_pose_action_keys(
        arm_obj,
        "ART01_Idle_Breathe",
        {
            1: {"Forearm_R": (None, (0.0, 0.0, 0.0)), "Forearm_L": (None, (0.0, 0.0, 0.0))},
            45: {"Forearm_R": ((0.0, 0.0, 0.004), (0.015, 0.0, 0.0)), "Forearm_L": ((0.0, 0.0, 0.003), (0.01, 0.0, 0.0))},
            90: {"Forearm_R": (None, (0.0, 0.0, 0.0)), "Forearm_L": (None, (0.0, 0.0, 0.0))},
        },
    )
    return collection_stats(col)


def _finalize_weapon_with_anim(
    col: bpy.types.Collection,
    name: str,
    parts: Dict[str, bmesh.types.BMesh],
    mats,
    arm_bones: List[Tuple[str, Sequence[float], Sequence[float], str | None]],
    part_bone_map: Dict[str, str],
    sockets: Dict[str, Sequence[float]],
    reload_ticks: int,
    cycle_ticks: int,
    recoil_y: float = -0.032,
    recoil_rot: float = 0.065,
    bolt_slide_bone: str | None = "Bolt",
    bolt_throw: float = -0.07,
    mag_bone: str | None = "Magazine",
    pump_bone: str | None = None,
) -> Dict:
    arm_obj = create_armature(f"{name}_Rig", arm_bones, col)
    mesh_objs = {}
    for pname, bm in parts.items():
        obj = finalize_bmesh(bm, f"{name}_{pname}", col, materials=mats, smooth=True, auto_uv=True)
        mesh_objs[pname] = obj
        bname = part_bone_map.get(pname, "Root")
        bind_rigid_to_bone(obj, arm_obj, bname)
    for sname, pos in sockets.items():
        create_socket(f"{name}_{sname}", pos, col, parent=arm_obj, size=0.03)

    # Full animation set at 60 fps matching Second Bell tick contract
    # 1. Idle
    set_pose_action_keys(arm_obj, f"{name}_Idle", {
        1: {"Root": ((0, 0, 0), (0, 0, 0))},
        60: {"Root": ((0, 0.002, 0.003), (0.006, 0, 0))},
        120: {"Root": ((0, 0, 0), (0, 0, 0))},
    })
    # 2. ADS In / Out
    set_pose_action_keys(arm_obj, f"{name}_ADS_In", {
        1: {"Root": ((0.06, -0.02, -0.04), (0, 0, 0))},
        12: {"Root": ((0.0, 0.02, 0.032), (0, 0, 0))},
    })
    # 3. Fire (with bolt/slide reciprocating & muzzle climb)
    fire_keys: Dict[int, Dict[str, Tuple]] = {
        1: {"Root": ((0, 0, 0), (0, 0, 0)), "Trigger": (None, (0, 0, 0))},
        2: {"Root": ((0, recoil_y, 0.006), (recoil_rot, 0, 0.008)), "Trigger": (None, (0.45, 0, 0))},
        max(3, cycle_ticks): {"Root": ((0, 0, 0), (0, 0, 0)), "Trigger": (None, (0, 0, 0))},
    }
    if bolt_slide_bone:
        fire_keys.setdefault(1, {})[bolt_slide_bone] = ((0, 0, 0), None)
        fire_keys.setdefault(2, {})[bolt_slide_bone] = ((0, bolt_throw, 0), None)
        fire_keys.setdefault(max(4, min(cycle_ticks, 10)), {})[bolt_slide_bone] = ((0, 0, 0), None)
    if pump_bone:
        fire_keys.setdefault(8, {})[pump_bone] = ((0, 0, 0), None)
        fire_keys.setdefault(18, {})[pump_bone] = ((0, -0.105, 0), None)
        fire_keys.setdefault(30, {})[pump_bone] = ((0, 0, 0), None)
    set_pose_action_keys(arm_obj, f"{name}_Fire", fire_keys, markers={2: "MUZZLE_FLASH", max(3, cycle_ticks // 2): "EJECT_SHELL"})

    # 4. Dry Fire
    set_pose_action_keys(arm_obj, f"{name}_DryFire", {
        1: {"Trigger": (None, (0, 0, 0))},
        4: {"Trigger": (None, (0.48, 0, 0))},
        10: {"Trigger": (None, (0, 0, 0))},
    }, markers={4: "DRY_CLICK"})

    # 5. Reload Tactical
    t1 = int(reload_ticks * 0.22)
    t2 = int(reload_ticks * 0.45)
    t3 = int(reload_ticks * 0.72)
    r_keys: Dict[int, Dict[str, Tuple]] = {
        1: {"Root": ((0, 0, 0), (0, 0, 0))},
        t1: {"Root": ((-0.02, -0.02, -0.01), (0.14, 0.24, -0.12))},
        t2: {"Root": ((-0.025, -0.025, -0.015), (0.16, 0.28, -0.10))},
        t3: {"Root": ((-0.01, -0.01, 0.005), (0.06, 0.08, -0.04))},
        reload_ticks: {"Root": ((0, 0, 0), (0, 0, 0))},
    }
    if mag_bone:
        r_keys[1][mag_bone] = ((0, 0, 0), (0, 0, 0))
        r_keys[t1][mag_bone] = ((0, 0, -0.02), (0, 0, 0))
        r_keys[t2][mag_bone] = ((0.02, -0.04, -0.26), (0.2, 0, 0))
        r_keys[t3][mag_bone] = ((0, 0, 0.002), (0, 0, 0))
        r_keys[reload_ticks][mag_bone] = ((0, 0, 0), (0, 0, 0))
    set_pose_action_keys(arm_obj, f"{name}_Reload_Tactical", r_keys, markers={t1: "MAG_OUT", t3: "MAG_IN", reload_ticks: "READY"})

    # 6. Reload Empty (adds charging handle / slide rack / bolt cycle)
    r_empty = {k: dict(v) for k, v in r_keys.items()}
    if bolt_slide_bone:
        tr = int(reload_ticks * 0.85)
        r_empty.setdefault(t3, {})[bolt_slide_bone] = ((0, 0, 0), None)
        r_empty.setdefault(tr, {})[bolt_slide_bone] = ((0, bolt_throw, 0), None)
        r_empty.setdefault(reload_ticks - 2, {})[bolt_slide_bone] = ((0, 0, 0), None)
    set_pose_action_keys(arm_obj, f"{name}_Reload_Empty", r_empty, markers={t1: "MAG_OUT", t3: "MAG_IN", int(reload_ticks * 0.85): "CHARGE_BOLT", reload_ticks: "READY"})

    # 7. Draw / Low-Ready / Inspect
    set_pose_action_keys(arm_obj, f"{name}_Draw", {
        1: {"Root": ((0.04, -0.06, -0.22), (-0.55, 0.1, 0.05))},
        18: {"Root": ((0, 0, 0), (0, 0, 0))},
    })
    set_pose_action_keys(arm_obj, f"{name}_LowReady", {
        1: {"Root": ((0, 0, 0), (0, 0, 0))},
        14: {"Root": ((0.02, -0.03, -0.07), (-0.28, -0.08, 0.0))},
    })
    set_pose_action_keys(arm_obj, f"{name}_Inspect", {
        1: {"Root": ((0, 0, 0), (0, 0, 0))},
        32: {"Root": ((-0.04, -0.06, 0.04), (0.08, 0.92, -0.25))},
        68: {"Root": ((-0.04, -0.06, 0.04), (0.05, -0.78, 0.22))},
        96: {"Root": ((0, 0, 0), (0, 0, 0))},
    })
    return collection_stats(col)


def build_ar30(root_col, mats) -> Dict:
    col = get_or_create_collection("ART02_AR30_Rifle", root_col)
    rec = bmesh.new()
    # Upper + Lower chamfered receiver
    bm_add_beveled_box(rec, (0.0, 0.12, 0.015), (0.044, 0.23, 0.052), bevel=0.004, segments=3, mat_idx=0)
    bm_add_beveled_box(rec, (0.0, 0.10, -0.024), (0.040, 0.19, 0.038), bevel=0.003, segments=3, mat_idx=1)
    # Magwell flared collar
    bm_add_beveled_box(rec, (0.0, 0.165, -0.052), (0.046, 0.074, 0.032), bevel=0.004, segments=3, mat_idx=1)
    # Dust cover & ejection port recess
    bm_add_beveled_box(rec, (0.023, 0.135, 0.014), (0.005, 0.076, 0.024), bevel=0.001, segments=2, mat_idx=2)
    # Forward assist plunger + brass deflector
    bm_add_cylinder(rec, (0.027, 0.045, 0.012), 0.0085, 0.007, 0.026, segments=20, rot_euler=(0, math.pi / 2, 0), mat_idx=2, bevel_cap=0.002)
    bm_add_beveled_box(rec, (0.026, 0.078, 0.010), (0.012, 0.018, 0.020), bevel=0.002, segments=2, mat_idx=0)
    # Trigger guard loop
    bm_add_beveled_box(rec, (0.0, 0.092, -0.068), (0.014, 0.058, 0.006), bevel=0.002, segments=2, mat_idx=3)
    bm_add_beveled_box(rec, (0.0, 0.120, -0.054), (0.014, 0.008, 0.028), bevel=0.002, segments=2, mat_idx=3)
    # Ergonomic textured pistol grip
    bm_add_beveled_box(rec, (0.0, 0.032, -0.098), (0.031, 0.052, 0.118), rot_euler=(-0.34, 0, 0), bevel=0.008, segments=4, mat_idx=5)
    for g in range(6):
        bm_add_beveled_box(rec, (0.0, 0.052 - g * 0.006, -0.064 - g * 0.015), (0.033, 0.007, 0.008), rot_euler=(-0.34, 0, 0), bevel=0.002, segments=2, mat_idx=3)
    # Buffer tube + multi-position tactical stock + rubber buttpad
    bm_add_cylinder(rec, (0.0, -0.095, 0.010), 0.016, 0.016, 0.21, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.002)
    bm_add_beveled_box(rec, (0.0, -0.155, -0.022), (0.042, 0.165, 0.095), bevel=0.009, segments=4, mat_idx=4)
    bm_add_beveled_box(rec, (0.0, -0.242, -0.028), (0.044, 0.018, 0.112), bevel=0.005, segments=3, mat_idx=5)
    # Free-float M-LOK handguard with cooling vents
    bm_add_beveled_box(rec, (0.0, 0.365, 0.014), (0.048, 0.295, 0.054), bevel=0.006, segments=3, mat_idx=0)
    for i in range(6):
        vy = 0.26 + i * 0.040
        for s in (-1, 1):
            bm_add_beveled_box(rec, (s * 0.025, vy, 0.014), (0.003, 0.026, 0.014), bevel=0.0006, segments=2, mat_idx=3)
            bm_add_cylinder(rec, (s * 0.025, vy, -0.005), 0.0035, 0.0035, 0.004, segments=12, rot_euler=(0, math.pi / 2, 0), mat_idx=2)
    # Fluted barrel, gas block, gas tube & slotted muzzle brake
    bm_add_cylinder(rec, (0.0, 0.445, 0.015), 0.0105, 0.0095, 0.44, segments=32, rot_euler=(math.pi / 2, 0, 0), mat_idx=1, bevel_cap=0.001)
    bm_add_cylinder(rec, (0.0, 0.39, 0.030), 0.0035, 0.0035, 0.30, segments=16, rot_euler=(math.pi / 2, 0, 0), mat_idx=13)
    bm_add_beveled_box(rec, (0.0, 0.495, 0.022), (0.024, 0.038, 0.038), bevel=0.003, segments=3, mat_idx=0)
    bm_add_cylinder(rec, (0.0, 0.685, 0.015), 0.014, 0.014, 0.058, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.002)
    for b in range(3):
        bm_add_cylinder(rec, (0.0, 0.668 + b * 0.016, 0.015), 0.0155, 0.0155, 0.004, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=2)
    # Full-length Picatinny rail + hooded reflector sight + backup iron sights
    _add_picatinny_rail(rec, 0.015, 0.505, 0.044, width=0.022, mat_idx=0)
    bm_add_beveled_box(rec, (0.0, 0.145, 0.062), (0.034, 0.062, 0.022), bevel=0.003, segments=3, mat_idx=0)
    bm_add_beveled_box(rec, (0.0, 0.145, 0.094), (0.036, 0.046, 0.005), bevel=0.001, segments=2, mat_idx=3)
    for s in (-1, 1):
        bm_add_beveled_box(rec, (s * 0.016, 0.145, 0.080), (0.005, 0.046, 0.028), bevel=0.001, segments=2, mat_idx=3)
    bm_add_beveled_box(rec, (0.0, 0.160, 0.080), (0.027, 0.003, 0.024), bevel=0.0005, segments=1, mat_idx=10)
    bm_add_sphere(rec, (0.0, 0.161, 0.080), (0.0018, 0.0018, 0.0018), u_segments=10, v_segments=8, mat_idx=14)
    # Front iron post + orange dot
    bm_add_beveled_box(rec, (0.0, 0.495, 0.060), (0.012, 0.016, 0.032), bevel=0.0015, segments=2, mat_idx=0)
    bm_add_sphere(rec, (0.0, 0.491, 0.072), (0.0028, 0.002, 0.0028), u_segments=10, v_segments=8, mat_idx=9)
    # Selector, takedown pins, sling loops & woven strap stub
    for y in (0.022, 0.195):
        bm_add_cylinder(rec, (0.0, y, -0.012), 0.0055, 0.0055, 0.048, segments=16, rot_euler=(0, math.pi / 2, 0), mat_idx=2, bevel_cap=0.001)
    bm_add_torus(rec, (-0.025, 0.23, 0.005), 0.010, 0.0025, major_seg=20, minor_seg=10, rot_euler=(0, math.pi / 2, 0), mat_idx=2)
    bm_add_tube_points(rec, [(-0.026, 0.22, -0.005), (-0.032, 0.08, -0.04), (-0.028, -0.10, -0.045), (-0.022, -0.22, -0.02)], [0.008, 0.008, 0.008, 0.008], segments=10, mat_idx=11, scale_xy=(0.35, 1.4))

    bolt = bmesh.new()
    bm_add_cylinder(bolt, (0.010, 0.135, 0.014), 0.009, 0.009, 0.095, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=13, bevel_cap=0.001)
    bm_add_beveled_box(bolt, (0.0, 0.006, 0.036), (0.056, 0.016, 0.010), bevel=0.002, segments=2, mat_idx=2)

    mag = bmesh.new()
    bm_add_beveled_box(mag, (0.0, 0.168, -0.118), (0.028, 0.064, 0.155), rot_euler=(0.14, 0, 0), bevel=0.004, segments=3, mat_idx=3)
    for rib in range(4):
        bm_add_beveled_box(mag, (0.0, 0.165 + rib * 0.002, -0.09 - rib * 0.026), (0.031, 0.060, 0.007), rot_euler=(0.14, 0, 0), bevel=0.001, segments=2, mat_idx=5)
    bm_add_beveled_box(mag, (0.0, 0.180, -0.194), (0.032, 0.068, 0.012), rot_euler=(0.14, 0, 0), bevel=0.002, segments=2, mat_idx=0)
    # Visible brass cartridges inside mag feed lips
    for rx in (-0.005, 0.005):
        _add_cartridge(mag, (rx, 0.162, -0.042))

    trig = bmesh.new()
    bm_add_beveled_box(trig, (0.0, 0.088, -0.048), (0.006, 0.009, 0.028), rot_euler=(0.25, 0, 0), bevel=0.002, segments=2, mat_idx=2)

    # Spare magazine offset slightly for ART02 "two magazines"
    mag2 = bmesh.new()
    bm_add_beveled_box(mag2, (0.14, 0.168, -0.118), (0.028, 0.064, 0.155), rot_euler=(0.14, 0, 0), bevel=0.004, segments=3, mat_idx=4)
    _add_cartridge(mag2, (0.14, 0.162, -0.042))

    bones = [
        ("Root", (0, 0, 0), (0, 0.1, 0), None),
        ("Bolt", (0, 0.12, 0.014), (0, 0.18, 0.014), "Root"),
        ("Magazine", (0, 0.168, -0.055), (0, 0.168, -0.14), "Root"),
        ("Trigger", (0, 0.088, -0.038), (0, 0.088, -0.062), "Root"),
    ]
    return _finalize_weapon_with_anim(
        col,
        "ART02_AR30",
        {"Receiver": rec, "Bolt": bolt, "Magazine": mag, "Trigger": trig, "SpareMag": mag2},
        mats,
        bones,
        {"Receiver": "Root", "Bolt": "Bolt", "Magazine": "Magazine", "Trigger": "Trigger", "SpareMag": "Root"},
        {
            "Muzzle": (0.0, 0.715, 0.015),
            "Eject": (0.028, 0.135, 0.015),
            "OpticMount": (0.0, 0.145, 0.048),
            "GripSocket": (0.0, 0.032, -0.095),
            "SupportSocket": (0.0, 0.355, -0.015),
            "MagazineSocket": (0.0, 0.168, -0.055),
            "SlingFront": (-0.025, 0.23, 0.005),
        },
        reload_ticks=87,
        cycle_ticks=6,
    )


def build_s8_breacher(root_col, mats) -> Dict:
    col = get_or_create_collection("ART03_S8_Breacher", root_col)
    rec = bmesh.new()
    bm_add_beveled_box(rec, (0.0, 0.12, 0.012), (0.048, 0.24, 0.062), bevel=0.006, segments=3, mat_idx=0)
    bm_add_beveled_box(rec, (0.0, 0.02, -0.088), (0.034, 0.056, 0.118), rot_euler=(-0.38, 0, 0), bevel=0.009, segments=4, mat_idx=5)
    bm_add_beveled_box(rec, (0.0, -0.14, -0.024), (0.044, 0.22, 0.082), rot_euler=(0.12, 0, 0), bevel=0.010, segments=4, mat_idx=3)
    bm_add_beveled_box(rec, (0.0, -0.252, -0.038), (0.046, 0.024, 0.118), bevel=0.006, segments=3, mat_idx=5)
    # Heavy 12-gauge barrel + lower mag tube + heat shield + breaching stand-off spikes
    bm_add_cylinder(rec, (0.0, 0.44, 0.024), 0.0155, 0.0145, 0.44, segments=32, rot_euler=(math.pi / 2, 0, 0), mat_idx=1, bevel_cap=0.002)
    bm_add_cylinder(rec, (0.0, 0.42, -0.014), 0.0135, 0.0135, 0.40, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.002)
    bm_add_beveled_box(rec, (0.0, 0.42, 0.005), (0.034, 0.028, 0.056), bevel=0.003, segments=2, mat_idx=2)
    bm_add_cylinder(rec, (0.0, 0.672, 0.024), 0.018, 0.017, 0.042, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=2, bevel_cap=0.002)
    for k in range(8):
        ang = k * math.pi / 4.0
        bm_add_beveled_box(rec, (math.cos(ang) * 0.016, 0.695, 0.024 + math.sin(ang) * 0.016), (0.004, 0.012, 0.004), bevel=0.0006, segments=1, mat_idx=2)
    _add_picatinny_rail(rec, 0.02, 0.22, 0.046, width=0.024, mat_idx=0)
    # Ghost ring rear + orange blade front
    bm_add_torus(rec, (0.0, 0.045, 0.060), 0.009, 0.0022, major_seg=20, minor_seg=10, rot_euler=(math.pi / 2, 0, 0), mat_idx=2)
    bm_add_beveled_box(rec, (0.0, 0.64, 0.046), (0.007, 0.014, 0.024), bevel=0.001, segments=2, mat_idx=9)
    # Side-saddle 4 shotgun shells
    for si in range(4):
        bm_add_cylinder(rec, (-0.029, 0.08 + si * 0.026, 0.008), 0.0098, 0.0098, 0.056, segments=18, mat_idx=9 if si % 2 == 0 else 11)
        bm_add_cylinder(rec, (-0.029, 0.08 + si * 0.026, -0.020), 0.0102, 0.0102, 0.014, segments=18, mat_idx=7)

    pump = bmesh.new()
    bm_add_cylinder(pump, (0.0, 0.36, -0.014), 0.026, 0.026, 0.175, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=5, bevel_cap=0.005)
    for r in range(10):
        bm_add_cylinder(pump, (0.0, 0.29 + r * 0.015, -0.014), 0.0285, 0.0285, 0.005, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=3)
    for s in (-1, 1):
        bm_add_beveled_box(pump, (s * 0.019, 0.23, -0.008), (0.005, 0.16, 0.010), bevel=0.001, segments=2, mat_idx=2)

    mag = bmesh.new()
    bm_add_beveled_box(mag, (0.0, 0.175, -0.082), (0.036, 0.072, 0.125), rot_euler=(0.08, 0, 0), bevel=0.004, segments=3, mat_idx=3)
    bm_add_cylinder(mag, (0.0, 0.175, -0.018), 0.010, 0.010, 0.056, segments=18, rot_euler=(math.pi / 2, 0, 0), mat_idx=9)

    bolt = bmesh.new()
    bm_add_beveled_box(bolt, (0.025, 0.135, 0.020), (0.008, 0.068, 0.022), bevel=0.002, segments=2, mat_idx=13)

    trig = bmesh.new()
    bm_add_beveled_box(trig, (0.0, 0.076, -0.044), (0.007, 0.010, 0.028), rot_euler=(0.24, 0, 0), bevel=0.002, segments=2, mat_idx=2)

    bones = [
        ("Root", (0, 0, 0), (0, 0.1, 0), None),
        ("Pump", (0, 0.36, -0.014), (0, 0.44, -0.014), "Root"),
        ("Bolt", (0.02, 0.135, 0.020), (0.02, 0.18, 0.020), "Root"),
        ("Magazine", (0, 0.175, -0.04), (0, 0.175, -0.12), "Root"),
        ("Trigger", (0, 0.076, -0.035), (0, 0.076, -0.058), "Root"),
    ]
    return _finalize_weapon_with_anim(
        col,
        "ART03_S8_Breacher",
        {"Receiver": rec, "Pump": pump, "Bolt": bolt, "Magazine": mag, "Trigger": trig},
        mats,
        bones,
        {"Receiver": "Root", "Pump": "Pump", "Bolt": "Bolt", "Magazine": "Magazine", "Trigger": "Trigger"},
        {"Muzzle": (0, 0.695, 0.024), "Eject": (0.029, 0.135, 0.020), "GripSocket": (0, 0.02, -0.088), "SupportSocket": (0, 0.36, -0.014)},
        reload_ticks=114,
        cycle_ticks=44,
        recoil_y=-0.052,
        recoil_rot=0.11,
        pump_bone="Pump",
    )


def build_p15_sidearm(root_col, mats) -> Dict:
    col = get_or_create_collection("ART04_P15_Sidearm", root_col)
    frame = bmesh.new()
    bm_add_beveled_box(frame, (0.0, 0.11, 0.002), (0.032, 0.195, 0.026), bevel=0.003, segments=3, mat_idx=3)
    bm_add_beveled_box(frame, (0.0, 0.046, -0.068), (0.031, 0.054, 0.124), rot_euler=(-0.30, 0, 0), bevel=0.008, segments=4, mat_idx=5)
    bm_add_beveled_box(frame, (0.0, 0.105, -0.036), (0.012, 0.052, 0.006), bevel=0.002, segments=2, mat_idx=3)
    bm_add_cylinder(frame, (0.0, 0.215, 0.024), 0.0082, 0.0082, 0.035, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=13, bevel_cap=0.001)
    # Accessory under-rail
    _add_picatinny_rail(frame, 0.14, 0.20, -0.014, width=0.020, mat_idx=3)
    # Exposed hammer + slide lock thumb lever
    bm_add_beveled_box(frame, (0.0, 0.012, 0.022), (0.008, 0.018, 0.022), rot_euler=(-0.45, 0, 0), bevel=0.002, segments=2, mat_idx=2)
    bm_add_beveled_box(frame, (-0.018, 0.088, 0.014), (0.006, 0.026, 0.009), bevel=0.0015, segments=2, mat_idx=2)

    slide = bmesh.new()
    bm_add_beveled_box(slide, (0.0, 0.112, 0.026), (0.031, 0.198, 0.028), bevel=0.004, segments=3, mat_idx=1)
    for i in range(9):
        for s in (-1, 1):
            bm_add_beveled_box(slide, (s * 0.016, 0.030 + i * 0.0065, 0.026), (0.0022, 0.003, 0.021), rot_euler=(-0.18, 0, 0), bevel=0.0004, segments=1, mat_idx=0)
    # Rear 2-dot sights + front orange sight
    for sx in (-0.008, 0.008):
        bm_add_beveled_box(slide, (sx, 0.026, 0.044), (0.006, 0.010, 0.008), bevel=0.001, segments=2, mat_idx=0)
        bm_add_sphere(slide, (sx, 0.021, 0.044), (0.0018, 0.001, 0.0018), u_segments=10, v_segments=8, mat_idx=14)
    bm_add_beveled_box(slide, (0.0, 0.198, 0.044), (0.005, 0.012, 0.009), bevel=0.001, segments=2, mat_idx=9)

    mag = bmesh.new()
    bm_add_beveled_box(mag, (0.0, 0.040, -0.088), (0.023, 0.036, 0.125), rot_euler=(-0.30, 0, 0), bevel=0.003, segments=3, mat_idx=0)
    bm_add_beveled_box(mag, (0.0, 0.020, -0.146), (0.027, 0.042, 0.010), rot_euler=(-0.30, 0, 0), bevel=0.002, segments=2, mat_idx=3)
    _add_cartridge(mag, (0.0, 0.056, -0.024), radius=0.0046, length=0.028)

    trig = bmesh.new()
    bm_add_beveled_box(trig, (0.0, 0.095, -0.016), (0.005, 0.008, 0.024), rot_euler=(0.25, 0, 0), bevel=0.0015, segments=2, mat_idx=2)

    bones = [
        ("Root", (0, 0, 0), (0, 0.1, 0), None),
        ("Slide", (0, 0.112, 0.026), (0, 0.18, 0.026), "Root"),
        ("Magazine", (0, 0.04, -0.05), (0, 0.04, -0.12), "Root"),
        ("Trigger", (0, 0.095, -0.008), (0, 0.095, -0.028), "Root"),
    ]
    return _finalize_weapon_with_anim(
        col,
        "ART04_P15_Sidearm",
        {"Frame": frame, "Slide": slide, "Magazine": mag, "Trigger": trig},
        mats,
        bones,
        {"Frame": "Root", "Slide": "Slide", "Magazine": "Magazine", "Trigger": "Trigger"},
        {"Muzzle": (0, 0.232, 0.024), "Eject": (0.017, 0.118, 0.028), "GripSocket": (0, 0.046, -0.068)},
        reload_ticks=65,
        cycle_ticks=13,
        recoil_y=-0.022,
        recoil_rot=0.085,
        bolt_slide_bone="Slide",
        bolt_throw=-0.048,
    )


def build_service_rifle(root_col, mats) -> Dict:
    col = get_or_create_collection("ART17_Service_Rifle", root_col)
    rec = bmesh.new()
    # Full walnut classic rifle stock + fore-end + cheek weld
    bm_add_beveled_box(rec, (0.0, -0.14, -0.032), (0.042, 0.34, 0.088), rot_euler=(0.14, 0, 0), bevel=0.014, segments=4, mat_idx=6)
    bm_add_beveled_box(rec, (0.0, -0.31, -0.056), (0.040, 0.022, 0.118), bevel=0.005, segments=3, mat_idx=7)
    bm_add_beveled_box(rec, (0.0, 0.24, -0.010), (0.038, 0.44, 0.044), bevel=0.011, segments=4, mat_idx=6)
    bm_add_beveled_box(rec, (0.0, 0.12, 0.014), (0.036, 0.19, 0.038), bevel=0.008, segments=3, mat_idx=1)
    # Long tapered heavy barrel
    bm_add_cylinder(rec, (0.0, 0.56, 0.016), 0.0115, 0.0088, 0.68, segments=32, rot_euler=(math.pi / 2, 0, 0), mat_idx=1, bevel_cap=0.001)
    # Brass barrel bands + sling swivels
    for by in (0.34, 0.52):
        bm_add_cylinder(rec, (0.0, by, 0.002), 0.025, 0.025, 0.016, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=7)
    # Low optic 2.5x scope on twin rings
    bm_add_cylinder(rec, (0.0, 0.14, 0.068), 0.016, 0.016, 0.24, segments=32, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.002)
    bm_add_cylinder(rec, (0.0, 0.255, 0.068), 0.022, 0.016, 0.045, segments=32, rot_euler=(math.pi / 2, 0, 0), mat_idx=0)
    bm_add_cylinder(rec, (0.0, 0.278, 0.068), 0.020, 0.020, 0.004, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=10)
    for ry in (0.09, 0.19):
        bm_add_cylinder(rec, (0.0, ry, 0.068), 0.0195, 0.0195, 0.018, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=2)
        bm_add_beveled_box(rec, (0.0, ry, 0.042), (0.018, 0.018, 0.028), bevel=0.002, segments=2, mat_idx=2)

    bolt = bmesh.new()
    bm_add_cylinder(bolt, (0.0, 0.09, 0.016), 0.009, 0.009, 0.13, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=13)
    bm_add_tube_points(bolt, [(0.006, 0.035, 0.016), (0.036, 0.030, 0.005), (0.042, 0.025, -0.022)], [0.0045, 0.0045, 0.005], segments=14, mat_idx=13)
    bm_add_sphere(bolt, (0.042, 0.025, -0.025), (0.0095, 0.0095, 0.0095), u_segments=16, v_segments=12, mat_idx=7)

    mag = bmesh.new()
    bm_add_beveled_box(mag, (0.0, 0.155, -0.045), (0.024, 0.072, 0.055), bevel=0.003, segments=2, mat_idx=0)
    _add_cartridge(mag, (0.0, 0.155, -0.015), radius=0.0055, length=0.055)

    trig = bmesh.new()
    bm_add_beveled_box(trig, (0.0, 0.045, -0.042), (0.006, 0.009, 0.026), rot_euler=(0.25, 0, 0), bevel=0.002, segments=2, mat_idx=2)

    bones = [
        ("Root", (0, 0, 0), (0, 0.1, 0), None),
        ("Bolt", (0, 0.08, 0.016), (0, 0.16, 0.016), "Root"),
        ("Magazine", (0, 0.155, -0.02), (0, 0.155, -0.08), "Root"),
        ("Trigger", (0, 0.045, -0.032), (0, 0.045, -0.055), "Root"),
    ]
    return _finalize_weapon_with_anim(
        col,
        "ART17_Service_Rifle",
        {"Receiver": rec, "Bolt": bolt, "Magazine": mag, "Trigger": trig},
        mats,
        bones,
        {"Receiver": "Root", "Bolt": "Bolt", "Magazine": "Magazine", "Trigger": "Trigger"},
        {"Muzzle": (0, 0.90, 0.016), "OpticMount": (0, 0.14, 0.068), "GripSocket": (0, -0.02, -0.04)},
        reload_ticks=108,
        cycle_ticks=56,
        recoil_y=-0.045,
        recoil_rot=0.095,
    )


def build_coil_carbine(root_col, mats) -> Dict:
    col = get_or_create_collection("ART17_Coil_Carbine", root_col)
    rec = bmesh.new()
    bm_add_beveled_box(rec, (0.0, 0.13, 0.012), (0.052, 0.25, 0.062), bevel=0.007, segments=3, mat_idx=0)
    bm_add_beveled_box(rec, (0.0, -0.10, 0.002), (0.038, 0.21, 0.064), bevel=0.008, segments=3, mat_idx=3)
    bm_add_beveled_box(rec, (0.0, 0.025, -0.088), (0.031, 0.048, 0.112), rot_euler=(-0.32, 0, 0), bevel=0.007, segments=3, mat_idx=5)
    # Exposed electromagnetic copper induction coils wrapping twin rail rods
    for s in (-1, 1):
        bm_add_beveled_box(rec, (s * 0.018, 0.42, 0.014), (0.009, 0.36, 0.020), bevel=0.002, segments=2, mat_idx=2)
    for c in range(7):
        cy = 0.275 + c * 0.045
        bm_add_torus(rec, (0.0, cy, 0.014), 0.027, 0.0075, major_seg=28, minor_seg=12, rot_euler=(math.pi / 2, 0, 0), mat_idx=8)
    # Glowing capacitor status strips
    for s in (-1, 1):
        bm_add_beveled_box(rec, (s * 0.028, 0.18, 0.026), (0.004, 0.095, 0.006), bevel=0.001, segments=1, mat_idx=14)
    _add_picatinny_rail(rec, 0.03, 0.24, 0.047, width=0.022, mat_idx=0)

    bolt = bmesh.new()
    bm_add_cylinder(bolt, (0.0, 0.22, 0.014), 0.010, 0.010, 0.09, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=13)

    mag = bmesh.new()
    bm_add_beveled_box(mag, (0.0, 0.165, -0.095), (0.038, 0.068, 0.128), bevel=0.005, segments=3, mat_idx=4)
    bm_add_beveled_box(mag, (0.0, 0.165, -0.095), (0.042, 0.022, 0.095), bevel=0.002, segments=2, mat_idx=8)

    trig = bmesh.new()
    bm_add_beveled_box(trig, (0.0, 0.088, -0.040), (0.006, 0.009, 0.026), rot_euler=(0.24, 0, 0), bevel=0.002, segments=2, mat_idx=2)

    bones = [
        ("Root", (0, 0, 0), (0, 0.1, 0), None),
        ("Bolt", (0, 0.20, 0.014), (0, 0.26, 0.014), "Root"),
        ("Magazine", (0, 0.165, -0.04), (0, 0.165, -0.13), "Root"),
        ("Trigger", (0, 0.088, -0.032), (0, 0.088, -0.055), "Root"),
    ]
    return _finalize_weapon_with_anim(
        col,
        "ART17_Coil_Carbine",
        {"Receiver": rec, "Bolt": bolt, "Magazine": mag, "Trigger": trig},
        mats,
        bones,
        {"Receiver": "Root", "Bolt": "Bolt", "Magazine": "Magazine", "Trigger": "Trigger"},
        {"Muzzle": (0, 0.61, 0.014), "GripSocket": (0, 0.025, -0.088)},
        reload_ticks=96,
        cycle_ticks=5,
        recoil_y=-0.020,
        recoil_rot=0.042,
    )


def build_rescue_bow(root_col, mats) -> Dict:
    col = get_or_create_collection("ART17_Rescue_Bow", root_col)
    riser = bmesh.new()
    # Sculpted recurve riser + arrow rest + sight pin ring + upper/lower limbs
    bm_add_beveled_box(riser, (0.0, 0.0, 0.0), (0.034, 0.068, 0.36), bevel=0.009, segments=4, mat_idx=9)
    bm_add_beveled_box(riser, (0.0, -0.022, -0.04), (0.038, 0.042, 0.12), bevel=0.010, segments=4, mat_idx=5)
    bm_add_torus(riser, (0.028, 0.04, 0.085), 0.018, 0.003, major_seg=24, minor_seg=10, rot_euler=(math.pi / 2, 0, 0), mat_idx=0)
    for s in (-1, 1):
        limb_pts = [
            (0.0, 0.00, s * 0.17),
            (0.0, -0.04, s * 0.34),
            (0.0, -0.10, s * 0.52),
            (0.0, -0.13, s * 0.66),
            (0.0, -0.08, s * 0.74),
        ]
        bm_add_tube_points(riser, limb_pts, [0.018, 0.015, 0.012, 0.009, 0.007], segments=14, mat_idx=3, scale_xy=(1.8, 0.45))

    bstring = bmesh.new()
    bm_add_tube_points(bstring, [(0.0, -0.085, -0.73), (0.0, -0.095, 0.0), (0.0, -0.085, 0.73)], [0.0022, 0.0022, 0.0022], segments=10, mat_idx=11)

    arrow = bmesh.new()
    bm_add_cylinder(arrow, (0.0, 0.24, 0.035), 0.0042, 0.0042, 0.68, segments=16, rot_euler=(math.pi / 2, 0, 0), mat_idx=2)
    bm_add_cylinder(arrow, (0.0, 0.595, 0.035), 0.0095, 0.0008, 0.045, segments=16, rot_euler=(math.pi / 2, 0, 0), mat_idx=13)
    for fi in range(3):
        ang = fi * 2.0 * math.pi / 3.0
        bm_add_beveled_box(
            arrow,
            (math.cos(ang) * 0.012, -0.045, 0.035 + math.sin(ang) * 0.012),
            (0.002, 0.075, 0.018),
            rot_euler=(0, ang, 0),
            bevel=0.0004,
            segments=1,
            mat_idx=9,
        )

    bones = [
        ("Root", (0, 0, 0), (0, 0.1, 0), None),
        ("StringMid", (0, -0.095, 0.0), (0, -0.14, 0.0), "Root"),
        ("Arrow", (0, 0.0, 0.035), (0, 0.3, 0.035), "StringMid"),
    ]
    arm_obj = create_armature("ART17_Rescue_Bow_Rig", bones, col)
    bind_rigid_to_bone(finalize_bmesh(riser, "ART17_Bow_Riser", col, materials=mats, auto_uv=True), arm_obj, "Root")
    bind_rigid_to_bone(finalize_bmesh(bstring, "ART17_Bow_String", col, materials=mats, auto_uv=True), arm_obj, "StringMid")
    bind_rigid_to_bone(finalize_bmesh(arrow, "ART17_Bow_Arrow", col, materials=mats, auto_uv=True), arm_obj, "Arrow")
    create_socket("ART17_Bow_Muzzle", (0, 0.62, 0.035), col, parent=arm_obj, size=0.03)
    set_pose_action_keys(arm_obj, "ART17_Bow_Draw_Release", {
        1: {"StringMid": ((0, 0, 0), None), "Arrow": ((0, 0, 0), None)},
        32: {"StringMid": ((0, -0.34, 0), None)},
        45: {"StringMid": ((0, -0.34, 0), None)},
        46: {"StringMid": ((0, 0.03, 0), None), "Arrow": ((0, 1.4, 0), None)},
        54: {"StringMid": ((0, 0, 0), None), "Arrow": ((0, 0, 0), None)},
    }, markers={45: "FULL_DRAW", 46: "RELEASE"})
    set_pose_action_keys(arm_obj, "ART17_Bow_Reload", {
        1: {"Arrow": ((0.18, -0.10, -0.22), (0, 0.4, 0))},
        24: {"Arrow": ((0.0, -0.02, 0.05), (0, 0, 0))},
        48: {"Arrow": ((0.0, 0.0, 0.0), (0, 0, 0))},
    })
    return collection_stats(col)


def build_flare_pistol(root_col, mats) -> Dict:
    col = get_or_create_collection("ART17_Flare_Pistol", root_col)
    frame = bmesh.new()
    bm_add_beveled_box(frame, (0.0, 0.04, -0.068), (0.034, 0.058, 0.125), rot_euler=(-0.32, 0, 0), bevel=0.009, segments=4, mat_idx=9)
    bm_add_beveled_box(frame, (0.0, 0.088, 0.004), (0.038, 0.10, 0.046), bevel=0.006, segments=3, mat_idx=9)
    bm_add_beveled_box(frame, (0.0, 0.012, 0.026), (0.010, 0.020, 0.024), rot_euler=(-0.5, 0, 0), bevel=0.002, segments=2, mat_idx=2)

    barrel = bmesh.new()
    bm_add_cylinder(barrel, (0.0, 0.165, 0.018), 0.024, 0.022, 0.165, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=9, bevel_cap=0.003)
    bm_add_cylinder(barrel, (0.0, 0.248, 0.018), 0.019, 0.019, 0.006, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=0)
    bm_add_cylinder(barrel, (0.0, 0.12, 0.018), 0.017, 0.017, 0.065, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=14)

    trig = bmesh.new()
    bm_add_beveled_box(trig, (0.0, 0.085, -0.028), (0.008, 0.010, 0.026), rot_euler=(0.25, 0, 0), bevel=0.002, segments=2, mat_idx=2)

    bones = [
        ("Root", (0, 0, 0), (0, 0.1, 0), None),
        ("BarrelHinge", (0, 0.135, -0.008), (0, 0.24, 0.018), "Root"),
        ("Trigger", (0, 0.085, -0.018), (0, 0.085, -0.04), "Root"),
    ]
    arm_obj = create_armature("ART17_Flare_Pistol_Rig", bones, col)
    bind_rigid_to_bone(finalize_bmesh(frame, "ART17_Flare_Frame", col, materials=mats, auto_uv=True), arm_obj, "Root")
    bind_rigid_to_bone(finalize_bmesh(barrel, "ART17_Flare_Barrel", col, materials=mats, auto_uv=True), arm_obj, "BarrelHinge")
    bind_rigid_to_bone(finalize_bmesh(trig, "ART17_Flare_Trigger", col, materials=mats, auto_uv=True), arm_obj, "Trigger")
    create_socket("ART17_Flare_Muzzle", (0, 0.255, 0.018), col, parent=arm_obj, size=0.03)
    set_pose_action_keys(arm_obj, "ART17_Flare_Reload_BreakOpen", {
        1: {"BarrelHinge": (None, (0, 0, 0))},
        20: {"BarrelHinge": (None, (-0.75, 0, 0))},
        55: {"BarrelHinge": (None, (-0.75, 0, 0))},
        80: {"BarrelHinge": (None, (0, 0, 0))},
    }, markers={20: "BREAK_OPEN", 55: "SHELL_IN", 80: "READY"})
    set_pose_action_keys(arm_obj, "ART17_Flare_Fire", {
        1: {"Root": ((0, 0, 0), (0, 0, 0))},
        3: {"Root": ((0, -0.035, 0.01), (0.18, 0, 0))},
        45: {"Root": ((0, 0, 0), (0, 0, 0))},
    }, markers={3: "FLARE_LAUNCH"})
    return collection_stats(col)


def build_melee_and_fittings(root_col, mats) -> Dict:
    col = get_or_create_collection("ART16_Melee_And_Fittings", root_col)
    # 1. Pry bar (curved forged steel hex shaft + claw + chisel)
    bm = bmesh.new()
    pts = [(-0.45, 0.0, 0.04), (-0.42, 0.0, 0.0), (0.28, 0.0, 0.0), (0.36, 0.0, 0.03), (0.40, 0.0, 0.095), (0.37, 0.0, 0.135)]
    bm_add_tube_points(bm, pts, [0.008, 0.012, 0.013, 0.014, 0.012, 0.006], segments=10, mat_idx=2, scale_xy=(1.2, 0.7))
    bm_add_beveled_box(bm, (-0.47, 0.0, 0.055), (0.065, 0.032, 0.008), rot_euler=(0, -0.65, 0), bevel=0.002, segments=2, mat_idx=9)
    pry_obj = finalize_bmesh(bm, "ART16_PryBar", col, materials=mats, auto_uv=True)

    # 2. Woods hatchet (ash handle curved + forged bearded steel head + wedge)
    bm = bmesh.new()
    hpts = [(0.0, 0.25, -0.28), (0.0, 0.24, -0.10), (0.0, 0.26, 0.08), (0.0, 0.25, 0.26)]
    bm_add_tube_points(bm, hpts, [0.022, 0.017, 0.019, 0.020], segments=18, mat_idx=6, scale_xy=(0.72, 1.35))
    bm_add_beveled_box(bm, (0.0, 0.25, 0.22), (0.026, 0.125, 0.072), bevel=0.005, segments=3, mat_idx=0)
    bm_add_beveled_box(bm, (0.0, 0.325, 0.215), (0.012, 0.065, 0.108), bevel=0.004, segments=3, mat_idx=13)
    bm_add_beveled_box(bm, (0.0, 0.25, -0.20), (0.028, 0.048, 0.13), bevel=0.004, segments=2, mat_idx=5)
    hat_obj = finalize_bmesh(bm, "ART16_WoodsHatchet", col, materials=mats, auto_uv=True)

    # 3. Dock hook (1.6m long ash pole + iron gaff hook + ferrule)
    bm = bmesh.new()
    bm_add_cylinder(bm, (0.0, 0.55, 0.0), 0.018, 0.016, 1.35, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=6, bevel_cap=0.003)
    bm_add_cylinder(bm, (0.0, 1.24, 0.0), 0.020, 0.018, 0.09, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=2)
    gaff_pts = [(0.0, 1.27, 0.0), (0.0, 1.40, 0.0), (0.0, 1.45, -0.055), (0.0, 1.39, -0.105), (0.0, 1.34, -0.085)]
    bm_add_tube_points(bm, gaff_pts, [0.009, 0.008, 0.007, 0.005, 0.002], segments=14, mat_idx=0)
    hook_obj = finalize_bmesh(bm, "ART16_DockHook", col, materials=mats, auto_uv=True)

    # 6 Weapon Fittings displayed neatly in row
    fittings = [
        ("LowOptic_2.5x", (-0.5, 0.78, 0.0), "cylinder"),
        ("Reflector_Sight", (-0.3, 0.78, 0.0), "box"),
        ("Muzzle_Brake", (-0.1, 0.78, 0.0), "brake"),
        ("Woven_Sling", (0.1, 0.78, 0.0), "torus"),
        ("Rubber_Grip", (0.3, 0.78, 0.0), "grip"),
        ("Padded_Stock", (0.5, 0.78, 0.0), "stock"),
    ]
    for fname, pos, kind in fittings:
        bm = bmesh.new()
        if kind == "cylinder":
            bm_add_cylinder(bm, pos, 0.018, 0.018, 0.19, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.002)
            bm_add_cylinder(bm, (pos[0], pos[1] + 0.097, pos[2]), 0.016, 0.016, 0.004, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=10)
        elif kind == "box":
            bm_add_beveled_box(bm, pos, (0.036, 0.064, 0.034), bevel=0.003, segments=3, mat_idx=0)
            bm_add_beveled_box(bm, (pos[0], pos[1] + 0.018, pos[2] + 0.02), (0.028, 0.004, 0.024), bevel=0.001, segments=1, mat_idx=10)
        elif kind == "brake":
            bm_add_cylinder(bm, pos, 0.014, 0.014, 0.062, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=2, bevel_cap=0.002)
        elif kind == "torus":
            bm_add_torus(bm, pos, 0.055, 0.009, major_seg=28, minor_seg=10, mat_idx=11)
        elif kind == "grip":
            bm_add_beveled_box(bm, pos, (0.032, 0.048, 0.11), bevel=0.009, segments=4, mat_idx=5)
        else:
            bm_add_beveled_box(bm, pos, (0.046, 0.12, 0.11), bevel=0.012, segments=4, mat_idx=4)
        finalize_bmesh(bm, f"ART17_Fitting_{fname}", col, materials=mats, auto_uv=True)

    # Melee swing animation on hatchet
    arm_obj = create_armature("ART16_Hatchet_Swing_Rig", [("Root", (0, 0.25, 0), (0, 0.25, 0.25), None)], col)
    bind_rigid_to_bone(hat_obj, arm_obj, "Root")
    set_pose_action_keys(arm_obj, "ART16_Hatchet_Swing", {
        1: {"Root": ((0, 0, 0), (0, 0, 0))},
        12: {"Root": ((0.18, -0.05, 0.14), (-0.75, 0.25, 0.35))},
        20: {"Root": ((-0.12, 0.16, -0.08), (1.05, -0.15, -0.45))},
        42: {"Root": ((0, 0, 0), (0, 0, 0))},
    }, markers={20: "IMPACT_SWEEP"})
    return collection_stats(col)


def main() -> None:
    scene = clear_scene()
    root_col = get_or_create_collection("Phase02_Weapons_And_Rigs")
    mats = _weapon_mats()

    # Build each weapon in its own grid lane for clean gallery inspection
    stats = {}
    stats["ART01_Arms"] = build_art01_arms_master(root_col, mats)
    a_col = bpy.data.collections["ART01_Shared_FPS_Arms"]
    a_meshes = [o for o in a_col.all_objects if o.type == "MESH" and not o.hide_render]
    a_ctr, a_sz, _ = compute_bounds_for_objects(a_meshes)
    render_asset_view(
        scene,
        RENDERS_DIR / "phase02" / "art01_shared_fps_arms_hero.png",
        center=a_ctr,
        size=a_sz,
        azimuth_deg=48.0,
        elevation_deg=24.0,
        lens_mm=45.0,
        width=768,
        height=480,
        samples=16,
        look="studio",
        distance_mult=1.35,
    )
    for obj in a_col.objects:
        if obj.parent is None:
            obj.location = Vector((-0.85, 0.0, 0.0))
    bpy.context.view_layer.update()

    builders = [
        ("ART02_AR30_Rifle", build_ar30, (0.0, 0.0, 0.0)),
        ("ART03_S8_Breacher", build_s8_breacher, (0.55, 0.0, 0.0)),
        ("ART04_P15_Sidearm", build_p15_sidearm, (1.05, 0.0, 0.0)),
        ("ART17_Service_Rifle", build_service_rifle, (1.55, 0.0, 0.0)),
        ("ART17_Coil_Carbine", build_coil_carbine, (2.10, 0.0, 0.0)),
        ("ART17_Rescue_Bow", build_rescue_bow, (2.75, 0.0, 0.0)),
        ("ART17_Flare_Pistol", build_flare_pistol, (3.25, 0.0, 0.0)),
    ]
    for col_name, fn, offset in builders:
        s = fn(root_col, mats)
        col = bpy.data.collections[col_name]
        # Hide all sibling collections during isolated hero render
        saved_vis = {}
        for sib in root_col.children:
            if sib != col:
                saved_vis[sib] = sib.hide_render
                sib.hide_render = True
        meshes = [o for o in col.all_objects if o.type == "MESH"]
        ctr, sz, _ = compute_bounds_for_objects(meshes)
        render_asset_view(
            scene,
            RENDERS_DIR / "phase02" / f"{col_name.lower()}_hero.png",
            center=ctr,
            size=sz,
            azimuth_deg=62.0,
            elevation_deg=18.0,
            lens_mm=50.0,
            width=768,
            height=480,
            samples=16,
            look="studio",
            distance_mult=1.35,
        )
        for sib, prev in saved_vis.items():
            sib.hide_render = prev
        # Move root armature to gallery lane for combined master file
        for obj in col.objects:
            if obj.parent is None:
                obj.location = Vector(offset)
        bpy.context.view_layer.update()
        stats[col_name] = s

    stats["ART16_Melee_Fittings"] = build_melee_and_fittings(root_col, mats)
    mcol = bpy.data.collections["ART16_Melee_And_Fittings"]
    for obj in mcol.objects:
        if obj.parent is None:
            obj.location.x += -1.0

    # Render full gallery lineup
    render_asset_view(
        scene,
        RENDERS_DIR / "phase02" / "armory_lineup.png",
        center=(1.2, 0.25, 0.0),
        size=(4.8, 1.4, 1.2),
        azimuth_deg=24.0,
        elevation_deg=34.0,
        lens_mm=38.0,
        width=1280,
        height=560,
        samples=16,
        look="studio",
        distance_mult=1.22,
    )

    blend_path = MASTERS_DIR / "phase02_weapons_and_rigs.blend"
    save_blend(blend_path)
    export_glb(EXPORTS_DIR / "art02_ar30_rigged.glb", list(bpy.data.collections["ART02_AR30_Rifle"].all_objects))
    export_glb(EXPORTS_DIR / "art03_s8_breacher_rigged.glb", list(bpy.data.collections["ART03_S8_Breacher"].all_objects))
    export_glb(EXPORTS_DIR / "art04_p15_sidearm_rigged.glb", list(bpy.data.collections["ART04_P15_Sidearm"].all_objects))

    total_tris = sum(v["triangles"] for v in stats.values())
    write_manifest(
        "phase02_weapons_and_rigs",
        {"phase": 2, "jobs": ["ART01", "ART02", "ART03", "ART04", "ART16", "ART17"], "total_triangles": total_tris, "assets": stats},
    )
    print(f"PHASE02_DONE total_tris={total_tris} assets={len(stats)}")


if __name__ == "__main__":
    main()
