#!/usr/bin/env python3
"""Build & export all 16 District D (Spill Crown) missing GLBs with Cycles contact sheets."""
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
    bm_chain,
    bm_corrugated_panel,
    bm_corrugated_roof,
    bm_cyl,
    bm_fan_assembly,
    bm_ibeam,
    bm_pa_horn_flare,
    bm_railing,
    bm_ribbon_draped,
    bm_staircase,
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
        _pick_mat(p, "dam_concrete_wet", "concrete_raw"),   # 0: wet dam concrete
        _pick_mat(p, "plaster_weathered", "concrete_raw"),  # 1: wall plaster
        _pick_mat(p, "wood_dark", "wood_aged"),             # 2: dark wood
        _pick_mat(p, "rust_iron", "steel_dark"),            # 3: structural steel
        _pick_mat(p, "brass_clean", "brass_aged"),           # 4: clean brass bell / plaques
        _pick_mat(p, "paint_yellow", "hazard_yellow"),       # 5: clean safety yellow paint
        _pick_mat(p, "resort_red"),                         # 6: red warning/flag
        _pick_mat(p, "canvas_slate"),                       # 7: slate/cloth
        _pick_mat(p, "rope_orange"),                        # 8: orange rope/tape
        _pick_mat(p, "emit_red"),                           # 9: red Choir lamp
        _pick_mat(p, "emit_amber"),                         # 10: amber lamp
        _pick_mat(p, "emit_warm_lamp"),                     # 11: 8 warm arrival lamps
        _pick_mat(p, "decal_still_eight"),                  # 12: D1 still eight board
        _pick_mat(p, "decal_muster"),                       # 13: D1 muster board
        _pick_mat(p, "decal_red_stripe"),                   # 14: S23 red stripe
        _pick_mat(p, "decal_choir_bars"),                   # 15: B08 white bars / red needle
        _pick_mat(p, "glass_clear", "water_pool"),          # 16: window glass
        _pick_mat(p, "lemon_paint"),                        # 17: yellow trim
    ]


