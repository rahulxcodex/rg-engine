#!/usr/bin/env python3
"""Build & export all 16 District H (East Works) GLB assets — Iteration 2 upgraded silhouettes."""
from __future__ import annotations

import json
import math
import sys
from pathlib import Path

import bmesh

REPO_ROOT = Path(__file__).resolve().parents[3]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from blender.scripts.phase14_fgh_assets.fgh_common import (  # noqa: E402
    EXPORTS_14,
    _pick_mat,
    add_bm_obj,
    bm_box,
    bm_chair_legged,
    bm_cyl,
    bm_framed_window,
    bm_ibeam,
    bm_lattice_pylon,
    bm_railing,
    bm_staircase,
    bm_strut,
    bm_table_legged,
    bm_torus,
    build_fgh_palette,
    build_outpost_2bay,
    build_walkup_home_shell,
    clear_scene,
    export_fgh_package,
)


def _mats():
    p = build_fgh_palette()
    return [
        _pick_mat(p, "foundry_conc"),      # 0: concrete base
        _pick_mat(p, "oxide_red"),         # 1: oxide red foundry steel
        _pick_mat(p, "steel_dark"),        # 2: dark industrial steel
        _pick_mat(p, "steel_galv"),        # 3: galvanized steel
        _pick_mat(p, "copper"),            # 4: copper windings
        _pick_mat(p, "foundry_slag"),      # 5: cooled/hot slag bed
        _pick_mat(p, "pressed_paper"),     # 6: pressed paper stacks
        _pick_mat(p, "wood_warm"),         # 7: wood / limewood saint
        _pick_mat(p, "wood_dark"),         # 8: dark wood
        _pick_mat(p, "paint_red"),         # 9: red jack / pennant
        _pick_mat(p, "safety_yellow"),     # 10: hazard / crane yellow
        _pick_mat(p, "emit_slag"),         # 11: glowing slag strip
        _pick_mat(p, "emit_sodium"),       # 12: sodium lamp
        _pick_mat(p, "emit_amber"),        # 13: voltage drop warning lamp
        _pick_mat(p, "decal_h1_convoy"),   # 14: H1 convoy sign
        _pick_mat(p, "decal_h2_press"),    # 15: H2 press sign
        _pick_mat(p, "decal_h4_voltage"),  # 16: H4 voltage sign
        _pick_mat(p, "cream_felt"),        # 17: cot / paper sheets
        _pick_mat(p, "steam_sheet"),       # 18: coolant steam curtain
    ]


