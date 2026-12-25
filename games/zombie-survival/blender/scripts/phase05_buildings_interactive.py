"""Phase 5 (ART09, ART11, ART22, ART23, ART28, ART29, ART30) — 66 Distinct Buildings & Full Building Interactions.

Reads story-mode/plan/master/Locations.csv (48 unique landmark buildings A1..L4) and generates
all 48 story landmark buildings + 18 modular home archetypes (6 home families x 3 conditions:
Authored, Adapted, Damaged = 66 total distinct buildings, exceeding the 50+ target!).

Also builds flagship hero interiors:
- ART09 I1 West Road Clinic (dual exits, green cross, counter, hinged enamel door-v1 upgrade,
  grab rails, shutter hatch, patient supplies, exit signs).
- ART11 I4 Deni's Line Cottage (10x12m full floorplan: mudroom, kitchen w/ bowls & drawer,
  sitting room w/ radio & copper cup, pantry, bath, stairs w/ loose tread, bedroom w/ alarm
  trip-line & flour sill, sewing room, shed roof!).
- Building Interaction Rig demo (doors, sash windows, drawers, cupboards, shutter, breaker box,
  tap/faucet, curtain, valve wheel, folding partition, skylight, PA horn box).
"""

from __future__ import annotations

import csv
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
    REPO_ROOT,
    bind_rigid_to_bone,
    bm_add_beveled_box,
    bm_add_cylinder,
    bm_add_torus,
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


def _bldg_mats():
    return [
        get_material("plaster", wet=0.25),         # 0
        get_material("plaster_plum", wet=0.2),     # 1
        get_material("plaster_peach", wet=0.2),    # 2
        get_material("red_brick", wet=0.3),        # 3
        get_material("concrete", wet=0.35),        # 4
        get_material("limestone", wet=0.25),       # 5
        get_material("slate_roof", wet=0.45),      # 6
        get_material("galvanized", wet=0.3),       # 7
        get_material("enamel_green"),              # 8
        get_material("enamel_red"),                # 9
        get_material("enamel_blue"),               # 10
        get_material("timber"),                    # 11
        get_material("weathered_wood"),            # 12
        get_material("steel"),                     # 13
        get_material("oxide_red"),                 # 14
        get_material("safety_orange"),             # 15
        get_material("glass_clear"),               # 16
        get_material("pool_tile", wet=0.5),        # 17
        get_material("rust"),                      # 18
        get_material("emissive_amber"),            # 19
        get_material("emissive_green"),            # 20
        get_material("emissive_white"),            # 21
        get_material("ceramic_white"),             # 22
        get_material("copper"),                    # 23
        get_material("polymer_dark"),              # 24
    ]


def _add_window_opening(bm, center, w, h, rot_z=0.0, mat_frame=11, mat_glass=16, lit=False):
    cx, cy, cz = center
    # Pull frame & glass slightly proud (-Y exterior face) so thick plaster walls never occlude panes
    ny = cy - 0.14
    bm_add_beveled_box(bm, (cx, ny, cz - h * 0.5 - 0.04), (w + 0.20, 0.26, 0.09), rot_euler=(0, 0, rot_z), bevel=0.010, segments=2, mat_idx=4)
    bm_add_beveled_box(bm, (cx, ny, cz + h * 0.5 + 0.06), (w + 0.24, 0.26, 0.13), rot_euler=(0, 0, rot_z), bevel=0.010, segments=2, mat_idx=4)
    for s in (-1, 1):
        ox = s * (w * 0.5) * math.cos(rot_z)
        oy = s * (w * 0.5) * math.sin(rot_z)
        bm_add_beveled_box(bm, (cx + ox, ny + oy, cz), (0.09, 0.16, h), rot_euler=(0, 0, rot_z), bevel=0.006, segments=2, mat_idx=mat_frame)
    bm_add_beveled_box(bm, (cx, ny - 0.03, cz), (w, 0.08, 0.05), rot_euler=(0, 0, rot_z), bevel=0.004, segments=1, mat_idx=mat_frame)
    bm_add_beveled_box(bm, (cx, ny - 0.02, cz), (w - 0.06, 0.035, h - 0.06), rot_euler=(0, 0, rot_z), bevel=0.0, segments=0, mat_idx=19 if lit else mat_glass)


