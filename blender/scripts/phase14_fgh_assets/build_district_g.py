#!/usr/bin/env python3
"""Build & export all 15 District G (Crosswire) GLB assets — Iteration 2 upgraded silhouettes."""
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
    bm_catenary,
    bm_chair_legged,
    bm_cyl,
    bm_framed_window,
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
        _pick_mat(p, "plaster_peach"),     # 1: peach balcony plaster
        _pick_mat(p, "plaster_cream"),     # 2: cream trim
        _pick_mat(p, "ceramic_blue"),      # 3: blue ceramic insulators/loops
        _pick_mat(p, "steel_dark"),        # 4: dark structural steel
        _pick_mat(p, "steel_galv"),        # 5: galvanized grating/cage
        _pick_mat(p, "wood_warm"),         # 6: timber desk/chairs
        _pick_mat(p, "wood_dark"),         # 7: dark timber
        _pick_mat(p, "brass"),             # 8: bell cups / brass fittings
        _pick_mat(p, "paint_red"),         # 9: red danger/tomato accent
        _pick_mat(p, "glass_clear"),       # 10: glass
        _pick_mat(p, "emit_amber"),        # 11: ringing amber lamp
        _pick_mat(p, "emit_green"),        # 12: green landing shade
        _pick_mat(p, "decal_g2_patch"),    # 13: G2 phone patch sign
        _pick_mat(p, "decal_g3_bell"),     # 14: G3 intermittent doorbell
        _pick_mat(p, "cream_felt"),        # 15: envelopes / washing sheet
        _pick_mat(p, "safety_yellow"),     # 16: escape arrow / wedge
    ]


def build_g1_exchange_lift() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.16), (10.2, 8.8, 0.32), bevel=0.03, mat_idx=0)
    # 4 corner steel shaft towers + X-bracing bays
    for sx in (-2.2, 2.2):
        for sy in (-2.2, 2.2):
            bm_box(bm, (sx, sy, 4.3), (0.30, 0.30, 8.2), mat_idx=4)
    for tier in (0.4, 2.8, 5.2, 7.6):
        bm_strut(bm, (-2.2, -2.2, tier), (2.2, -2.2, tier), 0.08, mat_idx=4)
        bm_strut(bm, (-2.2, 2.2, tier), (2.2, 2.2, tier), 0.08, mat_idx=4)
        bm_strut(bm, (-2.2, -2.2, tier), (-2.2, 2.2, tier), 0.08, mat_idx=4)
        bm_strut(bm, (2.2, -2.2, tier), (2.2, 2.2, tier), 0.08, mat_idx=4)
    for tier in (0.4, 2.8, 5.2):
        bm_strut(bm, (-2.2, -2.2, tier), (2.2, -2.2, tier + 2.4), 0.05, mat_idx=4)
        bm_strut(bm, (2.2, -2.2, tier), (-2.2, -2.2, tier + 2.4), 0.05, mat_idx=4)
    # Perforated-floor lift cage enclosed on 3 sides + top canopy + sill-aligned gate
    bm_box(bm, (0, 0, 2.2), (3.8, 3.8, 0.16), mat_idx=5)
    bm_box(bm, (0, 0, 4.82), (3.8, 3.8, 0.12), mat_idx=5)
    for lx in (-1.8, 1.8):
        for ly in (-1.8, 1.8):
            bm_box(bm, (lx, ly, 3.55), (0.14, 0.14, 2.6), mat_idx=4)
    for bar_z in (2.6, 3.0, 3.4, 3.8, 4.2, 4.6):
        bm_strut(bm, (-1.8, -1.8, bar_z), (1.8, -1.8, bar_z), 0.025, mat_idx=5)
        bm_strut(bm, (-1.8, -1.8, bar_z), (-1.8, 1.8, bar_z), 0.025, mat_idx=5)
        bm_strut(bm, (1.8, -1.8, bar_z), (1.8, 1.8, bar_z), 0.025, mat_idx=5)
    bm_railing(bm, (-1.8, 1.8, 2.28), (1.8, 1.8, 2.28), height=1.1, posts=4, mat_idx=5)
    # Dual hoist cables to mechanical floor drum + sheaves + counterlamp
    bm_cyl(bm, (0, 0, 7.6), 0.72, 0.72, 2.4, segments=20, rot=(0, math.pi * 0.5, 0), mat_idx=4)
    for cx in (-0.85, 0.85):
        bm_strut(bm, (cx, 0, 4.88), (cx, 0, 7.45), 0.04, mat_idx=5)
        bm_torus(bm, (cx, 0, 7.6), 0.82, 0.08, major_seg=20, minor_seg=8, rot=(0, math.pi * 0.5, 0), mat_idx=8)
    bm_cyl(bm, (2.2, 2.4, 2.4), 0.18, 0.18, 0.32, segments=14, mat_idx=11)
    # Correctly oriented accessible stair landing wrapping east side (+Y)
    bm_staircase(bm, (3.8, -2.8, 0.32), (3.8, 2.8, 2.2), width=1.6, steps=10, mat_idx=5)
    bm_box(bm, (3.8, 3.4, 2.15), (1.8, 1.4, 0.16), mat_idx=5)
    obj = add_bm_obj("BLDG_G1_Exchange_lift", bm, m)
    return export_fgh_package("BLDG_G1_Exchange_lift", "district_g", [obj])


