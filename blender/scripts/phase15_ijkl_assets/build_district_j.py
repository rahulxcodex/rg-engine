#!/usr/bin/env python3
"""Build Phase 15 District J (Ration Row) landmarks, outpost, 6 homes, and story props."""
from __future__ import annotations

import json
import math
import sys
from pathlib import Path

import bmesh
import bpy

REPO_ROOT = Path(__file__).resolve().parents[3]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from blender.scripts.phase15_ijkl_assets.ijkl_common import (  # noqa: E402
    EXPORTS_15,
    add_bm_obj,
    add_sign_panel,
    bm_arch_span,
    bm_box,
    bm_catenary,
    bm_corrugated_roof,
    bm_cyl,
    bm_framed_window,
    bm_ladder,
    bm_prism_gable,
    bm_railing,
    bm_strut,
    bm_table_legged,
    build_ijkl_palette,
    build_outpost_bay_2x4,
    build_walkup_home_shell,
    clear_scene,
    export_ijkl_package,
)


def _m(pal, *keys):
    return [pal[k] for k in keys]


def build_j1_ration_hall(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "concrete", "market_brick", "awning_orange", "flour_timber", "dark_iron", "glass", "brass", "paper_cream", "decal_j1")
    bm = bmesh.new()
    # Stepped market plinth
    bm_box(bm, (0, 0, 0.22), (16.0, 10.6, 0.44), bevel=0.03, mat_idx=0)
    # Main brick hall walls
    bm_box(bm, (0, -4.8, 3.1), (15.4, 0.42, 5.4), bevel=0.02, mat_idx=1)
    for side in (-1, 1):
        bm_box(bm, (side * 7.5, 0, 3.1), (0.42, 9.6, 5.4), bevel=0.02, mat_idx=1)
    # Front arcade with 3 arched bays
    for ax in (-5.0, 0.0, 5.0):
        bm_arch_span(bm, (ax, 4.6, 3.4), span=3.6, height=1.35, thickness=0.44, segs=9, mat_idx=1)
    for px in (-6.8, -3.2, -1.8, 1.8, 3.2, 6.8):
        bm_box(bm, (px, 4.6, 2.0), (0.55, 0.55, 3.2), bevel=0.02, mat_idx=1)
    # Pitched gable roof + ridge skylight
    bm_prism_gable(bm, (0, 0, 5.8), 15.8, 10.0, 2.1, axis="Y", mat_idx=1)
    bm_corrugated_roof(bm, (0, 0, 6.85), 16.8, 11.4, pitch_y=0.22, ribs=28, depth=0.08, mat_idx=4)
    # Stepped dull orange striped awnings across front lane
    for i, ax in enumerate((-5.0, 0.0, 5.0)):
        bm_box(bm, (ax, 6.1, 3.25 - i * 0.14), (4.4, 2.6, 0.10), rot=(0.24, 0, 0), bevel=0.012, mat_idx=2)
        for sx in (-1.9, 1.9):
            bm_strut(bm, (ax + sx, 4.75, 2.55), (ax + sx, 7.2, 2.95 - i * 0.14), r=0.035, mat_idx=4)
    # Queue gates + bread drawer & date stamp wheel counter
    for gx in (-2.4, 2.4):
        bm_railing(bm, (gx, 5.4, 0.44), (gx, 8.2, 0.44), height=0.95, posts=3, mat_idx=4)
    bm_table_legged(bm, (0.0, 2.4), sx=3.6, sy=0.92, z_top=1.32, z_floor=0.44, m_top=3, m_leg=4)
    for wx in (-0.9, 0.0, 0.9):
        bm_cyl(bm, (wx, 2.5, 1.44), 0.14, 0.14, 0.08, segments=14, rot=(0, math.pi * 0.5, 0), mat_idx=6)
    bm_box(bm, (1.1, 2.85, 1.05), (0.64, 0.36, 0.24), bevel=0.01, mat_idx=3)
    obj = add_bm_obj("BLDG_J1_Ration_hall", bm, mats)
    sign = add_sign_panel("J1_Sign", (0, 4.88, 5.20), (4.4, 1.25), pal["decal_j1"], rot_euler=(math.pi * 0.5, 0, math.pi))
    return export_ijkl_package("BLDG_J1_Ration_hall", "district_j", [obj, sign], render_sheet=render_sheet)


