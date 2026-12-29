#!/usr/bin/env python3
"""Build & export all 15 District F (Civic Steps) GLB assets — Iteration 2 upgraded silhouettes."""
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
    bm_arch_span,
    bm_box,
    bm_chair_legged,
    bm_curtain_drape,
    bm_cyl,
    bm_framed_window,
    bm_ladder,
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
        _pick_mat(p, "foundry_conc"),      # 0: stone/concrete base
        _pick_mat(p, "plaster_plum"),      # 1: faded plum plaster
        _pick_mat(p, "canvas_cream"),      # 2: cream canvas awning
        _pick_mat(p, "plaster_cream"),     # 3: civic cream plaster
        _pick_mat(p, "bath_green"),        # 4: green bath tile
        _pick_mat(p, "velvet_crimson"),    # 5: velvet acoustic curtains
        _pick_mat(p, "brass"),             # 6: brass rods/rails
        _pick_mat(p, "steel_dark"),        # 7: dark iron/steel
        _pick_mat(p, "wood_warm"),         # 8: warm timber
        _pick_mat(p, "wood_dark"),         # 9: dark timber
        _pick_mat(p, "violet_flag"),       # 10: F5 violet stamp flag
        _pick_mat(p, "glass_clear"),       # 11: skylight/window glass
        _pick_mat(p, "steam_sheet"),       # 12: steam curtain card
        _pick_mat(p, "emit_green"),        # 13: green lamp / exit light
        _pick_mat(p, "decal_f1_hooks"),    # 14: F1 hooks sign
        _pick_mat(p, "decal_f2_tag"),      # 15: F2 disputed tag 49
        _pick_mat(p, "decal_f4_b12"),      # 16: F4 seat B12 plaque
        _pick_mat(p, "decal_f5_stamp"),    # 17: F5 copy booth sign
        _pick_mat(p, "cream_felt"),        # 18: linen / towel boat
    ]


def build_f1_shelter_hotel() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.16), (14.4, 9.8, 0.32), bevel=0.03, mat_idx=0)
    bm_box(bm, (0, -4.4, 3.6), (14.0, 0.38, 6.8), bevel=0.02, mat_idx=1)
    for sx in (-6.8, 6.8):
        bm_box(bm, (sx, -1.2, 3.6), (0.36, 6.8, 6.8), bevel=0.02, mat_idx=1)
        bm_framed_window(bm, (sx + (0.2 if sx > 0 else -0.2), -1.2, 2.2), width=1.6, height=1.8, rot_z=(math.pi * 0.5 if sx > 0 else -math.pi * 0.5), m_frame=3, m_glass=11, m_mullion=7)
    bm_box(bm, (-4.2, -4.18, 2.2), (2.4, 0.08, 3.8), mat_idx=3)
    # Colonnade pillars + sculpted curved masonry arches + cream canvas awning
    for cx in (-5.6, -2.8, 0.0, 2.8, 5.6):
        bm_cyl(bm, (cx, 3.2, 2.2), 0.24, 0.28, 4.0, segments=14, mat_idx=3)
        bm_box(bm, (cx, 3.2, 4.25), (0.64, 0.64, 0.22), bevel=0.02, mat_idx=3)
    for ax in (-4.2, -1.4, 1.4, 4.2):
        bm_arch_span(bm, (ax, 3.2, 4.25), span=2.8, height=1.1, thickness=0.38, segs=9, mat_idx=3)
    bm_box(bm, (0, 3.2, 5.55), (13.6, 0.52, 0.72), bevel=0.02, mat_idx=1)
    bm_box(bm, (0, 4.55, 4.38), (13.0, 2.2, 0.10), rot=(0.24, 0, 0), bevel=0.01, mat_idx=2)
    # 48 numbered hooks in 6 groups of 8
    for g in range(6):
        gx = -4.8 + g * 1.92
        bm_box(bm, (gx, -4.12, 1.85), (1.45, 0.08, 0.24), mat_idx=8)
        for h in range(8):
            hx = gx - 0.63 + h * 0.18
            bm_cyl(bm, (hx, -4.02, 1.85), 0.018, 0.018, 0.16, segments=8, rot=(math.pi * 0.5, 0, 0), mat_idx=6)
    bm_box(bm, (0, -4.10, 2.75), (2.6, 0.06, 0.95), mat_idx=14)
    # Laundry hatch & trolley
    bm_box(bm, (4.8, -4.15, 1.05), (1.8, 0.18, 1.55), mat_idx=7)
    bm_box(bm, (4.8, -2.5, 0.62), (1.15, 0.72, 0.68), bevel=0.02, mat_idx=18)
    for wx in (4.35, 5.25):
        for wy in (-2.75, -2.25):
            bm_cyl(bm, (wx, wy, 0.20), 0.08, 0.08, 0.06, segments=10, rot=(0, math.pi * 0.5, 0), mat_idx=7)
    bm_box(bm, (-4.8, -2.1, 0.52), (1.95, 0.88, 0.18), bevel=0.02, mat_idx=18)
    bm_box(bm, (-4.8, -2.1, 0.40), (2.02, 0.94, 0.10), mat_idx=7)
    bm_box(bm, (0, -0.8, 7.15), (14.4, 8.6, 0.42), bevel=0.03, mat_idx=3)
    obj = add_bm_obj("BLDG_F1_Shelter_hotel", bm, m)
    return export_fgh_package("BLDG_F1_Shelter_hotel", "district_f", [obj])


