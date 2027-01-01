#!/usr/bin/env python3
"""Build Phase 15 District K (Rail End) landmarks, outpost, 6 homes, boss/rail rigs & story props."""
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
    bm_box,
    bm_catenary,
    bm_corrugated_roof,
    bm_cyl,
    bm_framed_window,
    bm_ibeam,
    bm_ladder,
    bm_lattice_pylon,
    bm_railing,
    bm_staircase,
    bm_strut,
    bm_torus,
    build_ijkl_palette,
    build_outpost_bay_2x4,
    build_walkup_home_shell,
    clear_scene,
    export_ijkl_package,
)


def _m(pal, *keys):
    return [pal[k] for k in keys]


def _add_track_pair(bm, y_center: float, length: float, m_ballast: int, m_rail: int, m_tie: int, z0: float = 0.0):
    bm_box(bm, (0, y_center, z0 + 0.12), (length, 2.8, 0.24), bevel=0.04, mat_idx=m_ballast)
    n_ties = max(int(length / 0.8), 4)
    for i in range(n_ties):
        tx = -length * 0.5 + (i + 0.5) * (length / n_ties)
        bm_box(bm, (tx, y_center, z0 + 0.26), (0.22, 2.3, 0.12), mat_idx=m_tie)
    for ry in (-0.7175, 0.7175):  # 1.435 m standard gauge
        bm_box(bm, (0, y_center + ry, z0 + 0.36), (length, 0.10, 0.14), mat_idx=m_rail)


def build_k1_ticket_office(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "concrete", "galv_steel", "coach_wood", "dark_iron", "rail_red", "glass", "brass", "paper_cream", "decal_k1")
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.22), (10.8, 7.6, 0.44), bevel=0.03, mat_idx=0)
    # Brick-trimmed galvanized ticket hall
    bm_box(bm, (0, -3.4, 2.35), (10.2, 0.34, 3.8), bevel=0.02, mat_idx=1)
    for side in (-1, 1):
        bm_box(bm, (side * 4.95, 0, 2.35), (0.34, 6.8, 3.8), bevel=0.02, mat_idx=1)
    # Front wall with hinged ticket pane opening & stencil queue
    bm_box(bm, (-3.1, 3.4, 2.35), (3.8, 0.34, 3.8), mat_idx=1)
    bm_box(bm, (3.1, 3.4, 2.35), (3.8, 0.34, 3.8), mat_idx=1)
    bm_box(bm, (0, 3.4, 0.96), (2.5, 0.34, 1.05), mat_idx=2)
    bm_box(bm, (0, 3.4, 3.48), (2.5, 0.34, 1.56), mat_idx=1)
    bm_framed_window(bm, (0, 3.55, 2.08), width=2.1, height=1.22, rot_z=0.0, m_frame=3, m_glass=5, m_mullion=6)
    # Schedule board hiding rear coal chute
    bm_box(bm, (-3.2, -3.72, 1.85), (2.4, 0.14, 1.85), bevel=0.015, mat_idx=3)
    bm_box(bm, (-3.2, -4.10, 0.72), (1.8, 1.0, 0.64), rot=(-0.28, 0, 0), bevel=0.015, mat_idx=3)
    # Tethered brass punch on ticket counter
    bm_box(bm, (0.0, 3.72, 1.46), (2.4, 0.54, 0.08), bevel=0.01, mat_idx=2)
    bm_cyl(bm, (0.55, 3.80, 1.56), 0.06, 0.06, 0.14, segments=10, mat_idx=6)
    bm_catenary(bm, (0.55, 3.80, 1.54), (0.85, 3.60, 1.48), sag=0.12, segs=10, radius=0.01, mat_idx=3)
    # Corrugated roof with red fascia eaves
    bm_corrugated_roof(bm, (0, 0, 4.48), 11.4, 8.6, pitch_y=0.12, ribs=22, mat_idx=1)
    bm_box(bm, (0, 4.25, 4.10), (11.4, 0.12, 0.28), mat_idx=4)
    obj = add_bm_obj("BLDG_K1_Ticket_office", bm, mats)
    sign = add_sign_panel("K1_Sign", (0, 3.62, 3.78), (3.4, 0.92), pal["decal_k1"], rot_euler=(math.pi * 0.5, 0, math.pi))
    return export_ijkl_package("BLDG_K1_Ticket_office", "district_k", [obj, sign], render_sheet=render_sheet)