def build_g2_phone_bank() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.16), (11.6, 8.2, 0.32), bevel=0.03, mat_idx=0)
    # Enclosing rear + side walls + framed windows + roof beams
    bm_box(bm, (0, -3.9, 2.2), (11.6, 0.28, 4.0), mat_idx=1)
    bm_box(bm, (-5.65, 0, 2.2), (0.28, 7.8, 4.0), mat_idx=1)
    bm_box(bm, (5.65, 0, 2.2), (0.28, 7.8, 4.0), mat_idx=1)
    bm_framed_window(bm, (-5.80, 0.0, 2.0), width=2.2, height=1.4, rot_z=-math.pi * 0.5, m_frame=6, m_glass=10, m_mullion=4)
    bm_framed_window(bm, (5.80, 0.0, 2.0), width=2.2, height=1.4, rot_z=math.pi * 0.5, m_frame=6, m_glass=10, m_mullion=4)
    # Operator shelf + glass privacy screen + 3 numbered cords & distinct keyed plugs
    bm_box(bm, (-1.2, -2.4, 0.96), (5.8, 0.90, 0.10), mat_idx=6)
    bm_box(bm, (-1.2, -2.4, 0.62), (5.5, 0.72, 0.62), mat_idx=7)
    bm_box(bm, (-1.2, -2.85, 1.56), (5.8, 0.06, 1.12), mat_idx=10)
    for idx, cx in enumerate((-2.9, -1.2, 0.5)):
        bm_catenary(bm, (cx, -2.75, 1.65), (cx + 0.15, -2.1, 1.05), sag=0.22, segs=12, radius=0.025, mat_idx=3)
        bm_cyl(bm, (cx + 0.15, -2.1, 1.08), 0.045, 0.032, 0.16, segments=10, mat_idx=8)
        bm_cyl(bm, (cx, -2.75, 1.88), 0.11, 0.11, 0.14, segments=14, mat_idx=11)
        # Switch jack plate + dead bell on slot 2
        bm_box(bm, (cx, -2.80, 1.24), (0.36, 0.08, 0.24), mat_idx=4)
    bm_cyl(bm, (-1.2, -2.78, 2.18), 0.14, 0.08, 0.18, segments=16, mat_idx=8)
    # Clicking cupboard route map on left wall
    bm_box(bm, (-4.6, -3.55, 1.65), (1.35, 0.42, 1.85), bevel=0.02, mat_idx=7)
    bm_box(bm, (-1.2, -3.72, 2.65), (2.4, 0.06, 0.95), mat_idx=13)
    # Ringing kiosks with handset cradles + rotary dials
    for kx in (2.8, 4.4):
        bm_box(bm, (kx, -1.8, 1.45), (1.12, 1.12, 2.55), bevel=0.02, mat_idx=4)
        bm_box(bm, (kx, -1.22, 1.62), (0.82, 0.06, 1.25), mat_idx=10)
        bm_box(bm, (kx, -2.26, 1.38), (0.28, 0.18, 0.34), mat_idx=7)
        bm_cyl(bm, (kx, -2.14, 1.54), 0.03, 0.03, 0.24, segments=10, rot=(0, math.pi * 0.5, 0), mat_idx=4)
        bm_cyl(bm, (kx, -1.8, 2.86), 0.18, 0.18, 0.24, segments=14, mat_idx=11)
    # Dry cot
    bm_box(bm, (-4.0, 1.8, 0.52), (1.95, 0.88, 0.18), bevel=0.02, mat_idx=15)
    bm_box(bm, (-4.0, 1.8, 0.38), (2.0, 0.92, 0.10), mat_idx=4)
    # Roof + parapet trim
    bm_box(bm, (0, 0, 4.35), (12.1, 8.6, 0.28), mat_idx=2)
    bm_box(bm, (0, 4.2, 4.62), (12.1, 0.26, 0.36), mat_idx=1)
    obj = add_bm_obj("BLDG_G2_Phone_bank", bm, m)
    return export_fgh_package("BLDG_G2_Phone_bank", "district_g", [obj])


