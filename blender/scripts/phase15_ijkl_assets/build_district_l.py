#!/usr/bin/env python3
"""Build Phase 15 District L (Reed Port) landmarks, outpost, 6 homes, boss/port rigs & story props."""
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
    bm_ibeam,
    bm_ladder,
    bm_railing,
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


def build_l1_boathouse(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "dock_timber", "tide_stripes", "galv_steel", "dark_iron", "pontoon_yellow", "white_ring", "decal_l1")
    bm = bmesh.new()
    # Timber piling deck & sloped launch rails
    bm_box(bm, (0, 0, 0.35), (12.0, 9.6, 0.30), bevel=0.02, mat_idx=0)
    for px in (-5.2, -1.8, 1.8, 5.2):
        for py in (-4.2, 4.2):
            bm_cyl(bm, (px, py, 0.2), 0.18, 0.18, 0.5, segments=10, mat_idx=3)
    # Walls with wide open bow launch bay
    bm_box(bm, (0, -4.4, 2.5), (11.2, 0.32, 4.0), bevel=0.02, mat_idx=1)
    for side in (-1, 1):
        bm_box(bm, (side * 5.4, 0, 2.5), (0.32, 8.8, 4.0), bevel=0.02, mat_idx=1)
    bm_corrugated_roof(bm, (0, 0, 4.85), 12.6, 10.6, pitch_y=0.14, ribs=24, mat_idx=2)
    # Sloped timber slipway rails for skiff launch
    for rx in (-0.95, 0.95):
        bm_box(bm, (rx, 5.8, 0.20), (0.20, 4.8, 0.16), rot=(-0.10, 0, 0), mat_idx=0)
    # Chipped oars & white lifering mounted on east cheek
    for ox in (3.8, 4.2):
        bm_cyl(bm, (ox, 4.2, 1.6), 0.035, 0.035, 2.4, segments=8, rot=(0.1, 0, 0), mat_idx=0)
        bm_box(bm, (ox, 4.3, 0.55), (0.16, 0.04, 0.55), mat_idx=4)
    bm_torus(bm, (-4.1, 4.4, 2.2), 0.38, 0.09, segs_maj=18, segs_min=8, rot=(math.pi * 0.5, 0, 0), mat_idx=5)
    obj = add_bm_obj("BLDG_L1_Boathouse", bm, mats)
    sign = add_sign_panel("L1_Sign", (0, 4.65, 4.35), (3.4, 0.90), pal["decal_l1"], rot_euler=(math.pi * 0.5, 0, math.pi))
    return export_ijkl_package("BLDG_L1_Boathouse", "district_l", [obj, sign], render_sheet=render_sheet)


def build_l2_ferry_market(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "dock_timber", "pontoon_yellow", "galv_steel", "dark_iron", "white_ring", "reed_silver", "decal_l2")
    bm = bmesh.new()
    # Central fish-stall refuge deck framed by 3 broken-rectangle pontoons
    bm_box(bm, (0, 0, 0.42), (12.4, 8.6, 0.34), bevel=0.02, mat_idx=0)
    for sx in (-3.6, 0.0, 3.6):
        bm_box(bm, (sx, 0, 1.38), (2.6, 1.4, 0.95), bevel=0.02, mat_idx=0)
        bm_corrugated_roof(bm, (sx, 0, 3.25), 3.1, 2.8, pitch_y=0.14, ribs=10, mat_idx=2)
        for px in (-1.2, 1.2):
            bm_box(bm, (sx + px, -1.0, 2.15), (0.12, 0.12, 2.15), mat_idx=3)
            bm_box(bm, (sx + px, 1.0, 2.15), (0.12, 0.12, 2.15), mat_idx=3)
    # 3 floating yellow pontoons forming broken rectangle with ladders & white liferings
    pontoons = [(0, 6.2, 12.0, 2.4), (-7.6, 0.0, 2.4, 10.6), (7.6, 0.0, 2.4, 10.6)]
    for cx, cy, sx, sy in pontoons:
        bm_box(bm, (cx, cy, 0.25), (sx, sy, 0.50), bevel=0.04, mat_idx=1)
    for lx, ly in [(-7.6, 4.8), (7.6, 4.8), (-7.6, -4.8), (7.6, -4.8)]:
        bm_ladder(bm, (lx, ly, 0.0), 1.35, width=0.52, mat_idx=3)
    bm_torus(bm, (0, 7.45, 1.15), 0.42, 0.10, segs_maj=20, segs_min=8, rot=(math.pi * 0.5, 0, 0), mat_idx=4)
    obj = add_bm_obj("BLDG_L2_Ferry_market", bm, mats)
    sign = add_sign_panel("L2_Sign", (0, 1.55, 3.55), (3.4, 0.90), pal["decal_l2"], rot_euler=(math.pi * 0.5, 0, math.pi))
    return export_ijkl_package("BLDG_L2_Ferry_market", "district_l", [obj, sign], render_sheet=render_sheet)