def build_f2_registry() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.16), (12.0, 9.0, 0.32), bevel=0.03, mat_idx=0)
    bm_box(bm, (0, -4.3, 2.6), (12.0, 0.32, 4.8), bevel=0.02, mat_idx=3)
    bm_box(bm, (-5.84, 0, 2.6), (0.32, 8.6, 4.8), bevel=0.02, mat_idx=3)
    bm_box(bm, (5.84, 0, 2.6), (0.32, 8.6, 4.8), bevel=0.02, mat_idx=3)
    # Front pilasters & doorway lintel framing entry
    for px in (-5.6, -2.4, 2.4, 5.6):
        bm_box(bm, (px, 4.2, 2.6), (0.56, 0.42, 4.8), mat_idx=1)
    bm_box(bm, (0, 4.2, 4.55), (12.0, 0.46, 0.85), mat_idx=1)
    bm_box(bm, (0, -4.48, 1.35), (1.6, 0.14, 1.4), mat_idx=7)
    # Sorting desk, twin tag trays & reversed queue rails
    bm_box(bm, (0, -1.8, 1.02), (6.4, 0.95, 0.12), bevel=0.02, mat_idx=8)
    bm_box(bm, (0, -1.8, 0.62), (6.1, 0.80, 0.72), mat_idx=9)
    for tx in (-1.4, 1.4):
        bm_box(bm, (tx, -1.8, 1.18), (0.85, 0.56, 0.18), bevel=0.01, mat_idx=6)
    for qx in (-2.6, -1.0, 1.0, 2.6):
        bm_railing(bm, (qx, 2.2, 0.32), (qx, -0.6, 0.32), height=0.95, posts=3, mat_idx=6)
    bm_box(bm, (-4.5, -2.8, 2.3), (1.4, 1.4, 4.2), bevel=0.02, mat_idx=7)
    bm_box(bm, (-4.5, -2.05, 1.45), (0.96, 0.08, 1.15), mat_idx=8)
    bm_cyl(bm, (2.9, -1.8, 1.24), 0.16, 0.18, 0.12, segments=16, mat_idx=6)
    bm_cyl(bm, (2.9, -1.8, 2.65), 0.22, 0.14, 0.22, segments=14, mat_idx=13)
    bm_strut(bm, (2.9, -1.8, 2.75), (2.9, -1.8, 4.75), 0.025, mat_idx=7)
    bm_box(bm, (0, -4.08, 2.45), (2.4, 0.06, 0.96), mat_idx=15)
    bm_box(bm, (0, 0, 5.12), (12.4, 9.4, 0.32), bevel=0.03, mat_idx=1)
    obj = add_bm_obj("BLDG_F2_Registry", bm, m)
    return export_fgh_package("BLDG_F2_Registry", "district_f", [obj])


