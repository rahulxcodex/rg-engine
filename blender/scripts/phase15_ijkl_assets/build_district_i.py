#!/usr/bin/env python3
"""Build Phase 15 District I (West Road) missing hero assets, props & authored I01 cottage.

Only creates assets absent from blender/exports/phase07_buildings/ (which already holds
ART09 I1, ART11 I4, ART12 I3, ART13 I5, and ART14-ART18 I02-I06 as real GLBs).
"""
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
    bm_chair_legged,
    bm_corrugated_roof,
    bm_cyl,
    bm_framed_window,
    bm_ladder,
    bm_pa_horn_flare,
    bm_prism_gable,
    bm_railing,
    bm_strut,
    bm_table_legged,
    bm_torus,
    build_ijkl_palette,
    build_walkup_home_shell,
    clear_scene,
    export_ijkl_package,
    smart_box_uv_unassigned,
)


def _m(pal, *keys):
    return [pal[k] for k in keys]


def build_i2_sector07_pad(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "asphalt_wet", "concrete", "dark_iron", "safety_green", "cream_phone", "emit_amber", "white_ring", "decal_helipad", "decal_i2_board")
    bm = bmesh.new()
    # Wet slate asphalt octagon pad with chamfered perimeter curb
    bm_cyl(bm, (0, 0, 0.08), 11.0, 11.2, 0.16, segments=24, mat_idx=0)
    for k in range(12):
        ang = k * (math.pi * 2.0 / 12.0)
        bm_box(bm, (math.cos(ang) * 10.6, math.sin(ang) * 10.6, 0.22), (3.4, 0.38, 0.26), rot=(0, 0, ang + math.pi * 0.5), bevel=0.02, mat_idx=1)
    # 4 corner low jersey barriers & amber perimeter beacons
    for bx, by, rot_z in [(-8.2, -3.5, 0.2), (8.2, -3.5, -0.2), (-6.8, 6.2, 0.5), (6.8, 6.2, -0.5)]:
        bm_box(bm, (bx, by, 0.28), (3.2, 0.72, 0.28), rot=(0, 0, rot_z), bevel=0.02, mat_idx=1)
        bm_box(bm, (bx, by, 0.62), (3.2, 0.42, 0.48), rot=(0, 0, rot_z), bevel=0.02, mat_idx=1)
        bm_box(bm, (bx, by, 0.90), (2.8, 0.22, 0.10), rot=(0, 0, rot_z), bevel=0.01, mat_idx=5)
    # Field phone post with crank handle & green enamel box
    bm_box(bm, (-7.6, -2.1, 0.85), (0.16, 0.16, 1.54), mat_idx=2)
    bm_box(bm, (-7.6, -1.96, 1.28), (0.42, 0.26, 0.52), bevel=0.015, mat_idx=3)
    bm_box(bm, (-7.35, -1.94, 1.26), (0.08, 0.08, 0.24), rot=(0.4, 0, 0), mat_idx=4)
    bm_cyl(bm, (-7.6, -1.82, 1.40), 0.05, 0.05, 0.18, segments=10, rot=(math.pi * 0.5, 0, 0), mat_idx=4)
    # Folding cot tucked behind west jersey barrier
    bm_box(bm, (-8.8, -4.6, 0.46), (1.92, 0.74, 0.08), rot=(0, 0, 0.2), bevel=0.015, mat_idx=6)
    for lx in (-0.82, 0.82):
        for ly in (-0.30, 0.30):
            bm_cyl(bm, (-8.8 + lx, -4.6 + ly, 0.25), 0.025, 0.025, 0.42, segments=6, mat_idx=2)
    # Weather-board stand on east gap
    for sx in (7.4, 8.8):
        bm_box(bm, (sx, 1.8, 1.0), (0.10, 0.10, 1.84), mat_idx=2)
    bm_box(bm, (8.1, 1.8, 1.45), (1.72, 0.10, 0.96), bevel=0.012, mat_idx=2)
    # PA horn mast overlooking west gap
    bm_cyl(bm, (-9.4, 4.2, 2.4), 0.09, 0.07, 4.8, segments=10, mat_idx=2)
    bm_pa_horn_flare(bm, (-9.15, 4.2, 4.65), rot=(0, 0.25, 0), mat_idx=4)
    obj = add_bm_obj("BLDG_I2_Sector_07_pad", bm, mats)
    # Flat decal painted H in pad center
    h_decal = add_sign_panel("I2_Helipad_H", (0, 0, 0.172), (10.5, 10.5), pal["decal_helipad"], rot_euler=(0, 0, 0))
    w_board = add_sign_panel("I2_Weather_Board", (8.1, 1.74, 1.45), (1.58, 0.80), pal["decal_i2_board"], rot_euler=(math.pi * 0.5, 0, 0))
    return export_ijkl_package("BLDG_I2_Sector_07_pad", "district_i", [obj, h_decal, w_board], render_sheet=render_sheet)


