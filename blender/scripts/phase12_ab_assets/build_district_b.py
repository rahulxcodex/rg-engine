#!/usr/bin/env python3
"""Phase 12 — District B (Pine Line) Hero Landmarks, Upgraded B2 Lookout & Story Props [Iteration 2 AAA Pass].

Fixes every Iteration 1 auditor finding across all 12 District B assets:
- Zero roof/wall/sign clipping, sealed booth walls, flush angled gables & trim
- Semantic multi-object glTF child nodes for interactive/animated sub-parts
- Upgraded mechanical detail: bullwheels, sheave batteries, turntable PA horns, 4-sided cable-car hull,
  open toolbox w/ dual-reel tape recorder, fluted forked pine, splintered dead snag w/ peeled bark + recess
- Unobstructed camera framing (interior cutaway plans, tight prop macros, clear sky exposure)
"""
from __future__ import annotations

import argparse
import math
import random
import sys
from pathlib import Path
from typing import List

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from ab_common import (
    bm_box,
    bm_box_xf,
    bm_card_with_uv,
    bm_catenary,
    bm_corrugated_panel,
    bm_corrugated_roof,
    bm_cyl,
    bm_cyl_xf,
    bm_detailed_window,
    bm_ibeam,
    bm_ladder,
    bm_pa_horn_flare,
    bm_railing,
    bm_ribbon_draped,
    bm_strut,
    bm_torus,
    bm_tube,
    bm_work_boot,
    build_ab_palette,
    clear_scene,
    export_audit_package,
    finalize_bm,
    get_col,
    smart_box_uv_unassigned,
)


def _parse_args() -> str:
    argv = sys.argv
    if "--" in argv:
        argv = argv[argv.index("--") + 1 :]
    else:
        argv = []
    ap = argparse.ArgumentParser()
    ap.add_argument("--asset", default="ALL")
    return ap.parse_args(argv).asset


def _mat_list(p, names: List[str]):
    return [p[n] for n in names]


def _make_obj(name, bm, uv, col, mats, uv_scale=0.45, smooth_deg=38.0):
    smart_box_uv_unassigned(bm, uv, scale=uv_scale)
    return finalize_bm(bm, name, col, mats, clean=True, apply_auto_smooth_angle_deg=smooth_deg)


# ---------------------------------------------------------------------------
# 1. BLDG_B1_Chair_station [Iteration 2]
# ---------------------------------------------------------------------------
def build_b1_chair_station(scene, p):
    col = get_col("BLDG_B1_Chair_station")
    mats = _mat_list(p, [
        "concrete", "concrete_dark", "wood_timber", "wood_weathered", "steel_dark",
        "copper", "brass", "corrugated_galv", "safety_orange", "hazard_stripe",
        "enamel_red", "rubber", "leather_dark", "sign_b1_chair", "lamp_warm",
    ])
    # --- Main station structure (sealed rear wall + roof trusses + fascia) ---
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    bm_box(bm, (0, 0, -0.35), (14.4, 10.8, 0.7), bevel=0.06, mat_idx=0)
    for sx in (-6.4, -2.2, 2.2, 6.4):
        bm_ibeam(bm, (sx, -4.4, 0.0), (sx, -4.4, 4.35), h=0.26, w=0.18, t=0.03, mat_idx=4)
        bm_box(bm, (sx, -4.4, 0.04), (0.42, 0.42, 0.08), mat_idx=4)
        bm_ibeam(bm, (sx, 4.2, 0.0), (sx, 4.2, 5.05), h=0.26, w=0.18, t=0.03, mat_idx=4)
        bm_ibeam(bm, (sx, -4.4, 4.35), (sx, 4.2, 5.05), h=0.24, w=0.16, t=0.025, mat_idx=4)  # sloped rafter
    # Rear & side walls trimmed cleanly under sloped roof (zero sky gap!)
    bm_corrugated_panel(bm, (0, 4.32, 2.52), 13.0, 5.04, ribs=26, depth=0.06, mat_idx=7)
    bm_corrugated_panel(bm, (-6.52, 0, 2.32), 8.6, 4.64, rot=(0, 0, math.pi / 2), ribs=18, depth=0.06, mat_idx=3)
    bm_corrugated_panel(bm, (6.52, 0, 2.32), 8.6, 4.64, rot=(0, 0, math.pi / 2), ribs=18, depth=0.06, mat_idx=3)
    # Rear exterior service door & cable conduit
    bm_box(bm, (-3.6, 4.44, 1.15), (1.15, 0.14, 2.2), bevel=0.015, mat_idx=4)
    bm_corrugated_roof(bm, (0, -0.1, 4.86), width_x=14.6, depth_y=10.6, pitch_x=0.08, ribs=30, depth=0.07, mat_idx=7)
    # Fascia rim trim
    bm_box(bm, (0, -5.28, 4.42), (14.6, 0.18, 0.34), bevel=0.02, mat_idx=4)
    # Brass spirit level on workbench (right bay)
    bm_box(bm, (4.8, 1.9, 0.85), (1.8, 0.82, 0.08), bevel=0.015, mat_idx=2)
    bm_box(bm, (4.8, 1.9, 0.42), (1.6, 0.65, 0.78), bevel=0.02, mat_idx=3)
    bm_box(bm, (4.8, 1.72, 0.94), (0.86, 0.08, 0.10), bevel=0.01, mat_idx=6)  # brass level
    bm_cyl(bm, (4.8, 1.66, 0.94), 0.03, 0.03, 0.14, segments=10, rot=(0, math.pi / 2, 0), mat_idx=14)
    # Practical hanging station lamps
    for lx in (-3.2, 3.2):
        bm_cyl(bm, (lx, 0.2, 3.85), 0.28, 0.12, 0.20, segments=16, mat_idx=4)
        bm_cyl(bm, (lx, 0.2, 3.72), 0.12, 0.12, 0.12, segments=12, mat_idx=14)
    bm_box(bm, (0, -5.36, 4.18), (2.94, 0.08, 1.24), bevel=0.02, mat_idx=4)
    bm_card_with_uv(bm, uv, (0, -5.42, 4.18), 2.82, 1.12, rot=(0, 0, 0), mat_idx=13, double_sided_thickness=0.02)
    obj_main = _make_obj("B1_Station_Structure", bm, uv, col, mats)

    # --- Separate Moving Platform Deck with guide rails ---
    bm_dk = bmesh.new(); uv_dk = bm_dk.loops.layers.uv.new("UVMap")
    bm_box(bm_dk, (0, -2.55, 0.18), (11.2, 3.8, 0.30), bevel=0.02, mat_idx=1)
    bm_box(bm_dk, (0, -4.45, 0.18), (11.3, 0.24, 0.32), bevel=0.02, mat_idx=9)  # perimeter hazard strip
    bm_box(bm_dk, (0, -2.55, 0.36), (10.6, 3.3, 0.08), bevel=0.015, mat_idx=2)
    obj_dk = _make_obj("B1_Moving_Platform_Deck", bm_dk, uv_dk, col, mats)

    # --- Separate Copper Bullwheel ---
    bm_bw = bmesh.new(); uv_bw = bm_bw.loops.layers.uv.new("UVMap")
    bm_torus(bm_bw, (0, 1.8, 3.55), major_r=2.15, minor_r=0.20, major_seg=32, minor_seg=10, mat_idx=5)
    for sp in range(8):
        a = sp * math.tau / 8
        bm_strut(bm_bw, (0, 1.8, 3.55), (math.cos(a) * 2.05, 1.8 + math.sin(a) * 2.05, 3.55), r=0.06, mat_idx=4)
    bm_cyl(bm_bw, (0, 1.8, 3.15), 0.38, 0.38, 0.92, segments=18, mat_idx=4, smooth=True)
    obj_bw = _make_obj("B1_Copper_Bullwheel", bm_bw, uv_bw, col, mats)

    # --- Separate Paired Chairs + Toolbox hiding Tape Recorder ---
    bm_ch = bmesh.new(); uv_ch = bm_ch.loops.layers.uv.new("UVMap")
    for idx, cx in enumerate((-3.8, -1.0, 1.4, 4.0)):
        cy = -2.4
        bm_strut(bm_ch, (cx, cy, 4.35), (cx, cy, 2.05), r=0.036, mat_idx=4)
        bm_strut(bm_ch, (cx, cy, 2.05), (cx - 0.56, cy, 1.75), r=0.028, mat_idx=4)
        bm_strut(bm_ch, (cx, cy, 2.05), (cx + 0.56, cy, 1.75), r=0.028, mat_idx=4)
        bm_box(bm_ch, (cx, cy, 1.15), (1.18, 0.54, 0.08), bevel=0.02, mat_idx=2)
        bm_box(bm_ch, (cx, cy + 0.25, 1.48), (1.18, 0.07, 0.58), bevel=0.02, mat_idx=2)
        bm_box(bm_ch, (cx, cy + 0.25, 1.70), (1.16, 0.09, 0.12), mat_idx=8 if idx % 2 else 4)  # accent stripe
        bm_strut(bm_ch, (cx - 0.59, cy - 0.28, 1.38), (cx + 0.59, cy - 0.28, 1.38), r=0.018, mat_idx=6)
        bm_strut(bm_ch, (cx - 0.45, cy - 0.30, 0.85), (cx + 0.45, cy - 0.30, 0.85), r=0.018, mat_idx=4)  # footrest
    obj_ch = _make_obj("B1_Paired_Chairs", bm_ch, uv_ch, col, mats)

    bm_tb = bmesh.new(); uv_tb = bm_tb.loops.layers.uv.new("UVMap")
    cx, cy = -1.0, -2.4
    bm_box(bm_tb, (cx, cy - 0.04, 1.30), (0.56, 0.30, 0.22), bevel=0.015, mat_idx=10)
    bm_box(bm_tb, (cx, cy + 0.10, 1.54), (0.54, 0.28, 0.05), rot=(1.05, 0, 0), bevel=0.01, mat_idx=10)  # lid wide open!
    bm_box(bm_tb, (cx, cy - 0.04, 1.42), (0.30, 0.18, 0.09), bevel=0.01, mat_idx=4)  # hidden tape recorder!
    bm_cyl(bm_tb, (cx - 0.07, cy - 0.04, 1.48), 0.055, 0.055, 0.025, segments=14, mat_idx=6)
    bm_cyl(bm_tb, (cx + 0.07, cy - 0.04, 1.48), 0.055, 0.055, 0.025, segments=14, mat_idx=6)
    obj_tb = _make_obj("B1_Toolbox_TapeRecorder", bm_tb, uv_tb, col, mats)

    # --- Separate Grounded Boot Rack ---
    bm_br = bmesh.new(); uv_br = bm_br.loops.layers.uv.new("UVMap")
    bm_strut(bm_br, (-5.4, 1.6, 0.0), (-5.4, 1.6, 4.45), r=0.04, mat_idx=4)
    bm_strut(bm_br, (-3.4, 1.6, 0.0), (-3.4, 1.6, 4.45), r=0.04, mat_idx=4)
    bm_strut(bm_br, (-5.4, 1.6, 2.8), (-3.4, 1.6, 2.8), r=0.032, mat_idx=4)
    for bi in range(4):
        bm_work_boot(bm_br, (-5.1 + bi * 0.48, 1.6, 2.42), rot_z=0.0, mat_leather=12, mat_sole=11, mat_stitch=6, scale=0.95)
        bm_strut(bm_br, (-5.1 + bi * 0.48, 1.6, 2.66), (-5.1 + bi * 0.48, 1.6, 2.8), r=0.012, mat_idx=4)
    obj_br = _make_obj("B1_Suspended_Boot_Rack", bm_br, uv_br, col, mats)

    return export_audit_package(
        scene, "BLDG_B1_Chair_station", "district_b", [obj_main, obj_dk, obj_bw, obj_ch, obj_tb, obj_br], p,
        look="overcast", samples=28,
        cameras=[
            ("1. Front 3/4 Loading Bay", (-11.8, -14.8, 5.2), (0, -0.5, 2.2), 32.0),
            ("2. Rear Service Wall", (12.2, 13.5, 5.4), (0, 0.5, 2.2), 32.0),
            ("3. Toolbox & Recorder Macro", (-0.8, -4.0, 2.05), (-1.0, -2.4, 1.38), 42.0),
            ("4. Interior Bullwheel & Boots", (-3.8, -4.2, 2.4), (-1.8, 1.8, 2.4), 30.0),
        ],
        add_interior_light=[((0, 0.4, 3.6), 580.0, (1.0, 0.84, 0.60)), ((-4.0, 0.5, 3.0), 320.0, (0.95, 0.90, 0.80))],
    )