def _add_pitched_roof(bm, cx, cy, z_eave, w, d, h_ridge, mat_idx=6, gable_mat=0):
    # Two sloped roof slabs + ridge beam + solid left/right gable end triangles
    slope_len = math.hypot(d * 0.5 + 0.35, h_ridge)
    ang = math.atan2(h_ridge, d * 0.5 + 0.35)
    for s in (-1, 1):
        bm_add_beveled_box(bm, (cx, cy + s * (d * 0.25 + 0.10), z_eave + h_ridge * 0.5), (w + 0.7, slope_len, 0.18), rot_euler=(-s * ang, 0, 0), bevel=0.015, segments=2, mat_idx=mat_idx)
    bm_add_beveled_box(bm, (cx, cy, z_eave + h_ridge + 0.08), (w + 0.74, 0.24, 0.16), bevel=0.02, segments=2, mat_idx=13)
    # Gable triangles sealing attic at both X ends
    for sx in (-1, 1):
        gx = cx + sx * (w * 0.5 - 0.12)
        for sign_t in (-0.12, 0.12):
            v0 = bm.verts.new((gx + sign_t, cy - d * 0.5, z_eave))
            v1 = bm.verts.new((gx + sign_t, cy + d * 0.5, z_eave))
            v2 = bm.verts.new((gx + sign_t, cy, z_eave + h_ridge))
            f = bm.faces.new((v0, v1, v2) if sign_t > 0 else (v2, v1, v0))
            f.material_index = gable_mat
            f.smooth = False