def build_l3_grounded_boat(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "tug_hull", "dock_timber", "dark_iron", "brass", "glass", "rail_red", "decal_l3")
    bm = bmesh.new()
    # Grounded sandbar berth, timber gangways, skylight hatch & compass drawer locker
    bm_box(bm, (0, 0, 0.16), (14.6, 8.8, 0.32), bevel=0.06, mat_idx=1)
    # Companion deckhouse shell tilted slightly toward sandbar (roll=0.10 rad)
    bm_box(bm, (0, 0, 1.35), (10.6, 4.6, 2.0), rot=(0.10, 0, 0), bevel=0.08, mat_idx=0)
    bm_box(bm, (-1.2, 0, 3.1), (4.8, 3.4, 2.1), rot=(0.10, 0, 0), bevel=0.04, mat_idx=0)
    bm_box(bm, (1.2, 0, 2.55), (1.8, 1.6, 0.35), rot=(0.10, 0, 0), mat_idx=4)
    # Mast with twin gangway passages around base
    bm_cyl(bm, (0.4, 0, 4.9), 0.14, 0.08, 6.2, segments=12, rot=(0.10, 0, 0), mat_idx=2)
    bm_box(bm, (0.4, 0, 6.2), (0.14, 3.2, 0.14), rot=(0.10, 0, 0), mat_idx=2)
    # Twin parallel gangways
    for gy in (-3.2, 3.2):
        bm_box(bm, (0, gy, 0.72), (12.2, 1.35, 0.16), bevel=0.015, mat_idx=1)
        bm_railing(bm, (-5.8, gy + (0.62 if gy > 0 else -0.62), 0.80), (5.8, gy + (0.62 if gy > 0 else -0.62), 0.80), height=0.95, posts=6, mat_idx=2)
    # Compass & numbered drawer pedestal
    bm_box(bm, (-1.6, 2.2, 0.96), (0.95, 0.65, 0.98), mat_idx=1)
    bm_cyl(bm, (-1.6, 2.2, 1.52), 0.18, 0.18, 0.08, segments=16, mat_idx=3)
    obj = add_bm_obj("BLDG_L3_Grounded_boat", bm, mats)
    sign = add_sign_panel("L3_Sign", (-1.2, 1.82, 3.65), (2.8, 0.78), pal["decal_l3"], rot_euler=(math.pi * 0.5, 0, math.pi))
    return export_ijkl_package("BLDG_L3_Grounded_boat", "district_l", [obj, sign], render_sheet=render_sheet)