def build_f3_public_baths() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.16), (13.4, 9.6, 0.32), bevel=0.03, mat_idx=0)
    bm_box(bm, (0, -4.5, 2.4), (13.2, 0.30, 4.4), bevel=0.02, mat_idx=4)
    bm_box(bm, (-6.45, 0, 2.4), (0.30, 9.0, 4.4), bevel=0.02, mat_idx=4)
    bm_box(bm, (6.45, 0, 2.4), (0.30, 9.0, 4.4), bevel=0.02, mat_idx=4)
    # Front bathhouse facade piers framing wide entry
    for fx in (-5.6, -2.6, 2.6, 5.6):
        bm_box(bm, (fx, 4.4, 2.4), (0.85, 0.36, 4.4), mat_idx=4)
    bm_box(bm, (0, 4.4, 4.1), (13.2, 0.42, 0.95), mat_idx=3)
    # Tiled recessed bath basins + brass tap stands + drains
    for bx in (-4.8, -1.6, 1.6):
        bm_box(bm, (bx, 0.6, 0.42), (2.4, 3.8, 0.24), mat_idx=4)
        bm_cyl(bm, (bx, -1.1, 0.92), 0.04, 0.04, 0.85, segments=10, mat_idx=6)
        bm_cyl(bm, (bx, 0.6, 0.55), 0.12, 0.12, 0.04, segments=12, mat_idx=7)
    # Waist-high green tile dividers + brass vent rods + steam curtains
    for dx in (-3.2, 0.0, 3.2):
        bm_box(bm, (dx, 0.2, 0.88), (0.24, 5.4, 1.35), bevel=0.02, mat_idx=4)
        bm_cyl(bm, (dx, 0.2, 2.85), 0.04, 0.04, 5.8, segments=12, rot=(math.pi * 0.5, 0, 0), mat_idx=6)
        bm_box(bm, (dx, 0.2, 2.20), (0.04, 4.8, 1.25), mat_idx=12)
    for fx in (-2.4, -1.6, 1.6, 2.4):
        bm_box(bm, (fx, -2.9, 1.45), (0.76, 0.08, 2.3), rot=(0, 0, 0.35 if fx < 0 else -0.35), mat_idx=8)
    # Dry chair (legged!) + towel-boat joke prop
    bm_chair_legged(bm, (4.8, 2.2), rot_z=0.0, z_floor=0.32, m_wood=8)
    bm_box(bm, (4.8, 2.2, 0.84), (0.38, 0.22, 0.12), bevel=0.03, mat_idx=18)
    # Roof perimeter + mullioned glass skylight + exit light
    for sx in (-4.4, 4.4):
        bm_box(bm, (sx, 0, 4.72), (4.6, 9.6, 0.28), mat_idx=3)
    for sy in (-3.2, 3.2):
        bm_box(bm, (0, sy, 4.72), (4.4, 3.2, 0.28), mat_idx=3)
    bm_box(bm, (0, 0, 4.82), (4.4, 3.4, 0.08), mat_idx=11)
    for mx in (-1.1, 0.0, 1.1):
        bm_box(bm, (mx, 0, 4.86), (0.08, 3.4, 0.10), mat_idx=7)
    for my in (-0.85, 0.85):
        bm_box(bm, (0, my, 4.86), (4.4, 0.08, 0.10), mat_idx=7)
    bm_box(bm, (0, 4.1, 4.35), (0.72, 0.14, 0.28), mat_idx=13)
    obj = add_bm_obj("BLDG_F3_Public_baths", bm, m)
    return export_fgh_package("BLDG_F3_Public_baths", "district_f", [obj])


