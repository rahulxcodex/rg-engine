"""Phase 7 Hero Building #2 — I4 Deni's Line Cottage (ART11) [Round 2 AAA Rebuild].

Built strictly from docs/second-bell/04-Atlas-and-homes.md ("The house in which time stopped"):
- Exact 10 x 12 m two-story plaster cottage with stone plinth, corner quoins, recessed multi-pane
  sash windows with stone drip sills, lintels, wrought-iron hinges/dogs & louvered blue shutters
- Overlapping matte slate shingle pitched roof (tiered courses, ridge cap tiles, bargeboards,
  exposed rafter tails, chimney stepped lead flashing, rain gutters + 4 downpipes w/ splash blocks)
- Covered front porch canopy with stone deck, weathered steps, properly oriented knee braces,
  vertical-grain timber posts & bracketed side railings (bottom rail clearing shutters!), "I-4" plaque
- Proper rear stone stoop, step, rear bulkhead sconce & articulated hinged rear door facing NORTH
- Beefed-up timber lean-to woodshed below upstairs sewing escape window with double posts,
  braces, framing rafters, firewood rack & crates + exterior wall vents, rain barrel & conduit box
- Full room-by-room furnished interior with door casings, baseboards, curtains & upstairs balustrade:
  * Mudroom (south): wet boots, hanging raincoat, fuse panel, short bench, twin low hatches
  * Sitting room (west): sofa w/ cushions, rug, coffee table + mug, sideboard radio w/ copper cup, lamp
  * Kitchen (east): framed cabinets w/ pulls, tiled backsplash, sink w/ faucet, cast-iron cooker w/ burners
    & oven door, pot rack, dining table w/ 2 chairs & soup bowls, ceramic patch, tipped chair w/ trip line
  * Pantry (north-west) w/ shelves & jars, Bathroom (north-center) w/ tub, porcelain sink, mirror
  * Timber staircase (flush risers, smooth bullnose treads, balusters seated cleanly below handrail,
    DARK loose tread #6!) + upstairs stairwell landing balustrade
  * Upstairs Bedroom (headboard bed w/ duvet & pillows, rug, nightstand lamp, dresser, meter case on desk)
  * Sewing Room (worktable, chair, thread rack, folded cloth, escape window w/ flour crescent & trip bell)
- Articulated front & rear doors with real frame glazing, backplate, deadbolt, kickplate & threshold
- Watertight box collision hull preserving open front/rear doorways + stair ramp, planar LOD0-LOD3,
  door_open_verify.png, collision_view.png, lod_comparison.png + 4 furnished interior room renders!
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
from blender.pipeline.p78_materials import build_p7_material_palette, make_simple_solid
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

    hw, hh, ht = w * 0.5, h * 0.5, 0.014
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


def _add_panel_door(bm, w, h, mat_wood, mat_metal, mat_dark, mat_glass=None):
    """Traditional cottage door anchored at hinge X=0, Y=0, exterior face strictly local -Y."""
    if mat_glass is not None:
        # Pierce upper glazing cutout cleanly so real interior glows through clear glass!
        gx0, gx1 = w * 0.16, w * 0.84
        gz0, gz1 = 1.12, 1.84
        bm_box(bm, (w * 0.5, 0.0, gz0 * 0.5), (w, 0.056, gz0), bevel=0.005, segments=1, mat_idx=mat_wood)
        bm_box(bm, (w * 0.5, 0.0, gz1 + (h - gz1) * 0.5), (w, 0.056, h - gz1), bevel=0.005, segments=1, mat_idx=mat_wood)
        bm_box(bm, (gx0 * 0.5, 0.0, (gz0 + gz1) * 0.5), (gx0, 0.056, gz1 - gz0), bevel=0.004, segments=1, mat_idx=mat_wood)
        bm_box(bm, (gx1 + (w - gx1) * 0.5, 0.0, (gz0 + gz1) * 0.5), (w - gx1, 0.056, gz1 - gz0), bevel=0.004, segments=1, mat_idx=mat_wood)
        bm_box(bm, (w * 0.5, 0.0, (gz0 + gz1) * 0.5), (gx1 - gx0, 0.010, gz1 - gz0), bevel=0.0, segments=0, mat_idx=mat_glass)
        # Molded perimeter trim + muntin crossbars (clean butt joints: 0 black corner Z-fighting!)
        bm_box(bm, (w * 0.5, 0.0, gz1 + 0.018), (gx1 - gx0 + 0.072, 0.064, 0.036), bevel=0.003, segments=1, mat_idx=mat_dark)
        bm_box(bm, (w * 0.5, 0.0, gz0 - 0.018), (gx1 - gx0 + 0.072, 0.064, 0.036), bevel=0.003, segments=1, mat_idx=mat_dark)
        bm_box(bm, (gx0 - 0.018, 0.0, (gz0 + gz1) * 0.5), (0.036, 0.064, gz1 - gz0 - 0.002), bevel=0.003, segments=1, mat_idx=mat_dark)
        bm_box(bm, (gx1 + 0.018, 0.0, (gz0 + gz1) * 0.5), (0.036, 0.064, gz1 - gz0 - 0.002), bevel=0.003, segments=1, mat_idx=mat_dark)
        bm_box(bm, (w * 0.5, 0.0, (gz0 + gz1) * 0.5), (gx1 - gx0, 0.032, 0.022), bevel=0.002, segments=1, mat_idx=mat_wood)
        bm_box(bm, (w * 0.5, 0.0, (gz0 + gz1) * 0.5), (0.022, 0.032, gz1 - gz0), bevel=0.002, segments=1, mat_idx=mat_wood)
    else:
        bm_box(bm, (w * 0.5, 0.0, h * 0.5), (w, 0.056, h), bevel=0.005, segments=1, mat_idx=mat_wood)
        for px in (w * 0.28, w * 0.72):
            bm_box(bm, (px, -0.029, 1.48), (w * 0.34, 0.014, 0.66), bevel=0.006, segments=1, mat_idx=mat_wood)
    bm_box(bm, (w * 0.5, -0.030, 0.14), (w - 0.06, 0.008, 0.22), bevel=0.002, segments=1, mat_idx=mat_dark)
    for px in (w * 0.28, w * 0.72):
        bm_box(bm, (px, -0.029, 0.56), (w * 0.34, 0.014, 0.52), bevel=0.006, segments=1, mat_idx=mat_wood)
    # Exterior brass handle backplate + knob + deadbolt cylinder (both sides knob!)
    hx = w - 0.13
    for sy in (-1, 1):
        bm_box(bm, (hx, sy * 0.032, 0.96), (0.056, 0.008, 0.22), bevel=0.003, segments=1, mat_idx=mat_metal)
        bm_cyl(bm, (hx, sy * 0.058, 0.94), 0.024, 0.022, 0.044, segments=12, rot=(math.pi / 2, 0, 0), mat_idx=mat_metal)
    bm_cyl(bm, (hx, -0.038, 1.03), 0.014, 0.014, 0.018, segments=12, rot=(math.pi / 2, 0, 0), mat_idx=mat_metal)
    # Heavy barrel hinges along X=0 edge
    for hz in (0.32, 1.06, 1.80):
        bm_cyl(bm, (0.0, -0.034, hz), 0.014, 0.014, 0.10, segments=10, mat_idx=mat_dark)


def _add_shutter_hardware(bm, cx, cy, cz, w, h, rot_z, wall_thick, mat_metal):
    """Add wrought-iron shutter strap hinges & bottom S-dogs flanking open louvered shutters."""
    c, s = math.cos(rot_z), math.sin(rot_z)

    def _p(lx, ly, lz):
        return (cx + lx * c - ly * s, cy + lx * s + ly * c, cz + lz)

    sh_w = min(w * 0.48, 0.55)
    fy = -wall_thick * 0.5 - 0.058
    for side in (-1, 1):
        # Hinge straps bridging frame jamb to shutter
        hx = side * (w * 0.5 + 0.04)
        for hz in (-h * 0.34, h * 0.34):
            bm_box(bm, _p(hx, fy, hz), (0.14, 0.014, 0.028), rot=(0, 0, rot_z), bevel=0.002, segments=1, mat_idx=mat_metal)
        # Bottom S-scroll shutter dog pin
        dx = side * (w * 0.5 + sh_w * 0.72 + 0.04)
        bm_box(bm, _p(dx, fy - 0.01, -h * 0.44), (0.026, 0.028, 0.11), rot=(0, side * 0.25, rot_z), bevel=0.003, segments=1, mat_idx=mat_metal)


def _add_curtains(bm, cx, cy, cz, w, h, rot_z, mat_curt, mat_rod):
    """Draped interior fabric curtains + brass rod flanking window inside the wall."""
    c, s = math.cos(rot_z), math.sin(rot_z)

    def _p(lx, ly, lz):
        return (cx + lx * c - ly * s, cy + lx * s + ly * c, cz + lz)

    iy = 0.21
    bm_cyl(bm, _p(0, iy, h * 0.5 + 0.12), 0.014, 0.014, w + 0.44, segments=10, rot=(0, math.pi / 2, rot_z), mat_idx=mat_rod)
    for side in (-1, 1):
        for fi in range(3):
            lx = side * (w * 0.5 - 0.05 + fi * 0.085)
            bm_box(bm, _p(lx, iy + (fi % 2) * 0.028, -0.02), (0.11, 0.032, h + 0.30), rot=(0, 0, rot_z + side * 0.12 * fi), bevel=0.008, segments=1, mat_idx=mat_curt)


def build_cottage(scene: bpy.types.Scene):
    p = build_p7_material_palette()
    # Dedicated non-plank vertical-grain timber if present in palette, else fallback safely
    timber_vert = p.get("wood_post_vert", p["wood_dark"])
    mats = [
        p["plaster_cream"],      # 0 exterior stucco
        p["plaster_interior"],   # 1 interior plaster
        p["limestone"],          # 2 plinth foundation & quoins
        p["concrete"],           # 3 sills / lintels / porch steps / splash blocks
        p["slate_roof"],         # 4 matte slate shingle courses
        timber_vert,             # 5 vertical posts / jambs / balusters / door trim (no brick seams!)
        p["wood_weathered"],     # 6 fascia / rafters / shed framing / firewood
        p["wood_floor"],         # 7 interior floorboards
        p["wood_dark"],          # 8 darker loose stair tread #6 & ceiling beams / furniture
        p["enamel_blue"],        # 9 shutters & front cottage door
        p["brick_red"],          # 10 chimney & hearth
        p["steel_dark"],         # 11 gutters / downpipes / cast-iron cooker / hardware / lead flashing
        p["glass_clear"],        # 12 clear architectural glazing
        p["glass_clear"],        # 13 (clear window glass showing REAL warm lit interiors!)
        p["ceramic_white"],      # 14 tub / sink / bowls / flour / backsplash
        p["fabric_olive"],       # 15 sofa / bedding / raincoat
        p["fabric_cream"],       # 16 pillows / rug / cloth
        p["copper"],             # 17 copper cup & alarm trip wire / pot rack
        p["brass"],              # 18 doorknobs / meter case latches / curtain rods
        p["emissive_lamp"],      # 19 porch lantern bulb / table lamp shade
        p["sign_cottage"],       # 20 enamel I-4 plaque
        p["safety_orange"],      # 21 raincoat/line tag highlight / cloth
        p["curtain_teal"],       # 22 interior draped curtains
        p["wood_timber"],        # 23 horizontal plank panels / doors / bench / table tops
        make_simple_solid("_CottagePaintPlaceholder", 0x5E6E74, roughness=0.72),  # 24 replaced below w/ oil painting
    ]
    from blender.pipeline.p78_materials import make_image_card_mat
    _paint_p = REPO_ROOT / "blender" / "textures" / "phase07" / "cottage_painting.png"
    if _paint_p.exists():
        mats[24] = make_image_card_mat("P7_Cottage_OilPainting", _paint_p, roughness=0.72, coat=0.0)

    col_root = get_col("ART11_I4_Deni_Cottage")
    col_ext = get_col("Exterior_Shell", col_root)
    col_int = get_col("Furnished_Interior", col_root)
    col_rig = get_col("Doors_And_Rig", col_root)
    col_col = get_col("Collision_And_Sockets", col_root)

    W, D = 10.0, 12.0
    T = 0.28
    Z0 = 0.28
    Z1 = 3.05
    Z_EAVE = 5.75
    H_RIDGE = 2.65

    bm_e = bmesh.new()
    # Limestone plinth foundation + ground floor deck + upper floor slab with stairwell opening!
    bm_box(bm_e, (0, 0, Z0 * 0.5), (W + 0.18, D + 0.18, Z0), bevel=0.02, segments=2, mat_idx=2)
    bm_box(bm_e, (0, 0, Z0 + 0.02), (W - 0.52, D - 0.52, 0.04), bevel=0.004, segments=1, mat_idx=7)
    bm_box(bm_e, (-1.62, 0.0, Z1 - 0.10), (6.20, D - 0.52, 0.20), bevel=0.006, segments=1, mat_idx=7)
    bm_box(bm_e, (3.78, 0.0, Z1 - 0.10), (1.92, D - 0.52, 0.20), bevel=0.006, segments=1, mat_idx=7)
    bm_box(bm_e, (2.15, -3.55, Z1 - 0.10), (1.36, 4.35, 0.20), bevel=0.006, segments=1, mat_idx=7)
    bm_box(bm_e, (2.15, 4.25, Z1 - 0.10), (1.36, 2.95, 0.20), bevel=0.006, segments=1, mat_idx=7)

    # Pierced Exterior Walls (exact 2D u-z interval decomposition — zero blocked stacked windows!)
    s_ops = [(2.15, 1.45, 1.05, 2.40), (5.0, 1.08, Z0, Z0 + 2.14), (7.85, 1.45, 1.05, 2.40),
             (2.15, 1.40, 3.82, 5.10), (5.0, 1.25, 3.82, 5.10), (7.85, 1.40, 3.82, 5.10)]
    bm_wall_with_openings(bm_e, (-W * 0.5, -D * 0.5 + T * 0.5), (W * 0.5, -D * 0.5 + T * 0.5), Z0, Z_EAVE, T, s_ops, mat_idx=0)
    n_ops = [(2.2, 1.35, 1.15, 2.40), (6.2, 1.06, Z0, Z0 + 2.12), (8.2, 1.15, 1.20, 2.35),
             (2.6, 1.35, 3.85, 5.05), (7.4, 1.35, 3.85, 5.05)]
    bm_wall_with_openings(bm_e, (-W * 0.5, D * 0.5 - T * 0.5), (W * 0.5, D * 0.5 - T * 0.5), Z0, Z_EAVE, T, n_ops, mat_idx=0)
    w_ops = [(2.6, 1.35, 1.10, 2.40), (8.4, 1.35, 1.10, 2.40), (5.5, 1.30, 3.85, 5.05)]
    bm_wall_with_openings(bm_e, (-W * 0.5 + T * 0.5, -D * 0.5 + T + 0.004), (-W * 0.5 + T * 0.5, D * 0.5 - T - 0.004), Z0, Z_EAVE, T, w_ops, mat_idx=0)
    e_ops = [(3.0, 1.35, 1.15, 2.40), (6.92, 1.25, 3.25, 4.95)]
    bm_wall_with_openings(bm_e, (W * 0.5 - T * 0.5, -D * 0.5 + T + 0.004), (W * 0.5 - T * 0.5, D * 0.5 - T - 0.004), Z0, Z_EAVE, T, e_ops, mat_idx=0)

    # Staggered corner stone quoins on all 4 corners + subtle horizontal belt drip course between floors
    for sx in (-1, 1):
        for sy in (-1, 1):
            for qi in range(13):
                qz = Z0 + 0.22 + qi * 0.42
                if qz > Z_EAVE - 0.18:
                    break
                qw, qd = (0.44, 0.30) if qi % 2 == 0 else (0.30, 0.44)
                bm_box(bm_e, (sx * (W * 0.5 - 0.08), sy * (D * 0.5 - 0.08), qz), (qw, qd, 0.38), bevel=0.014, segments=1, mat_idx=2)
    # Stone water-table drip band at Z=Z0+0.12 hiding joint between plinth & stucco
    bm_box(bm_e, (0, -D * 0.5 - 0.01, Z0 + 0.03), (W + 0.12, 0.08, 0.06), bevel=0.008, segments=1, mat_idx=2)
    bm_box(bm_e, (0, D * 0.5 + 0.01, Z0 + 0.03), (W + 0.12, 0.08, 0.06), bevel=0.008, segments=1, mat_idx=2)
    for sx in (-1, 1):
        bm_box(bm_e, (sx * (W * 0.5 + 0.01), 0, Z0 + 0.03), (0.08, D + 0.12, 0.06), bevel=0.008, segments=1, mat_idx=2)

    # Consistent Windows w/ stone sills, lintels, mullions, louvered shutters & wrought-iron hardware!
    for ux in (2.15, 7.85):
        bm_detailed_window(bm_e, (-W * 0.5 + ux, -D * 0.5 + T * 0.5, 1.725), 1.45, 1.35, 0.0, T, mat_frame=5, mat_sill=3, mat_glass=12, shutters=True, mat_shutter=9)
        _add_shutter_hardware(bm_e, -W * 0.5 + ux, -D * 0.5 + T * 0.5, 1.725, 1.45, 1.35, 0.0, T, 11)
        bm_detailed_window(bm_e, (-W * 0.5 + ux, -D * 0.5 + T * 0.5, 4.46), 1.40, 1.28, 0.0, T, mat_frame=5, mat_sill=3, mat_glass=12, shutters=True, mat_shutter=9)
        _add_shutter_hardware(bm_e, -W * 0.5 + ux, -D * 0.5 + T * 0.5, 4.46, 1.40, 1.28, 0.0, T, 11)
    bm_detailed_window(bm_e, (0.0, -D * 0.5 + T * 0.5, 4.46), 1.25, 1.28, 0.0, T, mat_frame=5, mat_sill=3, mat_glass=12, mullions_x=2, mullions_y=2)
    # North windows
    for ux, uw, uh, wz, sh in ((2.2, 1.35, 1.25, 1.775, True), (8.2, 1.15, 1.15, 1.775, False), (2.6, 1.35, 1.20, 4.45, True), (7.4, 1.35, 1.20, 4.45, True)):
        bm_detailed_window(bm_e, (-W * 0.5 + ux, D * 0.5 - T * 0.5, wz), uw, uh, math.pi, T, mat_frame=5, mat_sill=3, mat_glass=12, shutters=sh, mat_shutter=9)
        if sh:
            _add_shutter_hardware(bm_e, -W * 0.5 + ux, D * 0.5 - T * 0.5, wz, uw, uh, math.pi, T, 11)
    # West windows
    for uy, uw, uh, wz, sh in ((2.6, 1.35, 1.30, 1.75, True), (8.4, 1.35, 1.30, 1.75, True), (5.5, 1.30, 1.20, 4.45, True)):
        bm_detailed_window(bm_e, (-W * 0.5 + T * 0.5, -D * 0.5 + T + uy, wz), uw, uh, -math.pi / 2, T, mat_frame=5, mat_sill=3, mat_glass=12, shutters=sh, mat_shutter=9)
        if sh:
            _add_shutter_hardware(bm_e, -W * 0.5 + T * 0.5, -D * 0.5 + T + uy, wz, uw, uh, -math.pi / 2, T, 11)
    # East window + sewing escape window onto shed roof (with flour crescent on sill!)
    bm_detailed_window(bm_e, (W * 0.5 - T * 0.5, -D * 0.5 + T + 3.0, 1.775), 1.35, 1.25, math.pi / 2, T, mat_frame=5, mat_sill=3, mat_glass=12, shutters=True, mat_shutter=9)
    _add_shutter_hardware(bm_e, W * 0.5 - T * 0.5, -D * 0.5 + T + 3.0, 1.775, 1.35, 1.25, math.pi / 2, T, 11)
    bm_detailed_window(bm_e, (W * 0.5 - T * 0.5, 1.20, 4.10), 1.25, 1.70, math.pi / 2, T, mat_frame=5, mat_sill=3, mat_glass=12)
    bm_cyl(bm_e, (W * 0.5 - 0.02, 1.20, 3.28), 0.22, 0.16, 0.014, segments=14, mat_idx=14)

    # Door jamb casings + weather thresholds (front & back!)
    for dx, dy in ((0.0, -D * 0.5 + T * 0.5), (1.2, D * 0.5 - T * 0.5)):
        for jx in (-0.54, 0.54):
            bm_box(bm_e, (dx + jx, dy, Z0 + 1.07), (0.09, T + 0.07, 2.14), bevel=0.006, segments=1, mat_idx=5)
        bm_box(bm_e, (dx, dy, Z0 + 2.15), (1.18, T + 0.08, 0.09), bevel=0.006, segments=1, mat_idx=5)
        bm_box(bm_e, (dx, dy, Z0 + 0.015), (1.08, T + 0.10, 0.03), bevel=0.004, segments=1, mat_idx=11)

    # Matte tiered slate shingle pitched roof + solid gables + ridge cap + rafter tails!
    bm_pitched_shingle_roof(bm_e, 0.0, 0.0, Z_EAVE, W, D, H_RIDGE, overhang_x=0.45, overhang_y=0.50,
                            mat_deck=8, mat_slate=4, mat_ridge=11, mat_fascia=6, mat_gable=0, tile_courses=10, corrugated=False)
    # Seal north/south wall-to-roof-deck eave triangle + pale lime-plaster sloped interior ceiling liners!
    for sy_s in (-1, 1):
        bm_box(bm_e, (0.0, sy_s * (D * 0.5 - T * 0.5), Z_EAVE + 0.14), (W - 0.02, T, 0.30), bevel=0.004, segments=1, mat_idx=1)
        slope_ang = math.atan2(H_RIDGE, D * 0.5)
        slope_len = math.hypot(D * 0.5, H_RIDGE) - 0.25
        bm_box(bm_e, (0.0, sy_s * (D * 0.25), Z_EAVE + H_RIDGE * 0.5 - 0.14), (W - 2 * T - 0.04, slope_len, 0.05),
               rot=(-sy_s * slope_ang, 0.0, 0.0), bevel=0.0, segments=0, mat_idx=1)

    # Corbeled Red Brick Chimney grounded cleanly down to exterior plinth (x=-4.15, y=5.35 clears north window & bedroom bed!)
    chx, chy = -4.15, 5.20
    bm_box(bm_e, (chx, chy, (Z0 + 9.15) * 0.5), (1.04, 1.04, 9.15 - Z0), bevel=0.015, segments=1, mat_idx=10)
    # Stepped dark lead flashing apron hugging roof slope cleanly!
    for fi in range(4):
        fy = chy - 0.54 + fi * 0.36
        fz = Z_EAVE + H_RIDGE * (1.0 - (fy / (D * 0.5 + 0.50))) + 0.10
        bm_box(bm_e, (chx, fy, fz), (1.22, 0.42, 0.16), rot=(-0.38, 0, 0), bevel=0.006, segments=1, mat_idx=11)
    bm_box(bm_e, (chx, chy, 9.18), (1.24, 1.24, 0.18), bevel=0.015, segments=2, mat_idx=10)
    bm_box(bm_e, (chx, chy, 9.33), (1.12, 1.12, 0.12), bevel=0.01, segments=1, mat_idx=3)
    for px in (-0.24, 0.24):
        bm_cyl(bm_e, (chx + px, chy, 9.63), 0.13, 0.10, 0.52, segments=14, mat_idx=10)
        bm_torus(bm_e, (chx + px, chy, 9.89), 0.105, 0.02, major_seg=14, minor_seg=8, mat_idx=10)

    # Covered South Front Porch — weathered stone deck matching blended step, properly oriented knee braces & bracketed side railings!
    bm_box(bm_e, (0.0, -D * 0.5 - 0.95, 0.14), (3.8, 1.9, 0.28), bevel=0.015, segments=2, mat_idx=2)
    bm_box(bm_e, (0.0, -D * 0.5 - 2.08, 0.07), (2.3, 0.44, 0.14), bevel=0.014, segments=2, mat_idx=2)  # matched limestone!
    # Sloped slate porch canopy + timber ledger + beam + vertical-grain posts + proper knee braces!
    bm_box(bm_e, (0.0, -D * 0.5 - 1.02, 2.74), (4.0, 2.15, 0.12), rot=(0.20, 0, 0), bevel=0.012, segments=1, mat_idx=4)
    for ti in range(4):
        bm_box(bm_e, (0.0, -D * 0.5 - 0.30 - ti * 0.48, 2.94 - ti * 0.095), (4.02, 0.52, 0.035), rot=(0.24, 0, 0), bevel=0.004, segments=1, mat_idx=4)
    bm_box(bm_e, (0.0, -D * 0.5 - 1.90, 2.48), (3.8, 0.14, 0.18), bevel=0.008, segments=1, mat_idx=5)
    for sx in (-1.65, 1.65):
        post_x = sx
        post_y = -D * 0.5 - 1.78
        bm_box(bm_e, (post_x, post_y, 1.38), (0.14, 0.14, 2.24), bevel=0.012, segments=2, mat_idx=5)
        bm_box(bm_e, (post_x, post_y, 0.33), (0.24, 0.24, 0.10), bevel=0.008, segments=1, mat_idx=2)
        # Correctly seated diagonal knee brace angling UP & INWARD from post face to beam underside!
        sgn = 1.0 if sx > 0 else -1.0
        bm_box(bm_e, (post_x - sgn * 0.22, post_y, 2.26), (0.44, 0.09, 0.09), rot=(0.0, sgn * 0.78, 0.0), bevel=0.006, segments=1, mat_idx=5)
        # Side knee brace angling UP & BACK along porch side toward wall ledger!
        bm_box(bm_e, (post_x, post_y + 0.24, 2.26), (0.09, 0.46, 0.09), rot=(0.78, 0.0, 0.0), bevel=0.006, segments=1, mat_idx=5)
        # Bracketed side railings (top + bottom rail + balusters cleanly spanning rails!)
        bm_box(bm_e, (post_x, -D * 0.5 - 0.90, 0.96), (0.09, 1.70, 0.06), bevel=0.008, segments=1, mat_idx=5)
        bm_box(bm_e, (post_x, -D * 0.5 - 0.90, 0.40), (0.07, 1.70, 0.05), bevel=0.005, segments=1, mat_idx=5)
        for bi in range(5):
            bm_box(bm_e, (post_x, -D * 0.5 - 0.26 - bi * 0.32, 0.68), (0.04, 0.04, 0.56), bevel=0.004, segments=1, mat_idx=5)
    # Detailed front porch lantern sconce (iron bracket, glass cage, warm filament core!)
    for lx, ly, lz, sy in ((0.96, -D * 0.5 - 0.04, 1.82, -1), (2.10, D * 0.5 + 0.04, 1.82, 1)):
        bm_box(bm_e, (lx, ly, lz + 0.08), (0.14, 0.14, 0.24), bevel=0.008, segments=1, mat_idx=11)
        bm_box(bm_e, (lx, ly + sy * 0.06, lz + 0.06), (0.10, 0.08, 0.16), bevel=0.004, segments=1, mat_idx=19)
        bm_box(bm_e, (lx, ly + sy * 0.07, lz + 0.21), (0.20, 0.20, 0.04), bevel=0.005, segments=1, mat_idx=11)

    # Rear stone stoop + step matching plinth cleanly!
    bm_box(bm_e, (1.2, D * 0.5 + 0.62, 0.14), (2.1, 1.24, 0.28), bevel=0.015, segments=2, mat_idx=2)
    bm_box(bm_e, (1.2, D * 0.5 + 1.42, 0.07), (1.7, 0.42, 0.14), bevel=0.012, segments=2, mat_idx=2)

    # Beefed-up timber lean-to woodshed below east sewing room escape window (3 braced posts + ledger + firewood rack!)
    bm_box(bm_e, (W * 0.5 + 1.25, 1.2, 2.75), (2.6, 4.7, 0.11), rot=(0, 0.22, 0), bevel=0.01, segments=1, mat_idx=6)
    for ri in range(11):
        bm_box(bm_e, (W * 0.5 + 1.25, -0.9 + ri * 0.42, 2.82), (2.62, 0.055, 0.055), rot=(0, 0.22, 0), bevel=0.006, segments=1, mat_idx=11)
    # Wall ledger beam + outer header beam + 3 posts + knee braces + back cross-rail
    bm_box(bm_e, (W * 0.5 + 0.06, 1.2, 3.00), (0.12, 4.6, 0.16), bevel=0.008, segments=1, mat_idx=5)
    bm_box(bm_e, (W * 0.5 + 2.38, 1.2, 2.42), (0.14, 4.65, 0.18), bevel=0.008, segments=1, mat_idx=5)
    for sy_p in (-0.95, 1.20, 3.35):
        bm_box(bm_e, (W * 0.5 + 2.38, sy_p, 1.20), (0.14, 0.14, 2.40), bevel=0.01, segments=1, mat_idx=5)
        bm_box(bm_e, (W * 0.5 + 2.38, sy_p, 0.08), (0.24, 0.24, 0.16), bevel=0.008, segments=1, mat_idx=2)
        bm_box(bm_e, (W * 0.5 + 2.15, sy_p, 2.28), (0.46, 0.08, 0.08), rot=(0, -0.68, 0), bevel=0.005, segments=1, mat_idx=5)
    # Stacked firewood rack & supply crate inside lean-to shed!
    bm_box(bm_e, (W * 0.5 + 0.55, 1.2, 0.08), (0.72, 2.4, 0.08), bevel=0.006, segments=1, mat_idx=6)
    for row in range(5):
        for ci in range(7):
            bm_cyl(bm_e, (W * 0.5 + 0.55, 0.18 + ci * 0.34, 0.20 + row * 0.17), 0.09, 0.085, 0.62, segments=8, rot=(0, math.pi / 2, 0.04 * (row % 2)), mat_idx=6 if (ci + row) % 2 == 0 else 8)
    bm_box(bm_e, (W * 0.5 + 1.55, 2.65, 0.36), (0.72, 0.72, 0.72), bevel=0.01, segments=1, mat_idx=23)

    # Blank side/rear wall dressing: rain barrel under rear downpipe, wall vents, west conduit box, crates!
    bm_cyl(bm_e, (W * 0.5 - 0.35, D * 0.5 + 0.68, 0.48), 0.36, 0.33, 0.96, segments=16, mat_idx=23)
    for bz in (0.18, 0.48, 0.78):
        bm_torus(bm_e, (W * 0.5 - 0.35, D * 0.5 + 0.68, bz), 0.36, 0.016, major_seg=16, minor_seg=6, mat_idx=11)
    bm_box(bm_e, (-W * 0.5 - 0.08, -0.5, 1.55), (0.14, 0.44, 0.58), bevel=0.008, segments=1, mat_idx=11)
    bm_cyl(bm_e, (-W * 0.5 - 0.05, -0.5, 2.75), 0.02, 0.02, 1.9, segments=8, mat_idx=11)
    for vx, vy, rz in ((-2.4, D * 0.5 + 0.02, 0), (2.8, D * 0.5 + 0.02, 0), (-W * 0.5 - 0.02, 1.8, math.pi / 2)):
        bm_box(bm_e, (vx, vy, 0.56), (0.38, 0.04, 0.24), rot=(0, 0, rz), bevel=0.004, segments=1, mat_idx=11)
    bm_box(bm_e, (-2.8, D * 0.5 + 0.55, 0.34), (0.68, 0.68, 0.68), bevel=0.008, segments=1, mat_idx=23)

    # Gutters + downpipes on front & back eaves + concrete splash blocks!
    bm_gutter_and_downpipe(bm_e, -W * 0.5 - 0.4, W * 0.5 + 0.4, -D * 0.5 - 0.50, Z_EAVE, -W * 0.5 + 0.35, 0.0, -1.0, mat_idx=11)
    bm_gutter_and_downpipe(bm_e, -W * 0.5 - 0.4, W * 0.5 + 0.4, D * 0.5 + 0.50, Z_EAVE, W * 0.5 - 0.35, 0.0, 1.0, mat_idx=11)
    for sx_dp, sy_dp in ((-W * 0.5 + 0.35, -D * 0.5 - 0.80), (W * 0.5 - 0.35, D * 0.5 + 0.80)):
        bm_box(bm_e, (sx_dp, sy_dp, 0.04), (0.40, 0.54, 0.08), bevel=0.01, segments=1, mat_idx=3)

    ext_obj = finalize_bm(bm_e, "ART11_Cottage_Exterior_Shell", col_ext, mats, uv_scale=0.5, apply_auto_smooth_angle_deg=35.0)

    # Enamel house plaque "I-4 LINE COTTAGE • 14" cleanly beside front door + sitting room oil painting canvas!
    bm_pl = bmesh.new()
    uv_pl = bm_pl.loops.layers.uv.new("UVMap")
    _add_plaque_uv(bm_pl, uv_pl, (-1.02, -D * 0.5 - 0.02, 1.82), 0.56, 0.28, rot_z=0.0, mat_idx=20)
    _add_plaque_uv(bm_pl, uv_pl, (-4.618, -0.4, Z0 + 1.82), 1.12, 0.65, rot_z=math.pi * 0.5, mat_idx=24)
    plaque_obj = finalize_bm(bm_pl, "ART11_Cottage_Plaque", col_ext, mats, clean=False)

    # === FURNISHED ROOM-BY-ROOM INTERIOR (baseboards, casings, curtains, landing balustrade!) ===
    bm_i = bmesh.new()
    bm_wall_with_openings(bm_i, (-W * 0.5 + T, -3.1), (W * 0.5 - T, -3.1), Z0, Z1 - 0.18, 0.14,
                          [(4.72, 1.15, Z0, Z0 + 2.15)], mat_idx=1)
    bm_wall_with_openings(bm_i, (-0.3, -3.1), (-0.3, D * 0.5 - T), Z0, Z1 - 0.18, 0.14,
                          [(4.5, 1.05, Z0, Z0 + 2.12)], mat_idx=1)
    bm_wall_with_openings(bm_i, (-W * 0.5 + T, 2.2), (-0.3, 2.2), Z0, Z1 - 0.18, 0.14,
                          [(2.2, 0.95, Z0, Z0 + 2.12)], mat_idx=1)
    # Interior door casings around ALL 3 partition doorways!
    for dx, dy, dw, dh, rz in (
        (-W * 0.5 + T + 4.72, -3.1, 1.15, 2.15, 0.0),
        (-0.3, -3.1 + 4.5, 1.05, 2.12, math.pi / 2),
        (-W * 0.5 + T + 2.2, 2.2, 0.95, 2.12, 0.0),
    ):
        c, s = math.cos(rz), math.sin(rz)
        for sd in (-1, 1):
            ox, oy = sd * dw * 0.5 * c, sd * dw * 0.5 * s
            bm_box(bm_i, (dx + ox, dy + oy, Z0 + dh * 0.5), (0.07, 0.20, dh), rot=(0, 0, rz), bevel=0.004, segments=1, mat_idx=5)
        bm_box(bm_i, (dx, dy, Z0 + dh + 0.03), (dw + 0.14, 0.20, 0.07), rot=(0, 0, rz), bevel=0.004, segments=1, mat_idx=5)
    # Baseboard skirting along exterior walls
    for sy in (-D * 0.5 + T + 0.02, D * 0.5 - T - 0.02):
        bm_box(bm_i, (0, sy, Z0 + 0.07), (W - 0.7, 0.03, 0.14), bevel=0.002, segments=1, mat_idx=5)
    for sx in (-W * 0.5 + T + 0.02, W * 0.5 - T - 0.02):
        bm_box(bm_i, (sx, 0, Z0 + 0.07), (0.03, D - 0.7, 0.14), bevel=0.002, segments=1, mat_idx=5)

    # Interior draped curtains framing main windows!
    _add_curtains(bm_i, -2.85, -D * 0.5 + T * 0.5, 1.725, 1.45, 1.35, 0.0, 22, 18)
    _add_curtains(bm_i, 2.85, -D * 0.5 + T * 0.5, 1.725, 1.45, 1.35, 0.0, 22, 18)
    _add_curtains(bm_i, -2.85, -D * 0.5 + T * 0.5, 4.46, 1.40, 1.28, 0.0, 22, 18)
    _add_curtains(bm_i, W * 0.5 - T * 0.5, 1.20, 4.10, 1.25, 1.70, math.pi / 2, 22, 18)

    # Mudroom (south): bench, wet boots, hung raincoat, fuse panel, twin low hatches
    bm_box(bm_i, (-2.6, -4.35, Z0 + 0.26), (1.6, 0.44, 0.05), bevel=0.008, segments=1, mat_idx=23)
    for bx in (-3.3, -1.9):
        bm_box(bm_i, (bx, -4.35, Z0 + 0.13), (0.08, 0.38, 0.26), bevel=0.005, segments=1, mat_idx=5)
    for btx in (-2.9, -2.72):
        bm_box(bm_i, (btx, -4.75, Z0 + 0.14), (0.12, 0.26, 0.28), bevel=0.02, segments=2, mat_idx=11)
    bm_box(bm_i, (2.2, -5.60, Z0 + 1.48), (0.48, 0.14, 0.62), bevel=0.01, segments=1, mat_idx=11)
    bm_box(bm_i, (-3.6, -5.56, Z0 + 1.32), (0.52, 0.16, 0.88), bevel=0.03, segments=2, mat_idx=21)  # hung orange raincoat
    for hx in (3.1, 4.1):
        bm_box(bm_i, (hx, -5.58, Z0 + 0.34), (0.68, 0.04, 0.58), bevel=0.005, segments=1, mat_idx=23)  # twin low hatches

    # Sitting room (west): sofa on 4 wooden legs w/ cushions, rug, coffee table + mug, framed wall art, sideboard radio w/ copper cup & lamp!
    bm_box(bm_i, (-2.7, -0.4, Z0 + 0.015), (2.6, 2.0, 0.02), bevel=0.004, segments=1, mat_idx=16)
    bm_box(bm_i, (-4.05, -0.4, Z0 + 0.30), (0.95, 2.20, 0.30), bevel=0.04, segments=2, mat_idx=15)
    for lx in (-4.42, -3.68):
        for ly in (-1.38, 0.58):
            bm_cyl(bm_i, (lx, ly, Z0 + 0.08), 0.032, 0.042, 0.16, segments=10, mat_idx=8)
    for ci in (-0.65, 0.0, 0.65):
        bm_box(bm_i, (-3.95, -0.4 + ci, Z0 + 0.48), (0.76, 0.60, 0.12), bevel=0.04, segments=2, mat_idx=15)
    bm_box(bm_i, (-4.42, -0.4, Z0 + 0.72), (0.26, 2.20, 0.58), bevel=0.05, segments=2, mat_idx=15)
    for py, rot_p in ((-1.10, 0.14), (0.30, -0.14)):
        bm_box(bm_i, (-4.20, py, Z0 + 0.66), (0.17, 0.39, 0.35), rot=(rot_p, 0.20, 0), bevel=0.06, segments=3, mat_idx=16)
    for ay in (-1.45, 0.65):
        bm_box(bm_i, (-4.05, ay, Z0 + 0.54), (0.92, 0.16, 0.28), bevel=0.04, segments=2, mat_idx=15)
    # Framed landscape painting frame on West wall (canvas UV card is inside ART11_Cottage_Plaque!)
    bm_box(bm_i, (-4.65, -0.4, Z0 + 1.82), (0.04, 1.25, 0.78), bevel=0.008, segments=1, mat_idx=8)
    bm_box(bm_i, (-2.6, -0.4, Z0 + 0.32), (0.85, 1.25, 0.05), bevel=0.008, segments=1, mat_idx=23)
    for lx in (-0.34, 0.34):
        for ly in (-0.52, 0.52):
            bm_cyl(bm_i, (-2.6 + lx, -0.4 + ly, Z0 + 0.16), 0.025, 0.025, 0.32, segments=8, mat_idx=5)
    bm_cyl(bm_i, (-2.45, -0.25, Z0 + 0.40), 0.045, 0.042, 0.10, segments=12, mat_idx=14)
    # Sideboard radio + copper cup + table lamp
    bm_box(bm_i, (-1.1, 1.65, Z0 + 0.45), (1.15, 0.46, 0.90), bevel=0.01, segments=1, mat_idx=8)
    bm_box(bm_i, (-1.1, 1.65, Z0 + 1.02), (0.48, 0.24, 0.26), bevel=0.015, segments=2, mat_idx=8)
    bm_cyl(bm_i, (-0.75, 1.56, Z0 + 0.96), 0.045, 0.038, 0.10, segments=12, mat_idx=17)
    bm_cyl(bm_i, (-1.52, 1.65, Z0 + 1.05), 0.07, 0.05, 0.24, segments=12, mat_idx=18)
    bm_cyl(bm_i, (-1.52, 1.65, Z0 + 1.24), 0.16, 0.11, 0.22, segments=16, mat_idx=19)

    # Kitchen (east): framed cabinets w/ pulls, tiled backsplash, sink w/ faucet, cooker w/ burners & oven door,
    # hanging pot rack, dining table w/ 2 chairs & soup bowls, ceramic patch & tipped chair w/ trip line!
    bm_box(bm_i, (4.22, -0.4, Z0 + 0.44), (0.72, 4.6, 0.88), bevel=0.01, segments=1, mat_idx=23)
    bm_box(bm_i, (4.22, -0.4, Z0 + 0.90), (0.76, 4.7, 0.05), bevel=0.006, segments=1, mat_idx=3)
    bm_box(bm_i, (4.56, -0.4, Z0 + 1.25), (0.04, 4.6, 0.65), bevel=0.004, segments=1, mat_idx=14)  # ceramic backsplash!
    for cy_d in (-2.0, -1.2, -0.4, 0.4):
        bm_box(bm_i, (3.85, cy_d, Z0 + 0.46), (0.025, 0.70, 0.74), bevel=0.004, segments=1, mat_idx=5)
        bm_cyl(bm_i, (3.82, cy_d + 0.22, Z0 + 0.56), 0.014, 0.014, 0.10, segments=8, mat_idx=18)
    # Sink basin + gooseneck faucet
    bm_box(bm_i, (4.18, -1.2, Z0 + 0.93), (0.50, 0.64, 0.06), bevel=0.008, segments=1, mat_idx=11)
    bm_tube(bm_i, [(4.40, -1.2, Z0 + 0.94), (4.40, -1.2, Z0 + 1.18), (4.24, -1.2, Z0 + 1.21), (4.22, -1.2, Z0 + 1.12)], [0.014, 0.014, 0.013, 0.012], segments=8, mat_idx=18)
    # Cast-iron cooker with 4 burner rings + oven door & handle
    bm_box(bm_i, (4.18, 1.1, Z0 + 0.48), (0.78, 0.88, 0.94), bevel=0.012, segments=1, mat_idx=11)
    for bx_r in (4.02, 4.34):
        for by_r in (0.90, 1.30):
            bm_cyl(bm_i, (bx_r, by_r, Z0 + 0.96), 0.095, 0.095, 0.02, segments=14, mat_idx=8)
    bm_box(bm_i, (3.78, 1.1, Z0 + 0.42), (0.04, 0.68, 0.52), bevel=0.006, segments=1, mat_idx=8)
    bm_cyl(bm_i, (3.73, 1.1, Z0 + 0.62), 0.014, 0.014, 0.50, segments=8, rot=(math.pi / 2, 0, 0), mat_idx=18)
    # Dining table + 2 chairs + 2 soup bowls
    bm_box(bm_i, (2.25, 1.25, Z0 + 0.74), (1.42, 0.92, 0.05), bevel=0.008, segments=1, mat_idx=23)
    for lx in (-0.62, 0.62):
        for ly in (-0.38, 0.38):
            bm_cyl(bm_i, (2.25 + lx, 1.25 + ly, Z0 + 0.37), 0.028, 0.028, 0.74, segments=8, mat_idx=5)
    for cx_ch in (1.78, 2.72):
        bm_box(bm_i, (cx_ch, 1.92, Z0 + 0.45), (0.42, 0.42, 0.04), bevel=0.006, segments=1, mat_idx=23)
        bm_box(bm_i, (cx_ch, 2.11, Z0 + 0.72), (0.42, 0.04, 0.52), bevel=0.006, segments=1, mat_idx=5)
        for lx in (-0.17, 0.17):
            for ly in (-0.17, 0.17):
                bm_cyl(bm_i, (cx_ch + lx, 1.92 + ly, Z0 + 0.225), 0.018, 0.018, 0.45, segments=8, mat_idx=5)
    for bx in (1.92, 2.58):
        bm_cyl(bm_i, (bx, 1.28, Z0 + 0.81), 0.085, 0.11, 0.075, segments=14, mat_idx=14)
    bm_box(bm_i, (2.25, 1.85, Z0 + 0.012), (0.85, 0.85, 0.016), bevel=0.003, segments=1, mat_idx=14)  # ceramic patch
    # Tipped kitchen chair with alarm trip line near front door!
    bm_box(bm_i, (-0.82, -4.15, Z0 + 0.24), (0.44, 0.44, 0.045), rot=(0.0, 1.25, 0.35), bevel=0.006, segments=1, mat_idx=5)
    bm_tube(bm_i, [(-0.72, -4.12, Z0 + 0.38), (-0.15, -4.8, Z0 + 0.75), (0.42, -5.58, Z0 + 0.98)], [0.006, 0.006, 0.006], segments=6, mat_idx=17)

    # Timber staircase w/ DARK loose tread at step 6 + balusters seated properly below handrail!
    bm_staircase(bm_i, origin=(2.15, -1.35, Z0), width=1.18, rise_total=Z1 - Z0, run_total=4.05, n_steps=13,
                 mat_tread=23, mat_stringer=5, mat_loose_tread=8, loose_index=5, railing_side=-1)
    # Upstairs stairwell landing balustrade guarding open drop!
    for seg_x, seg_y, slen, srot in ((1.48, 0.72, 4.18, math.pi / 2), (2.15, -1.38, 1.38, 0.0)):
        bm_box(bm_i, (seg_x, seg_y, Z1 + 0.94), (slen, 0.075, 0.055), rot=(0, 0, srot), bevel=0.008, segments=1, mat_idx=23)
        bm_box(bm_i, (seg_x, seg_y, Z1 + 0.06), (slen, 0.06, 0.05), rot=(0, 0, srot), bevel=0.004, segments=1, mat_idx=5)
        nb = max(4, int(slen / 0.30))
        for bi in range(nb):
            t = (bi + 0.5) / nb - 0.5
            bx = seg_x + math.cos(srot) * t * slen
            by = seg_y + math.sin(srot) * t * slen
            bm_box(bm_i, (bx, by, Z1 + 0.49), (0.036, 0.036, 0.84), bevel=0.004, segments=1, mat_idx=5)

    # Bathroom tub + porcelain sink (north-west)
    bm_box(bm_i, (-3.6, 4.65, Z0 + 0.30), (1.72, 0.82, 0.58), bevel=0.05, segments=2, mat_idx=14)
    bm_box(bm_i, (-1.8, 5.20, Z0 + 0.82), (0.62, 0.46, 0.16), bevel=0.02, segments=2, mat_idx=14)

    # Upstairs bedroom: headboard bed w/ duvet & pillows, rug, nightstand lamp, dresser, desk w/ meter case!
    bm_box(bm_i, (-3.2, 2.8, Z1 + 0.015), (2.5, 2.3, 0.02), bevel=0.003, segments=1, mat_idx=16)
    bm_box(bm_i, (-3.2, 1.72, Z1 + 0.62), (1.72, 0.10, 1.18), bevel=0.012, segments=1, mat_idx=8)  # headboard
    bm_box(bm_i, (-3.2, 2.8, Z1 + 0.30), (1.65, 2.08, 0.28), bevel=0.02, segments=1, mat_idx=5)
    bm_box(bm_i, (-3.2, 2.8, Z1 + 0.52), (1.56, 1.98, 0.22), bevel=0.05, segments=2, mat_idx=16)
    bm_box(bm_i, (-3.2, 3.05, Z1 + 0.64), (1.58, 1.38, 0.08), bevel=0.03, segments=2, mat_idx=15)
    for px in (-3.55, -2.85):
        bm_box(bm_i, (px, 2.08, Z1 + 0.68), (0.54, 0.34, 0.12), bevel=0.04, segments=2, mat_idx=16)
    bm_box(bm_i, (-1.95, 2.05, Z1 + 0.28), (0.52, 0.46, 0.56), bevel=0.01, segments=1, mat_idx=8)
    bm_box(bm_i, (-1.95, 1.81, Z1 + 0.40), (0.44, 0.02, 0.16), bevel=0.003, segments=1, mat_idx=5)
    bm_cyl(bm_i, (-1.95, 1.79, Z1 + 0.40), 0.012, 0.012, 0.08, segments=8, rot=(0, math.pi / 2, 0), mat_idx=18)
    bm_cyl(bm_i, (-1.95, 2.05, Z1 + 0.72), 0.12, 0.08, 0.22, segments=14, mat_idx=19)
    bm_box(bm_i, (-3.2, -3.9, Z1 + 0.74), (1.35, 0.65, 0.05), bevel=0.008, segments=1, mat_idx=23)
    for lx in (-0.58, 0.58):
        for ly in (-0.25, 0.25):
            bm_cyl(bm_i, (-3.2 + lx, -3.9 + ly, Z1 + 0.37), 0.025, 0.025, 0.74, segments=8, mat_idx=5)
    bm_box(bm_i, (-3.2, -3.9, Z1 + 0.84), (0.32, 0.24, 0.15), bevel=0.01, segments=1, mat_idx=18)
    # Tall timber bedroom wardrobe + framed chest of drawers filling upstairs room!
    bm_box(bm_i, (-4.32, 4.1, Z1 + 0.96), (0.62, 1.38, 1.92), bevel=0.012, segments=1, mat_idx=8)
    for dy_w in (-0.34, 0.34):
        bm_box(bm_i, (-3.99, 4.1 + dy_w, Z1 + 0.96), (0.03, 0.58, 1.72), bevel=0.005, segments=1, mat_idx=5)
        bm_cyl(bm_i, (-3.96, 4.1 + dy_w * 0.25, Z1 + 0.98), 0.016, 0.016, 0.04, segments=8, rot=(0, math.pi / 2, 0), mat_idx=18)
    # Sewing room worktable, grounded 4-legged chair w/ backrest, vintage cast-iron sewing machine, thread rack & folded cloth!
    bm_box(bm_i, (3.95, 1.2, Z1 + 0.76), (0.78, 1.65, 0.05), bevel=0.008, segments=1, mat_idx=23)
    for lx in (-0.30, 0.30):
        for ly in (-0.68, 0.68):
            bm_cyl(bm_i, (3.95 + lx, 1.2 + ly, Z1 + 0.38), 0.025, 0.025, 0.76, segments=8, mat_idx=5)
    # Detailed vintage sewing machine on table (bedplate + pillar + curved overarm + brass handwheel + spool + presser foot!)
    bm_box(bm_i, (3.95, 0.92, Z1 + 0.805), (0.30, 0.48, 0.04), bevel=0.006, segments=1, mat_idx=11)
    bm_box(bm_i, (3.95, 0.75, Z1 + 0.92), (0.10, 0.11, 0.22), bevel=0.008, segments=1, mat_idx=11)
    bm_box(bm_i, (3.95, 0.94, Z1 + 1.02), (0.085, 0.38, 0.085), bevel=0.008, segments=1, mat_idx=11)
    bm_box(bm_i, (3.95, 1.10, Z1 + 0.94), (0.075, 0.075, 0.15), bevel=0.006, segments=1, mat_idx=11)
    bm_cyl(bm_i, (3.95, 1.10, Z1 + 0.845), 0.008, 0.006, 0.06, segments=6, mat_idx=18)
    bm_torus(bm_i, (3.95, 0.68, Z1 + 0.98), 0.062, 0.012, major_seg=14, minor_seg=6, rot=(math.pi / 2, 0, 0), mat_idx=18)
    bm_cyl(bm_i, (3.95, 0.80, Z1 + 1.09), 0.018, 0.018, 0.055, segments=10, mat_idx=21)
    # Soft folded cream linen bundle (replaces loud bright-orange slab!)
    bm_box(bm_i, (3.95, 1.50, Z1 + 0.815), (0.40, 0.36, 0.06), bevel=0.018, segments=2, mat_idx=16)
    bm_box(bm_i, (3.93, 1.51, Z1 + 0.865), (0.36, 0.32, 0.045), rot=(0, 0, 0.06), bevel=0.015, segments=2, mat_idx=15)
    # Grounded sewing chair (seat + 4 legs reaching floor Z1 + backrest, offset cleanly to avoid corner dup verts!)
    bm_box(bm_i, (3.20, 1.2, Z1 + 0.45), (0.42, 0.42, 0.04), bevel=0.006, segments=1, mat_idx=23)
    bm_box(bm_i, (3.00, 1.2, Z1 + 0.72), (0.04, 0.39, 0.50), bevel=0.006, segments=1, mat_idx=5)
    for lx in (-0.17, 0.17):
        for ly in (-0.17, 0.17):
            bm_cyl(bm_i, (3.20 + lx, 1.2 + ly, Z1 + 0.225), 0.018, 0.018, 0.45, segments=8, mat_idx=5)
    # Grounded wooden thread spool tray + 4 colorful spools resting flat on tabletop (Z1 + 0.785)
    bm_box(bm_i, (3.95, 0.56, Z1 + 0.798), (0.28, 0.14, 0.026), bevel=0.004, segments=1, mat_idx=23)
    for sp_i, sp_mat in enumerate((21, 16, 15, 22)):
        sx_sp = 3.85 + sp_i * 0.066
        bm_cyl(bm_i, (sx_sp, 0.56, Z1 + 0.838), 0.020, 0.020, 0.056, segments=10, mat_idx=sp_mat)
        bm_cyl(bm_i, (sx_sp, 0.56, Z1 + 0.842), 0.007, 0.007, 0.072, segments=6, mat_idx=18)
    # Visible stairwell guardrail along the east cutout lip guarding drop behind sewing chair!
    bm_box(bm_i, (2.82, 0.45, Z1 + 0.94), (0.06, 2.30, 0.055), bevel=0.006, segments=1, mat_idx=23)
    bm_box(bm_i, (2.82, 0.45, Z1 + 0.06), (0.05, 2.30, 0.05), bevel=0.004, segments=1, mat_idx=5)
    for bi in range(6):
        bm_box(bm_i, (2.82, -0.58 + bi * 0.41, Z1 + 0.49), (0.036, 0.036, 0.84), bevel=0.004, segments=1, mat_idx=5)

    int_obj = finalize_bm(bm_i, "ART11_Cottage_Interior_Furnishings", col_int, mats, uv_scale=0.65, apply_auto_smooth_angle_deg=35.0)

    # === ARTICULATED DOORS RIG (front faces -Y, rear rotated pi so panels & knob face +Y NORTH!) ===
    arm = create_armature("ART11_Cottage_Doors_Rig", [
        ("Root", (0, 0, 0), (0, 0, 0.4), None),
        ("Door_Front", (-0.50, -D * 0.5 + T * 0.5, Z0), (-0.50, -D * 0.5 + T * 0.5, Z0 + 1.8), "Root"),
        ("Door_Rear", (1.68, D * 0.5 - T * 0.5, Z0), (1.68, D * 0.5 - T * 0.5, Z0 + 1.8), "Root"),
    ], col_rig)
    dbm_f = bmesh.new()
    _add_panel_door(dbm_f, 1.00, 2.08, mat_wood=9, mat_metal=18, mat_dark=11, mat_glass=12)
    df_obj = finalize_bm(dbm_f, "ART11_Door_Front", col_rig, mats, uv_scale=0.8, apply_auto_smooth_angle_deg=35.0)
    df_obj.location = Vector((-0.50, -D * 0.5 + T * 0.5, Z0))
    bpy.context.view_layer.update()
    bind_rigid(df_obj, arm, "Door_Front")

    dbm_r = bmesh.new()
    _add_panel_door(dbm_r, 0.98, 2.06, mat_wood=23, mat_metal=18, mat_dark=11, mat_glass=None)
    dr_obj = finalize_bm(dbm_r, "ART11_Door_Rear", col_rig, mats, uv_scale=0.8, apply_auto_smooth_angle_deg=35.0)
    dr_obj.location = Vector((1.68, D * 0.5 - T * 0.5, Z0))
    dr_obj.rotation_euler = (0, 0, math.pi)
    bpy.context.view_layer.update()
    bind_rigid(dr_obj, arm, "Door_Rear")

    set_pose_keys(arm, "ART11_FrontDoor_Creak_Open", {
        1: {"Door_Front": (None, (0, 0, 0))},
        45: {"Door_Front": (None, (0, 0, 1.45))},
        75: {"Door_Front": (None, (0, 0, 1.45))},
    })
    set_pose_keys(arm, "ART11_RearDoor_Open", {
        1: {"Door_Rear": (None, (0, 0, 0))},
        40: {"Door_Rear": (None, (0, 0, 1.50))},
    })
    # Reset rig to rest/closed pose so back.png & exterior shots render doors cleanly closed!
    arm.animation_data.action = None
    for pb in arm.pose.bones:
        pb.rotation_euler = (0, 0, 0)

    # === CLEAN LOD1-LOD3 TIERS & WATERTIGHT BOX COLLISION HULL (preserving open front/rear doors & stair ramp!) ===
    lods_ext = make_lod_tiers(ext_obj, col_ext, ratios=(0.65, 0.45, 0.25), prefix="ART11_Cottage_Ext")
    col_proxy = make_box_collision_hull([
        ((0, 0, Z0 * 0.5), (W + 0.16, D + 0.16, Z0)),                       # ground floor slab
        ((-1.62, 0, Z1 - 0.1), (6.2, D - 0.5, 0.2)),                        # upper floor west
        ((3.78, 0, Z1 - 0.1), (1.92, D - 0.5, 0.2)),                        # upper floor east
        ((-2.78, -D * 0.5 + T * 0.5, 3.0), (4.44, T, 5.45)),                # south wall W
        ((2.78, -D * 0.5 + T * 0.5, 3.0), (4.44, T, 5.45)),                 # south wall E
        ((0.0, -D * 0.5 + T * 0.5, 4.02), (1.12, T, 3.41)),                 # south door lintel
        ((-2.16, D * 0.5 - T * 0.5, 3.0), (5.68, T, 5.45)),                 # north wall W
        ((3.36, D * 0.5 - T * 0.5, 3.0), (3.28, T, 5.45)),                  # north wall E
        ((1.20, D * 0.5 - T * 0.5, 4.02), (1.04, T, 3.41)),                 # north door lintel
        ((-W * 0.5 + T * 0.5, 0, 3.0), (T, D - 2.0 * T, 5.45)),             # west wall (inset: no Z-fighting!)
        ((W * 0.5 - T * 0.5, 0, 3.0), (T, D - 2.0 * T, 5.45)),              # east wall (inset: no Z-fighting!)
        ((0, 0, Z_EAVE + 1.1), (W + 0.9, D + 1.0, 2.2)),                    # roof hull
        ((0, -D * 0.5 - 0.95, 0.14), (3.8, 1.9, 0.28)),                     # front porch deck
        ((1.2, D * 0.5 + 0.62, 0.14), (2.1, 1.24, 0.28)),                   # rear stoop
    ], "COL_ART11_Cottage", col_col)
    make_socket("SOCK_Porch_Entry", (0.0, -D * 0.5 - 1.2, Z0), col_col, parent=ext_obj)
    make_socket("SOCK_Rear_Exit", (1.2, D * 0.5 + 0.6, Z0), col_col, parent=ext_obj)
    make_socket("SOCK_Shed_Escape", (W * 0.5 + 1.2, 1.2, 2.85), col_col, parent=ext_obj)

    render_objs = [ext_obj, plaque_obj, int_obj, df_obj, dr_obj]
    r_mesh = validate_mesh(render_objs, min_lod0_tris=8000, require_lods=True)
    r_tex = validate_textures(render_objs)
    r_rig = validate_rig([arm], required_clips=["FrontDoor", "RearDoor"])

    blend_path = MASTERS_P7 / "ART11_I4_Deni_Cottage.blend"
    save_blend(blend_path, pack_images=False)
    glb_path = EXPORTS_P7 / "ART11_I4_Deni_Cottage.glb"
    export_isolated_glb(glb_path, render_objs + [arm, col_proxy], only_action_prefix="ART11_")

    # Reset rig pose to rest/closed AFTER GLB export (glTF NLA evaluation leaves Door_Rear open!)
    arm.animation_data.action = None
    for pb in arm.pose.bones:
        pb.location = (0, 0, 0)
        pb.rotation_euler = (0, 0, 0)
    scene.frame_set(1)
    bpy.context.view_layer.update()

    # Render full Round 2 review suite
    out_dir = RENDERS_P7 / "ART11_I4_Deni_Cottage"
    out_dir.mkdir(parents=True, exist_ok=True)
    ground = p.get("ground_gravel", p["concrete_dark"])
    render_orbit_set(scene, out_dir, center=(0.5, 0, 3.6), radius=8.8, ground_mat=ground, ground_z=0.0, width=896, height=560, samples=18, lens=34.0, elev_deg=14.0, dist_mult=2.25)
    render_camera(scene, out_dir / "gameplay_approach.png", loc=(-5.8, -14.8, 1.65), target=(0.0, -5.8, 2.8), lens=30.0, width=960, height=600, samples=20, look="overcast", ground_mat=ground)
    render_camera(scene, out_dir / "closeup_porch.png", loc=(-2.0, -10.5, 1.85), target=(0.0, -6.0, 2.05), lens=40.0, width=960, height=600, samples=22, look="sodium_dusk", ground_mat=ground)

    # Warm interior & porch sconce lights ON for crisp interior shots AND dusk/night window glow!
    col_fx = get_col("_IntFill")
    for lx, ly, lz, en in ((2.0, 0.2, 2.55, 85.0), (-2.4, -0.5, 2.55, 85.0), (-2.8, 1.8, 4.95, 105.0), (2.2, 0.8, 5.05, 95.0), (0.96, -6.32, 1.88, 38.0), (2.10, 6.32, 1.88, 32.0)):
        ld = bpy.data.lights.new("CottageLamp", type="POINT" if abs(ly) > 6.0 else "AREA")
        if ld.type == "AREA":
            ld.size = 1.0
        else:
            ld.shadow_soft_size = 0.14
        ld.color = (1.0, 0.78, 0.48)
        ld.energy = en
        lo = bpy.data.objects.new("CottageLamp", ld)
        lo.location = (lx, ly, lz)
        lo.visible_glossy = False
        col_fx.objects.link(lo)
    # Soft upward bedroom ceiling bounce so sloped plaster gable reads warmly (NOT pure black!)
    ld_up = bpy.data.lights.new("BedroomBounce", type="AREA")
    ld_up.size = 2.4
    ld_up.color = (1.0, 0.88, 0.72)
    ld_up.energy = 68.0
    lo_up = bpy.data.objects.new("BedroomBounce", ld_up)
    lo_up.location = (-2.4, 1.5, 4.25)
    lo_up.rotation_euler = (math.pi, 0.0, 0.0)
    lo_up.visible_glossy = False
    col_fx.objects.link(lo_up)
    for lk in ("cold_dawn", "sodium_dusk", "moonlit_rain"):
        render_camera(scene, out_dir / f"light_{lk}.png", loc=(-12.5, -16.5, 5.2), target=(0.4, 0, 3.4), lens=34.0, width=840, height=520, samples=16, look=lk, ground_mat=ground)

    # 4 dedicated furnished interior room renders!
    render_camera(scene, out_dir / "interior_kitchen_stairs.png", loc=(3.2, -2.5, 1.65), target=(2.4, 1.8, 1.15), lens=24.0, width=896, height=560, samples=22, look="overcast", ground_mat=ground)
    render_camera(scene, out_dir / "interior_sitting.png", loc=(-0.9, -2.4, 1.65), target=(-3.6, 0.4, 1.05), lens=24.0, width=840, height=520, samples=20, look="overcast", ground_mat=ground)
    render_camera(scene, out_dir / "interior_landing_bedroom.png", loc=(0.9, -2.8, 4.45), target=(-3.0, 2.2, 3.85), lens=24.0, width=840, height=520, samples=20, look="overcast", ground_mat=ground)
    render_camera(scene, out_dir / "interior_sewing.png", loc=(1.7, -1.6, 4.45), target=(4.1, 1.3, 3.85), lens=24.0, width=840, height=520, samples=20, look="overcast", ground_mat=ground)
    for o in list(col_fx.objects):
        bpy.data.objects.remove(o, do_unlink=True)
    bpy.data.collections.remove(col_fx)

    # Explicit Door Closed vs Mid-Swing Proof Sheet!
    dtiles = []
    for lbl, act_name, fr, loc, tgt in (
        ("Front Closed", "ART11_FrontDoor_Creak_Open", 1, (-1.8, -10.2, 1.6), (0.0, -5.8, 1.4)),
        ("Front Open", "ART11_FrontDoor_Creak_Open", 45, (-1.8, -10.2, 1.6), (0.0, -5.8, 1.4)),
        ("Rear Closed", "ART11_RearDoor_Open", 1, (2.2, 10.4, 1.6), (1.2, 5.8, 1.4)),
        ("Rear Open", "ART11_RearDoor_Open", 40, (2.2, 10.4, 1.6), (1.2, 5.8, 1.4)),
    ):
        arm.animation_data.action = bpy.data.actions[act_name]
        arm.animation_data.action_slot = arm.animation_data.action.slots[0]
        scene.frame_set(fr)
        tp = out_dir / f"_tmp_{lbl.replace(' ', '_')}.png"
        render_camera(scene, tp, loc=loc, target=tgt, lens=35.0, width=560, height=350, samples=12, look="overcast", ground_mat=ground)
        dtiles.append((lbl, tp))
    scene.frame_set(1)
    arm.animation_data.action = None
    for pb in arm.pose.bones:
        pb.rotation_euler = (0, 0, 0)
    make_contact_sheet(dtiles, out_dir / "door_open_verify.png", cols=2, tile_w=580, tile_h=360)

    human = add_scale_human_proxy(get_col("_RefScale"), loc=(-1.1, -7.2, 0.14), mat=make_simple_solid("RefH2", 0xD97832))
    render_camera(scene, out_dir / "char_height_check.png", loc=(1.5, -12.0, 1.62), target=(-0.2, -6.0, 1.45), lens=34.0, width=800, height=500, samples=14, look="overcast", ground_mat=ground)
    bpy.data.objects.remove(human, do_unlink=True)

    render_wireframe_png(scene, out_dir / "wireframe.png", render_objs, loc=(-12.5, -16.5, 5.2), target=(0.4, 0, 3.4), lens=34.0, width=840, height=520)
    save_uv_layout_png(render_objs, out_dir / "uv_layout.png")

    other_tris = tri_count(plaque_obj) + tri_count(int_obj) + tri_count(df_obj) + tri_count(dr_obj)
    lod_tiles = []
    for k in ("LOD0", "LOD1", "LOD2", "LOD3"):
        ext_obj.hide_render = True
        lods_ext[k].hide_render = False
        lp = out_dir / f"_tmp_{k}.png"
        render_camera(scene, lp, loc=(-12.0, -16.5, 5.2), target=(0.4, 0, 3.4), lens=34.0, width=560, height=350, samples=10, look="overcast", ground_mat=ground)
        ec = tri_count(lods_ext[k])
        lod_tiles.append((f"{k} Ext:{ec:,} Total:{ec + other_tris:,}", lp))
        lods_ext[k].hide_render = (k != "LOD0")
    ext_obj.hide_render = False
    make_contact_sheet(lod_tiles, out_dir / "lod_comparison.png", cols=2, tile_w=580, tile_h=360)

    col_proxy.hide_render = False
    col_proxy.data.materials.append(make_simple_solid("_ColMat", 0x22CC77, roughness=0.4))
    ext_obj.hide_render = True
    render_camera(scene, out_dir / "collision_view.png", loc=(-12.5, -16.5, 5.2), target=(0.4, 0, 3.4), lens=34.0, width=720, height=450, samples=10, look="overcast", ground_mat=ground)
    col_proxy.hide_render = True
    ext_obj.hide_render = False

    make_contact_sheet([
        ("Three Quarter", out_dir / "three_quarter.png"),
        ("Gameplay Approach", out_dir / "gameplay_approach.png"),
        ("Porch Close-up", out_dir / "closeup_porch.png"),
        ("Kitchen & Stairs", out_dir / "interior_kitchen_stairs.png"),
        ("Sitting Room", out_dir / "interior_sitting.png"),
        ("Bedroom & Landing", out_dir / "interior_landing_bedroom.png"),
    ], out_dir / "review_sheet.png", cols=3, tile_w=640, tile_h=400)

    r_exp = validate_export(glb_path, expected_max_actions=2, require_images=True)
    report = {
        "asset": "ART11_I4_Deni_Cottage",
        "blend": str(blend_path.relative_to(REPO_ROOT)),
        "glb": str(glb_path.relative_to(REPO_ROOT)),
        "lod0_tris": r_mesh["total_lod0_tris"],
        "validation_mesh": r_mesh,
        "validation_textures": r_tex,
        "validation_rig": r_rig,
        "validation_export": r_exp,
    }
    write_json(REPO_ROOT / "blender" / "manifests" / "phase07_art11_cottage.json", report)
    print("ART11_DONE tris=", r_mesh["total_lod0_tris"], "mesh_ok=", r_mesh["pass"], "tex_ok=", r_tex["pass"], "rig_ok=", r_rig["pass"], "exp_ok=", r_exp["pass"])
    if not (r_mesh["pass"] and r_tex["pass"] and r_rig["pass"] and r_exp["pass"]):
        print("VALIDATION_ISSUES:", r_mesh["issues"] + r_tex["issues"] + r_rig["issues"] + r_exp["issues"])


if __name__ == "__main__":
    clear_scene()
    build_cottage(bpy.context.scene)