def build_k2_coach_shed(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "concrete", "galv_steel", "dark_iron", "ballast_grease", "coach_wood", "rail_red", "emit_amber", "decal_k2")
    bm = bmesh.new()
    # Apron foundation & twin standard-gauge rail pits
    bm_box(bm, (0, 0, 0.20), (22.0, 12.6, 0.40), bevel=0.03, mat_idx=0)
    _add_track_pair(bm, -2.4, 21.4, 3, 2, 4, z0=0.40)
    _add_track_pair(bm, 2.4, 21.4, 3, 2, 4, z0=0.40)
    # Steel portal bents supporting open-ended shed
    for px in (-9.6, -4.8, 0.0, 4.8, 9.6):
        for py in (-5.6, 5.6):
            bm_ibeam(bm, (px, py, 0.40), (px, py, 6.2), h=0.32, w=0.22, t=0.03, mat_idx=2)
        bm_ibeam(bm, (px, -5.6, 6.2), (px, 5.6, 6.8), h=0.36, w=0.22, t=0.03, mat_idx=2)
    bm_corrugated_roof(bm, (0, 0, 7.02), 22.8, 12.8, pitch_y=0.054, ribs=34, mat_idx=1)
    # Cladding side walls with amber overhead bay lights
    for py in (-5.6, 5.6):
        bm_box(bm, (0, py, 3.2), (21.6, 0.24, 5.6), mat_idx=1)
    for lx in (-6.0, 0.0, 6.0):
        bm_box(bm, (lx, 0, 6.2), (1.4, 0.36, 0.16), mat_idx=6)
    # 6 bays x 8 seats = 48 numbered wooden bench seats along inspection platform
    bm_box(bm, (0, -4.75, 0.85), (18.6, 1.5, 0.9), bevel=0.02, mat_idx=0)
    for bay in range(6):
        bx = -7.5 + bay * 3.0
        for row in range(2):
            for s in range(4):
                bm_box(bm, (bx - 0.9 + s * 0.6, -4.55 - row * 0.42, 1.48), (0.48, 0.32, 0.10), bevel=0.01, mat_idx=4)
                bm_box(bm, (bx - 0.9 + s * 0.6, -4.68 - row * 0.42, 1.72), (0.48, 0.08, 0.38), bevel=0.01, mat_idx=5)
    obj = add_bm_obj("BLDG_K2_Coach_shed", bm, mats)
    sign = add_sign_panel("K2_Sign", (0, -5.78, 5.2), (4.6, 1.25), pal["decal_k2"], rot_euler=(math.pi * 0.5, 0, 0))
    return export_ijkl_package("BLDG_K2_Coach_shed", "district_k", [obj, sign], render_sheet=render_sheet)