def build_i_dispatch_booth_5x4(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "concrete", "clinic_cream", "dark_iron", "glass", "brass", "cream_phone", "blue_cable", "paper_cream", "safety_green", "emit_amber", "decal_i1")
    bm = bmesh.new()
    # 5 x 4 m floor slab + threshold
    bm_box(bm, (0, 0, 0.12), (5.0, 4.0, 0.24), bevel=0.02, mat_idx=0)
    # Rear & east walls solid cream render; west wall features wired glass toward E2
    bm_box(bm, (0, -1.90, 1.50), (5.0, 0.20, 2.56), bevel=0.015, mat_idx=1)
    bm_box(bm, (2.40, 0, 1.50), (0.20, 3.80, 2.56), bevel=0.015, mat_idx=1)
    # North entry wall with doorway
    bm_box(bm, (-1.45, 1.90, 1.50), (2.10, 0.20, 2.56), mat_idx=1)
    bm_box(bm, (1.65, 1.90, 1.50), (1.70, 0.20, 2.56), mat_idx=1)
    bm_box(bm, (0.20, 1.90, 2.42), (1.26, 0.20, 0.72), mat_idx=1)
    # West wired-glass observation wall
    bm_box(bm, (-2.40, 0, 0.68), (0.20, 3.80, 0.90), mat_idx=1)
    bm_box(bm, (-2.40, 0, 2.46), (0.20, 3.80, 0.64), mat_idx=1)
    bm_box(bm, (-2.40, 0, 1.62), (0.04, 3.56, 1.06), mat_idx=3)
    for wy in (-1.2, -0.4, 0.4, 1.2):
        bm_box(bm, (-2.40, wy, 1.62), (0.09, 0.05, 1.10), mat_idx=2)
    bm_box(bm, (-2.40, 0, 1.62), (0.08, 3.60, 0.04), mat_idx=2)
    # Roof slab with overhanging eaves & rainwater skylight/puncture trim
    bm_box(bm, (0, 0, 2.86), (5.5, 4.5, 0.16), bevel=0.02, mat_idx=2)
    bm_box(bm, (0, 0, 2.98), (5.6, 4.6, 0.08), mat_idx=8)
    # Brass patch desk exactly 78 cm high
    bm_box(bm, (-1.65, 0.0, 0.78), (0.92, 2.65, 0.06), bevel=0.012, mat_idx=4)
    for ly in (-1.18, 1.18):
        for lx in (-2.04, -1.26):
            bm_box(bm, (lx, ly, 0.50), (0.06, 0.06, 0.52), mat_idx=2)
    # Three cream receivers on separate cradles + coiled blue patch lead
    for ry in (-0.78, 0.0, 0.78):
        bm_box(bm, (-1.62, ry, 0.87), (0.22, 0.24, 0.12), bevel=0.01, mat_idx=2)
        bm_cyl(bm, (-1.62, ry, 0.96), 0.042, 0.042, 0.24, segments=10, rot=(0, math.pi * 0.5, 0), mat_idx=5)
    bm_catenary(bm, (-1.42, -0.78, 0.84), (-1.42, 0.78, 0.84), sag=0.14, segs=14, radius=0.016, mat_idx=6)
    # Wall clock with visible rim & hands + pencil on string
    bm_cyl(bm, (0.0, -1.78, 2.02), 0.24, 0.24, 0.06, segments=20, rot=(math.pi * 0.5, 0, 0), mat_idx=2)
    bm_cyl(bm, (0.0, -1.75, 2.02), 0.20, 0.20, 0.03, segments=20, rot=(math.pi * 0.5, 0, 0), mat_idx=7)
    bm_box(bm, (0.04, -1.72, 2.08), (0.02, 0.02, 0.15), rot=(0, 0.5, 0), mat_idx=2)
    # Desk work lamp
    bm_cyl(bm, (-1.78, 1.05, 0.84), 0.08, 0.08, 0.04, segments=12, mat_idx=2)
    bm_strut(bm, (-1.78, 1.05, 0.86), (-1.62, 0.98, 1.18), r=0.015, mat_idx=2)
    bm_cyl(bm, (-1.60, 0.96, 1.15), 0.05, 0.11, 0.14, segments=12, mat_idx=9)
    obj = add_bm_obj("BLDG_I_Dispatch_Booth_5x4", bm, mats)
    sign = add_sign_panel("I_Dispatch_Sign", (0.20, 2.02, 2.48), (1.80, 0.52), pal["decal_i1"], rot_euler=(math.pi * 0.5, 0, math.pi))
    return export_ijkl_package("BLDG_I_Dispatch_Booth_5x4", "district_i", [obj, sign], render_sheet=render_sheet)