def build_h1_convoy_gate() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.16), (14.8, 10.2, 0.32), bevel=0.03, mat_idx=0)
    # Twin 4-leg lattice gantry towers + overhead steel truss bridge
    for gx in (-5.6, 5.6):
        bm_lattice_pylon(bm, (gx, 1.2, 0.32), width=1.1, height=5.8, tiers=4, mat_idx=1)
    bm_ibeam(bm, (-6.0, 0.85, 6.2), (6.0, 0.85, 6.2), h=0.45, w=0.28, mat_idx=2)
    bm_ibeam(bm, (-6.0, 1.55, 6.2), (6.0, 1.55, 6.2), h=0.45, w=0.28, mat_idx=2)
    for tx in range(-5, 6):
        bm_strut(bm, (tx, 0.85, 6.0), (tx, 1.55, 6.4), 0.04, mat_idx=1)
    # Inspection booth with framed windows, recessed door & roof overhang
    bm_box(bm, (-3.4, -1.6, 1.65), (3.0, 2.6, 2.9), bevel=0.02, mat_idx=3)
    bm_box(bm, (-3.4, -1.6, 3.16), (3.5, 3.1, 0.16), mat_idx=2)
    bm_framed_window(bm, (-3.4, -0.28, 1.85), width=1.6, height=1.0, rot_z=0.0, m_frame=2, m_glass=3, m_mullion=1)
    bm_framed_window(bm, (-1.88, -1.6, 1.85), width=1.2, height=1.0, rot_z=math.pi * 0.5, m_frame=2, m_glass=3, m_mullion=1)
    bm_box(bm, (-3.4, -0.26, 2.65), (2.1, 0.06, 0.72), mat_idx=14)
    # Counterweighted boom arm + offset jersey barriers
    bm_box(bm, (1.6, 1.6, 0.65), (2.8, 1.0, 0.95), bevel=0.03, mat_idx=10)
    bm_box(bm, (4.2, 1.6, 0.72), (0.48, 0.48, 1.1), mat_idx=9)
    bm_cyl(bm, (1.6, 1.6, 1.25), 0.06, 0.05, 5.2, segments=10, rot=(0, math.pi * 0.5, 0), mat_idx=10)
    # Security mirror on gooseneck pole (joke prop)
    bm_cyl(bm, (3.2, -0.6, 1.4), 0.04, 0.04, 2.2, segments=10, mat_idx=2)
    bm_cyl(bm, (3.2, -0.6, 2.45), 0.36, 0.36, 0.08, segments=18, rot=(math.pi * 0.5, 0, 0.4), mat_idx=3)
    # Enclosed freight lift cage + dry cot
    for lx in (4.2, 6.2):
        for ly in (-3.6, -1.6):
            bm_box(bm, (lx, ly, 2.6), (0.14, 0.14, 4.9), mat_idx=2)
    bm_box(bm, (5.2, -2.6, 1.4), (1.9, 1.9, 0.14), mat_idx=3)
    bm_railing(bm, (4.3, -1.7, 1.47), (6.1, -1.7, 1.47), height=0.95, posts=3, mat_idx=10)
    bm_box(bm, (-3.6, 2.8, 0.50), (1.95, 0.88, 0.18), mat_idx=17)
    bm_box(bm, (0, 1.2, 5.75), (1.8, 0.36, 0.22), mat_idx=12)
    obj = add_bm_obj("BLDG_H1_Convoy_gate", bm, m)
    return export_fgh_package("BLDG_H1_Convoy_gate", "district_h", [obj])


def build_h2_paper_press() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.16), (13.2, 9.6, 0.32), bevel=0.03, mat_idx=0)
    # Enclosing rear & side industrial walls
    bm_box(bm, (0, -4.5, 2.5), (13.0, 0.32, 4.7), mat_idx=0)
    for sx in (-6.35, 6.35):
        bm_box(bm, (sx, -0.4, 2.5), (0.30, 8.2, 4.7), mat_idx=0)
    bm_box(bm, (0, -0.4, 4.95), (13.2, 8.8, 0.24), mat_idx=2)
    # Cast-iron side frames + raised roller bed + triple rollers
    for fy in (-1.9, 1.9):
        bm_box(bm, (0, fy, 1.65), (6.6, 0.24, 2.6), mat_idx=2)
    bm_box(bm, (0, 0, 0.92), (6.2, 3.6, 1.2), bevel=0.02, mat_idx=2)
    for rx in (-1.8, 0.0, 1.8):
        bm_cyl(bm, (rx, 0, 1.95), 0.48, 0.48, 3.55, segments=22, rot=(math.pi * 0.5, 0, 0), mat_idx=3)
    # Spoked side gear wheel + exterior service wheel
    for wy, wx in ((2.12, 0.0), (2.12, 3.2)):
        bm_torus(bm, (wx, wy, 1.48), 0.62, 0.065, major_seg=22, minor_seg=8, rot=(math.pi * 0.5, 0, 0), mat_idx=9)
        for sp in range(6):
            ang = sp * math.pi / 3.0
            bm_strut(bm, (wx, wy, 1.48), (wx + math.cos(ang) * 0.58, wy, 1.48 + math.sin(ang) * 0.58), 0.035, mat_idx=9)
    # Catch tray + strapped passenger form rolls + pulp bin
    bm_box(bm, (4.0, 0, 0.85), (1.7, 2.9, 0.14), mat_idx=6)
    for ry in (-2.4, -1.5):
        bm_cyl(bm, (-4.2, ry, 0.82), 0.48, 0.48, 1.4, segments=18, rot=(0, math.pi * 0.5, 0), mat_idx=6)
        bm_torus(bm, (-4.2, ry, 0.82), 0.49, 0.025, major_seg=18, minor_seg=6, rot=(0, math.pi * 0.5, 0), mat_idx=2)
    bm_box(bm, (-4.2, 2.1, 0.72), (1.8, 1.5, 1.15), mat_idx=1)
    bm_box(bm, (0, -2.6, 3.45), (0.62, 0.06, 1.48), rot=(0, 0, 0.12), mat_idx=9)
    bm_box(bm, (0, -4.3, 2.6), (2.5, 0.06, 0.96), mat_idx=15)
    obj = add_bm_obj("BLDG_H2_Paper_press", bm, m)
    return export_fgh_package("BLDG_H2_Paper_press", "district_h", [obj])