def build_j2_tin_alley(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "concrete", "market_brick", "galv_steel", "dark_iron", "flour_timber", "safety_green", "emit_amber", "decal_j2")
    bm = bmesh.new()
    # Alley slab & flanking brick arcade walls
    bm_box(bm, (0, 0, 0.15), (12.0, 8.4, 0.30), bevel=0.02, mat_idx=0)
    for sy in (-3.6, 3.6):
        bm_box(bm, (0, sy, 2.95), (11.6, 0.45, 5.3), bevel=0.02, mat_idx=1)
        bm_corrugated_roof(bm, (0, sy, 5.75), 11.8, 1.8, pitch_y=0.14 if sy < 0 else -0.14, ribs=20, mat_idx=2)
    # Coal chute hatch descending on west bay + steel elbow gutter R02 overhead
    bm_box(bm, (-3.6, -1.6, 0.72), (1.8, 1.6, 0.84), rot=(0.28, 0, 0), bevel=0.02, mat_idx=3)
    bm_cyl(bm, (-1.8, -3.15, 4.45), 0.14, 0.14, 8.8, segments=10, rot=(0, math.pi * 0.5, 0), mat_idx=2)
    bm_cyl(bm, (2.6, -3.15, 3.2), 0.15, 0.15, 2.6, segments=10, mat_idx=2)
    # Arcade ladder from floor to upper gutter ledge
    bm_ladder(bm, (3.4, -3.0, 0.30), 4.6, width=0.58, mat_idx=3)
    # Sorted glass bottle bin at ladder foot
    bm_box(bm, (4.2, -2.0, 0.65), (1.3, 0.82, 0.76), bevel=0.015, mat_idx=4)
    bm_box(bm, (4.2, -2.0, 1.05), (1.38, 0.90, 0.08), mat_idx=5)
    # Alley string lamp
    bm_catenary(bm, (-4.5, 0.0, 4.8), (4.5, 0.0, 4.8), sag=0.45, segs=16, radius=0.018, mat_idx=3)
    bm_cyl(bm, (0.0, 0.0, 4.30), 0.14, 0.14, 0.18, segments=10, mat_idx=6)
    obj = add_bm_obj("BLDG_J2_Tin_alley", bm, mats)
    sign = add_sign_panel("J2_Bottle_Score", (4.2, -1.56, 0.90), (0.96, 0.48), pal["decal_j2"], rot_euler=(math.pi * 0.5, 0, math.pi))
    return export_ijkl_package("BLDG_J2_Tin_alley", "district_j", [obj, sign], render_sheet=render_sheet)


def build_j3_cold_store(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "concrete", "frost_steel", "dark_iron", "glass", "emit_blue", "rail_red", "galv_steel", "decal_j3")
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.22), (14.0, 10.0, 0.44), bevel=0.03, mat_idx=0)
    # Insulated frosted cold-store shell
    bm_box(bm, (0, -4.6, 2.8), (13.4, 0.36, 4.8), bevel=0.02, mat_idx=1)
    for side in (-1, 1):
        bm_box(bm, (side * 6.5, 0, 2.8), (0.36, 9.2, 4.8), bevel=0.02, mat_idx=1)
    # Front wall split around twin freezer bays + glass runner corridor
    bm_box(bm, (-4.5, 4.6, 2.8), (4.4, 0.36, 4.8), mat_idx=1)
    bm_box(bm, (4.5, 4.6, 2.8), (4.4, 0.36, 4.8), mat_idx=1)
    bm_box(bm, (0, 4.6, 4.15), (4.8, 0.36, 2.1), mat_idx=1)
    # Frosted sliding doors + red dual hand releases
    for dx in (-1.2, 1.2):
        bm_box(bm, (dx, 4.78, 1.85), (2.15, 0.16, 2.8), bevel=0.02, mat_idx=1)
        bm_box(bm, (dx - 0.72, 4.92, 1.65), (0.10, 0.14, 0.64), mat_idx=5)
    # Glass observation partition corridor
    bm_box(bm, (0, 1.6, 2.2), (6.4, 0.08, 2.8), mat_idx=3)
    for px in (-3.2, 0.0, 3.2):
        bm_box(bm, (px, 1.6, 2.2), (0.14, 0.16, 2.9), mat_idx=2)
    # Blue live pilot light above bay
    bm_cyl(bm, (0, 4.86, 3.62), 0.18, 0.18, 0.14, segments=14, rot=(math.pi * 0.5, 0, 0), mat_idx=4)
    # Corrugated roof + rooftop condenser units
    bm_corrugated_roof(bm, (0, 0, 5.40), 14.4, 10.6, pitch_y=0.06, ribs=26, mat_idx=6)
    for cx in (-3.5, 0.0, 3.5):
        bm_box(bm, (cx, -1.2, 6.08), (2.2, 1.8, 1.15), bevel=0.02, mat_idx=2)
        bm_cyl(bm, (cx, -1.2, 6.70), 0.58, 0.58, 0.10, segments=16, mat_idx=6)
    obj = add_bm_obj("BLDG_J3_Cold_store", bm, mats)
    sign = add_sign_panel("J3_Sign", (0, 4.84, 4.55), (3.8, 1.05), pal["decal_j3"], rot_euler=(math.pi * 0.5, 0, math.pi))
    return export_ijkl_package("BLDG_J3_Cold_store", "district_j", [obj, sign], render_sheet=render_sheet)


