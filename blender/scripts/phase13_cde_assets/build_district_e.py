#!/usr/bin/env python3
"""Build & export all 17 District E (Chalk Step) missing GLBs with Cycles contact sheets."""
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
    _pick_mat,
    add_bm_obj,
    add_shed_roof_sealed,
    bm_box,
    bm_card_with_uv,
    bm_catenary,
    bm_corrugated_panel,
    bm_corrugated_roof,
    bm_cyl,
    bm_ibeam,
    bm_ladder,
    bm_railing,
    bm_ribbon_draped,
    bm_strut,
    bm_torus,
    build_cde_palette,
    build_outpost_2bay,
    clear_scene,
    export_cde_package,
)


def _mats(p: Dict[str, bpy.types.Material]):
    p = build_cde_palette()
    return [
        _pick_mat(p, "chalk_limestone"),                     # 0: chalk limestone
        _pick_mat(p, "dam_concrete_wet", "concrete_raw"),    # 1: damp concrete
        _pick_mat(p, "wood_dark", "wood_aged"),              # 2: timber
        _pick_mat(p, "rust_iron", "steel_dark"),             # 3: iron/steel
        _pick_mat(p, "lemon_paint"),                         # 4: lemon survey stakes
        _pick_mat(p, "paint_yellow", "hazard_yellow"),       # 5: clean yellow footholds/scale
        _pick_mat(p, "lake_blue"),                           # 6: blue dog bowl
        _pick_mat(p, "canvas_slate"),                        # 7: survey tent/canvas
        _pick_mat(p, "rope_orange"),                         # 8: orange rope/lead
        _pick_mat(p, "resort_red"),                          # 9: red accent/clasps
        _pick_mat(p, "mirror"),                              # 10: silver mirror
        _pick_mat(p, "water_sump"),                          # 11: sump water bands
        _pick_mat(p, "decal_frog"),                          # 12: painted frog decal
        _pick_mat(p, "decal_handprint"),                     # 13: white handprint decal
        _pick_mat(p, "decal_survey_map"),                    # 14: holiday/survey map
        _pick_mat(p, "decal_long_noon"),                     # 15: Long noon stone
        _pick_mat(p, "brass_clean", "brass_aged"),           # 16: clean brass/metal
    ]


def build_e1_spoil_camp(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.14), (11.2, 8.0, 0.28), bevel=0.02, mat_idx=0)
    # Refuge road-sign windbreak
    for i in range(4):
        bm_box(bm, (-3.6 + i * 1.15, -2.4, 1.25), (1.05, 0.08, 1.95), rot=(0, 0, 0.08 * (i % 2 - 0.5)), bevel=0.01, mat_idx=5 if i % 2 == 0 else 4)
    # Survey tent with visible bypass through tent
    bm_box(bm, (0, 0.2, 2.8), (6.4, 4.6, 0.18), bevel=0.02, mat_idx=7)
    for sx in (-3.0, 3.0):
        for sy in (-2.0, 2.4):
            bm_cyl(bm, (sx, sy, 1.5), 0.05, 0.05, 2.6, segments=8, mat_idx=3)
    # Canvas survey table + blue dog bowl + orange rescue lead
    bm_box(bm, (0.2, 0.2, 0.92), (2.4, 1.2, 0.08), bevel=0.01, mat_idx=2)
    bm_cyl(bm, (-1.8, 1.4, 0.36), 0.28, 0.22, 0.18, segments=16, mat_idx=6)
    bm_catenary(bm, (-1.4, 1.3, 0.34), (-0.4, 0.8, 0.92), sag=0.18, r=0.02, steps=12, mat_idx=8)
    # 3 sequential relief-route snags (M34A)
    for i, sx in enumerate((3.8, 4.6, 5.2)):
        bm_box(bm, (sx, -0.6 + i * 1.1, 0.72 + i * 0.15), (0.85, 0.42, 0.9 + i * 0.25), rot=(0.1, 0.2 * i, 0.4 * i), bevel=0.02, mat_idx=0)
    obj = add_bm_obj("BLDG_E1_Spoil_camp", bm, m)
    return export_cde_package("BLDG_E1_Spoil_camp", "district_e", [obj])