def build_h3_casting_floor() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.18), (16.4, 11.6, 0.36), bevel=0.03, mat_idx=0)
    # Twin concrete casting channels with glowing slag strips & heat shields
    for cy in (-2.4, 2.4):
        bm_box(bm, (0, cy, 0.42), (12.8, 1.95, 0.24), mat_idx=0)
        bm_box(bm, (0, cy, 0.56), (11.8, 0.95, 0.08), mat_idx=11)
        bm_box(bm, (0, cy, 0.52), (12.2, 1.45, 0.08), mat_idx=5)
        for hx in (-3.6, 3.6):
            bm_box(bm, (hx, cy + (1.1 if cy > 0 else -1.1), 1.35), (1.8, 0.14, 1.9), mat_idx=1)
    # Enclosing rear & end foundry cladding bays
    bm_box(bm, (-7.9, 0, 3.6), (0.32, 11.2, 6.8), mat_idx=2)
    bm_box(bm, (0, -5.4, 3.6), (15.8, 0.32, 6.8), mat_idx=2)
    # Oxide-red overhead gantry crane + yellow trolley + hook & cables
    for gx in (-6.8, 0.0, 6.8):
        for gy in (-4.8, 4.8):
            bm_box(bm, (gx, gy, 3.6), (0.44, 0.44, 6.8), mat_idx=1)
    bm_ibeam(bm, (-7.2, -4.8, 6.6), (7.2, -4.8, 6.6), h=0.45, w=0.28, mat_idx=1)
    bm_ibeam(bm, (-7.2, 4.8, 6.6), (7.2, 4.8, 6.6), h=0.45, w=0.28, mat_idx=1)
    bm_ibeam(bm, (-2.2, -5.0, 6.1), (-2.2, 5.0, 6.1), h=0.44, w=0.30, mat_idx=10)
    bm_box(bm, (-2.2, 0.0, 5.75), (1.1, 1.3, 0.52), mat_idx=10)
    for cy_c in (-0.3, 0.3):
        bm_strut(bm, (-2.2, cy_c, 5.5), (-2.2, cy_c, 3.2), 0.035, mat_idx=3)
    bm_torus(bm, (-2.2, 0.0, 3.05), 0.24, 0.05, major_seg=14, minor_seg=6, rot=(math.pi * 0.5, 0, 0), mat_idx=10)
    for sy in (-3.2, 3.2):
        bm_box(bm, (0, sy, 7.2), (16.0, 4.2, 0.24), mat_idx=2)
    bm_staircase(bm, (6.2, -4.2, 0.36), (6.2, 3.4, 4.6), width=1.25, steps=14, mat_idx=3)
    obj = add_bm_obj("BLDG_H3_Casting_floor", bm, m)
    return export_fgh_package("BLDG_H3_Casting_floor", "district_h", [obj])


