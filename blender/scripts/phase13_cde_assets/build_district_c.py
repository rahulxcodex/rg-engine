#!/usr/bin/env python3
"""Build & export all 14 District C (Lake Vela) missing GLBs with Cycles contact sheets."""
from __future__ import annotations

import json
import math
import sys
from pathlib import Path
from typing import Dict, List

import bmesh
import bpy

REPO_ROOT = Path(__file__).resolve().parents[3]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from blender.scripts.phase13_cde_assets.cde_common import (  # noqa: E402
    add_bm_obj,
    bm_box,
    bm_card_with_uv,
    bm_catenary,
    bm_chain,
    bm_corrugated_panel,
    bm_corrugated_roof,
    bm_curtain_drape,
    bm_cyl,
    bm_detailed_window,
    bm_ibeam,
    bm_ladder,
    bm_railing,
    bm_ribbon_draped,
    bm_staircase,
    bm_strut,
    bm_torus,
    build_cde_palette,
    build_outpost_2bay,
    clear_scene,
    export_cde_package,
    _pick_mat,
)


def _mats(p: Dict[str, bpy.types.Material]):
    p = build_cde_palette()
    return [
        _pick_mat(p, "dam_concrete_wet", "concrete_raw"),   # 0: concrete/stone
        _pick_mat(p, "plaster_weathered", "concrete_raw"),  # 1: plaster wall
        _pick_mat(p, "wood_dark", "wood_aged"),             # 2: dark wood
        _pick_mat(p, "rust_iron", "steel_dark"),            # 3: iron/steel
        _pick_mat(p, "lake_blue"),                          # 4: blue flood paint
        _pick_mat(p, "resort_red"),                         # 5: red resort canvas
        _pick_mat(p, "hazard_yellow"),                      # 6: yellow stripe
        _pick_mat(p, "pool_tile_aqua"),                     # 7: aqua pool tile
        _pick_mat(p, "pool_tile_red"),                      # 8: red chipped lane tile
        _pick_mat(p, "water_pool"),                         # 9: independent pool water
        _pick_mat(p, "glass_clear", "water_pool"),          # 10: glass
        _pick_mat(p, "canvas_slate"),                       # 11: slate canvas/linen
        _pick_mat(p, "rope_orange"),                        # 12: orange rope
        _pick_mat(p, "decal_flood_gauge"),                  # 13: C1 flood gauge
        _pick_mat(p, "decal_room_69"),                      # 14: C2 room digit 6/9
        _pick_mat(p, "decal_lane_1"),                       # 15
        _pick_mat(p, "decal_lane_2"),                       # 16
        _pick_mat(p, "decal_lane_3"),                       # 17
        _pick_mat(p, "decal_lane_4"),                       # 18
        _pick_mat(p, "decal_survey_map"),                   # 19: relief model map
        _pick_mat(p, "emit_luminous"),                      # 20: luminous guide strip
        _pick_mat(p, "brass_aged", "hazard_yellow"),        # 21: brass/copper
        _pick_mat(p, "lemon_paint"),                        # 22: yellow/lemon trim
    ]