def build_k3_baggage_room(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "concrete", "galv_steel", "rail_red", "dark_iron", "coach_wood", "glass", "decal_k3")
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.22), (14.4, 10.2, 0.44), bevel=0.03, mat_idx=0)
    bm_box(bm, (0, -4.7, 2.75), (13.8, 0.32, 4.6), bevel=0.02, mat_idx=1)
    for side in (-1, 1):
        bm_box(bm, (side * 6.75, 0, 2.75), (0.32, 9.4, 4.6), bevel=0.02, mat_idx=1)
    bm_box(bm, (-4.6, 4.7, 2.75), (4.6, 0.32, 4.6), mat_idx=1)
    bm_box(bm, (4.6, 4.7, 2.75), (4.6, 0.32, 4.6), mat_idx=1)
    bm_box(bm, (0, 4.7, 4.15), (4.8, 0.32, 1.8), mat_idx=1)
    bm_corrugated_roof(bm, (0, 0, 5.25), 14.8, 10.8, pitch_y=0.08, ribs=26, mat_idx=1)
    # Curved baggage carousel bending around central copy desk
    for i in range(12):
        ang = math.pi * (i / 11.0)
        cx, cy = math.cos(ang) * 3.6, math.sin(ang) * 2.4 - 0.8
        bm_box(bm, (cx, cy, 0.82), (1.05, 0.92, 0.72), rot=(0, 0, ang), bevel=0.015, mat_idx=3)
    # Copy desk & red suitcase on low lost-property drawer
    bm_box(bm, (0, -0.6, 0.86), (2.2, 1.2, 0.82), bevel=0.015, mat_idx=4)
    bm_box(bm, (-4.4, -2.8, 0.62), (1.3, 0.75, 0.36), bevel=0.012, mat_idx=4)
    bm_box(bm, (-4.4, -2.8, 0.98), (0.82, 0.56, 0.28), bevel=0.02, mat_idx=2)
    obj = add_bm_obj("BLDG_K3_Baggage_room", bm, mats)
    sign = add_sign_panel("K3_Sign", (0, 4.92, 4.35), (3.8, 1.0), pal["decal_k3"], rot_euler=(math.pi * 0.5, 0, math.pi))
    return export_ijkl_package("BLDG_K3_Baggage_room", "district_k", [obj, sign], render_sheet=render_sheet)


def build_k4_dispatch_perch(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "concrete", "dark_iron", "galv_steel", "glass", "rail_red", "emit_amber", "emit_green", "coach_wood", "decal_k4")
    bm = bmesh.new()
    # Elevated control tower on 4-leg steel lattice frame spanning over crawl gap
    bm_box(bm, (0, 0, 0.22), (8.6, 7.2, 0.44), bevel=0.03, mat_idx=0)
    bm_lattice_pylon(bm, (-2.6, -1.8, 0.44), width=1.2, height=4.8, tiers=3, mat_idx=1)
    bm_lattice_pylon(bm, (2.6, -1.8, 0.44), width=1.2, height=4.8, tiers=3, mat_idx=1)
    bm_lattice_pylon(bm, (-2.6, 1.8, 0.44), width=1.2, height=4.8, tiers=3, mat_idx=1)
    bm_lattice_pylon(bm, (2.6, 1.8, 0.44), width=1.2, height=4.8, tiers=3, mat_idx=1)
    # Cab deck + wraparound glass sight booth
    bm_box(bm, (0, 0, 5.4), (7.6, 5.8, 0.36), bevel=0.02, mat_idx=1)
    bm_box(bm, (0, 0, 6.2), (7.2, 5.4, 1.25), bevel=0.02, mat_idx=2)
    bm_box(bm, (0, 0, 7.45), (7.0, 5.2, 1.25), mat_idx=3)
    for px in (-3.5, 0.0, 3.5):
        for py in (-2.6, 2.6):
            bm_box(bm, (px, py, 7.45), (0.16, 0.16, 1.38), mat_idx=1)
    bm_corrugated_roof(bm, (0, 0, 8.28), 8.2, 6.4, pitch_y=0.08, ribs=18, mat_idx=2)
    # Opposite signal levers + amber/green lamps
    for lx, m_lamp in ((-1.6, 5), (1.6, 6)):
        bm_box(bm, (lx, 2.1, 6.35), (0.16, 0.16, 1.1), rot=(0.25, 0, 0), mat_idx=4)
        bm_cyl(bm, (lx * 1.8, 2.95, 8.02), 0.20, 0.20, 0.18, segments=12, rot=(math.pi * 0.5, 0, 0), mat_idx=m_lamp)
    # Access stair down east flank
    bm_staircase(bm, (4.0, -3.0, 0.44), (4.0, 1.8, 5.4), width=1.2, steps=12, mat_idx=1)
    # Twin striped baggage stops at base
    for sx in (-3.6, 3.6):
        bm_box(bm, (sx, 4.6, 0.72), (1.4, 0.9, 1.0), bevel=0.02, mat_idx=4)
    obj = add_bm_obj("BLDG_K4_Dispatch_perch", bm, mats)
    sign = add_sign_panel("K4_Sign", (0, 2.76, 6.22), (3.4, 0.92), pal["decal_k4"], rot_euler=(math.pi * 0.5, 0, math.pi))
    return export_ijkl_package("BLDG_K4_Dispatch_perch", "district_k", [obj, sign], render_sheet=render_sheet)