def build_h4_coil_store() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.16), (12.8, 8.8, 0.32), bevel=0.03, mat_idx=0)
    # Enclosing rear + side walls + roof beams
    bm_box(bm, (0, -4.2, 2.5), (12.8, 0.30, 4.6), mat_idx=0)
    for sx in (-6.25, 6.25):
        bm_box(bm, (sx, 0, 2.5), (0.30, 8.4, 4.6), mat_idx=0)
    bm_box(bm, (0, 0, 4.88), (13.0, 8.8, 0.24), mat_idx=2)
    # Raised battery cradles + ribbed copper windings & terminal lugs
    for cx in (-3.6, -1.2, 1.2, 3.6):
        bm_box(bm, (cx, -1.8, 0.62), (1.65, 1.45, 0.62), mat_idx=2)
        if cx < 2.0:
            bm_cyl(bm, (cx, -1.8, 1.28), 0.56, 0.56, 0.72, segments=20, mat_idx=4)
            for ri in (-0.22, 0.0, 0.22):
                bm_torus(bm, (cx, -1.8, 1.28 + ri), 0.57, 0.04, major_seg=20, minor_seg=6, mat_idx=4)
            bm_box(bm, (cx, -1.8, 1.72), (0.28, 0.28, 0.18), mat_idx=3)
        else:
            bm_box(bm, (cx, -1.8, 0.96), (1.15, 1.15, 0.04), mat_idx=10)
    # Overhead cable tray + vertical drop to penstock + exchange lever + voltage row light
    bm_box(bm, (0, -2.6, 3.4), (11.2, 0.66, 0.16), mat_idx=3)
    bm_box(bm, (-5.4, -2.6, 1.9), (0.48, 0.36, 3.0), mat_idx=3)
    bm_box(bm, (4.8, -3.95, 1.65), (0.38, 0.24, 0.64), mat_idx=9)
    bm_strut(bm, (4.8, -3.82, 1.65), (4.8, -3.32, 2.08), 0.04, mat_idx=10)
    bm_box(bm, (0, -4.02, 2.65), (2.4, 0.06, 0.96), mat_idx=16)
    bm_box(bm, (0, -1.8, 4.4), (10.8, 0.32, 0.16), mat_idx=13)
    obj = add_bm_obj("BLDG_H4_Coil_store", bm, m)
    return export_fgh_package("BLDG_H4_Coil_store", "district_h", [obj])


def build_h5_tire_bay() -> dict:
    clear_scene()
    m = _mats()
    def _extra(bm: bmesh.types.BMesh):
        bm_box(bm, (-0.8, 0.6, 0.42), (0.48, 0.92, 0.28), mat_idx=9)
        bm_strut(bm, (-0.8, 0.95, 0.50), (-0.8, 1.65, 1.15), 0.035, mat_idx=9)
        for tz in (0.44, 0.74, 1.04):
            bm_torus(bm, (2.2, 1.2, tz), 0.36, 0.12, major_seg=18, minor_seg=8, mat_idx=2)
    obj = build_outpost_2bay("BLDG_H5_Tire_bay", m, 0, 1, 2, 2, 9, 7, 8, extra_fn=_extra)
    return export_fgh_package("BLDG_H5_Tire_bay", "district_h", [obj])


def _build_home(asset_id: str, interior_fn) -> dict:
    clear_scene()
    m = _mats()
    obj = build_walkup_home_shell(asset_id, m, 0, 1, 2, 7, 2, 9, 3, interior_fn=interior_fn)
    return export_fgh_package(asset_id, "homes", [obj])


def build_s09_copper_saints() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    for i in range(3):
        bm_box(bm, (-0.36 + i * 0.24, 0, 0.08), (0.14, 0.24, 0.03), bevel=0.004, mat_idx=4)
    # 8 cm carved limewood saint figure (base, torso, shoulders, head, halo)
    bm_cyl(bm, (0.36, 0, 0.05), 0.048, 0.044, 0.04, segments=14, mat_idx=7)
    bm_cyl(bm, (0.36, 0, 0.11), 0.034, 0.026, 0.12, segments=14, mat_idx=7)
    bm_cyl(bm, (0.36, 0, 0.19), 0.024, 0.020, 0.05, segments=14, mat_idx=7)
    bm_torus(bm, (0.36, 0, 0.21), 0.038, 0.006, major_seg=16, minor_seg=6, rot=(math.pi * 0.5, 0, 0), mat_idx=4)
    # Flanged copper return spool
    bm_cyl(bm, (0.0, 0.36, 0.18), 0.16, 0.16, 0.26, segments=20, mat_idx=4)
    for fz in (0.06, 0.30):
        bm_cyl(bm, (0.0, 0.36, fz), 0.23, 0.23, 0.03, segments=20, mat_idx=8)
    obj = add_bm_obj("PROP_H_S09_Copper_Saints", bm, m, uv_scale=2.0)
    return export_fgh_package("PROP_H_S09_Copper_Saints", "district_h", [obj])


