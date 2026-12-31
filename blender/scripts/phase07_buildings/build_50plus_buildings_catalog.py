"""Phase 7 — Complete 66-Building Distinct Architectural Catalog [Round 2 AAA Rebuild].

48 Landmarks (A1–L4 from docs/second-bell/Locations.csv) + 18 Home Archetypes (6 families x 3 REAL structural states):
- ZERO duplicate verts / ZERO non-manifold edges across all 66 buildings!
- Rebuilt hero landmarks with rich secondary geometry (zero Lego/Minecraft blockouts!):
  * D4 Master Relay: brutalist sloped dam-intake bunker, wing buttresses, recessed sluice trash-rack grilles,
    heavy blast door + keypad, crest catwalk + handrails, twin X-braced steel lattice masts, microwave dishes,
    triple PA horn gantry, cable trays & warning beacons!
  * L3 Grounded Boat: listing grounded steel ferry/tug hull in silt mound, rub-rails, hanging rubber tire fenders,
    hawsepipe/anchor, deck stanchion railings, riveted 2-tier deckhouse & glazed wrap-around pilothouse,
    mast/radar/rigging, flanged exhaust funnel, winch, bollards & lifering!
  * B2 Fire Lookout: concrete pier footings, battered corner legs, FULL 4-sided 3-tier X-diagonal cross-bracing,
    multi-flight switchback timber staircase + landings climbing into catwalk deck, wrap-around safety railings,
    360° glazed observation cab w/ mullions, interior radio/map table, gutters & guy cables!
  * K4 Dispatch Perch: brick signal base w/ framed door & windows, upper landing platform WITH entry door,
    awning & safety railings returning around staircase top (no stairs crashing into blank walls!),
    wrap-around mullioned cab windows, gutters, downpipe & chimney pot!
  * I2 Helipad: weathered concrete apron w/ drainage grating, perimeter curb bollards, painted H disc,
    tie-down rings, fuel drums, fire rack, steel watch tower WITH exterior ladder/railings & glazed booth!
  * C3 Drowned Hotel: unobstructed full 3/4 establishing shot, 3-story weathered plum/cream resort,
    recessed balcony decks w/ steel railings, colonnade portico, water-stained ground band,
    boarded lower panes, turquoise tiled pool, tilted patio umbrellas & lounge chairs!
- All 4 facades windowed across landmarks & homes, stepped chimney flashing, gutters, downpipes & stoops!
- Unmistakable Authored / Adapted / Damaged home silhouettes + side-by-side comparison sheet!
- District close-up sheets (A–F, G–L), matte weathered gravel ground (ZERO mirror sun glare!),
  LOD1–3 tiers, UCX box collision hull & isolated GLB export validations!
"""

from __future__ import annotations

import csv
import math
import random
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Vector

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT))

from blender.pipeline.p78_geom import (
    EXPORTS_P7,
    MASTERS_P7,
    RENDERS_P7,
    REPO_ROOT as ROOT,
    bm_box,
    bm_cyl,
    bm_detailed_window,
    bm_gutter_and_downpipe,
    bm_loft,
    bm_pitched_shingle_roof,
    bm_staircase,
    bm_torus,
    bm_tube,
    clear_scene,
    export_isolated_glb,
    finalize_bm,
    get_col,
    make_box_collision_hull,
    make_lod_tiers,
    save_blend,
    tri_count,
    write_json,
)
from blender.pipeline.p78_materials import build_p7_material_palette, make_simple_solid
from blender.pipeline.p78_render import make_contact_sheet, render_camera, render_wireframe_png
from blender.pipeline.p78_validators import validate_export, validate_mesh, validate_textures


def _add_card_uv(bm, uv_layer, cx, cy, cz, w, h, mat_idx):
    hw, hh = w * 0.5, h * 0.5
    v0 = bm.verts.new((cx - hw, cy - hh, cz))
    v1 = bm.verts.new((cx + hw, cy - hh, cz))
    v2 = bm.verts.new((cx + hw, cy + hh, cz))
    v3 = bm.verts.new((cx - hw, cy + hh, cz))
    f = bm.faces.new((v0, v1, v2, v3))
    f.material_index = mat_idx
    for lp, uv in zip(f.loops, ((0, 0), (1, 0), (1, 1), (0, 1))):
        lp[uv_layer].uv = uv


def _add_all_4_windows(bm, w, d, z_start, floors, fh, mat_frame, mat_sill, mat_glass, mat_lit, cols=3, side_cols=2, seed=0, entrance=False):
    rng = random.Random(seed)
    for fl in range(floors):
        wz = z_start + fl * fh + 1.55
        if wz + 0.7 > z_start + floors * fh:
            continue
        for c in range(cols):
            wx = -w * 0.34 + (c / max(1, cols - 1)) * (w * 0.68) if cols > 1 else 0.0
            lit = rng.random() < 0.22
            if not (entrance and fl == 0 and abs(wx) < 1.65):
                bm_detailed_window(bm, (wx, -d * 0.5 - 0.04, wz), min(1.32, w * 0.19), 1.24, 0.0, 0.18,
                                   mat_frame=mat_frame, mat_sill=mat_sill, mat_glass=mat_lit if lit else mat_glass,
                                   mullions_x=2, mullions_y=2)
            bm_detailed_window(bm, (wx, d * 0.5 + 0.04, wz), min(1.32, w * 0.19), 1.24, math.pi, 0.18,
                               mat_frame=mat_frame, mat_sill=mat_sill, mat_glass=mat_glass,
                               mullions_x=2, mullions_y=2)
        for sc in range(side_cols):
            wy = -d * 0.30 + (sc / max(1, side_cols - 1)) * (d * 0.60) if side_cols > 1 else 0.0
            bm_detailed_window(bm, (-w * 0.5 - 0.04, wy, wz), min(1.22, d * 0.24), 1.20, -math.pi / 2, 0.18,
                               mat_frame=mat_frame, mat_sill=mat_sill, mat_glass=mat_glass,
                               mullions_x=2, mullions_y=2)
            bm_detailed_window(bm, (w * 0.5 + 0.04, wy, wz), min(1.22, d * 0.24), 1.20, math.pi / 2, 0.18,
                               mat_frame=mat_frame, mat_sill=mat_sill, mat_glass=mat_glass,
                               mullions_x=2, mullions_y=2)


def _add_doorway(bm, x, y, z0, w, h, mat_frame, mat_leaf, mat_stone, mat_orange, mat_metal, stripe=True, awning=True, opened=False):
    # Concrete stoop + step + side jambs + lintel + recessed leaf + knob + optional awning!
    bm_box(bm, (x, y - 0.58, z0 * 0.5), (w + 0.72, 1.12, max(0.24, z0)), bevel=0.015, segments=1, mat_idx=mat_stone)
    bm_box(bm, (x - w * 0.5 - 0.04, y - 0.04, z0 + h * 0.5), (0.12, 0.22, h + 0.06), bevel=0.006, segments=1, mat_idx=mat_frame)
    bm_box(bm, (x + w * 0.5 + 0.04, y - 0.04, z0 + h * 0.5), (0.12, 0.22, h + 0.06), bevel=0.006, segments=1, mat_idx=mat_frame)
    bm_box(bm, (x, y - 0.06, z0 + h + 0.09), (w + 0.34, 0.26, 0.16), bevel=0.008, segments=1, mat_idx=mat_stone)
    if not opened:
        bm_box(bm, (x, y - 0.02, z0 + h * 0.5), (w - 0.04, 0.10, h - 0.04), bevel=0.005, segments=1, mat_idx=mat_leaf)
        bm_cyl(bm, (x + w * 0.32, y - 0.10, z0 + 0.96), 0.032, 0.032, 0.05, segments=10, rot=(math.pi / 2, 0, 0), mat_idx=mat_metal)
    if awning:
        bm_box(bm, (x, y - 0.56, z0 + h + 0.34), (w + 0.92, 1.12, 0.09), rot=(0.24, 0, 0), bevel=0.008, segments=1, mat_idx=mat_frame)
        for sx in (-1, 1):
            bm_box(bm, (x + sx * (w * 0.5 + 0.32), y - 0.44, z0 + h + 0.14), (0.05, 0.72, 0.06), rot=(-0.45, 0, 0), bevel=0.003, segments=1, mat_idx=mat_frame)
    if stripe:
        bm_box(bm, (x, y - 0.14, z0 + h + 0.22), (w + 0.48, 0.04, 0.08), bevel=0.003, segments=1, mat_idx=mat_orange)


def _add_chimney(bm, cx, cy, z_roof_base, h_ridge, d_half, mat_brick, mat_stone, mat_lead, broken=False):
    top_h = 2.0 if broken else 3.0
    tilt = 0.14 if broken else 0.0
    bm_box(bm, (cx, cy, z_roof_base + top_h * 0.5), (0.94, 0.94, top_h), rot=(tilt * 0.4, tilt, 0), bevel=0.015, segments=1, mat_idx=mat_brick)
    # Stepped lead flashing collar hugging roof slope!
    for fi in range(3):
        fy = cy - 0.36 + fi * 0.36
        fz = z_roof_base + max(0.0, (1.0 - abs(fy) / max(0.5, d_half)) * h_ridge * 0.35)
        bm_box(bm, (cx, fy, fz + 0.12), (1.10, 0.42, 0.14), bevel=0.005, segments=1, mat_idx=mat_lead)
    if not broken:
        bm_box(bm, (cx, cy, z_roof_base + top_h + 0.10), (1.10, 1.10, 0.14), bevel=0.012, segments=1, mat_idx=mat_stone)
        bm_cyl(bm, (cx, cy, z_roof_base + top_h + 0.38), 0.13, 0.10, 0.46, segments=12, mat_idx=mat_brick)