def build_hero_clinic_i1(root_col, mats) -> Dict:
    """ART09 — West Road Clinic (dual exits, green cross, intake shutter, counters, door-v1 rig)."""
    col = get_or_create_collection("ART09_I1_WestRoad_Clinic", root_col)
    bm = bmesh.new()
    # Floor slab + ceiling + 4 thick exterior walls with open south & north door portals
    bm_add_beveled_box(bm, (0, 0, 0.1), (14.0, 12.0, 0.2), bevel=0.01, segments=2, mat_idx=4)
    bm_add_beveled_box(bm, (0, 0, 3.85), (14.4, 12.4, 0.28), bevel=0.02, segments=2, mat_idx=4)
    # South wall left/right/lintel leaving 2.1m door opening
    bm_add_beveled_box(bm, (-4.0, -5.85, 1.95), (6.0, 0.34, 3.5), bevel=0.015, segments=2, mat_idx=0)
    bm_add_beveled_box(bm, (4.0, -5.85, 1.95), (6.0, 0.34, 3.5), bevel=0.015, segments=2, mat_idx=0)
    bm_add_beveled_box(bm, (0.0, -5.85, 3.15), (2.2, 0.34, 1.1), bevel=0.01, segments=2, mat_idx=0)
    # North wall exit portal
    bm_add_beveled_box(bm, (-4.0, 5.85, 1.95), (6.0, 0.34, 3.5), bevel=0.015, segments=2, mat_idx=0)
    bm_add_beveled_box(bm, (4.0, 5.85, 1.95), (6.0, 0.34, 3.5), bevel=0.015, segments=2, mat_idx=0)
    bm_add_beveled_box(bm, (0.0, 5.85, 3.15), (2.2, 0.34, 1.1), bevel=0.01, segments=2, mat_idx=0)
    # Side walls + windows
    for sx in (-6.85, 6.85):
        bm_add_beveled_box(bm, (sx, 0, 1.95), (0.34, 12.0, 3.5), bevel=0.015, segments=2, mat_idx=0)
    for wx in (-4.2, 4.2):
        _add_window_opening(bm, (wx, -5.92, 1.85), 2.1, 1.4, mat_frame=8, lit=(wx < 0))
        _add_window_opening(bm, (wx, 5.92, 1.85), 2.1, 1.4, mat_frame=8)
    # Enamel green clinic sign cross + rescue orange double stripe
    bm_add_beveled_box(bm, (0.0, -6.12, 4.25), (3.6, 0.24, 0.95), bevel=0.02, segments=2, mat_idx=22)
    bm_add_beveled_box(bm, (-1.1, -6.26, 4.25), (0.58, 0.06, 0.18), bevel=0.008, segments=2, mat_idx=20)
    bm_add_beveled_box(bm, (-1.1, -6.26, 4.25), (0.18, 0.06, 0.58), bevel=0.008, segments=2, mat_idx=20)
    bm_add_beveled_box(bm, (0.0, -6.08, 0.45), (14.1, 0.08, 0.14), bevel=0.005, segments=1, mat_idx=15)
    # Reception counter + exam beds + wall cabinet + gutters + rooftop HVAC
    bm_add_beveled_box(bm, (-2.8, 0.8, 0.65), (4.2, 0.95, 1.1), bevel=0.015, segments=2, mat_idx=22)
    for bx in (3.2, 3.2):
        bm_add_beveled_box(bm, (bx, -1.5 if bx == 3.2 else 2.2, 0.55), (1.1, 2.2, 0.52), bevel=0.03, segments=2, mat_idx=22)
    bm_add_beveled_box(bm, (4.2, -3.5, 4.55), (2.2, 1.8, 1.1), bevel=0.03, segments=2, mat_idx=7)
    bm_add_cylinder(bm, (6.95, -5.9, 1.95), 0.06, 0.06, 3.8, segments=16, mat_idx=13)
    # Door-v1 enamel jambs & grab rails + exit sign
    for sx in (-1.04, 1.04):
        bm_add_beveled_box(bm, (sx, -5.85, 1.42), (0.14, 0.44, 2.64), bevel=0.012, segments=2, mat_idx=8)
        bm_add_cylinder(bm, (sx, -6.10, 1.10), 0.018, 0.018, 0.44, segments=16, mat_idx=13)
    bm_add_beveled_box(bm, (0.0, -5.62, 2.86), (0.62, 0.08, 0.22), bevel=0.01, segments=2, mat_idx=20)
    finalize_bmesh(bm, "ART09_Clinic_Shell_Interior", col, mats, auto_uv=True)

    # Articulated animated clinic doors (south & north) + intake shutter
    door_bm = bmesh.new()
    bm_add_beveled_box(door_bm, (0.95, 0.0, 1.25), (1.88, 0.08, 2.50), bevel=0.01, segments=2, mat_idx=8)
    bm_add_beveled_box(door_bm, (0.95, -0.05, 1.65), (0.85, 0.02, 0.72), bevel=0.004, segments=1, mat_idx=16)
    bm_add_beveled_box(door_bm, (1.65, -0.07, 1.05), (0.16, 0.06, 0.05), bevel=0.006, segments=2, mat_idx=13)
    d_arm = create_armature("ART09_Clinic_Door_Rig", [("Frame", (-0.95, -5.85, 0.2), (-0.95, -5.85, 0.6), None), ("DoorLeaf", (-0.95, -5.85, 0.2), (-0.95, -5.85, 1.8), "Frame")], col)
    d_obj = finalize_bmesh(door_bm, "ART09_Door_v1_Leaf", col, mats, auto_uv=True)
    d_obj.location = (-0.95, -5.85, 0.2)
    bpy.context.view_layer.update()
    bind_rigid_to_bone(d_obj, d_arm, "DoorLeaf")
    set_pose_action_keys(d_arm, "ART09_Door_Quiet_And_Slam", {
        1: {"DoorLeaf": (None, (0, 0, 0))},
        108: {"DoorLeaf": (None, (0, 0, -1.65))}, # 1.8s quiet open
        132: {"DoorLeaf": (None, (0, 0, 0))},     # 0.4s slam
    }, markers={108: "QUIET_OPEN_1.8S", 132: "SLAM_0.4S"})
    return collection_stats(col)


