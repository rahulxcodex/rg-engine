#!/usr/bin/env python3
"""Phase 7 Hero Building #3 — I3 Blue Laundry (ART12).

Built strictly from Second-Bell-Equipment-Atlas.md:
- 11.0 x 9.0 m two-bay blue-trimmed plaster laundry house with limestone plinth & corner quoins
- Large storefront glazing on South street wall exposing 3 linked industrial laundry drums inside
- Overlapping slate shingle pitched roof with ATTIC SKYLIGHT dormer facing EAST over a sloping
  timber garden shed roof (S02 roof-crossing route!)
- Illuminated/weathered "I-3 BLUE LAUNDRY" fascia sign + enamel house trim
- Exterior colored feed-cord conduits (orange/blue/yellow) feeding a patch junction box
- Yard drying clothesline with white hanging sheets + embroidered shirt with numbered hem tag
- Fully furnished interior:
  * 3 linked commercial laundry drums on raised concrete curb w/ glazed portholes, drain trough,
    overhead copper/galv feed pipes, and ARTICULATED BRASS/ORANGE ROTATING DRUM POINTER WHEEL
  * Folding & sorting counter w/ stacked white/blue linens, wicker baskets, embroidered shirt
  * Wash-day calendar & clinic driver polaroid clue pinned to wall
  * Vintage enamel icebox w/ chrome latch & shelf jars
  * Colored feed-cord switchboard panel on west wall
  * Timber attic ladder/stairs climbing to loft platform under the skylight
- Articulated Front Door, Rear Garden Door, and Rotating Drum Pointer Wheel (3 isolated clips!)
- Watertight collision hull, LOD0-LOD3 tiers, sockets, isolated GLB + full review render suite!
"""

from __future__ import annotations

import math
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
    add_scale_human_proxy,
    bind_rigid,
    bm_box,
    bm_cyl,
    bm_detailed_window,
    bm_gutter_and_downpipe,
    bm_pitched_shingle_roof,
    bm_prism_gable,
    bm_staircase,
    bm_torus,
    bm_tube,
    bm_wall_with_openings,
    clear_scene,
    create_armature,
    export_isolated_glb,
    finalize_bm,
    get_col,
    make_box_collision_hull,
    make_lod_tiers,
    make_socket,
    save_blend,
    set_pose_keys,
    tri_count,
    write_json,
)
from blender.pipeline.p78_materials import build_p7_material_palette, make_cc0_pbr, make_image_card_mat, make_simple_solid
from blender.pipeline.p78_render import (
    make_contact_sheet,
    render_camera,
    render_orbit_set,
    render_wireframe_png,
    save_uv_layout_png,
)
from blender.pipeline.p78_validators import validate_export, validate_mesh, validate_rig, validate_textures


def _add_plaque_uv(bm, uv_layer, center, w, h, rot_z=0.0, mat_idx=0):
    cx, cy, cz = center
    c, s = math.cos(rot_z), math.sin(rot_z)

    def _p(lx, ly, lz):
        return (cx + lx * c - ly * s, cy + lx * s + ly * c, cz + lz)

    hw, hh, ht = w * 0.5, h * 0.5, 0.016
    vf = [bm.verts.new(_p(-hw, -ht, -hh)), bm.verts.new(_p(hw, -ht, -hh)), bm.verts.new(_p(hw, -ht, hh)), bm.verts.new(_p(-hw, -ht, hh))]
    vb = [bm.verts.new(_p(-hw, ht, -hh)), bm.verts.new(_p(hw, ht, -hh)), bm.verts.new(_p(hw, ht, hh)), bm.verts.new(_p(-hw, ht, hh))]
    ff = bm.faces.new(vf)
    ff.material_index = mat_idx
    for lp, uv in zip(ff.loops, ((0, 0), (1, 0), (1, 1), (0, 1))):
        lp[uv_layer].uv = uv
    fb = bm.faces.new((vb[1], vb[0], vb[3], vb[2]))
    fb.material_index = mat_idx
    for i in range(4):
        ni = (i + 1) % 4
        fs = bm.faces.new((vf[i], vb[i], vb[ni], vf[ni]))
        fs.material_index = mat_idx


def _add_laundry_door(bm, w, h, mat_leaf, mat_metal, mat_dark, mat_glass):
    gx0, gx1, gz0, gz1 = w * 0.16, w * 0.84, 1.05, 1.88
    bm_box(bm, (w * 0.5, 0.0, gz0 * 0.5), (w, 0.056, gz0), bevel=0.005, segments=1, mat_idx=mat_leaf)
    bm_box(bm, (w * 0.5, 0.0, gz1 + (h - gz1) * 0.5), (w, 0.056, h - gz1), bevel=0.005, segments=1, mat_idx=mat_leaf)
    bm_box(bm, (gx0 * 0.5, 0.0, (gz0 + gz1) * 0.5), (gx0, 0.056, gz1 - gz0), bevel=0.004, segments=1, mat_idx=mat_leaf)
    bm_box(bm, (gx1 + (w - gx1) * 0.5, 0.0, (gz0 + gz1) * 0.5), (w - gx1, 0.056, gz1 - gz0), bevel=0.004, segments=1, mat_idx=mat_leaf)
    bm_box(bm, (w * 0.5, 0.0, (gz0 + gz1) * 0.5), (gx1 - gx0, 0.010, gz1 - gz0), mat_idx=mat_glass)
    bm_box(bm, (w * 0.5, -0.030, 0.14), (w - 0.06, 0.008, 0.22), bevel=0.002, segments=1, mat_idx=mat_dark)
    # Kick/push bar + lever handle
    for sy in (-1, 1):
        bm_box(bm, (w - 0.14, sy * 0.032, 0.96), (0.055, 0.010, 0.20), bevel=0.003, segments=1, mat_idx=mat_metal)
        bm_cyl(bm, (w - 0.14, sy * 0.058, 0.94), 0.020, 0.020, 0.044, segments=10, rot=(math.pi / 2, 0, 0), mat_idx=mat_metal)
    for hz in (0.34, 1.06, 1.82):
        bm_cyl(bm, (0.0, -0.034, hz), 0.014, 0.014, 0.10, segments=10, mat_idx=mat_dark)