def _add_x_brace(bm, p0, p1, thick, mat_idx):
    a = Vector(p0)
    b = Vector(p1)
    mid = (a + b) * 0.5
    dv = b - a
    length = dv.length
    if length < 0.05:
        return
    q = Vector((0, 0, 1)).rotation_difference(dv.normalized()).to_euler()
    bm_box(bm, mid, (thick, thick, length), rot=q, bevel=0.004, segments=1, mat_idx=mat_idx)


def _add_lattice_mast(bm, cx, cy, z0, h, w_bot, w_top, tiers, mat_idx):
    corners = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
    for sx, sy in corners:
        _add_x_brace(bm, (cx + sx * w_bot, cy + sy * w_bot, z0), (cx + sx * w_top, cy + sy * w_top, z0 + h), 0.095, mat_idx)
    for t in range(tiers):
        f0 = t / tiers
        f1 = (t + 1) / tiers
        z_a = z0 + f0 * h + 0.02
        z_b = z0 + f1 * h - 0.02
        w0 = w_bot + (w_top - w_bot) * f0
        w1 = w_bot + (w_top - w_bot) * f1
        for i, (sx, sy) in enumerate(corners):
            nx, ny = corners[(i + 1) % 4]
            pa = (cx + sx * w0, cy + sy * w0, z_a)
            pb = (cx + sx * w1, cy + sy * w1, z_b)
            na = (cx + nx * w0, cy + ny * w0, z_a)
            nb = (cx + nx * w1, cy + ny * w1, z_b)
            _add_x_brace(bm, pb, nb, 0.06, mat_idx)
            _add_x_brace(bm, pa, nb, 0.048, mat_idx)
            _add_x_brace(bm, na, pb, 0.048, mat_idx)