def build_s10_night_wages() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.06), (0.50, 0.36, 0.10), bevel=0.01, mat_idx=3)
    for i in range(12):
        px = -0.18 + (i % 4) * 0.12
        py = -0.09 + (i // 4) * 0.09
        bm_box(bm, (px, py, 0.12), (0.095, 0.065, 0.042), bevel=0.004, mat_idx=17)
    bm_box(bm, (0.44, 0, 0.04), (0.52, 0.38, 0.04), rot=(0, -0.35, 0), mat_idx=3)
    # Folded thermal coat beside tin
    bm_box(bm, (-0.52, 0, 0.07), (0.36, 0.32, 0.12), bevel=0.02, mat_idx=8)
    obj = add_bm_obj("PROP_H_S10_Night_Wages", bm, m, uv_scale=2.0)
    return export_fgh_package("PROP_H_S10_Night_Wages", "district_h", [obj])


def build_r04_inspection_drum() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    # Welded pedestal + twin side bearing standards + drum + crescent-dented blank sheet + hand crank with grip
    bm_box(bm, (0, 0, 0.24), (1.16, 0.76, 0.48), bevel=0.02, mat_idx=2)
    for bx in (-0.50, 0.50):
        bm_box(bm, (bx, 0, 0.66), (0.10, 0.36, 0.44), mat_idx=2)
        bm_cyl(bm, (bx, 0, 0.80), 0.10, 0.10, 0.14, segments=14, rot=(0, math.pi * 0.5, 0), mat_idx=3)
    bm_cyl(bm, (0, 0, 0.80), 0.30, 0.30, 0.86, segments=22, rot=(0, math.pi * 0.5, 0), mat_idx=17)
    bm_box(bm, (0, 0.36, 0.62), (0.54, 0.04, 0.36), rot=(0.28, 0, 0), mat_idx=17)
    bm_strut(bm, (0.56, 0, 0.80), (0.76, 0.20, 0.94), 0.03, mat_idx=9)
    bm_cyl(bm, (0.82, 0.20, 0.94), 0.035, 0.035, 0.14, segments=10, rot=(0, math.pi * 0.5, 0), mat_idx=7)
    obj = add_bm_obj("PROP_H_R04_Inspection_Drum", bm, m, uv_scale=2.0)
    return export_fgh_package("PROP_H_R04_Inspection_Drum", "district_h", [obj])


def build_b06_arena_rig() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.10), (12.8, 8.6, 0.20), mat_idx=0)
    # Twin quench bays with outer/inner reopen gates, overhead nozzle manifolds, steam curtains & rivet clusters
    for side in (-1, 1):
        bm_box(bm, (side * 3.8, 0, 1.35), (0.28, 5.4, 2.5), mat_idx=1)
        bm_box(bm, (side * 3.8, 2.75, 1.15), (1.8, 0.16, 2.1), mat_idx=10)
        bm_cyl(bm, (side * 3.8, 0, 4.05), 0.12, 0.12, 5.0, segments=12, rot=(math.pi * 0.5, 0, 0), mat_idx=3)
        bm_box(bm, (side * 3.8, 0, 2.85), (0.06, 4.8, 2.2), mat_idx=18)
        # Multi-bolt 260-dmg rivet cluster
        bm_box(bm, (side * 2.4, -2.2, 1.18), (0.58, 0.22, 0.62), mat_idx=2)
        for rx in (-0.16, 0.16):
            for rz in (-0.16, 0.16):
                bm_cyl(bm, (side * 2.4 + rx, -2.06, 1.18 + rz), 0.055, 0.055, 0.10, segments=10, rot=(math.pi * 0.5, 0, 0), mat_idx=10)
    # Overhead moving crane girder + trolley + replacement rail coupling
    bm_ibeam(bm, (-6.0, 2.8, 4.8), (6.0, 2.8, 4.8), h=0.45, w=0.28, mat_idx=10)
    bm_box(bm, (0.0, 2.8, 4.42), (1.2, 1.0, 0.45), mat_idx=1)
    bm_box(bm, (0.0, 2.8, 1.55), (2.5, 1.15, 1.48), bevel=0.02, mat_idx=3)
    obj = add_bm_obj("PROP_H_B06_Casting_Floor_Arena_Rig", bm, m)
    return export_fgh_package("PROP_H_B06_Casting_Floor_Arena_Rig", "district_h", [obj])