def build_home_i01(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "concrete", "clinic_cream", "galv_steel", "coach_wood", "dark_iron", "laundry_blue", "glass", "paper_cream", "blue_cable", "brass")

    def interior(bm):
        # Flour-dusted windowsill, trip line tied to chair, porch meter & sewing table
        bm_box(bm, (-2.05, 2.42, 1.12), (1.20, 0.28, 0.04), bevel=0.008, mat_idx=7)
        bm_chair_legged(bm, (-0.8, 0.6), rot_z=0.35, z_floor=0.28, m_wood=3)
        bm_catenary(bm, (-0.8, 0.6, 0.72), (-2.95, 0.8, 0.78), sag=0.12, segs=12, radius=0.010, mat_idx=8)
        bm_table_legged(bm, (1.7, -1.2), sx=1.3, sy=0.72, z_top=0.82, z_floor=0.28, m_top=3, m_leg=4)
        bm_box(bm, (1.7, -1.2, 0.90), (0.34, 0.22, 0.16), bevel=0.01, mat_idx=9)
        bm_box(bm, (3.24, 1.2, 1.48), (0.14, 0.36, 0.44), bevel=0.01, mat_idx=4)

    obj = build_walkup_home_shell("HOME_I01_Deni_Line_Cottage", mats, 0, 1, 2, 3, 4, 5, 6, interior_fn=interior)
    return export_ijkl_package("HOME_I01_Deni_Line_Cottage", "homes", [obj], render_sheet=render_sheet)


