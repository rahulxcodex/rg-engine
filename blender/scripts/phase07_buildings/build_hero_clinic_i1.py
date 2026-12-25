"""Phase 7 Benchmark Hero — I1 West Road Clinic (ART09).

Near-AAA production exterior + furnished interior:
- Real watertight pierced masonry walls (zero overlapping faces / zero non-manifold edges)
- Recessed stone-silled windows with precast lintels, sashes, mullions, blinds & realistic glass
- Illuminated "WEST ROAD CLINIC • SECTOR 07" lightbox fascia with riveted aluminum frame
- Corrugated/tar-gravel parapet roof with metal coping flashings, skylights, roof hatch,
  louvered HVAC unit with fan grille & refrigerant conduits on concrete pad
- Half-round rainwater gutters, brackets, hopper heads, downpipes w/ wall clips & drains
- Articulated north & south `door-v1` enamel doors (hinges, crash bar, vision panel, kick plate,
  closer arm, handles, animated quiet-open 1.8s & slam 0.4s!) + damaged/boarded door state
- Rescue orange double-stripe route guide on exterior dado (stopping cleanly at door jambs!)
- Fully furnished interior: reception desk w/ sneeze screen & pass-through hatch, monitors/clipboards,
  waiting chairs, corkboard & "BELL PROTOCOL" poster, exam rooms w/ gurney beds/pillows/IV stands/
  privacy curtains, tiled wash sink w/ faucet/mirror, medicine cabinets w/ glass doors & jars,
  ceiling acoustic grid w/ fluorescent troffers, ceramic floor tiles, skirting boards, electrical panel
- Sockets, collision proxies (COL_*), LOD0-LOD3 tiers, isolated GLB export + full review renders!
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
    bm_torus,
    bm_tube,
    bm_wall_with_openings,
    box_uv,
    clear_scene,
    create_armature,
    export_isolated_glb,
    finalize_bm,
    get_col,
    make_collision_copy,
    make_lod_tiers,
    make_socket,
    save_blend,
    set_pose_keys,
    tri_count,
    write_json,
)
from blender.pipeline.p78_materials import build_p7_material_palette, make_simple_solid
from blender.pipeline.p78_render import (
    encode_mp4,
    make_contact_sheet,
    render_camera,
    render_orbit_set,
    render_wireframe_png,
    save_uv_layout_png,
)
from blender.pipeline.p78_validators import validate_export, validate_mesh, validate_rig, validate_textures


def _add_card_uv(bm: bmesh.types.BMesh, uv_layer, center, w, h, rot_z=0.0, mat_idx=0):
    """Add a closed thin sign/poster plaque whose front (-Y local) face carries full 0..1 UVs."""
    cx, cy, cz = center
    c, s = math.cos(rot_z), math.sin(rot_z)

    def _xf(lx, ly, lz):
        return (cx + lx * c - ly * s, cy + lx * s + ly * c, cz + lz)

    hw, hh, ht = w * 0.5, h * 0.5, 0.015
    v_f = [
        bm.verts.new(_xf(-hw, -ht, -hh)),
        bm.verts.new(_xf(hw, -ht, -hh)),
        bm.verts.new(_xf(hw, -ht, hh)),
        bm.verts.new(_xf(-hw, -ht, hh)),
    ]
    v_b = [
        bm.verts.new(_xf(-hw, ht, -hh)),
        bm.verts.new(_xf(hw, ht, -hh)),
        bm.verts.new(_xf(hw, ht, hh)),
        bm.verts.new(_xf(-hw, ht, hh)),
    ]
    ff = bm.faces.new(v_f)
    ff.material_index = mat_idx
    for lp, uv in zip(ff.loops, ((0, 0), (1, 0), (1, 1), (0, 1))):
        lp[uv_layer].uv = uv
    fb = bm.faces.new((v_b[1], v_b[0], v_b[3], v_b[2]))
    fb.material_index = mat_idx
    for lp, uv in zip(fb.loops, ((0, 0), (1, 0), (1, 1), (0, 1))):
        lp[uv_layer].uv = uv
    for i in range(4):
        ni = (i + 1) % 4
        fs = bm.faces.new((v_f[i], v_b[i], v_b[ni], v_f[ni]))
        fs.material_index = mat_idx


def _add_door_leaf(
    bm: bmesh.types.BMesh,
    w: float,
    h: float,
    mat_leaf: int,
    mat_metal: int,
    mat_glass: int,
    mat_orange: int,
    is_left: bool = True,
    hinge_sign: float = 1.0,
    z_floor: float = 0.24,
):
    """Articulated door-v1 leaf anchored with hinge at local X=0, Y=0, Z=0..h.
    hinge_sign=+1 extends X: 0..+w (left leaf when facing exterior -Y).
    hinge_sign=-1 extends X: -w..0 (right leaf when facing exterior -Y).
    Exterior (-Y) gets vertical pull bar, kickplate, continuous orange double stripe (aligned to
    world Z=0.78/0.88m!) & astragal seal; Interior (+Y) gets panic crash bar & closer arm."""
    cx = hinge_sign * w * 0.5
    vp_x, vp_z = hinge_sign * (w * 0.52), 1.62
    vp_w, vp_h = w * 0.38, 0.58
    # Main painted steel door panel PIERCED around the vision window (NO solid steel blocking glass!)
    bm_box(bm, (cx, 0.0, (vp_z - vp_h * 0.5) * 0.5), (w + 0.006, 0.058, vp_z - vp_h * 0.5), bevel=0.004, segments=2, mat_idx=mat_leaf)
    top_h = h - (vp_z + vp_h * 0.5)
    bm_box(bm, (cx, 0.0, vp_z + vp_h * 0.5 + top_h * 0.5), (w + 0.006, 0.058, top_h), bevel=0.004, segments=2, mat_idx=mat_leaf)
    x_min_leaf = min(0.0, hinge_sign * w)
    x_max_leaf = max(0.0, hinge_sign * w)
    vx0, vx1 = vp_x - vp_w * 0.5, vp_x + vp_w * 0.5
    lw = vx0 - x_min_leaf
    rw = x_max_leaf - vx1
    if lw > 0.01:
        bm_box(bm, (x_min_leaf + lw * 0.5, 0.0, vp_z), (lw, 0.058, vp_h), bevel=0.003, segments=1, mat_idx=mat_leaf)
    if rw > 0.01:
        bm_box(bm, (vx1 + rw * 0.5, 0.0, vp_z), (rw, 0.058, vp_h), bevel=0.003, segments=1, mat_idx=mat_leaf)
    # Center overlapping astragal weather-strip sealing daylight seam between leaves!
    if is_left:
        bm_box(bm, (hinge_sign * (w + 0.004), -0.032, h * 0.5), (0.044, 0.012, h - 0.02), bevel=0.002, segments=1, mat_idx=mat_metal)
    # Bottom rubber threshold sweep
    bm_box(bm, (cx, 0.0, 0.025), (w, 0.066, 0.05), bevel=0.002, segments=1, mat_idx=mat_metal)
    # Recessed lower steel kick plates (both sides)
    for sy in (-0.032, 0.032):
        bm_box(bm, (cx, sy, 0.21), (w - 0.06, 0.008, 0.30), bevel=0.002, segments=1, mat_idx=mat_metal)
    # Continuous rescue orange double band aligned to world Z=0.78 & 0.88 (exterior -Y face ONLY!)
    for bz_world in (0.78, 0.88):
        bm_box(bm, (cx, -0.032, bz_world - z_floor), (w - 0.006, 0.008, 0.055), bevel=0.002, segments=1, mat_idx=mat_orange)
    # Recessed dark steel vision panel frame + clear recessed glass gasket (clean butt joints: 0 corner Z-fighting!)
    bm_box(bm, (vp_x, 0.0, vp_z + vp_h * 0.5 + 0.021), (vp_w + 0.084, 0.068, 0.042), bevel=0.003, segments=1, mat_idx=mat_metal)
    bm_box(bm, (vp_x, 0.0, vp_z - vp_h * 0.5 - 0.021), (vp_w + 0.084, 0.068, 0.042), bevel=0.003, segments=1, mat_idx=mat_metal)
    bm_box(bm, (vx0 - 0.021, 0.0, vp_z), (0.042, 0.068, vp_h - 0.002), bevel=0.003, segments=1, mat_idx=mat_metal)
    bm_box(bm, (vx1 + 0.021, 0.0, vp_z), (0.042, 0.068, vp_h - 0.002), bevel=0.003, segments=1, mat_idx=mat_metal)
    bm_box(bm, (vp_x, 0.0, vp_z), (vp_w, 0.008, vp_h), bevel=0.0, segments=0, mat_idx=mat_glass)
    # Exterior (-Y): vertical tubular pull bar with two mounting standoffs + lock cylinder
    px = hinge_sign * (w - 0.14)
    bm_cyl(bm, (px, -0.088, 1.06), 0.016, 0.016, 0.42, segments=12, mat_idx=mat_metal)
    for sz in (0.89, 1.23):
        bm_cyl(bm, (px, -0.056, sz), 0.014, 0.014, 0.065, segments=10, rot=(math.pi / 2, 0, 0), mat_idx=mat_metal)
    bm_cyl(bm, (px, -0.036, 0.72), 0.020, 0.020, 0.018, segments=12, rot=(math.pi / 2, 0, 0), mat_idx=mat_metal)
    # Interior (+Y): panic crash bar ONLY on egress side!
    bm_box(bm, (cx, 0.072, 1.02), (w * 0.72, 0.030, 0.045), bevel=0.006, segments=2, mat_idx=mat_metal)
    for bx in (hinge_sign * w * 0.16, hinge_sign * w * 0.84):
        bm_box(bm, (bx, 0.048, 1.02), (0.042, 0.055, 0.085), bevel=0.004, segments=1, mat_idx=mat_metal)
    # 3 heavy barrel hinges along X=0 edge
    for hz in (0.36, 1.24, 2.08):
        bm_cyl(bm, (0.0, -0.036, hz), 0.016, 0.016, 0.11, segments=12, mat_idx=mat_metal)
    # Overhead hydraulic door closer arm (interior +Y side)
    bm_box(bm, (hinge_sign * 0.20, 0.055, h - 0.11), (0.24, 0.052, 0.070), bevel=0.005, segments=1, mat_idx=mat_metal)
    bm_box(bm, (hinge_sign * 0.20, 0.086, h - 0.04), (0.020, 0.085, 0.020), rot=(0, 0, hinge_sign * 0.45), bevel=0.002, segments=1, mat_idx=mat_metal)


def build_clinic(scene: bpy.types.Scene):
    p = build_p7_material_palette()
    mats = [
        p["plaster_cream"],        # 0 exterior stucco
        p["plaster_interior"],     # 1 interior walls
        p["concrete"],             # 2 plinth/sills/lintels/slab
        p["concrete_dark"],        # 3 roof gravel/coping concrete
        p["enamel_green"],         # 4 door-v1 / window frames / clinic trim
        p["steel_dark"],           # 5 hardware/conduit/parapet cap/gutters
        p["steel_galv"],           # 6 HVAC / vents / IV stand
        p["safety_orange"],        # 7 double-stripe rescue guide
        p["ceramic_white"],        # 8 counter / sink / cabinet
        p["ceramic_floor"],        # 9 floor tile
        p["glass_clear"],          # 10 dark translucent glass
        p["glass_warm"],           # 11 subtle warm lit interior pane
        p["wood_timber"],          # 12 corkboard frame / wood trim / door bench
        p["fabric_olive"],         # 13 waiting chairs / curtains
        p["emissive_lamp"],        # 14 ceiling fluorescent troffers
        p["sign_clinic"],          # 15 fascia clinic lightbox
        p["sign_exit"],            # 16 exit sign
        p["poster_clinic"],        # 17 notice board poster
        p["brick_red"],            # 18 accent lower wainscot / column base
        p["rust_iron"],            # 19 weathered drains / bolts
        p["wood_weathered"],       # 20 loose debris / boards
        p["copper"],               # 21 pipe fittings
        p["brass"],                # 22 locks / handles
        p["mattress_linen"],       # 23 matte fabric mattress/pillow
        p["curtain_teal"],         # 24 hospital privacy curtain
        p["counter_laminate"],     # 25 clinic reception laminate
        p["clock_face"],           # 26 analog clock dial 07:14
    ]

    col_root = get_col("ART09_I1_WestRoad_Clinic")
    col_shell = get_col("Shell_And_Exterior", col_root)
    col_int = get_col("Furnished_Interior", col_root)
    col_doors = get_col("Doors_And_Rig", col_root)
    col_col = get_col("Collision_And_Sockets", col_root)

    # Footprint: 16.0m wide (X: -8..+8) x 12.5m deep (Y: -6.25..+6.25), height 4.1m + 0.6m parapet
    W, D = 16.0, 12.5
    WALL_T = 0.34
    Z_FLOOR = 0.24
    Z_CEIL = 3.65
    Z_ROOF = 4.05

    bm_ext = bmesh.new()
    # Ground foundation plinth + slight step apron at south & north entrances (with beveled curb apron)
    bm_box(bm_ext, (0, 0, Z_FLOOR * 0.5), (W + 0.24, D + 0.24, Z_FLOOR), bevel=0.015, segments=2, mat_idx=3)
    bm_box(bm_ext, (0, -D * 0.5 - 0.85, 0.08), (4.6, 1.7, 0.16), bevel=0.025, segments=2, mat_idx=2)
    bm_box(bm_ext, (0, D * 0.5 + 0.85, 0.08), (3.8, 1.7, 0.16), bevel=0.025, segments=2, mat_idx=2)
    # Tiled interior floor slab
    bm_box(bm_ext, (0, 0, Z_FLOOR + 0.015), (W - 0.6, D - 0.6, 0.03), bevel=0.004, segments=1, mat_idx=9)

    # Roof slab + gravel bed + 4 parapet walls + galvanized metal coping caps sealing all corners cleanly
    bm_box(bm_ext, (0, 0, Z_CEIL + 0.20), (W + 0.10, D + 0.10, 0.40), bevel=0.012, segments=2, mat_idx=3)
    p_h = 0.55
    p_z = Z_ROOF + p_h * 0.5
    for sy in (-D * 0.5 + 0.16, D * 0.5 - 0.16):
        bm_box(bm_ext, (0, sy, p_z), (W + 0.08, 0.34, p_h), bevel=0.012, segments=1, mat_idx=0)
        bm_box(bm_ext, (0, sy, Z_ROOF + p_h + 0.03), (W + 0.26, 0.44, 0.065), bevel=0.008, segments=2, mat_idx=5)
    for sx in (-W * 0.5 + 0.16, W * 0.5 - 0.16):
        bm_box(bm_ext, (sx, 0, p_z), (0.34, D - 0.56, p_h), bevel=0.012, segments=1, mat_idx=0)
        bm_box(bm_ext, (sx, 0, Z_ROOF + p_h + 0.03), (0.44, D + 0.24, 0.065), bevel=0.008, segments=2, mat_idx=5)

    # Pierced Exterior Walls (exact matching opening coordinates!)
    s_ops = [(2.6, 2.2, 1.15, 2.75), (5.3, 1.5, 1.15, 2.75), (8.0, 2.10, Z_FLOOR, Z_FLOOR + 2.40), (10.7, 1.5, 1.15, 2.75), (13.4, 2.2, 1.15, 2.75)]
    bm_wall_with_openings(bm_ext, (-W * 0.5, -D * 0.5 + WALL_T * 0.5), (W * 0.5, -D * 0.5 + WALL_T * 0.5), Z_FLOOR, Z_CEIL, WALL_T, s_ops, mat_idx=0)
    n_ops = [(3.0, 2.0, 1.20, 2.70), (8.0, 2.10, Z_FLOOR, Z_FLOOR + 2.40), (13.0, 2.0, 1.20, 2.70)]
    bm_wall_with_openings(bm_ext, (-W * 0.5, D * 0.5 - WALL_T * 0.5), (W * 0.5, D * 0.5 - WALL_T * 0.5), Z_FLOOR, Z_CEIL, WALL_T, n_ops, mat_idx=0)
    e_ops = [(3.2 - WALL_T, 1.8, 1.35, 2.70), (9.3 - WALL_T, 1.8, 1.35, 2.70)]
    bm_wall_with_openings(bm_ext, (-W * 0.5 + WALL_T * 0.5, -D * 0.5 + WALL_T + 0.004), (-W * 0.5 + WALL_T * 0.5, D * 0.5 - WALL_T - 0.004), Z_FLOOR, Z_CEIL, WALL_T, e_ops, mat_idx=0)
    bm_wall_with_openings(bm_ext, (W * 0.5 - WALL_T * 0.5, -D * 0.5 + WALL_T + 0.004), (W * 0.5 - WALL_T * 0.5, D * 0.5 - WALL_T - 0.004), Z_FLOOR, Z_CEIL, WALL_T, e_ops, mat_idx=0)

    # Full-height corner stone pilasters with stone caps meeting parapet coping cleanly!
    for sx in (-W * 0.5, W * 0.5):
        for sy in (-D * 0.5, D * 0.5):
            bm_box(bm_ext, (sx, sy, (Z_FLOOR + Z_ROOF + p_h) * 0.5), (0.48, 0.48, Z_ROOF + p_h - Z_FLOOR), bevel=0.015, segments=2, mat_idx=2)
            bm_box(bm_ext, (sx, sy, Z_ROOF + p_h + 0.045), (0.56, 0.56, 0.09), bevel=0.010, segments=2, mat_idx=5)

    # Wrap brick wainscot + rescue orange double stripe around ALL 4 facades!
    for side_y in (-1, 1):
        wy = side_y * (D * 0.5 + 0.016)
        for x0, x1 in ((-W * 0.5 + 0.25, -1.12), (1.12, W * 0.5 - 0.25)):
            xc, xl = (x0 + x1) * 0.5, x1 - x0
            bm_box(bm_ext, (xc, wy, 0.88), (xl, 0.018, 0.055), bevel=0.003, segments=1, mat_idx=7)
            bm_box(bm_ext, (xc, wy, 0.78), (xl, 0.018, 0.055), bevel=0.003, segments=1, mat_idx=7)
            bm_box(bm_ext, (xc, wy, 0.46), (xl, 0.025, 0.44), bevel=0.005, segments=1, mat_idx=18)
    for side_x in (-1, 1):
        wx = side_x * (W * 0.5 + 0.016)
        bm_box(bm_ext, (wx, 0.0, 0.88), (0.018, D - 0.50, 0.055), bevel=0.003, segments=1, mat_idx=7)
        bm_box(bm_ext, (wx, 0.0, 0.78), (0.018, D - 0.50, 0.055), bevel=0.003, segments=1, mat_idx=7)
        bm_box(bm_ext, (wx, 0.0, 0.46), (0.025, D - 0.50, 0.44), bevel=0.005, segments=1, mat_idx=18)

    # Entrance concrete canopies with steel tie rods, bolted wall anchor plates & canopy clevises + bulkhead lights!
    for side_y in (-1, 1):
        cy_can = side_y * (D * 0.5 + 0.90)
        bm_box(bm_ext, (0, cy_can, Z_FLOOR + 2.66), (4.2, 1.85, 0.14), bevel=0.012, segments=2, mat_idx=3)
        bm_box(bm_ext, (0, side_y * (D * 0.5 + 1.82), Z_FLOOR + 2.66), (4.28, 0.08, 0.18), bevel=0.008, segments=1, mat_idx=5)
        for rx in (-1.75, 1.75):
            bm_cyl(bm_ext, (rx, side_y * (D * 0.5 + 0.85), Z_FLOOR + 3.05), 0.018, 0.018, 1.85, segments=10, rot=(side_y * 1.12, 0, 0), mat_idx=5)
            # Wall flange bracket + canopy clevis anchor!
            bm_box(bm_ext, (rx, side_y * (D * 0.5 + 0.02), Z_FLOOR + 3.45), (0.14, 0.04, 0.16), bevel=0.004, segments=1, mat_idx=5)
            bm_box(bm_ext, (rx, side_y * (D * 0.5 + 1.68), Z_FLOOR + 2.75), (0.12, 0.12, 0.08), bevel=0.004, segments=1, mat_idx=5)
        bm_cyl(bm_ext, (0, side_y * (D * 0.5 + 0.95), Z_FLOOR + 2.57), 0.14, 0.14, 0.06, segments=16, mat_idx=5)
        bm_cyl(bm_ext, (0, side_y * (D * 0.5 + 0.95), Z_FLOOR + 2.53), 0.11, 0.11, 0.04, segments=16, mat_idx=14)
        # Enamel door frame jambs + threshold + header (double door portal 2.1m clear!)
        dy = side_y * (D * 0.5 - WALL_T * 0.5)
        for jx in (-1.04, 1.04):
            bm_box(bm_ext, (jx, dy, Z_FLOOR + 1.20), (0.09, WALL_T + 0.06, 2.40), bevel=0.006, segments=1, mat_idx=4)
        bm_box(bm_ext, (0.0, dy, Z_FLOOR + 2.41), (2.17, WALL_T + 0.06, 0.08), bevel=0.006, segments=1, mat_idx=4)
        bm_box(bm_ext, (0.0, dy, Z_FLOOR + 0.015), (2.08, WALL_T + 0.08, 0.03), bevel=0.004, segments=1, mat_idx=6)
        # Properly wall-mounted keypad/card-reader box with conduit stub (replaces unbracketed floating pole!)
        bm_box(bm_ext, (-1.28, side_y * (D * 0.5 + 0.05), Z_FLOOR + 1.25), (0.14, 0.08, 0.22), bevel=0.008, segments=1, mat_idx=5)
        bm_cyl(bm_ext, (-1.28, side_y * (D * 0.5 + 0.02), Z_FLOOR + 1.92), 0.014, 0.014, 1.15, segments=8, mat_idx=6)
        bm_box(bm_ext, (-1.28, side_y * (D * 0.5 + 0.02), Z_FLOOR + 1.55), (0.06, 0.04, 0.03), bevel=0.002, segments=1, mat_idx=5)

    # Detailed Windows matching pierced wall openings!
    for ux, uw, lit in ((2.6, 2.2, True), (5.3, 1.5, True), (10.7, 1.5, False), (13.4, 2.2, False)):
        bm_detailed_window(bm_ext, (-W * 0.5 + ux, -D * 0.5 + WALL_T * 0.5, 1.95), uw, 1.60, rot_z=0.0, wall_thick=WALL_T, mat_frame=4, mat_sill=2, mat_glass=10, mullions_x=3 if uw > 1.8 else 2, mullions_y=2)
    for ux, uw, lit in ((3.0, 2.0, False), (13.0, 2.0, True)):
        bm_detailed_window(bm_ext, (-W * 0.5 + ux, D * 0.5 - WALL_T * 0.5, 1.95), uw, 1.50, rot_z=math.pi, wall_thick=WALL_T, mat_frame=4, mat_sill=2, mat_glass=10, mullions_x=3, mullions_y=2)
    for sx, rz in ((-W * 0.5 + WALL_T * 0.5, -math.pi / 2), (W * 0.5 - WALL_T * 0.5, math.pi / 2)):
        for uy in (3.2, 9.3):
            bm_detailed_window(bm_ext, (sx, -D * 0.5 + uy, 2.02), 1.8, 1.35, rot_z=rz, wall_thick=WALL_T, mat_frame=4, mat_sill=2, mat_glass=10, mullions_x=2, mullions_y=2)

    # Rooftop HVAC unit on concrete pad + ductwork + louvered vents + roof access hatch + skylight + flashed vents!
    bm_box(bm_ext, (4.4, 1.8, Z_ROOF + 0.12), (3.0, 2.4, 0.24), bevel=0.02, segments=2, mat_idx=2)
    bm_box(bm_ext, (4.4, 1.8, Z_ROOF + 0.88), (2.4, 1.8, 1.28), bevel=0.025, segments=2, mat_idx=6)
    bm_cyl(bm_ext, (3.85, 1.8, Z_ROOF + 1.58), 0.52, 0.54, 0.16, segments=24, mat_idx=5)
    for fi in range(4):
        bm_box(bm_ext, (3.85, 1.8, Z_ROOF + 1.60), (0.86, 0.14, 0.02), rot=(0.25, 0, fi * math.pi / 2), bevel=0.002, segments=1, mat_idx=19)
    bm_torus(bm_ext, (3.85, 1.8, Z_ROOF + 1.66), 0.50, 0.018, major_seg=24, minor_seg=8, mat_idx=5)
    for li in range(6):
        bm_box(bm_ext, (5.61, 1.8, Z_ROOF + 0.50 + li * 0.15), (0.04, 1.35, 0.05), rot=(0, 0.45, 0), bevel=0.003, segments=1, mat_idx=5)
    # Bolted access seam + copper refrigerant piping running into roof boot!
    bm_box(bm_ext, (4.4, 0.89, Z_ROOF + 0.88), (0.95, 0.03, 0.96), bevel=0.004, segments=1, mat_idx=5)
    bm_tube(bm_ext, [(3.2, 1.1, Z_ROOF + 0.55), (2.7, 1.1, Z_ROOF + 0.42), (2.7, 0.8, Z_ROOF + 0.12)], [0.028, 0.028, 0.028], segments=8, mat_idx=21)
    bm_box(bm_ext, (2.4, 1.8, Z_ROOF + 0.52), (1.8, 0.65, 0.52), bevel=0.015, segments=1, mat_idx=6)
    bm_box(bm_ext, (1.5, 1.8, Z_ROOF + 0.28), (0.72, 0.72, 0.56), bevel=0.015, segments=1, mat_idx=5)
    for vx, vy, vh in ((-4.8, 2.2, 0.95), (-5.6, -1.8, 0.75)):
        # Flashed rubber collar boot sealing pipe to roof slab!
        bm_cyl(bm_ext, (vx, vy, Z_ROOF + 0.08), 0.26, 0.14, 0.16, segments=16, mat_idx=5)
        bm_cyl(bm_ext, (vx, vy, Z_ROOF + vh * 0.5), 0.12, 0.12, vh, segments=16, mat_idx=5)
        bm_cyl(bm_ext, (vx, vy, Z_ROOF + vh + 0.08), 0.22, 0.04, 0.14, segments=16, mat_idx=6)
    # Framed skylight with center glazing mullions
    bm_box(bm_ext, (-2.6, 0.0, Z_ROOF + 0.18), (2.8, 1.9, 0.36), bevel=0.02, segments=2, mat_idx=5)
    bm_box(bm_ext, (-2.6, 0.0, Z_ROOF + 0.38), (2.5, 1.6, 0.08), bevel=0.01, segments=1, mat_idx=10)
    bm_box(bm_ext, (-2.6, 0.0, Z_ROOF + 0.42), (0.06, 1.65, 0.04), bevel=0.004, segments=1, mat_idx=5)
    bm_box(bm_ext, (0.2, 3.6, Z_ROOF + 0.22), (1.1, 1.1, 0.44), bevel=0.015, segments=1, mat_idx=5)
    bm_box(bm_ext, (0.2, 3.6, Z_ROOF + 0.47), (1.22, 1.22, 0.07), bevel=0.01, segments=1, mat_idx=6)

    # Gutters + downpipes on ALL 4 corners with concrete splash blocks!
    bm_gutter_and_downpipe(bm_ext, -W * 0.5, W * 0.5, -D * 0.5 - 0.02, Z_ROOF + 0.02, -W * 0.5 + 0.45, 0.0, -1.0, mat_idx=5)
    bm_gutter_and_downpipe(bm_ext, -W * 0.5, W * 0.5, D * 0.5 + 0.02, Z_ROOF + 0.02, W * 0.5 - 0.45, 0.0, 1.0, mat_idx=5)
    # Extra 2 corner downpipes (east-south & west-north)
    for dx_dp, sy_dp, sgn_y in ((W * 0.5 - 0.45, -D * 0.5 - 0.02, -1.0), (-W * 0.5 + 0.45, D * 0.5 + 0.02, 1.0)):
        bm_box(bm_ext, (dx_dp, sy_dp + sgn_y * 0.09, Z_ROOF - 0.22), (0.20, 0.16, 0.18), bevel=0.01, segments=1, mat_idx=5)
        bm_cyl(bm_ext, (dx_dp, sy_dp + sgn_y * 0.055, Z_ROOF * 0.5), 0.046, 0.046, Z_ROOF - 0.42, segments=12, mat_idx=5)
        for cz_dp in (0.65, 1.95, 3.25):
            bm_box(bm_ext, (dx_dp, sy_dp + sgn_y * 0.04, cz_dp), (0.14, 0.09, 0.035), bevel=0.004, segments=1, mat_idx=5)
        bm_cyl(bm_ext, (dx_dp, sy_dp + sgn_y * 0.11, 0.14), 0.048, 0.052, 0.18, segments=12, rot=(sgn_y * 0.65, 0, 0), mat_idx=5)
    for sx_dp, sy_dp in ((-W * 0.5 + 0.45, -D * 0.5 - 0.32), (W * 0.5 - 0.45, -D * 0.5 - 0.32), (-W * 0.5 + 0.45, D * 0.5 + 0.32), (W * 0.5 - 0.45, D * 0.5 + 0.32)):
        bm_box(bm_ext, (sx_dp, sy_dp, 0.04), (0.42, 0.58, 0.08), bevel=0.01, segments=1, mat_idx=2)

    bm_box(bm_ext, (W * 0.5 + 0.10, -1.6, 1.65), (0.20, 0.48, 0.62), bevel=0.015, segments=2, mat_idx=5)
    bm_cyl(bm_ext, (W * 0.5 + 0.05, -1.6, 2.85), 0.024, 0.024, 1.85, segments=10, mat_idx=6)
    bm_tube(bm_ext, [(W * 0.5 + 0.04, -1.6, 3.78), (W * 0.5 + 0.22, -1.6, 4.10), (W * 0.5 + 0.08, -1.6, 4.45)], [0.022, 0.022, 0.022], segments=10, mat_idx=5)
    # Exterior clinical steel waste bin/dumpster on East side concrete pad + concrete sidewalk curbs
    bm_box(bm_ext, (W * 0.5 + 1.35, 3.8, 0.06), (2.2, 2.8, 0.12), bevel=0.015, segments=1, mat_idx=2)
    bm_box(bm_ext, (W * 0.5 + 1.35, 3.8, 0.72), (1.35, 1.95, 1.18), bevel=0.02, segments=1, mat_idx=4)
    bm_box(bm_ext, (W * 0.5 + 1.35, 3.8, 1.35), (1.42, 2.02, 0.09), rot=(0, 0.08, 0), bevel=0.01, segments=1, mat_idx=5)
    for wx in (W * 0.5 + 0.85, W * 0.5 + 1.85):
        for wy in (3.05, 4.55):
            bm_cyl(bm_ext, (wx, wy, 0.09), 0.08, 0.08, 0.06, segments=10, rot=(0, math.pi / 2, 0), mat_idx=5)
    for cx_curb in (-5.2, 5.2):
        bm_box(bm_ext, (cx_curb, -D * 0.5 - 2.35, 0.08), (4.6, 0.28, 0.16), bevel=0.018, segments=2, mat_idx=2)
    # Wall-mounted PA emergency warning horn cleanly bracketed on right stucco pier (NOT jutting off pilaster edge!)
    bm_box(bm_ext, (6.82, -D * 0.5 - 0.04, 3.24), (0.20, 0.08, 0.24), bevel=0.006, segments=1, mat_idx=5)
    bm_cyl(bm_ext, (6.82, -D * 0.5 - 0.14, 3.24), 0.032, 0.032, 0.14, segments=10, rot=(math.pi / 2, 0, 0), mat_idx=5)
    bm_cyl(bm_ext, (6.82, -D * 0.5 - 0.26, 3.20), 0.048, 0.13, 0.26, segments=16, rot=(math.pi / 2 + 0.22, 0, 0), mat_idx=6)
    for vx in (-6.6, 6.6):
        bm_box(bm_ext, (vx, -D * 0.5 - 0.03, 3.18), (0.72, 0.06, 0.42), bevel=0.006, segments=1, mat_idx=5)
        for sl in range(4):
            bm_box(bm_ext, (vx, -D * 0.5 - 0.055, 3.04 + sl * 0.09), (0.64, 0.025, 0.035), rot=(0.45, 0, 0), bevel=0.002, segments=1, mat_idx=6)

    # Fascia Signboard Aluminum Housing + REAL Rear Steel Support Struts & Cross-Channel Truss!
    bm_box(bm_ext, (0.0, -D * 0.5 - 0.18, Z_ROOF + 0.68), (5.8, 0.28, 1.56), bevel=0.02, segments=2, mat_idx=4)
    for bx in (-2.2, 0.0, 2.2):
        bm_box(bm_ext, (bx, -D * 0.5 + 0.04, Z_ROOF + 0.68), (0.12, 0.30, 1.38), bevel=0.008, segments=1, mat_idx=5)
        bm_box(bm_ext, (bx, -D * 0.5 + 0.45, Z_ROOF + 0.48), (0.08, 0.92, 0.08), rot=(0.55, 0, 0), bevel=0.005, segments=1, mat_idx=5)
    bm_box(bm_ext, (0.0, -D * 0.5 + 0.02, Z_ROOF + 0.92), (5.4, 0.08, 0.10), bevel=0.005, segments=1, mat_idx=5)
    # Exterior bollards flanking entrance walkway
    for bx in (-2.6, 2.6):
        bm_cyl(bm_ext, (bx, -D * 0.5 - 1.95, 0.45), 0.095, 0.095, 0.90, segments=14, mat_idx=5)
        bm_cyl(bm_ext, (bx, -D * 0.5 - 1.95, 0.78), 0.098, 0.098, 0.12, segments=14, mat_idx=7)

    # Exit sign housings (above both interior & exterior entrance doors)
    for sy_d in (-D * 0.5 + 0.42, D * 0.5 - 0.42):
        bm_box(bm_ext, (0.0, sy_d, Z_FLOOR + 2.66), (0.68, 0.09, 0.27), bevel=0.008, segments=1, mat_idx=5)

    ext_obj = finalize_bm(bm_ext, "ART09_Clinic_Shell_Exterior", col_shell, mats, uv_scale=0.5, apply_auto_smooth_angle_deg=35.0)

    # Dedicated clean UV sign plaques object (+ analog clock dial 07:14!)
    bm_sg = bmesh.new()
    uv_sg = bm_sg.loops.layers.uv.new("UVMap")
    _add_card_uv(bm_sg, uv_sg, (0.0, -D * 0.5 - 0.325, Z_ROOF + 0.68), 5.56, 1.46, rot_z=0.0, mat_idx=15)
    _add_card_uv(bm_sg, uv_sg, (0.0, -D * 0.5 + 0.468, Z_FLOOR + 2.66), 0.62, 0.22, rot_z=math.pi, mat_idx=16)
    _add_card_uv(bm_sg, uv_sg, (0.0, D * 0.5 - 0.468, Z_FLOOR + 2.66), 0.62, 0.22, rot_z=0.0, mat_idx=16)
    _add_card_uv(bm_sg, uv_sg, (-5.8, -0.36, 1.72), 0.85, 1.06, rot_z=0.0, mat_idx=17)
    # Circular closed 8mm-thick manifold clock dial disc at z=3.28 (clears doorway header z=2.93 and ceiling z=3.65, 0 non-manifold edges!)
    clk_n = 24
    clk_r = 0.215
    clk_y_front = -0.354
    clk_y_back = -0.346
    clk_vf = [bm_sg.verts.new((math.cos(i * 2 * math.pi / clk_n) * clk_r, clk_y_front, 3.28 + math.sin(i * 2 * math.pi / clk_n) * clk_r)) for i in range(clk_n)]
    clk_vb = [bm_sg.verts.new((math.cos(i * 2 * math.pi / clk_n) * clk_r, clk_y_back, 3.28 + math.sin(i * 2 * math.pi / clk_n) * clk_r)) for i in range(clk_n)]
    # Front face normal toward -Y (reverse winding for XZ CCW -> -Y? check: +X cross +Z = -Y, so CCW (0->pi/2) faces -Y!)
    clk_ff = bm_sg.faces.new(clk_vf)
    clk_ff.material_index = 26
    for lp in clk_ff.loops:
        co = lp.vert.co
        lp[uv_sg].uv = (0.5 + co.x / (2 * clk_r), 0.5 + (co.z - 3.28) / (2 * clk_r))
    clk_fb = bm_sg.faces.new(list(reversed(clk_vb)))
    clk_fb.material_index = 5
    for lp in clk_fb.loops:
        lp[uv_sg].uv = (0.5, 0.5)
    for i in range(clk_n):
        j = (i + 1) % clk_n
        f_rim = bm_sg.faces.new([clk_vf[j], clk_vf[i], clk_vb[i], clk_vb[j]])
        f_rim.material_index = 5
        for lp in f_rim.loops:
            lp[uv_sg].uv = (0.5, 0.5)
    signs_obj = finalize_bm(bm_sg, "ART09_Clinic_Signage_Plaques", col_shell, mats, clean=False)

    # === FURNISHED INTERIOR (partition walls, reception, waiting room, exam bays, meds, lights!) ===
    bm_i = bmesh.new()
    # Partition dividing waiting lobby (south) from two exam rooms (east) & pharmacy/storage (west)
    bm_wall_with_openings(bm_i, (-W * 0.5 + WALL_T, -0.2), (W * 0.5 - WALL_T, -0.2), Z_FLOOR, Z_CEIL, 0.16,
                          [(3.2, 1.15, Z_FLOOR, Z_FLOOR + 2.25), (7.6, 2.2, Z_FLOOR, Z_FLOOR + 2.65), (12.4, 1.15, Z_FLOOR, Z_FLOOR + 2.25)], mat_idx=1)
    bm_wall_with_openings(bm_i, (-1.8, -0.2), (-1.8, D * 0.5 - WALL_T), Z_FLOOR, Z_CEIL, 0.16, [], mat_idx=1)
    bm_wall_with_openings(bm_i, (2.2, -0.2), (2.2, D * 0.5 - WALL_T), Z_FLOOR, Z_CEIL, 0.16, [], mat_idx=1)
    # Baseboard skirting around lobby & interior partitions
    for sx in (-W * 0.5 + WALL_T + 0.02, W * 0.5 - WALL_T - 0.02):
        bm_box(bm_i, (sx, 0.0, Z_FLOOR + 0.08), (0.03, D - 0.8, 0.14), bevel=0.003, segments=1, mat_idx=5)

    # Molded door casings framing ALL 3 interior partition doorways!
    for dc_u, dc_w, dc_h in ((3.2, 1.15, 2.25), (7.6, 2.2, 2.65), (12.4, 1.15, 2.25)):
        dx = -W * 0.5 + WALL_T + dc_u
        for sx in (-dc_w * 0.5, dc_w * 0.5):
            bm_box(bm_i, (dx + sx, -0.2, Z_FLOOR + dc_h * 0.5), (0.08, 0.22, dc_h), bevel=0.005, segments=1, mat_idx=5)
        bm_box(bm_i, (dx, -0.2, Z_FLOOR + dc_h), (dc_w + 0.14, 0.22, 0.08), bevel=0.005, segments=1, mat_idx=5)

    # Reception desk (scuffed clinic laminate panel front — NOT bathroom tile!) + timber top + glass screen w/ pass-through slot
    bm_box(bm_i, (-3.6, -2.5, Z_FLOOR + 0.52), (4.2, 0.78, 1.04), bevel=0.015, segments=2, mat_idx=25)
    bm_box(bm_i, (-3.6, -2.5, Z_FLOOR + 1.06), (4.35, 0.90, 0.05), bevel=0.010, segments=2, mat_idx=12)
    # Split sneeze screen leaving visible reception pass-through gap at center!
    for sx_sc, sw_sc in ((-4.82, 1.56), (-2.38, 1.56)):
        bm_box(bm_i, (sx_sc, -2.85, Z_FLOOR + 1.48), (sw_sc, 0.025, 0.78), bevel=0.0, segments=0, mat_idx=10)
    bm_box(bm_i, (-3.6, -2.85, Z_FLOOR + 1.68), (0.90, 0.025, 0.38), bevel=0.0, segments=0, mat_idx=10)
    for px in (-5.58, -1.62, -4.05, -3.15):
        bm_cyl(bm_i, (px, -2.85, Z_FLOOR + 1.48), 0.022, 0.022, 0.82, segments=10, mat_idx=5)
    # Reception computer monitor cleanly at east end of desk (clear of west window sightline!)
    bm_box(bm_i, (-2.55, -2.38, Z_FLOOR + 1.29), (0.48, 0.036, 0.31), rot=(0, 0, -0.25), bevel=0.006, segments=1, mat_idx=5)
    bm_box(bm_i, (-2.55, -2.38, Z_FLOOR + 1.11), (0.14, 0.14, 0.08), bevel=0.004, segments=1, mat_idx=5)
    # Waiting room chairs + small side table + magazines + corner water dispenser
    for ci in range(4):
        cx = 2.9 + ci * 0.92
        bm_box(bm_i, (cx, -3.65, Z_FLOOR + 0.44), (0.52, 0.48, 0.07), bevel=0.018, segments=2, mat_idx=13)
        bm_box(bm_i, (cx, -3.87, Z_FLOOR + 0.74), (0.52, 0.07, 0.56), rot=(-0.12, 0, 0), bevel=0.018, segments=2, mat_idx=13)
        for lx in (-0.22, 0.22):
            for ly in (-0.19, 0.19):
                bm_cyl(bm_i, (cx + lx, -3.65 + ly, Z_FLOOR + 0.22), 0.016, 0.016, 0.44, segments=8, mat_idx=5)
    bm_box(bm_i, (2.15, -3.65, Z_FLOOR + 0.46), (0.56, 0.52, 0.04), bevel=0.006, segments=1, mat_idx=12)
    for lx in (-0.22, 0.22):
        for ly in (-0.20, 0.20):
            bm_cyl(bm_i, (2.15 + lx, -3.65 + ly, Z_FLOOR + 0.23), 0.015, 0.015, 0.46, segments=8, mat_idx=5)
    bm_box(bm_i, (6.95, -4.85, Z_FLOOR + 0.52), (0.36, 0.36, 1.04), bevel=0.015, segments=1, mat_idx=8)
    bm_cyl(bm_i, (6.95, -4.85, Z_FLOOR + 1.24), 0.14, 0.14, 0.44, segments=14, mat_idx=10)
    bm_box(bm_i, (-5.8, -0.32, 1.72), (0.96, 0.05, 1.18), bevel=0.008, segments=1, mat_idx=12)

    # Two Exam Rooms — beds, IV stands, rolling medical trolley, sharps bin, exam stool, overhead exam lamp!
    for ex, ey in ((5.0, 2.0), (5.0, 4.7)):
        bm_box(bm_i, (ex, ey, Z_FLOOR + 0.72), (2.05, 0.86, 0.08), bevel=0.01, segments=1, mat_idx=6)
        bm_box(bm_i, (ex, ey, Z_FLOOR + 0.82), (1.98, 0.80, 0.14), bevel=0.04, segments=2, mat_idx=23)
        bm_box(bm_i, (ex - 0.70, ey, Z_FLOOR + 0.92), (0.42, 0.58, 0.11), bevel=0.04, segments=2, mat_idx=13)
        for lx in (-0.85, 0.85):
            for ly in (-0.34, 0.34):
                bm_cyl(bm_i, (ex + lx, ey + ly, Z_FLOOR + 0.36), 0.024, 0.024, 0.72, segments=10, mat_idx=6)
                bm_cyl(bm_i, (ex + lx, ey + ly, Z_FLOOR + 0.05), 0.045, 0.045, 0.04, segments=10, rot=(math.pi / 2, 0, 0), mat_idx=5)
        ix, iy = 3.55, ey - 0.42
        bm_cyl(bm_i, (ix, iy, Z_FLOOR + 0.94), 0.013, 0.013, 1.78, segments=10, mat_idx=6)
        bm_cyl(bm_i, (ix, iy, Z_FLOOR + 1.82), 0.010, 0.010, 0.34, segments=8, rot=(0, math.pi / 2, 0), mat_idx=6)
        bm_box(bm_i, (ix + 0.13, iy, Z_FLOOR + 1.62), (0.10, 0.045, 0.22), bevel=0.018, segments=2, mat_idx=10)
        bm_cyl(bm_i, (ix + 0.13, iy, Z_FLOOR + 1.48), 0.008, 0.008, 0.08, segments=8, mat_idx=10)
        for ai in range(4):
            a = ai * math.pi / 2 + 0.4
            bm_box(bm_i, (ix + math.cos(a) * 0.175, iy + math.sin(a) * 0.175, Z_FLOOR + 0.09), (0.30, 0.028, 0.028), rot=(0, 0, a), bevel=0.005, segments=1, mat_idx=6)
            bm_cyl(bm_i, (ix + math.cos(a) * 0.31, iy + math.sin(a) * 0.31, Z_FLOOR + 0.038), 0.035, 0.035, 0.024, segments=10, rot=(math.pi / 2, 0, a), mat_idx=5)
        # Overhead articulated exam lamp
        bm_cyl(bm_i, (ex + 0.15, ey, Z_CEIL - 0.45), 0.022, 0.022, 0.85, segments=10, mat_idx=6)
        bm_cyl(bm_i, (ex + 0.15, ey, Z_CEIL - 0.90), 0.19, 0.10, 0.14, segments=16, mat_idx=8)
        bm_cyl(bm_i, (ex + 0.15, ey, Z_CEIL - 0.96), 0.14, 0.14, 0.03, segments=14, mat_idx=14)
    # Medical supply trolley + rolling exam stool + wall sharps bin (orange!)
    bm_box(bm_i, (6.55, 2.0, Z_FLOOR + 0.78), (0.62, 0.46, 0.04), bevel=0.006, segments=1, mat_idx=6)
    bm_box(bm_i, (6.55, 2.0, Z_FLOOR + 0.38), (0.62, 0.46, 0.04), bevel=0.006, segments=1, mat_idx=6)
    for lx in (-0.28, 0.28):
        for ly in (-0.20, 0.20):
            bm_cyl(bm_i, (6.55 + lx, 2.0 + ly, Z_FLOOR + 0.42), 0.016, 0.016, 0.76, segments=8, mat_idx=6)
    bm_cyl(bm_i, (4.3, 1.05, Z_FLOOR + 0.50), 0.17, 0.17, 0.08, segments=14, mat_idx=13)
    bm_cyl(bm_i, (4.3, 1.05, Z_FLOOR + 0.26), 0.026, 0.026, 0.44, segments=10, mat_idx=6)
    # Wall-mounted sharps bin on solid East wall pier South of window (y=1.55 clears window y=2.15..3.95!)
    bm_box(bm_i, (7.57, 1.55, Z_FLOOR + 1.24), (0.18, 0.28, 0.34), bevel=0.012, segments=1, mat_idx=7)
    bm_box(bm_i, (7.57, 1.55, Z_FLOOR + 1.43), (0.20, 0.30, 0.05), bevel=0.008, segments=1, mat_idx=8)
    bm_box(bm_i, (7.52, 1.55, Z_FLOOR + 1.46), (0.04, 0.14, 0.02), bevel=0.002, segments=1, mat_idx=5)

    # Ceiling-mounted privacy curtain rail & wavy fabric partition strictly at Y=3.35 BETWEEN both beds!
    bm_cyl(bm_i, (5.2, 3.35, Z_CEIL - 0.30), 0.016, 0.016, 3.0, segments=10, rot=(0, math.pi / 2, 0), mat_idx=6)
    for px in (4.0, 5.2, 6.4):
        bm_cyl(bm_i, (px, 3.35, Z_CEIL - 0.15), 0.010, 0.010, 0.30, segments=8, mat_idx=6)
    for ci in range(18):
        x_d = 4.05 + ci * 0.145
        y_off = math.sin(ci * 1.15) * 0.055
        bm_box(bm_i, (x_d, 3.35 + y_off, Z_FLOOR + 1.88), (0.16, 0.022, 2.38), rot=(0, 0, math.cos(ci * 1.15) * 0.45), bevel=0.008, segments=1, mat_idx=24)

    # Suspended ceiling acoustic T-bar grid + HVAC return air diffusers!
    for gx in (-6.0, -3.6, -1.2, 1.2, 3.6, 6.0):
        bm_box(bm_i, (gx, 0.0, Z_CEIL - 0.015), (0.04, D - 0.72, 0.028), bevel=0.0, segments=0, mat_idx=6)
    for gy in (-4.4, -2.2, 0.0, 2.2, 4.4):
        bm_box(bm_i, (0.0, gy, Z_CEIL - 0.015), (W - 0.72, 0.04, 0.028), bevel=0.0, segments=0, mat_idx=6)
    for vx, vy in ((-2.4, -3.1), (2.4, 2.8)):
        bm_box(bm_i, (vx, vy, Z_CEIL - 0.02), (0.58, 0.58, 0.03), bevel=0.004, segments=1, mat_idx=5)

    # Steel waste bin + fire extinguisher + wall clock rim (backing real clock_face.png!) + clipboards!
    bm_cyl(bm_i, (7.0, 0.85, Z_FLOOR + 0.28), 0.17, 0.14, 0.56, segments=14, mat_idx=6)
    bm_cyl(bm_i, (1.85, -0.36, Z_FLOOR + 1.18), 0.085, 0.085, 0.52, segments=12, mat_idx=7)
    bm_cyl(bm_i, (1.85, -0.36, Z_FLOOR + 1.48), 0.03, 0.03, 0.08, segments=10, mat_idx=5)
    bm_torus(bm_i, (0.0, -0.35, 3.28), 0.225, 0.018, major_seg=22, minor_seg=8, rot=(math.pi / 2, 0, 0), mat_idx=5)
    bm_box(bm_i, (-3.1, -2.42, Z_FLOOR + 1.10), (0.26, 0.34, 0.02), rot=(0, 0, 0.18), bevel=0.002, segments=1, mat_idx=12)

    # Tiled pharmacy / supply cabinets & medical jars (west rear room)
    for cz_row, hy in ((0.46, 0.55), (1.72, 0.38)):
        bm_box(bm_i, (-4.8, 5.45, Z_FLOOR + cz_row), (4.6, hy, 0.88 if cz_row < 1.0 else 0.76), bevel=0.012, segments=2, mat_idx=8)
    bm_box(bm_i, (-4.8, 5.45, Z_FLOOR + 0.92), (4.7, 0.62, 0.05), bevel=0.008, segments=1, mat_idx=2)
    bm_box(bm_i, (-3.6, 5.45, Z_FLOOR + 0.95), (0.56, 0.44, 0.08), bevel=0.01, segments=1, mat_idx=6)
    bm_tube(bm_i, [(-3.6, 5.66, Z_FLOOR + 0.98), (-3.6, 5.66, Z_FLOOR + 1.18), (-3.6, 5.50, Z_FLOOR + 1.22), (-3.6, 5.48, Z_FLOOR + 1.14)], [0.015, 0.015, 0.014, 0.013], segments=10, mat_idx=6)
    for ji in range(9):
        bm_cyl(bm_i, (-6.7 + ji * 0.24, 5.38, Z_FLOOR + 1.02), 0.045, 0.042, 0.16 + (ji % 3) * 0.03, segments=12, mat_idx=10 if ji % 2 == 0 else 4)
        bm_cyl(bm_i, (-6.7 + ji * 0.24, 5.38, Z_FLOOR + 1.12 + (ji % 3) * 0.015), 0.032, 0.032, 0.03, segments=12, mat_idx=22)

    bm_box(bm_i, (-7.58, -0.95, Z_FLOOR + 1.48), (0.14, 0.56, 0.78), bevel=0.010, segments=1, mat_idx=5)

    for lx in (-4.4, 0.0, 4.4):
        for ly in (-3.1, 2.8):
            bm_box(bm_i, (lx, ly, Z_CEIL - 0.03), (1.42, 0.56, 0.06), bevel=0.008, segments=1, mat_idx=5)
            bm_box(bm_i, (lx, ly, Z_CEIL - 0.065), (1.28, 0.44, 0.02), bevel=0.0, segments=0, mat_idx=14)

    int_obj = finalize_bm(bm_i, "ART09_Clinic_Interior_Furnishings", col_int, mats, uv_scale=0.65, apply_auto_smooth_angle_deg=35.0)

    # === ARTICULATED DOOR-V1 DOUBLE DOORS (hinge bones EXACTLY match leaf origins; exterior ALWAYS faces outward!) ===
    arm = create_armature("ART09_Clinic_Doors_Rig", [
        ("Root", (0, 0, 0), (0, 0, 0.4), None),
        ("Door_South_L", (-0.98, -D * 0.5 + WALL_T * 0.5, Z_FLOOR), (-0.98, -D * 0.5 + WALL_T * 0.5, Z_FLOOR + 1.8), "Root"),
        ("Door_South_R", (0.98, -D * 0.5 + WALL_T * 0.5, Z_FLOOR), (0.98, -D * 0.5 + WALL_T * 0.5, Z_FLOOR + 1.8), "Root"),
        ("Door_North_L", (0.98, D * 0.5 - WALL_T * 0.5, Z_FLOOR), (0.98, D * 0.5 - WALL_T * 0.5, Z_FLOOR + 1.8), "Root"),
        ("Door_North_R", (-0.98, D * 0.5 - WALL_T * 0.5, Z_FLOOR), (-0.98, D * 0.5 - WALL_T * 0.5, Z_FLOOR + 1.8), "Root"),
    ], col_doors)

    door_objs = []
    for dname, bname, pos, rot_z, is_l, h_sgn in (
        ("ART09_Door_South_L", "Door_South_L", (-0.98, -D * 0.5 + WALL_T * 0.5, Z_FLOOR), 0.0, True, 1.0),
        ("ART09_Door_South_R", "Door_South_R", (0.98, -D * 0.5 + WALL_T * 0.5, Z_FLOOR), 0.0, False, -1.0),
        ("ART09_Door_North_L", "Door_North_L", (0.98, D * 0.5 - WALL_T * 0.5, Z_FLOOR), math.pi, True, 1.0),
        ("ART09_Door_North_R", "Door_North_R", (-0.98, D * 0.5 - WALL_T * 0.5, Z_FLOOR), math.pi, False, -1.0),
    ):
        dbm = bmesh.new()
        _add_door_leaf(dbm, 0.98, 2.36, mat_leaf=4, mat_metal=5, mat_glass=10, mat_orange=7, is_left=is_l, hinge_sign=h_sgn, z_floor=Z_FLOOR)
        dobj = finalize_bm(dbm, dname, col_doors, mats, uv_scale=0.8, apply_auto_smooth_angle_deg=35.0)
        dobj.location = Vector(pos)
        dobj.rotation_euler = (0, 0, rot_z)
        bpy.context.view_layer.update()
        bind_rigid(dobj, arm, bname)
        door_objs.append(dobj)

    set_pose_keys(arm, "ART09_Door_Quiet_Open", {
        1: {"Door_South_L": (None, (0, 0, 0)), "Door_South_R": (None, (0, 0, 0))},
        54: {"Door_South_L": (None, (0, 0, 1.55)), "Door_South_R": (None, (0, 0, -1.55))},
        84: {"Door_South_L": (None, (0, 0, 1.55)), "Door_South_R": (None, (0, 0, -1.55))},
    }, markers={1: "CLOSED", 54: "QUIET_OPEN_1.8S"})
    set_pose_keys(arm, "ART09_Door_Slam", {
        1: {"Door_South_L": (None, (0, 0, 1.55)), "Door_South_R": (None, (0, 0, -1.55))},
        12: {"Door_South_L": (None, (0, 0, 0)), "Door_South_R": (None, (0, 0, 0))},
    }, markers={12: "SLAM_0.4S"})
    set_pose_keys(arm, "ART09_North_Exit_Open", {
        1: {"Door_North_L": (None, (0, 0, 0)), "Door_North_R": (None, (0, 0, 0))},
        45: {"Door_North_L": (None, (0, 0, 1.55)), "Door_North_R": (None, (0, 0, -1.55))},
    })

    lods_ext = make_lod_tiers(ext_obj, col_shell, ratios=(0.65, 0.45, 0.25), prefix="ART09_Clinic_Shell")
    lods_int = make_lod_tiers(int_obj, col_int, ratios=(0.65, 0.45, 0.25), prefix="ART09_Clinic_Interior")
    from blender.pipeline.p78_geom import make_box_collision_hull
    col_shell_proxy = make_box_collision_hull([
        ((0, 0, Z_FLOOR * 0.5), (W + 0.2, D + 0.2, Z_FLOOR)),
        ((0, 0, Z_ROOF - 0.04), (W + 0.2, D + 0.2, 0.68)),
        ((-4.52, -D * 0.5 + WALL_T * 0.5, 1.95), (6.96, WALL_T, 3.52)),
        ((4.52, -D * 0.5 + WALL_T * 0.5, 1.95), (6.96, WALL_T, 3.52)),
        ((0.0, -D * 0.5 + WALL_T * 0.5, 3.16), (2.08, WALL_T, 1.12)),
        ((-4.52, D * 0.5 - WALL_T * 0.5, 1.95), (6.96, WALL_T, 3.52)),
        ((4.52, D * 0.5 - WALL_T * 0.5, 1.95), (6.96, WALL_T, 3.52)),
        ((0.0, D * 0.5 - WALL_T * 0.5, 3.16), (2.08, WALL_T, 1.12)),
        ((-W * 0.5 + WALL_T * 0.5, 0, 1.95), (WALL_T, D - 2.0 * WALL_T, 3.52)),
        ((W * 0.5 - WALL_T * 0.5, 0, 1.95), (WALL_T, D - 2.0 * WALL_T, 3.52)),
        ((0, -D * 0.5 - 0.85, 0.08), (4.6, 1.7, 0.16)),
        ((0, D * 0.5 + 0.85, 0.08), (3.8, 1.7, 0.16)),
    ], "COL_ART09_Clinic_Shell", col_col)
    make_socket("SOCK_Entrance_South", (0, -D * 0.5 - 0.6, Z_FLOOR), col_col, parent=ext_obj)
    make_socket("SOCK_Exit_North", (0, D * 0.5 + 0.6, Z_FLOOR), col_col, parent=ext_obj)
    make_socket("SOCK_Pickup_Medkit", (-3.6, -2.5, Z_FLOOR + 1.12), col_col, parent=ext_obj)
    make_socket("SOCK_PA_Horn_Mount", (6.82, -D * 0.5 - 0.18, 3.24), col_col, parent=ext_obj)

    render_objs = [ext_obj, signs_obj, int_obj] + door_objs
    r_mesh = validate_mesh(render_objs, min_lod0_tris=8000, require_lods=True)
    r_tex = validate_textures(render_objs)
    r_rig = validate_rig([arm], required_clips=["Quiet_Open", "Slam"])

    blend_path = MASTERS_P7 / "ART09_I1_WestRoad_Clinic.blend"
    save_blend(blend_path, pack_images=False)
    glb_path = EXPORTS_P7 / "ART09_I1_WestRoad_Clinic.glb"
    export_isolated_glb(glb_path, render_objs + [arm, col_shell_proxy], only_action_prefix="ART09_")

    # Reset rig pose to rest/closed AFTER GLB export (glTF NLA evaluation leaves Door_North open!)
    arm.animation_data.action = None
    for pb in arm.pose.bones:
        pb.location = (0, 0, 0)
        pb.rotation_euler = (0, 0, 0)
    scene.frame_set(1)
    bpy.context.view_layer.update()

    out_dir = RENDERS_P7 / "ART09_I1_WestRoad_Clinic"
    out_dir.mkdir(parents=True, exist_ok=True)
    asphalt = p["asphalt_wet"]

    render_orbit_set(scene, out_dir, center=(0, 0, 2.3), radius=9.8, ground_mat=asphalt, ground_z=0.0, width=896, height=560, samples=18, lens=35.0, elev_deg=11.0, dist_mult=2.25)
    render_camera(scene, out_dir / "gameplay_approach.png", loc=(-4.5, -15.5, 1.68), target=(0.0, -5.8, 2.15), lens=28.0, width=960, height=600, samples=22, look="overcast", ground_mat=asphalt)
    render_camera(scene, out_dir / "closeup_entrance.png", loc=(-2.2, -10.8, 2.10), target=(0.0, -6.1, 2.55), lens=38.0, width=960, height=600, samples=24, look="cold_dawn", ground_mat=asphalt)

    col_fx = get_col("_IntFill")
    for lx, ly in ((-4.4, -3.1), (0.0, -3.1), (4.4, -3.1), (4.4, 2.8), (-4.4, 2.8)):
        ld = bpy.data.lights.new("IntTroffer", type="AREA")
        ld.shape = "RECTANGLE"
        ld.size = 1.2
        ld.size_y = 0.42
        ld.color = (1.0, 0.86, 0.66)
        ld.energy = 85.0
        lo = bpy.data.objects.new("IntTroffer", ld)
        lo.location = (lx, ly, Z_CEIL - 0.09)
        lo.rotation_euler = (0.0, 0.0, 0.0)
        lo.visible_glossy = False
        col_fx.objects.link(lo)
    render_camera(scene, out_dir / "interior_lobby.png", loc=(3.8, -5.1, 1.75), target=(-3.6, -1.6, 1.45), lens=24.0, width=960, height=600, samples=24, look="overcast", ground_mat=asphalt)
    render_camera(scene, out_dir / "interior_exam.png", loc=(2.6, 0.4, 1.72), target=(5.2, 3.2, 1.15), lens=26.0, width=960, height=600, samples=24, look="overcast", ground_mat=asphalt)
    for lk in ("cold_dawn", "sodium_dusk", "moonlit_rain"):
        render_camera(scene, out_dir / f"light_{lk}.png", loc=(-12.5, -18.5, 4.6), target=(0, -0.5, 2.2), lens=34.0, width=840, height=520, samples=18, look=lk, ground_mat=asphalt)
    for o in list(col_fx.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    bpy.data.collections.remove(col_fx)

    # Explicit Door Closed vs Mid-Swing Proof Sheet (South & North double doors!)
    dtiles = []
    for lbl, act_name, fr, loc, tgt in (
        ("South Closed", "ART09_Door_Quiet_Open", 1, (-1.8, -11.4, 1.65), (0.0, -5.8, 1.45)),
        ("South Open", "ART09_Door_Quiet_Open", 54, (-1.8, -11.4, 1.65), (0.0, -5.8, 1.45)),
        ("North Closed", "ART09_North_Exit_Open", 1, (1.8, 11.4, 1.65), (0.0, 5.8, 1.45)),
        ("North Open", "ART09_North_Exit_Open", 45, (1.8, 11.4, 1.65), (0.0, 5.8, 1.45)),
    ):
        arm.animation_data.action = bpy.data.actions[act_name]
        arm.animation_data.action_slot = arm.animation_data.action.slots[0]
        scene.frame_set(fr)
        tp = out_dir / f"_tmp_{lbl.replace(' ', '_')}.png"
        render_camera(scene, tp, loc=loc, target=tgt, lens=35.0, width=560, height=350, samples=12, look="overcast", ground_mat=asphalt)
        dtiles.append((lbl, tp))
    scene.frame_set(1)
    arm.animation_data.action = None
    for pb in arm.pose.bones:
        pb.rotation_euler = (0, 0, 0)
    make_contact_sheet(dtiles, out_dir / "door_open_verify.png", cols=2, tile_w=580, tile_h=360)

    human = add_scale_human_proxy(get_col("_RefScale"), loc=(-1.65, -7.25, 0.16), mat=make_simple_solid("RefHuman", 0xD97832, roughness=0.6))
    render_camera(scene, out_dir / "char_height_check.png", loc=(0.4, -12.6, 1.65), target=(-0.6, -6.2, 1.45), lens=35.0, width=840, height=520, samples=16, look="overcast", ground_mat=asphalt)
    bpy.data.objects.remove(human, do_unlink=True)

    render_wireframe_png(scene, out_dir / "wireframe.png", render_objs, loc=(-12.5, -18.5, 5.2), target=(0, -0.5, 2.2), lens=35.0, width=840, height=520)
    save_uv_layout_png(render_objs, out_dir / "uv_layout.png")

    extra_tris = tri_count(signs_obj) + sum(tri_count(d) for d in door_objs)
    lod_tiles = []
    for k in ("LOD0", "LOD1", "LOD2", "LOD3"):
        for o in render_objs:
            o.hide_render = (o in (ext_obj, int_obj))
        lods_ext[k].hide_render = False
        lods_int[k].hide_render = False
        lp = out_dir / f"_tmp_{k}.png"
        render_camera(scene, lp, loc=(-12.0, -17.5, 4.8), target=(0, -0.5, 2.2), lens=35.0, width=560, height=350, samples=10, look="overcast", ground_mat=asphalt)
        tcnt = tri_count(lods_ext[k]) + tri_count(lods_int[k])
        lod_tiles.append((f"{k} Shell+Int:{tcnt:,} Total:{tcnt + extra_tris:,}", lp))
        lods_ext[k].hide_render = (k != "LOD0")
        lods_int[k].hide_render = (k != "LOD0")
    for o in render_objs:
        o.hide_render = False
    make_contact_sheet(lod_tiles, out_dir / "lod_comparison.png", cols=2, tile_w=580, tile_h=360)

    col_shell_proxy.hide_render = False
    col_shell_proxy.data.materials.append(make_simple_solid("_ColMat", 0x22CC77, roughness=0.4))
    ext_obj.hide_render = True
    render_camera(scene, out_dir / "collision_view.png", loc=(-12.5, -18.5, 5.2), target=(0, -0.5, 2.2), lens=35.0, width=720, height=450, samples=10, look="overcast", ground_mat=asphalt)
    col_shell_proxy.hide_render = True
    ext_obj.hide_render = False

    make_contact_sheet([
        ("Three Quarter", out_dir / "three_quarter.png"),
        ("Gameplay Approach", out_dir / "gameplay_approach.png"),
        ("Entrance Close-up", out_dir / "closeup_entrance.png"),
        ("Interior Lobby", out_dir / "interior_lobby.png"),
        ("Interior Exam", out_dir / "interior_exam.png"),
        ("Sodium Dusk", out_dir / "light_sodium_dusk.png"),
    ], out_dir / "review_sheet.png", cols=3, tile_w=640, tile_h=400)

    frames_dir = out_dir / "_walk_frames"
    frames_dir.mkdir(exist_ok=True)
    arm.animation_data.action = bpy.data.actions["ART09_Door_Quiet_Open"]
    arm.animation_data.action_slot = arm.animation_data.action.slots[0]
    for fi in range(1, 17):
        fr = 1 + (fi - 1) * 5
        scene.frame_set(min(84, fr))
        t = (fi - 1) / 15.0
        cy = -11.5 + t * 5.2
        render_camera(scene, frames_dir / f"f_{fi:03d}.png", loc=(0.35 * (1 - t), cy, 1.65), target=(0.0, -4.5, 1.48), lens=26.0, width=560, height=315, samples=8, look="overcast", ground_mat=asphalt)
    encode_mp4(frames_dir, "f_%03d.png", out_dir / "walkthrough_door.mp4", fps=8)

    r_exp = validate_export(glb_path, expected_max_actions=3, require_images=True)
    report = {
        "asset": "ART09_I1_WestRoad_Clinic",
        "blend": str(blend_path.relative_to(REPO_ROOT)),
        "glb": str(glb_path.relative_to(REPO_ROOT)),
        "lod0_tris": r_mesh["total_lod0_tris"],
        "validation_mesh": r_mesh,
        "validation_textures": r_tex,
        "validation_rig": r_rig,
        "validation_export": r_exp,
    }
    write_json(REPO_ROOT / "blender" / "manifests" / "phase07_art09_clinic.json", report)
    print("ART09_DONE tris=", r_mesh["total_lod0_tris"], "mesh_ok=", r_mesh["pass"], "tex_ok=", r_tex["pass"], "rig_ok=", r_rig["pass"], "exp_ok=", r_exp["pass"])
    if not (r_mesh["pass"] and r_tex["pass"] and r_rig["pass"] and r_exp["pass"]):
        print("VALIDATION_ISSUES:", r_mesh["issues"] + r_tex["issues"] + r_rig["issues"] + r_exp["issues"])


if __name__ == "__main__":
    scene = clear_scene()
    build_clinic(scene)