def build_f4_hearing_hall() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.18), (15.0, 12.0, 0.36), bevel=0.03, mat_idx=0)
    bm_box(bm, (0, -3.8, 0.68), (11.2, 3.6, 0.68), bevel=0.02, mat_idx=8)
    bm_box(bm, (0, -2.6, 1.56), (0.78, 0.56, 1.12), bevel=0.02, mat_idx=9)
    for row in range(3):
        rad = 4.2 + row * 1.35
        n_seg = 9 + row * 2
        for i in range(n_seg):
            ang = math.radians(-68 + (136.0 * i) / max(n_seg - 1, 1))
            px = math.sin(ang) * rad
            py = -1.6 + math.cos(ang) * rad
            bm_box(bm, (px, py, 0.56 + row * 0.22), (0.92, 0.52, 0.48), rot=(0, 0, -ang), bevel=0.015, mat_idx=8)
            bm_box(bm, (px, py + math.cos(ang) * 0.22, 0.96 + row * 0.22), (0.92, 0.10, 0.56), rot=(0, 0, -ang), mat_idx=9)
    bm_box(bm, (0.0, 2.6, 0.88), (0.98, 0.58, 0.16), rot=(-0.22, 0, 0), mat_idx=6)
    bm_box(bm, (0.0, 2.95, 1.12), (0.75, 0.05, 0.36), mat_idx=16)
    bm_curtain_drape(bm, (-5.4, -4.9, 3.6), 2.8, 5.2, folds=7, amp=0.14, mat_idx=5)
    bm_curtain_drape(bm, (5.4, -4.9, 3.6), 2.8, 5.2, folds=7, amp=0.14, mat_idx=5)
    for mx in (-3.2, 3.2):
        bm_cyl(bm, (mx, -2.5, 1.62), 0.025, 0.025, 1.24, segments=10, mat_idx=6)
        bm_cyl(bm, (mx, -2.5, 1.04), 0.20, 0.22, 0.06, segments=14, mat_idx=7)
    bm_railing(bm, (-5.2, -2.0, 1.02), (5.2, -2.0, 1.02), height=0.88, posts=6, mat_idx=6)
    bm_box(bm, (0, -5.6, 3.4), (14.4, 0.36, 6.2), mat_idx=1)
    bm_box(bm, (0, 5.4, 4.4), (4.6, 2.0, 2.4), bevel=0.02, mat_idx=3)
    bm_box(bm, (0, 4.38, 4.4), (2.2, 0.08, 0.85), mat_idx=11)
    for sx in (-7.2, 7.2):
        bm_box(bm, (sx, 0, 3.2), (0.42, 11.4, 5.9), mat_idx=3)
    # Overhead steel roof trusses spanning hall
    for ty in (-3.2, 0.0, 3.2):
        bm_strut(bm, (-7.2, ty, 6.2), (7.2, ty, 6.2), 0.14, mat_idx=7)
    obj = add_bm_obj("BLDG_F4_Hearing_hall", bm, m)
    return export_fgh_package("BLDG_F4_Hearing_hall", "district_f", [obj])


def build_f5_copy_booth() -> dict:
    clear_scene()
    m = _mats()
    def _extra(bm: bmesh.types.BMesh):
        bm_cyl(bm, (-3.6, 2.4, 2.65), 0.045, 0.055, 5.0, segments=10, mat_idx=7)
        bm_box(bm, (-2.85, 2.4, 4.55), (1.42, 0.05, 0.86), mat_idx=10)
        bm_box(bm, (-2.0, -1.65, 1.02), (0.58, 0.36, 0.16), mat_idx=18)
        bm_box(bm, (-1.2, -1.65, 1.00), (0.44, 0.32, 0.12), mat_idx=18)
        bm_box(bm, (-1.75, -2.20, 2.25), (1.9, 0.06, 0.86), mat_idx=17)
    obj = build_outpost_2bay("BLDG_F5_Copy_booth", m, 0, 3, 1, 7, 10, 8, 9, extra_fn=_extra)
    return export_fgh_package("BLDG_F5_Copy_booth", "district_f", [obj])


def _build_home(asset_id: str, interior_fn) -> dict:
    clear_scene()
    m = _mats()
    obj = build_walkup_home_shell(asset_id, m, 0, 1, 7, 8, 6, 10, 11, interior_fn=interior_fn)
    return export_fgh_package(asset_id, "homes", [obj])


def build_s13_all_rise() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (-0.18, 0, 0.08), (0.30, 0.18, 0.03), bevel=0.005, mat_idx=18)
    bm_box(bm, (-0.18, 0, 0.10), (0.24, 0.10, 0.01), mat_idx=14)
    bm_box(bm, (0.18, 0, 0.10), (0.36, 0.26, 0.09), bevel=0.02, mat_idx=7)
    bm_torus(bm, (0.18, 0.02, 0.16), 0.06, 0.016, major_seg=18, minor_seg=8, mat_idx=6)
    bm_cyl(bm, (0.24, 0.02, 0.16), 0.022, 0.016, 0.04, segments=12, mat_idx=18)
    obj = add_bm_obj("PROP_F_S13_All_Rise", bm, m, uv_scale=2.0)
    return export_fgh_package("PROP_F_S13_All_Rise", "district_f", [obj])