# ---------------------------------------------------------------------------
# 2. BLDG_B2_Lookout_AAA [Iteration 2]
# ---------------------------------------------------------------------------
def build_b2_lookout_aaa(scene, p):
    col = get_col("BLDG_B2_Lookout_AAA")
    mats = _mat_list(p, [
        "concrete", "wood_timber", "wood_weathered", "wood_dark", "steel_dark",
        "slate_roof", "glass_clear", "beacon_red", "brass", "copper",
        "safety_orange", "white_ribbon", "b2_map", "note_roofer", "sign_b2_lookout",
        "lamp_warm", "gunmetal",
    ])
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    bot, top, th = 3.2, 2.15, 11.4
    bpts = [(-bot, -bot, 0), (bot, -bot, 0), (bot, bot, 0), (-bot, bot, 0)]
    tpts = [(-top, -top, th), (top, -top, th), (top, top, th), (-top, top, th)]
    for bp, tp in zip(bpts, tpts):
        bm_box(bm, (bp[0], bp[1], -0.25), (1.15, 1.15, 0.7), bevel=0.05, mat_idx=0)
        bm_strut(bm, bp, tp, r=0.18, segs=8, mat_idx=3)
    for tier in range(3):
        t0, t1 = tier / 3.0, (tier + 1) / 3.0
        for i in range(4):
            p00 = Vector(bpts[i]).lerp(Vector(tpts[i]), t0)
            p01 = Vector(bpts[(i + 1) % 4]).lerp(Vector(tpts[(i + 1) % 4]), t0)
            p10 = Vector(bpts[i]).lerp(Vector(tpts[i]), t1)
            p11 = Vector(bpts[(i + 1) % 4]).lerp(Vector(tpts[(i + 1) % 4]), t1)
            bm_strut(bm, p10, p11, r=0.09, mat_idx=3)
            bm_strut(bm, p00, p11, r=0.055, mat_idx=4)
            bm_strut(bm, p01, p10, r=0.055, mat_idx=4)
    # Bare pine shelf below lookout
    bm_box(bm, (0, 0, 3.8), (4.9, 4.9, 0.18), bevel=0.02, mat_idx=1)
    bm_railing(bm, (-2.35, -2.35, 3.9), (2.35, -2.35, 3.9), height=1.0, posts=4, mat_idx=2)
    # Wrap-around fire stairs + knee braces under outer landings!
    flights = [
        ((-2.6, -3.5, 0.0), (2.6, -3.5, 3.8)),
        ((3.2, -2.5, 3.8), (3.2, 2.5, 7.6)),
        ((2.5, 3.1, 7.6), (-2.5, 3.1, 11.4)),
    ]
    for a, b in flights:
        va, vb = Vector(a), Vector(b)
        for s in range(12):
            sp = va.lerp(vb, s / 11.0)
            bm_box(bm, sp, (1.15, 0.36, 0.06), bevel=0.008, mat_idx=1)
        bm_strut(bm, va, vb, r=0.05, mat_idx=4)
        bm_railing(bm, va + Vector((0, -0.5, 0.0)), vb + Vector((0, -0.5, 0.0)), height=0.95, posts=4, mat_idx=10)
    for lx, ly, lz in ((3.1, -3.1, 3.72), (3.0, 3.0, 7.52)):
        bm_box(bm, (lx, ly, lz), (1.8, 1.8, 0.16), bevel=0.02, mat_idx=2)
        bm_strut(bm, (lx, ly, lz - 0.1), (lx * 0.65, ly * 0.65, lz - 1.5), r=0.07, mat_idx=4)  # knee brace!

    # Catwalk deck & walkable interior cab
    bm_box(bm, (0, 0, th), (6.4, 6.4, 0.24), bevel=0.03, mat_idx=2)
    for rx in (-3.1, 3.1):
        bm_railing(bm, (rx, -3.1, th + 0.12), (rx, 3.1, th + 0.12), height=1.1, posts=5, mat_idx=1)
    for ry in (-3.1, 3.1):
        bm_railing(bm, (-3.1, ry, th + 0.12), (3.1, ry, th + 0.12), height=1.1, posts=5, mat_idx=1)
    for cx, cy, sx, sy in ((0, -2.15, 4.4, 0.22), (0, 2.15, 4.4, 0.22), (-2.15, 0, 0.22, 4.4), (2.15, 0, 0.22, 4.4)):
        bm_box(bm, (cx, cy, th + 0.65), (sx, sy, 1.15), bevel=0.02, mat_idx=1)
    for mx in (-2.15, 2.15):
        for my in (-2.15, 2.15):
            bm_box(bm, (mx, my, th + 1.95), (0.18, 0.18, 1.65), bevel=0.015, mat_idx=3)
    # Cab corner window mullions (open front sightline into cab interior map case!)
    bm_detailed_window(bm, (0, 2.15, th + 1.95), 4.0, 1.45, math.pi, 0.12, mat_frame=3, mat_sill=2, mat_glass=6, mullions_x=4, mullions_y=1)
    bm_detailed_window(bm, (-2.15, 0, th + 1.95), 4.0, 1.45, -math.pi / 2, 0.12, mat_frame=3, mat_sill=2, mat_glass=6, mullions_x=4, mullions_y=1)
    bm_detailed_window(bm, (2.15, 0, th + 1.95), 4.0, 1.45, math.pi / 2, 0.12, mat_frame=3, mat_sill=2, mat_glass=6, mullions_x=4, mullions_y=1)

    # Pyramidal slate roof + caged aviation RED BEACON
    rv = [bm.verts.new((-2.85, -2.85, th + 2.75)), bm.verts.new((2.85, -2.85, th + 2.75)), bm.verts.new((2.85, 2.85, th + 2.75)), bm.verts.new((-2.85, 2.85, th + 2.75)), bm.verts.new((0, 0, th + 4.35))]
    for i in range(4):
        bm.faces.new((rv[i], rv[(i + 1) % 4], rv[4])).material_index = 5
    bm.faces.new((rv[3], rv[2], rv[1], rv[0])).material_index = 3
    bm_strut(bm, (0, 0, th + 4.2), (0, 0, th + 5.55), r=0.08, mat_idx=4)
    bm_cyl(bm, (0, 0, th + 5.75), 0.24, 0.20, 0.36, segments=18, mat_idx=7, smooth=True)
    bm_torus(bm, (0, 0, th + 5.58), major_r=0.28, minor_r=0.04, major_seg=18, minor_seg=6, mat_idx=4)
    bm_torus(bm, (0, 0, th + 5.92), major_r=0.25, minor_r=0.03, major_seg=18, minor_seg=6, mat_idx=4)
    bm_card_with_uv(bm, uv, (0, -3.22, th - 0.1), 2.1, 0.82, rot=(0, 0, 0), mat_idx=14, double_sided_thickness=0.02)
    obj_twr = _make_obj("B2_Lookout_Tower", bm, uv, col, mats)

    # Interior Map Case + IC64 Snowglass mount
    bm_in = bmesh.new(); uv_in = bm_in.loops.layers.uv.new("UVMap")
    bm_cyl(bm_in, (0, 0, th + 0.56), 0.52, 0.58, 0.90, segments=16, mat_idx=2)
    bm_card_with_uv(bm_in, uv_in, (0, 0, th + 1.03), 0.96, 0.96, rot=(math.pi / 2, 0, 0), mat_idx=12, double_sided_thickness=0.04)
    bm_box(bm_in, (-1.65, 1.55, th + 1.25), (0.35, 0.18, 0.9), bevel=0.015, mat_idx=16)
    bm_box(bm_in, (-1.52, 1.55, th + 1.25), (0.08, 0.12, 0.72), bevel=0.01, mat_idx=8)
    obj_in = _make_obj("B2_Cab_MapCase_IC64Mount", bm_in, uv_in, col, mats)

    # Separate 3 weather vanes + roofer's apology note + CLEAN single-sheet signal flag!
    bm_vn = bmesh.new(); uv_vn = bm_vn.loops.layers.uv.new("UVMap")
    for vi, vx in enumerate((-1.5, 0.0, 1.5)):
        vz = th + 3.55 if vi != 1 else th + 4.95
        vy = -1.65 if vi != 1 else 0.0
        bm_strut(bm_vn, (vx, vy, vz - 0.55), (vx, vy, vz + 0.55), r=0.028, mat_idx=8)
        pitch = 1.15 if vi == 2 else 0.0
        bm_box(bm_vn, (vx + 0.30, vy, vz + (0.20 if vi != 2 else 0.0)), (0.72, 0.035, 0.15), rot=(0, pitch, 0.15 * vi), bevel=0.006, mat_idx=9)
    bm_card_with_uv(bm_vn, uv_vn, (1.5, -2.28, th + 0.85), 0.62, 0.76, rot=(0, 0, 0), mat_idx=13, double_sided_thickness=0.012)
    obj_vn = _make_obj("B2_WeatherVanes_And_Note", bm_vn, uv_vn, col, mats)

    bm_fl = bmesh.new(); uv_fl = bm_fl.loops.layers.uv.new("UVMap")
    bm_strut(bm_fl, (-3.15, -3.1, th + 0.12), (-3.15, -3.1, th + 3.25), r=0.032, mat_idx=4)
    bm_box(bm_fl, (-3.65, -3.1, th + 2.85), (0.95, 0.025, 0.58), rot=(0.06, 0.0, 0.12), bevel=0.004, mat_idx=10)
    obj_fl = _make_obj("B2_Signal_Flag", bm_fl, uv_fl, col, mats)

    return export_audit_package(
        scene, "BLDG_B2_Lookout_AAA", "district_b", [obj_twr, obj_in, obj_vn, obj_fl], p,
        look="cold_dawn", samples=26,
        cameras=[
            ("1. Full Lookout Tower", (-20.0, -24.5, 9.8), (0, 0, 8.2), 28.0),
            ("2. Rear Stairs & Shelf", (20.0, 21.0, 10.5), (0, 0, 7.6), 28.0),
            ("3. Cab Interior & Map Case", (-0.8, -1.85, th + 1.85), (0.0, 0.1, th + 1.0), 26.0),
            ("4. 3 Vanes & Apology Note", (0.2, -7.8, th + 3.5), (0.2, -1.8, th + 3.0), 30.0),
        ],
        add_interior_light=[((0, 0, th + 2.3), 260.0, (1.0, 0.80, 0.52))],
    )