def build_d1_crest_house(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    uv = bm.loops.layers.uv.verify()
    # Concrete slab & refuge house with square window framing far ridge
    bm_box(bm, (0, 0, 0.20), (11.6, 8.2, 0.40), bevel=0.02, mat_idx=0)
    for sx in (-5.4, 5.4):
        bm_box(bm, (sx, 0, 2.3), (0.36, 7.6, 3.8), bevel=0.02, mat_idx=0)
    bm_box(bm, (0, -3.7, 2.3), (11.0, 0.36, 3.8), bevel=0.02, mat_idx=0)
    # Front wall with square refuge window framing
    for sx in (-3.6, 3.6):
        bm_box(bm, (sx, 3.7, 2.3), (3.8, 0.36, 3.8), bevel=0.02, mat_idx=0)
    bm_box(bm, (0, 3.7, 0.95), (3.6, 0.36, 1.1), bevel=0.02, mat_idx=0)
    bm_box(bm, (0, 3.7, 3.75), (3.6, 0.36, 0.9), bevel=0.02, mat_idx=0)
    bm_box(bm, (0, 3.7, 2.40), (3.4, 0.06, 1.85), bevel=0.005, mat_idx=16)
    bm_box(bm, (0, 0.2, 4.35), (12.4, 9.0, 0.34), bevel=0.02, mat_idx=0)
    # 8 test drums in two fours
    for row, ry in enumerate((-1.4, -0.2)):
        for i in range(4):
            dx = -3.8 + i * 0.95
            bm_cyl(bm, (dx, ry, 0.88), 0.31, 0.31, 0.96, segments=16, mat_idx=5 if row == 0 else 7)
    # "still eight" test board & muster/certificate board
    bm_card_with_uv(bm, uv, (-2.35, -3.48, 2.35), 2.3, 1.15, rot=(math.pi * 0.5, 0, 0), mat_idx=12, double_sided_thickness=0.04)
    bm_card_with_uv(bm, uv, (2.55, -3.48, 2.25), 1.45, 1.45, rot=(math.pi * 0.5, 0, 0), mat_idx=13, double_sided_thickness=0.04)
    # Separate brass return bell over platform (independent of PA)
    bm_ibeam(bm, (4.4, 4.2, 0.4), (4.4, 4.2, 4.6), h=0.22, w=0.16, t=0.025, mat_idx=3)
    bm_ibeam(bm, (4.4, 4.2, 4.5), (2.6, 4.2, 4.5), h=0.18, w=0.14, t=0.02, mat_idx=3)
    bm_cyl(bm, (2.8, 4.2, 3.85), 0.38, 0.14, 0.62, segments=18, mat_idx=4)
    bm_cyl(bm, (2.8, 4.2, 3.45), 0.08, 0.08, 0.24, segments=10, mat_idx=3)
    # Drum layby & safe turn railing
    bm_railing(bm, (-5.6, 4.0, 0.4), (-1.4, 4.0, 0.4), height=1.0, posts=4, mat_idx=5)
    # Iteration 2: roof parapet, vent stacks, bollards & steel entrance door
    for py in (-4.25, 4.65):
        bm_box(bm, (0, py, 4.68), (12.4, 0.24, 0.42), bevel=0.015, mat_idx=0)
    for vx in (-3.6, -2.6, 3.2):
        bm_cyl(bm, (vx, -2.4, 4.92), 0.22, 0.22, 0.85, segments=12, mat_idx=3)
    for bx in (-4.8, -3.2, -1.6):
        bm_cyl(bm, (bx, 4.35, 0.72), 0.11, 0.12, 0.65, segments=10, mat_idx=5)
    obj = add_bm_obj("BLDG_D1_Crest_house", bm, m)
    return export_cde_package("BLDG_D1_Crest_house", "district_d", [obj])


def build_d2_counterweight_hall(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.22), (12.0, 8.6, 0.44), bevel=0.02, mat_idx=0)
    # Tall hall frame + exposed swinging counterweight runway behind mesh
    for sx in (-5.6, 5.6):
        bm_ibeam(bm, (sx, -3.9, 0.44), (sx, -3.9, 7.6), h=0.30, w=0.20, t=0.03, mat_idx=3)
        bm_ibeam(bm, (sx, 3.9, 0.44), (sx, 3.9, 7.6), h=0.30, w=0.20, t=0.03, mat_idx=3)
    bm_box(bm, (0, -3.9, 4.0), (11.6, 0.32, 7.2), bevel=0.02, mat_idx=0)
    bm_corrugated_roof(bm, (0, 0, 7.75), 12.6, 9.4, pitch_y=0.08, ribs=24, mat_idx=3)
    # Counterweight track + heavy block suspended by chains
    bm_ibeam(bm, (-3.4, -2.0, 0.44), (-3.4, -2.0, 7.2), h=0.24, w=0.16, t=0.025, mat_idx=3)
    bm_ibeam(bm, (-0.6, -2.0, 0.44), (-0.6, -2.0, 7.2), h=0.24, w=0.16, t=0.025, mat_idx=3)
    bm_box(bm, (-2.0, -2.0, 3.8), (2.3, 1.15, 1.45), bevel=0.03, mat_idx=0)
    bm_chain(bm, [(-2.6, -2.0, 4.5), (-2.6, -2.0, 7.1)], link_len=0.18, link_r=0.022, mat_idx=3)
    bm_chain(bm, [(-1.4, -2.0, 4.5), (-1.4, -2.0, 7.1)], link_len=0.18, link_r=0.022, mat_idx=3)
    # Upper gallery deck & inspection flags legible from both levels
    bm_box(bm, (2.2, 0.0, 4.1), (6.4, 7.6, 0.24), bevel=0.02, mat_idx=3)
    bm_railing(bm, (-0.9, -3.5, 4.22), (-0.9, 3.5, 4.22), height=1.02, posts=6, mat_idx=5)
    for fz in (2.2, 5.4):
        bm_box(bm, (-0.5, 1.6, fz), (0.85, 0.04, 0.52), bevel=0.004, mat_idx=6)
    # Slack pin housing (R07 contrary flag)
    bm_box(bm, (2.6, 2.4, 2.1), (0.72, 0.62, 1.25), bevel=0.02, mat_idx=5)
    # Noisy bypass wheel + two remote gates
    bm_torus(bm, (3.4, -1.6, 1.45), 0.52, 0.055, major_seg=20, minor_seg=8, rot=(math.pi * 0.5, 0, 0), mat_idx=6)
    for gx in (-4.4, 4.4):
        bm_box(bm, (gx, 3.2, 1.85), (1.8, 0.14, 2.8), bevel=0.01, mat_idx=3)
    # Backup railway power bus bar
    bm_box(bm, (0, 3.7, 5.8), (11.2, 0.14, 0.18), bevel=0.008, mat_idx=4)
    obj = add_bm_obj("BLDG_D2_Counterweight_hall", bm, m)
    return export_cde_package("BLDG_D2_Counterweight_hall", "district_d", [obj])