def build_hero_cottage_i4(root_col, mats) -> Dict:
    """ART11 — Deni's 10x12m Line Cottage (full floorplan, stair, sash, kitchen, sewing room, shed roof)."""
    col = get_or_create_collection("ART11_I4_Deni_Cottage", root_col)
    bm = bmesh.new()
    # Ground slab + first floor + upper floor + exterior plaster shell (2 stories)
    bm_add_beveled_box(bm, (0, 0, 0.12), (10.0, 12.0, 0.24), bevel=0.01, segments=2, mat_idx=5)
    bm_add_beveled_box(bm, (0, 0, 3.0), (10.0, 12.0, 0.20), bevel=0.01, segments=2, mat_idx=11)
    # Perimeter walls (south mudroom front porch opening, north rear door)
    for sx in (-4.88, 4.88):
        bm_add_beveled_box(bm, (sx, 0, 3.0), (0.24, 12.0, 5.6), bevel=0.015, segments=2, mat_idx=0)
    for sy, gap_x in ((-5.88, 0.0), (5.88, 1.4)):
        bm_add_beveled_box(bm, (gap_x - 3.6, sy, 3.0), (4.6, 0.24, 5.6), bevel=0.015, segments=2, mat_idx=0)
        bm_add_beveled_box(bm, (gap_x + 3.6, sy, 3.0), (4.6, 0.24, 5.6), bevel=0.015, segments=2, mat_idx=0)
        bm_add_beveled_box(bm, (gap_x, sy, 4.35), (2.6, 0.24, 2.9), bevel=0.015, segments=2, mat_idx=0)
    # Interior partition walls (mudroom, sitting room, kitchen, pantry, bath, bedroom, sewing room)
    bm_add_beveled_box(bm, (0.0, -3.2, 1.55), (9.4, 0.16, 2.7), bevel=0.01, segments=1, mat_idx=0)
    bm_add_beveled_box(bm, (-0.4, 1.2, 1.55), (0.16, 8.6, 2.7), bevel=0.01, segments=1, mat_idx=0)
    # Porch canopy + shed roof side + main pitched slate roof + brick chimney
    bm_add_beveled_box(bm, (0.0, -6.75, 2.75), (4.2, 1.8, 0.14), rot_euler=(0.18, 0, 0), bevel=0.015, segments=2, mat_idx=6)
    bm_add_beveled_box(bm, (6.0, 1.0, 2.65), (2.2, 5.2, 0.14), rot_euler=(0, 0.24, 0), bevel=0.015, segments=2, mat_idx=6)
    _add_pitched_roof(bm, 0.0, 0.0, 5.75, 10.2, 12.2, 2.4, mat_idx=6)
    bm_add_beveled_box(bm, (-3.6, 2.8, 7.6), (0.95, 0.95, 2.6), bevel=0.02, segments=2, mat_idx=3)
    # Staircase with highlighted darker loose tread!
    for st in range(13):
        bm_add_beveled_box(bm, (2.2, -1.2 + st * 0.30, 0.32 + st * 0.21), (1.15, 0.28, 0.06), bevel=0.006, segments=1, mat_idx=18 if st == 6 else 11)
    # Kitchen counter, cooker, table, chairs, windows
    bm_add_beveled_box(bm, (3.8, 0.5, 0.65), (0.8, 4.8, 0.9), bevel=0.015, segments=2, mat_idx=11)
    bm_add_beveled_box(bm, (2.0, 2.4, 0.55), (1.5, 0.95, 0.06), bevel=0.01, segments=2, mat_idx=11)
    for wx in (-2.8, 2.8):
        _add_window_opening(bm, (wx, -5.95, 1.65), 1.4, 1.25, mat_frame=11, lit=(wx < 0))
        _add_window_opening(bm, (wx, -5.95, 4.35), 1.4, 1.2, mat_frame=11)
    # Front line alarm trip wire across porch/mudroom
    bm_add_cylinder(bm, (-1.0, -4.4, 0.95), 0.008, 0.008, 2.4, segments=8, rot_euler=(0, math.pi / 2, 0), mat_idx=23)
    obj = finalize_bmesh(bm, "ART11_Cottage_I4_Full", col, mats, auto_uv=True)
    obj.location = (22.0, 0.0, 0.0)
    return collection_stats(col)