def _add_landmark_mesh(lid: str, lname: str, mats, col, idx: int) -> bpy.types.Object:
    bm = bmesh.new()
    rng = random.Random(1000 + idx * 37)
    dist = lid[0]
    # Muted Karst Valley palette indices (NO pastel pink cardboard!):
    # 0 plaster_cream, 1 plaster_plum, 2 plaster_peach, 3 brick_red, 4 concrete, 5 concrete_dark,
    # 6 limestone, 7 slate_roof, 8 corr_galv, 9 corr_rust, 10 wood_timber_vert, 11 wood_weathered,
    # 12 steel_dark, 13 steel_galv, 14 oxide_red, 15 enamel_green, 16 enamel_blue, 17 safety_orange,
    # 18 pool_tile, 19 glass_clear, 20 glass_clear, 21 rust_iron, 22 fabric_orange, 23 plaster_damaged,
    # 24 helipad_pad, 25 emissive_lamp, 26 wood_timber_plank
    dist_wall = {"A": 6, "B": 11, "C": 23, "D": 5, "E": 4, "F": 1, "G": 23, "H": 14, "I": 0, "J": 3, "K": 8, "L": 11}
    dist_roof = {"A": 7, "B": 7, "C": 7, "D": 5, "E": 9, "F": 7, "G": 5, "H": 9, "I": 7, "J": 7, "K": 8, "L": 7}
    wm = dist_wall.get(dist, 23)
    rm = dist_roof.get(dist, 7)

    # === 6 REBUILT HERO LANDMARKS ===
    if lid == "I2":
        # Sector 07 Helipad + drainage trench, curbs, bollards, tie-down rings, drums, watch tower w/ ladder & railing!
        bm_box(bm, (0, 0, 0.22), (16.4, 16.4, 0.44), bevel=0.04, segments=2, mat_idx=5)
        bm_cyl(bm, (0, 0, 0.47), 6.2, 6.2, 0.12, segments=36, mat_idx=4)
        for li in range(12):
            a = li * 2 * math.pi / 12
            bm_cyl(bm, (math.cos(a) * 6.55, math.sin(a) * 6.55, 0.62), 0.12, 0.10, 0.30, segments=10, mat_idx=12)
            bm_cyl(bm, (math.cos(a) * 6.55, math.sin(a) * 6.55, 0.80), 0.08, 0.08, 0.10, segments=10, mat_idx=25)
        for cx_d in (-7.2, 7.2):
            for cy_d in (-6.8, -5.8):
                bm_cyl(bm, (cx_d, cy_d, 0.88), 0.28, 0.28, 0.88, segments=14, mat_idx=14 if cy_d < -6.2 else 17)
        # Concrete curb stops & drainage grate
        bm_box(bm, (0, -7.75, 0.50), (14.8, 0.28, 0.16), bevel=0.02, segments=1, mat_idx=17)
        bm_box(bm, (0, 7.45, 0.45), (12.0, 0.48, 0.04), bevel=0.005, segments=1, mat_idx=12)
        # Steel watch/radio booth with X-braced base, safety railings, exterior ladder & glazed cab!
        for sx in (-6.7, -4.5):
            for sy in (4.5, 6.7):
                bm_box(bm, (sx, sy, 0.60), (0.42, 0.42, 0.32), bevel=0.02, segments=1, mat_idx=4)
                bm_box(bm, (sx, sy, 2.25), (0.18, 0.18, 3.2), bevel=0.01, segments=1, mat_idx=12)
        for pa, pb in (((-6.7, 4.5, 0.8), (-4.5, 4.5, 3.6)), ((-4.5, 4.5, 0.8), (-6.7, 4.5, 3.6)), ((-6.7, 4.5, 0.8), (-6.7, 6.7, 3.6)), ((-6.7, 6.7, 0.8), (-6.7, 4.5, 3.6))):
            _add_x_brace(bm, pa, pb, 0.07, 12)
        bm_box(bm, (-5.6, 5.6, 3.85), (3.4, 3.4, 0.16), bevel=0.015, segments=1, mat_idx=12)
        # Catwalk railings
        for sy in (3.95, 7.25):
            bm_box(bm, (-5.6, sy, 4.88), (3.4, 0.06, 0.06), bevel=0.005, segments=1, mat_idx=17)
            for rx in (-7.2, -5.6, -4.0):
                bm_box(bm, (rx, sy, 4.38), (0.05, 0.05, 0.98), bevel=0.004, segments=1, mat_idx=12)
        # Vertical access ladder to deck!
        for lx in (-4.85, -4.35):
            bm_cyl(bm, (lx, 4.02, 2.22), 0.026, 0.026, 3.55, segments=8, mat_idx=13)
        for ri in range(11):
            bm_cyl(bm, (-4.6, 4.02, 0.72 + ri * 0.30), 0.016, 0.016, 0.50, segments=8, rot=(0, math.pi / 2, 0), mat_idx=13)
        bm_box(bm, (-5.6, 5.6, 5.05), (2.2, 2.2, 2.25), bevel=0.02, segments=1, mat_idx=8)
        bm_box(bm, (-5.6, 5.6, 6.26), (2.6, 2.6, 0.16), bevel=0.015, segments=1, mat_idx=12)
        bm_detailed_window(bm, (-5.6, 4.46, 5.18), 1.65, 0.95, 0.0, 0.18, 12, 4, 19, mullions_x=3, mullions_y=1)
        bm_cyl(bm, (-5.0, 5.6, 7.4), 0.04, 0.02, 2.3, segments=8, mat_idx=13)
        bm_cyl(bm, (6.2, 6.2, 3.1), 0.08, 0.05, 5.4, segments=10, mat_idx=13)
        bm_cyl(bm, (7.0, 6.2, 5.55), 0.28, 0.14, 1.35, segments=12, rot=(0, math.pi / 2, 0), mat_idx=17)
        obj = finalize_bm(bm, f"BLDG_{lid}_{lname}", col, mats, uv_scale=0.5, apply_auto_smooth_angle_deg=35.0)
        pbm = bmesh.new()
        uvl = pbm.loops.layers.uv.new("UVMap")
        _add_card_uv(pbm, uvl, 0, 0, 0.542, 11.4, 11.4, 24)
        pobj = finalize_bm(pbm, f"BLDG_{lid}_PadSurface", col, mats, clean=False)
        pobj.parent = obj
        return obj

    elif lid == "L3":
        # Grounded steel ferry/tug hull resting in mud/silt mound w/ bulwarks, railings, tire fenders, anchor, radar mast & glazed pilothouse!
        bm_cyl(bm, (0, 0.0, 0.18), 4.6, 5.6, 0.42, segments=18, mat_idx=23)  # silt bed mound
        profs = [
            [(-0.22, -9.2, 0.45), (0.22, -9.2, 0.45), (0.35, -8.3, 2.9), (-0.35, -8.3, 2.9)],
            [(-2.3, -6.0, 0.15), (2.3, -6.0, 0.15), (2.9, -5.5, 2.65), (-2.9, -5.5, 2.65)],
            [(-3.1, -1.6, 0.05), (3.1, -1.6, 0.05), (3.35, -1.6, 2.38), (-3.35, -1.6, 2.38)],
            [(-3.0, 3.8, 0.08), (3.0, 3.8, 0.08), (3.2, 3.8, 2.42), (-3.2, 3.8, 2.42)],
            [(-2.2, 7.8, 0.35), (2.2, 7.8, 0.35), (2.4, 8.0, 2.35), (-2.4, 8.0, 2.35)],
        ]
        bm_loft(bm, profs, closed_ring=True, cap_ends=True, mat_idx=14, smooth=True)
        bm_box(bm, (0, 0.4, 2.44), (5.8, 12.8, 0.14), bevel=0.02, segments=1, mat_idx=26)
        # Side bulwark rub-rails, hanging rubber tires & stanchion safety railings!
        for sx in (-1, 1):
            bm_box(bm, (sx * 3.18, 0.9, 2.15), (0.14, 10.6, 0.18), bevel=0.02, segments=1, mat_idx=12)
            bm_box(bm, (sx * 3.05, 0.9, 3.18), (0.06, 10.4, 0.06), bevel=0.005, segments=1, mat_idx=13)
            for py in (-3.8, -1.4, 1.0, 3.4, 5.8):
                bm_cyl(bm, (sx * 3.05, py, 2.82), 0.032, 0.032, 0.76, segments=8, mat_idx=12)
            for ty in (-2.4, 0.2, 2.8):
                bm_torus(bm, (sx * 3.36, ty, 1.65), 0.34, 0.12, major_seg=14, minor_seg=8, rot=(0, math.pi / 2, 0), mat_idx=12)
        # Lower deckhouse w/ cabin doors & porthole windows
        bm_box(bm, (0, 1.6, 3.72), (4.2, 5.6, 2.48), bevel=0.04, segments=2, mat_idx=23)
        bm_box(bm, (0, 1.6, 5.00), (4.6, 6.0, 0.14), bevel=0.02, segments=1, mat_idx=12)
        for sx in (-2.14, 2.14):
            for py in (0.1, 1.8, 3.3):
                bm_torus(bm, (sx, py, 3.85), 0.28, 0.045, major_seg=14, minor_seg=6, rot=(0, math.pi / 2, 0), mat_idx=12)
                bm_cyl(bm, (sx, py, 3.85), 0.24, 0.24, 0.04, segments=12, rot=(0, math.pi / 2, 0), mat_idx=19)
        bm_box(bm, (0, -1.24, 3.55), (0.95, 0.08, 1.92), bevel=0.01, segments=1, mat_idx=12)
        # Upper glazed wrap-around wheelhouse + sun visor + wing rails!
        bm_box(bm, (0, 0.5, 5.88), (3.1, 2.6, 1.72), bevel=0.04, segments=2, mat_idx=23)
        bm_box(bm, (0, 0.5, 6.82), (3.65, 3.15, 0.16), bevel=0.02, segments=1, mat_idx=12)
        bm_detailed_window(bm, (0, -0.84, 6.02), 2.5, 0.88, 0.0, 0.16, 12, 13, 19, mullions_x=3, mullions_y=1)
        for sx, rz in ((-1.59, -math.pi / 2), (1.59, math.pi / 2)):
            bm_detailed_window(bm, (sx, 0.5, 6.02), 1.9, 0.88, rz, 0.16, 12, 13, 19, mullions_x=2, mullions_y=1)
        # Smokestack w/ collar bands + radar mast + anchor winch + bollards + lifering
        bm_cyl(bm, (0, 3.15, 6.45), 0.56, 0.48, 2.85, segments=18, mat_idx=17)
        bm_cyl(bm, (0, 3.15, 7.95), 0.48, 0.48, 0.46, segments=18, mat_idx=12)
        bm_torus(bm, (0, 3.15, 7.55), 0.52, 0.04, major_seg=18, minor_seg=6, mat_idx=12)
        bm_cyl(bm, (0, -0.4, 8.25), 0.09, 0.05, 3.2, segments=10, mat_idx=13)
        bm_box(bm, (0, -0.4, 8.95), (1.85, 0.12, 0.14), bevel=0.01, segments=1, mat_idx=12)
        bm_cyl(bm, (0, -5.0, 2.95), 0.42, 0.42, 0.85, segments=12, rot=(0, math.pi / 2, 0), mat_idx=12)
        bm_torus(bm, (2.18, 0.5, 3.72), 0.36, 0.08, major_seg=16, minor_seg=8, rot=(0, math.pi / 2, 0), mat_idx=17)
        obj = finalize_bm(bm, f"BLDG_{lid}_{lname}", col, mats, uv_scale=0.4, apply_auto_smooth_angle_deg=40.0)
        obj.rotation_euler = (0.0, 0.11, 0.0)  # Grounded listing pose!
        return obj

    elif lid == "C3":
        # Drowned Hotel — 3-story weathered plum/cream resort w/ recessed balconies, portico, flooded band, pool & umbrellas!
        bm_box(bm, (0, 2.0, 0.30), (15.8, 11.4, 0.60), bevel=0.04, segments=1, mat_idx=5)
        bm_box(bm, (0, 2.0, 1.35), (14.55, 9.75, 1.55), bevel=0.03, segments=1, mat_idx=5)  # flooded water-stain plinth!
        bm_box(bm, (0, 2.0, 6.05), (14.4, 9.6, 8.0), bevel=0.04, segments=1, mat_idx=1)
        bm_box(bm, (0, 2.0, 10.28), (15.1, 10.3, 0.52), bevel=0.03, segments=1, mat_idx=23)
        _add_all_4_windows(bm, 14.4, 9.6, 0.60, 3, 3.15, 23, 4, 19, 19, cols=5, side_cols=3, seed=idx)
        # Molded cantilevered balconies w/ steel guardrails!
        for fl in (1, 2):
            bz = 0.60 + fl * 3.15
            bm_box(bm, (0, -3.45, bz), (11.6, 1.45, 0.18), bevel=0.015, segments=1, mat_idx=4)
            bm_box(bm, (0, -4.12, bz + 0.96), (11.6, 0.07, 0.07), bevel=0.005, segments=1, mat_idx=12)
            for rx in (-5.6, -2.8, 0.0, 2.8, 5.6):
                bm_box(bm, (rx, -4.12, bz + 0.50), (0.06, 0.06, 0.94), bevel=0.004, segments=1, mat_idx=12)
        # Portico colonnade & raised turquoise tiled pool terrace + tilted umbrellas + loungers!
        for px in (-6.0, -3.0, 0.0, 3.0, 6.0):
            bm_box(bm, (px, -3.55, 2.15), (0.42, 0.42, 3.2), bevel=0.02, segments=1, mat_idx=23)
        bm_box(bm, (0, -5.85, 0.50), (13.0, 6.8, 0.85), bevel=0.03, segments=1, mat_idx=18)
        bm_box(bm, (0, -5.85, 0.96), (11.4, 5.2, 0.12), bevel=0.01, segments=1, mat_idx=16)
        for ux, uy, tilt in ((-4.8, -6.5, 0.35), (4.6, -5.8, -0.28)):
            bm_cyl(bm, (ux, uy, 1.88), 0.04, 0.04, 2.2, segments=8, rot=(tilt, 0.2, 0), mat_idx=12)
            bm_cyl(bm, (ux + tilt * 0.6, uy, 2.76), 1.38, 0.05, 0.52, segments=14, rot=(tilt, 0.2, 0), mat_idx=22)
        # Roof HVAC & skylight
        bm_box(bm, (3.2, 2.2, 10.95), (2.8, 2.0, 0.92), bevel=0.02, segments=1, mat_idx=13)
        bm_box(bm, (-3.4, 2.0, 10.85), (3.4, 2.4, 0.65), bevel=0.02, segments=1, mat_idx=12)
        bm_gutter_and_downpipe(bm, -7.4, 7.4, -2.9, 10.1, -6.9, 0.0, -1.0, mat_idx=12)
        return finalize_bm(bm, f"BLDG_{lid}_{lname}", col, mats, uv_scale=0.4, apply_auto_smooth_angle_deg=35.0)

    elif lid == "B2":
        # Pine Line Fire Lookout Tower — concrete piers, FULL 4-sided 3-tier X-braced timber frame, switchback stairs, catwalk railings & 360 glazed cab!
        for sx in (-1, 1):
            for sy in (-1, 1):
                p_bot = (sx * 2.55, sy * 2.55, 0.30)
                p_top = (sx * 1.95, sy * 1.95, 10.0)
                bm_box(bm, (p_bot[0], p_bot[1], 0.25), (0.68, 0.68, 0.50), bevel=0.02, segments=1, mat_idx=4)
                _add_x_brace(bm, p_bot, p_top, 0.26, 10)
        # 3 tiers of horizontal girts + FULL X-bracing on ALL 4 sides!
        z_levels = [0.4, 3.6, 6.8, 9.9]
        for ti in range(3):
            za, zb = z_levels[ti], z_levels[ti + 1]
            fa, fb = (za - 0.3) / 9.7, (zb - 0.3) / 9.7
            wa = 2.55 - 0.60 * fa
            wb = 2.55 - 0.60 * fb
            corners = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
            for i in range(4):
                c0, c1 = corners[i], corners[(i + 1) % 4]
                pa = (c0[0] * wa, c0[1] * wa, za)
                pb = (c1[0] * wa, c1[1] * wa, za)
                pc = (c0[0] * wb, c0[1] * wb, zb)
                pd = (c1[0] * wb, c1[1] * wb, zb)
                _add_x_brace(bm, pc, pd, 0.16, 11)
                _add_x_brace(bm, pa, pd, 0.09, 11)
                _add_x_brace(bm, pb, pc, 0.09, 11)
        # Switchback timber staircase rising inside tower frame through mid-landings!
        bm_staircase(bm, origin=(-0.9, -1.8, 0.0), width=0.92, rise_total=3.4, run_total=3.6, n_steps=12, mat_tread=26, mat_stringer=10, railing_side=-1)
        bm_box(bm, (0.0, 2.0, 3.45), (3.6, 1.35, 0.14), bevel=0.01, segments=1, mat_idx=11)
        bm_staircase(bm, origin=(0.9, -1.8, 3.45), width=0.92, rise_total=3.4, run_total=3.6, n_steps=12, mat_tread=26, mat_stringer=10, railing_side=1)
        bm_box(bm, (0.0, 2.0, 6.85), (3.4, 1.35, 0.14), bevel=0.01, segments=1, mat_idx=11)
        bm_staircase(bm, origin=(0.0, -1.6, 6.85), width=0.92, rise_total=3.15, run_total=3.2, n_steps=11, mat_tread=26, mat_stringer=10, railing_side=-1)
        # Catwalk deck + wrap-around safety railings + knee braces!
        bm_box(bm, (0, 0, 10.05), (5.9, 5.9, 0.22), bevel=0.02, segments=1, mat_idx=26)
        for s in (-1, 1):
            bm_box(bm, (0, s * 2.86, 11.12), (5.56, 0.08, 0.07), bevel=0.005, segments=1, mat_idx=10)
            bm_box(bm, (0, s * 2.86, 10.62), (5.56, 0.06, 0.06), bevel=0.004, segments=1, mat_idx=11)
            bm_box(bm, (s * 2.86, 0, 11.12), (0.08, 5.56, 0.07), bevel=0.005, segments=1, mat_idx=10)
            bm_box(bm, (s * 2.86, 0, 10.62), (0.06, 5.56, 0.06), bevel=0.004, segments=1, mat_idx=11)
            for k in (-2.8, -1.4, 0, 1.4, 2.8):
                bm_box(bm, (k, s * 2.86, 10.62), (0.07, 0.07, 1.05), bevel=0.004, segments=1, mat_idx=10)
                bm_box(bm, (s * 2.86, k, 10.62), (0.07, 0.07, 1.05), bevel=0.004, segments=1, mat_idx=10)
        bm_box(bm, (0, 0, 11.45), (3.8, 3.8, 2.6), bevel=0.02, segments=1, mat_idx=10)
        for side_r in (0, math.pi / 2, math.pi, -math.pi / 2):
            vx, vy = math.sin(side_r) * 1.94, -math.cos(side_r) * 1.94
            bm_detailed_window(bm, (vx, vy, 11.78), 2.85, 1.38, side_r, 0.16, 12, 11, 19, mullions_x=3, mullions_y=1)
        bm_pitched_shingle_roof(bm, 0, 0, 12.75, 4.2, 4.2, 1.45, 0.72, 0.72, 11, 7, 12, 10, 10, tile_courses=6)
        bm_cyl(bm, (1.85, 1.85, 15.2), 0.05, 0.03, 3.4, segments=8, mat_idx=17)
        return finalize_bm(bm, f"BLDG_{lid}_{lname}", col, mats, uv_scale=0.5, apply_auto_smooth_angle_deg=35.0)

    elif lid == "D4":
        # Master Relay — brutalist dam-intake bunker, wing buttresses, recessed trash-rack grilles, blast door,
        # crest catwalk railing, TWIN X-braced lattice masts, microwave dishes & triple PA horns! (ZERO z-fighting!)
        bm_box(bm, (0, 0, 0.40), (17.2, 11.2, 0.80), bevel=0.04, segments=2, mat_idx=5)
        for sx in (-5.6, 5.6):
            bm_box(bm, (sx, 0, 4.9), (3.6, 7.6, 8.2), bevel=0.05, segments=2, mat_idx=5)
            bm_box(bm, (sx, -4.45, 3.2), (1.45, 1.8, 5.2), rot=(-0.22, 0, 0), bevel=0.04, segments=1, mat_idx=4)
        bm_box(bm, (0, 0, 9.65), (14.9, 7.8, 1.32), bevel=0.06, segments=2, mat_idx=4)  # raised cleanly ABOVE pillars (z=9.0..10.31)!
        # Recessed central intake bay w/ steel trash-rack grille & heavy blast door!
        bm_box(bm, (0, 0.8, 4.4), (7.6, 5.6, 8.0), bevel=0.04, segments=1, mat_idx=5)
        for gi in range(9):
            bm_box(bm, (-2.8 + gi * 0.70, -2.05, 2.8), (0.09, 0.14, 4.2), bevel=0.005, segments=1, mat_idx=12)
        for gz in (1.2, 2.6, 4.0):
            bm_box(bm, (0, -2.06, gz), (6.2, 0.12, 0.08), bevel=0.004, segments=1, mat_idx=12)
        bm_box(bm, (5.6, -3.86, 2.05), (1.45, 0.14, 2.45), bevel=0.012, segments=1, mat_idx=12)
        bm_torus(bm, (5.6, -3.96, 2.05), 0.24, 0.03, major_seg=14, minor_seg=6, rot=(math.pi / 2, 0, 0), mat_idx=17)
        # Roof catwalk safety railings + warning beacons
        bm_box(bm, (0, -3.72, 11.35), (14.6, 0.08, 0.08), bevel=0.005, segments=1, mat_idx=17)
        for rx in (-7.0, -3.5, 0.0, 3.5, 7.0):
            bm_box(bm, (rx, -3.72, 10.85), (0.07, 0.07, 1.02), bevel=0.004, segments=1, mat_idx=12)
        # Twin X-braced steel lattice transmission masts + microwave dish + triple PA speaker horns!
        _add_lattice_mast(bm, -4.6, 1.4, 10.3, 8.8, 1.1, 0.35, 6, mat_idx=12)
        _add_lattice_mast(bm, 4.6, 1.4, 10.3, 8.8, 1.1, 0.35, 6, mat_idx=12)
        bm_box(bm, (0, 1.4, 16.2), (9.2, 0.24, 0.36), bevel=0.01, segments=1, mat_idx=13)
        bm_cyl(bm, (-4.6, 0.65, 14.5), 0.85, 0.18, 0.42, segments=18, rot=(math.pi / 2, 0, 0), mat_idx=13)
        for ha in (-0.65, 0.0, 0.65):
            bm_cyl(bm, (math.sin(ha) * 1.4, 0.9, 16.5), 0.16, 0.62, 1.25, segments=16, rot=(1.38, 0, ha), mat_idx=17)
        for bx in (-4.6, 4.6):
            bm_cyl(bm, (bx, 1.4, 19.3), 0.16, 0.16, 0.26, segments=10, mat_idx=25)
        return finalize_bm(bm, f"BLDG_{lid}_{lname}", col, mats, uv_scale=0.35, apply_auto_smooth_angle_deg=35.0)

    elif lid == "K4":
        # Dispatch Perch — brick signal base w/ framed door & windows + UPPER LANDING DECK w/ entry door, awning & railing returning cleanly around stair top!
        bm_box(bm, (0, 0, 0.24), (8.6, 5.8, 0.48), bevel=0.02, segments=1, mat_idx=5)
        bm_box(bm, (0, 0, 2.38), (8.2, 5.4, 3.8), bevel=0.03, segments=1, mat_idx=3)
        _add_doorway(bm, -1.8, -2.72, 0.48, 1.15, 2.15, 12, 10, 4, 17, 12, stripe=True, awning=False)
        bm_detailed_window(bm, (1.6, -2.74, 2.15), 1.4, 1.15, 0.0, 0.18, 12, 4, 19, mullions_x=2, mullions_y=2)
        # Upper timber signal cab + cantilevered wrap landing at east stair top!
        bm_box(bm, (0, 0, 5.75), (9.0, 6.2, 2.95), bevel=0.03, segments=1, mat_idx=26)
        bm_detailed_window(bm, (0, -3.14, 6.08), 7.6, 1.52, 0.0, 0.18, 12, 4, 19, mullions_x=6, mullions_y=1)
        bm_detailed_window(bm, (0, 3.14, 6.08), 7.6, 1.52, math.pi, 0.18, 12, 4, 19, mullions_x=6, mullions_y=1)
        bm_pitched_shingle_roof(bm, 0, 0, 7.22, 9.2, 6.4, 1.72, 0.58, 0.58, 12, 7, 12, 10, 26, tile_courses=6)
        bm_gutter_and_downpipe(bm, -4.9, 4.9, -3.6, 7.22, -4.3, 0.0, -1.0, mat_idx=12)
        # Upper landing platform deck at East wall + REAL entry door + awning + railing returning around stair top!
        bm_box(bm, (5.25, 1.25, 4.22), (1.75, 2.55, 0.18), bevel=0.012, segments=1, mat_idx=11)
        for py in (0.15, 2.35):
            bm_box(bm, (6.02, py, 2.10), (0.18, 0.18, 4.20), bevel=0.01, segments=1, mat_idx=12)
            bm_box(bm, (6.02, py, 4.82), (0.08, 0.08, 1.05), bevel=0.005, segments=1, mat_idx=12)
        bm_box(bm, (6.02, 1.25, 5.30), (0.08, 2.45, 0.08), bevel=0.005, segments=1, mat_idx=12)
        bm_box(bm, (5.25, 2.46, 5.30), (1.65, 0.08, 0.08), bevel=0.005, segments=1, mat_idx=12)
        # Entry door ON East cab wall meeting landing deck!
        bm_box(bm, (4.54, 1.25, 5.32), (0.12, 1.05, 2.08), bevel=0.008, segments=1, mat_idx=15)
        bm_box(bm, (4.96, 1.25, 6.52), (0.95, 1.45, 0.09), rot=(0, 0.25, 0), bevel=0.006, segments=1, mat_idx=12)
        bm_staircase(bm, (5.25, -4.35, 0.0), 1.15, 4.22, 4.45, 15, mat_tread=12, mat_stringer=14, railing_side=1)
        _add_chimney(bm, -3.2, 1.8, 7.22, 1.72, 3.2, 3, 4, 12)
        return finalize_bm(bm, f"BLDG_{lid}_{lname}", col, mats, uv_scale=0.5, apply_auto_smooth_angle_deg=35.0)

    elif lid == "K2":
        bm_box(bm, (0, 0, 0.25), (17.5, 11.5, 0.5), bevel=0.03, segments=1, mat_idx=5)
        bm_box(bm, (0, 0, 4.1), (16.8, 10.6, 7.2), bevel=0.04, segments=1, mat_idx=8)
        bm_pitched_shingle_roof(bm, 0, 0, 7.7, 16.8, 10.6, 2.6, 0.5, 0.5, 12, 8, 13, 12, 8, corrugated=True)
        bm_box(bm, (0, 0, 10.65), (12.0, 3.2, 1.4), bevel=0.02, segments=1, mat_idx=19)
        for bx in (-4.4, 4.4):
            bm_box(bm, (bx, -5.36, 2.95), (4.6, 0.26, 5.2), bevel=0.02, segments=1, mat_idx=12)
            bm_box(bm, (bx, -5.45, 2.95), (4.0, 0.16, 4.8), bevel=0.01, segments=1, mat_idx=9)
        bm_gutter_and_downpipe(bm, -8.8, 8.8, -5.8, 7.7, -8.2, 0.0, -1.0, mat_idx=12)
        return finalize_bm(bm, f"BLDG_{lid}_{lname}", col, mats, uv_scale=0.45, apply_auto_smooth_angle_deg=35.0)

    elif lid == "G1":
        bm_box(bm, (-1.2, 0, 6.4), (10.5, 9.0, 12.8), bevel=0.04, segments=1, mat_idx=3)
        bm_box(bm, (-1.2, 0, 13.05), (11.0, 9.5, 0.52), bevel=0.03, segments=1, mat_idx=4)
        _add_all_4_windows(bm, 10.5, 9.0, 0.4, 4, 3.0, 12, 4, 19, 19, cols=4, side_cols=3, seed=idx)
        for sx in (4.8, 6.8):
            for sy in (-1.2, 1.2):
                bm_box(bm, (sx, sy, 7.2), (0.18, 0.18, 14.4), bevel=0.01, segments=1, mat_idx=12)
        for zf in range(0, 15, 2):
            bm_box(bm, (5.8, -1.2, zf + 0.5), (2.1, 0.12, 0.12), bevel=0.006, segments=1, mat_idx=13)
        bm_box(bm, (5.8, 0.0, 6.2), (1.8, 2.0, 2.4), bevel=0.02, segments=1, mat_idx=17)
        return finalize_bm(bm, f"BLDG_{lid}_{lname}", col, mats, uv_scale=0.45, apply_auto_smooth_angle_deg=35.0)

    elif lid == "H3":
        # Casting Floor — foundry bay w/ concrete plinth, corrugated walls, roll-up bays, industrial ribbon windows,
        # external crane runway beam + gussets, flue stack w/ guy stays & roof monitor!
        bm_box(bm, (0, 0, 0.30), (16.8, 11.4, 0.60), bevel=0.03, segments=1, mat_idx=5)
        bm_box(bm, (0, 0, 4.80), (16.2, 10.8, 8.4), bevel=0.04, segments=1, mat_idx=14)
        for sx in (-8.1, -4.05, 0.0, 4.05, 8.1):
            bm_box(bm, (sx, -5.48, 4.80), (0.34, 0.24, 8.4), bevel=0.01, segments=1, mat_idx=12)
            bm_box(bm, (sx, 5.48, 4.80), (0.34, 0.24, 8.4), bevel=0.01, segments=1, mat_idx=12)
        for wx in (-5.9, -2.0, 2.0, 5.9):
            bm_detailed_window(bm, (wx, -5.45, 6.95), 2.8, 1.65, 0.0, 0.16, 12, 5, 19, mullions_x=4, mullions_y=2)
            bm_detailed_window(bm, (wx, 5.45, 6.95), 2.8, 1.65, math.pi, 0.16, 12, 5, 19, mullions_x=4, mullions_y=2)
        for bx in (-4.1, 4.1):
            bm_box(bm, (bx, -5.46, 2.45), (3.4, 0.22, 3.8), bevel=0.015, segments=1, mat_idx=12)
            bm_box(bm, (bx, -5.54, 2.45), (2.95, 0.12, 3.45), bevel=0.008, segments=1, mat_idx=9)
        bm_box(bm, (0, -5.48, 2.25), (1.45, 0.26, 2.6), bevel=0.01, segments=1, mat_idx=17)
        bm_box(bm, (0, -5.56, 2.25), (1.15, 0.12, 2.3), bevel=0.006, segments=1, mat_idx=12)
        # Side exhaust louvers + furnace pipework
        for sy_s, rz in ((-8.16, -math.pi / 2), (8.16, math.pi / 2)):
            bm_detailed_window(bm, (sy_s, 0.0, 6.9), 4.6, 1.45, rz, 0.16, 12, 5, 19, mullions_x=5, mullions_y=2)
        bm_pitched_shingle_roof(bm, 0, 0, 9.0, 16.2, 10.8, 2.4, 0.5, 0.5, 12, 9, 12, 12, 14, corrugated=True)
        bm_box(bm, (0, 0, 11.75), (12.8, 2.8, 1.3), bevel=0.02, segments=1, mat_idx=19)
        bm_cyl(bm, (5.8, 2.8, 12.2), 0.72, 0.52, 7.2, segments=16, mat_idx=21)
        bm_torus(bm, (5.8, 2.8, 14.2), 0.66, 0.06, major_seg=16, minor_seg=6, mat_idx=12)
        # External overhead gantry crane runway girder + knee brackets + trolley hoist!
        bm_box(bm, (0, -6.45, 4.95), (15.8, 0.48, 0.68), bevel=0.02, segments=1, mat_idx=17)
        bm_box(bm, (0, -6.45, 5.34), (15.8, 0.22, 0.10), bevel=0.01, segments=1, mat_idx=12)
        bm_box(bm, (-2.6, -6.45, 4.55), (0.95, 0.68, 0.45), bevel=0.01, segments=1, mat_idx=12)
        for sx in (-6.8, 0.0, 6.8):
            if sx != 0.0:
                bm_box(bm, (sx, -6.45, 2.55), (0.42, 0.42, 4.5), bevel=0.02, segments=1, mat_idx=12)
                bm_box(bm, (sx, -6.45, 0.22), (0.85, 0.85, 0.44), bevel=0.02, segments=1, mat_idx=5)
                _add_x_brace(bm, (sx, -5.5, 3.6), (sx, -6.42, 4.68), 0.12, 12)
        bm_gutter_and_downpipe(bm, -8.6, 8.6, -5.9, 9.0, -7.8, 0.0, -1.0, mat_idx=12)
        return finalize_bm(bm, f"BLDG_{lid}_{lname}", col, mats, uv_scale=0.45, apply_auto_smooth_angle_deg=35.0)

    elif lid == "F4":
        # Hearing Hall — civic rotunda w/ stepped plinth, pilaster ring, clerestory drum windows, ribbed slate dome,
        # lantern cupola, wide grand portico steps, colonnade pilasters & recessed double glass entry doors!
        bm_cyl(bm, (0, 0.8, 0.35), 8.2, 7.9, 0.70, segments=28, mat_idx=5)
        bm_cyl(bm, (0, 0.8, 4.65), 7.4, 7.4, 8.2, segments=28, mat_idx=1)
        bm_cyl(bm, (0, 0.8, 8.85), 7.75, 7.75, 0.48, segments=28, mat_idx=23)
        for wi in range(10):
            ang = wi * 2 * math.pi / 10
            if math.sin(ang) < -0.55:
                continue  # skip behind portico
            wx = math.cos(ang) * 7.44
            wy = 0.8 + math.sin(ang) * 7.44
            bm_detailed_window(bm, (wx, wy, 5.4), 1.65, 2.6, ang + math.pi / 2, 0.22, 12, 23, 19, mullions_x=2, mullions_y=3)
            px = math.cos(ang + math.pi / 10) * 7.42
            py = 0.8 + math.sin(ang + math.pi / 10) * 7.42
            bm_box(bm, (px, py, 4.65), (0.38, 0.34, 8.1), rot=(0, 0, ang + math.pi / 10 + math.pi / 2), bevel=0.012, segments=1, mat_idx=23)
        # Stepped slate rotunda dome + lantern cupola + bell spire!
        bm_cyl(bm, (0, 0.8, 9.65), 7.85, 5.5, 1.35, segments=28, mat_idx=7)
        bm_cyl(bm, (0, 0.8, 10.65), 5.5, 2.5, 0.95, segments=28, mat_idx=7)
        bm_cyl(bm, (0, 0.8, 11.75), 1.85, 1.85, 1.55, segments=16, mat_idx=23)
        bm_cyl(bm, (0, 0.8, 12.85), 2.1, 0.35, 0.95, segments=16, mat_idx=7)
        bm_cyl(bm, (0, 0.8, 13.75), 0.08, 0.04, 1.25, segments=10, mat_idx=17)
        # Grand entry portico w/ stepped podium, fluted columns, cornice fascia & triple recessed glass doors!
        bm_box(bm, (0, -6.2, 0.22), (11.6, 3.8, 0.44), bevel=0.02, segments=1, mat_idx=5)
        bm_box(bm, (0, -6.6, 0.56), (11.0, 3.0, 0.28), bevel=0.015, segments=1, mat_idx=4)
        bm_box(bm, (0, -5.4, 3.45), (10.8, 3.2, 5.7), bevel=0.04, segments=1, mat_idx=23)
        for px in (-4.4, -2.2, 0.0, 2.2, 4.4):
            bm_cyl(bm, (px, -7.25, 0.84), 0.36, 0.36, 0.30, segments=14, mat_idx=4)
            bm_cyl(bm, (px, -7.25, 3.25), 0.26, 0.22, 4.7, segments=14, mat_idx=23)
            bm_box(bm, (px, -7.25, 5.68), (0.68, 0.68, 0.24), bevel=0.01, segments=1, mat_idx=4)
        for dx in (-3.2, 0.0, 3.2):
            bm_detailed_window(bm, (dx, -7.02, 2.15), 1.65, 2.65, 0.0, 0.20, 12, 4, 19, mullions_x=2, mullions_y=2)
        for sx in (-3.2, 3.2):
            bm_detailed_window(bm, (sx, -7.02, 4.75), 1.55, 1.15, 0.0, 0.18, 12, 4, 19, mullions_x=2, mullions_y=1)
        bm_box(bm, (0, -6.6, 6.18), (11.5, 2.9, 0.82), bevel=0.02, segments=1, mat_idx=4)
        bm_box(bm, (0, -7.95, 6.12), (11.2, 0.22, 0.42), bevel=0.01, segments=1, mat_idx=17)
        return finalize_bm(bm, f"BLDG_{lid}_{lname}", col, mats, uv_scale=0.4, apply_auto_smooth_angle_deg=35.0)

    elif lid == "L4":
        for sx in (-3.6, 3.6):
            bm_box(bm, (sx, 0, 2.0), (2.6, 14.5, 4.0), bevel=0.05, segments=2, mat_idx=5)
        bm_box(bm, (0, 0, 0.35), (4.6, 14.5, 0.7), bevel=0.02, segments=1, mat_idx=16)
        for s in (-1, 1):
            bm_box(bm, (s * 1.15, -3.2, 2.2), (2.6, 0.28, 3.6), rot=(0, 0, s * 0.42), bevel=0.02, segments=1, mat_idx=11)
            bm_box(bm, (s * 1.15, 3.2, 2.2), (2.6, 0.28, 3.6), rot=(0, 0, s * 0.42), bevel=0.02, segments=1, mat_idx=11)
            bm_torus(bm, (s * 3.1, -3.2, 4.5), 0.42, 0.04, major_seg=16, minor_seg=8, rot=(math.pi / 2, 0, 0), mat_idx=17)
        bm_box(bm, (0, 0.0, 4.18), (9.2, 1.6, 0.22), bevel=0.02, segments=1, mat_idx=10)
        return finalize_bm(bm, f"BLDG_{lid}_{lname}", col, mats, uv_scale=0.4, apply_auto_smooth_angle_deg=35.0)

    # === REMAINING 39 LANDMARKS (all 4 sides windowed, gutters, stoops, awnings, chimneys, rooftop clutter!) ===
    w = 9.0 + rng.uniform(-1.0, 4.2)
    d = 7.4 + rng.uniform(-0.8, 3.0)
    floors = 1 + (idx % 3) + (1 if dist in ("F", "G") else 0)
    fh = 3.05 + rng.uniform(-0.12, 0.30)
    h = floors * fh

    bm_box(bm, (0, 0, 0.28), (w + 0.65, d + 0.65, 0.56), bevel=0.03, segments=1, mat_idx=5)
    bm_box(bm, (0, 0, 0.56 + h * 0.5), (w, d, h), bevel=0.04, segments=1, mat_idx=wm)
    for sx in (-w * 0.5, w * 0.5):
        for sy in (-d * 0.5, d * 0.5):
            bm_box(bm, (sx, sy, 0.56 + h * 0.5), (0.38, 0.38, h - 0.06), bevel=0.015, segments=1, mat_idx=4)

    if dist in ("A", "D", "F", "G"):
        bm_box(bm, (0, 0, 0.56 + h + 0.38), (w + 0.45, d + 0.45, 0.76), bevel=0.03, segments=1, mat_idx=4 if dist != "F" else 23)
        if dist == "G":
            for fl in range(1, floors):
                bz = 0.56 + fl * fh
                bm_box(bm, (0, -d * 0.5 - 0.62, bz), (w * 0.68, 1.25, 0.16), bevel=0.015, segments=1, mat_idx=4)
                bm_box(bm, (0, -d * 0.5 - 1.20, bz + 0.94), (w * 0.68, 0.07, 0.07), bevel=0.005, segments=1, mat_idx=12)
                for rx in (-w * 0.32, 0.0, w * 0.32):
                    bm_box(bm, (rx, -d * 0.5 - 1.20, bz + 0.48), (0.05, 0.05, 0.92), bevel=0.004, segments=1, mat_idx=12)
            bm_cyl(bm, (w * 0.25, d * 0.18, 0.56 + h + 1.85), 1.05, 1.05, 2.1, segments=16, mat_idx=11)
        elif dist == "A":
            bm_box(bm, (w * 0.36, 0, 0.56 + h * 0.72), (2.4, 2.8, h * 1.45), bevel=0.03, segments=1, mat_idx=5)
            bm_cyl(bm, (-w * 0.28, d * 0.2, 0.56 + h + 1.9), 0.72, 0.62, 3.6, segments=16, mat_idx=21)
        elif dist == "D":
            for bx in (-w * 0.38, 0, w * 0.38):
                bm_box(bm, (bx, -d * 0.5 - 0.45, 0.56 + h * 0.45), (0.65, 0.9, h * 0.9), rot=(-0.08, 0, 0), bevel=0.03, segments=1, mat_idx=5)
        else:
            bm_box(bm, (0, 0, 0.56 + h + 1.15), (w * 0.48, d * 0.42, 0.92), bevel=0.02, segments=1, mat_idx=19)
    else:
        is_corr = dist in ("E", "H", "K")
        bm_pitched_shingle_roof(bm, 0, 0, 0.56 + h, w - 0.04, d - 0.04, 1.95, 0.48, 0.48, 12 if is_corr else 11, rm, 12, 10, wm, tile_courses=7, corrugated=is_corr)
        _add_chimney(bm, -w * 0.28, d * 0.16, 0.56 + h, 1.95, d * 0.5, 3, 4, 12)
        if dist == "B":
            bm_cyl(bm, (w * 0.34, d * 0.28, 0.56 + h + 3.2), 0.12, 0.05, 6.4, segments=10, mat_idx=17)
        elif dist == "H":
            bm_cyl(bm, (-w * 0.32, d * 0.24, 0.56 + h + 3.2), 0.56, 0.42, 6.4, segments=16, mat_idx=3)
        elif dist == "J":
            bm_box(bm, (0, -d * 0.5 - 1.05, 3.05), (w * 0.90, 2.0, 0.12), rot=(0.28, 0, 0), bevel=0.01, segments=1, mat_idx=22)
        elif dist == "L":
            bm_box(bm, (0, -d * 0.5 - 1.6, 0.42), (w + 1.0, 3.2, 0.22), bevel=0.02, segments=1, mat_idx=26)

    # Cap each storey with a shadow line. Keep the entrance below the first band.
    for floor in range(1, floors):
        z = 0.56 + floor * fh
        for side in (-1, 1):
            bm_box(bm, (0, side*d/2, z), (w+.26, .22, .14), mat_idx=6)
            bm_box(bm, (side*w/2, 0, z), (.22, d+.26, .14), mat_idx=6)
    # Service louvres with a folded rain hood on the blank side-wall bay.
    for side in (-1, 1):
        x = side * (w/2 + .045)
        bm_box(bm, (x, 0, 2.22), (.11, 1.12, .82), mat_idx=5)
        bm_box(bm, (x+side*.10, 0, 2.66), (.30, 1.22, .06), mat_idx=12)
        for row in range(6):
            bm_box(bm, (x+side*.085, 0, 1.93+row*.115), (.14, .98, .045),
                   rot=(0, side*.38, 0), mat_idx=13)
    _add_doorway(bm, 0.0, -d * 0.5 - 0.02, 0.56, 1.38, 2.22, 12, 15 if dist == "I" else 10, 4, 17, 12, stripe=True, awning=(dist != "J"))
    _add_all_4_windows(bm, w, d, 0.56, floors, fh, 12 if dist in ("H", "K", "D", "A") else 10, 4, 19, 19, cols=max(2, int(w / 3.4)), side_cols=max(1, int(d / 3.8)), seed=idx, entrance=True)
    bm_gutter_and_downpipe(bm, -w * 0.5 - 0.3, w * 0.5 + 0.3, -d * 0.5 - 0.44, 0.56 + h, -w * 0.5 + 0.35, 0.0, -1.0, mat_idx=12)
    return finalize_bm(bm, f"BLDG_{lid}_{lname}", col, mats, uv_scale=0.45, apply_auto_smooth_angle_deg=35.0)