def build_c1_resort_gate(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    uv = bm.loops.layers.uv.verify()
    # Twin gate pillars with blue climbing flood ticks
    bm_box(bm, (0, 0, 0.12), (12.0, 5.2, 0.24), bevel=0.02, mat_idx=0)
    for sx in (-3.6, 3.6):
        bm_box(bm, (sx, 0, 2.7), (1.15, 1.15, 5.16), bevel=0.03, mat_idx=1)
        bm_box(bm, (sx, 0, 5.42), (1.42, 1.42, 0.28), bevel=0.02, mat_idx=0)
        for i in range(8):
            bm_box(bm, (sx, 0.59, 0.65 + i * 0.45), (0.55 + (0.2 if i % 2 == 0 else 0.0), 0.03, 0.07), bevel=0.004, mat_idx=4)
    # Cross archway truss + high-path roof flags
    bm_ibeam(bm, (-3.6, 0, 4.95), (3.6, 0, 4.95), h=0.34, w=0.22, t=0.03, mat_idx=3)
    bm_box(bm, (0, 0, 5.55), (8.6, 2.4, 0.24), bevel=0.02, mat_idx=2)
    for fx in (-3.2, -1.6, 0.0, 1.6, 3.2):
        bm_cyl(bm, (fx, 0.0, 6.45), 0.035, 0.03, 1.6, segments=8, mat_idx=3)
        bm_box(bm, (fx + 0.34, 0.0, 6.95), (0.68, 0.03, 0.42), bevel=0.004, mat_idx=5)
    # Strung canceled luggage tags across low entry
    bm_catenary(bm, (-3.0, 0.2, 2.35), (3.0, 0.2, 2.35), sag=0.42, r=0.018, steps=18, mat_idx=12)
    for i in range(9):
        t = (i + 1) / 10.0
        tx = -3.0 + 6.0 * t
        tz = 2.35 - 4.0 * 0.42 * t * (1.0 - t) - 0.14
        bm_box(bm, (tx, 0.2, tz), (0.22, 0.02, 0.32), rot=(0, (i % 3 - 1) * 0.14, 0.08), bevel=0.003, mat_idx=22 if i % 2 == 0 else 5)
    # Fallen gauge board leaning near left pillar
    bm_card_with_uv(bm, uv, (-2.1, 1.25, 0.92), 0.72, 1.55, rot=(math.radians(72), 0, math.radians(-18)), mat_idx=13, double_sided_thickness=0.04)
    # Lake tram landing deck & bollards
    bm_box(bm, (0.0, -2.15, 0.28), (9.2, 2.4, 0.16), bevel=0.02, mat_idx=2)
    bm_railing(bm, (-4.4, -3.2, 0.36), (-1.4, -3.2, 0.36), height=1.02, posts=4, mat_idx=3)
    bm_railing(bm, (1.4, -3.2, 0.36), (4.4, -3.2, 0.36), height=1.02, posts=4, mat_idx=3)
    for bx in (-1.3, 1.3):
        bm_cyl(bm, (bx, -3.1, 0.58), 0.14, 0.16, 0.48, segments=12, mat_idx=6)
    obj = add_bm_obj("BLDG_C1_Resort_gate", bm, m)
    return export_cde_package("BLDG_C1_Resort_gate", "district_c", [obj])


def build_c2_lake_infirmary(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    uv = bm.loops.layers.uv.verify()
    # Foundation + main infirmary shell
    bm_box(bm, (0, 0, 0.18), (11.0, 8.0, 0.36), bevel=0.02, mat_idx=0)
    bm_box(bm, (-5.3, 0, 2.2), (0.32, 7.6, 3.7), bevel=0.02, mat_idx=1)
    bm_box(bm, (5.3, 0, 2.2), (0.32, 7.6, 3.7), bevel=0.02, mat_idx=1)
    bm_box(bm, (0, -3.8, 2.2), (10.9, 0.32, 3.7), bevel=0.02, mat_idx=1)
    # Front wall flanking wide refuge glass bay
    for sx in (-3.6, 3.6):
        bm_box(bm, (sx, 3.8, 2.2), (3.6, 0.32, 3.7), bevel=0.02, mat_idx=1)
    bm_box(bm, (0, 3.8, 3.65), (3.8, 0.32, 0.8), bevel=0.02, mat_idx=1)
    # Refuge glass wall separating linen beds from loading edge
    for gx in (-1.4, 0.0, 1.4):
        bm_box(bm, (gx, 1.4, 1.95), (0.08, 0.10, 3.15), bevel=0.008, mat_idx=3)
    bm_box(bm, (0, 1.4, 1.95), (5.8, 0.05, 2.95), bevel=0.002, mat_idx=10)
    bm_box(bm, (0, 1.4, 0.55), (5.8, 0.16, 0.72), bevel=0.01, mat_idx=4)
    # Flat overhang roof + lake blue trim
    bm_box(bm, (0, 0.4, 4.22), (11.8, 9.2, 0.34), bevel=0.02, mat_idx=0)
    bm_box(bm, (0, 4.98, 4.22), (11.8, 0.10, 0.38), bevel=0.01, mat_idx=4)
    # Linen beds + dry cot behind inner doors
    for bx in (-3.3, -1.6, 2.8):
        bm_box(bm, (bx, -1.2, 0.56), (1.15, 2.1, 0.12), bevel=0.01, mat_idx=3)
        bm_box(bm, (bx, -1.2, 0.74), (1.05, 1.95, 0.22), bevel=0.03, mat_idx=11)
        bm_box(bm, (bx, -2.0, 0.88), (0.72, 0.42, 0.14), bevel=0.03, mat_idx=1)
        for lx in (-0.48, 0.48):
            for ly in (-0.9, 0.9):
                bm_cyl(bm, (bx + lx, -1.2 + ly, 0.42), 0.03, 0.03, 0.34, segments=8, mat_idx=3)
    # Flipping-handle trolley on loading edge
    bm_box(bm, (0.4, 2.65, 0.88), (1.25, 0.62, 0.06), bevel=0.01, mat_idx=3)
    for lx in (-0.52, 0.52):
        for ly in (-0.24, 0.24):
            bm_cyl(bm, (0.4 + lx, 2.65 + ly, 0.44), 0.08, 0.08, 0.05, segments=12, rot=(math.pi * 0.5, 0, 0), mat_idx=3)
            bm_cyl(bm, (0.4 + lx, 2.65 + ly, 0.66), 0.025, 0.025, 0.42, segments=8, mat_idx=3)
    bm_ibeam(bm, (-0.22, 2.38, 1.05), (-0.22, 2.92, 1.05), h=0.07, w=0.05, t=0.01, mat_idx=6)
    # Loose rotating room digit 6 / 9 mounted on pivot bracket
    bm_card_with_uv(bm, uv, (2.25, 3.98, 2.15), 0.58, 0.58, rot=(math.pi * 0.5, 0.18, 0), mat_idx=14, double_sided_thickness=0.035)
    # Dry linen cache shelf
    bm_box(bm, (-4.55, -2.6, 1.35), (0.95, 1.4, 1.95), bevel=0.01, mat_idx=2)
    obj = add_bm_obj("BLDG_C2_Lake_infirmary", bm, m)
    return export_cde_package("BLDG_C2_Lake_infirmary", "district_c", [obj])


def build_c3_drowned_hotel(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm_shell = bmesh.new()
    uv = bm_shell.loops.layers.uv.verify()
    # Ground terrace + flooded plinth
    bm_box(bm_shell, (0, 0, 0.25), (18.0, 14.0, 0.50), bevel=0.03, mat_idx=0)
    # 3-story hotel back wing (walkable interior hollow bays)
    for lvl in range(3):
        z0 = 0.5 + lvl * 3.1
        bm_box(bm_shell, (0, -3.6, z0 + 0.14), (16.4, 6.2, 0.28), bevel=0.02, mat_idx=0)
        bm_box(bm_shell, (-8.0, -3.6, z0 + 1.55), (0.36, 6.2, 3.1), bevel=0.02, mat_idx=1)
        bm_box(bm_shell, (8.0, -3.6, z0 + 1.55), (0.36, 6.2, 3.1), bevel=0.02, mat_idx=1)
        bm_box(bm_shell, (0, -6.55, z0 + 1.55), (16.3, 0.36, 3.1), bevel=0.02, mat_idx=1)
        # Balcony columns + railings
        for cx in (-6.5, -3.2, 0.0, 3.2, 6.5):
            bm_box(bm_shell, (cx, -0.65, z0 + 1.55), (0.32, 0.32, 3.0), bevel=0.015, mat_idx=1)
        bm_railing(bm_shell, (-7.8, -0.55, z0 + 0.28), (7.8, -0.55, z0 + 0.28), height=0.98, posts=12, mat_idx=3)
    # Two dry roofs (stepped heights) + high kitchen bypass catwalk
    bm_box(bm_shell, (-4.1, -3.6, 10.0), (8.4, 6.8, 0.34), bevel=0.02, mat_idx=0)
    bm_box(bm_shell, (4.1, -3.6, 10.6), (8.4, 6.8, 0.34), bevel=0.02, mat_idx=0)
    bm_box(bm_shell, (0.0, 1.1, 6.8), (16.6, 1.65, 0.22), bevel=0.015, mat_idx=3)
    bm_railing(bm_shell, (-8.1, 1.85, 6.91), (8.1, 1.85, 6.91), height=1.0, posts=10, mat_idx=3)
    # Bed-sheet visual guide strips (M36B) draped from high kitchen bypass
    for gx in (-5.2, -1.2, 3.6):
        bm_ribbon_draped(bm_shell, (gx, 1.9, 6.85), length=3.2, width=0.55, sway=0.22, seed=int(abs(gx) * 10 + 1), mat_idx=11)
    # Stepped empty tiled pool shell in foreground
    bm_box(bm_shell, (0, 3.4, -0.65), (12.4, 6.8, 0.30), bevel=0.02, mat_idx=7)
    # Break up blank back plaster facade with window bays, vertical conduits, and roof parapet/HVAC
    for lvl in range(3):
        wz = 2.0 + lvl * 3.1
        for wx in (-5.6, -2.8, 0.0, 2.8, 5.6):
            bm_box(bm_shell, (wx, -6.76, wz), (1.65, 0.10, 1.35), bevel=0.01, mat_idx=2)
            bm_box(bm_shell, (wx, -6.82, wz), (1.42, 0.04, 1.12), mat_idx=10)
    for cx in (-7.2, 7.2):
        bm_cyl(bm_shell, (cx, -6.82, 5.4), 0.10, 0.10, 9.8, segments=10, mat_idx=3)
    bm_box(bm_shell, (-4.1, -3.6, 10.45), (8.4, 6.8, 0.24), bevel=0.02, mat_idx=3)
    bm_box(bm_shell, (-4.8, -3.8, 10.85), (2.2, 1.6, 1.05), bevel=0.02, mat_idx=3)
    bm_box(bm_shell, (4.2, -3.6, 11.05), (2.8, 2.1, 0.45), bevel=0.02, mat_idx=10)
    for wy in (0.1, 6.7):
        bm_box(bm_shell, (0, wy, 0.15), (12.4, 0.36, 1.5), bevel=0.02, mat_idx=7)
    for wx in (-6.1, 6.1):
        bm_box(bm_shell, (wx, 3.4, 0.15), (0.36, 6.8, 1.5), bevel=0.02, mat_idx=7)
    # Twin pool intakes
    for ix in (-2.6, 2.6):
        bm_cyl(bm_shell, (ix, 6.45, -0.15), 0.38, 0.38, 0.25, segments=16, rot=(math.pi * 0.5, 0, 0), mat_idx=3)
    # Luggage hoist above pool rim
    bm_ibeam(bm_shell, (6.1, 3.4, 0.5), (6.1, 3.4, 5.2), h=0.26, w=0.18, t=0.025, mat_idx=3)
    bm_ibeam(bm_shell, (6.1, 3.4, 5.1), (3.8, 3.4, 5.1), h=0.22, w=0.16, t=0.025, mat_idx=3)
    bm_chain(bm_shell, [(4.2, 3.4, 5.0), (4.2, 3.4, 2.2)], link_len=0.16, link_r=0.018, mat_idx=3)
    bm_box(bm_shell, (4.2, 3.4, 1.95), (0.95, 0.72, 0.54), bevel=0.02, mat_idx=5)
    # Cable staging room table + drowned model town relief copy (M24D)
    bm_box(bm_shell, (-4.5, -2.5, 1.35), (2.4, 1.4, 0.12), bevel=0.01, mat_idx=2)
    bm_card_with_uv(bm_shell, uv, (-4.5, -2.5, 1.43), 2.1, 1.15, rot=(0, 0, 0), mat_idx=19, double_sided_thickness=0.04)
    obj_shell = add_bm_obj("BLDG_C3_Drowned_hotel_Shell", bm_shell, m)

    # Separate movable pool water plane (decoupled from 152 m Lake Vela datum)
    bm_water = bmesh.new()
    bm_box(bm_water, (0, 3.4, 0.35), (11.7, 6.2, 0.06), bevel=0.0, mat_idx=9)
    obj_water = add_bm_obj("C3_Independent_Pool_Water_Plane", bm_water, m)
    return export_cde_package("BLDG_C3_Drowned_hotel", "district_c", [obj_shell, obj_water], ground_to_z0=False)


def build_c4_cable_landing(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # Concrete quay & yellow cable stripe across passenger rail
    bm_box(bm, (0, 0, 0.22), (10.8, 7.2, 0.44), bevel=0.02, mat_idx=0)
    bm_box(bm, (0, 2.4, 0.46), (10.6, 0.42, 0.05), bevel=0.005, mat_idx=6)
    # Steel gantry frame & catenary cable
    for sx in (-4.4, 4.4):
        bm_ibeam(bm, (sx, 1.8, 0.44), (sx, 1.8, 6.4), h=0.30, w=0.20, t=0.03, mat_idx=3)
        bm_strut(bm, (sx, -1.6, 0.44), (sx, 1.8, 5.4), r=0.08, mat_idx=3)
    bm_ibeam(bm, (-4.6, 1.8, 6.3), (4.6, 1.8, 6.3), h=0.34, w=0.22, t=0.03, mat_idx=3)
    bm_catenary(bm, (-4.2, 1.8, 5.8), (4.2, 1.8, 5.8), sag=0.45, r=0.035, steps=16, mat_idx=3)
    # Rolling ballast carriage + folding guard + load pointer
    bm_box(bm, (-0.8, 1.8, 4.75), (2.2, 1.35, 0.36), bevel=0.02, mat_idx=6)
    for wx in (-0.8, 0.8):
        bm_cyl(bm, (-0.8 + wx, 1.8, 5.65), 0.26, 0.26, 0.14, segments=16, rot=(math.pi * 0.5, 0, 0), mat_idx=3)
    bm_railing(bm, (-1.8, 2.4, 4.92), (0.2, 2.4, 4.92), height=0.88, posts=3, mat_idx=6)
    bm_box(bm, (2.4, 1.8, 3.65), (0.22, 0.14, 1.65), bevel=0.01, mat_idx=5)
    # Water-drum ballast racks (M37B)
    for rx in (-3.2, -2.2, -1.2):
        bm_cyl(bm, (rx, -2.0, 0.96), 0.32, 0.32, 1.02, segments=16, mat_idx=4)
    bm_box(bm, (-2.2, -2.0, 0.48), (2.9, 1.0, 0.12), bevel=0.01, mat_idx=2)
    # Manual fallback descent rigging winch (M37C)
    bm_cyl(bm, (3.2, -1.8, 1.05), 0.42, 0.42, 0.65, segments=18, rot=(0, math.pi * 0.5, 0), mat_idx=12)
    bm_ibeam(bm, (2.7, -1.8, 0.44), (2.7, -1.8, 1.45), h=0.14, w=0.12, t=0.02, mat_idx=3)
    bm_ibeam(bm, (3.7, -1.8, 0.44), (3.7, -1.8, 1.45), h=0.14, w=0.12, t=0.02, mat_idx=3)
    obj = add_bm_obj("BLDG_C4_Cable_landing", bm, m)
    return export_cde_package("BLDG_C4_Cable_landing", "district_c", [obj])


def build_c5_lost_luggage(p) -> dict:
    clear_scene()
    m = _mats(p)

    def extras(bm):
        # Lost luggage pile
        for pos, sz, mi, rz in [
            ((-1.4, 0.6, 0.54), (0.85, 0.52, 0.48), 5, 0.25),
            ((-0.9, 0.9, 0.92), (0.72, 0.44, 0.36), 4, -0.35),
            ((-1.9, 0.9, 0.50), (0.66, 0.48, 0.42), 2, 0.52),
            ((-1.3, 0.2, 0.98), (0.58, 0.38, 0.34), 11, 0.14),
        ]:
            bm_box(bm, pos, sz, rot=(0, 0, rz), bevel=0.02, mat_idx=mi)
        # Red parasol
        bm_cyl(bm, (1.2, 1.4, 1.55), 0.035, 0.03, 2.55, segments=10, rot=(0.12, -0.08, 0), mat_idx=3)
        bm_cyl(bm, (1.05, 1.58, 2.68), 1.35, 0.12, 0.48, segments=12, rot=(0.12, -0.08, 0), mat_idx=5)
        # Dry wrap roll + tram stairs
        bm_cyl(bm, (-2.6, 1.4, 0.46), 0.22, 0.22, 1.35, segments=12, rot=(0, math.pi * 0.5, 0.2), mat_idx=11)
        bm_staircase(bm, (2.2, 2.55, 0.28), width=1.25, rise_total=0.80, run_total=1.40, n_steps=5, mat_tread=0, mat_stringer=3)

    obj = build_outpost_2bay("BLDG_C5_Lost_luggage", m, 0, 1, 3, 3, 4, 2, 3, extra_fn=extras)
    return export_cde_package("BLDG_C5_Lost_luggage", "district_c", [obj])


def build_c_s21_vacancy(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # Overhead ribbon + hanging guest book with separately hinged lining
    bm_box(bm, (0, 0, 2.85), (2.8, 0.18, 0.18), bevel=0.01, mat_idx=3)
    bm_ribbon_draped(bm, (0, 0, 2.78), length=1.35, width=0.14, sway=0.06, seed=21, mat_idx=5)
    bm_box(bm, (0, 0.06, 1.32), (0.62, 0.08, 0.84), rot=(0.08, 0, 0.12), bevel=0.01, mat_idx=2)
    bm_box(bm, (0.34, 0.16, 1.32), (0.58, 0.05, 0.80), rot=(0.08, 0, 0.62), bevel=0.008, mat_idx=11)
    # Wind-pulled luminous guide strip
    bm_ribbon_draped(bm, (-1.15, 0.1, 2.75), length=2.3, width=0.18, sway=0.35, pull_y=0.45, seed=22, mat_idx=20)
    # Annex staff passage archway
    for sx in (-1.35, 1.35):
        bm_box(bm, (sx, -0.35, 1.4), (0.28, 0.72, 2.8), bevel=0.02, mat_idx=1)
    bm_box(bm, (0, -0.35, 2.95), (3.1, 0.82, 0.34), bevel=0.02, mat_idx=0)
    obj = add_bm_obj("PROP_C_S21_Vacancy", bm, m)
    return export_cde_package("PROP_C_S21_Vacancy", "district_c", [obj])


def build_c_s22_no_ballast(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # Abandoned luggage train on rails
    for ry in (-0.52, 0.52):
        bm_box(bm, (0, ry, 0.06), (6.4, 0.08, 0.12), bevel=0.005, mat_idx=3)
    for cx in (-1.8, 0.2, 2.0):
        bm_box(bm, (cx, 0, 0.42), (1.45, 1.18, 0.14), bevel=0.01, mat_idx=2)
        for ax in (-0.48, 0.48):
            bm_cyl(bm, (cx + ax, 0, 0.24), 0.06, 0.06, 1.24, segments=10, rot=(math.pi * 0.5, 0, 0), mat_idx=3)
            for wy in (-0.52, 0.52):
                bm_cyl(bm, (cx + ax, wy, 0.24), 0.18, 0.18, 0.07, segments=14, rot=(math.pi * 0.5, 0, 0), mat_idx=6)
        bm_box(bm, (cx, 0, 0.74), (0.86, 0.64, 0.48), rot=(0, 0, 0.1 * cx), bevel=0.02, mat_idx=5 if cx < 0 else 4)
    # Eight-mark balance scale
    bm_cyl(bm, (-2.8, 1.4, 0.95), 0.06, 0.08, 1.9, segments=10, mat_idx=3)
    bm_box(bm, (-2.8, 1.4, 1.88), (1.65, 0.08, 0.08), rot=(0, 0.12, 0), bevel=0.008, mat_idx=21)
    for sx, dz in ((-3.55, 0.1), (-2.05, -0.1)):
        bm_cyl(bm, (sx, 1.4, 1.42 + dz), 0.32, 0.26, 0.06, segments=14, mat_idx=21)
    # Swinging test rope
    bm_catenary(bm, (-1.8, 1.4, 2.6), (0.8, 1.4, 2.6), sag=0.65, r=0.025, steps=16, mat_idx=12)
    obj = add_bm_obj("PROP_C_S22_No_Ballast", bm, m)
    return export_cde_package("PROP_C_S22_No_Ballast", "district_c", [obj])


def build_c_b05_pool_arena_rig(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    uv = bm.loops.layers.uv.verify()
    # 4-lane chipped red tile floor strips & depth plaques
    bm_box(bm, (0, 0, 0.08), (12.0, 10.0, 0.16), bevel=0.02, mat_idx=7)
    for i in range(4):
        lx = -4.2 + i * 2.8
        bm_box(bm, (lx, 0, 0.17), (0.36, 9.4, 0.04), bevel=0.005, mat_idx=8)
        bm_card_with_uv(bm, uv, (lx, -4.65, 0.72), 0.92, 0.92, rot=(math.pi * 0.5, 0, 0), mat_idx=15 + i, double_sided_thickness=0.04)
    # Dry gutter reset ledges
    for sx in (-6.15, 6.15):
        bm_box(bm, (sx, 0, 0.36), (0.55, 10.2, 0.72), bevel=0.02, mat_idx=0)
    # Twin valves (either order)
    for vx in (-3.2, 3.2):
        bm_cyl(bm, (vx, -4.8, 0.85), 0.10, 0.10, 1.4, segments=12, mat_idx=3)
        bm_torus(bm, (vx, -4.55, 1.25), 0.32, 0.04, major_seg=18, minor_seg=8, rot=(math.pi * 0.5, 0, 0), mat_idx=5)
    # Lifeguard chair with full valve sightlines
    for lx in (-0.55, 0.55):
        for ly in (-0.55, 0.55):
            bm_strut(bm, (lx, 4.9 + ly, 0.16), (lx * 0.72, 4.9 + ly * 0.72, 2.65), r=0.045, mat_idx=3)
    bm_box(bm, (0, 4.9, 2.68), (0.95, 0.95, 0.10), bevel=0.01, mat_idx=2)
    bm_box(bm, (0, 5.32, 3.12), (0.95, 0.08, 0.82), bevel=0.01, mat_idx=5)
    # Droppable lane dividers & 3 breakable anchor floats (75 dmg each)
    for i, fx in enumerate((-2.8, 0.0, 2.8)):
        bm_catenary(bm, (fx, -4.4, 0.42), (fx, 4.4, 0.42), sag=0.14, r=0.03, steps=14, mat_idx=12)
        for fy in (-2.4, 0.0, 2.4):
            bm_cyl(bm, (fx, fy, 0.36), 0.12, 0.12, 0.24, segments=10, rot=(math.pi * 0.5, 0, 0), mat_idx=6 if (int(fy) + i) % 2 == 0 else 5)
        bm_cyl(bm, (fx, 0.0, 0.52), 0.34, 0.30, 0.62, segments=14, mat_idx=5)
    obj = add_bm_obj("PROP_C_B05_Pool_Arena_Rig", bm, m)
    return export_cde_package("PROP_C_B05_Pool_Arena_Rig", "district_c", [obj])


def build_home_c(home_id: str, p, variant: int) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    uv = bm.loops.layers.uv.verify()
    # Stilted flood house on timber/stone pilings
    bm_box(bm, (0, 0, 1.35), (6.4, 5.2, 0.24), bevel=0.02, mat_idx=2)
    for px in (-2.8, 0.0, 2.8):
        for py in (-2.2, 2.2):
            bm_cyl(bm, (px, py, 0.68), 0.18, 0.20, 1.36, segments=10, mat_idx=0)
    # Walls + front walkway bridge (Iteration 2: lower wall top clear of sloped roof + eaves/windows/shutters)
    bm_box(bm, (-3.05, 0, 2.75), (0.24, 5.0, 2.55), bevel=0.02, mat_idx=1)
    bm_box(bm, (3.05, 0, 2.75), (0.24, 5.0, 2.55), bevel=0.02, mat_idx=1)
    bm_box(bm, (0, -2.45, 2.75), (6.2, 0.24, 2.55), bevel=0.02, mat_idx=1)
    for sx in (-2.1, 2.1):
        bm_box(bm, (sx, 2.45, 2.75), (2.0, 0.24, 2.55), bevel=0.02, mat_idx=1)
    # Recessed door lintel & side window frames with blue shutters
    bm_box(bm, (0, 2.45, 3.72), (2.25, 0.28, 0.62), bevel=0.015, mat_idx=1)
    for wx in (-3.18, 3.18):
        bm_box(bm, (wx, 0.0, 2.85), (0.10, 1.35, 1.15), bevel=0.01, mat_idx=2)
        bm_box(bm, (wx + (0.04 if wx > 0 else -0.04), 0.0, 2.85), (0.04, 1.12, 0.96), mat_idx=10)
        for sy in (-0.78, 0.78):
            bm_box(bm, (wx + (0.05 if wx > 0 else -0.05), sy, 2.85), (0.05, 0.36, 1.08), bevel=0.008, mat_idx=4)
    # Raised sloped corrugated roof clear of all walls + fascia eaves & ridge cap
    bm_corrugated_roof(bm, (0, 0, 4.72), 7.6, 6.4, pitch_y=0.14, ribs=18, mat_idx=3)
    bm_box(bm, (0, 3.22, 4.24), (7.6, 0.09, 0.22), bevel=0.008, mat_idx=2)
    bm_box(bm, (0, -3.22, 4.24), (7.6, 0.09, 0.22), bevel=0.008, mat_idx=2)
    bm_box(bm, (0, 0, 4.98), (7.65, 0.24, 0.14), bevel=0.01, mat_idx=4)
    bm_box(bm, (0, 3.65, 1.35), (1.8, 2.2, 0.16), bevel=0.015, mat_idx=2)
    bm_railing(bm, (-0.85, 2.6, 1.43), (-0.85, 4.7, 1.43), height=0.92, posts=3, mat_idx=2)
    bm_railing(bm, (0.85, 2.6, 1.43), (0.85, 4.7, 1.43), height=0.92, posts=3, mat_idx=2)
    # Variant-specific clue prop inside/on porch
    if variant == 1:  # C01 stair flood towels
        bm_staircase(bm, (-1.8, 1.2, 1.45), width=1.1, rise_total=0.88, run_total=1.12, n_steps=4, mat_tread=2, mat_stringer=2)
        for i in range(3):
            bm_box(bm, (-1.8, 1.2 + i * 0.28, 1.65 + i * 0.22), (0.72, 0.24, 0.08), bevel=0.02, mat_idx=4)
    elif variant == 2:  # C02 floating boat-painter sample boards
        for i, c in enumerate((4, 5, 6, 22)):
            bm_box(bm, (-1.2 + i * 0.8, 0.4, 1.56), (0.62, 1.15, 0.06), rot=(0, 0, 0.08 * i), bevel=0.008, mat_idx=c)
    elif variant == 3:  # C03 fan-cord drying prints & fragile album
        bm_catenary(bm, (-2.6, 0.0, 3.2), (2.6, 0.0, 3.2), sag=0.22, r=0.014, steps=12, mat_idx=12)
        for px in (-1.6, -0.5, 0.6, 1.6):
            bm_card_with_uv(bm, uv, (px, 0.0, 2.75), 0.56, 0.42, rot=(math.pi * 0.5, 0, 0.1), mat_idx=19, double_sided_thickness=0.015)
    elif variant == 4:  # C04 tag-covered tea chest step
        bm_box(bm, (0.0, 1.6, 1.72), (0.85, 0.72, 0.56), bevel=0.02, mat_idx=2)
        for tx in (-0.28, 0.0, 0.28):
            bm_box(bm, (tx, 1.98, 1.74), (0.18, 0.02, 0.24), bevel=0.003, mat_idx=22)
    elif variant == 5:  # C05 split paddle wall brace & spare line
        bm_box(bm, (-1.8, -2.28, 2.4), (0.28, 0.06, 2.1), rot=(0, 0.28, 0), bevel=0.01, mat_idx=2)
        bm_torus(bm, (1.6, -2.2, 2.2), 0.34, 0.05, major_seg=16, minor_seg=8, rot=(math.pi * 0.5, 0, 0), mat_idx=12)
    else:  # C06 tilted bath plug drain & locker key
        bm_cyl(bm, (0.0, -0.6, 1.68), 0.55, 0.48, 0.42, segments=16, rot=(0.12, 0, 0), mat_idx=7)
        bm_torus(bm, (0.85, -0.6, 1.62), 0.14, 0.028, major_seg=14, minor_seg=8, mat_idx=21)
    obj = add_bm_obj(home_id, bm, m)
    return export_cde_package(home_id, "homes", [obj])


def main() -> None:
    p = build_cde_palette()
    results: List[dict] = [
        build_c1_resort_gate(p),
        build_c2_lake_infirmary(p),
        build_c3_drowned_hotel(p),
        build_c4_cable_landing(p),
        build_c5_lost_luggage(p),
        build_c_s21_vacancy(p),
        build_c_s22_no_ballast(p),
        build_c_b05_pool_arena_rig(p),
        build_home_c("HOME_C01_Stair_Flood_Towels", p, 1),
        build_home_c("HOME_C02_Boat_Painter", p, 2),
        build_home_c("HOME_C03_Drying_Prints", p, 3),
        build_home_c("HOME_C04_Tea_Chest_Step", p, 4),
        build_home_c("HOME_C05_Split_Paddle", p, 5),
        build_home_c("HOME_C06_Tilted_Bath_Plug", p, 6),
    ]
    out = REPO_ROOT / "blender" / "exports" / "phase13_cde_assets" / "district_c_manifest.json"
    out.write_text(json.dumps(results, indent=2))
    print(f"District C complete: {len(results)} GLBs")


if __name__ == "__main__":
    main()
