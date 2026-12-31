#!/usr/bin/env python3
"""Phase 7 Hero Homes — Dedicated I02 through I06 West Road Cottages (ART14–ART18).

Built strictly from Second-Bell-Equipment-Atlas.md:
- ART14_I02_Clinic_Driver_Home (Adapted): Two-up cottage w/ wash-day calendar + hanging clinic coat + visor photo table
- ART15_I03_Airfield_Cleaner_Home (Adapted): Two-up cottage w/ kitchen drawer of bent windsock clips + red rag line outside
- ART16_I04_Night_Nurse_Home (Adapted): Two-up cottage w/ chest freezer holding sealed medical jars + cold pack
- ART17_I05_Plasterer_Home (Damaged): Two-up cottage w/ drainpipe punched through back wall + galvanized drip bucket + plaster sacks
- ART18_I06_Bus_Driver_Home (Damaged): Two-up cottage w/ broken front room filled with route boards exposing rear crossing

Each gets its own dedicated hero `.blend`, isolated `.glb`, furnished interior matching exterior,
articulated front & rear doors, LOD0-LOD3 tiers, collision hull, sockets, manifest JSON & review renders!
"""

from __future__ import annotations

import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Vector

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT))

from blender.pipeline.p78_geom import (
    EXPORTS_P7,
    MASTERS_P7,
    RENDERS_P7,
    bind_rigid,
    bm_box,
    bm_cyl,
    bm_detailed_window,
    bm_gutter_and_downpipe,
    bm_pitched_shingle_roof,
    bm_prism_gable,
    bm_staircase,
    bm_tube,
    bm_wall_with_openings,
    clear_scene,
    create_armature,
    export_isolated_glb,
    finalize_bm,
    get_col,
    make_box_collision_hull,
    make_lod_tiers,
    make_socket,
    save_blend,
    set_pose_keys,
    tri_count,
    write_json,
)
from blender.pipeline.p78_materials import build_p7_material_palette, make_cc0_pbr, make_image_card_mat, make_simple_solid
from blender.pipeline.p78_render import make_contact_sheet, render_camera
from blender.pipeline.p78_validators import validate_export, validate_mesh, validate_rig, validate_textures


def _add_plaque_uv(bm, uv_layer, center, w, h, rot_z=0.0, mat_idx=0):
    cx, cy, cz = center
    c, s = math.cos(rot_z), math.sin(rot_z)

    def _p(lx, ly, lz):
        return (cx + lx * c - ly * s, cy + lx * s + ly * c, cz + lz)

    hw, hh, ht = w * 0.5, h * 0.5, 0.014
    vf = [bm.verts.new(_p(-hw, -ht, -hh)), bm.verts.new(_p(hw, -ht, -hh)), bm.verts.new(_p(hw, -ht, hh)), bm.verts.new(_p(-hw, -ht, hh))]
    vb = [bm.verts.new(_p(-hw, ht, -hh)), bm.verts.new(_p(hw, ht, -hh)), bm.verts.new(_p(hw, ht, hh)), bm.verts.new(_p(-hw, ht, hh))]
    ff = bm.faces.new(vf)
    ff.material_index = mat_idx
    for lp, uv in zip(ff.loops, ((0, 0), (1, 0), (1, 1), (0, 1))):
        lp[uv_layer].uv = uv
    fb = bm.faces.new((vb[1], vb[0], vb[3], vb[2]))
    fb.material_index = mat_idx
    for i in range(4):
        ni = (i + 1) % 4
        fs = bm.faces.new((vf[i], vb[i], vb[ni], vf[ni]))
        fs.material_index = mat_idx


def _add_home_door(bm, w, h, mat_leaf, mat_metal, mat_dark, mat_glass=None):
    if mat_glass is not None:
        gx0, gx1, gz0, gz1 = w * 0.18, w * 0.82, 1.15, 1.82
        bm_box(bm, (w * 0.5, 0.0, gz0 * 0.5), (w, 0.054, gz0), bevel=0.005, segments=1, mat_idx=mat_leaf)
        bm_box(bm, (w * 0.5, 0.0, gz1 + (h - gz1) * 0.5), (w, 0.054, h - gz1), bevel=0.005, segments=1, mat_idx=mat_leaf)
        bm_box(bm, (gx0 * 0.5, 0.0, (gz0 + gz1) * 0.5), (gx0, 0.054, gz1 - gz0), bevel=0.004, segments=1, mat_idx=mat_leaf)
        bm_box(bm, (gx1 + (w - gx1) * 0.5, 0.0, (gz0 + gz1) * 0.5), (w - gx1, 0.054, gz1 - gz0), bevel=0.004, segments=1, mat_idx=mat_leaf)
        bm_box(bm, (w * 0.5, 0.0, (gz0 + gz1) * 0.5), (gx1 - gx0, 0.010, gz1 - gz0), mat_idx=mat_glass)
    else:
        bm_box(bm, (w * 0.5, 0.0, h * 0.5), (w, 0.054, h), bevel=0.005, segments=1, mat_idx=mat_leaf)
    for sy in (-1, 1):
        bm_cyl(bm, (w - 0.13, sy * 0.052, 0.94), 0.022, 0.020, 0.044, segments=10, rot=(math.pi / 2, 0, 0), mat_idx=mat_metal)
    for hz in (0.34, 1.06, 1.78):
        bm_cyl(bm, (0.0, -0.032, hz), 0.013, 0.013, 0.09, segments=8, mat_idx=mat_dark)