def build_e2_survey_rim(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    uv = bm.loops.layers.uv.verify()
    bm_box(bm, (0, 0, 0.18), (10.4, 8.2, 0.36), bevel=0.02, mat_idx=0)
    # Twin-axis pivoting silver mirror shielded from noon washout (canopy connected with struts)
    bm_cyl(bm, (0, 0, 1.2), 0.16, 0.22, 1.8, segments=12, mat_idx=3)
    bm_box(bm, (0, 0, 2.35), (2.2, 0.16, 1.65), rot=(0.24, 0, 0.15), bevel=0.02, mat_idx=3)
    bm_box(bm, (0, 0.10, 2.35), (1.96, 0.04, 1.42), rot=(0.24, 0, 0.15), bevel=0.005, mat_idx=10)
    bm_box(bm, (0, 0.35, 3.28), (2.5, 1.05, 0.08), rot=(-0.12, 0, 0.15), bevel=0.01, mat_idx=7)
    for sx in (-1.05, 1.05):
        bm_strut(bm, (sx, 0.05, 2.05), (sx, 0.35, 3.24), r=0.04, mat_idx=3)
        bm_strut(bm, (sx, -0.05, 0.36), (sx, 0.05, 2.05), r=0.05, mat_idx=3)
    # Lemon survey stakes with arrows
    for sx, sy in ((-3.4, 1.8), (-1.8, 2.8), (1.8, 2.8), (3.4, 1.8)):
        bm_cyl(bm, (sx, sy, 0.92), 0.04, 0.04, 1.2, segments=8, mat_idx=4)
        bm_box(bm, (sx + 0.18, sy, 1.38), (0.42, 0.05, 0.18), bevel=0.005, mat_idx=4)
    # Split rock & pale crescent + grounded "Long noon" stone plinth (facing front, readable)
    bm_box(bm, (-3.6, -2.2, 1.05), (1.6, 1.4, 1.5), rot=(0, 0.12, 0.3), bevel=0.08, mat_idx=0)
    bm_box(bm, (-2.1, -2.1, 0.95), (1.2, 1.3, 1.35), rot=(0, -0.18, -0.2), bevel=0.08, mat_idx=0)
    bm_box(bm, (2.9, -2.0, 0.72), (1.58, 0.36, 0.84), rot=(0, 0, -0.2), bevel=0.03, mat_idx=0)
    bm_card_with_uv(bm, uv, (2.94, -1.80, 0.72), 1.42, 0.70, rot=(math.pi * 0.5, 0, math.pi - 0.2), mat_idx=15, double_sided_thickness=0.02)
    obj = add_bm_obj("BLDG_E2_Survey_rim", bm, m)
    return export_cde_package("BLDG_E2_Survey_rim", "district_e", [obj])


def build_e3_white_pit(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # Chalk-white chute framing 2 bins
    bm_box(bm, (0, 0, 0.18), (12.0, 9.2, 0.36), bevel=0.02, mat_idx=0)
    bm_box(bm, (0, -2.4, 2.2), (4.6, 4.2, 0.28), rot=(0.48, 0, 0), bevel=0.02, mat_idx=0)
    for bx in (-2.0, 2.0):
        bm_box(bm, (bx, 1.6, 0.96), (2.8, 2.4, 1.35), bevel=0.02, mat_idx=3)
    # Sliding kennel grille + whistle cord on dark cleat
    bm_box(bm, (-4.2, 0.2, 1.5), (2.4, 0.14, 2.4), bevel=0.01, mat_idx=3)
    bm_box(bm, (-3.1, 0.45, 1.15), (0.28, 0.14, 0.12), bevel=0.01, mat_idx=3)
    bm_catenary(bm, (-3.1, 0.5, 1.15), (-3.1, 0.5, 2.5), sag=0.12, r=0.018, steps=8, mat_idx=8)
    # Shadowed return ladder & low conveyor (B09)
    bm_ladder(bm, (4.8, -3.4, 0.36), height=3.8, width=0.52, rot_z=0.0, mat_idx=3)
    bm_box(bm, (0.0, 3.6, 0.72), (8.4, 0.95, 0.18), bevel=0.01, mat_idx=5)
    for rx in (-3.6, -1.8, 0.0, 1.8, 3.6):
        bm_cyl(bm, (rx, 3.6, 0.52), 0.16, 0.16, 1.0, segments=10, rot=(math.pi * 0.5, 0, 0), mat_idx=3)
    obj = add_bm_obj("BLDG_E3_White_pit", bm, m)
    return export_cde_package("BLDG_E3_White_pit", "district_e", [obj])


def build_e4_sump_shaft(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    uv = bm.loops.layers.uv.verify()
    # Enclosed 3-wall sump shaft concrete floor & damp pit walls
    bm_box(bm, (0, 0, 0.16), (9.2, 7.6, 0.32), bevel=0.02, mat_idx=1)
    bm_box(bm, (0, -3.5, 2.6), (9.2, 0.38, 4.8), bevel=0.02, mat_idx=1)
    for sx in (-4.42, 4.42):
        bm_box(bm, (sx, 0, 2.6), (0.38, 7.4, 4.8), bevel=0.02, mat_idx=1)
    # Steel catwalk lip & vertical drainage pipes
    bm_box(bm, (0, 2.8, 0.55), (8.4, 1.4, 0.14), bevel=0.015, mat_idx=3)
    bm_railing(bm, (-4.1, 2.15, 0.62), (4.1, 2.15, 0.62), height=0.95, posts=6, mat_idx=5)
    for px in (-3.7, 3.7):
        bm_cyl(bm, (px, -3.1, 2.55), 0.16, 0.16, 4.6, segments=14, mat_idx=3)
    # Two differently striped handwheels
    for hx, mi in ((-2.4, 5), (2.4, 9)):
        bm_cyl(bm, (hx, -3.2, 1.45), 0.08, 0.08, 0.65, segments=10, rot=(math.pi * 0.5, 0, 0), mat_idx=3)
        bm_torus(bm, (hx, -2.85, 1.45), 0.42, 0.05, major_seg=20, minor_seg=8, rot=(math.pi * 0.5, 0, 0), mat_idx=mi)
    # Wet-wall painted frog + hidden second frog on drain cover
    bm_card_with_uv(bm, uv, (-0.8, -3.28, 2.25), 0.92, 0.92, rot=(math.pi * 0.5, 0, 0), mat_idx=12, double_sided_thickness=0.015)
    bm_cyl(bm, (0.0, 1.2, 0.34), 0.85, 0.85, 0.08, segments=18, mat_idx=3)
    bm_card_with_uv(bm, uv, (0.0, 1.2, 0.39), 0.54, 0.54, rot=(0, 0, 0), mat_idx=12, double_sided_thickness=0.012)
    # Falling water bands revealing physical yellow climbing footholds
    for fx in (-3.0, 0.2, 3.0):
        bm_box(bm, (fx, -3.12, 2.45), (0.85, 0.06, 3.8), bevel=0.0, mat_idx=11)
    for fz in (0.9, 1.5, 2.1, 2.7, 3.3):
        bm_box(bm, (0.2, -3.24, fz), (0.62, 0.20, 0.09), bevel=0.01, mat_idx=5)
    obj = add_bm_obj("BLDG_E4_Sump_shaft", bm, m)
    return export_cde_package("BLDG_E4_Sump_shaft", "district_e", [obj])


def build_e5_lime_weighbridge(p) -> dict:
    clear_scene()
    m = _mats(p)

    def extras(bm):
        # Yellow scale deck & chalk heaps
        bm_box(bm, (-1.2, 1.0, 0.34), (2.6, 1.8, 0.14), bevel=0.01, mat_idx=5)
        for cx, cy, r in ((1.6, 1.2, 0.92), (2.6, 0.4, 0.68), (-2.6, 0.8, 0.54)):
            bm_cyl(bm, (cx, cy, 0.28 + r * 0.42), r, r * 0.18, r * 0.82, segments=14, mat_idx=0)

    obj = build_outpost_2bay("BLDG_E5_Lime_weighbridge", m, 0, 1, 3, 3, 5, 2, 3, extra_fn=extras)
    return export_cde_package("BLDG_E5_Lime_weighbridge", "district_e", [obj])


def build_e_s15_white_dog(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # Staggered clawed vs square chalk print trails leading toward the dog
    for i in range(6):
        bm_box(bm, (-2.6 + i * 0.9, -0.58 + (i % 2) * 0.18, 0.02), (0.24, 0.18, 0.04), bevel=0.008, mat_idx=0)
        bm_box(bm, (-2.4 + i * 0.9, 0.68 - (i % 2) * 0.16, 0.02), (0.22, 0.22, 0.04), bevel=0.004, mat_idx=0)
    # Grounded white rescue dog mesh (chalk-dusted coat, mat_idx=0) wearing orange rescue harness (mat_idx=8)
    # Torso & broad ribcage
    bm_cyl(bm, (-0.05, 0.0, 0.44), 0.145, 0.165, 0.56, segments=14, rot=(0, math.pi * 0.5, 0), mat_idx=0)
    bm_box(bm, (0.24, 0.0, 0.45), (0.20, 0.28, 0.28), bevel=0.075, mat_idx=0)   # chest
    bm_box(bm, (-0.30, 0.0, 0.43), (0.18, 0.24, 0.24), bevel=0.07, mat_idx=0)   # hindquarters
    # Neck, head, muzzle, nose, ears, eyes
    bm_cyl(bm, (0.36, 0.0, 0.58), 0.088, 0.115, 0.24, segments=12, rot=(0, 0.55, 0), mat_idx=0)
    bm_box(bm, (0.48, 0.0, 0.68), (0.20, 0.17, 0.16), bevel=0.055, mat_idx=0)   # skull
    bm_box(bm, (0.62, 0.0, 0.64), (0.16, 0.095, 0.085), bevel=0.028, mat_idx=0) # snout
    bm_box(bm, (0.70, 0.0, 0.655), (0.04, 0.055, 0.042), bevel=0.014, mat_idx=3) # dark nose
    for sy in (-1, 1):
        # Alert folded ears
        bm_box(bm, (0.44, sy * 0.095, 0.77), (0.07, 0.04, 0.12), rot=(sy * 0.22, -0.2, 0), bevel=0.012, mat_idx=0)
        # Eyes
        bm_box(bm, (0.56, sy * 0.055, 0.705), (0.026, 0.024, 0.024), bevel=0.008, mat_idx=3)
    # 4 legs + paws strictly grounded at z = 0.0
    for lx, ly in ((0.24, -0.105), (0.24, 0.105), (-0.28, -0.105), (-0.28, 0.105)):
        bm_cyl(bm, (lx, ly, 0.22), 0.042, 0.055, 0.42, segments=10, mat_idx=0)
        bm_box(bm, (lx + 0.035, ly, 0.032), (0.11, 0.072, 0.064), bevel=0.02, mat_idx=0)
    # Curved raised tail
    bm_strut(bm, (-0.37, 0.0, 0.48), (-0.54, 0.0, 0.62), r=0.034, mat_idx=0)
    bm_strut(bm, (-0.54, 0.0, 0.62), (-0.61, 0.0, 0.75), r=0.024, mat_idx=0)
    # Fitted rescue harness straps wrapping torso + blue dog bowl beside dog
    bm_torus(bm, (0.12, 0.0, 0.44), 0.168, 0.024, major_seg=20, minor_seg=8, rot=(0, math.pi * 0.5, 0), mat_idx=8)
    bm_torus(bm, (-0.06, 0.0, 0.44), 0.162, 0.022, major_seg=20, minor_seg=8, rot=(0, math.pi * 0.5, 0), mat_idx=8)
    bm_box(bm, (0.03, 0.0, 0.61), (0.22, 0.12, 0.032), bevel=0.008, mat_idx=8)   # dorsal harness handle pad
    bm_cyl(bm, (0.65, -0.34, 0.045), 0.11, 0.13, 0.09, segments=16, mat_idx=6)  # blue water bowl
    obj = add_bm_obj("PROP_E_S15_White_Dog", bm, m)
    return export_cde_package("PROP_E_S15_White_Dog", "district_e", [obj])


def build_e_s16_measure_twice(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # Misaligned range poles (yellow/black caps + sliding vernier)
    for i, (px, rot_y) in enumerate(((-0.9, 0.09), (0.9, -0.06))):
        bm_cyl(bm, (px, 0, 1.35), 0.045, 0.045, 2.7, segments=12, rot=(0, rot_y, 0), mat_idx=4 if i == 0 else 3)
        bm_cyl(bm, (px, 0, 2.65), 0.058, 0.058, 0.24, segments=12, rot=(0, rot_y, 0), mat_idx=3 if i == 0 else 5)
    bm_box(bm, (0.0, 0.08, 1.48), (1.95, 0.08, 0.18), bevel=0.008, mat_idx=5)
    obj = add_bm_obj("PROP_E_S16_Measure_Twice", bm, m)
    return export_cde_package("PROP_E_S16_Measure_Twice", "district_e", [obj])


def build_e_r05_mirror_glint_stone(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # Liftable cracked stone & pine-shelf return glint
    bm_box(bm, (-0.35, 0, 0.36), (1.05, 0.85, 0.72), rot=(0, 0.08, 0.15), bevel=0.06, mat_idx=0)
    bm_box(bm, (0.55, 0.1, 0.30), (0.72, 0.78, 0.60), rot=(0, -0.14, -0.2), bevel=0.06, mat_idx=0)
    bm_box(bm, (0.08, 0.02, 0.74), (0.38, 0.26, 0.06), bevel=0.008, mat_idx=10)
    obj = add_bm_obj("PROP_E_R05_Mirror_Glint_Stone", bm, m)
    return export_cde_package("PROP_E_R05_Mirror_Glint_Stone", "district_e", [obj])


def build_e_b09_pit_rig_and_clasps(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    uv = bm.loops.layers.uv.verify()
    # Hopper lip with steel support legs & concrete base slab grounded to Z=0.0
    bm_box(bm, (0, -0.4, 0.10), (6.6, 5.0, 0.20), bevel=0.02, mat_idx=1)
    bm_box(bm, (0, 0, 1.4), (5.6, 2.8, 0.42), bevel=0.02, mat_idx=3)
    for lx in (-2.5, 2.5):
        for ly in (-1.1, 1.1):
            bm_ibeam(bm, (lx, ly, 0.20), (lx, ly, 1.25), h=0.18, w=0.14, t=0.022, mat_idx=3)
        bm_ibeam(bm, (lx, 0, 1.55), (lx, 0, 3.75), h=0.16, w=0.14, t=0.022, mat_idx=3)
    bm_ibeam(bm, (-2.6, 0, 3.65), (2.6, 0, 3.65), h=0.18, w=0.14, t=0.022, mat_idx=3)
    for hx in (-1.4, 0.0, 1.4):
        bm_card_with_uv(bm, uv, (hx, 1.42, 1.4), 0.42, 0.42, rot=(math.pi * 0.5, 0, 0.15 * hx), mat_idx=13, double_sided_thickness=0.015)
    # Empty conveyor diversion & hanging bowl suspended from gallows beam
    bm_box(bm, (0, -2.1, 0.58), (6.4, 0.92, 0.20), bevel=0.01, mat_idx=5)
    for cx in (-2.6, 0.0, 2.6):
        bm_strut(bm, (cx, -2.1, 0.20), (cx, -2.1, 0.50), r=0.05, mat_idx=3)
    bm_catenary(bm, (0, 0, 3.6), (0, 0, 2.2), sag=0.1, r=0.02, steps=8, mat_idx=8)
    bm_cyl(bm, (0, 0, 2.05), 0.34, 0.22, 0.24, segments=16, mat_idx=6)
    # 2 breakable side clasps (80 dmg each)
    for sx in (-2.9, 2.9):
        bm_box(bm, (sx, 0.6, 1.45), (0.48, 0.68, 0.85), bevel=0.02, mat_idx=9)
        bm_torus(bm, (sx, 0.98, 1.45), 0.18, 0.035, major_seg=14, minor_seg=8, rot=(math.pi * 0.5, 0, 0), mat_idx=5)
    obj = add_bm_obj("PROP_E_B09_Pit_Rig_And_Clasps", bm, m)
    return export_cde_package("PROP_E_B09_Pit_Rig_And_Clasps", "district_e", [obj])


def build_e_overhead_rock_cradle(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # Suspended rock cradle car, ballast baskets, pulleys & early-catwalk landing
    bm_ibeam(bm, (-5.2, 0, 4.8), (5.2, 0, 4.8), h=0.28, w=0.20, t=0.03, mat_idx=3)
    bm_catenary(bm, (-5.0, 0, 4.6), (5.0, 0, 4.6), sag=0.52, r=0.035, steps=16, mat_idx=3)
    bm_box(bm, (0, 0, 2.2), (2.4, 1.6, 1.15), bevel=0.02, mat_idx=5)
    for px in (-0.85, 0.85):
        bm_cyl(bm, (px, 0, 4.28), 0.28, 0.28, 0.14, segments=16, rot=(math.pi * 0.5, 0, 0), mat_idx=3)
        bm_strut(bm, (px, 0, 2.75), (px, 0, 4.28), r=0.03, mat_idx=3)
    # Ballast baskets + early catwalk landing
    for bx in (-3.2, 3.2):
        bm_box(bm, (bx, 0, 1.35), (1.1, 0.95, 0.72), bevel=0.02, mat_idx=2)
    bm_box(bm, (-4.8, 0, 1.65), (2.0, 2.4, 0.16), bevel=0.015, mat_idx=2)
    bm_railing(bm, (-5.6, -1.1, 1.73), (-5.6, 1.1, 1.73), height=1.0, posts=3, mat_idx=3)
    obj = add_bm_obj("PROP_E_Overhead_Rock_Cradle", bm, m)
    return export_cde_package("PROP_E_Overhead_Rock_Cradle", "district_e", [obj], ground_to_z0=False)


def build_e_rim_bridge_trestle(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # Timber/steel trestle deck spanning above lower pit gallery
    bm_box(bm, (0, 0, 4.8), (14.4, 2.8, 0.28), bevel=0.02, mat_idx=2)
    bm_railing(bm, (-7.0, -1.32, 4.94), (7.0, -1.32, 4.94), height=1.06, posts=9, mat_idx=3)
    bm_railing(bm, (-7.0, 1.32, 4.94), (7.0, 1.32, 4.94), height=1.06, posts=9, mat_idx=3)
    for tx in (-5.6, -2.0, 2.0, 5.6):
        bm_strut(bm, (tx, -1.8, 0.0), (tx, -1.1, 4.7), r=0.14, mat_idx=2)
        bm_strut(bm, (tx, 1.8, 0.0), (tx, 1.1, 4.7), r=0.14, mat_idx=2)
        bm_strut(bm, (tx, -1.45, 2.2), (tx, 1.45, 2.2), r=0.10, mat_idx=3)
    obj = add_bm_obj("PROP_E_Rim_Bridge_Trestle", bm, m)
    return export_cde_package("PROP_E_Rim_Bridge_Trestle", "district_e", [obj])


def build_home_e(home_id: str, p, variant: int) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    uv = bm.loops.layers.uv.verify()
    bm_box(bm, (0, 0, 0.22), (6.4, 4.8, 0.44), bevel=0.02, mat_idx=0)
    bm_box(bm, (-3.0, 0, 1.68), (0.28, 4.5, 2.52), bevel=0.02, mat_idx=0)
    bm_box(bm, (3.0, 0, 1.68), (0.28, 4.5, 2.52), bevel=0.02, mat_idx=0)
    bm_box(bm, (0, -2.2, 1.68), (6.1, 0.28, 2.52), bevel=0.02, mat_idx=0)
    for sx in (-2.0, 2.0):
        bm_box(bm, (sx, 2.2, 1.68), (1.95, 0.28, 2.52), bevel=0.02, mat_idx=0)
    bm_box(bm, (0, 2.2, 2.66), (2.25, 0.30, 0.56), bevel=0.015, mat_idx=2)
    for wx in (-3.16, 3.16):
        bm_box(bm, (wx, 0.0, 1.78), (0.10, 1.25, 1.02), bevel=0.01, mat_idx=2)
        bm_box(bm, (wx + (0.04 if wx > 0 else -0.04), 0.0, 1.78), (0.04, 1.04, 0.84), mat_idx=10)
    add_shed_roof_sealed(
        bm,
        roof_z=3.36,
        pitch=0.11,
        width_x=7.6,
        depth_y=6.2,
        wall_half_x=3.0,
        wall_half_y=2.2,
        wall_top_z=2.94,
        wall_thick=0.28,
        mat_roof=3,
        mat_fascia=2,
        mat_wall=0,
    )
    if variant == 1:  # E01 dated medical jars & cracked jar trauma pad
        bm_box(bm, (0, -1.4, 1.1), (2.2, 0.55, 0.08), mat_idx=2)
        for jx in (-0.7, -0.2, 0.3, 0.75):
            bm_cyl(bm, (jx, -1.4, 1.32), 0.10, 0.10, 0.34, segments=12, mat_idx=6 if jx < 0 else 9)
    elif variant == 2:  # E02 overlapping transparent holiday/survey map pages
        bm_box(bm, (0, 0, 0.92), (1.8, 1.2, 0.08), mat_idx=2)
        bm_card_with_uv(bm, uv, (-0.15, 0.0, 0.99), 1.1, 0.85, rot=(0, 0, 0.18), mat_idx=14, double_sided_thickness=0.015)
        bm_card_with_uv(bm, uv, (0.18, 0.06, 1.02), 1.1, 0.85, rot=(0, 0, -0.14), mat_idx=14, double_sided_thickness=0.015)
    elif variant == 3:  # E03 fluttering cellar-seam blanket
        bm_ribbon_draped(bm, (0, -1.9, 2.45), length=1.9, width=1.15, sway=0.28, seed=33, mat_idx=7)
    elif variant == 4:  # E04 homemade chess set missing rook & hidden drawer
        bm_box(bm, (0, 0, 0.88), (1.15, 1.15, 0.10), mat_idx=2)
        for cx in range(4):
            bm_cyl(bm, (-0.32 + cx * 0.21, 0.0, 1.02), 0.055, 0.04, 0.18, segments=10, mat_idx=0 if cx % 2 == 0 else 3)
    elif variant == 5:  # E05 half-dry bed & stretch tarp
        bm_box(bm, (-1.2, -0.6, 0.72), (1.25, 2.1, 0.36), bevel=0.03, mat_idx=7)
        bm_box(bm, (1.2, 0.4, 2.25), (2.2, 1.8, 0.06), rot=(0.12, 0, 0.15), mat_idx=4)
    else:  # E06 limestone-jammed dog flap
        bm_box(bm, (0.0, 2.22, 0.78), (0.68, 0.18, 0.62), bevel=0.01, mat_idx=2)
        bm_box(bm, (0.0, 2.38, 0.56), (0.42, 0.28, 0.24), bevel=0.04, mat_idx=0)
    obj = add_bm_obj(home_id, bm, m)
    return export_cde_package(home_id, "homes", [obj])


def main() -> None:
    p = build_cde_palette()
    results: List[dict] = [
        build_e1_spoil_camp(p),
        build_e2_survey_rim(p),
        build_e3_white_pit(p),
        build_e4_sump_shaft(p),
        build_e5_lime_weighbridge(p),
        build_e_s15_white_dog(p),
        build_e_s16_measure_twice(p),
        build_e_r05_mirror_glint_stone(p),
        build_e_b09_pit_rig_and_clasps(p),
        build_e_overhead_rock_cradle(p),
        build_e_rim_bridge_trestle(p),
        build_home_e("HOME_E01_Dated_Medical_Jars", p, 1),
        build_home_e("HOME_E02_Holiday_Survey_Maps", p, 2),
        build_home_e("HOME_E03_Cellar_Seam_Blanket", p, 3),
        build_home_e("HOME_E04_Homemade_Chess_Set", p, 4),
        build_home_e("HOME_E05_Half_Dry_Bed", p, 5),
        build_home_e("HOME_E06_Jammed_Dog_Flap", p, 6),
    ]
    out = REPO_ROOT / "blender" / "exports" / "phase13_cde_assets" / "district_e_manifest.json"
    out.write_text(json.dumps(results, indent=2))
    print(f"District E complete: {len(results)} GLBs")


if __name__ == "__main__":
    main()