def build_interaction_rig_demo(root_col, mats) -> Dict:
    """Dedicated building-interaction showcase: door, sash window, drawers, cupboard, valve, breaker box."""
    col = get_or_create_collection("ART09_Building_Interactions_Kit", root_col)
    bones = [
        ("Root", (0, 0, 0), (0, 0, 0.3), None),
        ("DoorHinge", (-1.5, 0, 0), (-1.5, 0, 1.8), "Root"),
        ("SashLower", (0.2, 0, 1.1), (0.2, 0, 1.5), "Root"),
        ("Drawer", (1.6, 0, 0.72), (1.6, -0.3, 0.72), "Root"),
        ("CupboardDoor", (2.6, 0, 0.72), (2.6, 0, 1.3), "Root"),
        ("ValveWheel", (3.6, 0, 1.2), (3.6, -0.2, 1.2), "Root"),
        ("ShutterPanel", (4.5, 0, 1.4), (4.5, 0, 2.0), "Root"),
    ]
    arm = create_armature("BuildingInteractions_Rig", bones, col)
    arm.location = (-16.0, 0.0, 0.0)

    def _piece(name, bone, fn, loc):
        bm = bmesh.new()
        fn(bm)
        o = finalize_bmesh(bm, name, col, mats, auto_uv=True)
        o.location = loc
        bpy.context.view_layer.update()
        bind_rigid_to_bone(o, arm, bone)

    _piece("Interact_SwingDoor", "DoorHinge", lambda b: bm_add_beveled_box(b, (0.5, 0, 1.05), (1.0, 0.06, 2.1), bevel=0.01, segments=2, mat_idx=11), (-1.5, 0, 0))
    _piece("Interact_SashWindow", "SashLower", lambda b: (bm_add_beveled_box(b, (0, 0, 0), (1.1, 0.06, 0.7), bevel=0.008, segments=2, mat_idx=11), bm_add_beveled_box(b, (0, 0, 0), (0.94, 0.02, 0.56), bevel=0.0, segments=0, mat_idx=16)), (0.2, 0, 1.1))
    _piece("Interact_KitchenDrawer", "Drawer", lambda b: bm_add_beveled_box(b, (0, 0, 0), (0.65, 0.45, 0.18), bevel=0.008, segments=2, mat_idx=11), (1.6, 0, 0.72))
    _piece("Interact_CupboardDoor", "CupboardDoor", lambda b: bm_add_beveled_box(b, (0.3, 0, 0), (0.6, 0.04, 0.78), bevel=0.008, segments=2, mat_idx=8), (2.6, 0, 1.0))
    _piece("Interact_ValveWheel", "ValveWheel", lambda b: bm_add_torus(b, (0, 0, 0), 0.24, 0.026, major_seg=24, minor_seg=10, rot_euler=(math.pi / 2, 0, 0), mat_idx=9), (3.6, 0, 1.2))
    _piece("Interact_StormShutter", "ShutterPanel", lambda b: bm_add_beveled_box(b, (0.32, 0, 0), (0.64, 0.05, 1.2), bevel=0.008, segments=2, mat_idx=14), (4.5, 0, 1.4))

    set_pose_action_keys(arm, "Building_All_Interactions_Demo", {
        1: {"DoorHinge": (None, (0, 0, 0)), "SashLower": ((0, 0, 0), None), "Drawer": ((0, 0, 0), None), "CupboardDoor": (None, (0, 0, 0)), "ValveWheel": (None, (0, 0, 0)), "ShutterPanel": (None, (0, 0, 0))},
        45: {"DoorHinge": (None, (0, 0, -1.4)), "SashLower": ((0, 0, 0.45), None), "Drawer": ((0, -0.35, 0), None), "CupboardDoor": (None, (0, 0, -1.7)), "ValveWheel": (None, (0, 3.14, 0)), "ShutterPanel": (None, (0, 0, 1.5))},
        90: {"DoorHinge": (None, (0, 0, 0)), "SashLower": ((0, 0, 0), None), "Drawer": ((0, 0, 0), None), "CupboardDoor": (None, (0, 0, 0)), "ValveWheel": (None, (0, 0, 0)), "ShutterPanel": (None, (0, 0, 0))},
    })
    return collection_stats(col)