def build_j4_transformer_row(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "concrete", "market_brick", "dark_iron", "copper", "flour_timber", "emit_amber", "galv_steel", "decal_j4")
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.22), (14.5, 9.6, 0.44), bevel=0.03, mat_idx=0)
    # Two flanking substation brick bays connected overhead by attic plank
    for sx in (-4.4, 4.4):
        bm_box(bm, (sx, 0, 3.2), (5.0, 8.6, 5.6), bevel=0.02, mat_idx=1)
        bm_corrugated_roof(bm, (sx, 0, 6.18), 5.6, 9.4, pitch_y=0.08, ribs=14, mat_idx=6)
        # Copper finned transformer cores
        bm_box(bm, (sx, 2.2, 1.6), (2.2, 1.8, 2.4), bevel=0.02, mat_idx=2)
        for fx in (-0.8, -0.4, 0.0, 0.4, 0.8):
            bm_cyl(bm, (sx + fx, 2.2, 3.05), 0.14, 0.10, 0.65, segments=10, mat_idx=3)
    # Removable timber attic plank bridging cart lane at z=5.8 m
    bm_box(bm, (0, 0, 5.82), (4.2, 1.65, 0.14), bevel=0.015, mat_idx=4)
    bm_railing(bm, (-2.0, -0.78, 5.89), (2.0, -0.78, 5.89), height=0.95, posts=4, mat_idx=2)
    bm_railing(bm, (-2.0, 0.78, 5.89), (2.0, 0.78, 5.89), height=0.95, posts=4, mat_idx=2)
    # Twin ceramic feed paddles in courtyard
    for px in (-1.2, 1.2):
        bm_box(bm, (px, -2.6, 1.15), (0.36, 0.24, 1.45), bevel=0.012, mat_idx=2)
        bm_cyl(bm, (px, -2.42, 1.55), 0.14, 0.14, 0.12, segments=12, rot=(math.pi * 0.5, 0, 0), mat_idx=5)
    bm_catenary(bm, (-4.4, 2.2, 3.4), (4.4, 2.2, 3.4), sag=0.42, segs=16, radius=0.032, mat_idx=3)
    obj = add_bm_obj("BLDG_J4_Transformer_row", bm, mats)
    sign = add_sign_panel("J4_Sign", (0, -2.45, 2.25), (3.2, 0.90), pal["decal_j4"], rot_euler=(math.pi * 0.5, 0, math.pi))
    return export_ijkl_package("BLDG_J4_Transformer_row", "district_j", [obj, sign], render_sheet=render_sheet)