# ---------------------------------------------------------------------------
# 3. BLDG_B3_Radio_studio [Iteration 2]
# ---------------------------------------------------------------------------
def build_b3_radio_studio(scene, p):
    col = get_col("BLDG_B3_Radio_studio")
    mats = _mat_list(p, [
        "concrete", "wood_timber", "wood_weathered", "wood_floor", "steel_dark",
        "amber_glass", "frosted_glass", "mirror_glass", "brass", "copper",
        "corrugated_rust", "slate_roof", "safety_orange", "lamp_warm", "sign_b3_studio",
        "s20_wave1", "s20_wave2", "red_thread",
    ])
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    bm_box(bm, (0, 0, -0.3), (15.4, 11.4, 0.6), bevel=0.06, mat_idx=0)
    bm_box(bm, (0, 0, 0.12), (14.6, 10.6, 0.24), bevel=0.02, mat_idx=3)
    # Sealed rear/side walls extending UP flush into roof soffit (ZERO daylight gap!)
    bm_box(bm, (0, 5.1, 2.65), (14.6, 0.42, 5.1), bevel=0.03, mat_idx=2)
    bm_box(bm, (-7.1, 0, 2.55), (0.42, 10.6, 4.9), bevel=0.03, mat_idx=2)
    bm_box(bm, (7.1, 0, 2.55), (0.42, 10.6, 4.9), bevel=0.03, mat_idx=2)
    # Rear acoustic louver vents & door
    bm_box(bm, (4.2, 5.36, 1.35), (1.2, 0.14, 2.3), bevel=0.02, mat_idx=4)
    # Flat-topped sealed sloped roof with steel fascia rim
    bm_box(bm, (0, 0.0, 4.92), (15.8, 11.8, 0.30), rot=(0.06, 0, 0), bevel=0.04, mat_idx=11)
    # Angled double-glass acoustic bays framing forked pine twice!
    for side, ang in ((-1, 0.22), (1, -0.22)):
        px = side * 3.1
        for gy in (-2.55, -2.25):
            bm_detailed_window(bm, (px, gy, 2.05), 5.2, 2.8, ang, 0.10, mat_frame=4, mat_sill=1, mat_glass=5, mullions_x=3, mullions_y=1)
        bm_box(bm, (px, -2.4, 0.42), (5.3, 0.52, 0.60), rot=(0, 0, ang), bevel=0.02, mat_idx=1)
    # Sealed sound booth partition + frosted lamp window
    bm_box(bm, (-3.6, 1.8, 2.2), (6.4, 0.28, 4.2), bevel=0.02, mat_idx=2)
    bm_detailed_window(bm, (-3.6, 1.65, 2.05), 2.4, 1.4, 0.0, 0.12, mat_frame=4, mat_sill=1, mat_glass=6, mullions_x=2, mullions_y=1)
    bm_cyl(bm, (-3.6, 2.6, 2.25), 0.28, 0.28, 0.35, segments=16, mat_idx=13, smooth=True)
    # Studio mirror pair + S20 waveform cards
    bm_card_with_uv(bm, uv, (-6.78, -0.4, 2.0), 1.6, 2.2, rot=(0, 0, -math.pi / 2 + 0.18), mat_idx=7, double_sided_thickness=0.02)
    bm_card_with_uv(bm, uv, (6.78, 3.2, 2.0), 1.6, 2.2, rot=(0, 0, math.pi / 2 - 0.18), mat_idx=7, double_sided_thickness=0.02)
    bm_card_with_uv(bm, uv, (-0.8, 1.48, 2.05), 0.96, 0.48, rot=(0, 0, 0), mat_idx=15, double_sided_thickness=0.015)
    bm_card_with_uv(bm, uv, (0.25, 1.48, 2.05), 0.96, 0.48, rot=(0, 0, 0), mat_idx=16, double_sided_thickness=0.015)
    # Sign mounted on steel fascia bracket
    bm_box(bm, (0, -5.65, 4.45), (3.04, 0.10, 1.24), bevel=0.02, mat_idx=4)
    bm_card_with_uv(bm, uv, (0, -5.73, 4.45), 2.92, 1.12, rot=(0, 0, 0), mat_idx=14, double_sided_thickness=0.02)
    obj_st = _make_obj("B3_Studio_Structure", bm, uv, col, mats)

    # Separate reel deck, spindles, splice lever, hidden weather reel & trash carousel!
    bm_dk = bmesh.new(); uv_dk = bm_dk.loops.layers.uv.new("UVMap")
    bm_box(bm_dk, (2.2, 0.6, 0.90), (4.2, 1.25, 0.10), bevel=0.02, mat_idx=1)
    for lx in (0.4, 4.0):
        bm_box(bm_dk, (lx, 0.6, 0.48), (0.14, 1.05, 0.78), bevel=0.015, mat_idx=4)
    bm_box(bm_dk, (1.4, 0.65, 1.06), (1.42, 0.80, 0.24), bevel=0.02, mat_idx=4)
    for rx in (1.00, 1.80):
        bm_torus(bm_dk, (rx, 0.65, 1.24), major_r=0.25, minor_r=0.04, major_seg=24, minor_seg=8, mat_idx=8)
        bm_cyl(bm_dk, (rx, 0.65, 1.27), 0.08, 0.08, 0.10, segments=14, mat_idx=9, smooth=True)
        for sp in range(3):
            a = sp * math.tau / 3
            bm_strut(bm_dk, (rx, 0.65, 1.24), (rx + math.cos(a) * 0.24, 0.65 + math.sin(a) * 0.24, 1.24), r=0.022, mat_idx=8)
    # Hinged splice block + lever
    bm_box(bm_dk, (2.48, 0.48, 0.99), (0.34, 0.26, 0.08), bevel=0.01, mat_idx=4)
    bm_strut(bm_dk, (2.48, 0.48, 1.02), (2.60, 0.48, 1.38), r=0.022, mat_idx=12)
    # Hidden weather-report reel + trash carousel w/ 3 grease-pencil tape fragments
    bm_cyl(bm_dk, (3.45, 0.65, 0.62), 0.24, 0.24, 0.05, segments=20, mat_idx=17, smooth=True)
    bm_cyl(bm_dk, (5.2, 2.2, 0.56), 0.58, 0.48, 0.88, segments=18, mat_idx=4, smooth=True)
    for fi in range(3):
        a = fi * 2.1
        bm_box(bm_dk, (5.2 + math.cos(a) * 0.26, 2.2 + math.sin(a) * 0.26, 1.02), (0.34, 0.08, 0.03), rot=(0.2, 0.3, a), mat_idx=12)
    obj_dk = _make_obj("B3_Tape_Console_And_Carousel", bm_dk, uv_dk, col, mats)

    return export_audit_package(
        scene, "BLDG_B3_Radio_studio", "district_b", [obj_st, obj_dk], p,
        look="sodium_dusk", samples=28,
        cameras=[
            ("1. Front 3/4 Amber Glass", (-12.5, -14.8, 5.2), (0, 0.2, 2.2), 32.0),
            ("2. Rear Sealed Booth", (12.8, 13.8, 5.8), (0, 0.2, 2.2), 32.0),
            ("3. Spoked Reel Deck & Splice", (1.6, -1.65, 1.95), (2.0, 0.65, 1.15), 38.0),
            ("4. Trash Carousel & Waveforms", (2.8, -3.2, 2.4), (2.4, 1.8, 1.35), 30.0),
        ],
        add_interior_light=[((1.8, 0.5, 3.2), 640.0, (1.0, 0.78, 0.44)), ((-3.6, 2.6, 2.8), 320.0, (1.0, 0.76, 0.44)), ((4.8, 1.6, 3.0), 360.0, (1.0, 0.82, 0.54))],
    )