def build_industrial_lane_kit() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.14), (12.4, 7.2, 0.28), mat_idx=0)
    # Portal walls + flared wing-walls + concrete box girder bridge
    for sx in (-5.6, 5.6):
        bm_box(bm, (sx, 0, 2.4), (0.52, 6.4, 4.4), mat_idx=0)
        bm_box(bm, (sx + (0.9 if sx > 0 else -0.9), 3.4, 1.45), (1.6, 0.44, 2.6), rot=(0, 0, 0.42 if sx > 0 else -0.42), mat_idx=0)
    bm_box(bm, (0, 0, 4.6), (12.2, 2.6, 0.56), mat_idx=2)
    bm_railing(bm, (-5.8, 1.2, 4.88), (5.8, 1.2, 4.88), height=0.98, posts=6, mat_idx=10)
    # Strapped pressed-paper lane dividers
    for bx in (-2.6, 2.6):
        bm_box(bm, (bx, 0, 0.92), (2.2, 1.4, 1.28), bevel=0.02, mat_idx=6)
        for sx in (-0.65, 0.65):
            bm_box(bm, (bx + sx, 0, 0.92), (0.08, 1.44, 1.32), mat_idx=2)
    # Pipe racks with flanges & mounting brackets
    for px in (-2.0, 2.0):
        bm_cyl(bm, (px, -2.6, 3.4), 0.14, 0.14, 11.4, segments=12, rot=(0, math.pi * 0.5, 0), mat_idx=3)
        for fx in (-4.0, 0.0, 4.0):
            bm_cyl(bm, (fx, -2.6, 3.4), 0.21, 0.21, 0.12, segments=12, rot=(0, math.pi * 0.5, 0), mat_idx=2)
    # Sodium lamp cage overhead
    bm_box(bm, (0, 0, 4.22), (1.8, 0.34, 0.18), mat_idx=12)
    bm_box(bm, (0, 0, 4.18), (1.92, 0.44, 0.04), mat_idx=2)
    obj = add_bm_obj("PROP_H_Industrial_Lane_Underpass_Kit", bm, m)
    return export_fgh_package("PROP_H_Industrial_Lane_Underpass_Kit", "district_h", [obj])