def build_g3_balcony_flats() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.16), (13.0, 8.6, 0.32), bevel=0.03, mat_idx=0)
    # Two-story peach apartment massing with parapet & roof vents
    bm_box(bm, (0, -1.8, 3.3), (12.2, 4.4, 6.2), bevel=0.03, mat_idx=1)
    bm_box(bm, (0, -1.8, 6.52), (12.5, 4.7, 0.28), mat_idx=2)
    # Mullioned apartment windows & doors on both floors
    for fz in (1.75, 4.75):
        for wx in (-4.2, -1.4, 1.4, 4.2):
            bm_framed_window(bm, (wx, 0.44, fz), width=1.18, height=1.22, rot_z=0.0, m_frame=7, m_glass=10, m_mullion=4)
            bm_framed_window(bm, (wx, -4.04, fz), width=1.08, height=1.02, rot_z=math.pi, m_frame=7, m_glass=10, m_mullion=4)
    # Open kitchen hatch to fire stair on east gable
    bm_box(bm, (6.12, -1.8, 4.45), (0.16, 1.2, 0.95), mat_idx=7)
    # Cantilevered balcony slabs + brackets + railings
    for fz in (3.25, 6.25):
        bm_box(bm, (0, 1.25, fz), (12.0, 1.85, 0.18), mat_idx=2)
        for bx in (-4.8, -2.4, 0.0, 2.4, 4.8):
            bm_strut(bm, (bx, 0.42, fz - 0.65), (bx, 2.05, fz - 0.08), 0.07, mat_idx=4)
        bm_railing(bm, (-5.8, 2.1, fz + 0.09), (5.8, 2.1, fz + 0.09), height=1.02, posts=7, mat_idx=4)
    # Sagging washing line across balconies + sheets
    bm_catenary(bm, (-4.8, 1.9, 5.2), (4.8, 1.9, 5.1), sag=0.45, segs=18, radius=0.018, mat_idx=4)
    for sx in (-2.2, 0.2, 2.4):
        bm_box(bm, (sx, 1.9, 4.55), (0.85, 0.04, 0.92), mat_idx=15)
    # Escape arrows + intermittent doorbell plaque
    bm_box(bm, (-3.6, 0.48, 1.85), (1.1, 0.06, 0.28), mat_idx=16)
    bm_box(bm, (3.2, 0.48, 1.65), (1.0, 0.06, 0.46), mat_idx=14)
    # Side fire stair oriented cleanly along -Y
    bm_staircase(bm, (6.9, 2.2, 0.32), (6.9, -2.6, 3.25), width=1.2, steps=12, mat_idx=4)
    obj = add_bm_obj("BLDG_G3_Balcony_flats", bm, m)
    return export_fgh_package("BLDG_G3_Balcony_flats", "district_g", [obj])