def build_s14_stamp_duty() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_cyl(bm, (-0.24, 0, 0.06), 0.18, 0.14, 0.09, segments=20, mat_idx=6)
    bm_cyl(bm, (-0.24, 0, 0.11), 0.08, 0.07, 0.08, segments=16, mat_idx=10)
    bm_box(bm, (0.26, 0, 0.07), (0.40, 0.36, 0.10), bevel=0.015, mat_idx=4)
    bm_box(bm, (0.26, 0, 0.13), (0.20, 0.20, 0.03), bevel=0.006, mat_idx=0)
    bm_box(bm, (0.26, 0, 0.15), (0.18, 0.12, 0.01), mat_idx=15)
    obj = add_bm_obj("PROP_F_S14_Stamp_Duty", bm, m, uv_scale=2.0)
    return export_fgh_package("PROP_F_S14_Stamp_Duty", "district_f", [obj])


def build_b03_arena_rig() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.08), (10.6, 6.8, 0.16), mat_idx=0)
    for side in (-1, 1):
        bm_railing(bm, (side * 3.8, -2.6, 0.16), (side * 3.8, 2.6, 0.16), height=0.98, posts=4, mat_idx=6)
        # Stage drop catch tower + pulley sheave + coiled rope + breakable brass buckle (100 dmg each)
        bm_box(bm, (side * 4.4, -2.4, 1.9), (0.26, 0.26, 3.4), mat_idx=7)
        bm_torus(bm, (side * 4.4, -2.2, 3.35), 0.22, 0.04, major_seg=18, minor_seg=8, rot=(0, math.pi * 0.5, 0), mat_idx=6)
        bm_box(bm, (side * 4.4, -2.1, 1.65), (0.44, 0.28, 0.40), bevel=0.02, mat_idx=6)
        bm_torus(bm, (side * 4.4, -1.94, 1.65), 0.14, 0.03, major_seg=14, minor_seg=6, rot=(math.pi * 0.5, 0, 0), mat_idx=7)
        bm_strut(bm, (side * 4.4, -2.1, 1.84), (side * 4.4, -2.2, 3.35), 0.045, mat_idx=5)
        bm_torus(bm, (side * 3.9, -2.2, 0.24), 0.28, 0.055, major_seg=18, minor_seg=6, mat_idx=5)
    # Memorial chair (legged!) + ornate crooked brass cane handle
    bm_chair_legged(bm, (0, 1.4), rot_z=0.0, z_floor=0.16, m_wood=9)
    bm_cyl(bm, (0.24, 1.25, 0.72), 0.024, 0.018, 0.96, segments=10, rot=(0.18, 0, 0), mat_idx=6)
    bm_torus(bm, (0.24, 1.15, 1.18), 0.06, 0.018, major_seg=14, minor_seg=6, rot=(0, math.pi * 0.5, 0), mat_idx=6)
    obj = add_bm_obj("PROP_F_B03_Hearing_Hall_Arena_Rig", bm, m)
    return export_fgh_package("PROP_F_B03_Hearing_Hall_Arena_Rig", "district_f", [obj])


def build_civic_steps_laundry_lift() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_staircase(bm, (0, -3.5, 0.0), (0, 2.5, 2.4), width=6.4, steps=12, mat_idx=0)
    for ax in (-3.6, 0.0, 3.6):
        bm_cyl(bm, (ax, 3.2, 4.1), 0.26, 0.30, 3.4, segments=14, mat_idx=1)
    for sx in (-1.8, 1.8):
        bm_arch_span(bm, (sx, 3.2, 5.2), span=3.6, height=1.2, thickness=0.42, segs=9, mat_idx=3)
    bm_box(bm, (0, 3.2, 6.55), (8.4, 0.64, 0.48), bevel=0.02, mat_idx=3)
    for rx in (4.8, 6.2):
        bm_box(bm, (rx, 0.2, 2.9), (0.14, 0.14, 5.8), mat_idx=7)
    bm_box(bm, (5.5, 0.2, 1.85), (1.28, 1.28, 0.12), mat_idx=8)
    bm_railing(bm, (4.9, -0.4, 1.91), (6.1, -0.4, 1.91), height=0.95, posts=2, mat_idx=6)
    bm_ladder(bm, (6.5, 0.2, 0.0), 5.6, 0.45, mat_idx=7)
    obj = add_bm_obj("PROP_F_Civic_Steps_Laundry_Lift_Kit", bm, m)
    return export_fgh_package("PROP_F_Civic_Steps_Laundry_Lift_Kit", "district_f", [obj])