def build_blue_laundry(scene: bpy.types.Scene):
    p = build_p7_material_palette()
    t7 = REPO_ROOT / "blender" / "textures" / "phase07"
    sign_laundry = make_image_card_mat("P7_Sign_BlueLaundry", t7 / "sign_blue_laundry.png", roughness=0.36, coat=0.20, emission_strength=0.18)
    poster_wash = make_image_card_mat("P7_Poster_Washday", t7 / "poster_washday_calendar.png", roughness=0.72, coat=0.0)
    enamel_blue_pale = make_cc0_pbr("P7_Laundry_BluePale", "plaster", tint_hex=0x6A8BA4, tint_mix=0.80, uv_scale=(0.8, 0.8), rough_mult=1.05)
    feed_yellow = make_cc0_pbr("P7_Feed_Yellow", "painted_metal", tint_hex=0xD8A832, tint_mix=0.85, uv_scale=(1.2, 1.2), rough_mult=0.85)
    linen_blue = make_cc0_pbr("P7_Linen_Blue", "fabric_burlap", tint_hex=0x4E7294, tint_mix=0.82, uv_scale=(1.6, 1.6), sheen=0.45)

    mats = [
        p["plaster_cream"],      # 0 upper exterior stucco
        p["plaster_interior"],   # 1 interior plaster
        p["limestone"],          # 2 plinth & quoins
        p["concrete"],           # 3 sills, curb, floor slab border
        p["slate_roof"],         # 4 pitched slate roof
        p["wood_post_vert"],     # 5 posts / jambs / window frames
        p["wood_weathered"],     # 6 rafters / fascia / garden shed framing
        p["ceramic_floor"],      # 7 laundry tiled floor
        p["wood_dark"],          # 8 stairs / dark timber
        p["enamel_blue"],        # 9 blue doors / dado trim / shutters
        p["steel_galv"],         # 10 industrial laundry drums / ducts / icebox
        p["steel_dark"],         # 11 gutters / downpipes / hardware / drum stands
        p["glass_clear"],        # 12 glazing
        p["ceramic_white"],      # 13 icebox enamel / porcelain sink / sheets
        p["fabric_cream"],       # 14 drying sheets / folded linen
        linen_blue,              # 15 embroidered blue shirt
        p["copper"],             # 16 hot water feed pipes
        p["brass"],              # 17 drum handles / valve / pointer rim
        p["safety_orange"],      # 18 orange feed cord / pointer arrow
        p["emissive_lamp"],      # 19 interior troffer lights & exterior lamp
        sign_laundry,            # 20 fascia sign
        poster_wash,             # 21 washday calendar poster
        enamel_blue_pale,        # 22 exterior blue dado band
        feed_yellow,             # 23 yellow feed conduit
        p["wood_timber"],        # 24 sorting counter top / shelves / bench
    ]

    col_root = get_col("ART12_I3_Blue_Laundry")
    col_ext = get_col("Exterior_Shell", col_root)
    col_int = get_col("Furnished_Interior", col_root)
    col_rig = get_col("Doors_And_Rig", col_root)
    col_col = get_col("Collision_And_Sockets", col_root)

    W, D = 11.0, 9.0
    T = 0.28
    Z0 = 0.26
    Z1 = 3.10
    Z_EAVE = 5.45
    H_RIDGE = 2.45

    bm_e = bmesh.new()
    # Foundation plinth + tiled laundry floor + attic loft deck (east half leaving stairwell open!)
    bm_box(bm_e, (0, 0, Z0 * 0.5), (W + 0.18, D + 0.18, Z0), bevel=0.02, segments=2, mat_idx=2)
    bm_box(bm_e, (0, 0, Z0 + 0.02), (W - 0.52, D - 0.52, 0.04), bevel=0.004, segments=1, mat_idx=7)
    # Partial attic loft floor on East/North-East side under skylight (x: 1.0..5.2, y: -4.2..4.2)
    bm_box(bm_e, (3.1, 0.0, Z1 - 0.09), (4.2, D - 0.56, 0.18), bevel=0.006, segments=1, mat_idx=24)
    # Attic landing guard rail on west lip
    bm_box(bm_e, (1.05, 0.0, Z1 + 0.92), (0.06, 5.4, 0.055), bevel=0.006, segments=1, mat_idx=24)
    for bi in range(10):
        bm_box(bm_e, (1.05, -2.55 + bi * 0.56, Z1 + 0.45), (0.036, 0.036, 0.88), bevel=0.004, segments=1, mat_idx=5)

    # Pierced exterior walls
    # South (front street wall): wide storefront window (left), front door (center), right display window + upstairs attic windows
    s_ops = [(2.65, 2.85, 0.88, 2.48), (5.50, 1.12, Z0, Z0 + 2.18), (8.35, 2.65, 0.88, 2.48),
             (2.8, 1.35, 3.65, 4.82), (8.2, 1.35, 3.65, 4.82)]
    bm_wall_with_openings(bm_e, (-W * 0.5, -D * 0.5 + T * 0.5), (W * 0.5, -D * 0.5 + T * 0.5), Z0, Z_EAVE, T, s_ops, mat_idx=0)
    # North (garden rear wall): rear door + windows
    n_ops = [(2.8, 1.55, 1.10, 2.40), (6.0, 1.08, Z0, Z0 + 2.14), (8.7, 1.45, 1.15, 2.40),
             (3.4, 1.35, 3.70, 4.82), (7.8, 1.35, 3.70, 4.82)]
    bm_wall_with_openings(bm_e, (-W * 0.5, D * 0.5 - T * 0.5), (W * 0.5, D * 0.5 - T * 0.5), Z0, Z_EAVE, T, n_ops, mat_idx=0)
    # West wall (feed cord wall)
    w_ops = [(2.8, 1.30, 1.25, 2.35), (6.4, 1.30, 1.25, 2.35)]
    bm_wall_with_openings(bm_e, (-W * 0.5 + T * 0.5, -D * 0.5 + T + 0.004), (-W * 0.5 + T * 0.5, D * 0.5 - T - 0.004), Z0, Z_EAVE, T, w_ops, mat_idx=0)
    # East wall (attic escape window opening above sloping garden shed roof!)
    e_ops = [(4.4, 1.45, 1.15, 2.38), (4.4, 1.50, 3.45, 4.92)]
    bm_wall_with_openings(bm_e, (W * 0.5 - T * 0.5, -D * 0.5 + T + 0.004), (W * 0.5 - T * 0.5, D * 0.5 - T - 0.004), Z0, Z_EAVE, T, e_ops, mat_idx=0)

    # Gable triangles created directly by bm_pitched_shingle_roof (mat_gable=0) — no duplicate z-fighting!

    # Painted pale-blue dado trim band along exterior walls (stopping cleanly at door jambs!)
    for x0, x1 in ((-W * 0.5, -0.62), (0.62, W * 0.5)):
        bm_box(bm_e, ((x0 + x1) * 0.5, -D * 0.5 - 0.012, 0.62), (x1 - x0, 0.024, 0.54), bevel=0.004, segments=1, mat_idx=22)
    bm_box(bm_e, (-W * 0.5 - 0.012, 0.0, 0.62), (0.024, D, 0.54), bevel=0.004, segments=1, mat_idx=22)
    bm_box(bm_e, (W * 0.5 + 0.012, 0.0, 0.62), (0.024, D, 0.54), bevel=0.004, segments=1, mat_idx=22)

    # Corner stone quoins
    for sx in (-1, 1):
        for sy in (-1, 1):
            for qi in range(12):
                qz = Z0 + 0.22 + qi * 0.42
                if qz > Z_EAVE - 0.16:
                    break
                qw, qd = (0.42, 0.30) if qi % 2 == 0 else (0.30, 0.42)
                bm_box(bm_e, (sx * (W * 0.5 - 0.08), sy * (D * 0.5 - 0.08), qz), (qw, qd, 0.38), bevel=0.014, segments=1, mat_idx=2)

    # Detailed recessed storefront & cottage windows
    bm_detailed_window(bm_e, (-2.85, -D * 0.5 + T * 0.5, 1.68), 2.85, 1.60, rot_z=0.0, wall_thick=T,
                       mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=3, mullions_y=2, shutters=False)
    bm_detailed_window(bm_e, (2.85, -D * 0.5 + T * 0.5, 1.68), 2.65, 1.60, rot_z=0.0, wall_thick=T,
                       mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=3, mullions_y=2, shutters=False)
    for wx in (-2.7, 2.7):
        bm_detailed_window(bm_e, (wx, -D * 0.5 + T * 0.5, 4.24), 1.35, 1.17, rot_z=0.0, wall_thick=T,
                           mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=2, mullions_y=2, shutters=True, mat_shutter=9)
    bm_detailed_window(bm_e, (-2.7, D * 0.5 - T * 0.5, 1.75), 1.55, 1.30, rot_z=math.pi, wall_thick=T,
                       mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=2, mullions_y=2, shutters=True, mat_shutter=9)
    bm_detailed_window(bm_e, (3.2, D * 0.5 - T * 0.5, 1.78), 1.45, 1.25, rot_z=math.pi, wall_thick=T,
                       mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=2, mullions_y=2, shutters=True, mat_shutter=9)
    bm_detailed_window(bm_e, (-2.1, D * 0.5 - T * 0.5, 4.26), 1.35, 1.12, rot_z=math.pi, wall_thick=T,
                       mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=2, mullions_y=2, shutters=True, mat_shutter=9)
    bm_detailed_window(bm_e, (2.3, D * 0.5 - T * 0.5, 4.26), 1.35, 1.12, rot_z=math.pi, wall_thick=T,
                       mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=2, mullions_y=2, shutters=True, mat_shutter=9)
    # West windows
    for wy in (-1.7, 1.9):
        bm_detailed_window(bm_e, (-W * 0.5 + T * 0.5, wy, 1.80), 1.30, 1.10, rot_z=-math.pi / 2, wall_thick=T,
                           mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=2, mullions_y=2, shutters=True, mat_shutter=9)
    # East windows (ground + attic escape onto garden shed roof!)
    bm_detailed_window(bm_e, (W * 0.5 - T * 0.5, -0.1, 1.76), 1.45, 1.23, rot_z=math.pi / 2, wall_thick=T,
                       mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=2, mullions_y=2, shutters=True, mat_shutter=9)
    bm_detailed_window(bm_e, (W * 0.5 - T * 0.5, -0.1, 4.18), 1.50, 1.47, rot_z=math.pi / 2, wall_thick=T,
                       mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=2, mullions_y=2, shutters=True, mat_shutter=9)

    # Door frames & stone thresholds (front south & rear north)
    for dx, dy in ((0.0, -D * 0.5 + T * 0.5), (0.5, D * 0.5 - T * 0.5)):
        bm_box(bm_e, (dx - 0.58, dy, Z0 + 1.10), (0.09, T + 0.06, 2.20), bevel=0.005, segments=1, mat_idx=5)
        bm_box(bm_e, (dx + 0.58, dy, Z0 + 1.10), (0.09, T + 0.06, 2.20), bevel=0.005, segments=1, mat_idx=5)
        bm_box(bm_e, (dx, dy, Z0 + 2.22), (1.28, T + 0.08, 0.11), bevel=0.005, segments=1, mat_idx=3)
    # Front awning canopy over blue laundry door + sign backing box
    bm_box(bm_e, (0.0, -D * 0.5 - 0.72, 2.58), (2.55, 1.45, 0.10), bevel=0.008, segments=1, mat_idx=11)
    for sx in (-1.12, 1.12):
        bm_box(bm_e, (sx, -D * 0.5 - 0.65, 2.38), (0.05, 1.18, 0.05), rot=(0.35, 0, 0), bevel=0.004, segments=1, mat_idx=11)
    # Front concrete step + rear stoop
    bm_box(bm_e, (0.0, -D * 0.5 - 0.55, Z0 * 0.5), (2.40, 1.10, Z0), bevel=0.015, segments=1, mat_idx=3)
    bm_box(bm_e, (0.5, D * 0.5 + 0.55, Z0 * 0.5), (2.00, 1.10, Z0), bevel=0.015, segments=1, mat_idx=3)
    # Fascia sign frame housing cleanly ABOVE awning so subtitle is 100% readable!
    bm_box(bm_e, (0.0, -D * 0.5 - 0.09, 3.36), (5.30, 0.14, 1.38), bevel=0.012, segments=1, mat_idx=9)

    # Pitched overlapping slate shingle roof + rafters + ridge cap + gutters/downpipes
    bm_pitched_shingle_roof(bm_e, 0.0, 0.0, Z_EAVE, W, D, H_RIDGE, overhang_x=0.45, overhang_y=0.42,
                            mat_deck=6, mat_slate=4, mat_ridge=11, mat_fascia=6, mat_gable=0, tile_courses=10)
    # Attic SKYLIGHT dormer on east-south roof slope!
    bm_box(bm_e, (2.45, -1.85, Z_EAVE + 1.25), (2.10, 1.60, 0.24), rot=(0.50, 0, 0), bevel=0.010, segments=1, mat_idx=11)
    bm_box(bm_e, (2.45, -1.88, Z_EAVE + 1.34), (1.82, 1.32, 0.04), rot=(0.50, 0, 0), mat_idx=12)
    bm_box(bm_e, (2.45, -1.88, Z_EAVE + 1.36), (0.05, 1.34, 0.06), rot=(0.50, 0, 0), mat_idx=11)
    # Gutters + downpipes
    bm_gutter_and_downpipe(bm_e, -W * 0.5 - 0.35, W * 0.5 + 0.35, -D * 0.5 - 0.42, Z_EAVE - 0.08, W * 0.5 - 0.25, z_ground=0.0, side_sign_y=-1.0, mat_idx=11)
    bm_gutter_and_downpipe(bm_e, -W * 0.5 - 0.35, W * 0.5 + 0.35, D * 0.5 + 0.42, Z_EAVE - 0.08, -W * 0.5 + 0.25, z_ground=0.0, side_sign_y=1.0, mat_idx=11)

    # Sloping East timber garden shed beneath the attic escape window!
    sx0, sx1 = W * 0.5, W * 0.5 + 2.45
    bm_box(bm_e, ((sx0 + sx1) * 0.5, -0.1, 2.58), (2.55, 4.40, 0.12), rot=(0.0, 0.22, 0.0), bevel=0.008, segments=1, mat_idx=4)
    for py in (-2.05, 1.85):
        bm_box(bm_e, (sx1 - 0.15, py, 1.15), (0.14, 0.14, 2.30), bevel=0.008, segments=1, mat_idx=5)
        bm_box(bm_e, ((sx0 + sx1) * 0.5, py, 2.48), (2.40, 0.10, 0.12), rot=(0.0, 0.22, 0.0), bevel=0.005, segments=1, mat_idx=6)
    bm_box(bm_e, ((sx0 + sx1) * 0.5, -0.1, 0.08), (2.55, 4.40, 0.16), bevel=0.01, segments=1, mat_idx=3)
    bm_cyl(bm_e, (sx1 - 0.6, 1.2, 0.52), 0.30, 0.30, 0.88, segments=14, mat_idx=6)
    bm_box(bm_e, (sx0 + 0.85, -1.25, 0.40), (0.68, 0.52, 0.48), bevel=0.008, segments=1, mat_idx=24)

    # Exterior colored feed cords (West wall electrical conduit -> junction box)
    bm_box(bm_e, (-W * 0.5 - 0.08, -0.4, 1.65), (0.16, 0.55, 0.68), bevel=0.008, segments=1, mat_idx=11)
    for cy_off, cm in ((-0.16, 18), (0.0, 9), (0.16, 23)):
        bm_tube(bm_e, [
            (-W * 0.5 - 0.10, -0.4 + cy_off, 1.32),
            (-W * 0.5 - 0.16, -0.4 + cy_off, 0.85),
            (-W * 0.5 - 0.16, -2.5 + cy_off, 0.85),
            (-W * 0.5 - 0.10, -3.2 + cy_off, 1.60),
        ], [0.022, 0.022, 0.022, 0.022], segments=8, mat_idx=cm)

    # Subtle louver vent on West upper gable to break blank plaster wall
    bm_box(bm_e, (-W * 0.5 - 0.03, 0.0, 4.35), (0.08, 0.72, 0.52), bevel=0.006, segments=1, mat_idx=11)
    for lz in range(4):
        bm_box(bm_e, (-W * 0.5 - 0.06, 0.0, 4.20 + lz * 0.10), (0.04, 0.62, 0.035), rot=(0, 0.45, 0), mat_idx=11)

    # Yard drying clothesline off to far WEST side so front door & storefront stay 100% clear!
    lx0, lx1, ly_ln = -8.4, -5.6, -2.2
    for lx in (lx0, lx1):
        bm_cyl(bm_e, (lx, ly_ln, 1.05), 0.04, 0.04, 2.10, segments=8, mat_idx=11)
        bm_box(bm_e, (lx, ly_ln, 2.02), (0.06, 0.55, 0.05), bevel=0.004, segments=1, mat_idx=11)
    def _rope_z_i3(x):
        t = (x - lx0) / (lx1 - lx0)
        return 1.98 - 0.14 * 4.0 * t * (1.0 - t)
    bm_tube(bm_e, [(lx0, ly_ln, 1.98), ((lx0 + lx1) * 0.5, ly_ln, 1.84), (lx1, ly_ln, 1.98)], [0.010, 0.010, 0.010], segments=6, mat_idx=14)
    def _add_draped_sheet(cx, w_sh, h_sh, mi):
        top_z = _rope_z_i3(cx)
        nx, nz = 8, 6
        verts = []
        for iz in range(nz):
            row = []
            vz = iz / (nz - 1)
            for ix in range(nx):
                vx = ix / (nx - 1) - 0.5
                wave = 0.045 * math.sin(vx * math.pi * 5.0) * (0.25 + 0.75 * vz) + 0.025 * vz * vz
                row.append(bm_e.verts.new((cx + vx * w_sh, ly_ln + wave, top_z - vz * h_sh)))
            verts.append(row)
        new_faces = []
        for iz in range(nz - 1):
            for ix in range(nx - 1):
                f = bm_e.faces.new((verts[iz][ix], verts[iz][ix + 1], verts[iz + 1][ix + 1], verts[iz + 1][ix]))
                f.material_index = mi
                f.smooth = True
                new_faces.append(f)
        res = bmesh.ops.extrude_face_region(bm_e, geom=new_faces)
        ex_v = [g for g in res["geom"] if isinstance(g, bmesh.types.BMVert)]
        bmesh.ops.translate(bm_e, vec=(0.0, 0.008, 0.0), verts=ex_v)
        for pin_x in (cx - w_sh * 0.36, cx + w_sh * 0.36):
            bm_box(bm_e, (pin_x, ly_ln, _rope_z_i3(pin_x) + 0.01), (0.022, 0.032, 0.075), bevel=0.002, segments=1, mat_idx=24)
    _add_draped_sheet(-7.75, 0.85, 1.12, 14)
    _add_draped_sheet(-6.85, 0.56, 0.72, 15)
    _add_draped_sheet(-6.05, 0.80, 1.08, 14)

    ext_obj = finalize_bm(bm_e, "ART12_Laundry_Exterior_Shell", col_ext, mats, uv_scale=0.5, apply_auto_smooth_angle_deg=35.0)

    # Dedicated UV Signage & Clue Cards (0..1 full UVs!)
    bm_sg = bmesh.new()
    uv_sg = bm_sg.loops.layers.uv.verify()
    _add_plaque_uv(bm_sg, uv_sg, (0.0, -D * 0.5 - 0.16, 3.36), 5.10, 1.24, rot_z=0.0, mat_idx=20)
    # Wash-day calendar pinned on interior West-North wall facing South-East into room
    _add_plaque_uv(bm_sg, uv_sg, (-3.45, D * 0.5 - T - 0.02, 1.72), 0.78, 0.98, rot_z=math.pi, mat_idx=21)
    sign_obj = finalize_bm(bm_sg, "ART12_Laundry_Signage_Plaques", col_ext, mats, clean=False)

    # === FURNISHED INTERIOR ===
    bm_i = bmesh.new()
    # Raised concrete plinth curb along north-west for 3 linked industrial laundry drums
    bm_box(bm_i, (-2.4, 2.55, Z0 + 0.10), (4.65, 1.85, 0.20), bevel=0.015, segments=1, mat_idx=3)
    # Stainless floor drain trough in front of drums
    bm_box(bm_i, (-2.4, 1.45, Z0 + 0.04), (4.40, 0.26, 0.03), bevel=0.003, segments=1, mat_idx=11)
    # Three linked commercial laundry drums (center drum #2 highlighted for Lost Wash knot clue!)
    for idx, dx in enumerate((-3.85, -2.40, -0.95)):
        bm_box(bm_i, (dx, 2.55, Z0 + 0.92), (1.18, 1.32, 1.44), bevel=0.025, segments=2, mat_idx=10 if idx != 1 else 22)
        # Round drum bezel + clear porthole glass
        bm_torus(bm_i, (dx, 1.86, Z0 + 0.96), 0.42, 0.045, major_seg=24, minor_seg=10, rot=(math.pi / 2, 0, 0), mat_idx=11)
        bm_cyl(bm_i, (dx, 1.88, Z0 + 0.96), 0.39, 0.39, 0.025, segments=24, rot=(math.pi / 2, 0, 0), mat_idx=12)
        # Internal drum cylinder rim visible behind glass
        bm_cyl(bm_i, (dx, 2.15, Z0 + 0.96), 0.36, 0.36, 0.48, segments=20, rot=(math.pi / 2, 0, 0), mat_idx=14 if idx == 1 else 11)
        # Detergent hopper & brass valve
        bm_box(bm_i, (dx - 0.32, 1.88, Z0 + 1.46), (0.28, 0.08, 0.16), bevel=0.005, segments=1, mat_idx=11)
        bm_cyl(bm_i, (dx + 0.38, 1.86, Z0 + 1.48), 0.06, 0.06, 0.06, segments=12, rot=(math.pi / 2, 0, 0), mat_idx=17)
        # Vertical copper feed riser connecting to header pipe
        bm_cyl(bm_i, (dx, 2.95, Z0 + 2.15), 0.032, 0.032, 1.10, segments=10, mat_idx=16)
    # Overhead linked copper feed manifold pipe linking all 3 drums!
    bm_cyl(bm_i, (-2.40, 2.95, Z0 + 2.65), 0.044, 0.044, 4.40, segments=12, rot=(0, math.pi / 2, 0), mat_idx=16)
    # Colored feed cords running across west interior wall
    for z_c, cm in ((1.95, 18), (1.82, 9), (1.69, 23)):
        bm_cyl(bm_i, (-W * 0.5 + T + 0.06, 0.2, z_c), 0.018, 0.018, 5.2, segments=8, rot=(math.pi / 2, 0, 0), mat_idx=cm)
    # Interior electrical patch switchboard on west wall
    bm_box(bm_i, (-W * 0.5 + T + 0.10, -2.15, 1.65), (0.16, 0.72, 0.86), bevel=0.010, segments=1, mat_idx=11)
    bm_box(bm_i, (-W * 0.5 + T + 0.19, -2.15, 1.72), (0.04, 0.42, 0.18), bevel=0.004, segments=1, mat_idx=18)

    # Folding & sorting counter facing storefront windows (south-west)
    bm_box(bm_i, (-2.65, -1.65, Z0 + 0.46), (3.45, 0.88, 0.92), bevel=0.012, segments=1, mat_idx=22)
    bm_box(bm_i, (-2.65, -1.65, Z0 + 0.94), (3.55, 0.96, 0.06), bevel=0.008, segments=1, mat_idx=24)
    # Folded linen stacks + embroidered blue shirt on counter
    for sx, h_s, mi in ((-3.7, 0.18, 14), (-3.1, 0.24, 14), (-2.1, 0.12, 15)):
        bm_box(bm_i, (sx, -1.65, Z0 + 0.97 + h_s * 0.5), (0.48, 0.36, h_s), bevel=0.018, segments=1, mat_idx=mi)
    # Wicker/wire laundry baskets
    for bx in (-1.35, 0.45):
        bm_box(bm_i, (bx, -1.65, Z0 + 0.26), (0.64, 0.46, 0.52), bevel=0.018, segments=1, mat_idx=24)
        bm_box(bm_i, (bx, -1.65, Z0 + 0.50), (0.56, 0.38, 0.12), bevel=0.015, segments=1, mat_idx=14)

    # Vintage white enamel icebox (north-east corner)
    bm_box(bm_i, (3.95, 3.35, Z0 + 0.88), (0.98, 0.84, 1.76), bevel=0.025, segments=2, mat_idx=13)
    bm_box(bm_i, (3.95, 2.91, Z0 + 1.15), (0.92, 0.04, 0.92), bevel=0.010, segments=1, mat_idx=13)
    bm_box(bm_i, (3.58, 2.86, Z0 + 1.05), (0.04, 0.08, 0.22), bevel=0.005, segments=1, mat_idx=17)

    # Storage shelves on east wall with linen rolls & detergent boxes
    for sz in (0.65, 1.25, 1.85):
        bm_box(bm_i, (4.72, -1.85, Z0 + sz), (0.56, 3.20, 0.05), bevel=0.005, segments=1, mat_idx=24)
    for py in (-3.3, -1.85, -0.4):
        bm_box(bm_i, (4.72, py, Z0 + 1.05), (0.52, 0.05, 2.10), bevel=0.004, segments=1, mat_idx=11)
    for dy, mi in ((-2.8, 18), (-2.3, 14), (-1.4, 9), (-0.9, 14)):
        bm_box(bm_i, (4.68, dy, Z0 + 1.44), (0.34, 0.30, 0.34), bevel=0.008, segments=1, mat_idx=mi)

    # Staircase up to attic loft (x=1.55, rising north)
    bm_staircase(bm_i, (1.55, -2.55, Z0 + 0.04), width=0.92, rise_total=Z1 - Z0 - 0.06, run_total=3.65, n_steps=13, mat_tread=8, mat_stringer=5)

    # Ceiling pendant fluorescent troffers (warm lit interior glow!)
    for lx, ly in ((-2.4, 0.5), (2.4, -0.5), (-2.2, -2.4)):
        bm_box(bm_i, (lx, ly, Z1 - 0.22), (1.35, 0.32, 0.08), bevel=0.006, segments=1, mat_idx=11)
        bm_box(bm_i, (lx, ly, Z1 - 0.27), (1.22, 0.24, 0.03), mat_idx=19)
    # Upstairs attic light
    bm_box(bm_i, (3.2, 0.0, Z_EAVE - 0.15), (0.65, 0.24, 0.06), mat_idx=19)

    int_obj = finalize_bm(bm_i, "ART12_Laundry_Interior_Furnishings", col_int, mats, uv_scale=0.65, apply_auto_smooth_angle_deg=35.0)

    # === ARTICULATED DOORS & DRUM POINTER WHEEL RIG ===
    arm = create_armature("ART12_Laundry_Rig", [
        ("Root", (0, 0, 0), (0, 0, 0.4), None),
        ("Door_Front", (-0.54, -D * 0.5 + T * 0.5, Z0), (-0.54, -D * 0.5 + T * 0.5, Z0 + 1.8), "Root"),
        ("Door_Rear", (1.02, D * 0.5 - T * 0.5, Z0), (1.02, D * 0.5 - T * 0.5, Z0 + 1.8), "Root"),
        ("Drum_Pointer", (-2.40, 1.84, Z0 + 0.96), (-2.40, 1.65, Z0 + 0.96), "Root"),
    ], col_rig)

    dbm_f = bmesh.new()
    _add_laundry_door(dbm_f, 1.08, 2.14, mat_leaf=9, mat_metal=17, mat_dark=11, mat_glass=12)
    df_obj = finalize_bm(dbm_f, "ART12_Door_Front", col_rig, mats, uv_scale=0.8, apply_auto_smooth_angle_deg=35.0)
    df_obj.location = Vector((-0.54, -D * 0.5 + T * 0.5, Z0))
    bpy.context.view_layer.update()
    bind_rigid(df_obj, arm, "Door_Front")

    dbm_r = bmesh.new()
    _add_laundry_door(dbm_r, 1.04, 2.10, mat_leaf=9, mat_metal=17, mat_dark=11, mat_glass=12)
    dr_obj = finalize_bm(dbm_r, "ART12_Door_Rear", col_rig, mats, uv_scale=0.8, apply_auto_smooth_angle_deg=35.0)
    dr_obj.location = Vector((1.02, D * 0.5 - T * 0.5, Z0))
    dr_obj.rotation_euler = (0, 0, math.pi)
    bpy.context.view_layer.update()
    bind_rigid(dr_obj, arm, "Door_Rear")

    # Rotating brass/orange pointer dial wheel on center laundry drum #2!
    wbm = bmesh.new()
    bm_torus(wbm, (0, 0, 0), 0.14, 0.018, major_seg=20, minor_seg=8, rot=(math.pi / 2, 0, 0), mat_idx=17)
    bm_box(wbm, (0, 0, 0.10), (0.032, 0.028, 0.22), bevel=0.004, segments=1, mat_idx=18)
    bm_cyl(wbm, (0, 0, 0), 0.036, 0.036, 0.055, segments=12, rot=(math.pi / 2, 0, 0), mat_idx=17)
    wh_obj = finalize_bm(wbm, "ART12_Drum_Pointer_Wheel", col_rig, mats, uv_scale=1.0, apply_auto_smooth_angle_deg=35.0)
    wh_obj.location = Vector((-2.40, 1.80, Z0 + 0.96))
    bpy.context.view_layer.update()
    bind_rigid(wh_obj, arm, "Drum_Pointer")

    set_pose_keys(arm, "ART12_FrontDoor_Open", {1: {"Door_Front": (None, (0, 0, 0))}, 45: {"Door_Front": (None, (0, 0, 1.48))}})
    set_pose_keys(arm, "ART12_RearDoor_Open", {1: {"Door_Rear": (None, (0, 0, 0))}, 45: {"Door_Rear": (None, (0, 0, 1.48))}})
    set_pose_keys(arm, "ART12_DrumPointer_Turn", {1: {"Drum_Pointer": (None, (0, 0, 0))}, 40: {"Drum_Pointer": (None, (0, math.pi * 0.75, 0))}})
    arm.animation_data.action = None
    for pb in arm.pose.bones:
        pb.rotation_euler = (0, 0, 0)

    lods_ext = make_lod_tiers(ext_obj, col_ext, ratios=(0.65, 0.45, 0.25), prefix="ART12_Laundry_Ext")
    col_proxy = make_box_collision_hull([
        ((0, 0, Z0 * 0.5), (W + 0.16, D + 0.16, Z0)),
        ((-3.03, -D * 0.5 + T * 0.5, 2.85), (4.94, T, 5.18)),
        ((3.03, -D * 0.5 + T * 0.5, 2.85), (4.94, T, 5.18)),
        ((-2.78, D * 0.5 - T * 0.5, 2.85), (5.44, T, 5.18)),
        ((3.28, D * 0.5 - T * 0.5, 2.85), (4.44, T, 5.18)),
        ((-W * 0.5 + T * 0.5, 0, 2.85), (T, D - 2 * T, 5.18)),
        ((W * 0.5 - T * 0.5, 0, 2.85), (T, D - 2 * T, 5.18)),
        ((0, 0, Z_EAVE + 1.0), (W + 0.8, D + 0.8, 2.0)),
    ], "COL_ART12_Blue_Laundry", col_col)
    make_socket("SOCK_Front_Entry", (0.0, -D * 0.5 - 1.1, Z0), col_col, parent=ext_obj)
    make_socket("SOCK_Garden_Exit", (0.5, D * 0.5 + 1.1, Z0), col_col, parent=ext_obj)
    make_socket("SOCK_Drum_Pointer", (-2.40, 1.80, Z0 + 0.96), col_col, parent=ext_obj)
    make_socket("SOCK_Attic_Shed", (W * 0.5 + 1.2, -0.1, 2.75), col_col, parent=ext_obj)

    render_objs = [ext_obj, sign_obj, int_obj, df_obj, dr_obj, wh_obj]
    r_mesh = validate_mesh(render_objs, min_lod0_tris=8000, require_lods=True)
    r_tex = validate_textures(render_objs)
    r_rig = validate_rig([arm], required_clips=["FrontDoor", "RearDoor", "DrumPointer"])

    blend_path = MASTERS_P7 / "ART12_I3_Blue_Laundry.blend"
    save_blend(blend_path, pack_images=True)
    glb_path = EXPORTS_P7 / "ART12_I3_Blue_Laundry.glb"
    export_isolated_glb(glb_path, render_objs + [arm, col_proxy], only_action_prefix="ART12_")

    arm.animation_data.action = None
    for pb in arm.pose.bones:
        pb.location = (0, 0, 0)
        pb.rotation_euler = (0, 0, 0)
    scene.frame_set(1)
    bpy.context.view_layer.update()

    out_dir = RENDERS_P7 / "ART12_I3_Blue_Laundry"
    out_dir.mkdir(parents=True, exist_ok=True)
    ground = p.get("asphalt_wet", p["concrete_dark"])
    render_orbit_set(scene, out_dir, center=(0.5, 0, 3.3), radius=8.6, ground_mat=ground, ground_z=0.0, width=896, height=560, samples=16, lens=34.0, elev_deg=14.0, dist_mult=2.25)
    render_camera(scene, out_dir / "gameplay_approach.png", loc=(-5.8, -14.8, 1.65), target=(0.0, -4.5, 2.5), lens=30.0, width=960, height=600, samples=18, look="overcast", ground_mat=ground)
    render_camera(scene, out_dir / "closeup_front.png", loc=(-2.2, -9.8, 1.95), target=(0.0, -4.5, 2.2), lens=38.0, width=960, height=600, samples=20, look="sodium_dusk", ground_mat=ground)

    # Interior fill lights
    col_fx = get_col("_IntFill")
    for lx, ly, lz, en in ((-2.4, 0.4, 2.7, 130.0), (2.4, -0.4, 2.7, 120.0), (-2.2, -2.0, 2.6, 95.0), (3.1, 0.0, 4.9, 100.0)):
        ld = bpy.data.lights.new("LaundryLamp", type="AREA")
        ld.size = 1.2
        ld.color = (1.0, 0.88, 0.68)
        ld.energy = en
        lo = bpy.data.objects.new("LaundryLamp", ld)
        lo.location = (lx, ly, lz)
        lo.visible_glossy = False
        col_fx.objects.link(lo)
    render_camera(scene, out_dir / "interior_drums.png", loc=(1.2, -1.8, 1.65), target=(-2.5, 2.2, 1.25), lens=24.0, width=896, height=560, samples=20, look="overcast", ground_mat=ground)
    render_camera(scene, out_dir / "interior_counter.png", loc=(2.8, 1.8, 1.65), target=(-2.6, -1.6, 1.15), lens=24.0, width=896, height=560, samples=18, look="overcast", ground_mat=ground)
    for o in list(col_fx.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    bpy.data.collections.remove(col_fx)

    human = add_scale_human_proxy(get_col("_RefScale"), loc=(-1.3, -6.1, 0.0), mat=make_simple_solid("RefHL", 0xD97832))
    render_camera(scene, out_dir / "char_height_check.png", loc=(1.8, -11.5, 1.62), target=(-0.2, -4.5, 1.45), lens=34.0, width=800, height=500, samples=14, look="overcast", ground_mat=ground)
    bpy.data.objects.remove(human, do_unlink=True)

    make_contact_sheet([
        ("Three Quarter", out_dir / "three_quarter.png"),
        ("Gameplay Approach", out_dir / "gameplay_approach.png"),
        ("Front Sign Close-up", out_dir / "closeup_front.png"),
        ("Interior 3 Drums", out_dir / "interior_drums.png"),
        ("Interior Counter", out_dir / "interior_counter.png"),
        ("Back / Garden Side", out_dir / "back.png"),
    ], out_dir / "review_sheet.png", cols=3, tile_w=640, tile_h=400)

    r_exp = validate_export(glb_path, expected_max_actions=3, require_images=True)
    report = {
        "asset": "ART12_I3_Blue_Laundry",
        "blend": str(blend_path.relative_to(REPO_ROOT)),
        "glb": str(glb_path.relative_to(REPO_ROOT)),
        "lod0_tris": r_mesh["total_lod0_tris"],
        "validation_mesh": r_mesh,
        "validation_textures": r_tex,
        "validation_rig": r_rig,
        "validation_export": r_exp,
    }
    write_json(REPO_ROOT / "blender" / "manifests" / "phase07_art12_laundry.json", report)
    print("ART12_DONE tris=", r_mesh["total_lod0_tris"], "mesh_ok=", r_mesh["pass"], "tex_ok=", r_tex["pass"], "rig_ok=", r_rig["pass"], "exp_ok=", r_exp["pass"])
    if not (r_mesh["pass"] and r_tex["pass"] and r_rig["pass"] and r_exp["pass"]):
        print("VALIDATION_ISSUES:", r_mesh["issues"] + r_tex["issues"] + r_rig["issues"] + r_exp["issues"])


if __name__ == "__main__":
    clear_scene()
    build_blue_laundry(bpy.context.scene)