def build_g4_relay_tenement() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.16), (11.6, 7.8, 0.32), bevel=0.03, mat_idx=0)
    bm_box(bm, (0, -0.8, 3.2), (10.6, 5.2, 5.9), bevel=0.03, mat_idx=1)
    bm_box(bm, (0, -0.8, 6.26), (11.0, 5.6, 0.28), mat_idx=2)
    # Framed tenement windows + recessed entry door
    for fz in (1.7, 4.5):
        for wx in (-3.2, 0.0, 3.2):
            bm_framed_window(bm, (wx, 1.84, fz), width=1.1, height=1.1, rot_z=0.0, m_frame=7, m_glass=10, m_mullion=4)
            bm_framed_window(bm, (wx, -3.44, fz), width=1.0, height=1.0, rot_z=math.pi, m_frame=7, m_glass=10, m_mullion=4)
    # Chipped ribbed blue ceramic insulator rack on facade
    bm_box(bm, (0, 1.94, 4.8), (6.4, 0.18, 0.26), mat_idx=4)
    for ix in (-2.6, 0.0, 2.6):
        for ri in range(3):
            bm_cyl(bm, (ix, 2.12 + ri * 0.12, 4.8), 0.18 - ri * 0.02, 0.16 - ri * 0.02, 0.09, segments=16, rot=(math.pi * 0.5, 0, 0), mat_idx=3)
    bm_catenary(bm, (-2.6, 2.38, 4.8), (2.6, 2.38, 4.8), sag=0.34, segs=16, radius=0.03, mat_idx=4)
    # Dented cradle shelf & loose receiver
    bm_box(bm, (-1.8, 1.98, 1.45), (0.72, 0.36, 0.12), mat_idx=4)
    bm_cyl(bm, (-1.75, 2.06, 1.56), 0.04, 0.04, 0.28, segments=10, rot=(0, 1.15, 0.3), mat_idx=7)
    # Rear fire stair oriented along +Y
    bm_staircase(bm, (-5.9, -2.6, 0.32), (-5.9, 1.8, 3.2), width=1.15, steps=12, mat_idx=4)
    obj = add_bm_obj("BLDG_G4_Relay_tenement", bm, m)
    return export_fgh_package("BLDG_G4_Relay_tenement", "district_g", [obj])


def build_g5_splice_kiosk() -> dict:
    clear_scene()
    m = _mats()
    def _extra(bm: bmesh.types.BMesh):
        bm_catenary(bm, (-2.8, 2.2, 3.1), (2.8, 2.2, 3.1), sag=0.65, segs=18, radius=0.045, mat_idx=3)
        bm_staircase(bm, (4.3, 1.8, 0.28), (4.3, -1.8, 3.1), width=0.95, steps=10, mat_idx=5)
    obj = build_outpost_2bay("BLDG_G5_Splice_kiosk", m, 0, 1, 5, 4, 3, 6, 7, extra_fn=_extra)
    return export_fgh_package("BLDG_G5_Splice_kiosk", "district_g", [obj])


def _build_home(asset_id: str, interior_fn) -> dict:
    clear_scene()
    m = _mats()
    obj = build_walkup_home_shell(asset_id, m, 0, 1, 5, 6, 4, 3, 10, interior_fn=interior_fn)
    return export_fgh_package(asset_id, "homes", [obj])


def build_s11_wrong_number() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.14), (2.0, 0.28, 0.12), bevel=0.01, mat_idx=6)
    for i in range(6):
        bx = -0.75 + i * 0.30
        bz = 0.28 + (i % 2) * 0.08
        rot = (0.38, 0, 0) if i == 4 else (0, 0, 0)
        bm_cyl(bm, (bx, 0, bz), 0.10, 0.055, 0.18, segments=18, rot=rot, mat_idx=8)
        bm_cyl(bm, (bx, 0, bz + 0.12), 0.02, 0.02, 0.06, segments=8, rot=rot, mat_idx=4)
    bm_cyl(bm, (0.98, 0, 0.42), 0.16, 0.08, 0.18, segments=16, mat_idx=12)
    obj = add_bm_obj("PROP_G_S11_Wrong_Number", bm, m, uv_scale=2.0)
    return export_fgh_package("PROP_G_S11_Wrong_Number", "district_g", [obj])