def build_k5_signal_hut(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "concrete", "galv_steel", "dark_iron", "coach_wood", "rail_red", "emit_amber", "dark_iron")

    def extras(bm):
        # Crossed signal warning boards on east mast
        bm_cyl(bm, (4.3, 1.2, 2.3), 0.08, 0.08, 4.6, segments=10, mat_idx=2)
        bm_box(bm, (4.3, 1.32, 3.85), (1.5, 0.08, 0.22), rot=(0, 0.65, 0), mat_idx=4)
        bm_box(bm, (4.3, 1.34, 3.85), (1.5, 0.08, 0.22), rot=(0, -0.65, 0), mat_idx=4)

    obj = build_outpost_bay_2x4("BLDG_K5_Signal_hut", mats, 0, 1, 2, 3, 2, 4, 2, extra_fn=extras)
    return export_ijkl_package("BLDG_K5_Signal_hut", "district_k", [obj], render_sheet=render_sheet)


def build_k_props_and_homes(pal, render_sheet=False):
    recs = []
    prop_ids = [
        "PROP_K_B01_Yard_Arena_Rig",
        "PROP_K_B07_Test_Wagon_Rig",
        "PROP_K_Brake_Car_Mechanism",
        "PROP_K_Washout_Bridge_Vista",
        "PROP_K_S05_StopMarks_Governor",
        "PROP_K_S06_Green_Flags_Kit",
        "PROP_K_K3_Stamp_Carousel_Spur",
        "PROP_K_K4_ShortLine_Board",
    ]
    for pid in prop_ids:
        clear_scene()
        bm = bmesh.new()
        extra = []
        if pid == "PROP_K_B01_Yard_Arena_Rig":
            mats = _m(pal, "ballast_grease", "dark_iron", "coach_wood", "rail_red", "emit_amber", "concrete")
            _add_track_pair(bm, 0.0, 24.0, 0, 1, 2)
            for sx in (-10.0, 10.0):
                bm_box(bm, (sx, 0, 0.95), (1.4, 2.8, 1.4), bevel=0.03, mat_idx=3)
                bm_cyl(bm, (sx, 1.2, 2.2), 0.22, 0.22, 0.20, segments=12, mat_idx=4)
            for py in (-4.4, 4.4):
                bm_box(bm, (0, py, 0.72), (24.0, 2.6, 0.92), bevel=0.02, mat_idx=5)
        elif pid == "PROP_K_B07_Test_Wagon_Rig":
            mats = _m(pal, "dark_iron", "galv_steel", "white_ring", "rail_red", "ochre_rope")
            bm_box(bm, (0, 0, 0.92), (9.6, 2.8, 0.36), bevel=0.02, mat_idx=0)
            bm_box(bm, (0, 0, 1.12), (9.4, 0.14, 0.04), mat_idx=2)
            bm_railing(bm, (-4.6, -1.32, 1.10), (4.6, -1.32, 1.10), height=1.05, posts=6, mat_idx=1)
            bm_railing(bm, (-4.6, 1.32, 1.10), (4.6, 1.32, 1.10), height=1.05, posts=6, mat_idx=1)
            for wx in (-3.2, -1.8, 1.8, 3.2):
                for wy in (-0.82, 0.82):
                    bm_cyl(bm, (wx, wy, 0.42), 0.42, 0.42, 0.14, segments=16, rot=(math.pi * 0.5, 0, 0), mat_idx=0)
            bm_torus(bm, (4.85, 0, 1.25), 0.22, 0.05, segs_maj=14, segs_min=6, mat_idx=3)
            bm_catenary(bm, (-2.8, 0, 1.35), (2.8, 0, 1.35), sag=0.22, segs=12, radius=0.03, mat_idx=4)
        elif pid == "PROP_K_Brake_Car_Mechanism":
            mats = _m(pal, "dark_iron", "brass", "rail_red", "galv_steel")
            bm_box(bm, (0, 0, 0.12), (4.8, 2.6, 0.24), mat_idx=0)
            for rx in (-1.4, 0.0, 1.4):
                bm_torus(bm, (rx, 0, 1.12), 0.46, 0.06, segs_maj=18, segs_min=8, rot=(math.pi * 0.5, 0, 0), mat_idx=1)
                bm_box(bm, (rx, 0, 0.65), (0.24, 1.8, 0.90), bevel=0.015, mat_idx=3)
            bm_strut(bm, (-1.8, 0.4, 1.12), (1.8, 0.4, 1.12), r=0.05, mat_idx=2)
        elif pid == "PROP_K_Washout_Bridge_Vista":
            mats = _m(pal, "concrete", "dark_iron", "ballast_grease", "rail_red")
            bm_box(bm, (-8.5, 0, 2.6), (9.0, 4.2, 5.2), bevel=0.04, mat_idx=0)
            bm_box(bm, (9.5, 0, 2.2), (8.0, 4.2, 4.4), bevel=0.04, mat_idx=0)
            bm_ibeam(bm, (-4.2, -1.6, 5.35), (1.6, -1.6, 4.15), h=0.55, w=0.28, t=0.04, mat_idx=1)
            bm_ibeam(bm, (-4.2, 1.6, 5.35), (1.2, 1.6, 3.85), h=0.55, w=0.28, t=0.04, mat_idx=1)
            bm_box(bm, (-3.6, 0, 5.45), (3.6, 3.8, 0.18), rot=(0, 0.18, 0), mat_idx=3)
        elif pid == "PROP_K_S05_StopMarks_Governor":
            mats = _m(pal, "concrete", "white_ring", "rail_red", "brass", "dark_iron")
            bm_box(bm, (0, 0, 0.08), (4.2, 2.4, 0.16), mat_idx=0)
            for mx in (-0.45, 0.45):
                bm_box(bm, (mx, 0, 0.175), (0.16, 1.9, 0.03), mat_idx=1)
            bm_box(bm, (0, 0, 0.62), (1.2, 0.85, 0.48), bevel=0.015, mat_idx=2)
            bm_cyl(bm, (0, 0.48, 0.68), 0.18, 0.18, 0.08, segments=14, rot=(math.pi * 0.5, 0, 0), mat_idx=3)
        elif pid == "PROP_K_S06_Green_Flags_Kit":
            mats = _m(pal, "safety_green", "coach_wood", "white_ring", "dark_iron")
            bm_box(bm, (0, 0, 0.24), (1.0, 0.62, 0.48), bevel=0.02, mat_idx=3)
            for fx in (-0.28, 0.28):
                bm_cyl(bm, (fx, 0, 0.88), 0.025, 0.025, 1.1, segments=8, mat_idx=1)
                bm_box(bm, (fx + 0.18, 0, 1.24), (0.36, 0.02, 0.28), mat_idx=0)
            bm_box(bm, (-0.12, 0.22, 0.54), (0.28, 0.14, 0.12), bevel=0.02, mat_idx=2)
        elif pid == "PROP_K_K3_Stamp_Carousel_Spur":
            mats = _m(pal, "dark_iron", "rail_red", "brass", "coach_wood", "decal_k3")
            bm_cyl(bm, (0, 0, 0.04), 0.78, 0.84, 0.08, segments=20, mat_idx=0)
            bm_cyl(bm, (0, 0, 0.22), 0.42, 0.46, 0.34, segments=16, mat_idx=3)
            bm_cyl(bm, (0, 0, 0.45), 1.6, 1.6, 0.24, segments=20, mat_idx=0)
            bm_box(bm, (0.65, 0, 0.72), (0.72, 0.48, 0.30), bevel=0.02, mat_idx=1)
            bm_cyl(bm, (-0.45, 0.35, 0.68), 0.12, 0.12, 0.24, segments=12, mat_idx=2)
            extra.append(add_sign_panel("K3_Spur", (0, 1.64, 0.68), (1.1, 0.48), pal["decal_k3"], rot_euler=(math.pi * 0.5, 0, math.pi)))
        else:  # Short line 3x3 board
            mats = _m(pal, "coach_wood", "dark_iron", "brass", "rail_red")
            bm_box(bm, (0, 0, 0.44), (1.2, 1.2, 0.10), bevel=0.015, mat_idx=0)
            for gx in (-0.36, 0.0, 0.36):
                for gy in (-0.36, 0.0, 0.36):
                    bm_box(bm, (gx, gy, 0.52), (0.30, 0.30, 0.06), bevel=0.01, mat_idx=1)
                    bm_torus(bm, (gx, gy, 0.56), 0.10, 0.022, segs_maj=12, segs_min=6, mat_idx=2 if (gx + gy) == 0 else 3)
        obj = add_bm_obj(pid, bm, mats)
        recs.append(export_ijkl_package(pid, "district_k", [obj] + extra, render_sheet=render_sheet))

    home_defs = [
        ("HOME_K01_Brake_Crew", "galv_steel", "rail_red"),
        ("HOME_K02_Ticket_Inspector", "coach_wood", "rail_red"),
        ("HOME_K03_Flag_Stitcher", "galv_steel", "safety_green"),
        ("HOME_K04_Porter_Family", "concrete", "rail_red"),
        ("HOME_K05_Wagon_Cleaner", "ballast_grease", "galv_steel"),
        ("HOME_K06_Telegraph_Clerk", "galv_steel", "brass"),
    ]
    for hid, wkey, akey in home_defs:
        clear_scene()
        mats = _m(pal, "concrete", wkey, "dark_iron", "coach_wood", "dark_iron", akey, "glass")

        def interior(bm):
            bm_box(bm, (-1.6, -1.2, 0.72), (1.3, 0.72, 0.88), bevel=0.015, mat_idx=3)
            bm_box(bm, (1.8, -1.2, 0.62), (0.95, 0.68, 0.72), bevel=0.015, mat_idx=5)

        obj = build_walkup_home_shell(hid, mats, 0, 1, 2, 3, 4, 5, 6, interior_fn=interior)
        recs.append(export_ijkl_package(hid, "homes", [obj], render_sheet=render_sheet))
    return recs


def main():
    render_sheet = "--no-sheet" not in sys.argv
    pal = build_ijkl_palette()
    recs = [
        build_k1_ticket_office(pal, render_sheet=render_sheet),
        build_k2_coach_shed(pal, render_sheet=render_sheet),
        build_k3_baggage_room(pal, render_sheet=render_sheet),
        build_k4_dispatch_perch(pal, render_sheet=render_sheet),
        build_k5_signal_hut(pal, render_sheet=render_sheet),
    ]
    recs.extend(build_k_props_and_homes(pal, render_sheet=render_sheet))
    (EXPORTS_15 / "district_k_manifest.json").write_text(json.dumps(recs, indent=2))
    print(f"[District K] Exported {len(recs)} assets")


if __name__ == "__main__":
    main()