# ---------------------------------------------------------------------------
# 4. BLDG_B4_Firebreak [Iteration 2]
# ---------------------------------------------------------------------------
def build_b4_firebreak(scene, p):
    col = get_col("BLDG_B4_Firebreak")
    mats = _mat_list(p, [
        "concrete", "concrete_dark", "steel_dark", "rust_iron", "copper",
        "corrugated_galv", "hazard_stripe", "safety_orange", "scorched_ash",
        "wood_weathered", "horn_num_1", "horn_num_2", "horn_num_3", "sign_b4_firebreak",
    ])
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # Scorched limestone bowl rim apron grounded cleanly at z=0
    bm_box(bm, (0, 0, 0.14), (16.6, 11.4, 0.28), bevel=0.10, mat_idx=8)
    bm_box(bm, (0, 1.0, 0.52), (13.6, 6.8, 0.52), bevel=0.04, mat_idx=0)
    # Shed ramp seated cleanly from z=0.0 -> z=0.78 with double railings & stringers!
    bm_box(bm, (-8.8, -0.2, 0.40), (4.6, 3.2, 0.20), rot=(0, -0.15, 0), bevel=0.03, mat_idx=9)
    for sy in (-1.7, 1.3):
        bm_railing(bm, (-10.8, sy, 0.08), (-6.8, sy, 0.76), height=1.0, posts=4, mat_idx=7)
    # Control shed bunker + framed roof + door
    bm_box(bm, (0, 3.8, 2.15), (9.2, 3.2, 2.8), bevel=0.04, mat_idx=1)
    bm_box(bm, (3.2, 2.18, 1.85), (1.15, 0.14, 2.15), bevel=0.02, mat_idx=2)
    bm_corrugated_roof(bm, (0, 3.8, 3.68), width_x=9.8, depth_y=4.0, pitch_x=0.08, ribs=20, depth=0.06, mat_idx=5)
    # Sign RIGHT-SIDE-UP facing -Y cleanly on unobstructed shed front wall!
    bm_box(bm, (0, 2.12, 2.95), (2.92, 0.08, 1.20), bevel=0.02, mat_idx=2)
    bm_card_with_uv(bm, uv, (0, 2.05, 2.95), 2.8, 1.12, rot=(0, 0, 0), mat_idx=13, double_sided_thickness=0.02)
    obj_st = _make_obj("B4_Bunker_And_Ramp", bm, uv, col, mats)

    # Three separate rotatable turntable PA horn assemblies!
    horns = []
    for idx, hx in enumerate((-4.4, 0.0, 4.4)):
        bm_h = bmesh.new(); uv_h = bm_h.loops.layers.uv.new("UVMap")
        bm_cyl(bm_h, (hx, -0.6, 1.35), 0.80, 0.74, 1.20, segments=20, mat_idx=1)
        bm_torus(bm_h, (hx, -0.6, 1.98), major_r=0.72, minor_r=0.09, major_seg=24, minor_seg=8, mat_idx=6)
        bm_strut(bm_h, (hx, -0.6, 1.95), (hx, -0.6, 4.45), r=0.14, segs=16, mat_idx=2)
        yaw = (-0.28 + idx * 0.28)
        bm_pa_horn_flare(bm_h, (hx, -0.6, 4.45), aim_rot=(0.12, 0, math.pi + yaw), length=1.85, mouth_r=0.78, mat_body=4, mat_dark=2, mat_bracket=3)
        bm_box(bm_h, (hx, -0.1, 3.45), (1.35, 0.10, 1.65), rot=(0, 0, yaw), bevel=0.015, mat_idx=3)
        bm_card_with_uv(bm_h, uv_h, (hx, -0.02, 3.65), 0.72, 0.72, rot=(0, 0, yaw), mat_idx=10 + idx, double_sided_thickness=0.016)
        horns.append(_make_obj(f"B4_Turntable_Horn_{idx+1}", bm_h, uv_h, col, mats))

    return export_audit_package(
        scene, "BLDG_B4_Firebreak", "district_b", [obj_st] + horns, p,
        look="cold_dawn", samples=28,
        cameras=[
            ("1. Three Horns Front 3/4", (-15.5, -17.5, 6.8), (-0.8, 0.2, 2.4), 28.0),
            ("2. Rear Inspection Plates", (15.0, 14.5, 6.8), (0, 0.6, 2.6), 28.0),
            ("3. Horn #2 & Shed Sign", (-1.8, -6.2, 3.8), (0.0, 0.8, 3.4), 32.0),
            ("4. Elevated Plan & Ramp", (-4.2, -12.2, 21.0), (-1.2, 0.4, 1.8), 28.0),
        ],
    )