def build_s12_wall_between_us() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    # Partition wall + baseboard + louvered opposite vent leaves + 3-hook overhead curtain + twin legged chairs
    bm_box(bm, (0, 0, 1.25), (2.8, 0.18, 2.4), mat_idx=1)
    bm_box(bm, (0, 0, 0.08), (2.84, 0.24, 0.16), mat_idx=7)
    bm_box(bm, (0, 0, 1.05), (0.76, 0.26, 0.50), mat_idx=4)
    for lv in range(5):
        bm_box(bm, (0, 0, 0.88 + lv * 0.085), (0.64, 0.28, 0.025), rot=(0.35, 0, 0), mat_idx=5)
    # 3-hook overhead curtain rail
    bm_cyl(bm, (0, 0, 2.15), 0.025, 0.025, 2.1, segments=10, rot=(0, math.pi * 0.5, 0), mat_idx=4)
    for hx in (-0.7, 0.0, 0.7):
        bm_torus(bm, (hx, 0, 2.15), 0.045, 0.01, major_seg=12, minor_seg=6, rot=(0, math.pi * 0.5, 0), mat_idx=8)
    for side in (-1, 1):
        bm_box(bm, (0.0, side * 0.26, 0.92), (0.26, 0.02, 0.18), mat_idx=15)
        bm_chair_legged(bm, (0.0, side * 0.96), rot_z=0.0 if side < 0 else math.pi, z_floor=0.0, m_wood=6)
    obj = add_bm_obj("PROP_G_S12_Wall_Between_Us", bm, m)
    return export_fgh_package("PROP_G_S12_Wall_Between_Us", "district_g", [obj])


def build_r08_insulator_housing() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.30), (0.58, 0.12, 0.56), bevel=0.015, mat_idx=4)
    for bx in (-0.22, 0.22):
        for bz in (0.08, 0.50):
            bm_cyl(bm, (bx, 0.07, bz), 0.022, 0.022, 0.04, segments=8, rot=(math.pi * 0.5, 0, 0), mat_idx=5)
    for z in (0.18, 0.30, 0.42):
        bm_cyl(bm, (0, 0.19, z), 0.15 - (z - 0.18) * 0.12, 0.12, 0.08, segments=18, rot=(math.pi * 0.5, 0, 0), mat_idx=3)
    obj = add_bm_obj("PROP_G_R08_Insulator_Housing", bm, m, uv_scale=2.0)
    return export_fgh_package("PROP_G_R08_Insulator_Housing", "district_g", [obj])


def build_figure_eight_truss() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    # Two-lobe figure-eight skywalk with FLAT walkable deck slabs, railings, 4-leg lattice pylons & ribbed insulators
    for lobe in (-1, 1):
        cx = lobe * 5.2
        bm_lattice_pylon(bm, (cx, 0, 0.0), width=1.6, height=9.6, tiers=5, mat_idx=4)
        for seg in range(16):
            a0 = (seg / 16.0) * math.pi * 2.0
            a1 = ((seg + 1) / 16.0) * math.pi * 2.0
            p0 = (cx + math.cos(a0) * 4.8, math.sin(a0) * 3.8, 9.8)
            p1 = (cx + math.cos(a1) * 4.8, math.sin(a1) * 3.8, 9.8)
            mid = ((p0[0] + p1[0]) * 0.5, (p0[1] + p1[1]) * 0.5, 9.8)
            yaw = math.atan2(p1[1] - p0[1], p1[0] - p0[0])
            slen = math.hypot(p1[0] - p0[0], p1[1] - p0[1]) * 1.12
            bm_box(bm, mid, (slen, 1.35, 0.18), rot=(0, 0, yaw), mat_idx=5)
            bm_strut(bm, (p0[0], p0[1], 10.9), (p1[0], p1[1], 10.9), 0.06, mat_idx=4)
            bm_strut(bm, p0, (p0[0], p0[1], 10.9), 0.045, mat_idx=4)
        for ri in range(3):
            bm_cyl(bm, (cx, 0, 9.85 + ri * 0.18), 0.28 - ri * 0.04, 0.24 - ri * 0.04, 0.12, segments=16, mat_idx=3)
    bm_catenary(bm, (-5.2, 3.8, 9.4), (5.2, 3.8, 9.4), sag=1.2, segs=18, radius=0.055, mat_idx=3)
    bm_catenary(bm, (-5.2, -3.8, 9.4), (5.2, -3.8, 9.4), sag=1.2, segs=18, radius=0.055, mat_idx=3)
    obj = add_bm_obj("PROP_G_Figure_Eight_Balcony_Truss", bm, m)
    return export_fgh_package("PROP_G_Figure_Eight_Balcony_Truss", "district_g", [obj])