def main() -> None:
    records = [
        build_h1_convoy_gate(),
        build_h2_paper_press(),
        build_h3_casting_floor(),
        build_h4_coil_store(),
        build_h5_tire_bay(),
        _build_home("HOME_H01_Signed_Wages_Iron", lambda bm: (
            bm_table_legged(bm, (0, -1.3), 1.35, 0.74, 0.86, 0.28, m_top=7, m_leg=8),
            bm_box(bm, (-0.25, -1.3, 0.90), (0.36, 0.24, 0.06), bevel=0.01, mat_idx=2),
            bm_box(bm, (0.28, -1.3, 0.88), (0.28, 0.20, 0.03), mat_idx=17),
            bm_chair_legged(bm, (0, -0.52), rot_z=math.pi, m_wood=7),
        )),
        _build_home("HOME_H02_Paper_Cranes_Trail", lambda bm: (
            bm_box(bm, (-0.9, -0.8, 0.36), (0.28, 0.18, 0.10), rot=(0, 0, 0.2), mat_idx=17),
            bm_box(bm, (-0.9, -0.8, 0.44), (0.08, 0.34, 0.08), rot=(0.25, 0, 0.2), mat_idx=17),
            bm_box(bm, (0.0, -0.2, 0.36), (0.28, 0.18, 0.10), rot=(0, 0, -0.3), mat_idx=17),
            bm_box(bm, (0.0, -0.2, 0.44), (0.08, 0.34, 0.08), rot=(0.25, 0, -0.3), mat_idx=17),
            bm_box(bm, (0.9, 0.4, 0.36), (0.28, 0.18, 0.10), rot=(0, 0, 0.4), mat_idx=17),
            bm_box(bm, (0.9, 0.4, 0.44), (0.08, 0.34, 0.08), rot=(0.25, 0, 0.4), mat_idx=17),
        )),
        _build_home("HOME_H03_Postcard_Map_Wall", lambda bm: (
            bm_box(bm, (0, -2.35, 1.75), (2.4, 0.06, 1.4), mat_idx=17),
            bm_box(bm, (0.4, -2.30, 1.9), (0.14, 0.06, 0.14), mat_idx=9),
            bm_table_legged(bm, (0, -1.6), 1.6, 0.68, 0.84, 0.28, m_top=7, m_leg=8),
        )),
        _build_home("HOME_H04_Spare_Battery_Lamp", lambda bm: (
            bm_table_legged(bm, (0, -1.2), 1.2, 0.72, 0.84, 0.28, m_top=7, m_leg=8),
            bm_box(bm, (-0.25, -1.2, 0.96), (0.28, 0.22, 0.24), mat_idx=2),
            bm_cyl(bm, (0.22, -1.2, 1.00), 0.10, 0.10, 0.28, segments=12, mat_idx=12),
            bm_chair_legged(bm, (0, -0.45), rot_z=math.pi, m_wood=7),
        )),
        _build_home("HOME_H05_Fallen_Press_Roller", lambda bm: (
            bm_box(bm, (0, -1.2, 0.42), (1.85, 0.92, 0.22), bevel=0.03, mat_idx=17),
            bm_cyl(bm, (0.2, -0.4, 0.56), 0.26, 0.26, 1.65, segments=18, rot=(0, math.pi * 0.5, 0.25), mat_idx=3),
            bm_cyl(bm, (0.2, -0.4, 0.56), 0.08, 0.08, 1.92, segments=12, rot=(0, math.pi * 0.5, 0.25), mat_idx=2),
        )),
        _build_home("HOME_H06_Ash_Boot_Prints", lambda bm: (
            bm_box(bm, (-0.3, -0.8, 0.29), (0.16, 0.24, 0.015), mat_idx=2),
            bm_box(bm, (-0.3, -0.96, 0.29), (0.12, 0.09, 0.015), mat_idx=2),
            bm_box(bm, (0.12, -0.2, 0.29), (0.16, 0.24, 0.015), mat_idx=2),
            bm_box(bm, (0.12, -0.36, 0.29), (0.12, 0.09, 0.015), mat_idx=2),
            bm_box(bm, (-0.22, 0.4, 0.29), (0.16, 0.24, 0.015), mat_idx=2),
            bm_box(bm, (-0.22, 0.24, 0.29), (0.12, 0.09, 0.015), mat_idx=2),
        )),
        build_s09_copper_saints(),
        build_s10_night_wages(),
        build_r04_inspection_drum(),
        build_b06_arena_rig(),
        build_industrial_lane_kit(),
    ]
    (EXPORTS_14 / "district_h_manifest.json").write_text(json.dumps(records, indent=2))
    print(f"District H complete: {len(records)} GLBs")


if __name__ == "__main__":
    main()