def _add_home_archetype(fname: str, wmat: int, rmat: int, w: float, d: float, h: float, cond: str, mats, col, idx: int, walkable=False) -> bpy.types.Object:
    bm = bmesh.new()
    eff_wmat = 23 if cond == "Damaged" else wmat
    bm_box(bm, (0, 0, 0.25), (w + 0.48, d + 0.48, 0.50), bevel=0.03, segments=1, mat_idx=5)
    if walkable:
        # The overview model is solid. Give the playable ground floor two clear exits.
        from blender.pipeline.p78_geom import bm_wall_with_openings
        for side in (-1, 1):
            y = side * (d / 2 - 0.09)
            bm_wall_with_openings(bm, (-w/2, y), (w/2, y), 0.5, 0.5+h, 0.18,
                                  [(w/2, 1.15, 0.5, 2.62)], mat_idx=eff_wmat)
            bm_box(bm, (side*(w/2-0.09), 0, 0.5+h/2), (0.18, d, h), mat_idx=eff_wmat)
        bm_box(bm, (0, 0, 3.4), (w, d, 0.18), mat_idx=26)
        # Bed, pillow, table, evidence tray and shelving leave a clear central aisle.
        for pos, size, material in [
            ((-w/2+1, 1, .72), (1.1, 2, .44), 10),
            ((-w/2+1, 1, 1), (1.1, 2, .16), 0),
            ((-w/2+1, 1.72, 1.14), (.8, .4, .12), 2),
            ((w/2-1.2, 1, 1.25), (1.2, .7, .09), 26),
            ((w/2-1.2, 1, 1.34), (.45, .32, .08), 17),
        ]:
            bm_box(bm, pos, size, bevel=.035, segments=2, mat_idx=material)
        for x in (-.5,.5):
            for y in (-.26,.26):
                bm_box(bm, (w/2-1.2+x, 1+y, .86), (.07,.07,.72), mat_idx=10)
        for level in range(5):
            bm_box(bm, (-w/2+.39,-1.8,.86+level*.35), (.43,1.6,.06), mat_idx=26)
    else:
        bm_box(bm, (0, 0, 0.50 + h * 0.5), (w, d, h), bevel=0.04, segments=1, mat_idx=eff_wmat)
    for sx in (-w * 0.5, w * 0.5):
        for sy in (-d * 0.5, d * 0.5):
            bm_box(bm, (sx, sy, 0.50 + h * 0.5), (0.30, 0.30, h - 0.06), bevel=0.01, segments=1, mat_idx=6)

    if fname == "Flood_House":
        bm_box(bm, (0, -d * 0.5 - 1.2, 0.95), (w + 0.2, 2.4, 0.16), bevel=0.02, segments=1, mat_idx=26)
        for sx in (-w * 0.45, 0.0, w * 0.45):
            bm_cyl(bm, (sx, -d * 0.5 - 2.1, 0.48), 0.14, 0.14, 0.96, segments=10, mat_idx=10)
    elif fname == "WalkUp_Flat":
        for bz in (3.6, 6.6):
            bm_box(bm, (0, -d * 0.5 - 0.62, bz), (w * 0.72, 1.22, 0.14), bevel=0.015, segments=1, mat_idx=4)
            for post in range(17):
                bm_box(bm, ((post-8)*w*.044, -d/2-1.18, bz+.47), (.045, .045, .90), mat_idx=12)
            for side in (-1, 1):
                bm_box(bm, (side*w*.352, -d/2-.59, bz+.92), (.06, 1.18, .06), mat_idx=12)
            bm_box(bm, (0, -d * 0.5 - 1.18, bz + 0.92), (w * 0.72, 0.06, 0.06), bevel=0.004, segments=1, mat_idx=12)
        bm_box(bm, (0, 0, 0.50 + h + 0.28), (w + 0.32, d + 0.32, 0.56), bevel=0.02, segments=1, mat_idx=5)
    elif fname == "Quarry_Terrace":
        bm_box(bm, (w * 0.5 + 0.65, 0.5, 0.72), (1.3, 2.0, 1.2), bevel=0.03, segments=1, mat_idx=6)
    elif fname == "Rail_Lodging":
        bm_box(bm, (-w * 0.42, -d * 0.5 - 0.7, 0.45), (3.2, 1.4, 0.22), rot=(0.14, 0, 0), bevel=0.02, segments=1, mat_idx=26)

    if fname != "WalkUp_Flat":
        bm_pitched_shingle_roof(bm, 0, 0, 0.50 + h, w - 0.04, d - 0.04, 1.85, 0.44, 0.44, 11, rmat, 12, 10, eff_wmat, tile_courses=6, corrugated=(rmat == 8))
    _add_chimney(bm, -w * 0.28, d * 0.18, 0.50 + h, 1.85, d * 0.5, 3, 4, 12, broken=(cond == "Damaged"))

    # Shutters fold against the front wall, clear of the centre aisle and downpipe.
    if cond != "Damaged":
        for side in (-1, 1):
            x = side * (.34*w - 1.04)
            y = -d/2 - .075
            timber = 15 if cond == "Authored" else 11
            for plank in range(4):
                bm_box(bm, (x+(plank-1.5)*.135, y, 2.05), (.126, .08, 1.32), mat_idx=timber)
            for z in (1.58, 2.52):
                bm_box(bm, (x, y-.052, z), (.56, .035, .08), mat_idx=12)
                bm_cyl(bm, (x+side*.25, y-.08, z), .035, .035, .16, segments=8, mat_idx=13)
    # Recessed lintel and stone jambs make the playable rear exit legible.
    if walkable:
        for side in (-1, 1):
            bm_box(bm, (side*.65, d/2, 1.56), (.14, .25, 2.12), mat_idx=6)
        bm_box(bm, (0, d/2, 2.72), (1.62, .30, .20), mat_idx=6)

    # Full doorways + ALL 4 facades windowed!
    boarded = (cond == "Damaged")
    _add_doorway(bm, 0, -d * 0.5 - 0.02, 0.50, 1.15, 2.12, 10, 15 if cond == "Authored" else 11, 4, 17, 12, stripe=(cond == "Adapted"), awning=(cond != "Damaged"), opened=walkable)
    _add_all_4_windows(bm, w, d, 0.50, max(1, int(h / 3.0)), 3.0, 10, 4, 19, 19, cols=2, side_cols=2, seed=idx)
    if boarded:
        for wx in (-w * 0.34, w * 0.34):
            bm_detailed_window(bm, (wx, -d * 0.5 - 0.12, 2.05), 1.32, 1.24, 0.0, 0.16, 10, 4, 19, boarded=True, mat_board=11, seed=idx + int(wx * 10))
    bm_gutter_and_downpipe(bm, -w * 0.5 - 0.3, w * 0.5 + 0.3, -d * 0.5 - 0.42, 0.50 + h, -w * 0.5 + 0.35, 0.0, -1.0, mat_idx=12)

    if cond == "Adapted":
        # Unmistakable survivor adaptation: bright orange tarp lean-to on posts + stovepipe + radio mast + dish + rain barrel + crates + sandbags!
        bm_box(bm, (w * 0.5 + 1.25, 0, 2.45), (2.5, 4.2, 0.10), rot=(0, 0.25, 0), bevel=0.01, segments=1, mat_idx=22)
        for py in (-1.9, 1.9):
            bm_box(bm, (w * 0.5 + 2.38, py, 1.08), (0.12, 0.12, 2.16), bevel=0.008, segments=1, mat_idx=10)
        bm_cyl(bm, (w * 0.36, -d * 0.18, 0.50 + h + 3.2), 0.05, 0.025, 4.8, segments=8, mat_idx=13)
        bm_cyl(bm, (w * 0.36, -d * 0.18, 0.50 + h + 2.6), 0.52, 0.10, 0.22, segments=14, rot=(1.1, 0, 0.4), mat_idx=13)
        bm_cyl(bm, (-w * 0.32, -d * 0.5 - 0.72, 0.48), 0.35, 0.33, 0.96, segments=14, mat_idx=16)  # blue rain barrel
        bm_box(bm, (w * 0.5 + 0.85, -0.85, 0.44), (0.86, 0.86, 0.86), bevel=0.01, segments=1, mat_idx=26)
        bm_box(bm, (w * 0.5 + 0.85, 0.15, 0.38), (0.76, 0.76, 0.76), bevel=0.01, segments=1, mat_idx=26)
        for si in range(3):
            bm_box(bm, (-w * 0.20 + si * 0.46, -d * 0.5 - 0.45, 0.18), (0.44, 0.28, 0.16), bevel=0.04, segments=2, mat_idx=6)
    elif cond == "Damaged":
        # Unmistakable battle/storm damage: crooked fallen roof corrugated patch, dark scorch band, collapsed awning/timber rubble!
        bm_box(bm, (w * 0.18, -d * 0.20, 0.50 + h + 1.05), (2.8, 2.2, 0.10), rot=(0.48, 0.22, 0.24), bevel=0.008, segments=1, mat_idx=9)
        bm_box(bm, (-w * 0.34, -d * 0.5 - 0.08, 3.10), (1.45, 0.04, 0.95), bevel=0.004, segments=1, mat_idx=12)  # fire scorch above window
        for ri in range(6):
            bm_box(bm, (-w * 0.38 + ri * 0.32, -d * 0.5 - 0.78 - (ri % 2) * 0.25, 0.22 + (ri % 3) * 0.10),
                   (1.05, 0.28, 0.14), rot=(0.25 * (ri % 2), 0.32, 0.55 * ri), bevel=0.01, segments=1, mat_idx=11 if ri % 2 == 0 else 5)

    return finalize_bm(bm, f"HOME_{fname}_{cond}", col, mats, uv_scale=0.45, apply_auto_smooth_angle_deg=35.0)