def build_d3_penstock_stairs(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.20), (11.4, 8.8, 0.40), bevel=0.02, mat_idx=0)
    # Penstock stair tower with hollow tread & brass plaque underneath
    bm_staircase(bm, (-2.6, -2.4, 0.40), width=1.8, rise_total=3.36, run_total=4.08, n_steps=12, mat_tread=3, mat_stringer=3)
    # Underside brass plaque on hollow tread ("A dry note")
    bm_box(bm, (-2.6, -0.35, 1.82), (0.72, 0.06, 0.34), bevel=0.006, mat_idx=4)
    # Overhead pressure pipes & dry bypass underneath
    for pz in (4.2, 5.1):
        bm_cyl(bm, (1.6, -0.8 + (pz - 4.2) * 1.8, pz), 0.58, 0.58, 9.6, segments=20, rot=(0, math.pi * 0.5, 0), mat_idx=3)
        for rx in (-2.2, 0.8, 3.8):
            bm_torus(bm, (rx, -0.8 + (pz - 4.2) * 1.8, pz), 0.62, 0.06, major_seg=20, minor_seg=8, rot=(0, math.pi * 0.5, 0), mat_idx=5)
    # Folding-lip inspection basket
    bm_box(bm, (3.2, 2.2, 1.15), (1.8, 1.3, 0.14), bevel=0.015, mat_idx=5)
    bm_railing(bm, (2.35, 2.8, 1.22), (4.05, 2.8, 1.22), height=0.95, posts=3, mat_idx=3)
    # Public/service valve hall bay (M38B) + lit D3-H4 service stair lamp
    bm_corrugated_panel(bm, (2.2, -3.8, 2.4), 6.2, 4.0, rot=(math.pi * 0.5, 0, 0), ribs=18, mat_idx=3)
    for vx in (0.6, 2.2, 3.8):
        bm_torus(bm, (vx, -3.4, 1.55), 0.32, 0.04, major_seg=16, minor_seg=8, rot=(math.pi * 0.5, 0, 0), mat_idx=6)
    bm_cyl(bm, (-3.6, 2.2, 3.8), 0.20, 0.20, 0.28, segments=12, mat_idx=11)
    obj = add_bm_obj("BLDG_D3_Penstock_stairs", bm, m)
    return export_cde_package("BLDG_D3_Penstock_stairs", "district_d", [obj])