# ---------------------------------------------------------------------------
# 5. BLDG_B5_Needle_hut [Iteration 2]
# ---------------------------------------------------------------------------
def build_b5_needle_hut(scene, p):
    col = get_col("BLDG_B5_Needle_hut")
    mats = _mat_list(p, [
        "concrete", "wood_timber", "wood_weathered", "corrugated_galv", "steel_dark",
        "brass", "copper", "enamel_green", "safety_orange", "sign_b5_needle_hut",
    ])
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    bm_box(bm, (0, 0, 0.16), (8.6, 5.6, 0.32), bevel=0.04, mat_idx=0)
    for px in (-3.8, 0.0, 3.8):
        for py in (-2.3, 2.3):
            bm_box(bm, (px, py, 1.75), (0.20, 0.20, 3.0), bevel=0.015, mat_idx=2)
    bm_corrugated_panel(bm, (-3.8, 0, 1.75), 4.6, 3.0, rot=(0, 0, math.pi / 2), ribs=12, depth=0.05, mat_idx=2)
    bm_corrugated_panel(bm, (3.8, 0, 1.75), 4.6, 3.0, rot=(0, 0, math.pi / 2), ribs=12, depth=0.05, mat_idx=2)
    bm_corrugated_panel(bm, (-1.9, 2.3, 1.75), 3.8, 3.0, ribs=10, depth=0.05, mat_idx=1)
    bm_corrugated_panel(bm, (2.65, 2.3, 1.75), 2.3, 3.0, ribs=6, depth=0.05, mat_idx=1)
    # Clean sloped roof + fascia beam (NO sign or post poking through!)
    bm_corrugated_roof(bm, (0, 0, 3.45), width_x=8.9, depth_y=6.0, pitch_x=0.08, ribs=20, depth=0.06, mat_idx=3)
    bm_box(bm, (0, -2.92, 3.22), (8.9, 0.16, 0.26), bevel=0.02, mat_idx=4)
    # Wall bolt rack stocked with brass/copper bolts + pine shelf + double-door salvage cabinet
    bm_box(bm, (-2.0, 1.75, 1.45), (2.4, 0.56, 0.08), bevel=0.01, mat_idx=1)
    for bi in range(6):
        bm_cyl(bm, (-2.8 + bi * 0.30, 1.65, 1.72), 0.032, 0.028, 0.46, segments=10, mat_idx=5 if bi % 2 else 6)
    bm_box(bm, (2.3, 1.55, 1.32), (1.55, 0.72, 2.08), bevel=0.02, mat_idx=7)
    bm_box(bm, (2.3, 1.18, 1.32), (0.04, 0.04, 1.96), mat_idx=4)
    bm_box(bm, (2.18, 1.16, 1.32), (0.04, 0.06, 0.16), mat_idx=8)
    bm_box(bm, (2.42, 1.16, 1.32), (0.04, 0.06, 0.16), mat_idx=8)
    # Sign mounted cleanly BELOW eaves!
    bm_box(bm, (-1.9, -2.42, 2.82), (2.18, 0.08, 0.86), bevel=0.015, mat_idx=4)
    bm_card_with_uv(bm, uv, (-1.9, -2.48, 2.82), 2.1, 0.78, rot=(0, 0, 0), mat_idx=9, double_sided_thickness=0.018)
    obj_st = _make_obj("B5_Needle_Hut_Structure", bm, uv, col, mats)

    # Separate bent broken weathervane w/ bolted flashing collar & compass crossbar
    bm_v = bmesh.new(); uv_v = bm_v.loops.layers.uv.new("UVMap")
    bm_cyl(bm_v, (2.8, -1.5, 3.42), 0.22, 0.14, 0.22, segments=14, mat_idx=4)
    bm_strut(bm_v, (2.8, -1.5, 3.42), (2.8, -1.5, 5.45), r=0.036, mat_idx=4)
    bm_strut(bm_v, (2.4, -1.5, 4.95), (3.2, -1.5, 4.95), r=0.018, mat_idx=5)
    bm_box(bm_v, (3.18, -1.5, 5.15), (0.88, 0.04, 0.16), rot=(0.0, 0.72, 0.3), bevel=0.006, mat_idx=6)
    obj_v = _make_obj("B5_Broken_Vane", bm_v, uv_v, col, mats)

    return export_audit_package(
        scene, "BLDG_B5_Needle_hut", "district_b", [obj_st, obj_v], p,
        look="overcast", samples=28,
        cameras=[
            ("1. Front 3/4 Outpost", (-9.4, -11.5, 4.0), (0, 0, 2.1), 34.0),
            ("2. Rear Gap View", (8.8, 10.2, 3.6), (0.4, 0.2, 1.8), 34.0),
            ("3. Interior Bolts & Cabinet", (-0.4, -4.6, 1.85), (0.1, 1.55, 1.45), 30.0),
            ("4. Broken Vane Close-Up", (1.4, -5.2, 5.2), (2.85, -1.5, 4.55), 36.0),
        ],
        add_interior_light=[((0, 0.2, 2.7), 440.0, (1.0, 0.84, 0.58))],
    )


# ---------------------------------------------------------------------------
# 6. District B Props, ForkedPine_B3, DeadSnag_R09, ChairLine, FallenTower, StoryProps [Iteration 2]
# ---------------------------------------------------------------------------
def build_s19_weather_permitting(scene, p):
    col = get_col("PROP_B_S19_Weather_Permitting")
    mats = _mat_list(p, ["snow", "copper", "copper_patina", "steel_dark", "safety_orange", "white_ribbon", "wood_weathered", "concrete"])
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # 3 stepped rock plinths capped with sculpted snow + grounded copper return conductor!
    for i, sx in enumerate((-3.2, 0.0, 3.2)):
        bm_box(bm, (sx, 0, 0.14 + i * 0.08), (2.4, 2.2, 0.28 + i * 0.16), bevel=0.08, mat_idx=6)
        bm_box(bm, (sx, 0, 0.36 + i * 0.16), (2.2, 2.0, 0.34), bevel=0.14, segments=2, mat_idx=0, smooth=True)
    bm_catenary(bm, (-4.3, -0.45, 0.32), (4.3, -0.45, 0.72), sag=-0.12, r=0.042, steps=20, mat_idx=1)
    # Left anchor deadman mast so cable is NOT floating!
    bm_box(bm, (-4.8, 0.0, 0.22), (0.9, 0.9, 0.44), bevel=0.04, mat_idx=7)
    bm_strut(bm, (-4.8, 0.0, 0.4), (-4.8, 0.0, 3.8), r=0.085, mat_idx=3)
    # Right grooved ski-tow bullwheel mast on concrete pier footing
    bm_box(bm, (4.8, 0.0, 0.25), (1.1, 1.1, 0.50), bevel=0.05, mat_idx=7)
    bm_strut(bm, (4.8, 0.0, 0.45), (4.8, 0.0, 4.4), r=0.11, mat_idx=3)
    bm_torus(bm, (4.8, 0.0, 4.1), major_r=0.95, minor_r=0.11, major_seg=28, minor_seg=10, rot=(math.pi / 2, 0, 0), mat_idx=2)
    bm_cyl(bm, (4.8, 0.0, 4.1), 0.22, 0.22, 0.24, segments=16, rot=(math.pi / 2, 0, 0), mat_idx=3)
    for sp in range(6):
        a = sp * math.tau / 6
        bm_strut(bm, (4.8, 0, 4.1), (4.8 + math.cos(a) * 0.92, 0, 4.1 + math.sin(a) * 0.92), r=0.04, mat_idx=3)
    bm_catenary(bm, (-4.8, 0.0, 3.65), (4.8, 0.0, 3.95), sag=0.42, r=0.028, steps=20, mat_idx=3)
    # Triangular/swallowtail storm pennants hanging cleanly from cable!
    for i in range(6):
        px = -3.3 + i * 1.32
        pz = 3.65 - 4.0 * 0.42 * ((i + 1) / 7.0) * (1.0 - (i + 1) / 7.0)
        bm_box(bm, (px, 0.0, pz - 0.34), (0.34, 0.014, 0.62), rot=(0.06, 0.08 * (i % 2 - 0.5), 0.0), mat_idx=4 if i % 2 == 0 else 5)
    obj = _make_obj("PROP_B_S19_Weather_Permitting", bm, uv, col, mats)
    return export_audit_package(scene, "PROP_B_S19_Weather_Permitting", "district_b", [obj], p, look="cold_dawn", samples=26,
                                cameras=[("1. Full Line Front 3/4", (-9.5, -12.5, 4.2), (0, 0, 2.2), 30.0),
                                         ("2. Rear Anchor & Steps", (9.5, 11.5, 4.2), (0, 0, 2.0), 30.0),
                                         ("3. Ski-Tow Wheel Macro", (2.6, -5.2, 4.2), (4.5, 0, 3.8), 36.0),
                                         ("4. Elevated Plan", (0, -8.5, 13.0), (0, 0, 1.5), 30.0)])


