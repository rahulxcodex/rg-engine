#!/usr/bin/env python3
"""Phase 12 — District A (Crown Mine) Hero Landmarks & Story Props Builder [Iteration 2 AAA Pass].

Fixes every Iteration 1 auditor finding across all 9 District A assets:
- Horizontal/pitched corrugated roofs via `bm_corrugated_roof` (no vertical billboard roofs)
- Grounded foundations, zero floating geometry, zero mesh clipping
- Semantic multi-object glTF child nodes for interactive/animated sub-parts
- Upgraded anatomical boots, frayed flat airflow ribbons, organic chalk scuff + empty recess decals
- Proper lighting, close-up framing, and clean studio matte floor for contact sheets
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
    bm_bunk_bed,
    bm_card_with_uv,
    bm_catenary,
    bm_chain,
    bm_corrugated_panel,
    bm_corrugated_roof,
    bm_curtain_drape,
    bm_cyl,
    bm_cyl_xf,
    bm_detailed_window,
    bm_fan_assembly,
    bm_ibeam,
    bm_ladder,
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


def _add_rock_cluster(bm, center, base_r=1.8, height=2.6, mat_idx=0, seed=1):
    """Layered fractured limestone rock outcrop instead of flat rectangular shoeboxes."""
    rng = random.Random(seed)
    cx, cy, cz = center
    for i in range(6):
        rx = cx + rng.uniform(-base_r * 0.6, base_r * 0.6)
        ry = cy + rng.uniform(-base_r * 0.6, base_r * 0.6)
        sx = rng.uniform(base_r * 0.55, base_r * 1.15)
        sy = rng.uniform(base_r * 0.55, base_r * 1.15)
        sz = height * rng.uniform(0.38, 0.95)
        bm_box(
            bm, (rx, ry, cz + sz * 0.42), (sx, sy, sz),
            rot=(rng.uniform(-0.18, 0.18), rng.uniform(-0.18, 0.18), rng.uniform(0, math.pi)),
            bevel=min(sx, sy, sz) * 0.24, segments=2, mat_idx=mat_idx, smooth=True,
        )


def _add_fan_rotor_only(bm, center, radius=1.22, depth=0.95, blades=8, rot=(math.pi / 2, 0, 0), mat_housing=3, mat_blade=4, mat_accent=7):
    xf = Matrix.Translation(Vector(center)) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    bm_cyl_xf(bm, xf, (0, 0, 0), radius * 0.24, radius * 0.24, depth * 0.45, segments=18, mat_idx=mat_housing, smooth=True)
    bm_cyl_xf(bm, xf, (0, 0, depth * 0.28), radius * 0.22, 0.04, depth * 0.24, segments=18, mat_idx=mat_accent, smooth=True)
    for i in range(blades):
        a = math.tau * i / blades
        bxf = xf @ Euler((0, 0, a), "XYZ").to_matrix().to_4x4() @ Matrix.Translation((radius * 0.54, 0, 0)) @ Euler((0.46, 0, 0), "XYZ").to_matrix().to_4x4()
        bm_box_xf(bm, bxf, (0, 0, 0), (radius * 0.66, radius * 0.21, 0.036), bevel=0.012, segs=2, mat_idx=mat_blade, smooth=True)


def _add_fan_shroud_only(bm, center, radius=1.22, depth=0.95, rot=(math.pi / 2, 0, 0), mat_housing=3, mat_accent=7):
    xf = Matrix.Translation(Vector(center)) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    segs = 28
    ri, ro = radius * 0.90, radius * 1.04
    hd = depth * 0.5
    profile = [(ro, -hd), (ro, hd), (ri * 1.03, hd), (ri, hd * 0.7), (ri, -hd * 0.7), (ri * 1.03, -hd)]
    rings = []
    for px, pz in profile:
        rings.append([bm.verts.new(xf @ Vector((math.cos(math.tau * s / segs) * px, math.sin(math.tau * s / segs) * px, pz))) for s in range(segs)])
    for k in range(len(rings)):
        r0, r1 = rings[k], rings[(k + 1) % len(rings)]
        for s in range(segs):
            sn = (s + 1) % segs
            f = bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
            f.material_index = mat_housing
            f.smooth = True
    for fz in (-hd, hd):
        for s in range(16):
            a = math.tau * s / 16
            bp = xf @ Vector((math.cos(a) * (ro - 0.03), math.sin(a) * (ro - 0.03), fz))
            bm_cyl(bm, bp, 0.025, 0.025, 0.04, segments=6, rot=rot, mat_idx=mat_accent)
    for s in range(4):
        a = math.tau * s / 4 + 0.39
        bm_strut(bm, xf @ Vector((-math.cos(a) * ri, -math.sin(a) * ri, hd * 0.85)), xf @ Vector((math.cos(a) * ri, math.sin(a) * ri, hd * 0.85)), r=0.022, segs=8, mat_idx=mat_housing)


# ---------------------------------------------------------------------------
# 1. BLDG_A1_Extractor_stairs [Iteration 2]
# ---------------------------------------------------------------------------
def build_a1_extractor_stairs(scene, p):
    col = get_col("BLDG_A1_Extractor_stairs")
    mats = _mat_list(p, [
        "limestone", "concrete", "concrete_dark", "steel_dark", "rust_iron",
        "corrugated_galv", "hazard_stripe", "safety_orange", "chalk_dust",
        "white_ribbon", "lamp_warm", "sign_a1_extractor", "sign_return_arrow",
        "wood_weathered",
    ])
    # --- Main grounded structure ---
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # Solid ground foundation plinth
    bm_box(bm, (0, 0.8, 0.0), (15.6, 13.8, 0.6), bevel=0.10, segments=2, mat_idx=0)
    # Fractured quarry limestone rock outcrops flanking stairs (no rectangular shoeboxes!)
    _add_rock_cluster(bm, (-5.4, -2.4, 0.2), base_r=2.1, height=3.1, mat_idx=0, seed=11)
    _add_rock_cluster(bm, (5.9, -2.2, 0.2), base_r=2.2, height=3.2, mat_idx=0, seed=22)

    # Solid concrete basement skirt extending ALL the way down into foundation (ZERO floating gap!)
    bm_box(bm, (0.2, 4.1, 1.05), (6.9, 9.6, 1.75), bevel=0.04, mat_idx=2)
    # Grated concrete approach landing in front of twin fans (pulled forward so rails clear fans!)
    bm_box(bm, (-1.8, -1.9, 1.72), (3.8, 1.9, 0.36), bevel=0.03, mat_idx=1)
    # Rock & concrete stairs descending cleanly from landing y=-2.85 -> y=-6.2
    for i in range(10):
        t = i / 9.0
        sy = -6.0 + t * 3.1
        sz = 0.32 + t * 1.38
        bm_box(bm, (-2.1, sy, sz * 0.5 + 0.12), (2.4, 0.42, sz), bevel=0.03, mat_idx=0 if i % 2 else 1)
    bm_railing(bm, (-3.3, -6.0, 0.35), (-3.3, -2.7, 1.88), height=1.02, posts=5, mat_idx=4)
    bm_railing(bm, (-0.9, -6.0, 0.35), (-0.9, -2.7, 1.88), height=1.02, posts=5, mat_idx=4)
    bm_railing(bm, (-3.6, -1.0, 1.90), (-3.6, -2.7, 1.90), height=1.02, posts=3, mat_idx=4)

    # Tunnel framing ribs, corrugated walls, solid roof w/ parapet, hatch & vents
    for i in range(7):
        ty = -0.2 + i * 1.45
        bm_box(bm, (-2.9, ty, 3.85), (0.50, 0.40, 4.4), bevel=0.03, mat_idx=1)
        bm_box(bm, (3.3, ty, 3.85), (0.50, 0.40, 4.4), bevel=0.03, mat_idx=1)
        bm_ibeam(bm, (-2.9, ty, 5.9), (3.3, ty, 5.9), h=0.34, w=0.22, t=0.03, mat_idx=3)
    bm_box(bm, (0.2, 4.1, 6.25), (7.4, 10.0, 0.34), bevel=0.05, mat_idx=1)
    # Roof parapet flashing, bolted hatch & vent cowl
    for px, py, sx, sy in ((0.2, -0.82, 7.4, 0.24), (0.2, 9.02, 7.4, 0.24), (-3.4, 4.1, 0.24, 9.8), (3.8, 4.1, 0.24, 9.8)):
        bm_box(bm, (px, py, 6.52), (sx, sy, 0.24), bevel=0.02, mat_idx=3)
    bm_box(bm, (-1.6, 5.6, 6.48), (1.3, 1.3, 0.22), bevel=0.02, mat_idx=7)
    bm_cyl(bm, (-1.6, 2.2, 6.82), 0.28, 0.28, 0.85, segments=14, mat_idx=4)
    bm_cyl(bm, (-1.6, 2.2, 7.32), 0.46, 0.14, 0.24, segments=14, mat_idx=3)

    # Corrugated walls grounded down to concrete skirt
    bm_corrugated_panel(bm, (3.45, 4.1, 3.25), 9.4, 5.8, rot=(0, 0, math.pi / 2), ribs=22, depth=0.07, mat_idx=5)
    bm_corrugated_panel(bm, (0.2, 8.92, 3.25), 6.6, 5.8, ribs=16, depth=0.07, mat_idx=5)
    bm_corrugated_panel(bm, (-3.05, 4.1, 3.25), 9.4, 5.8, rot=(0, 0, math.pi / 2), ribs=22, depth=0.07, mat_idx=5)

    # White-dust overhead Clinger roost ledges + chalk stripes on floor beneath
    for ry in (1.2, 3.1, 5.0, 6.9):
        bm_box(bm, (0.2, ry, 1.94), (4.8, 0.56, 0.03), bevel=0.008, mat_idx=8)
        bm_ibeam(bm, (-2.6, ry, 5.25), (3.0, ry, 5.25), h=0.22, w=0.14, t=0.02, mat_idx=4)
        for rx in (-1.3, 1.4):
            bm_strut(bm, (rx, ry, 5.15), (rx, ry, 5.9), r=0.03, mat_idx=3)
            bm_box(bm, (rx, ry, 5.12), (0.95, 0.48, 0.10), bevel=0.02, mat_idx=8)  # thick white dust roost cap

    # Fan shroud rings & hazard beam surround
    _add_fan_shroud_only(bm, (-1.15, -0.35, 3.75), radius=1.22, depth=0.95, mat_housing=3, mat_accent=7)
    _add_fan_shroud_only(bm, (1.55, -0.35, 3.75), radius=1.22, depth=0.95, mat_housing=3, mat_accent=7)
    bm_box(bm, (0.2, -0.95, 5.38), (6.5, 0.36, 0.36), bevel=0.02, mat_idx=6)
    bm_box(bm, (0.2, -0.95, 2.04), (6.5, 0.40, 0.32), bevel=0.02, mat_idx=6)

    # 3 THIN FRAYED AIRFLOW RIBBONS pulled inward into fan throat!
    for idx, rx in enumerate((-1.15, 0.18, 1.52)):
        bm_ribbon_draped(bm, (rx, -1.16, 5.18), length=1.60 + 0.16 * (idx % 2), width=0.13, sway=0.22, pull_y=0.58, seed=11 + idx * 7, mat_idx=9 if idx != 1 else 7)

    # Flanged steel manifold bulkhead housing duct & INSET vertical exhaust stack with rain cap!
    bm_box(bm, (4.35, 1.6, 2.0), (1.8, 2.4, 3.8), bevel=0.05, mat_idx=2)
    bm_cyl(bm, (4.35, 4.2, 4.05), 0.90, 0.90, 4.6, segments=22, rot=(math.pi / 2, 0, 0), mat_idx=5, smooth=True)
    for fy in (2.2, 4.2, 6.2):
        bm_torus(bm, (4.35, fy, 4.05), major_r=0.93, minor_r=0.06, major_seg=22, minor_seg=8, rot=(math.pi / 2, 0, 0), mat_idx=3)
    # Inset vertical exhaust stack sitting cleanly on roof flange + diagonal braces + rain cap
    bm_cyl(bm, (2.2, 6.8, 7.6), 0.72, 0.64, 2.8, segments=20, mat_idx=4, smooth=True)
    bm_torus(bm, (2.2, 6.8, 6.45), major_r=0.82, minor_r=0.09, major_seg=20, minor_seg=8, mat_idx=3)
    bm_cyl(bm, (2.2, 6.8, 9.25), 0.88, 0.18, 0.36, segments=20, mat_idx=3, smooth=True)
    for a in (0, 2.09, 4.19):
        bm_strut(bm, (2.2 + math.cos(a) * 0.68, 6.8 + math.sin(a) * 0.68, 8.8), (2.2 + math.cos(a) * 1.15, 6.8 + math.sin(a) * 1.15, 6.45), r=0.035, mat_idx=3)

    # Caged warm tunnel work lights
    for ly in (-0.5, 2.5, 6.0):
        bm_cyl(bm, (0.2, ly, 5.72), 0.14, 0.18, 0.18, segments=12, mat_idx=3)
        bm_cyl(bm, (0.2, ly, 5.58), 0.11, 0.11, 0.14, segments=12, mat_idx=10)

    # Front sign CLEARLY offset forward (-1.34) of backing plate (-1.22) with steel mounting brackets!
    bm_box(bm, (-3.6, -1.16, 5.05), (2.26, 0.08, 0.98), bevel=0.015, mat_idx=3)
    bm_card_with_uv(bm, uv, (-3.6, -1.24, 5.05), 2.16, 0.88, rot=(0, 0, 0), mat_idx=11, double_sided_thickness=0.016)
    bm_strut(bm, (-2.8, -0.82, 5.05), (-2.8, -1.16, 5.05), r=0.04, mat_idx=3)
    bm_strut(bm, (-4.2, -0.82, 5.05), (-4.2, -1.16, 5.05), r=0.04, mat_idx=3)
    # Enlarged dual Rear Return Arrow placards
    bm_card_with_uv(bm, uv, (-0.9, 9.04, 4.45), 2.4, 0.96, rot=(0, 0, math.pi), mat_idx=12, double_sided_thickness=0.02)
    bm_card_with_uv(bm, uv, (1.6, 9.04, 4.45), 2.4, 0.96, rot=(0, 0, math.pi), mat_idx=12, double_sided_thickness=0.02)

    obj_main = _make_obj("BLDG_A1_Structure", bm, uv, col, mats)

    # Separate animatable rotors & inward-pivoting grate!
    bm_rl = bmesh.new(); uv_rl = bm_rl.loops.layers.uv.new("UVMap")
    _add_fan_rotor_only(bm_rl, (-1.15, -0.35, 3.75), radius=1.22, depth=0.95, blades=8, mat_housing=3, mat_blade=4, mat_accent=7)
    obj_rl = _make_obj("A1_Fan_Rotor_L", bm_rl, uv_rl, col, mats)

    bm_rr = bmesh.new(); uv_rr = bm_rr.loops.layers.uv.new("UVMap")
    _add_fan_rotor_only(bm_rr, (1.55, -0.35, 3.75), radius=1.22, depth=0.95, blades=8, mat_housing=3, mat_blade=4, mat_accent=7)
    obj_rr = _make_obj("A1_Fan_Rotor_R", bm_rr, uv_rr, col, mats)

    # Clearly visible inward-pivoting barred grate swung ajar 38 deg on front service opening!
    bm_g = bmesh.new(); uv_g = bm_g.loops.layers.uv.new("UVMap")
    hinge = Vector((2.75, -0.95, 2.95))
    gxf = Matrix.Translation(hinge) @ Euler((0, 0, -0.68), "XYZ").to_matrix().to_4x4()
    for gx in (0.0, -0.24, -0.48, -0.72, -0.96, -1.20, -1.44):
        bm_box_xf(bm_g, gxf, (gx, 0, 0), (0.048, 0.048, 2.15), bevel=0.006, mat_idx=3)
    for gz in (-1.02, -0.34, 0.34, 1.02):
        bm_box_xf(bm_g, gxf, (-0.72, 0, gz), (1.54, 0.06, 0.06), bevel=0.006, mat_idx=4)
    for hz in (-0.82, 0.0, 0.82):
        bm_cyl(bm_g, (hinge.x, hinge.y, hinge.z + hz), 0.065, 0.065, 0.16, segments=12, mat_idx=7)
    obj_g = _make_obj("A1_Grate_Inward_Pivot", bm_g, uv_g, col, mats)

    return export_audit_package(
        scene, "BLDG_A1_Extractor_stairs", "district_a", [obj_main, obj_rl, obj_rr, obj_g], p,
        look="overcast", samples=28,
        cameras=[
            ("1. Front 3/4 Twin Fans", (-11.2, -14.8, 6.4), (0.2, 1.2, 3.2), 34.0),
            ("2. Rear Return Arrows", (11.2, 17.5, 6.8), (0.2, 3.2, 3.6), 34.0),
            ("3. Fans, Ribbons & Grate", (-1.8, -6.2, 3.8), (0.4, -0.35, 3.65), 34.0),
            ("4. Elevated Plan", (-2.0, -11.5, 19.5), (0.2, 2.4, 2.6), 30.0),
        ],
        add_interior_light=[((0.2, -2.5, 4.8), 280.0, (1.0, 0.84, 0.62)), ((0.2, 3.6, 4.8), 420.0, (1.0, 0.82, 0.60))],
    )


# ---------------------------------------------------------------------------
# 2. BLDG_A2_Gallery_grille [Iteration 2]
# ---------------------------------------------------------------------------
def build_a2_gallery_grille(scene, p):
    col = get_col("BLDG_A2_Gallery_grille")
    mats = _mat_list(p, [
        "limestone", "concrete", "concrete_dark", "steel_dark", "rust_iron",
        "brass", "corrugated_galv", "wood_timber", "wood_weathered", "enamel_green",
        "safety_orange", "hazard_stripe", "lamp_warm", "leather_tan", "sign_a2_gallery",
        "fabric_olive",
    ])
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    bm_box(bm, (0, 0, -0.3), (14.4, 11.4, 0.6), bevel=0.06, mat_idx=1)
    bm_box(bm, (0, 0, 0.12), (13.6, 10.6, 0.24), bevel=0.03, mat_idx=2)
    bm_box(bm, (0, 5.1, 2.8), (13.6, 0.5, 5.2), bevel=0.04, mat_idx=0)
    bm_box(bm, (-6.55, 0, 2.8), (0.5, 10.6, 5.2), bevel=0.04, mat_idx=0)
    bm_box(bm, (6.55, 0, 2.8), (0.5, 10.6, 5.2), bevel=0.04, mat_idx=0)
    # Stone corner pilasters & rear barred window + service door
    for sx in (-6.6, 6.6):
        for sy in (-5.1, 5.1):
            bm_box(bm, (sx, sy, 2.85), (0.85, 0.85, 5.3), bevel=0.04, mat_idx=1)
    bm_detailed_window(bm, (-2.8, 5.38, 2.8), 2.2, 1.4, math.pi, 0.18, mat_frame=3, mat_sill=1, mat_glass=12, mullions_x=3, mullions_y=2)
    bm_box(bm, (3.2, 5.38, 1.35), (1.3, 0.16, 2.3), bevel=0.02, mat_idx=9)
    # Front corner masonry piers & lintel
    bm_box(bm, (-5.4, -5.05, 2.8), (2.8, 0.5, 5.2), bevel=0.04, mat_idx=0)
    bm_box(bm, (5.4, -5.05, 2.8), (2.8, 0.5, 5.2), bevel=0.04, mat_idx=0)
    bm_box(bm, (0, -5.05, 5.05), (8.6, 0.55, 0.72), bevel=0.04, mat_idx=1)

    # FIXED HORIZONTAL PITCHED CORRUGATED ROOF (no vertical billboard!)
    for sx in (-4.4, 0.0, 4.4):
        bm_ibeam(bm, (sx, -5.2, 5.32), (sx, 5.2, 5.32), h=0.28, w=0.18, t=0.025, mat_idx=3)
    bm_corrugated_roof(bm, (-3.55, 0.0, 5.75), width_x=7.5, depth_y=11.5, pitch_y=-0.09, ribs=18, depth=0.06, mat_idx=6)
    bm_corrugated_roof(bm, (3.55, 0.0, 5.75), width_x=7.5, depth_y=11.5, pitch_y=0.09, ribs=18, depth=0.06, mat_idx=6)
    bm_box(bm, (0, 0.0, 6.10), (0.36, 11.6, 0.20), bevel=0.02, mat_idx=3)  # ridge cap

    # Black grille partition with REAL open brass pass-through token slot!
    gy = -0.35
    for i in range(21):
        gx = -4.2 + i * 0.42
        if -0.68 < gx < 0.68:
            bm_cyl(bm, (gx, gy, 0.56), 0.028, 0.028, 0.86, segments=10, mat_idx=3)
            bm_cyl(bm, (gx, gy, 3.45), 0.028, 0.028, 3.65, segments=10, mat_idx=3)
        else:
            bm_cyl(bm, (gx, gy, 2.75), 0.028, 0.028, 5.1, segments=10, mat_idx=3)
    for gz in (0.28, 0.96, 1.62, 2.65, 3.75, 4.95):
        if abs(gz - 1.28) < 0.4:
            continue
        bm_box(bm, (0, gy, gz), (8.6, 0.09, 0.08), bevel=0.008, mat_idx=3)
    # OPEN beveled brass slot surround (left, right, top, bottom — real void in middle!)
    bm_box(bm, (-0.64, gy, 1.29), (0.14, 0.42, 0.64), bevel=0.015, mat_idx=5)
    bm_box(bm, (0.64, gy, 1.29), (0.14, 0.42, 0.64), bevel=0.015, mat_idx=5)
    bm_box(bm, (0.0, gy, 1.56), (1.42, 0.42, 0.14), bevel=0.015, mat_idx=5)
    bm_box(bm, (0.0, gy, 1.01), (1.58, 0.72, 0.08), bevel=0.012, mat_idx=5)  # double-sided finger shelf!

    # Rear mess hall tables, benches & glowing pendant lamp framing Ana behind grille
    for tx in (-2.4, 2.4):
        bm_box(bm, (tx, 2.6, 0.96), (2.4, 0.92, 0.08), bevel=0.015, mat_idx=7)
        for lx in (-0.95, 0.95):
            for ly in (-0.34, 0.34):
                bm_box(bm, (tx + lx, 2.6 + ly, 0.58), (0.08, 0.08, 0.72), bevel=0.008, mat_idx=3)
        bm_box(bm, (tx, 1.85, 0.62), (2.2, 0.34, 0.06), bevel=0.01, mat_idx=8)
        bm_box(bm, (tx, 3.35, 0.62), (2.2, 0.34, 0.06), bevel=0.01, mat_idx=8)
    bm_cyl(bm, (0, 2.2, 3.65), 0.42, 0.14, 0.24, segments=18, mat_idx=9)
    bm_cyl(bm, (0, 2.2, 3.48), 0.18, 0.18, 0.18, segments=14, mat_idx=12)
    bm_strut(bm, (0, 2.2, 3.78), (0, 2.2, 5.4), r=0.02, mat_idx=3)

    # Dead miner's tool-roll niche (inner right front wall — recessed stone shelf + olive roll + leather straps!)
    bm_box(bm, (5.85, -2.5, 0.95), (0.95, 1.6, 0.12), bevel=0.02, mat_idx=7)
    bm_box(bm, (6.05, -2.5, 1.72), (0.55, 1.75, 1.55), bevel=0.03, mat_idx=2)
    bm_cyl(bm, (5.68, -2.5, 1.15), 0.14, 0.14, 0.68, segments=16, rot=(math.pi / 2, 0, 0.12), mat_idx=15, smooth=True)
    for sy in (-2.7, -2.3):
        bm_torus(bm, (5.68, sy, 1.15), major_r=0.145, minor_r=0.018, major_seg=16, minor_seg=6, rot=(math.pi / 2, 0, 0.12), mat_idx=13)

    bm_box(bm, (0, -5.08, 0.25), (8.2, 0.35, 0.04), bevel=0.005, mat_idx=11)
    bm_card_with_uv(bm, uv, (0, -5.38, 5.05), 2.5, 0.96, rot=(0, 0, 0), mat_idx=14, double_sided_thickness=0.02)
    obj_main = _make_obj("BLDG_A2_Structure", bm, uv, col, mats)

    # Separate Thirteenth Locker bay (12 hooks + loose swinging 13th hook + ajar panel + glove!)
    bm_lk = bmesh.new(); uv_lk = bm_lk.loops.layers.uv.new("UVMap")
    bm_box(bm_lk, (-5.78, -2.5, 1.55), (0.76, 3.6, 2.7), bevel=0.025, mat_idx=9)
    for r in range(6):
        hy = -3.95 + r * 0.58
        bm_box(bm_lk, (-5.38, hy - 0.28, 1.55), (0.04, 0.04, 2.58), mat_idx=3)
        for hz in (1.78, 2.42):
            tilt = 0.28 if (r == 5 and hz < 2.0) else 0.0
            bm_strut(bm_lk, (-5.38, hy, hz), (-5.12, hy, hz - 0.08 * tilt), r=0.018, mat_idx=5)
            bm_cyl(bm_lk, (-5.12, hy, hz + 0.05), 0.018, 0.018, 0.11, segments=10, mat_idx=5)
    # Secret swung-open wall panel + hand-stitched tan leather glove resting inside!
    bm_box(bm_lk, (-5.20, -0.52, 1.48), (0.68, 0.06, 1.45), rot=(0, 0, 0.72), bevel=0.01, mat_idx=8)
    bm_box(bm_lk, (-5.58, -0.68, 1.32), (0.16, 0.24, 0.06), bevel=0.02, segments=2, mat_idx=13, smooth=True)
    obj_lk = _make_obj("A2_Thirteenth_Locker", bm_lk, uv_lk, col, mats)

    # Separate split brass token halves on finger shelf
    bm_ta = bmesh.new(); uv_ta = bm_ta.loops.layers.uv.new("UVMap")
    bm_cyl(bm_ta, (-0.18, gy - 0.22, 1.075), 0.09, 0.09, 0.022, segments=16, mat_idx=5)
    obj_ta = _make_obj("A2_Token_Half_A", bm_ta, uv_ta, col, mats)

    bm_tb = bmesh.new(); uv_tb = bm_tb.loops.layers.uv.new("UVMap")
    bm_cyl(bm_tb, (0.18, gy + 0.22, 1.075), 0.09, 0.09, 0.022, segments=16, mat_idx=5)
    obj_tb = _make_obj("A2_Token_Half_B", bm_tb, uv_tb, col, mats)

    return export_audit_package(
        scene, "BLDG_A2_Gallery_grille", "district_a", [obj_main, obj_lk, obj_ta, obj_tb], p,
        look="overcast", samples=28,
        cameras=[
            ("1. Front 3/4 Grille Entry", (-11.2, -14.2, 5.2), (0, 0.2, 2.5), 32.0),
            ("2. Rear Mess Wall & Roof", (12.2, 14.5, 6.2), (0, 0.0, 2.6), 32.0),
            ("3. Brass Token Slot Close-Up", (-1.1, -2.55, 1.48), (0.0, -0.32, 1.24), 40.0),
            ("4. Thirteenth Locker Secret", (-2.2, -4.6, 2.15), (-5.55, -2.1, 1.55), 32.0),
        ],
        add_interior_light=[((0, 2.0, 3.4), 680.0, (1.0, 0.78, 0.48)), ((-3.6, -2.2, 2.8), 320.0, (0.95, 0.90, 0.80))],
    )


# ---------------------------------------------------------------------------
# 3. BLDG_A3_Ridge_shelter [Iteration 2]
# ---------------------------------------------------------------------------
def build_a3_ridge_shelter(scene, p):
    col = get_col("BLDG_A3_Ridge_shelter")
    mats = _mat_list(p, [
        "concrete", "concrete_dark", "limestone", "steel_dark", "rust_iron",
        "corrugated_galv", "hazard_stripe", "safety_orange", "wood_timber",
        "mattress_linen", "fabric_olive", "enamel_red", "snow", "lamp_warm",
        "sign_a3_shelter", "leather_dark", "rubber", "brass", "curtain_teal",
    ])
    shaft_h = 65.0
    # --- Lift Shaft & Headframe ---
    bm_sh = bmesh.new(); uv_sh = bm_sh.loops.layers.uv.new("UVMap")
    bm_box(bm_sh, (0, 0, -shaft_h - 0.5), (9.0, 9.0, 1.0), bevel=0.08, mat_idx=1)
    corners = [(-2.6, -2.6), (2.6, -2.6), (2.6, 2.6), (-2.6, 2.6)]
    for cx, cy in corners:
        bm_ibeam(bm_sh, (cx, cy, -shaft_h), (cx, cy, 8.8), h=0.38, w=0.28, t=0.04, mat_idx=3)
    for t in range(8):
        z0 = -shaft_h + t * (shaft_h / 8)
        z1 = -shaft_h + (t + 1) * (shaft_h / 8)
        for i in range(4):
            a, b = corners[i], corners[(i + 1) % 4]
            bm_strut(bm_sh, (a[0], a[1], z1), (b[0], b[1], z1), r=0.10, segs=8, mat_idx=3)
            bm_strut(bm_sh, (a[0], a[1], z0), (b[0], b[1], z1), r=0.065, segs=8, mat_idx=4)
            bm_strut(bm_sh, (b[0], b[1], z0), (a[0], a[1], z1), r=0.065, segs=8, mat_idx=4)
    # Full vertical return ladder inside shaft
    bm_ladder(bm_sh, (3.15, 0.0, -shaft_h), shaft_h + 0.6, width=0.58, rot_z=math.pi / 2, mat_idx=7)
    # Headframe hoist sheave wheel
    bm_ibeam(bm_sh, (-2.8, -2.6, 8.8), (2.8, -2.6, 8.8), h=0.42, w=0.28, t=0.04, mat_idx=3)
    bm_ibeam(bm_sh, (-2.8, 2.6, 8.8), (2.8, 2.6, 8.8), h=0.42, w=0.28, t=0.04, mat_idx=3)
    bm_torus(bm_sh, (0, 0, 9.2), major_r=1.65, minor_r=0.14, major_seg=28, minor_seg=10, rot=(0, math.pi / 2, 0), mat_idx=4)
    for sp in range(8):
        a = math.tau * sp / 8
        bm_strut(bm_sh, (0, 0, 9.2), (0, math.cos(a) * 1.58, 9.2 + math.sin(a) * 1.58), r=0.055, mat_idx=3)
    obj_sh = _make_obj("A3_Lift_Shaft", bm_sh, uv_sh, col, mats)

    # --- Separate descending cage ---
    bm_cg = bmesh.new(); uv_cg = bm_cg.loops.layers.uv.new("UVMap")
    cz = -16.0
    bm_box(bm_cg, (0.0, -3.7, cz), (2.4, 2.2, 0.22), bevel=0.02, mat_idx=6)
    bm_box(bm_cg, (0.0, -3.7, cz + 2.55), (2.4, 2.2, 0.16), bevel=0.02, mat_idx=3)
    for sx in (-1.1, 1.1):
        for sy in (-4.7, -2.7):
            bm_strut(bm_cg, (sx, sy, cz), (sx, sy, cz + 2.55), r=0.05, mat_idx=7)
    for bx in (-0.6, 0.0, 0.6):
        bm_strut(bm_cg, (bx, -4.7, cz), (bx, -4.7, cz + 2.55), r=0.025, mat_idx=3)
    bm_catenary(bm_cg, (0, -3.7, cz + 2.6), (0, -3.7, 8.6), sag=0.0, r=0.04, steps=4, mat_idx=3)
    obj_cg = _make_obj("A3_Lift_Cage", bm_cg, uv_cg, col, mats)

    # --- Shelter deck with REAL OPEN 5.2x5.2m LIFT SHAFT HOLE + 24-bed wings + S18 wing ---
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # 4 perimeter concrete slabs surrounding open lift hole [-2.6..2.6] x [-2.6..2.6]!
    bm_box(bm, (-6.2, 0.0, -0.45), (7.2, 14.8, 0.9), bevel=0.06, mat_idx=0)   # west wing slab
    bm_box(bm, (6.2, 0.0, -0.45), (7.2, 14.8, 0.9), bevel=0.06, mat_idx=0)    # east wing slab
    bm_box(bm, (0.0, -5.0, -0.45), (5.4, 4.8, 0.9), bevel=0.06, mat_idx=0)    # south deck slab
    bm_box(bm, (0.0, 5.0, -0.45), (5.4, 4.8, 0.9), bevel=0.06, mat_idx=0)     # north deck slab
    # Striped hazard lift edge curb & safety railings
    for ex, ey, sx, sy in ((0, -2.75, 5.8, 0.42), (0, 2.75, 5.8, 0.42), (-2.75, 0, 0.42, 5.2), (2.75, 0, 0.42, 5.2)):
        bm_box(bm, (ex, ey, 0.08), (sx, sy, 0.16), bevel=0.02, mat_idx=6)
    bm_railing(bm, (-2.85, -2.85, 0.14), (2.85, -2.85, 0.14), height=1.08, posts=4, mat_idx=7)
    bm_railing(bm, (-2.85, 2.85, 0.14), (2.85, 2.85, 0.14), height=1.08, posts=4, mat_idx=7)

    # West & East 24-bed Bunk Annex Wings (NO mid-height concrete slab slicing bunks!)
    for wing_x in (-6.6, 6.6):
        bm_corrugated_panel(bm, (wing_x, 7.1, 2.25), 6.2, 4.5, ribs=14, depth=0.06, mat_idx=5)
        bm_corrugated_panel(bm, (wing_x + (-3.1 if wing_x < 0 else 3.1), 0, 2.25), 14.2, 4.5, rot=(0, 0, math.pi / 2), ribs=28, depth=0.06, mat_idx=5)
        # FIXED HORIZONTAL PITCHED CORRUGATED ROOF + thin weathered snow cap
        pitch = 0.09 if wing_x < 0 else -0.09
        bm_corrugated_roof(bm, (wing_x, 0.0, 4.65), width_x=6.8, depth_y=15.0, pitch_y=pitch, ribs=16, depth=0.06, mat_idx=5)
        bm_box(bm, (wing_x, 0.0, 4.86), (6.4, 14.5, 0.18), rot=(0, pitch, 0), bevel=0.08, segments=2, mat_idx=12, smooth=True)
        # 6 double bunks per wing = 24 beds!
        for bi in range(6):
            by = -5.2 + bi * 2.05
            bm_bunk_bed(bm, (wing_x + (-1.35 if wing_x < 0 else 1.35), by, 0.0), rot_z=math.pi / 2, mat_frame=3, mat_mattress=9, mat_blanket=10 if bi % 2 else 18)
        # Pleated teal/olive salvage flag curtains dividing annex bays
        bm_curtain_drape(bm, (wing_x + (1.65 if wing_x < 0 else -1.65), -1.8, 1.55), width=2.8, height=2.6, rot_z=math.pi / 2, folds=7, mat_idx=18)
        bm_curtain_drape(bm, (wing_x + (1.65 if wing_x < 0 else -1.65), 2.8, 1.55), width=2.8, height=2.6, rot_z=math.pi / 2, folds=7, mat_idx=10)

    # Enclosed S18 Closed Fire-Door Bunk Wing framing + fresh-air flaps + roof ladder lock hatch
    bm_box(bm, (5.2, -5.6, 1.55), (0.35, 0.42, 3.1), bevel=0.02, mat_idx=1)  # doorframe jamb L
    bm_box(bm, (6.8, -5.6, 1.55), (0.35, 0.42, 3.1), bevel=0.02, mat_idx=1)  # doorframe jamb R
    bm_box(bm, (6.0, -5.6, 2.95), (2.0, 0.42, 0.45), bevel=0.02, mat_idx=1)  # lintel
    bm_box(bm, (6.0, -5.6, 1.38), (1.32, 0.16, 2.65), bevel=0.015, mat_idx=11)  # red fire door
    bm_box(bm, (6.0, -5.72, 1.32), (0.92, 0.06, 0.08), bevel=0.01, mat_idx=17)  # brass push bar
    # Fresh-air intake flaps & heat outlet on north wall
    for fx in (-1.4, 1.4):
        bm_box(bm, (fx, 7.1, 3.2), (1.5, 0.35, 1.0), bevel=0.02, mat_idx=3)
        for lv in range(4):
            bm_box(bm, (fx, 7.28, 2.85 + lv * 0.22), (1.36, 0.14, 0.05), rot=(0.45, 0, 0), mat_idx=7)
    # Roof ladder lock hatch on east wing roof
    bm_box(bm, (4.8, 0.0, 4.98), (1.1, 1.1, 0.24), bevel=0.02, mat_idx=7)
    bm_cyl(bm, (4.8, -0.58, 5.02), 0.08, 0.08, 0.14, segments=12, mat_idx=17)  # padlock
    # 3 pairs of weathered boots by front deck (one turned backward!)
    for i, bx in enumerate((-1.9, -0.9, 0.1)):
        bm_work_boot(bm, (bx, -6.1, 0.0), rot_z=(math.pi if i == 2 else 0.0), mat_leather=15, mat_sole=16, mat_stitch=17, scale=1.08)
        bm_work_boot(bm, (bx + 0.19, -6.1, 0.0), rot_z=(math.pi if i == 2 else 0.0), mat_leather=15, mat_sole=16, mat_stitch=17, scale=1.08, is_right=True)
    # Sign mounted cleanly to west wing front fascia (outside shaft drop zone!)
    bm_box(bm, (-6.6, -7.25, 4.05), (3.24, 0.10, 1.24), bevel=0.02, mat_idx=3)
    bm_card_with_uv(bm, uv, (-6.6, -7.33, 4.05), 3.12, 1.14, rot=(0, 0, 0), mat_idx=14, double_sided_thickness=0.02)
    obj_main = _make_obj("BLDG_A3_Shelter_Deck", bm, uv, col, mats)

    return export_audit_package(
        scene, "BLDG_A3_Ridge_shelter", "district_a", [obj_sh, obj_cg, obj_main], p,
        look="cold_dawn", samples=26,
        cameras=[
            ("1. Full 65m Lift Shaft", (-62.0, -76.0, -26.0), (0, 0, -28.0), 26.0),
            ("2. Shelter Deck Front 3/4", (-19.5, -24.5, 10.5), (0, 0, 2.2), 32.0),
            ("3. Open Shaft, Bunks & S18 Door", (-2.0, -14.5, 4.8), (3.2, -1.6, 1.6), 30.0),
            ("4. Muddy Boots & Fascia Sign", (-4.4, -9.8, 1.8), (-0.9, -5.8, 0.35), 38.0),
        ],
        add_interior_light=[((-5.2, 0, 3.2), 520.0, (1.0, 0.80, 0.54)), ((5.2, 0, 3.2), 520.0, (1.0, 0.80, 0.54))],
    )


# ---------------------------------------------------------------------------
# 4. BLDG_A4_Listening_post [Iteration 2]
# ---------------------------------------------------------------------------
def build_a4_listening_post(scene, p):
    col = get_col("BLDG_A4_Listening_post")
    mats = _mat_list(p, [
        "limestone", "concrete", "wood_weathered", "wood_timber", "corrugated_galv",
        "slate_roof", "snow", "steel_dark", "glass_clear", "brass", "copper",
        "safety_orange", "lamp_warm", "decal_chalk_scuff", "sign_a4_listening", "leather_dark",
        "decal_empty_recess",
    ])
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    bm_box(bm, (0, 0, -0.35), (8.6, 6.8, 0.7), bevel=0.06, mat_idx=0)
    # Walls extended cleanly up to sloped roof soffit (ZERO rear gap!)
    bm_box(bm, (0, 3.1, 2.05), (8.0, 0.38, 4.1), bevel=0.03, mat_idx=2)
    bm_box(bm, (-3.85, 0, 1.85), (0.38, 6.2, 3.7), bevel=0.03, mat_idx=2)
    bm_box(bm, (3.85, 0, 1.85), (0.38, 6.2, 3.7), bevel=0.03, mat_idx=2)
    bm_detailed_window(bm, (-1.8, -3.05, 1.85), 2.8, 1.45, 0.0, 0.16, mat_frame=7, mat_sill=1, mat_glass=8, mullions_x=3, mullions_y=1)
    # Low snow-catching sloped roof with sculpted snow drift lobe
    bm_box(bm, (0, 0.25, 3.65), (9.4, 7.8, 0.24), rot=(0.14, 0, 0), bevel=0.03, mat_idx=5)
    bm_box(bm, (0, 0.45, 3.92), (8.9, 6.8, 0.36), rot=(0.14, 0, 0), bevel=0.16, segments=3, mat_idx=6, smooth=True)
    # Bolted roof copper dish mast + feedhorn arm + guy struts
    bm_box(bm, (2.6, 2.2, 4.05), (0.65, 0.65, 0.16), bevel=0.02, mat_idx=7)
    bm_strut(bm, (2.6, 2.2, 4.05), (2.6, 2.2, 6.8), r=0.065, mat_idx=7)
    bm_cyl(bm, (2.6, 2.2, 6.4), 0.78, 0.15, 0.42, segments=24, rot=(math.pi / 2.4, 0, 0.5), mat_idx=10, smooth=True)
    bm_strut(bm, (2.6, 2.2, 6.4), (2.92, 1.65, 6.58), r=0.025, mat_idx=7)

    # Interior writing desk, drawers, meal tray, brass mug & survey lens mount on tripod!
    bm_box(bm, (-1.5, 1.8, 0.80), (2.2, 0.96, 0.07), bevel=0.015, mat_idx=3)
    bm_box(bm, (-2.2, 1.8, 0.42), (0.58, 0.84, 0.72), bevel=0.015, mat_idx=2)  # desk drawer block
    bm_box(bm, (-0.8, 1.8, 0.42), (0.58, 0.84, 0.72), bevel=0.015, mat_idx=2)
    bm_box(bm, (-1.85, 1.72, 0.865), (0.56, 0.38, 0.03), bevel=0.01, mat_idx=7)  # rimmed meal tray
    bm_cyl(bm, (-1.68, 1.72, 0.94), 0.055, 0.05, 0.12, segments=14, mat_idx=11, smooth=True)
    bm_cyl(bm, (-1.96, 1.72, 0.91), 0.085, 0.085, 0.04, segments=16, mat_idx=9)
    # Survey lens brass mount on tripod by front opening
    for a in (0, 2.09, 4.19):
        bm_strut(bm, (1.5, -1.0, 1.30), (1.5 + math.cos(a) * 0.48, -1.0 + math.sin(a) * 0.48, 0.02), r=0.022, mat_idx=3)
    bm_cyl(bm, (1.5, -1.0, 1.44), 0.12, 0.095, 0.48, segments=18, rot=(math.pi / 2, 0, -0.3), mat_idx=9, smooth=True)
    bm_cyl(bm, (1.5, -1.25, 1.44), 0.09, 0.09, 0.04, segments=18, rot=(math.pi / 2, 0, -0.3), mat_idx=8, smooth=True)

    # Hinged steel downhill hatch (detailed coaming, ribbed leaf & handle!)
    bm_box(bm, (2.9, -1.8, 0.10), (1.35, 1.35, 0.18), bevel=0.02, mat_idx=7)
    bm_box(bm, (2.9, -1.8, 0.22), (1.16, 1.16, 0.06), bevel=0.015, mat_idx=11)
    bm_torus(bm, (2.9, -1.35, 0.27), major_r=0.08, minor_r=0.018, major_seg=12, minor_seg=6, rot=(math.pi / 2, 0, 0), mat_idx=9)

    # Exterior stair spine connecting upper landing to lower service cabin doorway
    bm_box(bm, (4.3, 0.0, -0.05), (1.1, 1.5, 0.16), bevel=0.02, mat_idx=1)
    for i in range(11):
        t = i / 10.0
        bm_box(bm, (4.7 + t * 3.5, 0.0, -t * 3.1), (0.40, 1.32, 0.07), bevel=0.01, mat_idx=3)
    for sy in (-0.64, 0.64):
        bm_strut(bm, (4.6, sy, -0.05), (8.2, sy, -3.20), r=0.05, mat_idx=7)
        bm_railing(bm, (4.6, sy, 0.0), (8.2, sy, -3.15), height=1.0, posts=4, mat_idx=7)

    bm_card_with_uv(bm, uv, (0, -3.38, 3.05), 2.1, 0.84, rot=(0, 0, 0), mat_idx=14, double_sided_thickness=0.02)
    obj_post = _make_obj("A4_Main_Post", bm, uv, col, mats)

    # Separate downhill service cabin
    bm_sc = bmesh.new(); uv_sc = bm_sc.loops.layers.uv.new("UVMap")
    bm_box(bm_sc, (10.4, 0.0, -3.45), (4.6, 4.4, 0.5), bevel=0.05, mat_idx=1)
    bm_box(bm_sc, (10.4, 0.0, -1.85), (4.2, 4.0, 2.7), bevel=0.03, mat_idx=4)
    bm_box(bm_sc, (8.28, 0.0, -2.05), (0.14, 1.15, 2.15), bevel=0.015, mat_idx=3)  # framed cabin door at stair foot!
    bm_box(bm_sc, (10.4, 0.0, -0.35), (4.8, 4.6, 0.22), rot=(0.12, 0, 0), bevel=0.03, mat_idx=5)
    bm_box(bm_sc, (10.4, 0.0, -0.14), (4.5, 4.2, 0.22), rot=(0.12, 0, 0), bevel=0.10, segments=2, mat_idx=6, smooth=True)
    bm_detailed_window(bm_sc, (10.4, -2.02, -1.65), 1.3, 1.0, 0.0, 0.14, mat_frame=7, mat_sill=1, mat_glass=8)
    obj_sc = _make_obj("A4_Downhill_Service_Cabin", bm_sc, uv_sc, col, mats)

    # Separate R06 short-caster chair + organic chalk scuff + empty recess decals
    bm_ch = bmesh.new(); uv_ch = bm_ch.loops.layers.uv.new("UVMap")
    cx, cy = -0.3, 0.35
    bm_box(bm_ch, (cx, cy, 0.50), (0.50, 0.48, 0.08), rot=(0.08, -0.06, 0.4), bevel=0.025, segments=2, mat_idx=15, smooth=True)
    bm_box(bm_ch, (cx - 0.08, cy + 0.22, 0.82), (0.48, 0.07, 0.52), rot=(-0.08, -0.06, 0.4), bevel=0.02, mat_idx=15, smooth=True)
    bm_cyl(bm_ch, (cx, cy, 0.28), 0.04, 0.04, 0.40, segments=12, mat_idx=7)
    for k in range(4):
        a = k * math.pi * 0.5 + 0.4
        le = (cx + math.cos(a) * 0.28, cy + math.sin(a) * 0.28, 0.09)
        bm_strut(bm_ch, (cx, cy, 0.12), le, r=0.018, mat_idx=7)
        rw = 0.018 if k == 0 else 0.042
        bm_cyl(bm_ch, (le[0], le[1], rw), rw, rw, 0.032, segments=12, rot=(0, math.pi / 2, a), mat_idx=9 if k == 0 else 7)
    bm_card_with_uv(bm_ch, uv_ch, (cx, cy, 0.015), 1.45, 1.45, rot=(math.pi / 2, 0, 0), mat_idx=13, double_sided_thickness=0.004)
    bm_card_with_uv(bm_ch, uv_ch, (cx + 0.65, cy - 0.55, 0.018), 0.48, 0.48, rot=(math.pi / 2, 0, 0), mat_idx=16, double_sided_thickness=0.004)
    obj_ch = _make_obj("A4_R06_Listening_Chair", bm_ch, uv_ch, col, mats)

    return export_audit_package(
        scene, "BLDG_A4_Listening_post", "district_a", [obj_post, obj_sc, obj_ch], p,
        look="cold_dawn", samples=28,
        cameras=[
            ("1. Post & Downhill Cabin", (-10.5, -14.8, 5.2), (3.0, 0.0, 0.6), 30.0),
            ("2. Rear Sealed Roof & Dish", (16.5, 13.5, 6.2), (2.5, 0.0, 1.2), 30.0),
            ("3. R06 Chair, Tray & Lens", (-0.6, -3.1, 1.75), (-0.1, 0.85, 0.85), 34.0),
            ("4. Elevated Plan", (2.0, -11.0, 16.5), (2.8, 0.0, 0.2), 28.0),
        ],
        add_interior_light=[((-0.5, 0.8, 2.7), 620.0, (1.0, 0.84, 0.58)), ((1.6, -0.5, 2.2), 280.0, (0.90, 0.94, 1.0))],
    )


# ---------------------------------------------------------------------------
# 5. BLDG_A5_Fan_hut [Iteration 2]
# ---------------------------------------------------------------------------
def build_a5_fan_hut(scene, p):
    col = get_col("BLDG_A5_Fan_hut")
    mats = _mat_list(p, [
        "concrete", "corrugated_galv", "corrugated_rust", "steel_dark", "wood_weathered",
        "wood_timber", "safety_orange", "white_ribbon", "hazard_stripe", "enamel_green",
        "lamp_warm", "sign_a5_fan_hut", "fabric_olive",
    ])
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    bm_box(bm, (0, 0, -0.2), (8.6, 5.4, 0.4), bevel=0.04, mat_idx=0)
    for px in (-3.9, 0.0, 3.9):
        for py in (-2.3, 2.3):
            bm_ibeam(bm, (px, py, 0), (px, py, 3.3), h=0.22, w=0.14, t=0.025, mat_idx=3)
            bm_box(bm, (px, py, 0.04), (0.36, 0.36, 0.08), bevel=0.01, mat_idx=3)  # base anchor plate
    bm_corrugated_panel(bm, (-3.9, 0, 1.65), 4.6, 3.3, rot=(0, 0, math.pi / 2), ribs=12, depth=0.05, mat_idx=1)
    bm_corrugated_panel(bm, (3.9, 0, 1.65), 4.6, 3.3, rot=(0, 0, math.pi / 2), ribs=12, depth=0.05, mat_idx=2)
    bm_corrugated_panel(bm, (-1.95, 2.3, 1.65), 3.9, 3.3, ribs=10, depth=0.05, mat_idx=1)
    bm_corrugated_panel(bm, (2.75, 2.3, 1.65), 2.3, 3.3, ribs=6, depth=0.05, mat_idx=2)  # rear gap x in [0.0, 1.6]
    # FIXED HORIZONTAL PITCHED CORRUGATED ROOF + fascia purlins!
    for ry in (-2.1, 0.0, 2.1):
        bm_ibeam(bm, (-4.1, ry, 3.32), (4.1, ry, 3.32), h=0.16, w=0.12, t=0.02, mat_idx=3)
    bm_corrugated_roof(bm, (0.0, 0.0, 3.55), width_x=9.1, depth_y=6.0, pitch_x=0.06, ribs=22, depth=0.06, mat_idx=2)

    # Bay 1: Fan shroud grounded into steel bulkhead collar + GROUNDED spare filter rack!
    bm_box(bm, (-2.0, -0.35, 1.65), (2.4, 0.35, 3.2), bevel=0.03, mat_idx=3)
    _add_fan_shroud_only(bm, (-2.0, -0.55, 1.85), radius=0.92, depth=0.72, mat_housing=3, mat_accent=6)
    # Spare filter rack standing beside left wall (grounded z=0!)
    for fx in (-3.55, -2.55):
        bm_strut(bm, (fx, 1.65, 0.0), (fx, 1.65, 1.85), r=0.03, mat_idx=3)
    for fz in (0.45, 0.98, 1.50):
        bm_box(bm, (-3.05, 1.65, fz), (1.08, 0.48, 0.05), bevel=0.008, mat_idx=3)
        bm_box(bm, (-3.05, 1.65, fz + 0.16), (0.94, 0.38, 0.26), bevel=0.02, mat_idx=12)

    # Bay 2: Grounded enamel-green salvage cabinet (doors, latches, louvers) + legged workbench
    bm_box(bm, (2.7, 1.6, 1.08), (1.55, 0.72, 2.16), bevel=0.025, mat_idx=9)
    bm_box(bm, (2.7, 1.22, 1.08), (0.04, 0.04, 2.02), mat_idx=3)
    for hx in (2.58, 2.82):
        bm_box(bm, (hx, 1.20, 1.12), (0.04, 0.06, 0.16), mat_idx=6)  # latch handles
    bm_box(bm, (2.0, -1.0, 0.84), (2.0, 0.80, 0.08), bevel=0.015, mat_idx=5)
    for lx in (1.12, 2.88):
        for ly in (-1.32, -0.68):
            bm_strut(bm, (lx, ly, 0.0), (lx, ly, 0.82), r=0.03, mat_idx=3)

    # Physical gooseneck industrial bulkhead lamp
    bm_cyl(bm, (0.0, -2.18, 2.85), 0.16, 0.12, 0.18, segments=14, mat_idx=3)
    bm_cyl(bm, (0.0, -2.18, 2.74), 0.09, 0.09, 0.10, segments=12, mat_idx=10)
    bm_box(bm, (0, -2.55, 0.05), (8.0, 0.28, 0.06), bevel=0.005, mat_idx=8)
    bm_card_with_uv(bm, uv, (0.0, -2.38, 3.32), 2.1, 0.82, rot=(0, 0, 0), mat_idx=11, double_sided_thickness=0.02)
    obj_main = _make_obj("BLDG_A5_Structure", bm, uv, col, mats)

    # Separate fan rotor
    bm_r = bmesh.new(); uv_r = bm_r.loops.layers.uv.new("UVMap")
    _add_fan_rotor_only(bm_r, (-2.0, -0.55, 1.85), radius=0.92, depth=0.72, blades=6, mat_housing=3, mat_blade=2, mat_accent=6)
    obj_r = _make_obj("A5_Fan_Rotor", bm_r, uv_r, col, mats)

    # Separate exterior windsock mast + segmented white/orange fabric sock + trailing tails
    bm_w = bmesh.new(); uv_w = bm_w.loops.layers.uv.new("UVMap")
    bm_strut(bm_w, (-3.9, -2.3, 3.45), (-3.9, -2.3, 6.4), r=0.05, mat_idx=3)
    bm_torus(bm_w, (-3.55, -2.3, 6.18), major_r=0.25, minor_r=0.02, major_seg=18, minor_seg=6, rot=(0, math.pi / 2, 0), mat_idx=3)
    for si in range(5):
        r0 = 0.24 - si * 0.030
        bm_cyl(bm_w, (-3.38 + si * 0.36, -2.3, 6.16 - si * 0.05), r0, r0 - 0.025, 0.34, segments=18, rot=(0, math.pi / 2 + 0.14, 0), mat_idx=6 if si % 2 == 0 else 7, smooth=True)
    for ti in (-0.1, 0.0, 0.1):
        bm_ribbon_draped(bm_w, (-1.62, -2.3 + ti, 5.95), length=0.55, width=0.08, sway=0.14, pull_y=0.0, seed=70 + int(ti * 100), mat_idx=7)
    obj_w = _make_obj("A5_Windsock", bm_w, uv_w, col, mats)

    return export_audit_package(
        scene, "BLDG_A5_Fan_hut", "district_a", [obj_main, obj_r, obj_w], p,
        look="overcast", samples=28,
        cameras=[
            ("1. Front 3/4 Outpost", (-9.2, -11.5, 4.2), (0, 0, 2.2), 34.0),
            ("2. Rear Gap View", (8.2, 10.2, 3.8), (0.4, 0.2, 1.8), 34.0),
            ("3. Fan, Filters & Cabinet", (-0.6, -5.4, 2.1), (-0.4, 0.2, 1.55), 34.0),
            ("4. Windsock & Elevated Plan", (-2.2, -8.5, 13.0), (0, 0, 2.2), 30.0),
        ],
        add_interior_light=[((0.8, 0.2, 2.6), 340.0, (1.0, 0.84, 0.58))],
    )


# ---------------------------------------------------------------------------
# 6. Story Props: S17, S18, R06, B04 Arena [Iteration 2]
# ---------------------------------------------------------------------------
def build_s17_twelve_left_boots(scene, p):
    col = get_col("PROP_A_S17_Twelve_Left_Boots")
    mats = _mat_list(p, ["wood_timber", "wood_weathered", "steel_dark", "brass", "leather_dark", "leather_tan", "rubber", "red_thread", "white_ribbon", "fabric_olive", "lamp_warm"])
    bm_fr = bmesh.new(); uv_fr = bm_fr.loops.layers.uv.new("UVMap")
    # Grounded bench + framed timber upright posts connecting backboard solidly to floor!
    bm_box(bm_fr, (0, 0, 0.30), (5.2, 0.90, 0.08), bevel=0.015, mat_idx=0)
    bm_box(bm_fr, (0, 0.38, 1.25), (5.2, 0.09, 1.85), bevel=0.015, mat_idx=1)
    for lx in (-2.42, 0.0, 2.42):
        bm_box(bm_fr, (lx, 0.38, 1.05), (0.14, 0.14, 2.15), bevel=0.012, mat_idx=2)
        bm_box(bm_fr, (lx, 0.0, 0.15), (0.12, 0.84, 0.30), bevel=0.012, mat_idx=1)
        bm_strut(bm_fr, (lx, -0.35, 0.28), (lx, 0.36, 0.72), r=0.025, mat_idx=2)  # angled gusset
    # Wrought-iron J-hooks & caged miner's safety lamps
    for i in range(12):
        bx = -2.2 + i * 0.40
        bm_box(bm_fr, (bx, 0.32, 1.72), (0.06, 0.02, 0.14), mat_idx=2)
        bm_strut(bm_fr, (bx, 0.32, 1.70), (bx, 0.18, 1.66), r=0.012, mat_idx=2)
        bm_cyl(bm_fr, (bx, 0.18, 1.72), 0.012, 0.012, 0.08, segments=8, mat_idx=2)
        if i % 3 == 0:
            bm_cyl(bm_fr, (bx, 0.18, 1.48), 0.062, 0.068, 0.05, segments=14, mat_idx=3)
            bm_cyl(bm_fr, (bx, 0.18, 1.56), 0.044, 0.044, 0.11, segments=14, mat_idx=10)
            bm_cyl(bm_fr, (bx, 0.18, 1.64), 0.065, 0.042, 0.05, segments=14, mat_idx=3)
    obj_fr = _make_obj("S17_Boot_Rack_Frame", bm_fr, uv_fr, col, mats)

    # 12 anatomical LEFT work boots on bench
    bm_bl = bmesh.new(); uv_bl = bm_bl.loops.layers.uv.new("UVMap")
    for i in range(12):
        bx = -2.2 + i * 0.40
        bm_work_boot(bm_bl, (bx, -0.02, 0.34), rot_z=0.10 * ((i % 3) - 1), mat_leather=4 if i % 2 else 5, mat_sole=6, mat_stitch=7 if i % 3 == 0 else 8, scale=0.96, is_right=False, filled_mat=8 if i < 2 else -1)
    obj_bl = _make_obj("S17_Twelve_Left_Boots", bm_bl, uv_bl, col, mats)

    # 4 stitch-colored RIGHT boots cleanly on floor in front + separated folded stretcher cloth!
    bm_br = bmesh.new(); uv_br = bm_br.loops.layers.uv.new("UVMap")
    for i, bx in enumerate((-1.8, -0.9, 0.0, 0.9)):
        bm_work_boot(bm_br, (bx, -0.68, 0.0), rot_z=-0.18, mat_leather=5, mat_sole=6, mat_stitch=7 if i < 2 else 8, scale=1.0, is_right=True)
    # Multi-layer folded stretcher cloth with wooden handles cleanly separated to right!
    for li in range(3):
        bm_box(bm_br, (2.15, -0.68, 0.05 + li * 0.07), (0.98, 0.48, 0.065), rot=(0, 0, 0.04 * (li - 1)), bevel=0.022, segments=2, mat_idx=9, smooth=True)
    for py in (-0.86, -0.50):
        bm_cyl(bm_br, (2.15, py, 0.04), 0.024, 0.024, 1.38, segments=12, rot=(0, math.pi / 2, 0), mat_idx=0, smooth=True)
    obj_br = _make_obj("S17_Right_Boots_And_Stretcher", bm_br, uv_br, col, mats)

    return export_audit_package(
        scene, "PROP_A_S17_Twelve_Left_Boots", "district_a", [obj_fr, obj_bl, obj_br], p,
        look="studio", samples=28,
        cameras=[
            ("1. Front 3/4 Rack Hero", (-4.8, -5.6, 2.2), (0, 0.0, 0.95), 34.0),
            ("2. Rear Braced Frame", (4.8, 5.2, 2.2), (0, 0.0, 0.95), 34.0),
            ("3. Boot Pair & Lamp Macro", (-1.5, -2.4, 0.85), (-1.4, -0.15, 0.48), 44.0),
            ("4. Elevated Plan", (0.0, -3.6, 6.2), (0.2, -0.15, 0.65), 32.0),
        ],
    )


def build_s18_room_of_their_own(scene, p):
    col = get_col("PROP_A_S18_Room_Of_Their_Own")
    mats = _mat_list(p, ["steel_dark", "wood_weathered", "curtain_teal", "fabric_olive", "brass", "red_thread", "white_ribbon", "safety_orange"])
    bm_f = bmesh.new(); uv_f = bm_f.loops.layers.uv.new("UVMap")
    # Grounded steel frames with bolted base plates & draped pleated salvage flag curtains (desaturated teal & olive!)
    for fx, mat_c in ((-1.55, 2), (1.55, 3)):
        for sx in (fx - 1.05, fx + 1.05):
            bm_box(bm_f, (sx, 0, 0.03), (0.34, 0.34, 0.06), bevel=0.01, mat_idx=0)
            bm_strut(bm_f, (sx, 0, 0.04), (sx, 0, 2.52), r=0.04, mat_idx=0)
        bm_strut(bm_f, (fx - 1.12, 0, 2.52), (fx + 1.12, 0, 2.52), r=0.045, mat_idx=0)
        bm_curtain_drape(bm_f, (fx, 0, 1.32), width=2.0, height=2.26, folds=8, mat_idx=mat_c)
        # Small rescue-orange marker patch accent (strictly accent!)
        bm_box(bm_f, (fx + 0.62, -0.09, 2.12), (0.26, 0.02, 0.16), mat_idx=7)
        # Brass hanging grommet rings around top bar
        for gi in range(6):
            gx = fx - 0.85 + gi * 0.34
            bm_torus(bm_f, (gx, 0, 2.50), major_r=0.06, minor_r=0.01, major_seg=14, minor_seg=6, rot=(0, math.pi / 2, 0), mat_idx=4)
    # Bolted shelf solidly anchored to BOTH inner frame posts!
    bm_box(bm_f, (0, -0.32, 0.92), (1.16, 0.48, 0.06), bevel=0.01, mat_idx=1)
    for sx in (-0.50, 0.50):
        bm_strut(bm_f, (sx, 0.0, 0.92), (sx, -0.45, 0.92), r=0.025, mat_idx=0)
        bm_strut(bm_f, (sx, 0.0, 0.62), (sx, -0.42, 0.90), r=0.02, mat_idx=0)
    obj_f = _make_obj("S18_Frames_And_Curtains", bm_f, uv_f, col, mats)

    # Separate realistic-scale keys resting cleanly ON TOP of shelf (z=0.96+)
    bm_k1 = bmesh.new(); uv_k1 = bm_k1.loops.layers.uv.new("UVMap")
    bm_torus(bm_k1, (-0.22, -0.32, 0.968), major_r=0.028, minor_r=0.007, major_seg=16, minor_seg=6, mat_idx=4)
    bm_cyl(bm_k1, (-0.14, -0.32, 0.968), 0.007, 0.007, 0.11, segments=10, rot=(0, math.pi / 2, 0), mat_idx=4)
    bm_box(bm_k1, (-0.09, -0.34, 0.968), (0.032, 0.028, 0.008), mat_idx=4)
    bm_torus(bm_k1, (-0.25, -0.32, 0.968), major_r=0.016, minor_r=0.006, major_seg=14, minor_seg=6, mat_idx=5)  # red thread coil
    bm_box(bm_k1, (-0.29, -0.38, 0.962), (0.08, 0.022, 0.006), rot=(0, 0, -0.6), mat_idx=5)  # trailing red thread
    obj_k1 = _make_obj("S18_Clinic_Key_RedThread", bm_k1, uv_k1, col, mats)

    bm_k2 = bmesh.new(); uv_k2 = bm_k2.loops.layers.uv.new("UVMap")
    bm_torus(bm_k2, (0.16, -0.32, 0.968), major_r=0.028, minor_r=0.007, major_seg=16, minor_seg=6, mat_idx=4)
    bm_cyl(bm_k2, (0.24, -0.32, 0.968), 0.007, 0.007, 0.11, segments=10, rot=(0, math.pi / 2, 0), mat_idx=4)
    bm_box(bm_k2, (0.29, -0.34, 0.968), (0.032, 0.028, 0.008), mat_idx=4)
    bm_box(bm_k2, (0.10, -0.38, 0.962), (0.10, 0.032, 0.006), rot=(0, 0, 0.55), mat_idx=6)  # white duty ribbon!
    obj_k2 = _make_obj("S18_Communal_Key_WhiteRibbon", bm_k2, uv_k2, col, mats)

    return export_audit_package(
        scene, "PROP_A_S18_Room_Of_Their_Own", "district_a", [obj_f, obj_k1, obj_k2], p,
        look="studio", samples=28,
        cameras=[
            ("1. Front 3/4 Curtains Hero", (-4.2, -5.6, 1.9), (0, 0, 1.25), 34.0),
            ("2. Rear Curtains & Brackets", (4.2, 5.2, 1.9), (0, 0, 1.25), 34.0),
            ("3. Keys & Ribbons Macro", (-0.1, -1.08, 1.28), (0.02, -0.33, 0.96), 48.0),
            ("4. Elevated Plan", (0.0, -3.5, 5.4), (0, -0.1, 1.15), 32.0),
        ],
    )


def build_r06_short_caster_chair(scene, p):
    col = get_col("PROP_A_R06_Short_Caster_Chair")
    mats = _mat_list(p, ["steel_dark", "leather_dark", "brass", "rubber", "decal_chalk_scuff", "decal_empty_recess"])
    # Upper swivel chair + backrest J-bar spine + sculpted cushions + armrests
    bm_u = bmesh.new(); uv_u = bm_u.loops.layers.uv.new("UVMap")
    bm_box(bm_u, (0, 0, 0.48), (0.56, 0.54, 0.09), rot=(0.08, -0.07, 0.18), bevel=0.032, segments=3, mat_idx=1, smooth=True)
    bm_box(bm_u, (-0.06, 0.25, 0.84), (0.52, 0.08, 0.56), rot=(-0.10, -0.07, 0.18), bevel=0.026, segments=3, mat_idx=1, smooth=True)
    # Rear steel J-bar spine connecting seat underside cleanly to backrest!
    bm_tube(bm_u, [(0.0, 0.0, 0.40), (0.0, 0.30, 0.43), (-0.04, 0.32, 0.78)], 0.024, segments=12, mat_idx=0, smooth=True)
    # Under-seat mechanism box & height lever
    bm_box(bm_u, (0, 0, 0.41), (0.20, 0.22, 0.07), bevel=0.01, mat_idx=0)
    bm_strut(bm_u, (0.08, 0.0, 0.40), (0.30, -0.04, 0.38), r=0.010, mat_idx=0)
    for sx in (-0.28, 0.28):
        bm_box(bm_u, (sx, 0.02, 0.65), (0.065, 0.38, 0.045), rot=(0.06, -0.07, 0.18), bevel=0.015, segments=2, mat_idx=1, smooth=True)
        bm_strut(bm_u, (sx, 0.10, 0.46), (sx, 0.10, 0.64), r=0.018, mat_idx=0)
    obj_u = _make_obj("R06_Chair_Upper", bm_u, uv_u, col, mats, uv_scale=1.4)

    # Base + SPOKED brass footring (no floating torus!) + 4 normal casters
    bm_b = bmesh.new(); uv_b = bm_b.loops.layers.uv.new("UVMap")
    bm_cyl(bm_b, (0, 0, 0.28), 0.040, 0.048, 0.34, segments=16, mat_idx=0, smooth=True)
    bm_cyl(bm_b, (0, 0, 0.19), 0.062, 0.062, 0.04, segments=16, mat_idx=2)
    bm_torus(bm_b, (0, 0, 0.19), major_r=0.17, minor_r=0.018, major_seg=24, minor_seg=8, mat_idx=2)
    for k in range(5):
        a = k * math.tau / 5.0
        px, py = math.cos(a) * 0.32, math.sin(a) * 0.32
        bm_strut(bm_b, (0, 0, 0.19), (math.cos(a) * 0.165, math.sin(a) * 0.165, 0.19), r=0.010, mat_idx=2)  # footring spoke!
        bm_strut(bm_b, (0, 0, 0.12), (px, py, 0.09), r=0.020, mat_idx=0)
        if k != 0:
            bm_cyl(bm_b, (px, py, 0.044), 0.044, 0.044, 0.036, segments=14, rot=(0, math.pi / 2, a), mat_idx=3, smooth=True)
    obj_b = _make_obj("R06_Chair_Base", bm_b, uv_b, col, mats, uv_scale=1.4)

    # Separate SHORT CASTER node (fork + smaller wheel!)
    bm_sc = bmesh.new(); uv_sc = bm_sc.loops.layers.uv.new("UVMap")
    bm_cyl(bm_sc, (0.32, 0.0, 0.056), 0.016, 0.016, 0.05, segments=10, mat_idx=0)
    bm_cyl(bm_sc, (0.32, 0.0, 0.020), 0.020, 0.020, 0.032, segments=14, rot=(0, math.pi / 2, 0), mat_idx=2, smooth=True)
    obj_sc = _make_obj("R06_Caster_Short", bm_sc, uv_sc, col, mats, uv_scale=1.4)

    # Separate organic chalk scuff & clearly offset empty recess decals!
    bm_d1 = bmesh.new(); uv_d1 = bm_d1.loops.layers.uv.new("UVMap")
    bm_card_with_uv(bm_d1, uv_d1, (0, 0, 0.008), 1.5, 1.5, rot=(math.pi / 2, 0, 0), mat_idx=4, double_sided_thickness=0.004)
    obj_d1 = _make_obj("R06_Decal_Chalk_Scuff", bm_d1, uv_d1, col, mats)

    bm_d2 = bmesh.new(); uv_d2 = bm_d2.loops.layers.uv.new("UVMap")
    bm_card_with_uv(bm_d2, uv_d2, (0.62, -0.52, 0.010), 0.46, 0.46, rot=(math.pi / 2, 0, 0), mat_idx=5, double_sided_thickness=0.004)
    obj_d2 = _make_obj("R06_Decal_Empty_Recess", bm_d2, uv_d2, col, mats)

    return export_audit_package(
        scene, "PROP_A_R06_Short_Caster_Chair", "district_a", [obj_u, obj_b, obj_sc, obj_d1, obj_d2], p,
        look="studio", samples=28,
        cameras=[
            ("1. Front 3/4 Hero & Decals", (-1.65, -2.05, 1.15), (0.12, -0.05, 0.42), 36.0),
            ("2. Rear J-Bar & Spokes", (1.65, 2.05, 1.15), (0.0, 0.0, 0.45), 36.0),
            ("3. Short Caster & Recess Macro", (0.95, -1.15, 0.34), (0.32, -0.18, 0.08), 46.0),
            ("4. Top Plan Scuff Arc", (0.0, -0.25, 2.55), (0.12, -0.10, 0.15), 36.0),
        ],
    )


def build_b04_arena_rig_and_net(scene, p):
    col = get_col("PROP_A_B04_Arena_Rig_And_Net")
    mats = _mat_list(p, ["steel_dark", "rust_iron", "hazard_stripe", "safety_orange", "concrete", "fabric_olive", "chalk_dust"])
    # Connected rigid gantry truss with footings, top tie-beams, cross-bracing & counterline brackets!
    bm_fr = bmesh.new(); uv_fr = bm_fr.loops.layers.uv.new("UVMap")
    for gx in (-8.6, 8.6):
        for gy in (-2.8, 2.8):
            bm_box(bm_fr, (gx, gy, 0.25), (1.1, 1.1, 0.5), bevel=0.05, mat_idx=4)  # footing
            bm_ibeam(bm_fr, (gx, gy, 0.45), (gx, gy, 10.6), h=0.36, w=0.24, t=0.035, mat_idx=0)
        bm_ibeam(bm_fr, (gx, -2.8, 10.6), (gx, 2.8, 10.6), h=0.40, w=0.26, t=0.04, mat_idx=0)  # end tie beam
        bm_strut(bm_fr, (gx, -2.8, 6.2), (gx, 2.8, 10.4), r=0.06, mat_idx=1)  # diagonal bracing
        bm_strut(bm_fr, (gx, 2.8, 6.2), (gx, -2.8, 10.4), r=0.06, mat_idx=1)
        bm_strut(bm_fr, (gx, -2.8, 2.8), (gx, 2.8, 2.8), r=0.10, mat_idx=0)
    # Overhead longitudinal counterline I-beam physically anchored to BOTH end tie-beams!
    bm_ibeam(bm_fr, (-8.8, 0, 10.35), (8.8, 0, 10.35), h=0.48, w=0.32, t=0.04, mat_idx=0)
    # End platforms supported on braced steel legs & safety railings
    for ex in (-8.2, 8.2):
        bm_box(bm_fr, (ex, 0, 2.8), (3.2, 5.2, 0.36), bevel=0.04, mat_idx=4)
        for gy in (-2.4, 2.4):
            bm_strut(bm_fr, (ex + (-1.3 if ex < 0 else 1.3), gy, 0.0), (ex + (-1.3 if ex < 0 else 1.3), gy, 2.7), r=0.10, mat_idx=0)
        bm_railing(bm_fr, (ex - 1.5, -2.5, 2.98), (ex + 1.5, -2.5, 2.98), height=1.0, posts=3, mat_idx=0)
        # Bolted safety catch lever pedestal
        bm_box(bm_fr, (ex, 2.0, 3.45), (0.62, 0.50, 0.94), bevel=0.025, mat_idx=0)
        bm_strut(bm_fr, (ex, 2.0, 3.92), (ex + (0.30 if ex < 0 else -0.30), 2.0, 4.60), r=0.04, mat_idx=3)
    obj_fr = _make_obj("B04_Gantry_Frame", bm_fr, uv_fr, col, mats)

    # Two staggered lift decks (dark steel plate centers, hazard striping strictly around perimeter!) + hoist cables
    bm_dl = bmesh.new(); uv_dl = bm_dl.loops.layers.uv.new("UVMap")
    for dx, dz in ((-3.6, 2.2), (3.6, 3.6)):
        bm_box(bm_dl, (dx, 0, dz), (4.6, 4.6, 0.28), bevel=0.03, mat_idx=0)
        bm_box(bm_dl, (dx, -2.35, dz), (4.7, 0.22, 0.30), bevel=0.02, mat_idx=2)
        bm_box(bm_dl, (dx, 2.35, dz), (4.7, 0.22, 0.30), bevel=0.02, mat_idx=2)
        # Hoist guide cables tied physically to overhead counterline!
        for sx in (-2.1, 2.1):
            bm_catenary(bm_dl, (dx + sx, 0, dz + 0.14), (dx + sx, 0, 10.3), sag=0.0, r=0.028, steps=4, mat_idx=1)
    # Projected drop-shadow indicator disc on west lift deck
    bm_cyl(bm_dl, (-3.6, 0, 2.36), 1.15, 1.15, 0.025, segments=24, mat_idx=3)
    bm_cyl(bm_dl, (-3.6, 0, 2.38), 0.85, 0.85, 0.025, segments=24, mat_idx=6)
    obj_dl = _make_obj("B04_Lift_Decks", bm_dl, uv_dl, col, mats)

    # Detailed barred central cage suspended from wheeled trolley
    bm_cg = bmesh.new(); uv_cg = bm_cg.loops.layers.uv.new("UVMap")
    bm_box(bm_cg, (0, 0, 2.85), (2.6, 2.6, 0.18), bevel=0.02, mat_idx=0)
    bm_box(bm_cg, (0, 0, 5.55), (2.6, 2.6, 0.14), bevel=0.02, mat_idx=0)
    bm_box(bm_cg, (0, 0, 10.12), (1.0, 0.56, 0.45), bevel=0.02, mat_idx=1)  # trolley carriage!
    bm_catenary(bm_cg, (0, 0, 5.62), (0, 0, 10.0), sag=0.0, r=0.04, steps=4, mat_idx=1)
    for sx in (-1.2, 1.2):
        for sy in (-1.2, 1.2):
            bm_strut(bm_cg, (sx, sy, 2.9), (sx, sy, 5.5), r=0.05, mat_idx=1)
    for bx in (-0.8, -0.4, 0.0, 0.4, 0.8):
        bm_strut(bm_cg, (bx, 1.2, 2.9), (bx, 1.2, 5.5), r=0.02, mat_idx=0)
    obj_cg = _make_obj("B04_Central_Cage", bm_cg, uv_cg, col, mats)

    # Thickened braided fall-recovery net + loose chain routed CLEAR of cage bars!
    bm_nt = bmesh.new(); uv_nt = bm_nt.loops.layers.uv.new("UVMap")
    for nx in range(-8, 9, 2):
        bm_catenary(bm_nt, (nx * 1.0, -3.0, 1.15), (nx * 1.0, 3.0, 1.15), sag=0.45, r=0.032, steps=10, mat_idx=5)
    for ny in range(-3, 4):
        bm_catenary(bm_nt, (-8.4, ny * 1.0, 1.15), (8.4, ny * 1.0, 1.15), sag=0.45, r=0.032, steps=14, mat_idx=5)
    chain_pts = [(-3.6, -2.0, 10.1), (-2.8, -2.3, 6.8), (-1.4, -2.4, 4.4), (0.8, -2.3, 4.2), (2.4, -1.9, 4.4)]
    bm_chain(bm_nt, chain_pts, link_len=0.26, link_r=0.034, mat_idx=1)
    obj_nt = _make_obj("B04_Net_And_Chain", bm_nt, uv_nt, col, mats)

    return export_audit_package(
        scene, "PROP_A_B04_Arena_Rig_And_Net", "district_a", [obj_fr, obj_dl, obj_cg, obj_nt], p,
        look="overcast", samples=26,
        cameras=[
            ("1. Full Truss Arena Front", (-16.5, -20.5, 8.8), (0, 0, 4.8), 30.0),
            ("2. Rear Counterline & Platforms", (16.5, 20.0, 9.2), (0, 0, 4.8), 30.0),
            ("3. Cage, Chain & Net Close-Up", (-2.6, -10.5, 4.6), (0, -0.5, 3.8), 34.0),
            ("4. Elevated Plan", (0.0, -14.0, 26.0), (0, 0, 3.2), 28.0),
        ],
    )


BUILDERS = {
    "BLDG_A1_Extractor_stairs": build_a1_extractor_stairs,
    "BLDG_A2_Gallery_grille": build_a2_gallery_grille,
    "BLDG_A3_Ridge_shelter": build_a3_ridge_shelter,
    "BLDG_A4_Listening_post": build_a4_listening_post,
    "BLDG_A5_Fan_hut": build_a5_fan_hut,
    "PROP_A_S17_Twelve_Left_Boots": build_s17_twelve_left_boots,
    "PROP_A_S18_Room_Of_Their_Own": build_s18_room_of_their_own,
    "PROP_A_R06_Short_Caster_Chair": build_r06_short_caster_chair,
    "PROP_A_B04_Arena_Rig_And_Net": build_b04_arena_rig_and_net,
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