def build_catalog(scene: bpy.types.Scene, *, playable_csv=None):
    p = build_p7_material_palette()
    timber_vert = p.get("wood_post_vert", p["wood_dark"])
    mats = [
        p["plaster_cream"], p["plaster_plum"], p["plaster_peach"], p["brick_red"], p["concrete"], p["concrete_dark"],
        p["limestone"], p["slate_roof"], p["corrugated_galv"], p["corrugated_rust"], timber_vert, p["wood_weathered"],
        p["steel_dark"], p["steel_galv"], p["oxide_red"], p["enamel_green"], p["enamel_blue"], p["safety_orange"],
        p["pool_tile"], p["glass_clear"], p["glass_clear"], p["rust_iron"], p["fabric_orange"], p["plaster_damaged"],
        p["helipad_pad"], p["emissive_lamp"], p["wood_timber"],
    ]

    col_root = get_col("P7_66_Buildings_Catalog")
    col_lm = get_col("Landmarks_48_A1_L4", col_root)
    col_hm = get_col("Home_Archetypes_18", col_root)

    loc_csv = playable_csv or ROOT / "docs" / "second-bell" / "Locations.csv"
    with loc_csv.open(encoding="utf-8") as f:
        rows = list(csv.DictReader(f))

    objs = []
    for i, r in enumerate(rows):
        lid = r["ID"].strip()
        lname = r["Landmark"].strip().replace(" ", "_")
        gx = (i % 8) * 26.0 - 91.0
        gy = -(i // 8) * 24.0 + 52.0
        o = _add_landmark_mesh(lid, lname, mats, col_lm, i)
        o.location = Vector((gx, gy, 0.0))
        objs.append(o)

    families = [
        ("TwoUp_Cottage", 0, 7, 8.8, 7.6, 5.2),
        ("Rail_Lodging", 3, 8, 11.4, 7.0, 5.6),
        ("Flood_House", 11, 7, 8.4, 8.2, 5.8),
        ("WalkUp_Flat", 23, 5, 10.6, 8.8, 9.0),
        ("Quarry_Terrace", 6, 8, 9.6, 7.2, 4.8),
        ("Keeper_Cabin", 26, 7, 7.8, 6.8, 3.8),
    ]
    h_idx = 0
    for fi, (fname, wmat, rmat, w, d, h) in enumerate(families):
        for ci, cond in enumerate(("Authored", "Adapted", "Damaged")):
            o = _add_home_archetype(fname, wmat, rmat, w, d, h, cond, mats, col_hm, h_idx, walkable=bool(playable_csv))
            gx = (h_idx % 9) * 22.0 - 88.0
            gy = -98.0 - (h_idx // 9) * 22.0
            o.location = Vector((gx, gy, 0.0))
            objs.append(o)
            h_idx += 1

    if playable_csv:
        return objs

    # Generate LODs & UCX box collision hull + export sample hero GLB (D4 Master Relay + B2 Lookout!)
    d4_obj = bpy.data.objects["BLDG_D4_Master_relay"]
    lods_d4 = make_lod_tiers(d4_obj, col_lm, ratios=(0.68, 0.52, 0.30), prefix="BLDG_D4_Relay")
    col_d4 = make_box_collision_hull([
        ((0, 0, 0.40), (17.2, 11.2, 0.80)),
        ((-5.6, 0, 4.9), (3.6, 7.6, 8.2)),
        ((5.6, 0, 4.9), (3.6, 7.6, 8.2)),
        ((0, 0, 9.65), (14.9, 7.8, 1.32)),
    ], "COL_BLDG_D4_Relay", col_lm)
    col_d4.location = d4_obj.location.copy()

    r_mesh = validate_mesh(objs, require_lods=True)
    r_tex = validate_textures(objs)

    tri_counts = {o.name: tri_count(o) for o in objs}
    blend_path = MASTERS_P7 / "P7_66_Buildings_Catalog.blend"
    save_blend(blend_path, pack_images=False)
    glb_d4 = EXPORTS_P7 / "BLDG_D4_Master_relay.glb"
    export_isolated_glb(glb_d4, [d4_obj, col_d4], image_quality=72)

    out_dir = RENDERS_P7 / "P7_66_Buildings_Catalog"
    out_dir.mkdir(parents=True, exist_ok=True)
    ground = p["ground_gravel"]

    # 1. Full matte-ground aerial grid of ALL 66 distinct buildings
    render_camera(scene, out_dir / "catalog_aerial_grid.png", loc=(-18.0, -184.0, 96.0), target=(0.0, -32.0, 3.0), lens=28.0, width=1280, height=720, samples=14, look="overcast", ground_mat=ground, ground_size=420.0)

    # 2. Isolated Hero Landmark spotlights (HIDE neighboring buildings so NO camera is ever blocked like C3 was!)
    hero_spots = [
        ("I2 Helipad", "BLDG_I2_Sector_07_pad", (19, -20, 8.5), 30.0),
        ("L3 Grounded Boat", "BLDG_L3_Grounded_boat", (16, -15, 5.5), 34.0),
        ("C3 Drowned Hotel", "BLDG_C3_Drowned_hotel", (20, -24, 8.5), 30.0),
        ("B2 Fire Lookout", "BLDG_B2_Lookout", (17, -18, 9.5), 32.0),
        ("D4 Master Relay", "BLDG_D4_Master_relay", (19, -24, 11.5), 28.0),
        ("K4 Dispatch Perch", "BLDG_K4_Dispatch_perch", (17, -16, 6.2), 32.0),
    ]
    tiles = []
    for lbl, oname, off, lens in hero_spots:
        o = bpy.data.objects.get(oname)
        if not o:
            continue
        for other in objs:
            other.hide_render = (other != o)
            for ch in other.children:
                ch.hide_render = (other != o)
        tgt = (o.location.x, o.location.y, 4.0 if "Lookout" not in lbl and "Relay" not in lbl else 7.8)
        loc = (o.location.x + off[0], o.location.y + off[1], off[2])
        tp = out_dir / f"spotlight_{oname}.png"
        render_camera(scene, tp, loc=loc, target=tgt, lens=lens, width=640, height=400, samples=16, look="overcast", ground_mat=ground, ground_size=260.0)
        tiles.append((lbl, tp))
    for other in objs:
        other.hide_render = False
        for ch in other.children:
            ch.hide_render = False
    make_contact_sheet(tiles, out_dir / "hero_landmarks_sheet.png", cols=3, tile_w=640, tile_h=400)

    # 3. Clear Authored vs Adapted vs Damaged home comparison sheet!
    vtiles = []
    for vname in ("HOME_TwoUp_Cottage_Authored", "HOME_TwoUp_Cottage_Adapted", "HOME_TwoUp_Cottage_Damaged"):
        o = bpy.data.objects.get(vname)
        if not o:
            continue
        for other in objs:
            other.hide_render = (other != o)
        tp = out_dir / f"_tmp_{vname}.png"
        render_camera(scene, tp, loc=(o.location.x + 12.0, o.location.y - 14.5, 4.8), target=(o.location.x + 0.3, o.location.y, 2.8), lens=34.0, width=640, height=400, samples=14, look="overcast", ground_mat=ground)
        vtiles.append((vname.replace("HOME_TwoUp_Cottage_", ""), tp))
    for other in objs:
        other.hide_render = False
    make_contact_sheet(vtiles, out_dir / "homes_variants_compare.png", cols=3, tile_w=640, tile_h=400)

    # 4. Homes matte-ground wide row shot (ZERO glare hotspot!)
    render_camera(scene, out_dir / "homes_archetypes_row.png", loc=(-12.0, -142.0, 14.5), target=(0.0, -108.0, 3.0), lens=28.0, width=1152, height=540, samples=14, look="overcast", ground_mat=ground, ground_size=380.0)

    # 5. District coverage sheets (A–F & G–L representatives!)
    for sheet_lbl, ids in (("district_sheet_A_F.png", ("A1", "B1", "C1", "D1", "E1", "F4")), ("district_sheet_G_L.png", ("G1", "H3", "I3", "J1", "K2", "L4"))):
        dt = []
        for lid in ids:
            o = next((ob for ob in objs if ob.name.startswith(f"BLDG_{lid}_")), None)
            if not o:
                continue
            for other in objs:
                other.hide_render = (other != o)
            tp = out_dir / f"_tmp_{lid}.png"
            render_camera(scene, tp, loc=(o.location.x + 16.0, o.location.y - 19.0, 6.8), target=(o.location.x, o.location.y, 3.6), lens=30.0, width=560, height=340, samples=12, look="overcast", ground_mat=ground)
            dt.append((o.name.replace("BLDG_", ""), tp))
        for other in objs:
            other.hide_render = False
        make_contact_sheet(dt, out_dir / sheet_lbl, cols=3, tile_w=580, tile_h=350)

    # 6. D4 Relay LOD comparison & collision view
    ltiles = []
    for other in objs:
        other.hide_render = True
    for k in ("LOD0", "LOD1", "LOD2", "LOD3"):
        lods_d4[k].hide_render = False
        lp = out_dir / f"_tmp_d4_{k}.png"
        render_camera(scene, lp, loc=(d4_obj.location.x + 18, d4_obj.location.y - 24, 11.5), target=(d4_obj.location.x, d4_obj.location.y, 7.2), lens=28.0, width=560, height=340, samples=10, look="overcast", ground_mat=ground)
        ltiles.append((f"{k} D4 ({tri_count(lods_d4[k]):,} tris)", lp))
        lods_d4[k].hide_render = True
    make_contact_sheet(ltiles, out_dir / "lod_comparison.png", cols=2, tile_w=580, tile_h=350)

    col_d4.hide_render = False
    col_d4.data.materials.append(make_simple_solid("_ColMat", 0x22CC77, roughness=0.45))
    d4_obj.hide_render = True
    render_camera(scene, out_dir / "collision_view.png", loc=(d4_obj.location.x + 18, d4_obj.location.y - 24, 11.5), target=(d4_obj.location.x, d4_obj.location.y, 7.2), lens=28.0, width=720, height=420, samples=10, look="overcast", ground_mat=ground)
    col_d4.hide_render = True
    d4_obj.hide_render = False
    for other in objs:
        other.hide_render = False

    r_exp = validate_export(glb_d4, expected_max_actions=0, require_images=True)
    write_json(REPO_ROOT / "blender" / "manifests" / "phase07_66_catalog.json", {
        "buildings_count": len(objs),
        "total_lod0_tris": r_mesh["total_lod0_tris"],
        "validation_mesh": r_mesh,
        "validation_textures": r_tex,
        "sample_export_D4_Relay": r_exp,
        "per_building_tris": tri_counts,
    })
    print("P7_CATALOG_DONE count=", len(objs), "tris=", r_mesh["total_lod0_tris"], "mesh_ok=", r_mesh["pass"], "tex_ok=", r_tex["pass"], "exp_ok=", r_exp["pass"])
    if not (r_mesh["pass"] and r_tex["pass"] and r_exp["pass"]):
        print("ISSUES:", r_mesh["issues"][:12] + r_tex["issues"][:12] + r_exp["issues"][:8])


if __name__ == "__main__":
    clear_scene()
    build_catalog(bpy.context.scene)