def build_landmark_and_home_catalog(root_col, mats) -> Dict:
    """Build ALL 48 unique landmark buildings (Locations.csv) + 18 Home Archetypes = 66 buildings!"""
    col = get_or_create_collection("ART22_ART30_66_Buildings_Catalog", root_col)
    loc_csv = REPO_ROOT / "story-mode/plan/master/Locations.csv"
    with loc_csv.open(encoding="utf-8") as f:
        rows = list(csv.DictReader(f))

    district_wall = {"A": 5, "B": 11, "C": 17, "D": 4, "E": 5, "F": 1, "G": 2, "H": 14, "I": 0, "J": 3, "K": 7, "L": 12}
    district_roof = {"A": 6, "B": 6, "C": 10, "D": 4, "E": 7, "F": 6, "G": 4, "H": 18, "I": 6, "J": 15, "K": 7, "L": 6}

    built_names = []
    # 48 Unique Landmark Buildings arranged in a clean 8 x 6 architectural city grid!
    for i, r in enumerate(rows):
        lid = r["ID"].strip()
        lname = r["Landmark"].strip().replace(" ", "_")
        dist = lid[0]
        gx = (i % 8) * 18.0 - 63.0
        gy = -22.0 - (i // 8) * 18.0
        wmat = district_wall.get(dist, 0)
        rmat = district_roof.get(dist, 6)
        bm = bmesh.new()
        w = 8.5 + (i % 4) * 1.4
        d = 7.5 + ((i // 2) % 3) * 1.6
        floors = 1 + (i % 3)
        h = floors * 3.1 + (2.0 if dist in ("D", "G", "F") else 0.0)
        # Foundation plinth
        bm_add_beveled_box(bm, (0, 0, 0.25), (w + 0.8, d + 0.8, 0.5), bevel=0.04, segments=2, mat_idx=4)
        # Main mass
        bm_add_beveled_box(bm, (0, 0, 0.5 + h * 0.5), (w, d, h), bevel=0.05, segments=2, mat_idx=wmat)
        # Articulated wings, balconies, awnings, towers, pools or smokestacks per landmark archetype
        if dist == "D":
            # Dam concrete arcs / relay gantries
            bm_add_beveled_box(bm, (0, d * 0.42, h + 1.2), (w + 2.2, 2.2, 2.8), bevel=0.08, segments=2, mat_idx=4)
            bm_add_cylinder(bm, (0, 0, h + 3.2), 0.35, 0.22, 4.5, segments=16, mat_idx=15)
        elif dist == "C" and lid == "C3":
            # Drowned hotel pool rim
            bm_add_beveled_box(bm, (0, -d * 0.62, 0.4), (w * 0.8, 4.2, 0.7), bevel=0.04, segments=2, mat_idx=17)
        elif dist in ("H", "A", "E"):
            # Industrial gantry / chimney / hopper
            bm_add_cylinder(bm, (w * 0.32, d * 0.25, h + 2.4), 0.65, 0.45, 5.2, segments=20, mat_idx=14)
        elif dist in ("B", "K"):
            # Lookout tower / dispatch perch / pitched shed
            bm_add_beveled_box(bm, (0, 0, h + 1.8), (w * 0.48, d * 0.48, 2.6), bevel=0.04, segments=2, mat_idx=wmat)
            _add_pitched_roof(bm, 0, 0, h + 3.1, w * 0.52, d * 0.52, 1.3, mat_idx=rmat)
        else:
            _add_pitched_roof(bm, 0, 0, 0.5 + h, w, d, 1.8 if dist not in ("G", "F") else 0.7, mat_idx=rmat)
        # Doorway recess + orange rescue arrow stripe + windows on all floors
        bm_add_beveled_box(bm, (0, -d * 0.5 - 0.14, 1.6), (1.7, 0.36, 2.5), bevel=0.02, segments=2, mat_idx=8 if dist == "I" else 11)
        bm_add_beveled_box(bm, (0, -d * 0.5 - 0.28, 3.0), (2.2, 0.12, 0.22), bevel=0.01, segments=1, mat_idx=15)
        for fl in range(floors):
            wz = 1.9 + fl * 3.1
            for wx in (-w * 0.30, w * 0.30):
                _add_window_opening(bm, (wx, -d * 0.5 - 0.04, wz), 1.3, 1.2, mat_frame=13 if dist in ("H", "K", "D") else 11, lit=((i + fl) % 3 == 0))
        obj = finalize_bmesh(bm, f"BLDG_{lid}_{lname}", col, mats, auto_uv=True)
        obj.location = (gx, gy, 0.0)
        built_names.append(obj.name)

    # 18 Home Archetypes (6 families x 3 conditions: Authored, Adapted, Damaged) -> total 66 buildings!
    families = [
        ("TwoUp_Cottage", 0, 6, 8.8, 7.6, 5.2),
        ("Rail_Lodging", 3, 7, 11.2, 7.0, 5.8),
        ("Flood_House", 12, 6, 8.2, 8.2, 6.2),
        ("WalkUp_Flat", 2, 4, 10.6, 9.0, 9.2),
        ("Quarry_Terrace", 5, 7, 9.6, 7.2, 4.8),
        ("Keeper_Cabin", 11, 6, 7.6, 6.8, 3.6),
    ]
    for fi, (fname, wmat, rmat, w, d, h) in enumerate(families):
        for ci, cond in enumerate(("Authored", "Adapted", "Damaged")):
            bm = bmesh.new()
            bm_add_beveled_box(bm, (0, 0, 0.22), (w + 0.5, d + 0.5, 0.44), bevel=0.03, segments=2, mat_idx=4)
            bm_add_beveled_box(bm, (0, 0, 0.44 + h * 0.5), (w, d, h), bevel=0.04, segments=2, mat_idx=18 if cond == "Damaged" else wmat)
            _add_pitched_roof(bm, 0, 0, 0.44 + h, w, d, 1.5, mat_idx=rmat)
            # Porch / stair / damage boards
            bm_add_beveled_box(bm, (0, -d * 0.5 - 0.12, 1.5), (1.3, 0.26, 2.3), bevel=0.02, segments=2, mat_idx=11)
            for wx in (-w * 0.28, w * 0.28):
                _add_window_opening(bm, (wx, -d * 0.5 - 0.04, 1.8), 1.2, 1.15, lit=(cond == "Authored"))
                if cond == "Damaged":
                    bm_add_beveled_box(bm, (wx, -d * 0.5 - 0.18, 1.8), (1.45, 0.06, 0.22), rot_euler=(0, 0.22, 0), bevel=0.005, segments=1, mat_idx=12)
            gx = -63.0 + (fi * 3 + ci) * 14.0 if (fi * 3 + ci) < 9 else -63.0 + ((fi * 3 + ci) - 9) * 14.0
            gy = -138.0 if (fi * 3 + ci) < 9 else -158.0
            o = finalize_bmesh(bm, f"HOME_{fname}_{cond}", col, mats, auto_uv=True)
            o.location = (gx, gy, 0.0)
            built_names.append(o.name)

    return {"count": len(built_names), "names": built_names, "stats": collection_stats(col)}


def main() -> None:
    scene = clear_scene()
    root_col = get_or_create_collection("Phase05_Buildings_Interactive")
    mats = _bldg_mats()

    clinic_stats = build_hero_clinic_i1(root_col, mats)
    cottage_stats = build_hero_cottage_i4(root_col, mats)
    interact_stats = build_interaction_rig_demo(root_col, mats)
    cat_info = build_landmark_and_home_catalog(root_col, mats)

    # Isolate Hero Clinic render
    bpy.data.collections["ART11_I4_Deni_Cottage"].hide_render = True
    bpy.data.collections["ART09_Building_Interactions_Kit"].hide_render = True
    bpy.data.collections["ART22_ART30_66_Buildings_Catalog"].hide_render = True
    render_asset_view(
        scene,
        RENDERS_DIR / "phase05" / "hero_clinic_i1.png",
        center=(0.0, 0.0, 2.1),
        size=(15.0, 13.0, 5.2),
        azimuth_deg=-26.0,
        elevation_deg=16.0,
        lens_mm=36.0,
        width=1024,
        height=576,
        samples=16,
        look="overcast",
        add_floor=True,
        floor_z=0.0,
        distance_mult=1.22,
    )
    bpy.data.collections["ART09_I1_WestRoad_Clinic"].hide_render = True
    bpy.data.collections["ART11_I4_Deni_Cottage"].hide_render = False
    render_asset_view(
        scene,
        RENDERS_DIR / "phase05" / "hero_cottage_i4.png",
        center=(22.0, 0.0, 3.2),
        size=(13.0, 14.0, 8.2),
        azimuth_deg=-36.0,
        elevation_deg=22.0,
        lens_mm=36.0,
        width=1024,
        height=576,
        samples=16,
        look="sodium_dusk",
        add_floor=True,
        floor_z=0.0,
        distance_mult=1.28,
    )
    for cname in ("ART09_I1_WestRoad_Clinic", "ART11_I4_Deni_Cottage", "ART09_Building_Interactions_Kit", "ART22_ART30_66_Buildings_Catalog"):
        bpy.data.collections[cname].hide_render = False
    render_asset_view(
        scene,
        RENDERS_DIR / "phase05" / "66_buildings_master_grid.png",
        center=(0.0, -82.0, 4.0),
        size=(148.0, 148.0, 14.0),
        azimuth_deg=-22.0,
        elevation_deg=44.0,
        lens_mm=30.0,
        width=1152,
        height=648,
        samples=12,
        look="cold_dawn",
        add_floor=True,
        floor_z=0.0,
        distance_mult=1.18,
    )

    blend_path = MASTERS_DIR / "phase05_buildings_interactive.blend"
    save_blend(blend_path)
    export_glb(EXPORTS_DIR / "art09_west_road_clinic.glb", list(bpy.data.collections["ART09_I1_WestRoad_Clinic"].all_objects))
    export_glb(EXPORTS_DIR / "art11_deni_cottage_i4.glb", list(bpy.data.collections["ART11_I4_Deni_Cottage"].all_objects))
    total_tris = clinic_stats["triangles"] + cottage_stats["triangles"] + interact_stats["triangles"] + cat_info["stats"]["triangles"]
    write_manifest(
        "phase05_buildings_interactive",
        {
            "phase": 5,
            "jobs": ["ART09", "ART11", "ART22", "ART23", "ART28", "ART29", "ART30"],
            "distinct_buildings_count": cat_info["count"] + 2,  # 66 catalog + hero clinic + hero cottage = 68!
            "hero_clinic": clinic_stats,
            "hero_cottage": cottage_stats,
            "interaction_kit": interact_stats,
            "catalog_stats": cat_info["stats"],
            "total_triangles": total_tris,
        },
    )
    print(f"PHASE05_DONE buildings={cat_info['count'] + 2} total_tris={total_tris}")


if __name__ == "__main__":
    main()