def build_j5_milk_stop(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "concrete", "market_brick", "galv_steel", "flour_timber", "dark_iron", "awning_orange", "white_ring")

    def extras(bm):
        # Striped milk churns outside front bay
        for cx in (-1.2, -0.6):
            bm_cyl(bm, (cx, 1.9, 0.62), 0.22, 0.18, 0.68, segments=14, mat_idx=6)
            bm_cyl(bm, (cx, 1.9, 0.98), 0.14, 0.14, 0.14, segments=14, mat_idx=5)

    obj = build_outpost_bay_2x4("BLDG_J5_Milk_stop", mats, 0, 1, 2, 3, 4, 5, 4, extra_fn=extras)
    return export_ijkl_package("BLDG_J5_Milk_stop", "district_j", [obj], render_sheet=render_sheet)


def build_j_props_and_homes(pal, render_sheet=False):
    recs = []
    # 6 J props
    props = [
        ("PROP_J_Bedding_Cart_Trolley", "district_j"),
        ("PROP_J_S03_Linked_Shutters_Tins", "district_j"),
        ("PROP_J_S04_Rain_Register_Rack", "district_j"),
        ("PROP_J_R02_Gutter_Elbow_Kit", "district_j"),
        ("PROP_J_J1_Display_Loaf_Drawer", "district_j"),
        ("PROP_J_J2_Bottle_Bin_Scorecard", "district_j"),
    ]
    for pid, cat in props:
        clear_scene()
        bm = bmesh.new()
        extra_objs = []
        if pid == "PROP_J_Bedding_Cart_Trolley":
            mats = _m(pal, "flour_timber", "dark_iron", "paper_cream", "awning_orange")
            bm_box(bm, (0, 0, 0.42), (2.1, 1.15, 0.10), bevel=0.015, mat_idx=0)
            bm_railing(bm, (-1.0, -0.52, 0.47), (1.0, -0.52, 0.47), height=0.65, posts=3, mat_idx=1)
            bm_railing(bm, (-1.0, 0.52, 0.47), (1.0, 0.52, 0.47), height=0.65, posts=3, mat_idx=1)
            for wx in (-0.75, 0.75):
                for wy in (-0.52, 0.52):
                    bm_cyl(bm, (wx, wy, 0.20), 0.20, 0.20, 0.08, segments=14, rot=(math.pi * 0.5, 0, 0), mat_idx=1)
            bm_box(bm, (0, 0, 0.72), (1.65, 0.90, 0.48), bevel=0.04, mat_idx=2)
            bm_box(bm, (0, 0, 1.00), (1.50, 0.84, 0.14), bevel=0.03, mat_idx=3)
        elif pid == "PROP_J_S03_Linked_Shutters_Tins":
            mats = _m(pal, "dark_iron", "galv_steel", "brass", "awning_orange")
            for i, sx in enumerate((-1.1, 0.0, 1.1)):
                bm_box(bm, (sx, 0, 0.95), (0.95, 0.12, 1.85), bevel=0.01, mat_idx=1)
                bm_box(bm, (sx + 0.30, 0.12, 0.88), (0.08, 0.14, 0.28), mat_idx=2)
            bm_box(bm, (0, 0.18, 0.88), (2.8, 0.05, 0.05), mat_idx=0)
            for tx in (-0.35, 0.0, 0.35):
                bm_cyl(bm, (tx, 0.35, 0.10), 0.08, 0.08, 0.18, segments=12, mat_idx=3)
        elif pid == "PROP_J_S04_Rain_Register_Rack":
            mats = _m(pal, "flour_timber", "paper_cream", "blue_cable", "dark_iron")
            for sx in (-0.75, 0.75):
                bm_box(bm, (sx, 0, 0.82), (0.08, 0.42, 1.62), mat_idx=0)
            for sz in (0.45, 0.85, 1.25):
                bm_box(bm, (0, 0, sz), (1.52, 0.38, 0.04), mat_idx=0)
            bm_box(bm, (-0.28, 0.02, 1.06), (0.42, 0.02, 0.56), mat_idx=1)
            bm_box(bm, (-0.28, 0.035, 0.94), (0.34, 0.01, 0.24), mat_idx=2)
            bm_box(bm, (0.35, 0.02, 0.65), (0.36, 0.06, 0.44), mat_idx=3)
        elif pid == "PROP_J_R02_Gutter_Elbow_Kit":
            mats = _m(pal, "galv_steel", "dark_iron", "emit_blue")
            bm_cyl(bm, (-0.45, 0, 0.18), 0.11, 0.11, 1.4, segments=14, rot=(0, math.pi * 0.5, 0), mat_idx=0)
            bm_cyl(bm, (0.28, 0, 0.48), 0.11, 0.11, 0.72, segments=14, mat_idx=0)
            bm_box(bm, (0.24, 0.12, 0.22), (0.08, 0.08, 0.04), mat_idx=2)
        elif pid == "PROP_J_J1_Display_Loaf_Drawer":
            mats = _m(pal, "flour_timber", "brass", "coach_wood", "paper_cream")
            bm_box(bm, (0, 0, 0.45), (1.20, 0.72, 0.88), bevel=0.015, mat_idx=0)
            bm_box(bm, (0, 0.24, 0.32), (0.96, 0.46, 0.22), bevel=0.01, mat_idx=2)
            bm_cyl(bm, (-0.24, 0, 0.96), 0.16, 0.12, 0.14, segments=12, mat_idx=2)
            bm_cyl(bm, (0.24, 0, 0.96), 0.08, 0.08, 0.14, segments=12, mat_idx=1)
        else:  # Bottle bin scorecard
            mats = _m(pal, "flour_timber", "safety_green", "glass", "decal_j2")
            bm_box(bm, (0, 0, 0.42), (1.35, 0.82, 0.82), bevel=0.015, mat_idx=0)
            bm_box(bm, (0, 0, 0.85), (1.42, 0.88, 0.08), mat_idx=1)
            for bx in (-0.3, 0.0, 0.3):
                bm_cyl(bm, (bx, 0, 0.98), 0.04, 0.04, 0.24, segments=10, mat_idx=2)
            extra_objs.append(add_sign_panel("J2_Card", (0, 0.44, 0.52), (0.92, 0.46), pal["decal_j2"], rot_euler=(math.pi * 0.5, 0, math.pi)))
        obj = add_bm_obj(pid, bm, mats)
        recs.append(export_ijkl_package(pid, cat, [obj] + extra_objs, render_sheet=render_sheet))

    # 6 J homes (Two-up cottages)
    home_defs = [
        ("HOME_J01_Baker_Flat", "market_brick", "awning_orange"),
        ("HOME_J02_Freezer_Mechanic", "frost_steel", "galv_steel"),
        ("HOME_J03_Bottle_Collector", "garden_plaster", "safety_green"),
        ("HOME_J04_Electrician_Village", "clinic_cream", "awning_orange"),
        ("HOME_J05_Market_Singer", "flour_timber", "awning_orange"),
        ("HOME_J06_Produce_Sellers", "market_brick", "flour_timber"),
    ]
    for hid, wkey, akey in home_defs:
        clear_scene()
        mats = _m(pal, "concrete", wkey, "galv_steel", "flour_timber", "dark_iron", akey, "glass")

        def interior(bm, _hid=hid):
            bm_box(bm, (-1.6, -1.2, 0.72), (1.2, 0.72, 0.88), bevel=0.015, mat_idx=3)
            bm_box(bm, (1.8, -1.3, 0.92), (0.85, 0.65, 1.28), bevel=0.015, mat_idx=5)

        obj = build_walkup_home_shell(hid, mats, 0, 1, 2, 3, 4, 5, 6, interior_fn=interior)
        recs.append(export_ijkl_package(hid, "homes", [obj], render_sheet=render_sheet))
    return recs


def main():
    render_sheet = "--no-sheet" not in sys.argv
    pal = build_ijkl_palette()
    recs = [
        build_j1_ration_hall(pal, render_sheet=render_sheet),
        build_j2_tin_alley(pal, render_sheet=render_sheet),
        build_j3_cold_store(pal, render_sheet=render_sheet),
        build_j4_transformer_row(pal, render_sheet=render_sheet),
        build_j5_milk_stop(pal, render_sheet=render_sheet),
    ]
    recs.extend(build_j_props_and_homes(pal, render_sheet=render_sheet))
    (EXPORTS_15 / "district_j_manifest.json").write_text(json.dumps(recs, indent=2))
    print(f"[District J] Exported {len(recs)} assets")


if __name__ == "__main__":
    main()