def build_l4_eel_lock(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "concrete", "tide_stripes", "pontoon_yellow", "dark_iron", "dock_timber", "brass", "decal_l4")
    bm = bmesh.new()
    # Twin masonry lock walls with sunken sluice channel
    for sy in (-3.6, 3.6):
        bm_box(bm, (0, sy, 2.1), (14.4, 2.4, 4.2), bevel=0.04, mat_idx=0)
        bm_box(bm, (0, sy + (-1.22 if sy > 0 else 1.22), 1.8), (14.0, 0.08, 3.2), mat_idx=1)
    # Dry high catwalk & pivoting eel rack above lock
    bm_box(bm, (0, 0, 4.35), (2.8, 9.8, 0.24), bevel=0.02, mat_idx=4)
    bm_railing(bm, (-1.3, -4.6, 4.47), (-1.3, 4.6, 4.47), height=1.0, posts=5, mat_idx=3)
    bm_railing(bm, (1.3, -4.6, 4.47), (1.3, 4.6, 4.47), height=1.0, posts=5, mat_idx=3)
    # Mechanical tide dial with yellow teeth
    bm_cyl(bm, (2.2, 3.6, 5.25), 0.92, 0.92, 0.24, segments=24, rot=(math.pi * 0.5, 0, 0), mat_idx=3)
    for t in range(12):
        ang = t * (math.pi * 2.0 / 12.0)
        bm_box(bm, (2.2 + math.cos(ang) * 0.98, 3.6, 5.25 + math.sin(ang) * 0.98), (0.22, 0.26, 0.16), rot=(0, -ang, 0), mat_idx=2)
    # Dry locker on north bank housing IC65
    bm_box(bm, (-4.2, 3.6, 5.15), (1.6, 1.0, 1.9), bevel=0.02, mat_idx=5)
    # Sluice gate leaves
    for gx in (-4.4, 4.4):
        bm_box(bm, (gx, 0, 1.9), (0.28, 4.8, 3.6), bevel=0.02, mat_idx=3)
    obj = add_bm_obj("BLDG_L4_Eel_lock", bm, mats)
    sign = add_sign_panel("L4_Sign", (2.2, 4.85, 5.25), (2.6, 0.72), pal["decal_l4"], rot_euler=(math.pi * 0.5, 0, math.pi))
    return export_ijkl_package("BLDG_L4_Eel_lock", "district_l", [obj, sign], render_sheet=render_sheet)


def build_l5_bait_shop(pal, render_sheet=False):
    clear_scene()
    mats = _m(pal, "dock_timber", "tide_stripes", "galv_steel", "dock_timber", "dark_iron", "pontoon_yellow", "white_ring")

    def extras(bm):
        # Hanging cork-crown net sign
        bm_torus(bm, (0, 2.55, 2.95), 0.36, 0.08, segs_maj=14, segs_min=6, rot=(math.pi * 0.5, 0, 0), mat_idx=5)

    obj = build_outpost_bay_2x4("BLDG_L5_Bait_shop", mats, 0, 1, 2, 3, 4, 5, 4, extra_fn=extras)
    return export_ijkl_package("BLDG_L5_Bait_shop", "district_l", [obj], render_sheet=render_sheet)