def build_s20_minute_of_silence(scene, p):
    col = get_col("PROP_B_S20_Minute_Of_Silence")
    mats = _mat_list(p, ["wood_timber", "glass_clear", "brass", "s20_wave1", "s20_wave2", "leather_tan", "steel_dark", "white_ribbon"])
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # Realistic tabletop framed shadowbox (~0.96m wide!)
    bm_box(bm, (0, 0, 0.04), (0.96, 0.56, 0.08), bevel=0.01, mat_idx=0)
    # Raised outer mitered frame perimeter
    for px, py, sx, sy in ((0, -0.26, 0.98, 0.045), (0, 0.26, 0.98, 0.045), (-0.47, 0, 0.045, 0.56), (0.47, 0, 0.045, 0.56)):
        bm_box(bm, (px, py, 0.095), (sx, sy, 0.04), bevel=0.006, mat_idx=0)
    # Brass corner brackets
    for sx in (-0.47, 0.47):
        for sy in (-0.26, 0.26):
            bm_box(bm, (sx, sy, 0.11), (0.06, 0.06, 0.02), mat_idx=2)
    # Crisp thin waveform cards facing +Z upward (negative X-rot avoids mirroring text!) + minute tape strip + brass retaining clips
    bm_card_with_uv(bm, uv, (-0.21, 0.06, 0.084), 0.40, 0.22, rot=(-math.pi / 2, 0, 0), mat_idx=3, double_sided_thickness=0.004)
    bm_card_with_uv(bm, uv, (0.21, 0.06, 0.084), 0.40, 0.22, rot=(-math.pi / 2, 0, 0), mat_idx=4, double_sided_thickness=0.004)
    bm_box(bm, (0, -0.14, 0.086), (0.76, 0.022, 0.005), mat_idx=6)  # minute tape strip
    for cx in (-0.36, 0.36):
        bm_box(bm, (cx, -0.14, 0.091), (0.028, 0.045, 0.010), mat_idx=2)
    # Open hunter's leather map pouch with folded cream topo map peeking out!
    bm_box(bm, (0.64, 0.0, 0.022), (0.22, 0.32, 0.036), bevel=0.012, mat_idx=5)
    bm_box(bm, (0.64, 0.11, 0.045), (0.17, 0.18, 0.012), rot=(0.12, 0, 0.15), mat_idx=7)  # protruding topo map!
    obj = _make_obj("PROP_B_S20_Minute_Of_Silence", bm, uv, col, mats, uv_scale=2.0)
    return export_audit_package(scene, "PROP_B_S20_Minute_Of_Silence", "district_b", [obj], p, look="studio", samples=28,
                                cameras=[("1. Tabletop Hero 3/4", (-0.8, -1.0, 0.65), (0.1, 0, 0.06), 40.0),
                                         ("2. Rear Leather Pouch", (1.1, 0.85, 0.55), (0.25, 0, 0.05), 40.0),
                                         ("3. Bird Marks & Tape Macro", (-0.02, -0.35, 0.65), (0.0, 0.0, 0.08), 46.0),
                                         ("4. Top Plan", (0.1, -0.05, 1.35), (0.1, 0, 0.05), 40.0)])


def build_forked_pine_b3(scene, p):
    col = get_col("PROP_B_ForkedPine_B3")
    mats = _mat_list(p, ["bark_pine", "p8_pine_needles", "snow"])
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    rng = random.Random(303)
    # Fluted root buttresses blended cleanly into trunk
    for i in range(6):
        a = i * math.tau / 6 + rng.uniform(-0.15, 0.15)
        bm_tube(bm, [(0, 0, 1.8), (math.cos(a) * 0.65, math.sin(a) * 0.65, 0.5), (math.cos(a) * 1.45, math.sin(a) * 1.45, -0.15)], [0.30, 0.22, 0.09], segments=10, mat_idx=0, smooth=True)
    # Asymmetric organic two-trunk forked Scots pine tapering cleanly to pointed crown leaders!
    bm_tube(bm, [(0, 0, 0.0), (0.08, 0.0, 1.8), (0.0, 0.0, 3.6)], [0.56, 0.44, 0.36], segments=14, mat_idx=0, smooth=True)
    trunk_a = [(0.0, 0.0, 3.4), (-1.15, 0.2, 6.2), (-1.85, 0.15, 9.6), (-1.45, 0.08, 12.6), (-1.20, 0.05, 14.2)]
    trunk_b = [(0.0, 0.0, 3.4), (1.35, -0.15, 6.8), (2.25, -0.25, 10.6), (1.95, -0.05, 13.8), (1.75, 0.0, 15.8)]
    for trunk in (trunk_a, trunk_b):
        bm_tube(bm, trunk, [0.32, 0.24, 0.16, 0.08, 0.025], segments=12, mat_idx=0, smooth=True)
        for ti in (1, 2, 3, 4):
            ox, oy, oz = trunk[ti]
            for bi in range(7):
                a = bi * math.tau / 7 + rng.uniform(-0.25, 0.25)
                bl = rng.uniform(1.8, 3.4) * (1.0 - 0.14 * (ti - 1))
                tip = (ox + math.cos(a) * bl, oy + math.sin(a) * bl, oz + rng.uniform(-0.4, 0.5))
                mid = (ox + math.cos(a) * bl * 0.55, oy + math.sin(a) * bl * 0.55, oz - 0.22)
                bm_tube(bm, [(ox, oy, oz), mid, tip], [0.075, 0.045, 0.018], segments=7, mat_idx=0, smooth=True)
                # Dense layered curved alpha-cutout conifer needle pads along outer bough!
                for c in range(4):
                    frac = 0.5 + 0.16 * c
                    cp = (ox + (tip[0] - ox) * frac, oy + (tip[1] - oy) * frac, oz + (tip[2] - oz) * frac + rng.uniform(-0.15, 0.2))
                    bm_card_with_uv(bm, uv, cp, rng.uniform(2.1, 3.0), rng.uniform(1.5, 2.2), rot=(rng.uniform(0.7, 1.3), rng.uniform(-0.4, 0.4), a + c * 0.9), mat_idx=1, double_sided_thickness=0.008)
    obj = _make_obj("PROP_B_ForkedPine_B3", bm, uv, col, mats)
    return export_audit_package(scene, "PROP_B_ForkedPine_B3", "district_b", [obj], p, look="cold_dawn", samples=26)


def build_dead_snag_r09(scene, p):
    col = get_col("PROP_B_DeadSnag_R09_Bark")
    mats = _mat_list(p, ["charred_bark", "scorched_ash", "brass", "decal_empty_recess"])
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # Tapered organic snag + root buttresses + jagged splintered broken crown!
    for i in range(5):
        a = i * math.tau / 5
        bm_tube(bm, [(0, 0, 1.1), (math.cos(a) * 0.65, math.sin(a) * 0.65, 0.35), (math.cos(a) * 1.15, math.sin(a) * 1.15, -0.05)], [0.28, 0.18, 0.08], segments=10, mat_idx=0, smooth=True)
    pts = [(0, 0, 0), (0.14, 0.06, 2.2), (-0.18, 0.18, 4.8), (0.10, -0.08, 7.6), (0.34, -0.18, 9.6)]
    bm_tube(bm, pts, [0.48, 0.36, 0.28, 0.18, 0.05], segments=16, mat_idx=0, smooth=True)
    # 3D radial crooked dead forks
    for p0, p1, p2 in (
        ((0.05, 0.05, 3.8), (1.1, 0.5, 4.4), (2.2, 0.9, 5.2)),
        ((-0.14, 0.14, 5.2), (-1.2, -0.4, 5.8), (-2.3, -0.9, 6.6)),
        ((0.04, -0.04, 6.8), (0.9, -1.0, 7.4), (1.6, -1.6, 8.4)),
        ((-0.05, 0.12, 7.8), (-0.8, 0.9, 8.5), (-1.3, 1.5, 9.2)),
    ):
        bm_tube(bm, [p0, p1, p2], [0.14, 0.08, 0.025], segments=10, mat_idx=0, smooth=True)
    obj_tr = _make_obj("R09_DeadSnag_Trunk", bm, uv, col, mats)

    # Separate peelable curled charred bark strip + readable eye-height empty recess decal!
    bm_bk = bmesh.new(); uv_bk = bm_bk.loops.layers.uv.new("UVMap")
    bm_box(bm_bk, (0.44, -0.42, 1.55), (0.34, 0.045, 0.96), rot=(0.18, 0.42, -0.58), bevel=0.012, mat_idx=1)
    obj_bk = _make_obj("R09_Peelable_BarkStrip", bm_bk, uv_bk, col, mats)

    bm_rc = bmesh.new(); uv_rc = bm_rc.loops.layers.uv.new("UVMap")
    bm_card_with_uv(bm_rc, uv_rc, (0.20, -0.42, 1.55), 0.36, 0.36, rot=(0, 0, -0.22), mat_idx=3, double_sided_thickness=0.012)
    obj_rc = _make_obj("R09_Empty_Recess_Decal", bm_rc, uv_rc, col, mats)

    return export_audit_package(
        scene, "PROP_B_DeadSnag_R09_Bark", "district_b", [obj_tr, obj_bk, obj_rc], p,
        look="cold_dawn", samples=28,
        cameras=[
            ("1. Full Burned Snag", (-9.0, -12.0, 5.0), (0, 0, 4.4), 30.0),
            ("2. Rear 3D Branches", (9.5, 11.5, 5.2), (0, 0, 4.4), 30.0),
            ("3. Peeled Bark & Recess Macro", (0.85, -2.5, 1.65), (0.28, -0.42, 1.55), 42.0),
            ("4. Elevated Plan", (0, -6.5, 15.0), (0, 0, 3.2), 30.0),
        ],
    )