HOMES = [
    {
        "id": "ART14_I02_Clinic_Driver_Home",
        "prefix": "ART14",
        "plaque": "plaque_home_i02.png",
        "wall_key": "plaster_cream",
        "trim_key": "enamel_blue",
        "damaged": False,
        "story": "i02",
        "manifest": "phase07_art14_i02.json",
    },
    {
        "id": "ART15_I03_Airfield_Cleaner_Home",
        "prefix": "ART15",
        "plaque": "plaque_home_i03.png",
        "wall_key": "plaster_peach",
        "trim_key": "enamel_green",
        "damaged": False,
        "story": "i03",
        "manifest": "phase07_art15_i03.json",
    },
    {
        "id": "ART16_I04_Night_Nurse_Home",
        "prefix": "ART16",
        "plaque": "plaque_home_i04.png",
        "wall_key": "plaster_cream",
        "trim_key": "enamel_green",
        "damaged": False,
        "story": "i04",
        "manifest": "phase07_art16_i04.json",
    },
    {
        "id": "ART17_I05_Plasterer_Home",
        "prefix": "ART17",
        "plaque": "plaque_home_i05.png",
        "wall_key": "plaster_damaged",
        "trim_key": "oxide_red",
        "damaged": True,
        "story": "i05",
        "manifest": "phase07_art17_i05.json",
    },
    {
        "id": "ART18_I06_Bus_Driver_Home",
        "prefix": "ART18",
        "plaque": "plaque_home_i06.png",
        "wall_key": "plaster_damaged",
        "trim_key": "enamel_blue",
        "damaged": True,
        "story": "i06",
        "manifest": "phase07_art18_i06.json",
    },
]


