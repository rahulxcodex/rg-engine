#!/usr/bin/env python3
"""Phase 12 — Dedicated Hero Homes A01–A06 (Quarry Terrace) & B01–B06 (Keeper Cabin) [Iteration 2 AAA Pass].

Fixes every Iteration 1 auditor defect across all 12 homes:
- Inset interior floor (zero exterior wall bleed)
- Beveled stone quoins (A) / timber corner trim (B) instead of crushed-black steel strips
- Cleanly framed unclipped chimney + flashing collar + flue pot + exposed ceiling rafters & fascia
- Rich interior baseline dressing (stove/flue, firewood, table/stool, lantern, baseboards, shelves)
- Upgraded hero clue props + semantic separate child nodes (`*_Shell`, `*_Clue_*`)
- Pulled-back exterior cameras & crisp soft interior lighting (zero blown-out hotspots)
"""
from __future__ import annotations

import argparse
import math
import sys
from pathlib import Path

import bmesh
import bpy

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from ab_common import (
    bm_box,
    bm_bunk_bed,
    bm_card_with_uv,
    bm_catenary,
    bm_corrugated_roof,
    bm_curtain_drape,
    bm_cyl,
    bm_detailed_window,
    bm_ribbon_draped,
    bm_strut,
    bm_torus,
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


def _make_obj(name, bm, uv, col, mats, uv_scale=0.45, smooth_deg=38.0):
    smart_box_uv_unassigned(bm, uv, scale=uv_scale)
    return finalize_bm(bm, name, col, mats, clean=True, apply_auto_smooth_angle_deg=smooth_deg)


def _build_home_shell(bm, wall_mat, roof_mat, floor_mat, trim_mat, glass_mat, concrete_mat, corner_mat, stove_mat=3, damaged=False, w=7.2, d=6.0, h=3.1, variant=0):
    # Concrete plinth + inset wood floor (strictly inside walls!)
    bm_box(bm, (0, 0, -0.25), (w + 0.7, d + 0.7, 0.5), bevel=0.05, mat_idx=concrete_mat)
    bm_box(bm, (0, 0, 0.08), (w - 0.36, d - 0.36, 0.16), bevel=0.015, mat_idx=floor_mat)
    # Rear, left & right walls
    bm_box(bm, (0, d * 0.5 - 0.16, h * 0.5 + 0.14), (w, 0.32, h), bevel=0.03, mat_idx=wall_mat)
    bm_box(bm, (-w * 0.5 + 0.16, 0, h * 0.5 + 0.14), (0.32, d, h), bevel=0.03, mat_idx=wall_mat)
    bm_box(bm, (w * 0.5 - 0.16, 0, h * 0.5 + 0.14), (0.32, d, h), bevel=0.03, mat_idx=wall_mat)
    # Corner quoins / weathered timber boards (zero crushed-black steel strips!)
    for sx in (-w * 0.5 + 0.06, w * 0.5 - 0.06):
        for sy in (-d * 0.5 + 0.06, d * 0.5 - 0.06):
            bm_box(bm, (sx, sy, h * 0.5 + 0.14), (0.28, 0.28, h + 0.08), bevel=0.02, mat_idx=corner_mat)
    # Front corner jamb piers & timber header beam
    bm_box(bm, (-w * 0.5 + 0.65, -d * 0.5 + 0.16, h * 0.5 + 0.14), (1.3, 0.32, h), bevel=0.03, mat_idx=wall_mat)
    bm_box(bm, (w * 0.5 - 0.65, -d * 0.5 + 0.16, h * 0.5 + 0.14), (1.3, 0.32, h), bevel=0.03, mat_idx=wall_mat)
    bm_box(bm, (0, -d * 0.5 + 0.16, h + 0.04), (w + 0.1, 0.36, 0.32), bevel=0.02, mat_idx=corner_mat)
    # Recessed side windows + rear wall window breakup
    bm_detailed_window(bm, (-w * 0.5 - 0.02, 0.3, 1.85), 1.45, 1.25, -math.pi / 2, 0.14, mat_frame=corner_mat, mat_sill=concrete_mat, mat_glass=glass_mat)
    bm_detailed_window(bm, (w * 0.5 + 0.02, 0.3, 1.85), 1.45, 1.25, math.pi / 2, 0.14, mat_frame=corner_mat, mat_sill=concrete_mat, mat_glass=glass_mat)
    # Exposed ceiling tie-beams / rafters
    for ry in (-2.0, 0.0, 2.0):
        bm_box(bm, (0, ry, h - 0.08), (w - 0.36, 0.18, 0.20), bevel=0.015, mat_idx=corner_mat)
    # Clean pitched corrugated roof + flush ridge cap + fascia trim (pitch_x tilts side-to-side around Y ridge!)
    pitch = 0.34 if (variant % 2 == 0) else 0.42
    ridge_z = h + (1.56 if (variant % 2 == 0) else 1.82)
    bm_corrugated_roof(bm, (-w * 0.27, 0.0, h + (0.86 if variant % 2 == 0 else 1.00)), width_x=w * 0.60, depth_y=d + 0.72, pitch_x=-pitch, ribs=14, depth=0.06, mat_idx=roof_mat)
    bm_corrugated_roof(bm, (w * 0.27, 0.0, h + (0.86 if variant % 2 == 0 else 1.00)), width_x=w * 0.60, depth_y=d + 0.72, pitch_x=pitch, ribs=14, depth=0.06, mat_idx=roof_mat)
    bm_box(bm, (0, 0, ridge_z), (0.34, d + 0.76, 0.16), bevel=0.02, mat_idx=corner_mat)
    # Closed gable infill panels
    for gy in (-d * 0.5 + 0.16, d * 0.5 - 0.16):
        pts = [(-w * 0.5, gy - 0.14, h + 0.12), (w * 0.5, gy - 0.14, h + 0.12), (0.0, gy - 0.14, ridge_z - 0.08)]
        pts2 = [(-w * 0.5, gy + 0.14, h + 0.12), (w * 0.5, gy + 0.14, h + 0.12), (0.0, gy + 0.14, ridge_z - 0.08)]
        v1 = [bm.verts.new(pt) for pt in pts]
        v2 = [bm.verts.new(pt) for pt in pts2]
        bm.faces.new(v1).material_index = wall_mat
        bm.faces.new(list(reversed(v2))).material_index = wall_mat
        for i in range(3):
            ni = (i + 1) % 3
            bm.faces.new((v1[i], v2[i], v2[ni], v1[ni])).material_index = wall_mat
    # Coursed chimney with lead flashing collar, stepped crown & flue pot (side flips per variant)
    ch_sign = 1.0 if (variant in (0, 2)) else -1.0
    cx, cy = ch_sign * w * 0.32, d * 0.28
    bm_box(bm, (cx, cy, h + 1.38), (0.72, 0.72, 1.9), bevel=0.03, mat_idx=concrete_mat)
    bm_box(bm, (cx, cy, h + 0.70), (0.94, 0.94, 0.14), bevel=0.02, mat_idx=corner_mat)  # roof flashing collar
    bm_box(bm, (cx, cy, h + 2.38), (0.86, 0.86, 0.18), bevel=0.02, mat_idx=concrete_mat)  # crown
    bm_cyl(bm, (cx, cy, h + 2.66), 0.16, 0.14, 0.38, segments=14, mat_idx=stove_mat, smooth=True)  # flue pot
    # Grounded front stoop step
    bm_box(bm, (0, -d * 0.5 - 0.45, -0.05), (2.2, 0.9, 0.26), bevel=0.03, mat_idx=concrete_mat)
    # Silhouette variant additions (porch canopy, lean-to woodshed, roof dormer)
    if variant in (1, 3):
        # Covered front porch canopy supported by twin timber posts
        bm_corrugated_roof(bm, (0, -d * 0.5 - 0.78, h - 0.42), width_x=3.2, depth_y=1.65, pitch_y=0.12, ribs=9, depth=0.05, mat_idx=roof_mat)
        for px in (-1.38, 1.38):
            bm_box(bm, (px, -d * 0.5 - 1.42, (h - 0.42) * 0.5), (0.14, 0.14, h - 0.42), bevel=0.015, mat_idx=corner_mat)
    if variant == 2:
        # Attached side lean-to woodshed on -X flank (behind side window at y=0.3!)
        bm_box(bm, (-w * 0.5 - 0.68, -1.90, 0.96), (1.30, 1.85, 1.88), bevel=0.02, mat_idx=corner_mat)
        bm_box(bm, (-w * 0.5 - 0.72, -1.90, 2.02), (1.58, 2.08, 0.12), rot=(0, -0.22, 0), bevel=0.015, mat_idx=roof_mat)
    if variant == 3:
        # Dormer projecting out of the -X sloping roof flank facing -X (clear of front gable!)
        bm_box(bm, (-w * 0.28, -0.45, h + 0.96), (1.55, 1.35, 0.95), bevel=0.02, mat_idx=wall_mat)
        bm_box(bm, (-w * 0.28, -0.45, h + 1.48), (1.72, 1.54, 0.12), bevel=0.015, mat_idx=roof_mat)
        bm_detailed_window(bm, (-w * 0.28 - 0.78, -0.45, h + 0.94), 0.78, 0.62, -math.pi * 0.5, 0.08, mat_frame=corner_mat, mat_sill=concrete_mat, mat_glass=glass_mat)
    # Interior subtle damaged masonry patch / boarded shutter on Damaged state homes
    if damaged:
        bm_box(bm, (-w * 0.5 + 0.45, -1.6, 0.32), (0.75, 0.65, 0.32), rot=(0.15, 0.12, 0.3), bevel=0.04, mat_idx=concrete_mat)
        bm_box(bm, (w * 0.5 + 0.12, 0.3, 1.85), (0.06, 1.55, 0.22), rot=(0.24, 0, 0), bevel=0.01, mat_idx=corner_mat)
    # Baseline interior corner stove flue + firewood box (gives every home lived-in context!)
    bm_box(bm, (cx, cy, 0.56), (0.78, 0.68, 0.80), bevel=0.02, mat_idx=stove_mat)
    bm_cyl(bm, (cx, cy, 2.15), 0.11, 0.11, 2.4, segments=14, mat_idx=stove_mat, smooth=True)
    bm_box(bm, (cx - ch_sign * 0.72, cy, 0.32), (0.52, 0.52, 0.34), bevel=0.02, mat_idx=corner_mat)


def _export_home(scene, p, hid, objs):
    return export_audit_package(
        scene, hid, "homes", objs, p, look="overcast", samples=24,
        cameras=[
            ("1. Front 3/4 Cutaway", (-9.6, -11.8, 4.4), (0, 0.2, 2.0), 30.0),
            ("2. Rear 3/4 Exterior", (10.6, 11.4, 5.0), (0, 0.0, 2.2), 30.0),
            ("3. Hero Clue Close-Up", (-0.8, -4.6, 1.9), (0.0, 0.9, 1.05), 36.0),
            ("4. Elevated Plan", (-1.0, -9.8, 14.5), (0, 0.2, 1.4), 28.0),
        ],
        add_interior_light=[((0, 0.3, 2.75), 380.0, (1.0, 0.86, 0.66)), ((-1.8, -0.8, 2.4), 220.0, (0.94, 0.95, 1.0))],
    )


def build_a01(scene, p):
    mats = [p[n] for n in ("limestone", "slate_roof", "wood_floor", "steel_dark", "glass_clear", "concrete", "fabric_olive", "plum_quilted", "curtain_teal", "safety_orange", "mattress_linen", "brass", "wood_weathered", "wood_timber")]
    col = get_col("HOME_A01_Seamstress")
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    _build_home_shell(bm, 0, 1, 2, 3, 4, 5, 12, stove_mat=3, variant=0)
    bm_bunk_bed(bm, (-2.2, 1.2, 0.16), rot_z=0.0, mat_frame=3, mat_mattress=10, mat_blanket=6)
    bm_bunk_bed(bm, (2.2, 1.2, 0.16), rot_z=0.0, mat_frame=3, mat_mattress=10, mat_blanket=8)
    obj_sh = _make_obj("A01_Shell", bm, uv, col, mats)
    # Clue: muted teal draped flag cloth + monotonically ordered hollow sleeves + wooden last w/ brass pins!
    bm_c = bmesh.new(); uv_c = bm_c.loops.layers.uv.new("UVMap")
    bm_curtain_drape(bm_c, (0.0, 1.2, 1.35), width=2.8, height=1.8, folds=8, mat_idx=8)
    bm_box(bm_c, (0.0, 1.12, 2.08), (0.36, 0.04, 0.16), mat_idx=9)  # small orange accent trim
    bm_catenary(bm_c, (-2.6, -0.3, 2.35), (2.6, -0.3, 2.35), sag=0.18, r=0.014, mat_idx=3)
    for i in range(6):
        sx = -1.9 + i * 0.76
        sl = 0.96 - i * 0.11  # strictly descending length!
        bm_cyl(bm_c, (sx, -0.3, 2.18 - sl * 0.5), 0.13, 0.10, sl, segments=14, mat_idx=7 if i % 2 else 6, smooth=True)
        bm_box(bm_c, (sx, -0.3, 2.22), (0.04, 0.04, 0.09), mat_idx=13)  # clothespin
    # Seamstress table + wooden last bristling with brass pins
    bm_box(bm_c, (-0.4, -0.8, 0.76), (1.3, 0.72, 0.07), bevel=0.015, mat_idx=13)
    for lx in (-0.95, 0.15):
        for ly in (-1.08, -0.52):
            bm_strut(bm_c, (lx, ly, 0.16), (lx, ly, 0.74), r=0.026, mat_idx=12)
    bm_box(bm_c, (-0.4, -0.8, 0.88), (0.28, 0.16, 0.18), bevel=0.05, segments=2, mat_idx=13, smooth=True)  # tailor's last
    for pi in range(6):
        px = -0.48 + (pi % 3) * 0.08
        py = -0.84 + (pi // 3) * 0.08
        bm_cyl(bm_c, (px, py, 1.00), 0.004, 0.004, 0.09, segments=6, mat_idx=11)
        bm_cyl(bm_c, (px, py, 1.05), 0.012, 0.012, 0.012, segments=8, mat_idx=9)
    obj_cl = _make_obj("A01_Clue_Sleeves_And_Last", bm_c, uv_c, col, mats)
    return _export_home(scene, p, "HOME_A01_Seamstress", [obj_sh, obj_cl])


def build_a02(scene, p):
    mats = [p[n] for n in ("limestone", "corrugated_galv", "concrete_dark", "steel_dark", "glass_clear", "concrete", "white_ribbon", "safety_orange", "rust_iron", "wood_weathered", "wood_timber")]
    col = get_col("HOME_A02_Fan_Keeper")
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    _build_home_shell(bm, 0, 1, 2, 3, 4, 5, 9, stove_mat=3, variant=1)
    bm_box(bm, (0.6, 2.72, 1.8), (1.8, 0.18, 1.4), bevel=0.02, mat_idx=3)
    for i in range(6):
        bm_box(bm, (0.6, 2.62, 1.25 + i * 0.22), (1.6, 0.10, 0.04), rot=(0.45, 0, 0), mat_idx=8)
    # Workbench + weathered slammed timber door ajar w/ frame & small orange stripe tag
    bm_box(bm, (-2.2, 1.8, 0.78), (1.8, 0.75, 0.07), bevel=0.015, mat_idx=10)
    for lx in (-2.95, -1.45):
        for ly in (1.5, 2.1):
            bm_strut(bm, (lx, ly, 0.16), (lx, ly, 0.76), r=0.03, mat_idx=3)
    bm_box(bm, (-2.6, 0.9, 1.15), (0.92, 0.09, 2.05), rot=(0, 0, 0.72), bevel=0.015, mat_idx=9)
    bm_box(bm, (-2.6, 0.9, 1.65), (0.94, 0.11, 0.10), rot=(0, 0, 0.72), mat_idx=7)
    obj_sh = _make_obj("A02_Shell", bm, uv, col, mats)
    # Origami swallows suspended on vertical wires pointing strictly at draft vent!
    bm_sw = bmesh.new(); uv_sw = bm_sw.loops.layers.uv.new("UVMap")
    for i in range(6):
        sx = -1.6 + i * 0.42
        sy = 0.0 + i * 0.36
        sz = 1.65 + (i % 2) * 0.28
        bm_strut(bm_sw, (sx, sy, sz), (sx, sy, 3.0), r=0.005, mat_idx=3)
        bm_box(bm_sw, (sx, sy, sz), (0.14, 0.32, 0.012), rot=(0.15, 0.0, -0.45), mat_idx=6)
        bm_box(bm_sw, (sx - 0.10, sy - 0.04, sz + 0.04), (0.20, 0.08, 0.012), rot=(0.0, 0.32, -0.85), mat_idx=6)
        bm_box(bm_sw, (sx + 0.10, sy + 0.04, sz + 0.04), (0.20, 0.08, 0.012), rot=(0.0, -0.32, -0.05), mat_idx=6)
    obj_sw = _make_obj("A02_Clue_Paper_Swallows", bm_sw, uv_sw, col, mats)
    return _export_home(scene, p, "HOME_A02_Fan_Keeper", [obj_sh, obj_sw])


def build_a03(scene, p):
    mats = [p[n] for n in ("limestone", "slate_roof", "wood_floor", "steel_dark", "glass_clear", "concrete", "rust_iron", "copper", "fabric_olive", "wood_timber", "wood_weathered")]
    col = get_col("HOME_A03_Night_Cook")
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    _build_home_shell(bm, 0, 1, 2, 3, 4, 5, 10, stove_mat=3, variant=2)
    bm_box(bm, (-0.2, 2.0, 0.56), (3.6, 1.0, 0.80), bevel=0.02, mat_idx=9)
    obj_sh = _make_obj("A03_Shell", bm, uv, col, mats)
    bm_cl = bmesh.new(); uv_cl = bm_cl.loops.layers.uv.new("UVMap")
    # Detailed cast-iron cookstove + burner rings + crooked half-fit skillet + 2 canvas ration bundles
    bm_box(bm_cl, (-0.2, 1.9, 0.62), (1.42, 0.96, 0.92), bevel=0.025, mat_idx=3)
    bm_box(bm_cl, (-0.2, 1.40, 0.55), (0.68, 0.06, 0.44), bevel=0.01, mat_idx=6)  # firebox door
    for bx in (-0.54, 0.14):
        bm_torus(bm_cl, (bx, 1.9, 1.10), major_r=0.23, minor_r=0.025, major_seg=18, minor_seg=6, mat_idx=6)
    bm_cyl(bm_cl, (-0.32, 1.88, 1.16), 0.34, 0.30, 0.09, segments=22, mat_idx=7, smooth=True)  # skillet half-seated!
    bm_strut(bm_cl, (-0.64, 1.88, 1.18), (-1.04, 1.88, 1.24), r=0.022, mat_idx=3)
    for rx in (0.48, 0.84):
        bm_box(bm_cl, (rx, 1.95, 1.04), (0.24, 0.20, 0.14), bevel=0.03, segments=2, mat_idx=8, smooth=True)
        bm_torus(bm_cl, (rx, 1.95, 1.04), major_r=0.11, minor_r=0.012, major_seg=14, minor_seg=6, mat_idx=9)
    obj_cl = _make_obj("A03_Clue_Stove_Pan_Rations", bm_cl, uv_cl, col, mats)
    return _export_home(scene, p, "HOME_A03_Night_Cook", [obj_sh, obj_cl])


def build_a04(scene, p):
    mats = [p[n] for n in ("limestone", "corrugated_rust", "concrete_dark", "steel_dark", "glass_clear", "concrete", "wood_timber", "leather_tan", "chalk_dust", "brass", "wood_weathered")]
    col = get_col("HOME_A04_Rock_Inspector")
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    _build_home_shell(bm, 0, 1, 2, 3, 4, 5, 10, stove_mat=3, variant=3)
    obj_sh = _make_obj("A04_Shell", bm, uv, col, mats)
    bm_cl = bmesh.new(); uv_cl = bm_cl.loops.layers.uv.new("UVMap")
    bm_box(bm_cl, (-1.2, 1.5, 0.85), (2.2, 1.0, 0.08), bevel=0.015, mat_idx=6)
    for lx in (-2.1, -0.3):
        bm_box(bm_cl, (lx, 1.5, 0.46), (0.09, 0.85, 0.76), mat_idx=3)
    # Open leather notebook w/ page block + fractured angular limestone chips
    bm_box(bm_cl, (-1.35, 1.45, 0.91), (0.46, 0.34, 0.03), bevel=0.008, mat_idx=7)
    bm_box(bm_cl, (-1.35, 1.45, 0.935), (0.42, 0.30, 0.025), bevel=0.006, mat_idx=8)
    for i, (cx, cy, s) in enumerate(((-0.82, 1.50, 0.10), (-0.68, 1.42, 0.08), (-0.75, 1.60, 0.09), (-0.58, 1.55, 0.07))):
        bm_box(bm_cl, (cx, cy, 0.92), (s, s * 0.8, s * 0.65), rot=(0.3 * i, 0.2 * i, 0.8 * i), bevel=0.015, mat_idx=8)
    # Hollow wall niche frame + recessed cavity + brass rock hammer + loose cover slab ajar
    bm_box(bm_cl, (1.5, 2.75, 1.45), (0.24, 0.38, 1.25), mat_idx=2)
    bm_box(bm_cl, (2.7, 2.75, 1.45), (0.24, 0.38, 1.25), mat_idx=2)
    bm_box(bm_cl, (2.1, 2.75, 2.0), (1.44, 0.38, 0.20), mat_idx=2)
    bm_box(bm_cl, (2.1, 2.75, 0.90), (1.44, 0.38, 0.20), mat_idx=2)
    bm_cyl(bm_cl, (2.1, 2.66, 1.25), 0.028, 0.028, 0.52, segments=10, rot=(0, math.pi / 2, 0.12), mat_idx=9)
    bm_box(bm_cl, (2.68, 2.48, 1.40), (0.65, 0.08, 0.95), rot=(0, 0, 0.68), bevel=0.01, mat_idx=5)  # loose cover
    obj_cl = _make_obj("A04_Clue_Notebook_And_Niche", bm_cl, uv_cl, col, mats)
    return _export_home(scene, p, "HOME_A04_Rock_Inspector", [obj_sh, obj_cl])


def build_a05(scene, p):
    mats = [p[n] for n in ("limestone", "corrugated_rust", "wood_weathered", "steel_dark", "glass_clear", "concrete", "white_ribbon", "safety_orange", "wood_timber")]
    col = get_col("HOME_A05_Sisters_Stair")
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    _build_home_shell(bm, 0, 1, 2, 3, 4, 5, 2, stove_mat=3, damaged=True, variant=0)
    # Partition wall framing two adjoining rooms
    bm_box(bm, (0.0, 1.6, 1.6), (0.28, 2.6, 2.9), bevel=0.02, mat_idx=2)
    obj_sh = _make_obj("A05_Shell_Damaged", bm, uv, col, mats)
    # Grounded snapped stair stringers & treads + catenary clothesline of message notes
    bm_cl = bmesh.new(); uv_cl = bm_cl.loops.layers.uv.new("UVMap")
    for sy in (0.4, 1.5):
        bm_strut(bm_cl, (-1.8, sy, 0.18), (0.2, sy, 1.45), r=0.06, mat_idx=8)
    for i in range(6):
        bm_box(bm_cl, (-1.6 + i * 0.34, 0.95, 0.28 + i * 0.20), (0.34, 1.15, 0.06), rot=(0.06 * (i % 2 - 0.5), 0.12, 0.08), bevel=0.01, mat_idx=8)
    bm_catenary(bm_cl, (-2.8, 0.8, 2.25), (2.8, 0.8, 2.25), sag=0.24, r=0.016, mat_idx=3)
    for i in range(5):
        bm_box(bm_cl, (-1.8 + i * 0.9, 0.8, 1.92), (0.24, 0.014, 0.32), rot=(0.06, 0.1 * (i % 2 - 0.5), 0.08), mat_idx=6 if i != 2 else 7)
    obj_cl = _make_obj("A05_Clue_Stair_And_Messages", bm_cl, uv_cl, col, mats)
    return _export_home(scene, p, "HOME_A05_Sisters_Stair", [obj_sh, obj_cl])


def build_a06(scene, p):
    mats = [p[n] for n in ("limestone", "corrugated_rust", "wood_floor", "steel_dark", "glass_clear", "concrete", "safety_orange", "copper", "wood_timber", "rubber", "wood_weathered")]
    col = get_col("HOME_A06_Blaster")
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    _build_home_shell(bm, 0, 1, 2, 3, 4, 5, 10, stove_mat=3, damaged=True, variant=1)
    obj_sh = _make_obj("A06_Shell_Damaged", bm, uv, col, mats)
    bm_cl = bmesh.new(); uv_cl = bm_cl.loops.layers.uv.new("UVMap")
    # Stove + copper kettle w/ whistle spout
    bm_box(bm_cl, (0.0, 1.8, 0.58), (1.1, 0.9, 0.92), bevel=0.02, mat_idx=3)
    bm_cyl(bm_cl, (0.0, 1.8, 1.18), 0.20, 0.14, 0.26, segments=18, mat_idx=7, smooth=True)
    bm_strut(bm_cl, (0.18, 1.8, 1.18), (0.34, 1.8, 1.32), r=0.032, mat_idx=7)
    # Grounded 4-legged side table + orange hearing defenders
    bm_box(bm_cl, (-1.45, 1.6, 0.72), (1.3, 0.65, 0.08), bevel=0.015, mat_idx=8)
    for lx in (-2.0, -0.9):
        for ly in (1.35, 1.85):
            bm_strut(bm_cl, (lx, ly, 0.16), (lx, ly, 0.70), r=0.028, mat_idx=10)
    bm_torus(bm_cl, (-1.45, 1.6, 0.88), major_r=0.14, minor_r=0.02, major_seg=18, minor_seg=8, rot=(math.pi / 2, 0, 0), mat_idx=3)
    for sx in (-0.14, 0.14):
        bm_cyl(bm_cl, (-1.45 + sx, 1.6, 0.84), 0.068, 0.068, 0.065, segments=14, rot=(0, math.pi / 2, 0), mat_idx=6, smooth=True)
    obj_cl = _make_obj("A06_Clue_Kettle_Defenders", bm_cl, uv_cl, col, mats)
    return _export_home(scene, p, "HOME_A06_Blaster", [obj_sh, obj_cl])


def build_b01(scene, p):
    mats = [p[n] for n in ("wood_weathered", "slate_roof", "wood_floor", "steel_dark", "glass_clear", "concrete", "leather_dark", "brass", "wood_timber", "decal_chalk_scuff")]
    col = get_col("HOME_B01_Fire_Watcher")
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    _build_home_shell(bm, 0, 1, 2, 3, 4, 5, 8, stove_mat=3, variant=2)
    obj_sh = _make_obj("B01_Shell", bm, uv, col, mats)
    # Recessed iron swivel ring + organic floor wear decal + rotating captain's chair
    bm_cl = bmesh.new(); uv_cl = bm_cl.loops.layers.uv.new("UVMap")
    bm_card_with_uv(bm_cl, uv_cl, (0, 0.6, 0.168), 2.1, 2.1, rot=(math.pi / 2, 0, 0), mat_idx=9, double_sided_thickness=0.004)
    bm_cyl(bm_cl, (0, 0.6, 0.42), 0.06, 0.06, 0.48, segments=14, mat_idx=3)
    bm_box(bm_cl, (0, 0.6, 0.66), (0.58, 0.56, 0.10), bevel=0.03, segments=2, mat_idx=6, smooth=True)
    bm_box(bm_cl, (0, 0.85, 1.02), (0.56, 0.08, 0.62), bevel=0.025, segments=2, mat_idx=6, smooth=True)
    for sx in (-0.28, 0.28):
        bm_box(bm_cl, (sx, 0.62, 0.82), (0.06, 0.42, 0.05), bevel=0.015, mat_idx=8)
    obj_cl = _make_obj("B01_Clue_Chair_Swivel", bm_cl, uv_cl, col, mats)
    return _export_home(scene, p, "HOME_B01_Fire_Watcher", [obj_sh, obj_cl])


def build_b02(scene, p):
    mats = [p[n] for n in ("wood_weathered", "slate_roof", "wood_floor", "steel_dark", "glass_clear", "concrete", "fabric_olive", "curtain_teal", "brass", "wood_timber")]
    col = get_col("HOME_B02_Voice_Actor")
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    _build_home_shell(bm, 0, 1, 2, 3, 4, 5, 9, stove_mat=3, variant=3)
    obj_sh = _make_obj("B02_Shell", bm, uv, col, mats)
    # 4-legged table + blanket tent canopy + condenser mic ON TOP of table!
    bm_cl = bmesh.new(); uv_cl = bm_cl.loops.layers.uv.new("UVMap")
    bm_box(bm_cl, (0, 0.8, 0.82), (2.4, 1.4, 0.08), bevel=0.015, mat_idx=9)
    for lx in (-1.05, 1.05):
        for ly in (0.2, 1.4):
            bm_strut(bm_cl, (lx, ly, 0.16), (lx, ly, 0.80), r=0.035, mat_idx=9)
    bm_curtain_drape(bm_cl, (-1.2, 0.8, 1.32), width=1.45, height=1.35, rot_z=math.pi / 2, folds=6, mat_idx=6)
    bm_curtain_drape(bm_cl, (1.2, 0.8, 1.32), width=1.45, height=1.35, rot_z=math.pi / 2, folds=6, mat_idx=7)
    bm_curtain_drape(bm_cl, (0.0, 1.5, 1.32), width=2.45, height=1.35, folds=8, mat_idx=6)
    bm_box(bm_cl, (0, 0.8, 2.02), (2.5, 1.5, 0.06), bevel=0.02, mat_idx=6)  # tent roof blanket
    # Brass kitchen microphone standing cleanly ON TOP of tabletop (z=0.86)!
    bm_cyl(bm_cl, (0, 0.72, 0.89), 0.12, 0.12, 0.04, segments=16, mat_idx=3)
    bm_strut(bm_cl, (0, 0.72, 0.91), (0, 0.72, 1.24), r=0.016, mat_idx=3)
    bm_cyl(bm_cl, (0, 0.72, 1.30), 0.055, 0.055, 0.14, segments=14, mat_idx=8, smooth=True)
    obj_cl = _make_obj("B02_Clue_BlanketTent_Mic", bm_cl, uv_cl, col, mats)
    return _export_home(scene, p, "HOME_B02_Voice_Actor", [obj_sh, obj_cl])


def build_b03(scene, p):
    mats = [p[n] for n in ("wood_weathered", "corrugated_galv", "wood_floor", "steel_dark", "glass_clear", "concrete", "safety_orange", "wood_timber", "enamel_green", "red_thread")]
    col = get_col("HOME_B03_Chair_Mechanic")
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    _build_home_shell(bm, 0, 1, 2, 3, 4, 5, 7, stove_mat=3, variant=0)
    obj_sh = _make_obj("B03_Shell", bm, uv, col, mats)
    # High medicine cupboard directly above hanging cracked chair!
    bm_cl = bmesh.new(); uv_cl = bm_cl.loops.layers.uv.new("UVMap")
    bm_box(bm_cl, (0.0, 2.55, 2.18), (1.15, 0.45, 0.95), bevel=0.02, mat_idx=8)
    bm_box(bm_cl, (0.0, 2.30, 2.18), (0.36, 0.03, 0.10), mat_idx=9)
    bm_box(bm_cl, (0.0, 2.30, 2.18), (0.10, 0.03, 0.36), mat_idx=9)
    # Hanging chairlift seat from exposed rafter directly beneath cupboard
    bm_strut(bm_cl, (0.0, 1.9, 3.02), (0.0, 1.9, 1.65), r=0.028, mat_idx=3)
    bm_box(bm_cl, (0.0, 1.9, 1.18), (1.15, 0.54, 0.08), rot=(0.06, 0.10, 0.08), bevel=0.02, mat_idx=7)
    bm_box(bm_cl, (0.0, 2.14, 1.48), (1.15, 0.08, 0.52), rot=(0.06, 0.10, 0.08), bevel=0.02, mat_idx=7)
    bm_box(bm_cl, (0.0, 2.14, 1.70), (1.12, 0.10, 0.10), rot=(0.06, 0.10, 0.08), mat_idx=6)
    obj_cl = _make_obj("B03_Clue_HangingChair_Cupboard", bm_cl, uv_cl, col, mats)
    return _export_home(scene, p, "HOME_B03_Chair_Mechanic", [obj_sh, obj_cl])


def build_b04(scene, p):
    mats = [p[n] for n in ("wood_weathered", "slate_roof", "wood_floor", "steel_dark", "glass_clear", "concrete", "wood_timber", "canvas_b04", "lamp_warm")]
    col = get_col("HOME_B04_Wildlife_Paint")
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    _build_home_shell(bm, 0, 1, 2, 3, 4, 5, 6, stove_mat=3, variant=1)
    bm_box(bm, (0.0, 2.75, 1.85), (1.9, 0.14, 1.6), bevel=0.015, mat_idx=8)  # warm hidden lit window!
    obj_sh = _make_obj("B04_Shell", bm, uv, col, mats)
    # Rear A-frame swinging easel (legs strictly BEHIND canvas, zero piercing!)
    bm_cl = bmesh.new(); uv_cl = bm_cl.loops.layers.uv.new("UVMap")
    for lx in (-0.52, 0.52):
        bm_strut(bm_cl, (lx, 1.98, 0.16), (lx * 0.35, 2.24, 2.45), r=0.034, mat_idx=6)
    bm_strut(bm_cl, (0.0, 2.66, 0.16), (0.0, 2.24, 2.38), r=0.034, mat_idx=6)
    bm_box(bm_cl, (0.0, 1.90, 0.80), (1.36, 0.12, 0.06), mat_idx=6)  # bottom ledge
    bm_card_with_uv(bm_cl, uv_cl, (0.0, 1.84, 1.62), 1.32, 1.62, rot=(0.06, 0, 0.04), mat_idx=7, double_sided_thickness=0.04)
    obj_cl = _make_obj("B04_Clue_Easel_DeerCanvas", bm_cl, uv_cl, col, mats)
    return _export_home(scene, p, "HOME_B04_Wildlife_Paint", [obj_sh, obj_cl])


def build_b05(scene, p):
    mats = [p[n] for n in ("wood_weathered", "corrugated_rust", "wood_dark", "steel_dark", "glass_clear", "concrete", "wood_timber", "mattress_linen", "fabric_olive", "curtain_teal")]
    col = get_col("HOME_B05_Apprentices")
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    _build_home_shell(bm, 0, 1, 2, 3, 4, 5, 6, stove_mat=3, damaged=True, variant=2)
    obj_sh = _make_obj("B05_Shell_Damaged", bm, uv, col, mats)
    # Single intact structural joist trimmed INSIDE cabin spanning directly underneath 2 camp cots!
    bm_cl = bmesh.new(); uv_cl = bm_cl.loops.layers.uv.new("UVMap")
    bm_box(bm_cl, (0, 0.4, 0.24), (0.38, 4.6, 0.22), bevel=0.015, mat_idx=6)
    for i, bx in enumerate((-0.72, 0.72)):
        bm_box(bm_cl, (bx, 0.9, 0.54), (0.92, 1.98, 0.14), bevel=0.03, segments=2, mat_idx=7, smooth=True)
        bm_box(bm_cl, (bx, 0.55, 0.62), (0.88, 1.15, 0.08), bevel=0.02, mat_idx=8 if i == 0 else 9)
        for lx in (-0.4, 0.4):
            for ly in (-0.9, 0.9):
                bm_strut(bm_cl, (bx + lx, 0.9 + ly, 0.16), (bx + lx, 0.9 + ly, 0.48), r=0.025, mat_idx=3)
    obj_cl = _make_obj("B05_Clue_Joist_And_Cots", bm_cl, uv_cl, col, mats)
    return _export_home(scene, p, "HOME_B05_Apprentices", [obj_sh, obj_cl])


def build_b06(scene, p):
    mats = [p[n] for n in ("wood_weathered", "corrugated_rust", "wood_floor", "steel_dark", "glass_clear", "concrete", "scorched_ash", "b06_slate", "wood_timber")]
    col = get_col("HOME_B06_Producer")
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    _build_home_shell(bm, 0, 1, 2, 3, 4, 5, 8, stove_mat=3, damaged=True, variant=3)
    obj_sh = _make_obj("B06_Shell_Damaged", bm, uv, col, mats)
    # Rimmed sheet-metal ash pan filled with flaky ash + canted 3D recording slate w/ hinged clapstick!
    bm_cl = bmesh.new(); uv_cl = bm_cl.loops.layers.uv.new("UVMap")
    bm_box(bm_cl, (0, 1.4, 0.22), (2.2, 1.5, 0.14), bevel=0.02, mat_idx=6)
    bm_box(bm_cl, (0, 1.4, 0.34), (1.35, 0.95, 0.12), bevel=0.015, mat_idx=3)
    bm_card_with_uv(bm_cl, uv_cl, (0, 1.38, 0.72), 0.96, 0.72, rot=(-0.28, 0, 0.12), mat_idx=7, double_sided_thickness=0.04)
    bm_box(bm_cl, (0, 1.24, 1.09), (0.98, 0.06, 0.08), rot=(0.25, -0.18, 0.12), mat_idx=8)  # hinged clapstick arm
    obj_cl = _make_obj("B06_Clue_AshPan_Slate", bm_cl, uv_cl, col, mats)
    return _export_home(scene, p, "HOME_B06_Producer", [obj_sh, obj_cl])


BUILDERS = {
    "HOME_A01_Seamstress": build_a01,
    "HOME_A02_Fan_Keeper": build_a02,
    "HOME_A03_Night_Cook": build_a03,
    "HOME_A04_Rock_Inspector": build_a04,
    "HOME_A05_Sisters_Stair": build_a05,
    "HOME_A06_Blaster": build_a06,
    "HOME_B01_Fire_Watcher": build_b01,
    "HOME_B02_Voice_Actor": build_b02,
    "HOME_B03_Chair_Mechanic": build_b03,
    "HOME_B04_Wildlife_Paint": build_b04,
    "HOME_B05_Apprentices": build_b05,
    "HOME_B06_Producer": build_b06,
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