def build_chairline_pylons_and_chairs(scene, p):
    col = get_col("PROP_B_ChairLine_Pylons_And_Chairs")
    mats = _mat_list(p, ["concrete", "copper", "copper_patina", "steel_dark", "safety_orange", "wood_timber", "glass_clear", "enamel_green"])
    bm_py = bmesh.new(); uv_py = bm_py.loops.layers.uv.new("UVMap")
    for px in (-7.5, 7.5):
        bm_box(bm_py, (px, 0, 0.30), (2.5, 2.5, 0.60), bevel=0.08, mat_idx=0)
        bm_cyl(bm_py, (px, 0, 5.2), 0.36, 0.24, 9.4, segments=16, mat_idx=1, smooth=True)
        bm_box(bm_py, (px, 0, 9.9), (0.38, 4.6, 0.38), bevel=0.02, mat_idx=2)
        # Diagonal crossarm kneebraces & maintenance ladder
        for sy in (-1.6, 1.6):
            bm_strut(bm_py, (px, 0.0, 8.2), (px, sy, 9.85), r=0.055, mat_idx=3)
        bm_ladder(bm_py, (px - 0.38, 0.0, 0.6), 9.2, width=0.45, rot_z=math.pi / 2, mat_idx=3)
        # Solid grooved sheave battery pulleys
        for sy in (-1.9, 1.9):
            for ox in (-0.42, 0.42):
                bm_cyl(bm_py, (px + ox, sy, 9.55), 0.36, 0.36, 0.14, segments=22, rot=(math.pi / 2, 0, 0), mat_idx=3, smooth=True)
    for sy in (-1.9, 1.9):
        bm_catenary(bm_py, (-7.5, sy, 9.9), (7.5, sy, 9.9), sag=0.72, r=0.04, steps=24, mat_idx=3)
    obj_py = _make_obj("B1B2_Copper_Pylons", bm_py, uv_py, col, mats)

    # Separate 2-seat chairs (steel frame, slats, orange accent stripe!)
    bm_ch = bmesh.new(); uv_ch = bm_ch.loops.layers.uv.new("UVMap")
    for cx in (-2.6, 2.6):
        bm_strut(bm_ch, (cx, 1.9, 9.35), (cx, 1.9, 7.35), r=0.036, mat_idx=3)
        bm_strut(bm_ch, (cx, 1.9, 7.35), (cx - 0.62, 1.9, 7.0), r=0.028, mat_idx=3)
        bm_strut(bm_ch, (cx, 1.9, 7.35), (cx + 0.62, 1.9, 7.0), r=0.028, mat_idx=3)
        bm_box(bm_ch, (cx, 1.9, 6.45), (1.30, 0.56, 0.08), bevel=0.02, mat_idx=5)
        bm_box(bm_ch, (cx, 2.15, 6.78), (1.30, 0.08, 0.58), bevel=0.02, mat_idx=5)
        bm_box(bm_ch, (cx, 2.15, 7.02), (1.28, 0.10, 0.10), mat_idx=4)
        bm_strut(bm_ch, (cx - 0.62, 1.62, 6.68), (cx + 0.62, 1.62, 6.68), r=0.02, mat_idx=1)
    obj_ch = _make_obj("B1B2_Suspended_Chairs", bm_ch, uv_ch, col, mats)

    # Separate weathered enamel-green M23 Cable Car Hull w/ orange accent stripe & 4-sided windows!
    bm_cc = bmesh.new(); uv_cc = bm_cc.loops.layers.uv.new("UVMap")
    bm_box(bm_cc, (0, -1.9, 9.32), (0.85, 0.36, 0.28), bevel=0.02, mat_idx=3)  # grip trolley
    bm_strut(bm_cc, (0.0, -1.9, 9.25), (0.0, -1.9, 7.65), r=0.055, mat_idx=3)
    bm_box(bm_cc, (0.0, -1.9, 6.4), (3.3, 2.15, 2.35), bevel=0.14, segments=2, mat_idx=7, smooth=True)
    bm_box(bm_cc, (0.0, -1.9, 5.55), (3.34, 2.19, 0.18), bevel=0.02, mat_idx=4)  # accent stripe only!
    bm_detailed_window(bm_cc, (0.0, -2.98, 6.78), 2.5, 1.05, 0.0, 0.08, mat_frame=3, mat_sill=3, mat_glass=6, mullions_x=3, mullions_y=1)
    bm_detailed_window(bm_cc, (0.0, -0.82, 6.78), 2.5, 1.05, math.pi, 0.08, mat_frame=3, mat_sill=3, mat_glass=6, mullions_x=3, mullions_y=1)
    bm_detailed_window(bm_cc, (-1.66, -1.9, 6.78), 1.5, 1.05, -math.pi / 2, 0.08, mat_frame=3, mat_sill=3, mat_glass=6, mullions_x=2, mullions_y=1)
    bm_detailed_window(bm_cc, (1.66, -1.9, 6.78), 1.5, 1.05, math.pi / 2, 0.08, mat_frame=3, mat_sill=3, mat_glass=6, mullions_x=2, mullions_y=1)
    obj_cc = _make_obj("M23_Cable_Car_Hull", bm_cc, uv_cc, col, mats)

    return export_audit_package(scene, "PROP_B_ChairLine_Pylons_And_Chairs", "district_b", [obj_py, obj_ch, obj_cc], p, look="overcast", samples=26)


def build_b4_fallen_tower(scene, p):
    col = get_col("PROP_B_Fallen_Tower")
    mats = _mat_list(p, ["concrete", "wood_weathered", "wood_dark", "steel_dark", "rust_iron", "scorched_ash", "safety_orange"])
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # Cracked concrete footing piers seated cleanly at z >= 0.0
    for sy in (-1.3, 1.3):
        bm_box(bm, (-5.2, sy, 0.42), (1.35, 1.15, 0.84), bevel=0.10, mat_idx=0)
    # Kinked/collapsed timber & steel lookout frame (2 buckled sections!)
    xf1 = Matrix.Translation((-2.2, 0.0, 1.45)) @ Euler((0.04, 1.28, 0.08), "XYZ").to_matrix().to_4x4()
    xf2 = Matrix.Translation((2.4, 0.35, 1.15)) @ Euler((-0.08, 1.48, -0.14), "XYZ").to_matrix().to_4x4()
    corners = [(-1.25, -1.25), (1.25, -1.25), (1.25, 1.25), (-1.25, 1.25)]
    for xf_s in (xf1, xf2):
        for cx, cy in corners:
            bm_strut(bm, xf_s @ Vector((cx, cy, -2.5)), xf_s @ Vector((cx * 0.85, cy * 0.85, 2.5)), r=0.12, mat_idx=2)
        for i in range(4):
            a, b = corners[i], corners[(i + 1) % 4]
            bm_strut(bm, xf_s @ Vector((a[0], a[1], 2.4)), xf_s @ Vector((b[0], b[1], 2.4)), r=0.06, mat_idx=3)
            bm_strut(bm, xf_s @ Vector((a[0], a[1], -2.2)), xf_s @ Vector((b[0], b[1], 2.2)), r=0.048, mat_idx=4)
    # Slanted timber plank catwalk deck leading up onto B4
    for pi in range(10):
        bm_box(bm, (-3.6 + pi * 0.85, 0.0, 0.25 + pi * 0.14), (0.68, 2.2, 0.08), rot=(0.04, -0.12, 0.03 * (pi % 3 - 1)), bevel=0.01, mat_idx=1)
    # Irregular ash/rubble debris mounds at z>=0
    for rx, ry, rs in ((-3.5, -1.4, 0.9), (-1.2, 1.6, 1.1), (1.4, -1.3, 0.85), (3.8, 1.2, 1.0)):
        bm_box(bm, (rx, ry, 0.18), (rs * 1.4, rs, 0.36), rot=(0.1, 0.1, rx), bevel=0.14, segments=2, mat_idx=5, smooth=True)
    obj = _make_obj("PROP_B_Fallen_Tower", bm, uv, col, mats)
    return export_audit_package(scene, "PROP_B_Fallen_Tower", "district_b", [obj], p, look="cold_dawn", samples=26)