def main() -> None:
    records = [
        build_g1_exchange_lift(),
        build_g2_phone_bank(),
        build_g3_balcony_flats(),
        build_g4_relay_tenement(),
        build_g5_splice_kiosk(),
        _build_home("HOME_G01_Twin_Chairs_Vent", lambda bm: (
            bm_chair_legged(bm, (-0.95, -1.4), rot_z=math.pi * 0.5, m_wood=6),
            bm_chair_legged(bm, (0.95, -1.4), rot_z=-math.pi * 0.5, m_wood=6),
            bm_box(bm, (0, -2.35, 1.35), (0.68, 0.14, 0.46), mat_idx=4),
        )),
        _build_home("HOME_G02_Cable_Offcut_Coasters", lambda bm: (
            bm_table_legged(bm, (0, -1.2), 1.35, 0.74, 0.86, 0.28, m_top=6, m_leg=7),
            bm_torus(bm, (-0.28, -1.2, 0.89), 0.09, 0.025, major_seg=16, minor_seg=8, mat_idx=3),
            bm_torus(bm, (0.28, -1.2, 0.89), 0.09, 0.025, major_seg=16, minor_seg=8, mat_idx=3),
        )),
        _build_home("HOME_G03_Slippers_Call_Wedge", lambda bm: (
            bm_box(bm, (-0.22, 0.8, 0.31), (0.14, 0.28, 0.06), bevel=0.02, mat_idx=15),
            bm_box(bm, (0.22, 0.8, 0.31), (0.14, 0.28, 0.06), bevel=0.02, mat_idx=15),
            bm_box(bm, (0.0, 2.1, 0.34), (0.22, 0.14, 0.12), rot=(0.28, 0, 0), mat_idx=16),
            bm_chair_legged(bm, (-1.6, -1.1), rot_z=0.3, m_wood=6),
        )),
        _build_home("HOME_G04_Cup_String_Phone", lambda bm: (
            bm_table_legged(bm, (0, -1.4), 2.4, 0.72, 0.84, 0.28, m_top=6, m_leg=7),
            bm_cyl(bm, (-1.05, -1.4, 0.90), 0.06, 0.045, 0.12, segments=12, mat_idx=15),
            bm_cyl(bm, (1.05, -1.4, 0.90), 0.06, 0.045, 0.12, segments=12, mat_idx=15),
            bm_catenary(bm, (-1.05, -1.4, 0.92), (1.05, -1.4, 0.92), sag=0.14, segs=12, radius=0.008, mat_idx=16),
        )),
        _build_home("HOME_G05_Roof_Glazing_Tomatoes", lambda bm: (
            bm_cyl(bm, (-0.8, -1.2, 0.42), 0.12, 0.12, 0.16, segments=12, mat_idx=9),
            bm_cyl(bm, (-0.4, -1.0, 0.40), 0.10, 0.10, 0.14, segments=12, mat_idx=9),
            bm_cyl(bm, (-0.6, -1.35, 0.40), 0.11, 0.11, 0.14, segments=12, mat_idx=9),
            bm_cyl(bm, (1.2, -1.3, 0.65), 0.36, 0.36, 0.86, segments=18, rot=(0, math.pi * 0.5, 0), mat_idx=5),
        )),
        _build_home("HOME_G06_Scorched_Press_Card", lambda bm: (
            bm_table_legged(bm, (0, -1.2), 1.2, 0.68, 0.84, 0.28, m_top=6, m_leg=7),
            bm_box(bm, (0, -1.2, 0.86), (0.34, 0.22, 0.02), mat_idx=7),
            bm_chair_legged(bm, (0, -0.45), rot_z=math.pi, m_wood=6),
        )),
        build_s11_wrong_number(),
        build_s12_wall_between_us(),
        build_r08_insulator_housing(),
        build_figure_eight_truss(),
    ]
    (EXPORTS_14 / "district_g_manifest.json").write_text(json.dumps(records, indent=2))
    print(f"District G complete: {len(records)} GLBs")


if __name__ == "__main__":
    main()