def build_l_props_and_homes(pal, render_sheet=False):
    recs = []
    prop_ids = [
        "PROP_L_B02_NetMother_Arena_Rig",
        "PROP_L_B10_WaxKeeper_Deck_Rig",
        "PROP_L_S07_Eel_Net_Scale",
        "PROP_L_S08_Wax_Witness_Seal",
        "PROP_L_R03_Compass_Drawer_Locker",
        "PROP_L_L4_Tide_Clock_Dial",
        "PROP_L_L2_Float_Test_Gates",
        "PROP_L_L4_H1_Raised_Bridge",
    ]
    for pid in prop_ids:
        clear_scene()
        bm = bmesh.new()
        extra = []
        if pid == "PROP_L_B02_NetMother_Arena_Rig":
            mats = _m(pal, "pontoon_yellow", "dark_iron", "white_ring", "ochre_rope", "wax_red")
            for cx, cy, sx, sy in [(0, 5.2, 10.4, 2.2), (-6.4, 0, 2.2, 9.2), (6.4, 0, 2.2, 9.2)]:
                bm_box(bm, (cx, cy, 0.25), (sx, sy, 0.50), bevel=0.04, mat_idx=0)
            for lx, ly in [(-6.4, 4.2), (6.4, 4.2), (-6.4, -4.2), (6.4, -4.2)]:
                bm_ladder(bm, (lx, ly, 0.0), 1.4, width=0.52, mat_idx=1)
            bm_torus(bm, (0, 6.3, 1.15), 0.42, 0.10, segs_maj=18, segs_min=8, rot=(math.pi * 0.5, 0, 0), mat_idx=2)
            # Mooring handles + taut net + 2 float knots
            bm_catenary(bm, (-5.2, 0.0, 0.85), (5.2, 0.0, 0.85), sag=0.18, segs=16, radius=0.04, mat_idx=3)
            for fx in (-2.0, 2.0):
                bm_cyl(bm, (fx, 0.0, 0.72), 0.22, 0.22, 0.26, segments=12, mat_idx=4)
        elif pid == "PROP_L_B10_WaxKeeper_Deck_Rig":
            mats = _m(pal, "dock_timber", "dark_iron", "wax_red", "tug_hull")
            for gy in (-2.2, 2.2):
                bm_box(bm, (0, gy, 0.22), (10.0, 1.4, 0.44), mat_idx=0)
            bm_cyl(bm, (0, 0, 2.8), 0.18, 0.14, 5.6, segments=12, mat_idx=1)
            bm_box(bm, (-2.6, 0, 0.56), (1.3, 0.85, 0.65), bevel=0.02, mat_idx=3)
            bm_box(bm, (3.2, 0, 1.25), (1.2, 2.2, 2.2), bevel=0.02, mat_idx=2)
        elif pid == "PROP_L_S07_Eel_Net_Scale":
            mats = _m(pal, "dark_iron", "brass", "ochre_rope", "dock_timber")
            bm_cyl(bm, (-1.2, 0, 1.0), 0.08, 0.08, 2.0, segments=10, mat_idx=0)
            bm_cyl(bm, (1.2, 0, 1.0), 0.08, 0.08, 2.0, segments=10, mat_idx=0)
            bm_torus(bm, (-1.0, 0, 1.45), 0.18, 0.03, segs_maj=14, segs_min=6, mat_idx=1)
            bm_torus(bm, (1.0, 0, 1.45), 0.18, 0.03, segs_maj=14, segs_min=6, mat_idx=1)
            bm_catenary(bm, (-1.0, 0, 1.45), (1.0, 0, 1.45), sag=0.45, segs=16, radius=0.028, mat_idx=2)
        elif pid == "PROP_L_S08_Wax_Witness_Seal":
            mats = _m(pal, "wax_red", "brass", "paper_cream")
            bm_box(bm, (0, 0, 0.03), (0.56, 0.42, 0.06), mat_idx=2)
            bm_cyl(bm, (0, 0, 0.08), 0.09, 0.085, 0.05, segments=20, mat_idx=0)
            bm_torus(bm, (0.14, 0, 0.14), 0.10, 0.014, segs_maj=16, segs_min=6, mat_idx=1)
        elif pid == "PROP_L_R03_Compass_Drawer_Locker":
            mats = _m(pal, "dock_timber", "brass", "dark_iron", "decal_l3")
            bm_box(bm, (0, 0, 0.62), (1.15, 0.68, 1.24), bevel=0.015, mat_idx=0)
            for dz in (0.30, 0.62, 0.94):
                bm_box(bm, (0, 0.36, dz), (0.94, 0.08, 0.24), mat_idx=2)
                bm_box(bm, (0, 0.42, dz), (0.18, 0.06, 0.05), mat_idx=1)
            bm_cyl(bm, (0, 0, 1.32), 0.20, 0.20, 0.10, segments=18, mat_idx=1)
            extra.append(add_sign_panel("R03_Tag", (0, 0.41, 1.12), (0.76, 0.30), pal["decal_l3"], rot_euler=(math.pi * 0.5, 0, math.pi)))
        elif pid == "PROP_L_L4_Tide_Clock_Dial":
            mats = _m(pal, "dark_iron", "pontoon_yellow", "brass", "decal_l4")
            bm_cyl(bm, (0, 0, 1.25), 0.96, 0.96, 0.24, segments=24, rot=(math.pi * 0.5, 0, 0), mat_idx=0)
            for t in range(12):
                ang = t * (math.pi * 2.0 / 12.0)
                bm_box(bm, (math.cos(ang) * 1.02, 0, 1.25 + math.sin(ang) * 1.02), (0.24, 0.26, 0.18), rot=(0, -ang, 0), mat_idx=1)
            bm_box(bm, (0, 0.15, 1.56), (0.08, 0.06, 0.65), rot=(0, 0.4, 0), mat_idx=2)
        elif pid == "PROP_L_L2_Float_Test_Gates":
            mats = _m(pal, "pontoon_yellow", "white_ring", "safety_green", "dark_iron", "wax_red")
            for gx in (-1.8, 1.8):
                bm_box(bm, (gx, 0, 0.65), (0.28, 2.2, 1.3), mat_idx=3)
                bm_box(bm, (gx, 0, 1.15), (0.16, 1.8, 0.24), rot=(0, 0.3, 0), mat_idx=2)
            for fx, m_f in [(-0.8, 0), (0.0, 1), (0.8, 4)]:
                bm_cyl(bm, (fx, 0, 0.24), 0.22, 0.18, 0.48, segments=14, mat_idx=m_f)
        else:  # L4-H1 Raised Road Bridge
            mats = _m(pal, "concrete", "dark_iron", "asphalt_wet", "pontoon_yellow")
            bm_box(bm, (0, 0, 4.8), (22.0, 6.8, 0.48), bevel=0.04, mat_idx=2)
            for sx in (-10.0, 10.0):
                bm_box(bm, (sx, 0, 2.4), (2.2, 7.6, 4.8), bevel=0.04, mat_idx=0)
            for sy in (-3.2, 3.2):
                bm_ibeam(bm, (-10.0, sy, 5.15), (10.0, sy, 5.15), h=0.45, w=0.26, t=0.04, mat_idx=1)
                bm_railing(bm, (-10.0, sy, 5.35), (10.0, sy, 5.35), height=1.1, posts=10, mat_idx=3)
        obj = add_bm_obj(pid, bm, mats)
        recs.append(export_ijkl_package(pid, "district_l", [obj] + extra, render_sheet=render_sheet))

    home_defs = [
        ("HOME_L01_Dock_Witness", "tide_stripes", "wax_red"),
        ("HOME_L02_Net_Mender", "dock_timber", "pontoon_yellow"),
        ("HOME_L03_Ship_Cook", "tug_hull", "white_ring"),
        ("HOME_L04_Lock_Assistant", "tide_stripes", "pontoon_yellow"),
        ("HOME_L05_Flood_Evacuees", "dock_timber", "blue_cable"),
        ("HOME_L06_Lantern_Maker", "tug_hull", "emit_amber"),
    ]
    for hid, wkey, akey in home_defs:
        clear_scene()
        mats = _m(pal, "concrete", wkey, "galv_steel", "dock_timber", "dark_iron", akey, "glass")

        def interior(bm):
            # Raised flood-house pilings skirt & interior bench
            for px in (-2.8, 2.8):
                for py in (-2.2, 2.2):
                    bm_cyl(bm, (px, py, 0.14), 0.16, 0.16, 0.28, segments=10, mat_idx=4)
            bm_box(bm, (-1.6, -1.2, 0.72), (1.3, 0.72, 0.88), bevel=0.015, mat_idx=3)

        obj = build_walkup_home_shell(hid, mats, 0, 1, 2, 3, 4, 5, 6, interior_fn=interior)
        recs.append(export_ijkl_package(hid, "homes", [obj], render_sheet=render_sheet))
    return recs


def main():
    render_sheet = "--no-sheet" not in sys.argv
    pal = build_ijkl_palette()
    recs = [
        build_l1_boathouse(pal, render_sheet=render_sheet),
        build_l2_ferry_market(pal, render_sheet=render_sheet),
        build_l3_grounded_boat(pal, render_sheet=render_sheet),
        build_l4_eel_lock(pal, render_sheet=render_sheet),
        build_l5_bait_shop(pal, render_sheet=render_sheet),
    ]
    recs.extend(build_l_props_and_homes(pal, render_sheet=render_sheet))
    (EXPORTS_15 / "district_l_manifest.json").write_text(json.dumps(recs, indent=2))
    print(f"[District L] Exported {len(recs)} assets")


if __name__ == "__main__":
    main()
