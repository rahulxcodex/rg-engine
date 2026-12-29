#!/usr/bin/env python3
"""Phase 7 Hero Building #4 — I5 Garden Pump Outpost (ART13).

Built strictly from Second-Bell-Equipment-Atlas.md:
- "Outpost I5 · I3 east 180 m · Garden pump / white sheets / flask tap / drain"
- Two adjacent 4.0 m bays (8.0 x 4.6 m footprint):
  * West bay: enclosed pitched-slate shelter hut w/ open service counter facing path,
    rear gap exit, interior searchable steel cabinet, shelves, flask rack, lantern & sign
  * East bay: open timber pergola/frame over stone-curbed garden pump basin, cast-iron
    hand pump with ARTICULATED pumping handle lever, brass flask tap, floor drain grate,
    rain barrel, coiled hose & clothesline strung with white drying sheets!
- LOD0-LOD3 tiers, watertight collision hull, sockets, isolated GLB + full review renders!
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
from blender.pipeline.p78_materials import build_p7_material_palette, make_cc0_pbr, make_image_card_mat, make_simple_solid, make_water_puddle_mat
from blender.pipeline.p78_render import make_contact_sheet, render_camera, render_orbit_set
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


def build_garden_pump(scene: bpy.types.Scene):
    p = build_p7_material_palette()
    t7 = REPO_ROOT / "blender" / "textures" / "phase07"
    sign_pump = make_image_card_mat("P7_Sign_GardenPump", t7 / "sign_garden_pump_i5.png", roughness=0.40, coat=0.14)
    water_mat = make_water_puddle_mat("P7_Pump_Water")
    iron_green = make_cc0_pbr("P7_CastIron_Green", "painted_metal", tint_hex=0x28483C, tint_mix=0.84, uv_scale=(1.6, 1.6), metallic_val=0.65, rough_mult=0.92)
    hose_rubber = make_cc0_pbr("P7_Hose_Rubber", "concrete_damaged", tint_hex=0x262E28, tint_mix=0.88, uv_scale=(2.0, 2.0), rough_mult=1.05)

    sheet_white = make_simple_solid("P7_Drying_Sheet_White", 0xECEAE2, roughness=0.94, metallic=0.0, coat=0.0)
    mats = [
        p["plaster_cream"],      # 0 shelter exterior stucco
        p["plaster_interior"],   # 1 shelter interior plaster
        p["limestone"],          # 2 stone basin & plinth
        p["concrete"],           # 3 slab & coping
        p["slate_roof"],         # 4 sloped slate roof over west bay
        p["wood_post_vert"],     # 5 timber posts & pergola beams
        p["wood_weathered"],     # 6 rafters & boards
        p["wood_timber"],        # 7 service counter / shelves / crates
        p["steel_dark"],         # 8 gutters / drain grate / cabinet frame
        p["steel_galv"],         # 9 searchable cabinet door / galvanized bucket
        p["enamel_green"],       # 10 trim / cabinet door accent
        iron_green,              # 11 cast-iron hand pump body
        p["brass"],              # 12 flask tap / valve / spouts
        p["copper"],             # 13 supply pipe
        sheet_white,             # 14 hanging white sheets
        p["safety_orange"],      # 15 rescue tag / bucket rim accent
        p["glass_clear"],        # 16 side window / flasks
        p["emissive_lamp"],      # 17 warm hanging shelter lantern
        sign_pump,               # 18 I-5 garden pump sign
        water_mat,               # 19 basin water plane
        hose_rubber,             # 20 coiled garden hose
        p["ceramic_white"],      # 21 porcelain flask cups / enamel bowl
    ]

    col_root = get_col("ART13_I5_Garden_Pump")
    col_ext = get_col("Exterior_Shell", col_root)
    col_int = get_col("Furnished_Interior", col_root)
    col_rig = get_col("Pump_And_Cabinet_Rig", col_root)
    col_col = get_col("Collision_And_Sockets", col_root)

    Z0 = 0.16
    bm_e = bmesh.new()
    # Continuous two-bay stone/concrete apron slab (8.0 x 4.6 m, west bay x:-4..0, east bay x:0..4)
    bm_box(bm_e, (0.0, 0.0, Z0 * 0.5), (8.2, 4.8, Z0), bevel=0.02, segments=2, mat_idx=3)
    # West bay enclosed walls (x:-4.0..0.0, y:-2.2..2.2, T=0.22)
    T = 0.22
    H_LOW, H_HIGH = 2.65, 3.35
    # South wall: wide open service counter window facing path!
    bm_wall_with_openings(bm_e, (-4.0, -2.2 + T * 0.5), (0.0, -2.2 + T * 0.5), Z0, H_HIGH, T, [(2.0, 2.55, 1.05, 2.38)], mat_idx=0)
    # North wall: rear escape gap doorway on east end (clear 1.05 m rear gap!)
    bm_wall_with_openings(bm_e, (-4.0, 2.2 - T * 0.5), (0.0, 2.2 - T * 0.5), Z0, H_LOW, T, [(3.15, 1.06, Z0, Z0 + 2.08)], mat_idx=0)
    # West solid wall w/ small side window
    bm_wall_with_openings(bm_e, (-4.0 + T * 0.5, -2.2 + T), (-4.0 + T * 0.5, 2.2 - T), Z0, H_LOW, T, [(2.2, 1.15, 1.25, 2.20)], mat_idx=0)
    bm_detailed_window(bm_e, (-4.0 + T * 0.5, 0.0, 1.72), 1.15, 0.95, rot_z=-math.pi / 2, wall_thick=T,
                       mat_frame=5, mat_sill=3, mat_glass=16, mullions_x=2, mullions_y=2, shutters=True, mat_shutter=10)
    # East wall opening to pump yard (open archway/half-wall!)
    bm_wall_with_openings(bm_e, (-T * 0.5, -2.2 + T), (-T * 0.5, 2.2 - T), Z0, H_LOW, T, [(2.2, 1.85, Z0, Z0 + 2.15)], mat_idx=0)
    # Counter ledge facing South path + knee brackets
    bm_box(bm_e, (-2.0, -2.35, 1.05), (2.78, 0.62, 0.07), bevel=0.008, segments=1, mat_idx=7)
    for bx in (-3.05, -0.95):
        bm_box(bm_e, (bx, -2.38, 0.84), (0.07, 0.36, 0.36), rot=(0.45, 0, 0), bevel=0.004, segments=1, mat_idx=5)

    # Sloped mono-pitch slate roof over WEST bay (stops cleanly behind south fascia sign!)
    bm_box(bm_e, (-2.0, 0.12, 3.00), (4.55, 4.75, 0.14), rot=(0.14, 0.0, 0.0), bevel=0.01, segments=1, mat_idx=4)
    for rx in (-3.85, -2.6, -1.4, -0.15):
        bm_box(bm_e, (rx, 0.12, 2.88), (0.10, 4.60, 0.14), rot=(0.14, 0.0, 0.0), bevel=0.005, segments=1, mat_idx=6)
    bm_gutter_and_downpipe(bm_e, -4.15, 0.25, 2.50, 2.68, 0.22, z_ground=Z0 + 0.86, side_sign_y=1.0, mat_idx=8)
    # Parapet/fascia backing board cleanly ABOVE & IN FRONT of roof eave — 100% unobstructed sign!
    bm_box(bm_e, (-2.0, -2.42, 3.92), (2.58, 0.14, 1.04), bevel=0.008, segments=1, mat_idx=10)

    # EAST BAY (x: 0..4): open timber pergola frame for drying sheets + pump station!
    for py in (-2.0, 2.0):
        bm_box(bm_e, (3.85, py, Z0 + 1.32), (0.15, 0.15, 2.64), bevel=0.008, segments=1, mat_idx=5)
    bm_box(bm_e, (1.92, -2.0, Z0 + 2.62), (4.05, 0.14, 0.16), bevel=0.006, segments=1, mat_idx=5)
    bm_box(bm_e, (1.92, 2.0, Z0 + 2.62), (4.05, 0.14, 0.16), bevel=0.006, segments=1, mat_idx=5)
    for rx in (0.6, 1.4, 2.2, 3.0, 3.8):
        bm_box(bm_e, (rx, 0.0, Z0 + 2.76), (0.09, 4.45, 0.12), bevel=0.005, segments=1, mat_idx=6)

    # Drying clothesline strung across East bay with subdivided draped WHITE sheets pinned cleanly to rope Z!
    lx0, lx1, ly_s = 0.05, 3.85, 1.15
    def _rope_z_i5(x):
        t = (x - lx0) / (lx1 - lx0)
        return Z0 + 2.25 - 0.13 * 4.0 * t * (1.0 - t)
    bm_tube(bm_e, [(lx0, ly_s, _rope_z_i5(lx0)), (1.95, ly_s, _rope_z_i5(1.95)), (lx1, ly_s, _rope_z_i5(lx1))], [0.012, 0.012, 0.012], segments=6, mat_idx=21)
    for sx, w_sh, h_sh in ((0.95, 0.84, 1.18), (2.00, 0.88, 1.24), (3.02, 0.82, 1.10)):
        top_z = _rope_z_i5(sx)
        nx, nz = 8, 6
        verts = []
        for iz in range(nz):
            row = []
            vz = iz / (nz - 1)
            for ix in range(nx):
                vx = ix / (nx - 1) - 0.5
                wave = 0.042 * math.sin(vx * math.pi * 5.0) * (0.2 + 0.8 * vz) + 0.02 * vz * vz
                row.append(bm_e.verts.new((sx + vx * w_sh, ly_s + wave, top_z - vz * h_sh)))
            verts.append(row)
        new_faces = []
        for iz in range(nz - 1):
            for ix in range(nx - 1):
                f = bm_e.faces.new((verts[iz][ix], verts[iz][ix + 1], verts[iz + 1][ix + 1], verts[iz + 1][ix]))
                f.material_index = 14  # linen fabric (no ceramic tile grid!)
                f.smooth = True
                new_faces.append(f)
        res = bmesh.ops.extrude_face_region(bm_e, geom=new_faces)
        ex_v = [g for g in res["geom"] if isinstance(g, bmesh.types.BMVert)]
        bmesh.ops.translate(bm_e, vec=(0.0, 0.008, 0.0), verts=ex_v)
        for pin_x in (sx - w_sh * 0.36, sx + w_sh * 0.36):
            bm_box(bm_e, (pin_x, ly_s, _rope_z_i5(pin_x) + 0.012), (0.022, 0.032, 0.08), bevel=0.002, segments=1, mat_idx=7)

    # Stone garden pump basin + recessed drain grate + DETAILED cast-iron hand pump + brass flask tap!
    px, py = 2.0, -0.45
    for cx, cy, sx, sy in ((px, py - 0.56, 1.48, 0.18), (px, py + 0.56, 1.48, 0.18), (px - 0.65, py, 0.18, 0.98), (px + 0.65, py, 0.18, 0.98)):
        bm_box(bm_e, (cx, cy, Z0 + 0.24), (sx, sy, 0.48), bevel=0.016, segments=1, mat_idx=2)
    bm_box(bm_e, (px, py, Z0 + 0.32), (1.12, 0.94, 0.04), mat_idx=19)
    # Timber corner shelf plinth for white enamel flask (stable & grounded!)
    bm_box(bm_e, (px + 0.56, py + 0.44, Z0 + 0.49), (0.34, 0.34, 0.04), bevel=0.005, segments=1, mat_idx=7)
    # Recessed cast-iron floor drain grate in front of basin
    bm_box(bm_e, (px, py - 0.96, Z0 + 0.012), (0.68, 0.42, 0.024), bevel=0.003, segments=1, mat_idx=8)
    for gi in range(6):
        bm_box(bm_e, (px - 0.25 + gi * 0.10, py - 0.96, Z0 + 0.026), (0.025, 0.36, 0.012), mat_idx=9)

    # Bolted octagonal pump base flange, ribbed casting collar, fulcrum yoke clevis ears & forward curved spout!
    bm_cyl(bm_e, (px, py + 0.55, Z0 + 0.52), 0.19, 0.16, 0.10, segments=8, mat_idx=11)
    bm_cyl(bm_e, (px, py + 0.55, Z0 + 0.98), 0.095, 0.088, 0.80, segments=16, mat_idx=11)
    bm_cyl(bm_e, (px, py + 0.55, Z0 + 0.72), 0.118, 0.118, 0.055, segments=16, mat_idx=11)  # cast rib collar
    bm_cyl(bm_e, (px, py + 0.55, Z0 + 1.38), 0.13, 0.11, 0.16, segments=16, mat_idx=11)
    # Fulcrum yoke/clevis ears + hinge pin + vertical piston rod!
    for ex in (-0.048, 0.048):
        bm_box(bm_e, (px + ex, py + 0.62, Z0 + 1.38), (0.022, 0.14, 0.18), bevel=0.004, segments=1, mat_idx=11)
    bm_cyl(bm_e, (px, py + 0.62, Z0 + 1.36), 0.016, 0.016, 0.14, segments=10, rot=(0, math.pi / 2, 0), mat_idx=9)
    bm_cyl(bm_e, (px, py + 0.55, Z0 + 1.50), 0.018, 0.018, 0.24, segments=10, mat_idx=9)
    # Curved forward spout aimed STRAIGHT into stone basin center (-Y)!
    bm_tube(bm_e, [(px, py + 0.48, Z0 + 1.08), (px, py + 0.30, Z0 + 1.04), (px, py + 0.18, Z0 + 0.94)], [0.044, 0.038, 0.032], segments=12, mat_idx=11)
    # Collar-mounted brass flask tap
    bm_cyl(bm_e, (px + 0.09, py + 0.55, Z0 + 0.88), 0.045, 0.045, 0.04, segments=12, rot=(0, math.pi / 2, 0), mat_idx=12)
    bm_cyl(bm_e, (px + 0.22, py + 0.55, Z0 + 0.88), 0.022, 0.020, 0.26, segments=12, rot=(0, math.pi / 2, 0), mat_idx=12)
    bm_cyl(bm_e, (px + 0.33, py + 0.55, Z0 + 0.82), 0.018, 0.015, 0.10, segments=10, mat_idx=12)
    bm_cyl(bm_e, (px + 0.33, py + 0.55, Z0 + 0.915), 0.010, 0.010, 0.06, segments=10, mat_idx=12)  # vertical valve stem
    bm_box(bm_e, (px + 0.33, py + 0.55, Z0 + 0.94), (0.09, 0.025, 0.022), bevel=0.003, segments=1, mat_idx=15)
    # Galvanized bucket sitting DRY on concrete slab beside basin (ZERO water clipping!)
    bm_cyl(bm_e, (px - 0.98, py - 0.15, Z0 + 0.18), 0.14, 0.18, 0.36, segments=16, mat_idx=9)
    # White enamel flask seated cleanly on timber corner shelf plinth!
    bm_cyl(bm_e, (px + 0.56, py + 0.44, Z0 + 0.61), 0.065, 0.055, 0.20, segments=12, mat_idx=21)

    # Rain barrel beneath north gutter downpipe + continuous spiral coiled hose!
    bm_cyl(bm_e, (0.22, 2.15, Z0 + 0.44), 0.32, 0.32, 0.88, segments=16, mat_idx=10)
    for hz in (0.20, 0.68):
        bm_torus(bm_e, (0.22, 2.15, Z0 + hz), 0.325, 0.014, major_seg=20, minor_seg=6, mat_idx=8)
    spiral_pts = []
    for k in range(28):
        a = k * 0.45
        r_h = 0.20 + k * 0.006
        spiral_pts.append((3.25 + math.cos(a) * r_h, -1.25 + math.sin(a) * r_h, Z0 + 0.025 + (k // 12) * 0.032))
    bm_tube(bm_e, spiral_pts, [0.020] * len(spiral_pts), segments=8, mat_idx=20)

    bmesh.ops.remove_doubles(bm_e, verts=list(bm_e.verts), dist=5e-4)
    ext_obj = finalize_bm(bm_e, "ART13_GardenPump_Exterior_Shell", col_ext, mats, uv_scale=0.55, apply_auto_smooth_angle_deg=35.0)

    # Sign plaque mounted cleanly ABOVE & IN FRONT of the South roof eave — 100% readable!
    bm_sg = bmesh.new()
    uv_sg = bm_sg.loops.layers.uv.verify()
    _add_plaque_uv(bm_sg, uv_sg, (-2.0, -2.50, 3.92), 2.40, 0.92, rot_z=0.0, mat_idx=18)
    sign_obj = finalize_bm(bm_sg, "ART13_GardenPump_Signage", col_ext, mats, clean=False)

    # === INTERIOR OF WEST SHELTER BAY ===
    bm_i = bmesh.new()
    # Searchable steel supply cabinet against West-North corner
    bm_box(bm_i, (-3.38, 1.55, Z0 + 0.95), (0.86, 0.56, 1.90), bevel=0.014, segments=1, mat_idx=8)
    # Interior counter table + water flasks + shelves
    bm_box(bm_i, (-2.0, -1.78, Z0 + 0.45), (2.72, 0.66, 0.90), bevel=0.010, segments=1, mat_idx=7)
    bm_box(bm_i, (-2.0, -1.78, Z0 + 0.92), (2.78, 0.72, 0.05), bevel=0.006, segments=1, mat_idx=7)
    for fx, fi in ((-2.8, 21), (-2.55, 16), (-1.45, 21)):
        bm_cyl(bm_i, (fx, -1.75, Z0 + 1.07), 0.055, 0.048, 0.24, segments=12, mat_idx=fi)
    # Wall shelves on west wall
    for sz in (0.75, 1.35):
        bm_box(bm_i, (-3.55, -0.35, Z0 + sz), (0.42, 1.65, 0.045), bevel=0.004, segments=1, mat_idx=7)
    # Wooden supply crates
    bm_box(bm_i, (-2.65, 1.45, Z0 + 0.24), (0.58, 0.48, 0.48), bevel=0.008, segments=1, mat_idx=7)
    # Warm hanging lantern under shelter ceiling
    bm_cyl(bm_i, (-2.0, -0.2, 2.75), 0.012, 0.012, 0.45, segments=6, mat_idx=8)
    bm_cyl(bm_i, (-2.0, -0.2, 2.46), 0.14, 0.16, 0.22, segments=12, mat_idx=17)
    int_obj = finalize_bm(bm_i, "ART13_GardenPump_Interior_Furnishings", col_int, mats, uv_scale=0.65, apply_auto_smooth_angle_deg=35.0)

    # === ARTICULATED PUMP HANDLE & CABINET DOOR RIG ===
    arm = create_armature("ART13_Pump_Rig", [
        ("Root", (0, 0, 0), (0, 0, 0.4), None),
        ("Pump_Handle", (px, py + 0.62, Z0 + 1.36), (px, py + 1.15, Z0 + 1.25), "Root"),
        ("Cabinet_Door", (-3.80, 1.27, Z0 + 0.95), (-3.80, 1.27, Z0 + 1.55), "Root"),
    ], col_rig)

    hbm = bmesh.new()
    bm_box(hbm, (0.0, 0.34, 0.0), (0.045, 0.72, 0.055), bevel=0.008, segments=1, mat_idx=11)
    bm_cyl(hbm, (0.0, 0.70, 0.0), 0.036, 0.032, 0.16, segments=12, rot=(0, math.pi / 2, 0), mat_idx=15)
    h_obj = finalize_bm(hbm, "ART13_Pump_Handle", col_rig, mats, uv_scale=1.0, apply_auto_smooth_angle_deg=35.0)
    h_obj.location = Vector((px, py + 0.62, Z0 + 1.36))
    bpy.context.view_layer.update()
    bind_rigid(h_obj, arm, "Pump_Handle")

    cbm = bmesh.new()
    bm_box(cbm, (0.41, 0.0, 0.0), (0.82, 0.04, 1.82), bevel=0.008, segments=1, mat_idx=10)
    bm_box(cbm, (0.72, -0.04, 0.02), (0.03, 0.05, 0.18), bevel=0.004, segments=1, mat_idx=12)
    c_obj = finalize_bm(cbm, "ART13_Cabinet_Door", col_rig, mats, uv_scale=1.0, apply_auto_smooth_angle_deg=35.0)
    c_obj.location = Vector((-3.80, 1.27, Z0 + 0.95))
    bpy.context.view_layer.update()
    bind_rigid(c_obj, arm, "Cabinet_Door")

    set_pose_keys(arm, "ART13_Pump_Stroke", {
        1: {"Pump_Handle": (None, (0.0, 0.0, 0.0))},
        20: {"Pump_Handle": (None, (0.55, 0.0, 0.0))},
        40: {"Pump_Handle": (None, (0.0, 0.0, 0.0))},
    })
    set_pose_keys(arm, "ART13_Cabinet_Open", {
        1: {"Cabinet_Door": (None, (0.0, 0.0, 0.0))},
        36: {"Cabinet_Door": (None, (0.0, 0.0, -1.65))},
    })
    arm.animation_data.action = None
    for pb in arm.pose.bones:
        pb.rotation_euler = (0, 0, 0)

    lods_ext = make_lod_tiers(ext_obj, col_ext, ratios=(0.65, 0.45, 0.25), prefix="ART13_Pump_Ext")
    col_proxy = make_box_collision_hull([
        ((0, 0, Z0 * 0.5), (8.2, 4.8, Z0)),
        ((-2.0, -2.09, 1.65), (4.0, T, 3.0)),
        ((-3.89, 0.0, 1.4), (T, 4.4, 2.5)),
        ((-2.0, 0.0, 3.12), (4.6, 5.1, 0.22)),
        ((px, py, Z0 + 0.24), (1.48, 1.30, 0.48)),
    ], "COL_ART13_Garden_Pump", col_col)
    make_socket("SOCK_Flask_Tap", (px + 0.30, py + 0.45, Z0 + 0.86), col_col, parent=ext_obj)
    make_socket("SOCK_Counter", (-2.0, -2.55, 1.05), col_col, parent=ext_obj)
    make_socket("SOCK_Rear_Gap", (-0.85, 2.4, Z0), col_col, parent=ext_obj)

    render_objs = [ext_obj, sign_obj, int_obj, h_obj, c_obj]
    r_mesh = validate_mesh(render_objs, min_lod0_tris=2000, require_lods=True)
    r_tex = validate_textures(render_objs)
    r_rig = validate_rig([arm], required_clips=["Pump_Stroke", "Cabinet_Open"])

    blend_path = MASTERS_P7 / "ART13_I5_Garden_Pump.blend"
    save_blend(blend_path, pack_images=True)
    glb_path = EXPORTS_P7 / "ART13_I5_Garden_Pump.glb"
    export_isolated_glb(glb_path, render_objs + [arm, col_proxy], only_action_prefix="ART13_")

    arm.animation_data.action = None
    for pb in arm.pose.bones:
        pb.location = (0, 0, 0)
        pb.rotation_euler = (0, 0, 0)
    scene.frame_set(1)
    bpy.context.view_layer.update()

    out_dir = RENDERS_P7 / "ART13_I5_Garden_Pump"
    out_dir.mkdir(parents=True, exist_ok=True)
    ground = p.get("ground_gravel", p["concrete_dark"])
    render_orbit_set(scene, out_dir, center=(0.0, 0.0, 1.6), radius=5.6, ground_mat=ground, ground_z=0.0, width=896, height=560, samples=16, lens=34.0, elev_deg=14.0, dist_mult=2.25)
    render_camera(scene, out_dir / "closeup_pump.png", loc=(3.8, -3.2, 1.45), target=(2.0, -0.1, 0.95), lens=38.0, width=896, height=560, samples=20, look="overcast", ground_mat=ground)
    render_camera(scene, out_dir / "gameplay_approach.png", loc=(-1.2, -10.8, 1.75), target=(0.0, -0.8, 1.95), lens=28.0, width=896, height=560, samples=18, look="sodium_dusk", ground_mat=ground)

    make_contact_sheet([
        ("Three Quarter", out_dir / "three_quarter.png"),
        ("Gameplay Dusk", out_dir / "gameplay_approach.png"),
        ("Pump & Basin Close-up", out_dir / "closeup_pump.png"),
        ("Back / Sheets & Barrel", out_dir / "back.png"),
    ], out_dir / "review_sheet.png", cols=2, tile_w=640, tile_h=400)

    r_exp = validate_export(glb_path, expected_max_actions=2, require_images=True)
    report = {
        "asset": "ART13_I5_Garden_Pump",
        "blend": str(blend_path.relative_to(REPO_ROOT)),
        "glb": str(glb_path.relative_to(REPO_ROOT)),
        "lod0_tris": r_mesh["total_lod0_tris"],
        "validation_mesh": r_mesh,
        "validation_textures": r_tex,
        "validation_rig": r_rig,
        "validation_export": r_exp,
    }
    write_json(REPO_ROOT / "blender" / "manifests" / "phase07_art13_pump.json", report)
    print("ART13_DONE tris=", r_mesh["total_lod0_tris"], "mesh_ok=", r_mesh["pass"], "tex_ok=", r_tex["pass"], "rig_ok=", r_rig["pass"], "exp_ok=", r_exp["pass"])


if __name__ == "__main__":
    clear_scene()
    build_garden_pump(bpy.context.scene)