def main() -> None:
    records = [
        build_f1_shelter_hotel(),
        build_f2_registry(),
        build_f3_public_baths(),
        build_f4_hearing_hall(),
        build_f5_copy_booth(),
        _build_home("HOME_F01_Bag_Drawing_Roster", lambda bm: (
            bm_table_legged(bm, (-1.6, -1.5), 1.5, 0.76, 0.90, 0.28, m_top=8, m_leg=9),
            bm_chair_legged(bm, (-1.6, -0.68), rot_z=math.pi, m_wood=8),
            bm_cyl(bm, (1.4, -1.4, 0.75), 0.14, 0.18, 0.92, segments=12, mat_idx=10),
        )),
        _build_home("HOME_F02_Miniature_Theatre", lambda bm: (
            bm_table_legged(bm, (0, -1.3), 1.8, 0.95, 0.86, 0.28, m_top=8, m_leg=9),
            bm_box(bm, (0, -1.3, 1.32), (1.15, 0.62, 0.84), mat_idx=9),
            bm_curtain_drape(bm, (0, -0.98, 1.32), 0.92, 0.68, folds=5, amp=0.05, mat_idx=5),
        )),
        _build_home("HOME_F03_Date_Stamp_Loaf", lambda bm: (
            bm_table_legged(bm, (-1.2, -1.4), 1.4, 0.72, 0.88, 0.28, m_top=8, m_leg=9),
            bm_box(bm, (-1.2, -1.4, 0.96), (0.36, 0.22, 0.11), bevel=0.03, mat_idx=2),
            bm_cyl(bm, (-1.2, -1.4, 1.10), 0.04, 0.035, 0.18, segments=10, mat_idx=6),
            bm_chair_legged(bm, (-1.2, -0.58), rot_z=math.pi, m_wood=8),
        )),
        _build_home("HOME_F04_Uniform_Vent_Wheel", lambda bm: (
            bm_torus(bm, (1.5, -2.32, 1.45), 0.34, 0.045, major_seg=20, minor_seg=8, rot=(math.pi * 0.5, 0, 0), mat_idx=7),
            bm_box(bm, (1.5, -2.22, 1.65), (0.48, 0.12, 0.32), bevel=0.02, mat_idx=10),
            bm_chair_legged(bm, (-1.2, -1.1), rot_z=0.4, m_wood=8),
        )),
        _build_home("HOME_F05_Rolling_Dress_Form", lambda bm: (
            bm_cyl(bm, (0.0, 1.2, 1.18), 0.22, 0.18, 0.76, segments=14, mat_idx=18),
            bm_cyl(bm, (0.0, 1.2, 0.62), 0.04, 0.04, 0.72, segments=10, mat_idx=7),
            bm_box(bm, (0.0, 1.2, 0.34), (0.56, 0.56, 0.08), mat_idx=9),
            bm_cyl(bm, (-0.22, 0.98, 0.28), 0.04, 0.04, 0.04, segments=8, rot=(0, math.pi * 0.5, 0), mat_idx=7),
            bm_cyl(bm, (0.22, 0.98, 0.28), 0.04, 0.04, 0.04, segments=8, rot=(0, math.pi * 0.5, 0), mat_idx=7),
        )),
        _build_home("HOME_F06_Fallen_Pigeonholes", lambda bm: (
            bm_box(bm, (-0.8, -0.9, 0.62), (1.8, 0.62, 0.78), rot=(0.24, 0.14, 0.35), mat_idx=8),
            bm_box(bm, (-0.8, -0.9, 0.66), (1.6, 0.06, 0.70), rot=(0.24, 0.14, 0.35), mat_idx=9),
            bm_box(bm, (0.8, -0.6, 0.30), (0.28, 0.18, 0.025), rot=(0, 0, 0.4), mat_idx=18),
            bm_box(bm, (1.1, -0.4, 0.30), (0.28, 0.18, 0.025), rot=(0, 0, -0.3), mat_idx=18),
            bm_box(bm, (0.6, -0.2, 0.30), (0.28, 0.18, 0.025), rot=(0, 0, 0.15), mat_idx=18),
        )),
        build_s13_all_rise(),
        build_s14_stamp_duty(),
        build_b03_arena_rig(),
        build_civic_steps_laundry_lift(),
    ]
    (EXPORTS_14 / "district_f_manifest.json").write_text(json.dumps(records, indent=2))
    print(f"District F complete: {len(records)} GLBs")


if __name__ == "__main__":
    main()