def build_d4_master_relay_interior(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    uv = bm.loops.layers.uv.verify()
    # Interior concrete floor & side walls
    bm_box(bm, (0, 0, 0.16), (12.0, 9.0, 0.32), bevel=0.02, mat_idx=0)
    bm_box(bm, (0, -4.3, 2.4), (12.0, 0.36, 4.2), bevel=0.02, mat_idx=0)
    for sx in (-5.82, 5.82):
        bm_box(bm, (sx, 0, 2.4), (0.36, 9.0, 4.2), bevel=0.02, mat_idx=0)
    # 3-grated-lane relay cabinet fan
    for lx in (-3.2, 0.0, 3.2):
        bm_box(bm, (lx, -1.6, 1.65), (1.85, 1.15, 2.65), bevel=0.02, mat_idx=3)
        bm_fan_assembly(bm, (lx, -1.0, 1.95), radius=0.48, depth=0.22, blades=6, rot=(math.pi * 0.5, 0, 0), mat_housing=3, mat_blade=5, mat_accent=6)
    # Hand-height thick-lead patch bay
    bm_box(bm, (-3.2, 1.8, 1.15), (2.8, 0.55, 1.15), bevel=0.02, mat_idx=7)
    for px in (-4.1, -3.5, -2.9, -2.3):
        bm_cyl(bm, (px, 2.12, 1.28), 0.06, 0.06, 0.14, segments=10, rot=(math.pi * 0.5, 0, 0), mat_idx=4)
    # 2 closing shutters (pulled inward clear of back wall) + loose mechanical-loop tape
    for sx in (-1.2, 1.2):
        bm_corrugated_panel(bm, (sx, -3.72, 1.85), 1.95, 2.4, rot=(math.pi * 0.5, 0, 0), ribs=10, mat_idx=5)
    bm_ribbon_draped(bm, (0.0, 1.6, 1.6), length=1.2, width=0.08, sway=0.24, seed=44, mat_idx=8)
    # Audible-gap manual stop lever
    bm_box(bm, (0.4, 2.2, 0.88), (0.55, 0.48, 1.12), bevel=0.015, mat_idx=3)
    bm_strut(bm, (0.4, 2.2, 1.44), (0.4, 2.68, 2.02), r=0.035, mat_idx=6)
    # Muster plan printer (M38D) & grounded physical striker stand
    bm_box(bm, (3.4, 1.9, 0.92), (1.45, 0.95, 1.22), bevel=0.02, mat_idx=1)
    bm_card_with_uv(bm, uv, (3.4, 2.40, 1.12), 0.82, 0.82, rot=(math.pi * 0.5, 0, 0), mat_idx=13, double_sided_thickness=0.02)
    bm_box(bm, (4.8, 0.4, 0.55), (0.42, 0.42, 0.80), bevel=0.015, mat_idx=3)
    bm_cyl(bm, (4.8, 0.4, 1.75), 0.06, 0.08, 1.65, segments=10, rot=(0.15, 0, 0), mat_idx=4)
    obj = add_bm_obj("BLDG_D4_Master_relay_Interior", bm, m)
    return export_cde_package("BLDG_D4_Master_relay_Interior", "district_d", [obj])


def build_d_arrival_hut_8lamps(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # Standalone 8-lamp arrival hut completely decoupled from D4/D1 PA loop
    bm_box(bm, (0, 0, 0.16), (6.4, 4.6, 0.32), bevel=0.02, mat_idx=0)
    bm_box(bm, (0, -2.1, 1.75), (6.0, 0.28, 2.9), bevel=0.02, mat_idx=1)
    for sx in (-2.9, 2.9):
        bm_box(bm, (sx, 0, 1.75), (0.28, 4.2, 2.9), bevel=0.02, mat_idx=1)
    bm_corrugated_roof(bm, (0, 0, 3.32), 7.2, 5.4, pitch_y=0.11, ribs=18, mat_idx=3)
    # 8 warm arrival lamps across front lintel
    for i in range(8):
        lx = -2.45 + i * 0.70
        bm_cyl(bm, (lx, 2.25, 2.92), 0.12, 0.08, 0.22, segments=12, mat_idx=11)
        bm_box(bm, (lx, 2.25, 3.06), (0.18, 0.18, 0.08), bevel=0.01, mat_idx=3)
    # Independent brass return bell on side post
    bm_cyl(bm, (3.6, 1.4, 1.9), 0.09, 0.11, 3.5, segments=10, mat_idx=3)
    bm_box(bm, (3.95, 1.4, 3.45), (0.85, 0.12, 0.12), bevel=0.01, mat_idx=3)
    bm_cyl(bm, (4.25, 1.4, 3.02), 0.32, 0.12, 0.54, segments=16, mat_idx=4)
    obj = add_bm_obj("BLDG_D_Arrival_Hut_8Lamps", bm, m)
    return export_cde_package("BLDG_D_Arrival_Hut_8Lamps", "district_d", [obj])


def build_d5_gauge_shed(p) -> dict:
    clear_scene()
    m = _mats(p)

    def extras(bm):
        # Black float & spare battery
        bm_cyl(bm, (-1.6, 0.8, 0.58), 0.34, 0.34, 0.58, segments=16, mat_idx=3)
        bm_box(bm, (-0.4, 0.6, 0.52), (0.72, 0.44, 0.46), bevel=0.02, mat_idx=5)
        for tx in (-0.58, -0.22):
            bm_cyl(bm, (tx, 0.6, 0.80), 0.05, 0.05, 0.12, segments=10, mat_idx=4)
        # Trench entry curb
        bm_box(bm, (1.4, 1.6, 0.42), (1.8, 1.2, 0.28), bevel=0.02, mat_idx=0)

    obj = build_outpost_2bay("BLDG_D5_Gauge_shed", m, 0, 1, 3, 3, 5, 2, 3, extra_fn=extras)
    return export_cde_package("BLDG_D5_Gauge_shed", "district_d", [obj])


def build_d_s23_red_stripe(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    uv = bm.loops.layers.uv.verify()
    # Three-pane window wipe-mask red emergency stripe
    bm_box(bm, (0, 0, 1.8), (4.8, 0.24, 2.8), bevel=0.02, mat_idx=3)
    for i, px in enumerate((-1.45, 0.0, 1.45)):
        bm_card_with_uv(bm, uv, (px, 0.15, 1.8), 1.32, 2.2, rot=(math.pi * 0.5, 0, 0), mat_idx=14, double_sided_thickness=0.02)
    # Lookout silhouette markers + reflective retreat tape ribbon
    for sx in (-1.2, 1.2):
        bm_cyl(bm, (sx, 0.75, 0.85), 0.18, 0.14, 1.45, segments=10, mat_idx=7)
    bm_ribbon_draped(bm, (2.3, 0.15, 2.6), length=2.1, width=0.14, sway=0.22, seed=23, mat_idx=8)
    obj = add_bm_obj("PROP_D_S23_Red_Stripe", bm, m)
    return export_cde_package("PROP_D_S23_Red_Stripe", "district_d", [obj])


def build_d_s24_spare_voice(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # Workbench + deeply scratched speech cylinder + crank missing wooden grip
    bm_box(bm, (0, 0, 0.76), (1.8, 0.95, 0.10), bevel=0.01, mat_idx=2)
    for lx in (-0.75, 0.75):
        for ly in (-0.36, 0.36):
            bm_cyl(bm, (lx, ly, 0.38), 0.04, 0.04, 0.74, segments=8, mat_idx=3)
    bm_cyl(bm, (-0.25, 0.0, 1.02), 0.14, 0.14, 0.62, segments=20, rot=(0, math.pi * 0.5, 0), mat_idx=4)
    bm_strut(bm, (0.28, 0.0, 1.02), (0.58, 0.24, 1.02), r=0.022, mat_idx=3)
    bm_strut(bm, (0.58, 0.24, 1.02), (0.76, 0.24, 1.02), r=0.016, mat_idx=3)
    # Horn with separate shutter + blank-air interrupt lamp
    bm_pa_horn_flare(bm, (0.0, -0.15, 1.15), (0.2, 0.0, 0.0), length=0.68, mouth_r=0.34, mat_body=4, mat_dark=3, mat_bracket=3)
    bm_box(bm, (0.48, -0.15, 1.15), (0.05, 0.42, 0.42), rot=(0, 0.25, 0), bevel=0.008, mat_idx=5)
    bm_cyl(bm, (-0.62, 0.22, 0.94), 0.10, 0.10, 0.24, segments=12, mat_idx=9)
    obj = add_bm_obj("PROP_D_S24_Spare_Voice", bm, m)
    return export_cde_package("PROP_D_S24_Spare_Voice", "district_d", [obj])


def build_d_r07_contrary_flag(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # Locking inspection arm & opening slack flag housing above bypass
    bm_box(bm, (0, 0, 1.15), (1.1, 0.72, 2.3), bevel=0.02, mat_idx=3)
    bm_box(bm, (0, 0.40, 1.45), (0.92, 0.08, 1.45), rot=(0, 0, -0.25), bevel=0.01, mat_idx=5)
    bm_strut(bm, (-0.45, 0.36, 1.85), (0.85, 0.55, 2.35), r=0.045, mat_idx=4)
    bm_box(bm, (1.15, 0.55, 2.35), (0.72, 0.04, 0.48), bevel=0.005, mat_idx=6)
    obj = add_bm_obj("PROP_D_R07_Contrary_Flag", bm, m)
    return export_cde_package("PROP_D_R07_Contrary_Flag", "district_d", [obj])


def build_d_b08_choir_gantry_rig(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    uv = bm.loops.layers.uv.verify()
    # Three converging steel gantries
    for ang_deg in (-55, 0, 55):
        ang = math.radians(ang_deg)
        sx, sy = math.sin(ang) * 5.6, math.cos(ang) * 5.6
        # Bolted concrete footplate
        bm_box(bm, (sx, sy, 0.16), (0.95, 0.95, 0.32), bevel=0.02, mat_idx=0)
        bm_ibeam(bm, (sx, sy, 0.32), (sx, sy, 5.2), h=0.28, w=0.18, t=0.03, mat_idx=3)
        bm_ibeam(bm, (sx, sy, 4.9), (0, 0, 4.9), h=0.26, w=0.18, t=0.03, mat_idx=3)
        # Moving grid gate with warning lamp + chain tension (2.0 s telegraph)
        gx, gy = sx * 0.52, sy * 0.52
        bm_box(bm, (gx, gy, 2.1), (2.2, 0.16, 2.8), rot=(0, 0, -ang), bevel=0.01, mat_idx=5)
        bm_cyl(bm, (gx, gy, 3.85), 0.18, 0.18, 0.28, segments=12, mat_idx=9 if ang_deg == 0 else 10)
        bm_chain(bm, [(gx, gy, 3.5), (gx, gy, 4.85)], link_len=0.16, link_r=0.02, mat_idx=3)
    # Vibrating live horn cone with alternating white bars & falling red needle
    bm_pa_horn_flare(bm, (0, -0.5, 4.1), (0, 0, 0), length=1.8, mouth_r=0.95, mat_body=3, mat_dark=6, mat_bracket=4)
    bm_card_with_uv(bm, uv, (0, 1.55, 4.1), 1.45, 1.45, rot=(math.pi * 0.5, 0, 0), mat_idx=15, double_sided_thickness=0.04)
    # Semaphore arm with beveled collar
    bm_strut(bm, (0, 0, 5.0), (0, 0, 7.2), r=0.08, mat_idx=3)
    bm_box(bm, (1.1, 0, 6.8), (2.2, 0.10, 0.36), rot=(0, 0.25, 0), bevel=0.018, mat_idx=6)
    bm_box(bm, (0.0, 0, 6.8), (0.32, 0.26, 0.32), bevel=0.02, mat_idx=4)
    obj = add_bm_obj("PROP_D_B08_Choir_Gantry_Rig", bm, m)
    return export_cde_package("PROP_D_B08_Choir_Gantry_Rig", "district_d", [obj])


def build_home_d(home_id: str, p, variant: int) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # Keeper cabin shell (Iteration 2: plaster/timber contrast, lowered walls clear of roof, eaves & windows)
    bm_box(bm, (0, 0, 0.18), (6.2, 4.8, 0.36), bevel=0.02, mat_idx=0)
    bm_box(bm, (-2.95, 0, 1.65), (0.26, 4.6, 2.6), bevel=0.02, mat_idx=1)
    bm_box(bm, (2.95, 0, 1.65), (0.26, 4.6, 2.6), bevel=0.02, mat_idx=1)
    bm_box(bm, (0, -2.25, 1.65), (6.0, 0.26, 2.6), bevel=0.02, mat_idx=1)
    for sx in (-2.0, 2.0):
        bm_box(bm, (sx, 2.25, 1.65), (1.9, 0.26, 2.6), bevel=0.02, mat_idx=1)
    bm_box(bm, (0, 2.25, 2.62), (2.2, 0.28, 0.56), bevel=0.015, mat_idx=2)
    for wx in (-3.12, 3.12):
        bm_box(bm, (wx, 0.0, 1.75), (0.10, 1.3, 1.05), bevel=0.01, mat_idx=2)
        bm_box(bm, (wx + (0.04 if wx > 0 else -0.04), 0.0, 1.75), (0.04, 1.08, 0.86), mat_idx=16)
    add_shed_roof_sealed(
        bm,
        roof_z=3.36,
        pitch=0.12,
        width_x=7.4,
        depth_y=6.2,
        wall_half_x=2.95,
        wall_half_y=2.25,
        wall_top_z=2.95,
        wall_thick=0.26,
        mat_roof=3,
        mat_fascia=2,
        mat_wall=1,
    )
    if variant == 1:  # D01 colored string meter wall
        for i, mi in enumerate((6, 5, 8, 4)):
            bm_catenary(bm, (-2.4, -2.05, 1.4 + i * 0.35), (2.4, -2.05, 1.7 + i * 0.25), sag=0.18, r=0.018, steps=12, mat_idx=mi)
    elif variant == 2:  # D02 coat-hook rope seat & floor hatch
        bm_box(bm, (0.0, 0.0, 0.38), (1.4, 1.4, 0.08), bevel=0.01, mat_idx=3)
        bm_box(bm, (-1.6, -1.8, 1.15), (0.65, 0.42, 0.08), bevel=0.01, mat_idx=2)
        bm_catenary(bm, (-1.9, -1.8, 1.18), (-1.9, -1.8, 2.8), sag=0.08, r=0.022, steps=8, mat_idx=8)
    elif variant == 3:  # D03 stopped diversion clock & plate
        bm_cyl(bm, (0, -2.05, 2.15), 0.56, 0.56, 0.14, segments=20, rot=(math.pi * 0.5, 0, 0), mat_idx=4)
        bm_box(bm, (0.14, -1.94, 2.25), (0.05, 0.04, 0.34), rot=(0, 0.65, 0), mat_idx=3)
    elif variant == 4:  # D04 circular valve-wheel table & pantry shutter handle
        bm_cyl(bm, (0, 0, 0.72), 0.09, 0.12, 0.72, segments=12, mat_idx=3)
        bm_torus(bm, (0, 0, 1.08), 0.72, 0.06, major_seg=22, minor_seg=8, mat_idx=6)
        bm_box(bm, (1.8, -2.0, 1.6), (0.85, 0.08, 1.25), mat_idx=5)
    elif variant == 5:  # D05 bent balcony scaffold
        bm_ibeam(bm, (-2.8, 2.8, 0.36), (-2.8, 2.8, 3.2), h=0.14, w=0.12, t=0.02, mat_idx=3)
        bm_ibeam(bm, (2.8, 2.8, 0.36), (2.8, 2.8, 3.0), h=0.14, w=0.12, t=0.02, mat_idx=3)
        bm_box(bm, (0, 2.8, 2.1), (5.8, 0.95, 0.10), rot=(0, 0.09, 0), bevel=0.01, mat_idx=5)
    else:  # D06 cracked upside-down brass diver mask
        bm_cyl(bm, (0, 0, 0.85), 0.28, 0.22, 0.42, segments=16, rot=(math.pi, 0, 0), mat_idx=4)
        bm_torus(bm, (0, 0.22, 0.85), 0.14, 0.03, major_seg=14, minor_seg=8, rot=(math.pi * 0.5, 0, 0), mat_idx=16)
    obj = add_bm_obj(home_id, bm, m)
    return export_cde_package(home_id, "homes", [obj])


def main() -> None:
    p = build_cde_palette()
    results: List[dict] = [
        build_d1_crest_house(p),
        build_d2_counterweight_hall(p),
        build_d3_penstock_stairs(p),
        build_d4_master_relay_interior(p),
        build_d_arrival_hut_8lamps(p),
        build_d5_gauge_shed(p),
        build_d_s23_red_stripe(p),
        build_d_s24_spare_voice(p),
        build_d_r07_contrary_flag(p),
        build_d_b08_choir_gantry_rig(p),
        build_home_d("HOME_D01_String_Meter_Wall", p, 1),
        build_home_d("HOME_D02_Rope_Seat_Hatch", p, 2),
        build_home_d("HOME_D03_Diversion_Clock", p, 3),
        build_home_d("HOME_D04_Valve_Wheel_Table", p, 4),
        build_home_d("HOME_D05_Balcony_Scaffold", p, 5),
        build_home_d("HOME_D06_Brass_Diver_Mask", p, 6),
    ]
    out = REPO_ROOT / "blender" / "exports" / "phase13_cde_assets" / "district_d_manifest.json"
    out.write_text(json.dumps(results, indent=2))
    print(f"District D complete: {len(results)} GLBs")


if __name__ == "__main__":
    main()