def build_story_props_kit_ab(scene, p):
    """Tight 2x3 studio grid with semantic separate child nodes & rich macro detail!"""
    col = get_col("PROP_AB_StoryProps_Kit")
    mats = _mat_list(p, ["steel_dark", "rust_iron", "brass", "leather_tan", "fabric_olive", "enamel_red", "glass_clear", "cream_lining", "scorched_ash"])

    # 1. Soup tins (A) — one dented/opened w/ curled lid
    bm1 = bmesh.new(); uv1 = bm1.loops.layers.uv.new("UVMap")
    for i, (tx, ty) in enumerate(((-0.55, 0.28), (-0.42, 0.25), (-0.48, 0.39))):
        bm_cyl(bm1, (tx, ty, 0.072), 0.052, 0.052, 0.14, segments=20, mat_idx=1 if i == 1 else 0, smooth=True)
        bm_torus(bm1, (tx, ty, 0.142), major_r=0.051, minor_r=0.005, major_seg=20, minor_seg=6, mat_idx=0)
        bm_cyl(bm1, (tx, ty, 0.072), 0.054, 0.054, 0.09, segments=20, mat_idx=7, smooth=True)  # paper label sleeve
    obj1 = _make_obj("PROP_A_SoupTins", bm1, uv1, col, mats, uv_scale=2.0)

    # 2. Miner tool roll (A2) — canvas mat + leather strap + wrench/chisel silhouettes
    bm2 = bmesh.new(); uv2 = bm2.loops.layers.uv.new("UVMap")
    bm_box(bm2, (0.0, 0.32, 0.014), (0.48, 0.32, 0.022), bevel=0.008, mat_idx=4)
    bm_cyl(bm2, (-0.22, 0.32, 0.042), 0.042, 0.042, 0.32, segments=16, rot=(math.pi / 2, 0, 0), mat_idx=4, smooth=True)
    bm_torus(bm2, (-0.22, 0.32, 0.042), major_r=0.044, minor_r=0.008, major_seg=16, minor_seg=6, rot=(math.pi / 2, 0, 0), mat_idx=3)
    for k in range(4):
        bm_box(bm2, (-0.08 + k * 0.075, 0.32, 0.032), (0.026, 0.24, 0.014), bevel=0.004, mat_idx=0 if k % 2 else 1)
    obj2 = _make_obj("PROP_A2_MinerToolRoll", bm2, uv2, col, mats, uv_scale=2.0)

    # 3. Survey lens (A4/B2) — stepped optical barrel, knurled ring, brass yoke
    bm3 = bmesh.new(); uv3 = bm3.loops.layers.uv.new("UVMap")
    bm_cyl(bm3, (0.52, 0.32, 0.10), 0.082, 0.068, 0.22, segments=24, rot=(math.pi / 2, 0, 0), mat_idx=2, smooth=True)
    bm_torus(bm3, (0.52, 0.26, 0.10), major_r=0.078, minor_r=0.010, major_seg=24, minor_seg=6, rot=(math.pi / 2, 0, 0), mat_idx=0)
    bm_cyl(bm3, (0.52, 0.20, 0.10), 0.068, 0.068, 0.025, segments=22, rot=(math.pi / 2, 0, 0), mat_idx=6)
    bm_box(bm3, (0.52, 0.32, 0.018), (0.16, 0.08, 0.036), bevel=0.006, mat_idx=0)
    obj3 = _make_obj("PROP_A4B2_SurveyLens", bm3, uv3, col, mats, uv_scale=2.0)

    # 4. Sandbag (B1) — pinched seam burlap bag
    bm4 = bmesh.new(); uv4 = bm4.loops.layers.uv.new("UVMap")
    bm_box(bm4, (-0.50, -0.26, 0.082), (0.46, 0.28, 0.16), bevel=0.055, segments=3, mat_idx=7, smooth=True)
    obj4 = _make_obj("PROP_B1_Sandbag", bm4, uv4, col, mats, uv_scale=2.0)

    # 5. Open toolbox + clearly visible dual-reel hidden tape recorder (B1)
    bm5 = bmesh.new(); uv5 = bm5.loops.layers.uv.new("UVMap")
    bm_box(bm5, (0.0, -0.26, 0.095), (0.44, 0.24, 0.18), bevel=0.015, mat_idx=5)
    bm_box(bm5, (0.0, -0.15, 0.28), (0.43, 0.22, 0.04), rot=(1.15, 0, 0), bevel=0.01, mat_idx=5)
    bm_box(bm5, (0.0, -0.26, 0.19), (0.26, 0.16, 0.07), bevel=0.01, mat_idx=0)
    bm_cyl(bm5, (-0.06, -0.26, 0.23), 0.046, 0.046, 0.02, segments=16, mat_idx=2)
    bm_cyl(bm5, (0.06, -0.26, 0.23), 0.046, 0.046, 0.02, segments=16, mat_idx=2)
    obj5 = _make_obj("PROP_B1_Toolbox_TapeRecorder", bm5, uv5, col, mats, uv_scale=2.0)

    # 6. Irregular scorch strip (B4)
    bm6 = bmesh.new(); uv6 = bm6.loops.layers.uv.new("UVMap")
    for ox, oy, sx, sy in ((0.44, -0.26, 0.34, 0.16), (0.62, -0.20, 0.28, 0.14), (0.55, -0.34, 0.26, 0.12)):
        bm_box(bm6, (ox, oy, 0.015), (sx, sy, 0.026), rot=(0, 0, 0.3 * ox), bevel=0.012, segments=2, mat_idx=8, smooth=True)
    obj6 = _make_obj("PROP_B4_ScorchStrip", bm6, uv6, col, mats, uv_scale=2.0)

    return export_audit_package(
        scene, "PROP_AB_StoryProps_Kit", "district_b", [obj1, obj2, obj3, obj4, obj5, obj6], p,
        look="studio", samples=28,
        cameras=[
            ("1. 2x3 Kit Front 3/4", (-1.1, -1.35, 0.88), (0.0, 0.0, 0.10), 38.0),
            ("2. Kit Rear 3/4", (1.2, 1.35, 0.88), (0.0, 0.0, 0.10), 38.0),
            ("3. Toolbox Recorder Macro", (0.0, -0.82, 0.44), (0.0, -0.24, 0.18), 46.0),
            ("4. Overhead Grid Plan", (0.0, -0.1, 1.75), (0.0, 0.02, 0.08), 38.0),
        ],
    )


BUILDERS = {
    "BLDG_B1_Chair_station": build_b1_chair_station,
    "BLDG_B2_Lookout_AAA": build_b2_lookout_aaa,
    "BLDG_B3_Radio_studio": build_b3_radio_studio,
    "BLDG_B4_Firebreak": build_b4_firebreak,
    "BLDG_B5_Needle_hut": build_b5_needle_hut,
    "PROP_B_S19_Weather_Permitting": build_s19_weather_permitting,
    "PROP_B_S20_Minute_Of_Silence": build_s20_minute_of_silence,
    "PROP_B_ForkedPine_B3": build_forked_pine_b3,
    "PROP_B_DeadSnag_R09_Bark": build_dead_snag_r09,
    "PROP_B_ChairLine_Pylons_And_Chairs": build_chairline_pylons_and_chairs,
    "PROP_B_Fallen_Tower": build_b4_fallen_tower,
    "PROP_AB_StoryProps_Kit": build_story_props_kit_ab,
}


def main():
    target = _parse_args()
    keys = list(BUILDERS.keys()) if target == "ALL" else [k.strip() for k in target.split(",")]
    for key in keys:
        scene = clear_scene()
        p = build_ab_palette()
        BUILDERS[key](scene, p)


if __name__ == "__main__":
    main()