def build_single_home(cfg: dict) -> dict:
    clear_scene()
    scene = bpy.context.scene
    p = build_p7_material_palette()
    t7 = REPO_ROOT / "blender" / "textures" / "phase07"
    plaque_mat = make_image_card_mat(f"P7_{cfg['prefix']}_Plaque", t7 / cfg["plaque"], roughness=0.42, metallic=0.12)
    wash_mat = make_image_card_mat(f"P7_{cfg['prefix']}_WashCal", t7 / "poster_washday_calendar.png", roughness=0.72)
    route_mat = make_image_card_mat(f"P7_{cfg['prefix']}_RouteBoard", t7 / "poster_route_boards_i06.png", roughness=0.58)
    red_rag = make_cc0_pbr("P7_Red_Rag", "fabric_burlap", tint_hex=0xBA2E24, tint_mix=0.86, uv_scale=(2.0, 2.0), sheen=0.45)
    pea_green = make_cc0_pbr("P7_Pea_Green", "fabric_burlap", tint_hex=0x4E8A44, tint_mix=0.85, uv_scale=(2.2, 2.2), rough_mult=0.88)

    mats = [
        p[cfg["wall_key"]],      # 0 exterior stucco
        p["plaster_interior"],   # 1 interior plaster
        p["limestone"],          # 2 plinth & quoins
        p["concrete"],           # 3 sills / steps
        p["slate_roof"],         # 4 slate roof
        p["wood_post_vert"],     # 5 posts / jambs
        p["wood_weathered"],     # 6 rafters / damaged boards
        p["wood_floor"],         # 7 floorboards
        p["wood_dark"],          # 8 stair treads / furniture
        p[cfg["trim_key"]],      # 9 shutters & front door
        p["brick_red"],          # 10 chimney
        p["steel_dark"],         # 11 gutters / pipes / hardware
        p["glass_clear"],        # 12 glass
        p["ceramic_white"],      # 13 freezer / sink / porcelain / plaster sack
        p["fabric_olive"],       # 14 bedding / clinic coat
        p["fabric_cream"],       # 15 rugs / pillows / sheets
        p["steel_galv"],         # 16 bucket / metal drawer / clips
        p["brass"],              # 17 handles
        p["safety_orange"],      # 18 windsock / route highlight / cold pack
        p["emissive_lamp"],      # 19 warm interior lamp
        plaque_mat,              # 20 house plaque
        wash_mat,                # 21 I02 wash-day calendar
        route_mat,               # 22 I06 bus route board
        p["wood_timber"],        # 23 table / counter / boards
        red_rag,                 # 24 I03 red rag
        pea_green,               # 25 I04 melting peas
    ]

    col_root = get_col(cfg["id"])
    col_ext = get_col("Exterior_Shell", col_root)
    col_int = get_col("Furnished_Interior", col_root)
    col_rig = get_col("Doors_And_Rig", col_root)
    col_col = get_col("Collision_And_Sockets", col_root)

    W, D = 8.8, 7.6
    T = 0.26
    Z0, Z1, Z_EAVE, H_RIDGE = 0.24, 2.95, 5.40, 2.15

    bm_e = bmesh.new()
    # Foundation + ground floor + upper floor w/ stairwell opening
    bm_box(bm_e, (0, 0, Z0 * 0.5), (W + 0.16, D + 0.16, Z0), bevel=0.02, segments=1, mat_idx=2)
    bm_box(bm_e, (0, 0, Z0 + 0.02), (W - 0.48, D - 0.48, 0.04), bevel=0.004, segments=1, mat_idx=7)
    bm_box(bm_e, (-1.35, 0.0, Z1 - 0.09), (5.55, D - 0.50, 0.18), bevel=0.005, segments=1, mat_idx=7)
    bm_box(bm_e, (3.20, 0.0, Z1 - 0.09), (1.85, D - 0.50, 0.18), bevel=0.005, segments=1, mat_idx=7)
    bm_box(bm_e, (1.85, -2.55, Z1 - 0.09), (0.95, 2.00, 0.18), bevel=0.005, segments=1, mat_idx=7)

    # Pierced two-up cottage walls
    s_ops = [(2.0, 1.28, 1.05, 2.30), (4.4, 1.04, Z0, Z0 + 2.08), (6.8, 1.28, 1.05, 2.30),
             (2.1, 1.22, 3.62, 4.78), (6.7, 1.22, 3.62, 4.78)]
    bm_wall_with_openings(bm_e, (-W * 0.5, -D * 0.5 + T * 0.5), (W * 0.5, -D * 0.5 + T * 0.5), Z0, Z_EAVE, T, s_ops, mat_idx=0)
    n_ops = [(2.2, 1.20, 1.12, 2.30), (5.6, 1.02, Z0, Z0 + 2.06), (2.4, 1.18, 3.62, 4.78), (6.4, 1.18, 3.62, 4.78)]
    bm_wall_with_openings(bm_e, (-W * 0.5, D * 0.5 - T * 0.5), (W * 0.5, D * 0.5 - T * 0.5), Z0, Z_EAVE, T, n_ops, mat_idx=0)
    w_ops = [(3.8, 1.20, 1.10, 2.30)]
    bm_wall_with_openings(bm_e, (-W * 0.5 + T * 0.5, -D * 0.5 + T), (-W * 0.5 + T * 0.5, D * 0.5 - T), Z0, Z_EAVE, T, w_ops, mat_idx=0)
    e_ops = [(3.8, 1.20, 1.10, 2.30)]
    bm_wall_with_openings(bm_e, (W * 0.5 - T * 0.5, -D * 0.5 + T), (W * 0.5 - T * 0.5, D * 0.5 - T), Z0, Z_EAVE, T, e_ops, mat_idx=0)

    # Gable triangles created directly by bm_pitched_shingle_roof (mat_gable=0) — no duplicate z-fighting!

    # Quoins
    for sx in (-1, 1):
        for sy in (-1, 1):
            for qi in range(11):
                qz = Z0 + 0.22 + qi * 0.44
                if qz > Z_EAVE - 0.16:
                    break
                qw, qd = (0.38, 0.28) if qi % 2 == 0 else (0.28, 0.38)
                bm_box(bm_e, (sx * (W * 0.5 - 0.06), sy * (D * 0.5 - 0.06), qz), (qw, qd, 0.40), bevel=0.012, segments=1, mat_idx=2)

    # Windows
    for wx in (-2.4, 2.4):
        bm_detailed_window(bm_e, (wx, -D * 0.5 + T * 0.5, 1.68), 1.28, 1.25, rot_z=0.0, wall_thick=T,
                           mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=2, mullions_y=2, shutters=True, mat_shutter=9)
    for wx in (-2.3, 2.3):
        bm_detailed_window(bm_e, (wx, -D * 0.5 + T * 0.5, 4.20), 1.22, 1.16, rot_z=0.0, wall_thick=T,
                           mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=2, mullions_y=2, shutters=True, mat_shutter=9)
    bm_detailed_window(bm_e, (-2.2, D * 0.5 - T * 0.5, 1.71), 1.20, 1.18, rot_z=math.pi, wall_thick=T,
                       mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=2, mullions_y=2, shutters=True, mat_shutter=9)
    for wx in (-2.0, 2.0):
        bm_detailed_window(bm_e, (wx, D * 0.5 - T * 0.5, 4.20), 1.18, 1.16, rot_z=math.pi, wall_thick=T,
                           mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=2, mullions_y=2, shutters=True, mat_shutter=9)
    bm_detailed_window(bm_e, (-W * 0.5 + T * 0.5, 0.0, 1.70), 1.20, 1.20, rot_z=-math.pi / 2, wall_thick=T,
                       mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=2, mullions_y=2, shutters=True, mat_shutter=9)
    bm_detailed_window(bm_e, (W * 0.5 - T * 0.5, 0.0, 1.70), 1.20, 1.20, rot_z=math.pi / 2, wall_thick=T,
                       mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=2, mullions_y=2, shutters=True, mat_shutter=9)

    # Per-home silhouette variation so I02-I06 no longer read as identical I4 clones!
    story = cfg["story"]
    porch_w = 2.8 if story in ("i02", "i04") else (2.2 if story == "i03" else 2.5)
    chimney_x = (W * 0.5 - 0.85) if story in ("i03", "i05") else (-W * 0.5 + 0.85)
    ridge_h = H_RIDGE + (0.35 if story in ("i04", "i06") else 0.0)

    # Front porch canopy & step + rear stoop + chimney
    bm_box(bm_e, (0.0, -D * 0.5 - 0.65, 2.52), (porch_w, 1.35, 0.10), rot=(0.14, 0, 0), bevel=0.008, segments=1, mat_idx=4)
    for px in (-porch_w * 0.44, porch_w * 0.44):
        bm_box(bm_e, (px, -D * 0.5 - 1.18, 1.24), (0.12, 0.12, 2.28), bevel=0.006, segments=1, mat_idx=5)
    bm_box(bm_e, (0.0, -D * 0.5 - 0.65, Z0 * 0.5), (porch_w + 0.1, 1.30, Z0), bevel=0.015, segments=1, mat_idx=3)
    bm_box(bm_e, (1.2, D * 0.5 + 0.50, Z0 * 0.5), (1.8, 1.0, Z0), bevel=0.015, segments=1, mat_idx=3)
    bm_box(bm_e, (chimney_x, 0.0, Z_EAVE + 1.55), (0.92, 0.92, 2.85), bevel=0.015, segments=1, mat_idx=10)

    # Roof & gutters
    bm_pitched_shingle_roof(bm_e, 0.0, 0.0, Z_EAVE, W, D, ridge_h, overhang_x=0.39, overhang_y=0.39,
                            mat_deck=6, mat_slate=4, mat_ridge=11, mat_fascia=6, mat_gable=0, tile_courses=9)
    bm_gutter_and_downpipe(bm_e, -W * 0.5 - 0.3, W * 0.5 + 0.3, -D * 0.5 - 0.38, Z_EAVE - 0.06, W * 0.5 - 0.25, z_ground=0.0, side_sign_y=-1.0, mat_idx=11)

    if story in ("i02", "i06"):
        # Rear-flank lean-to tool/storage shed placed cleanly behind side window (y=0.0)
        shed_side = -1.0 if story == "i02" else 1.0
        bm_box(bm_e, (shed_side * (W * 0.5 + 0.68), 1.95, 1.12), (1.30, 1.65, 2.15), bevel=0.015, segments=1, mat_idx=0)
        bm_box(bm_e, (shed_side * (W * 0.5 + 0.72), 1.95, 2.28), (1.54, 1.88, 0.12), rot=(0, shed_side * 0.20, 0), bevel=0.010, segments=1, mat_idx=4)
    if story in ("i04", "i05"):
        # Front roof dormer window box altering roofline profile
        dx = 1.15 if story == "i04" else -1.15
        bm_box(bm_e, (dx, -1.35, Z_EAVE + 0.92), (1.42, 1.55, 1.05), bevel=0.015, segments=1, mat_idx=0)
        bm_box(bm_e, (dx, -1.35, Z_EAVE + 1.50), (1.62, 1.72, 0.12), bevel=0.012, segments=1, mat_idx=4)
        bm_detailed_window(bm_e, (dx, -2.14, Z_EAVE + 0.90), 0.76, 0.64, rot_z=0.0, wall_thick=0.10,
                           mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=2, mullions_y=2)

    # Exterior story-specific details!
    if cfg["damaged"]:
        # Boarded timber planks over lower-right front window
        for bz in (1.35, 1.72, 2.04):
            bm_box(bm_e, (2.4, -D * 0.5 - 0.06, bz), (1.55, 0.035, 0.16), rot=(0, 0.08 if bz == 1.72 else -0.05, 0), bevel=0.004, segments=1, mat_idx=6)
    if cfg["story"] == "i03":
        # Bright red/orange windsock smoke-direction indicator clipped outside front yard, angled toward approach!
        bm_cyl(bm_e, (-3.4, -D * 0.5 - 1.65, 1.15), 0.032, 0.032, 2.30, segments=8, mat_idx=11)
        bm_box(bm_e, (-3.02, -D * 0.5 - 1.65, 2.05), (0.85, 0.04, 0.36), rot=(0.04, -0.10, -0.45), bevel=0.006, segments=1, mat_idx=18)
        bm_box(bm_e, (-3.36, -D * 0.5 - 1.65, 2.22), (0.06, 0.06, 0.08), mat_idx=16)
    elif cfg["story"] == "i05":
        # Exterior broken drainpipe punching straight through the North back wall!
        bm_cyl(bm_e, (-1.0, D * 0.5 + 0.12, 2.15), 0.065, 0.065, 1.55, segments=12, rot=(0.55, 0, 0), mat_idx=11)

    bmesh.ops.remove_doubles(bm_e, verts=list(bm_e.verts), dist=5e-4)
    ext_obj = finalize_bm(bm_e, f"{cfg['prefix']}_Exterior_Shell", col_ext, mats, uv_scale=0.5, apply_auto_smooth_angle_deg=35.0)

    # Plaque & story clue UV cards
    bm_sg = bmesh.new()
    uv_sg = bm_sg.loops.layers.uv.verify()
    _add_plaque_uv(bm_sg, uv_sg, (-0.92, -D * 0.5 - 0.04, 1.68), 0.54, 0.27, rot_z=0.0, mat_idx=20)
    if cfg["story"] == "i02":
        _add_plaque_uv(bm_sg, uv_sg, (-W * 0.5 + T + 0.02, -1.65, 1.68), 0.68, 0.85, rot_z=-math.pi / 2, mat_idx=21)
    elif cfg["story"] == "i06":
        # Wall-mounted ROUTE 07 boards inside the broken front room (no freestanding floor boards)!
        _add_plaque_uv(bm_sg, uv_sg, (-W * 0.5 + T + 0.045, 1.35, Z0 + 1.55), 1.65, 0.82, rot_z=math.pi / 2, mat_idx=22)
        _add_plaque_uv(bm_sg, uv_sg, (-0.95, D * 0.5 - T - 0.045, Z0 + 1.55), 1.45, 0.72, rot_z=0.0, mat_idx=22)
    plaque_obj = finalize_bm(bm_sg, f"{cfg['prefix']}_Signage_And_Clues", col_ext, mats, clean=False)

    # === FURNISHED INTERIOR (common two-up cottage core + unique story clue props!) ===
    bm_i = bmesh.new()
    # Partition dividing sitting room / kitchen & upper landing
    bm_box(bm_i, (0.0, 0.5, Z0 + 1.35), (0.16, 4.4, 2.70), mat_idx=1)
    # Sitting room sofa + coffee table + rug
    bm_box(bm_i, (-2.8, -0.6, Z0 + 0.02), (2.4, 1.9, 0.02), mat_idx=15)
    bm_box(bm_i, (-3.65, -0.5, Z0 + 0.36), (0.85, 2.05, 0.48), bevel=0.03, segments=1, mat_idx=14)
    bm_box(bm_i, (-3.96, -0.5, Z0 + 0.76), (0.24, 2.05, 0.52), bevel=0.03, segments=1, mat_idx=14)
    bm_box(bm_i, (-2.45, -0.5, Z0 + 0.24), (0.72, 1.15, 0.42), bevel=0.012, segments=1, mat_idx=8)
    # Kitchen counter, sink & cooker (east)
    bm_box(bm_i, (3.65, -0.2, Z0 + 0.46), (0.72, 3.2, 0.88), bevel=0.01, segments=1, mat_idx=23)
    bm_box(bm_i, (3.65, -0.2, Z0 + 0.92), (0.78, 3.3, 0.05), bevel=0.006, segments=1, mat_idx=13)
    bm_box(bm_i, (3.65, 1.8, Z0 + 0.46), (0.72, 0.78, 0.90), bevel=0.015, segments=1, mat_idx=11)
    # Upstairs bed + nightstand + warm ceiling lamps
    bm_box(bm_i, (-2.6, 1.8, Z1 + 0.34), (1.85, 2.05, 0.56), bevel=0.03, segments=1, mat_idx=15)
    bm_box(bm_i, (-2.6, 2.75, Z1 + 0.76), (1.92, 0.12, 0.98), bevel=0.015, segments=1, mat_idx=8)
    bm_box(bm_i, (-1.2, 2.4, Z1 + 0.28), (0.55, 0.55, 0.56), bevel=0.01, segments=1, mat_idx=8)
    for lx, ly, lz in ((-2.2, -0.4, Z1 - 0.18), (2.2, 0.2, Z1 - 0.18), (-2.0, 1.4, Z_EAVE - 0.16)):
        bm_cyl(bm_i, (lx, ly, lz), 0.16, 0.18, 0.08, segments=12, mat_idx=19)
    # Timber stairs up to landing
    bm_staircase(bm_i, (1.85, -2.55, Z0 + 0.04), width=0.86, rise_total=Z1 - Z0 - 0.06, run_total=3.80, n_steps=12, mat_tread=8, mat_stringer=5)

    # Door perimeter casing/trim frames sealing jamb & lintel gaps (eliminates white light leak around doors!)
    for dy, dx_c in ((-D * 0.5 + T * 0.5, 0.0), (D * 0.5 - T * 0.5, 1.20)):
        for sx in (-0.54, 0.54):
            bm_box(bm_i, (dx_c + sx, dy, Z0 + 1.04), (0.09, T + 0.04, 2.12), bevel=0.005, segments=1, mat_idx=5)
        bm_box(bm_i, (dx_c, dy, Z0 + 2.09), (1.18, T + 0.04, 0.09), bevel=0.005, segments=1, mat_idx=5)

    # Unique interior hero story prop per cottage!
    st = cfg["story"]
    if st == "i02":
        # Coat rack w/ hanging clinic coat + small side table holding visor photo frame
        bm_cyl(bm_i, (-1.15, -2.65, Z0 + 0.92), 0.035, 0.025, 1.84, segments=8, mat_idx=8)
        bm_box(bm_i, (-1.15, -2.52, Z0 + 1.15), (0.56, 0.22, 0.92), bevel=0.04, segments=1, mat_idx=14)
        bm_box(bm_i, (-2.45, -0.5, Z0 + 0.49), (0.22, 0.16, 0.04), bevel=0.004, segments=1, mat_idx=15)
    elif st == "i03":
        # Kitchen drawer pulled open holding bent windsock clips!
        bm_box(bm_i, (3.12, -0.6, Z0 + 0.72), (0.52, 0.62, 0.16), bevel=0.006, segments=1, mat_idx=23)
        for ci in range(8):
            bm_box(bm_i, (3.06 + (ci % 3) * 0.08, -0.78 + (ci // 3) * 0.14, Z0 + 0.80), (0.09, 0.025, 0.03), rot=(0, 0, ci * 0.5), mat_idx=16)
        bm_box(bm_i, (2.25, -1.65, Z0 + 0.62), (0.68, 0.46, 0.18), bevel=0.01, segments=1, mat_idx=18)
    elif st == "i04":
        # Chest freezer w/ open lid exposing sealed medical jars beside melting peas + cold pack!
        bm_box(bm_i, (2.45, 2.35, Z0 + 0.46), (1.42, 0.82, 0.92), bevel=0.02, segments=1, mat_idx=13)
        bm_box(bm_i, (2.45, 2.76, Z0 + 1.18), (1.42, 0.06, 0.78), rot=(-0.22, 0, 0), bevel=0.015, segments=1, mat_idx=13)
        # Sealed medical jars (glass/white) & green pea bag inside
        for jx in (1.98, 2.18, 2.38):
            bm_cyl(bm_i, (jx, 2.30, Z0 + 0.96), 0.055, 0.055, 0.18, segments=12, mat_idx=12)
            bm_cyl(bm_i, (jx, 2.30, Z0 + 1.06), 0.058, 0.058, 0.03, segments=12, mat_idx=17)
        bm_box(bm_i, (2.82, 2.32, Z0 + 0.94), (0.36, 0.28, 0.10), bevel=0.02, segments=1, mat_idx=25)
        bm_box(bm_i, (2.92, 2.32, Z0 + 1.02), (0.22, 0.16, 0.05), bevel=0.01, segments=1, mat_idx=18)  # cold pack!
    elif st == "i05":
        # Punched drainpipe entering rear wall with vertical drop down to galvanized drip bucket + plaster sacks & worktable
        bm_cyl(bm_i, (-1.0, D * 0.5 - 0.65, 1.55), 0.065, 0.065, 1.85, segments=12, rot=(0.55, 0, 0), mat_idx=11)
        bm_cyl(bm_i, (-1.0, D * 0.5 - 1.12, Z0 + 0.62), 0.062, 0.062, 0.56, segments=12, mat_idx=11)
        bm_cyl(bm_i, (-1.0, D * 0.5 - 1.12, Z0 + 0.20), 0.16, 0.20, 0.38, segments=16, mat_idx=16)
        for sx, sy in ((-0.45, 2.15), (-0.42, 2.55), (-1.62, 2.25), (-1.58, 2.65)):
            bm_box(bm_i, (sx, sy, Z0 + 0.14), (0.48, 0.32, 0.26), bevel=0.05, segments=1, mat_idx=13)
        bm_box(bm_i, (-2.65, 2.85, Z0 + 0.44), (1.45, 0.62, 0.06), bevel=0.008, segments=1, mat_idx=23)
        for lx in (-3.25, -2.05):
            bm_box(bm_i, (lx, 2.85, Z0 + 0.22), (0.08, 0.52, 0.44), bevel=0.005, segments=1, mat_idx=5)
    elif st == "i06":
        # Wall-mounted timber route board backing frames inside front room!
        bm_box(bm_i, (-W * 0.5 + T + 0.02, 1.35, Z0 + 1.55), (0.04, 1.72, 0.88), bevel=0.008, segments=1, mat_idx=8)
        bm_box(bm_i, (-0.95, D * 0.5 - T - 0.02, Z0 + 1.55), (1.52, 0.04, 0.78), bevel=0.008, segments=1, mat_idx=8)
        bm_box(bm_i, (-0.55, -1.85, Z0 + 0.42), (0.95, 0.42, 0.84), rot=(0, 0, 0.15), bevel=0.008, segments=1, mat_idx=6)

    int_obj = finalize_bm(bm_i, f"{cfg['prefix']}_Interior_Furnishings", col_int, mats, uv_scale=0.65, apply_auto_smooth_angle_deg=35.0)

    # Articulated front & rear doors
    arm = create_armature(f"{cfg['prefix']}_Doors_Rig", [
        ("Root", (0, 0, 0), (0, 0, 0.4), None),
        ("Door_Front", (-0.50, -D * 0.5 + T * 0.5, Z0), (-0.50, -D * 0.5 + T * 0.5, Z0 + 1.8), "Root"),
        ("Door_Rear", (1.68, D * 0.5 - T * 0.5, Z0), (1.68, D * 0.5 - T * 0.5, Z0 + 1.8), "Root"),
    ], col_rig)
    dbm_f = bmesh.new()
    _add_home_door(dbm_f, 1.00, 2.04, mat_leaf=9, mat_metal=17, mat_dark=11, mat_glass=12)
    df_obj = finalize_bm(dbm_f, f"{cfg['prefix']}_Door_Front", col_rig, mats, uv_scale=0.8, apply_auto_smooth_angle_deg=35.0)
    df_obj.location = Vector((-0.50, -D * 0.5 + T * 0.5, Z0))
    bpy.context.view_layer.update()
    bind_rigid(df_obj, arm, "Door_Front")

    dbm_r = bmesh.new()
    _add_home_door(dbm_r, 0.96, 2.02, mat_leaf=23, mat_metal=17, mat_dark=11, mat_glass=None)
    dr_obj = finalize_bm(dbm_r, f"{cfg['prefix']}_Door_Rear", col_rig, mats, uv_scale=0.8, apply_auto_smooth_angle_deg=35.0)
    dr_obj.location = Vector((1.68, D * 0.5 - T * 0.5, Z0))
    dr_obj.rotation_euler = (0, 0, math.pi)
    bpy.context.view_layer.update()
    bind_rigid(dr_obj, arm, "Door_Rear")

    set_pose_keys(arm, f"{cfg['prefix']}_FrontDoor_Open", {1: {"Door_Front": (None, (0, 0, 0))}, 40: {"Door_Front": (None, (0, 0, 1.45))}})
    set_pose_keys(arm, f"{cfg['prefix']}_RearDoor_Open", {1: {"Door_Rear": (None, (0, 0, 0))}, 40: {"Door_Rear": (None, (0, 0, 1.45))}})
    arm.animation_data.action = None
    for pb in arm.pose.bones:
        pb.rotation_euler = (0, 0, 0)

    make_lod_tiers(ext_obj, col_ext, ratios=(0.65, 0.45, 0.25), prefix=f"{cfg['prefix']}_Ext")
    col_proxy = make_box_collision_hull([
        ((0, 0, Z0 * 0.5), (W + 0.14, D + 0.14, Z0)),
        ((-2.45, -D * 0.5 + T * 0.5, 2.8), (3.9, T, 5.1)),
        ((2.45, -D * 0.5 + T * 0.5, 2.8), (3.9, T, 5.1)),
        ((0, D * 0.5 - T * 0.5, 2.8), (W, T, 5.1)),
        ((-W * 0.5 + T * 0.5, 0, 2.8), (T, D - 2 * T, 5.1)),
        ((W * 0.5 - T * 0.5, 0, 2.8), (T, D - 2 * T, 5.1)),
        ((0, 0, Z_EAVE + 0.9), (W + 0.6, D + 0.6, 1.8)),
    ], f"COL_{cfg['id']}", col_col)
    make_socket("SOCK_Porch_Entry", (0.0, -D * 0.5 - 1.1, Z0), col_col, parent=ext_obj)
    make_socket("SOCK_Rear_Exit", (1.2, D * 0.5 + 0.9, Z0), col_col, parent=ext_obj)

    render_objs = [ext_obj, plaque_obj, int_obj, df_obj, dr_obj]
    r_mesh = validate_mesh(render_objs, min_lod0_tris=5000, require_lods=True)
    r_tex = validate_textures(render_objs)
    r_rig = validate_rig([arm], required_clips=["FrontDoor", "RearDoor"])

    blend_path = MASTERS_P7 / f"{cfg['id']}.blend"
    save_blend(blend_path, pack_images=True)
    glb_path = EXPORTS_P7 / f"{cfg['id']}.glb"
    export_isolated_glb(glb_path, render_objs + [arm, col_proxy], only_action_prefix=f"{cfg['prefix']}_")

    arm.animation_data.action = None
    for pb in arm.pose.bones:
        pb.location = (0, 0, 0)
        pb.rotation_euler = (0, 0, 0)
    scene.frame_set(1)
    bpy.context.view_layer.update()

    out_dir = RENDERS_P7 / cfg["id"]
    out_dir.mkdir(parents=True, exist_ok=True)
    ground = p.get("ground_gravel", p["concrete_dark"])
    render_camera(scene, out_dir / "three_quarter.png", loc=(-10.5, -13.2, 4.4), target=(0.0, 0.0, 2.8), lens=34.0, width=768, height=480, samples=14, look="overcast", ground_mat=ground)
    col_fx = get_col("_IntFill")
    for lx, ly, lz, en in ((-2.2, -0.4, 2.55, 110.0), (2.2, 0.2, 2.55, 105.0)):
        ld = bpy.data.lights.new("HomeLamp", type="AREA")
        ld.size = 1.4
        ld.color = (1.0, 0.86, 0.66)
        ld.energy = en
        lo = bpy.data.objects.new("HomeLamp", ld)
        lo.location = (lx, ly, lz)
        lo.visible_glossy = False
        col_fx.objects.link(lo)
    if st == "i02":
        iloc, itgt = (-1.85, -2.95, 1.56), (-2.25, -0.25, 1.05)
    elif st == "i06":
        iloc, itgt = (-0.85, -2.85, 1.48), (-2.15, -0.35, 0.82)
    elif st == "i05":
        iloc, itgt = (-0.65, -0.25, 1.62), (-0.95, 2.75, 0.92)
    else:
        iloc, itgt = (2.75, -1.85, 1.56), (2.75, 1.45, 0.98)
    render_camera(scene, out_dir / "interior_hero.png", loc=iloc, target=itgt, lens=24.0, width=768, height=480, samples=16, look="overcast", ground_mat=ground)
    for o in list(col_fx.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    bpy.data.collections.remove(col_fx)
    make_contact_sheet([
        (f"{cfg['id']} Exterior", out_dir / "three_quarter.png"),
        (f"{cfg['id']} Interior", out_dir / "interior_hero.png"),
    ], out_dir / "review_sheet.png", cols=2, tile_w=640, tile_h=400)

    r_exp = validate_export(glb_path, expected_max_actions=2, require_images=True)
    report = {
        "asset": cfg["id"],
        "blend": str(blend_path.relative_to(REPO_ROOT)),
        "glb": str(glb_path.relative_to(REPO_ROOT)),
        "lod0_tris": r_mesh["total_lod0_tris"],
        "validation_mesh": r_mesh,
        "validation_textures": r_tex,
        "validation_rig": r_rig,
        "validation_export": r_exp,
    }
    write_json(REPO_ROOT / "blender" / "manifests" / cfg["manifest"], report)
    print(f"{cfg['prefix']}_DONE tris={r_mesh['total_lod0_tris']} mesh_ok={r_mesh['pass']} tex_ok={r_tex['pass']} rig_ok={r_rig['pass']} exp_ok={r_exp['pass']}")
    return report


def main() -> None:
    for cfg in HOMES:
        build_single_home(cfg)
    print("[DONE] All 5 West Road Hero Homes (I02-I06) built!")


if __name__ == "__main__":
    main()