def build_i_props(pal, render_sheet=False):
    records = []

    # 1. S01 Medicine jar with blue pharmacy lid + twin shallow frost ice trays
    clear_scene()
    mats = _m(pal, "glass", "blue_lid", "ice_frost", "dark_iron", "paper_cream")
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.04), (0.95, 0.55, 0.08), bevel=0.01, mat_idx=3)
    for tx in (-0.24, 0.24):
        bm_box(bm, (tx, 0, 0.10), (0.38, 0.26, 0.05), bevel=0.008, mat_idx=2)
        for ix in (-0.10, 0.0, 0.10):
            bm_box(bm, (tx + ix, 0, 0.13), (0.07, 0.18, 0.03), mat_idx=2)
    bm_cyl(bm, (0, -0.15, 0.18), 0.068, 0.068, 0.20, segments=16, mat_idx=0)
    bm_cyl(bm, (0, -0.15, 0.29), 0.074, 0.074, 0.04, segments=16, mat_idx=1)
    bm_cyl(bm, (0, -0.15, 0.17), 0.070, 0.070, 0.08, segments=16, mat_idx=4)
    obj = add_bm_obj("PROP_I_S01_Medicine_Jar_IceTrays", bm, mats)
    records.append(export_ijkl_package("PROP_I_S01_Medicine_Jar_IceTrays", "district_i", [obj], render_sheet=render_sheet))

    # 2. S02 Visor photo + checked sleeve on wash line + spinning key
    clear_scene()
    mats = _m(pal, "coach_wood", "dark_iron", "blue_cable", "paper_cream", "brass", "ochre_rope")
    bm = bmesh.new()
    for sx in (-1.0, 1.0):
        bm_box(bm, (sx, 0, 0.90), (0.08, 0.08, 1.80), mat_idx=0)
    bm_catenary(bm, (-1.0, 0, 1.65), (1.0, 0, 1.65), sag=0.18, segs=16, radius=0.014, mat_idx=5)
    bm_box(bm, (-0.36, 0, 1.24), (0.28, 0.05, 0.62), rot=(0, 0.08, 0), bevel=0.01, mat_idx=2)
    bm_box(bm, (0.24, 0, 1.38), (0.22, 0.02, 0.28), rot=(0, -0.05, 0), bevel=0.004, mat_idx=3)
    bm_torus(bm, (0.62, 0, 1.46), 0.04, 0.01, segs_maj=12, segs_min=6, mat_idx=4)
    bm_box(bm, (0.62, 0, 1.38), (0.02, 0.02, 0.12), mat_idx=4)
    obj = add_bm_obj("PROP_I_S02_Visor_Photo_Washline", bm, mats)
    records.append(export_ijkl_package("PROP_I_S02_Visor_Photo_Washline", "district_i", [obj], render_sheet=render_sheet))

    # 3. R01 Intake tray, split cuff & numbered wristband
    clear_scene()
    mats = _m(pal, "dark_iron", "brass", "paper_cream", "emit_blue", "decal_i1")
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.04), (0.68, 0.42, 0.08), bevel=0.01, mat_idx=0)
    bm_box(bm, (0, 0, 0.09), (0.58, 0.34, 0.03), bevel=0.006, mat_idx=1)
    bm_torus(bm, (-0.14, 0, 0.13), 0.058, 0.018, segs_maj=18, segs_min=8, mat_idx=2)
    bm_box(bm, (0.14, 0, 0.12), (0.08, 0.08, 0.025), rot=(0, 0, 0.4), mat_idx=3)
    obj = add_bm_obj("PROP_I_R01_Intake_Tray_Wristband", bm, mats)
    records.append(export_ijkl_package("PROP_I_R01_Intake_Tray_Wristband", "district_i", [obj], render_sheet=render_sheet))

    # 4. I3 Secret embroidered drum with wheel & knot mark
    clear_scene()
    mats = _m(pal, "laundry_blue", "dark_iron", "brass", "white_ring", "decal_i3")
    bm = bmesh.new()
    bm_cyl(bm, (0, 0, 0.48), 0.42, 0.42, 0.88, segments=20, mat_idx=0)
    bm_box(bm, (0, 0, 0.04), (0.94, 0.94, 0.08), mat_idx=1)
    bm_torus(bm, (0, 0.44, 0.56), 0.24, 0.028, segs_maj=18, segs_min=8, rot=(math.pi * 0.5, 0, 0), mat_idx=2)
    bm_box(bm, (0, 0.46, 0.56), (0.44, 0.03, 0.03), mat_idx=2)
    bm_cyl(bm, (0, 0, 0.94), 0.26, 0.26, 0.06, segments=16, mat_idx=3)
    obj = add_bm_obj("PROP_I_I3_Embroidered_Drum_Secret", bm, mats)
    sign = add_sign_panel("I3_Drum_Sign", (0, 0.43, 0.84), (0.52, 0.24), pal["decal_i3"], rot_euler=(math.pi * 0.5, 0, math.pi))
    records.append(export_ijkl_package("PROP_I_I3_Embroidered_Drum_Secret", "district_i", [obj, sign], render_sheet=render_sheet))

    # 5. I2 Paper helicopter & chalk weather board joke prop
    clear_scene()
    mats = _m(pal, "dark_iron", "paper_cream", "coach_wood", "decal_i2_board")
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.06), (1.30, 0.45, 0.12), mat_idx=2)
    for sx in (-0.55, 0.55):
        bm_box(bm, (sx, 0, 0.88), (0.08, 0.08, 1.60), mat_idx=0)
    bm_box(bm, (0, 0, 1.24), (1.36, 0.08, 0.82), bevel=0.01, mat_idx=0)
    # Tiny folded paper helicopter on base ledge
    bm_box(bm, (0.28, 0.18, 0.16), (0.04, 0.04, 0.08), mat_idx=1)
    bm_box(bm, (0.28, 0.18, 0.21), (0.18, 0.04, 0.01), rot=(0, 0.12, 0.4), mat_idx=1)
    bm_box(bm, (0.28, 0.18, 0.21), (0.04, 0.18, 0.01), rot=(0.12, 0, 0.4), mat_idx=1)
    obj = add_bm_obj("PROP_I_Paper_Helicopter_Board", bm, mats)
    sign = add_sign_panel("I2_Board_Panel", (0, -0.05, 1.24), (1.24, 0.68), pal["decal_i2_board"], rot_euler=(math.pi * 0.5, 0, 0))
    records.append(export_ijkl_package("PROP_I_Paper_Helicopter_Board", "district_i", [obj, sign], render_sheet=render_sheet))
    return records


def main():
    render_sheet = "--no-sheet" not in sys.argv
    pal = build_ijkl_palette()
    recs = [
        build_i2_sector07_pad(pal, render_sheet=render_sheet),
        build_i_dispatch_booth_5x4(pal, render_sheet=render_sheet),
        build_home_i01(pal, render_sheet=render_sheet),
    ]
    recs.extend(build_i_props(pal, render_sheet=render_sheet))
    (EXPORTS_15 / "district_i_manifest.json").write_text(json.dumps(recs, indent=2))
    print(f"[District I] Exported {len(recs)} assets")


if __name__ == "__main__":
    main()
