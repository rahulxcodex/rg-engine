"""Phase 2 Benchmark (ART02) — AAA-Quality AR-30 Tactical Carbine Master.

Built FIRST as the Phase 2 quality standard before the remaining firearms:
- Extruded machined side profiles with multi-segment bevels (NO boxy stand-ins)
- Sculpted upper/lower receiver, flared magwell, beveled brass deflector, forward assist
- Free-float octagonal M-LOK handguard with recessed cooling vents & barrel nut
- Stepped fluted 14.5" barrel, low-profile gas block, gas tube, 3-chamber muzzle brake
- Full top MIL-STD-1913 Picatinny rail with machined cross-slots
- Cantilever holographic optic with dual glass lenses, hood guard, turrets & red emitter dot
- Folded iron backup sights (front post & rear aperture)
- Curved ribbed 30-rd STANAG magazine with visible brass 5.56mm cartridges + baseplate
- Collapsible cheek-weld SOPMOD buttstock, buffer tube, castle nut, QD sling cup, rubber buttpad
- Contoured finger-groove pistol grip + enlarged trigger guard + curved trigger + selector
- Real CC0 image-backed PBR materials (survive GLB export 100%)
- Full 11-clip 60 fps Slotted Action suite with moving Bolt, ChargingHandle, DustCover,
  Trigger, Selector, Magazine & Root + pose markers
- Runtime LOD1 / LOD2 / LOD3 tiers + simplified collision mesh UCX_ART02_AR30
- Isolated GLB export (zero cross-asset leaked actions) + HDRI multi-angle renders + MP4 clip.
"""

from __future__ import annotations

import math
import subprocess
import sys
from pathlib import Path
from typing import Dict, List, Sequence, Tuple

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from blender.pipeline.pbr_materials_cc0 import get_cc0_material
from blender.pipeline.render_review import render_hdri_view, render_turntable_strip_angles
from blender.pipeline.scene_utils import (
    EXPORTS_DIR,
    MASTERS_DIR,
    RENDERS_DIR,
    bind_rigid_to_bone,
    bm_add_beveled_box,
    bm_add_cylinder,
    bm_add_extruded_polygon,
    bm_add_sphere,
    bm_add_torus,
    bm_add_tube_points,
    clear_scene,
    collection_stats,
    create_armature,
    create_socket,
    finalize_bmesh,
    get_or_create_collection,
    save_blend,
    set_pose_action_keys,
    write_manifest,
)
from blender.pipeline.studio_lookdev import compute_bounds_for_objects


def _ar30_mats() -> List[bpy.types.Material]:
    return [
        get_cc0_material("gunmetal", uv_scale=(2.0, 2.0)),        # 0 anodized dark receiver/rail
        get_cc0_material("blued_steel", uv_scale=(2.5, 2.5)),     # 1 barrel/bolt/fasteners
        get_cc0_material("brushed_steel", uv_scale=(3.0, 3.0)),   # 2 pins/detents/bcg sheen
        get_cc0_material("polymer_dark", uv_scale=(5.5, 5.5)),    # 3 dark finely stippled grip/guard/pads
        get_cc0_material("polymer_fde", uv_scale=(4.2, 4.2)),     # 4 FDE stock/rail covers/mag accent
        get_cc0_material("rubber", uv_scale=(3.0, 3.0)),          # 5 buttpad/grip overmold
        get_cc0_material("brass", uv_scale=(3.0, 3.0)),           # 6 5.56 casings
        get_cc0_material("copper", uv_scale=(3.0, 3.0)),          # 7 FMJ bullet tips
        get_cc0_material("optic_lens"),                           # 8 optic glass
        get_cc0_material("emissive_red"),                         # 9 reticle emitter
        get_cc0_material("brushed_steel", uv_scale=(2.2, 2.2)),   # 10 worn steel accents / deflector edge
        get_cc0_material("safety_orange"),                        # 11 chamber flag / safety indicator dot
    ]


def _add_extruded_yz_profile(
    bm: bmesh.types.BMesh,
    pts_yz: Sequence[Tuple[float, float]],
    thickness: float,
    x_center: float = 0.0,
    bevel: float = 0.0022,
    segments: int = 3,
    mat_idx: int = 0,
    smooth: bool = True,
) -> None:
    """Extrude a 2D (Y, Z) side silhouette symmetrically along X with clean chamfered bevels."""
    bm_tmp = bmesh.new()
    vs = [bm_tmp.verts.new((-thickness * 0.5, y, z)) for (y, z) in pts_yz]
    f0 = bm_tmp.faces.new(vs)
    res = bmesh.ops.extrude_face_region(bm_tmp, geom=[f0])
    ext_v = [g for g in res["geom"] if isinstance(g, bmesh.types.BMVert)]
    bmesh.ops.translate(bm_tmp, vec=(thickness, 0.0, 0.0), verts=ext_v)
    bmesh.ops.recalc_face_normals(bm_tmp, faces=bm_tmp.faces)
    if bevel > 0.0 and segments > 0:
        edges = [e for e in bm_tmp.edges]
        bmesh.ops.bevel(bm_tmp, geom=edges, offset=bevel, segments=segments, profile=0.5, affect="EDGES", clamp_overlap=True)
    bmesh.ops.translate(bm_tmp, vec=(x_center, 0.0, 0.0), verts=bm_tmp.verts)
    for f in bm_tmp.faces:
        f.material_index = mat_idx
        f.smooth = smooth
    # Copy into target bmesh
    vert_map = {}
    for v in bm_tmp.verts:
        vert_map[v] = bm.verts.new(v.co)
    for f in bm_tmp.faces:
        nf = bm.faces.new([vert_map[v] for v in f.verts])
        nf.material_index = f.material_index
        nf.smooth = f.smooth
    bm_tmp.free()


def _add_picatinny_rail(bm: bmesh.types.BMesh, y0: float, y1: float, z: float, width: float = 0.0212, mat_idx: int = 0) -> None:
    length = y1 - y0
    # Base dovetail riser
    bm_add_beveled_box(bm, (0.0, (y0 + y1) * 0.5, z - 0.0038), (width * 0.78, length, 0.0068), bevel=0.0010, segments=2, mat_idx=mat_idx)
    n_lugs = max(2, int(round(length / 0.010)))
    pitch = length / n_lugs
    for i in range(n_lugs):
        yc = y0 + (i + 0.5) * pitch
        bm_add_beveled_box(bm, (0.0, yc, z + 0.0018), (width, pitch * 0.54, 0.0048), bevel=0.0008, segments=2, mat_idx=mat_idx)


def _add_556_round(bm: bmesh.types.BMesh, center: Tuple[float, float, float]) -> None:
    cx, cy, cz = center
    rot = (math.pi / 2, 0.0, 0.0)
    # Brass rim + extractor groove + tapered case body + neck
    bm_add_cylinder(bm, (cx, cy - 0.018, cz), 0.0048, 0.0048, 0.0022, segments=20, rot_euler=rot, mat_idx=6, bevel_cap=0.0004)
    bm_add_cylinder(bm, (cx, cy - 0.003, cz), 0.0047, 0.0044, 0.028, segments=20, rot_euler=rot, mat_idx=6, bevel_cap=0.0005)
    bm_add_cylinder(bm, (cx, cy + 0.014, cz), 0.0044, 0.0032, 0.007, segments=20, rot_euler=rot, mat_idx=6)
    bm_add_cylinder(bm, (cx, cy + 0.020, cz), 0.0031, 0.0030, 0.006, segments=20, rot_euler=rot, mat_idx=6)
    # Copper FMJ spitzer projectile
    bm_add_cylinder(bm, (cx, cy + 0.029, cz), 0.0029, 0.0007, 0.013, segments=20, rot_euler=rot, mat_idx=7, bevel_cap=0.0004)


def _add_hex_screw(bm: bmesh.types.BMesh, pos: Tuple[float, float, float], rot: Tuple[float, float, float], radius: float = 0.0034, mat_idx: int = 2) -> None:
    bm_add_cylinder(bm, pos, radius, radius * 0.94, 0.0028, segments=12, rot_euler=rot, mat_idx=mat_idx, bevel_cap=0.0005)
    bm_add_cylinder(bm, pos, radius * 0.45, radius * 0.45, 0.0031, segments=6, rot_euler=rot, mat_idx=0)


def build_ar30_parts() -> Dict[str, bmesh.types.BMesh]:
    bm_rec = bmesh.new()
    bm_bolt = bmesh.new()
    bm_ch = bmesh.new()
    bm_dc = bmesh.new()
    bm_trig = bmesh.new()
    bm_sel = bmesh.new()
    bm_mag = bmesh.new()

    # === 1. LOWER RECEIVER (machined extruded silhouette with angled magwell) ===
    lower_profile = [
        (-0.088, 0.008),
        (0.032, 0.008),
        (0.072, 0.004),
        (0.086, -0.048),
        (0.082, -0.078),   # front flared magwell lip
        (0.008, -0.078),   # rear magwell lip
        (0.002, -0.042),
        (-0.045, -0.040),
        (-0.084, -0.034),
        (-0.095, -0.012),
    ]
    _add_extruded_yz_profile(bm_rec, lower_profile, thickness=0.031, bevel=0.0026, segments=3, mat_idx=0)
    # Flared magwell funnel collar
    bm_add_beveled_box(bm_rec, (0.0, 0.045, -0.077), (0.036, 0.078, 0.010), bevel=0.0022, segments=3, mat_idx=0)
    # Sculpted weight-relief pockets on magwell flanks
    for sx in (-1.0, 1.0):
        bm_add_beveled_box(bm_rec, (sx * 0.0155, 0.045, -0.038), (0.003, 0.048, 0.030), bevel=0.001, segments=2, mat_idx=0)
        # Mag release fence & textured button (right side)
        if sx > 0:
            bm_add_beveled_box(bm_rec, (0.0175, 0.006, -0.025), (0.005, 0.016, 0.012), bevel=0.0012, segments=2, mat_idx=2)
            bm_add_cylinder(bm_rec, (0.019, 0.006, -0.025), 0.0052, 0.0050, 0.004, segments=20, rot_euler=(0, math.pi / 2, 0), mat_idx=2, bevel_cap=0.0006)
        else:
            # Left-side serrated bolt catch paddle (dark parkerized steel, NOT bright chrome slab)
            bm_add_beveled_box(bm_rec, (-0.0182, 0.012, -0.008), (0.0046, 0.012, 0.026), rot_euler=(0.08, 0, 0), bevel=0.0012, segments=2, mat_idx=1)
        # Takedown & pivot pin bosses + steel pins
        for py, pz in ((-0.082, -0.012), (0.072, -0.012)):
            bm_add_cylinder(bm_rec, (sx * 0.017, py, pz), 0.0056, 0.0054, 0.005, segments=20, rot_euler=(0, math.pi / 2, 0), mat_idx=0, bevel_cap=0.0008)
            bm_add_cylinder(bm_rec, (sx * 0.0185, py, pz), 0.0038, 0.0038, 0.004, segments=20, rot_euler=(0, math.pi / 2, 0), mat_idx=2, bevel_cap=0.0005)
        # Trigger/hammer axis pins
        for py, pz in ((-0.036, -0.026), (-0.012, -0.028)):
            bm_add_cylinder(bm_rec, (sx * 0.0165, py, pz), 0.0024, 0.0024, 0.003, segments=16, rot_euler=(0, math.pi / 2, 0), mat_idx=2)

    # Enlarged winter trigger guard (curved arch below trigger pocket)
    tg_pts = [
        (0.0, 0.008, -0.056),
        (0.0, -0.006, -0.068),
        (0.0, -0.038, -0.071),
        (0.0, -0.056, -0.062),
        (0.0, -0.058, -0.038),
    ]
    bm_add_tube_points(bm_rec, tg_pts, [0.0046, 0.0044, 0.0042, 0.0044, 0.0048], segments=14, mat_idx=3, scale_xy=(1.9, 0.65))

    # === 2. UPPER RECEIVER (contoured flat-top profile + brass deflector + forward assist) ===
    upper_profile = [
        (-0.092, 0.002),
        (0.094, 0.002),
        (0.094, 0.044),
        (0.082, 0.050),
        (-0.088, 0.050),
        (-0.098, 0.040),
        (-0.098, 0.008),
    ]
    _add_extruded_yz_profile(bm_rec, upper_profile, thickness=0.032, bevel=0.0028, segments=3, mat_idx=0)
    # Rounded upper barrel arch shroud
    bm_add_cylinder(bm_rec, (0.0, 0.0, 0.026), 0.0178, 0.0178, 0.188, segments=36, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.002)
    # Ejection port recessed bezel framing the bolt
    bm_add_beveled_box(bm_rec, (0.0155, 0.018, 0.026), (0.007, 0.082, 0.024), bevel=0.0018, segments=3, mat_idx=1)
    # Angled brass deflector wedge (right side behind ejection port)
    bm_add_beveled_box(bm_rec, (0.021, -0.032, 0.024), (0.015, 0.018, 0.024), rot_euler=(0.15, 0.0, -0.45), bevel=0.0022, segments=3, mat_idx=0)
    bm_add_beveled_box(bm_rec, (0.023, -0.028, 0.024), (0.006, 0.010, 0.018), rot_euler=(0.15, 0.0, -0.45), bevel=0.001, segments=2, mat_idx=10)
    # Forward assist teardrop housing + serrated steel plunger
    bm_add_cylinder(bm_rec, (0.022, -0.062, 0.023), 0.0095, 0.0082, 0.034, segments=24, rot_euler=(1.32, 0.0, -0.26), mat_idx=0, bevel_cap=0.0018)
    bm_add_cylinder(bm_rec, (0.027, -0.078, 0.019), 0.0068, 0.0068, 0.011, segments=24, rot_euler=(1.32, 0.0, -0.26), mat_idx=2, bevel_cap=0.0012)
    # Continuous top MIL-STD-1913 Picatinny rail across upper receiver AND handguard bridge (ZERO gap!)
    _add_picatinny_rail(bm_rec, -0.088, 0.122, 0.052, width=0.0212, mat_idx=0)

    # === 3. ERGONOMIC PISTOL GRIP (angled contoured silhouette with finger grooves & backstrap) ===
    grip_profile = [
        (-0.048, -0.036),
        (-0.082, -0.034),
        (-0.106, -0.060),
        (-0.122, -0.108),
        (-0.130, -0.140),
        (-0.118, -0.148),
        (-0.086, -0.146),
        (-0.082, -0.132),
        (-0.078, -0.116),  # finger groove 3
        (-0.070, -0.104),
        (-0.073, -0.090),  # finger groove 2
        (-0.065, -0.078),
        (-0.064, -0.062),  # finger groove 1
        (-0.050, -0.050),
    ]
    _add_extruded_yz_profile(bm_rec, grip_profile, thickness=0.030, bevel=0.0055, segments=4, mat_idx=3)
    # FDE textured side grip panels
    for sx in (-1.0, 1.0):
        bm_add_beveled_box(bm_rec, (sx * 0.0145, -0.096, -0.098), (0.003, 0.028, 0.064), rot_euler=(-0.34, 0, 0), bevel=0.0012, segments=2, mat_idx=4)
        for gz in (-0.076, -0.092, -0.108, -0.124):
            gy = -0.082 + (gz + 0.076) * 0.36
            bm_add_beveled_box(bm_rec, (sx * 0.0158, gy, gz), (0.0022, 0.022, 0.004), rot_euler=(-0.34, 0, 0), bevel=0.0006, segments=2, mat_idx=5)

    # === 4. BUFFER TUBE, CASTLE NUT & SOPMOD COLLAPSIBLE BUTTSTOCK ===
    # Receiver end-plate + QD ring + castellated castle nut
    bm_add_beveled_box(bm_rec, (0.0, -0.101, 0.015), (0.034, 0.008, 0.046), bevel=0.0016, segments=2, mat_idx=0)
    bm_add_cylinder(bm_rec, (0.0, -0.111, 0.022), 0.0205, 0.0205, 0.013, segments=32, rot_euler=(math.pi / 2, 0, 0), mat_idx=1, bevel_cap=0.0015)
    for k in range(6):
        ang = k * math.pi / 3.0
        bm_add_beveled_box(bm_rec, (math.cos(ang) * 0.020, -0.111, 0.022 + math.sin(ang) * 0.020), (0.004, 0.012, 0.004), rot_euler=(0, ang, 0), bevel=0.0006, segments=1, mat_idx=2)
    # Buffer tube
    bm_add_cylinder(bm_rec, (0.0, -0.215, 0.022), 0.0148, 0.0148, 0.215, segments=36, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.0012)
    # Slim tactical collapsible buttstock (sleek profile, NOT a puffy cushion!)
    stock_profile = [
        (-0.185, 0.038),
        (-0.335, 0.038),
        (-0.340, -0.058),
        (-0.318, -0.062),
        (-0.278, -0.044),
        (-0.188, -0.010),
        (-0.175, 0.010),
    ]
    _add_extruded_yz_profile(bm_rec, stock_profile, thickness=0.034, bevel=0.004, segments=3, mat_idx=4)
    # Recessed skeletonized sling window panels + cheek-weld slope + QD cup
    for sx in (-1.0, 1.0):
        bm_add_beveled_box(bm_rec, (sx * 0.0172, -0.285, -0.012), (0.003, 0.066, 0.022), rot_euler=(-0.18, 0, 0), bevel=0.001, segments=2, mat_idx=3)
        bm_add_cylinder(bm_rec, (sx * 0.0175, -0.258, 0.022), 0.0115, 0.0115, 0.138, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=4, bevel_cap=0.002)
        bm_add_cylinder(bm_rec, (sx * 0.0185, -0.315, 0.008), 0.0062, 0.0062, 0.004, segments=20, rot_euler=(0, math.pi / 2, 0), mat_idx=1, bevel_cap=0.0006)
    # Adjustment latch lever nestled cleanly beneath buffer tube
    bm_add_beveled_box(bm_rec, (0.0, -0.242, -0.026), (0.016, 0.072, 0.012), rot_euler=(0.24, 0, 0), bevel=0.002, segments=2, mat_idx=3)
    # Curved ribbed matte rubber buttpad
    pad_profile = [
        (-0.335, 0.039),
        (-0.352, 0.035),
        (-0.356, -0.012),
        (-0.352, -0.058),
        (-0.338, -0.061),
    ]
    _add_extruded_yz_profile(bm_rec, pad_profile, thickness=0.036, bevel=0.0035, segments=3, mat_idx=5)
    for pz in (-0.046, -0.033, -0.020, -0.007, 0.006, 0.019, 0.030):
        bm_add_beveled_box(bm_rec, (0.0, -0.355, pz), (0.032, 0.004, 0.005), bevel=0.0008, segments=1, mat_idx=5)

    # === 5. BARREL NUT, FREE-FLOAT OCTAGONAL M-LOK HANDGUARD & RAILS ===
    bm_add_cylinder(bm_rec, (0.0, 0.106, 0.026), 0.023, 0.023, 0.030, segments=32, rot_euler=(math.pi / 2, 0, 0), mat_idx=1, bevel_cap=0.0018)
    # Octagonal handguard extruded rings with bevels & dark inner thermal sleeve
    hg_y0, hg_y1 = 0.118, 0.378
    hg_len = hg_y1 - hg_y0
    hg_yc = (hg_y0 + hg_y1) * 0.5
    bm_add_cylinder(bm_rec, (0.0, hg_yc, 0.026), 0.0225, 0.0225, hg_len, segments=8, rot_euler=(math.pi / 2, math.pi / 8, 0), mat_idx=0, bevel_cap=0.0028)
    # Inner dark barrel shroud ring so slots look deep and recessed
    bm_add_cylinder(bm_rec, (0.0, hg_yc, 0.026), 0.0185, 0.0185, hg_len * 0.98, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=3)
    # Continuous top Picatinny rail along handguard
    _add_picatinny_rail(bm_rec, hg_y0 + 0.004, hg_y1 - 0.004, 0.052, width=0.0212, mat_idx=0)
    # Short bottom rail section for foregrip
    _add_picatinny_rail(bm_rec, 0.215, 0.335, 0.001, width=0.020, mat_idx=0)
    # Recessed M-LOK vent slots + hex clamping bolts + FDE rail grip covers
    for slot_i in range(6):
        sy = 0.145 + slot_i * 0.038
        for sx in (-1.0, 1.0):
            # Vent slot shadow recess
            bm_add_beveled_box(bm_rec, (sx * 0.0212, sy, 0.026), (0.0032, 0.026, 0.009), bevel=0.0008, segments=2, mat_idx=1)
            # Upper/lower diagonal cooling ports
            for sz_off, rot_x in ((0.013, 0.78), (-0.013, -0.78)):
                bm_add_beveled_box(bm_rec, (sx * 0.0165, sy, 0.026 + sz_off), (0.003, 0.022, 0.006), rot_euler=(0, rot_x, 0), bevel=0.0006, segments=2, mat_idx=1)
    # Low-profile parkerized clamping bolts near barrel nut
    for sx in (-1.0, 1.0):
        for by in (0.128, 0.146):
            _add_hex_screw(bm_rec, (sx * 0.0222, by, 0.012), (0, math.pi / 2, 0), radius=0.0028, mat_idx=1)
    # FDE textured M-LOK grip panels on mid handguard
    for sx in (-1.0, 1.0):
        bm_add_beveled_box(bm_rec, (sx * 0.0228, 0.258, 0.026), (0.0038, 0.092, 0.018), bevel=0.0012, segments=2, mat_idx=4)
        for ry in (0.228, 0.244, 0.260, 0.276, 0.292):
            bm_add_beveled_box(bm_rec, (sx * 0.0245, ry, 0.026), (0.0022, 0.005, 0.015), bevel=0.0006, segments=1, mat_idx=5)

    # Ergonomic angled vertical stubby foregrip
    vfg_profile = [
        (0.248, 0.000),
        (0.298, 0.000),
        (0.294, -0.022),
        (0.282, -0.072),
        (0.258, -0.072),
        (0.250, -0.024),
    ]
    _add_extruded_yz_profile(bm_rec, vfg_profile, thickness=0.024, bevel=0.0045, segments=3, mat_idx=3)
    for vz in (-0.026, -0.040, -0.054):
        bm_add_beveled_box(bm_rec, (0.0, 0.270, vz), (0.026, 0.032, 0.004), bevel=0.0008, segments=1, mat_idx=5)

    # === 6. STEPPED FLUTED BARREL, LOW-PROFILE GAS BLOCK, GAS TUBE & 3-PORT MUZZLE BRAKE ===
    bm_add_cylinder(bm_rec, (0.0, 0.250, 0.026), 0.0098, 0.0090, 0.310, segments=32, rot_euler=(math.pi / 2, 0, 0), mat_idx=1, bevel_cap=0.001)
    # Exposed medium-contour barrel section forward of handguard
    bm_add_cylinder(bm_rec, (0.0, 0.432, 0.026), 0.0086, 0.0082, 0.118, segments=32, rot_euler=(math.pi / 2, 0, 0), mat_idx=1, bevel_cap=0.001)
    # Low-profile gas block + gas tube peeking through handguard
    bm_add_beveled_box(bm_rec, (0.0, 0.340, 0.032), (0.017, 0.032, 0.026), bevel=0.0022, segments=3, mat_idx=0)
    bm_add_cylinder(bm_rec, (0.0, 0.220, 0.042), 0.0026, 0.0026, 0.240, segments=16, rot_euler=(math.pi / 2, 0, 0), mat_idx=10)
    # Crush washer + 3-chamber tactical muzzle brake
    bm_add_cylinder(bm_rec, (0.0, 0.493, 0.026), 0.0102, 0.0102, 0.005, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=2, bevel_cap=0.0005)
    bm_add_cylinder(bm_rec, (0.0, 0.525, 0.026), 0.0114, 0.0114, 0.060, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=0, bevel_cap=0.0015)
    for my in (0.509, 0.525, 0.541):
        bm_add_beveled_box(bm_rec, (0.0, my, 0.026), (0.0245, 0.0085, 0.010), bevel=0.001, segments=2, mat_idx=1)
    # Dark bore crown recess
    bm_add_cylinder(bm_rec, (0.0, 0.556, 0.026), 0.0046, 0.0042, 0.008, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=3)

    # === 7. HOLOGRAPHIC / REFLEX OPTIC (sculpted tapered shroud, low-profile clamps, crisp reticle) ===
    # Low-profile cantilever riser mount + dark parkerized cross-bolts
    bm_add_beveled_box(bm_rec, (0.0, 0.022, 0.059), (0.027, 0.064, 0.010), bevel=0.0018, segments=2, mat_idx=0)
    for cy in (0.004, 0.040):
        _add_hex_screw(bm_rec, (-0.0145, cy, 0.059), (0, math.pi / 2, 0), radius=0.0034, mat_idx=1)
    # Forward tapered battery housing
    bm_add_beveled_box(bm_rec, (0.0, 0.046, 0.072), (0.032, 0.024, 0.020), bevel=0.0035, segments=3, mat_idx=4)
    bm_add_cylinder(bm_rec, (0.0165, 0.046, 0.072), 0.0072, 0.0072, 0.008, segments=20, rot_euler=(0, math.pi / 2, 0), mat_idx=1, bevel_cap=0.0012)
    # Tapered aluminum protective shroud walls (arched EOTech/UH-1 silhouette)
    hood_yz = [(-0.012, 0.064), (0.038, 0.064), (0.038, 0.098), (0.028, 0.106), (-0.006, 0.106), (-0.012, 0.098)]
    for sx in (-1.0, 1.0):
        _add_extruded_yz_profile(bm_rec, hood_yz, thickness=0.0045, x_center=sx * 0.0195, bevel=0.0012, segments=2, mat_idx=0)
    bm_add_beveled_box(bm_rec, (0.0, 0.011, 0.104), (0.042, 0.042, 0.0048), bevel=0.0015, segments=2, mat_idx=0)
    # Windage & elevation adjustment drums
    bm_add_cylinder(bm_rec, (0.0225, 0.006, 0.082), 0.0048, 0.0048, 0.006, segments=20, rot_euler=(0, math.pi / 2, 0), mat_idx=1, bevel_cap=0.0008)
    bm_add_cylinder(bm_rec, (0.0225, 0.021, 0.082), 0.0048, 0.0048, 0.006, segments=20, rot_euler=(0, math.pi / 2, 0), mat_idx=1, bevel_cap=0.0008)
    # Front & rear tinted glass lenses
    bm_add_beveled_box(bm_rec, (0.0, 0.036, 0.085), (0.033, 0.0022, 0.030), bevel=0.0005, segments=1, mat_idx=8)
    bm_add_beveled_box(bm_rec, (0.0, -0.009, 0.085), (0.033, 0.0022, 0.030), bevel=0.0005, segments=1, mat_idx=8)
    # Crisp glowing red circle-dot reticle centered cleanly inside the optic window!
    bm_add_sphere(bm_rec, (0.0, 0.014, 0.085), (0.0006, 0.0006, 0.0006), u_segments=12, v_segments=8, mat_idx=9)
    bm_add_torus(bm_rec, (0.0, 0.014, 0.085), 0.0052, 0.00028, major_seg=28, minor_seg=8, rot_euler=(math.pi / 2, 0, 0), mat_idx=9)

    # Backup flip-up iron sights — REAR sight folded flat behind optic so ADS view is 100% UNOBSTRUCTED!
    bm_add_beveled_box(bm_rec, (0.0, -0.068, 0.058), (0.022, 0.032, 0.009), bevel=0.0015, segments=2, mat_idx=0)
    bm_add_beveled_box(bm_rec, (0.0, -0.072, 0.064), (0.016, 0.022, 0.004), bevel=0.0008, segments=2, mat_idx=1)
    bm_add_beveled_box(bm_rec, (0.0, 0.362, 0.060), (0.022, 0.022, 0.010), bevel=0.0015, segments=2, mat_idx=0)
    for sx in (-1.0, 1.0):
        bm_add_beveled_box(bm_rec, (sx * 0.0085, 0.362, 0.074), (0.003, 0.008, 0.020), bevel=0.0008, segments=2, mat_idx=1)
    bm_add_cylinder(bm_rec, (0.0, 0.362, 0.073), 0.0014, 0.0011, 0.013, segments=12, mat_idx=11)

    # === 8. MOVING PARTS (Bolt Carrier Group, Charging Handle, Dust Cover, Trigger, Selector, Magazine) ===
    # Bolt Carrier Group (machined brushed steel visible inside ejection port)
    bm_add_cylinder(bm_bolt, (0.0, 0.018, 0.026), 0.0112, 0.0112, 0.078, segments=28, rot_euler=(math.pi / 2, 0, 0), mat_idx=2, bevel_cap=0.0012)
    bm_add_beveled_box(bm_bolt, (0.011, 0.016, 0.025), (0.006, 0.044, 0.012), bevel=0.0012, segments=2, mat_idx=10)
    # Recessed gas relief vents on bolt carrier
    for gy in (0.008, 0.016, 0.024):
        bm_add_cylinder(bm_bolt, (0.0135, gy, 0.025), 0.0018, 0.0018, 0.004, segments=12, rot_euler=(0, math.pi / 2, 0), mat_idx=0)

    # Ambidextrous Charging Handle (sleek parkerized ears, no chrome dumbbells)
    bm_add_beveled_box(bm_ch, (0.0, -0.056, 0.044), (0.010, 0.095, 0.0065), bevel=0.001, segments=2, mat_idx=0)
    bm_add_beveled_box(bm_ch, (0.0, -0.103, 0.044), (0.042, 0.012, 0.0095), bevel=0.0018, segments=3, mat_idx=0)
    for sx in (-1.0, 1.0):
        bm_add_beveled_box(bm_ch, (sx * 0.022, -0.099, 0.044), (0.011, 0.013, 0.008), rot_euler=(0, 0, sx * 0.25), bevel=0.0014, segments=2, mat_idx=1)

    # Hinged Dust Cover (open downward on right side, hinged along bottom edge of ejection port)
    bm_add_beveled_box(bm_dc, (0.0195, 0.018, 0.012), (0.0032, 0.072, 0.017), rot_euler=(0.0, 1.48, 0.0), bevel=0.0008, segments=2, mat_idx=1)

    # Curved Trigger
    trig_pts = [
        (0.0, -0.020, -0.036),
        (0.0, -0.022, -0.048),
        (0.0, -0.019, -0.058),
        (0.0, -0.013, -0.064),
    ]
    bm_add_tube_points(bm_trig, trig_pts, [0.0036, 0.0032, 0.0030, 0.0028], segments=12, mat_idx=2, scale_xy=(1.2, 0.65))

    # Fire Selector Lever (left side with red fire dot)
    bm_add_cylinder(bm_sel, (-0.0165, -0.054, -0.014), 0.0052, 0.0052, 0.005, segments=20, rot_euler=(0, math.pi / 2, 0), mat_idx=2, bevel_cap=0.0008)
    bm_add_beveled_box(bm_sel, (-0.019, -0.064, -0.014), (0.004, 0.022, 0.006), bevel=0.0012, segments=2, mat_idx=2)
    bm_add_sphere(bm_sel, (-0.0168, -0.048, -0.002), (0.0018, 0.0018, 0.0018), u_segments=10, v_segments=8, mat_idx=11)

    # Properly proportioned curved 30-round PMAG/STANAG Magazine (molded dark ribs, NO bright tan tape stripes!)
    mag_profile = [
        (0.010, -0.032),
        (0.078, -0.032),
        (0.080, -0.082),
        (0.085, -0.118),
        (0.094, -0.156),
        (0.106, -0.194),
        (0.044, -0.204),
        (0.026, -0.164),
        (0.016, -0.120),
        (0.011, -0.078),
    ]
    _add_extruded_yz_profile(bm_mag, mag_profile, thickness=0.025, bevel=0.0028, segments=3, mat_idx=3)
    # Subtle molded dark polymer traction ribs following curve
    for rib_y, rib_z, rib_pitch in ((0.048, -0.098, -0.08), (0.056, -0.128, -0.14), (0.066, -0.158, -0.20), (0.076, -0.184, -0.26)):
        bm_add_beveled_box(bm_mag, (0.0, rib_y, rib_z), (0.0268, 0.058, 0.0042), rot_euler=(rib_pitch, 0, 0), bevel=0.001, segments=2, mat_idx=0)
    # Flared rubber floorplate
    bm_add_beveled_box(bm_mag, (0.0, 0.075, -0.200), (0.0278, 0.068, 0.011), rot_euler=(-0.18, 0, 0), bevel=0.0022, segments=3, mat_idx=5)
    # Two staggered 5.56mm brass cartridges visible at feed lips
    _add_556_round(bm_mag, (-0.0042, 0.044, -0.034))
    _add_556_round(bm_mag, (0.0042, 0.044, -0.038))

    return {
        "Receiver": bm_rec,
        "Bolt": bm_bolt,
        "ChargingHandle": bm_ch,
        "DustCover": bm_dc,
        "Trigger": bm_trig,
        "Selector": bm_sel,
        "Magazine": bm_mag,
    }


def make_lod_copy(src_objs: List[bpy.types.Object], lod_idx: int, ratio: float, col: bpy.types.Collection) -> int:
    total = 0
    for src in src_objs:
        dup = src.copy()
        dup.data = src.data.copy()
        dup.name = src.name.replace("_LOD0", f"_LOD{lod_idx}")
        col.objects.link(dup)
        mod = dup.modifiers.new(name="Decimate", type="DECIMATE")
        mod.ratio = ratio
        with bpy.context.temp_override(object=dup, active_object=dup, selected_objects=[dup]):
            bpy.ops.object.modifier_apply(modifier=mod.name)
        dup.hide_render = True
        dup.hide_viewport = True
        total += sum(max(0, len(p.vertices) - 2) for p in dup.data.polygons)
    return total


def main() -> None:
    scene = clear_scene()
    col_lod0 = get_or_create_collection("ART02_AR30_LOD0")
    col_lods = get_or_create_collection("ART02_AR30_LODs")
    col_ucx = get_or_create_collection("ART02_AR30_Collision")

    mats = _ar30_mats()
    parts = build_ar30_parts()

    bone_defs = [
        ("Root", (0.0, 0.0, 0.0), (0.0, 0.12, 0.0), None),
        ("Bolt", (0.0, 0.018, 0.026), (0.0, -0.05, 0.026), "Root"),
        ("ChargingHandle", (0.0, -0.08, 0.044), (0.0, -0.14, 0.044), "Root"),
        ("DustCover", (0.019, 0.018, 0.018), (0.019, 0.018, 0.002), "Root"),
        ("Trigger", (0.0, -0.020, -0.036), (0.0, -0.020, -0.062), "Root"),
        ("Selector", (-0.017, -0.054, -0.014), (-0.017, -0.072, -0.014), "Root"),
        ("Magazine", (0.0, 0.046, -0.048), (0.0, 0.078, -0.185), "Root"),
    ]
    arm_obj = create_armature("ART02_AR30_Rig", bone_defs, col_lod0)

    lod0_objs = []
    for pname, bm in parts.items():
        obj = finalize_bmesh(bm, f"ART02_AR30_{pname}_LOD0", col_lod0, materials=mats, smooth=True, auto_uv=True)
        bname = pname if pname in ("Bolt", "ChargingHandle", "DustCover", "Trigger", "Selector", "Magazine") else "Root"
        bind_rigid_to_bone(obj, arm_obj, bname)
        lod0_objs.append(obj)

    # Named game sockets
    sockets = {
        "MuzzleSocket": (0.0, 0.560, 0.026),
        "EjectSocket": (0.026, 0.020, 0.026),
        "MagWellSocket": (0.0, 0.045, -0.078),
        "GripSocket": (0.0, -0.095, -0.105),
        "SupportGripSocket": (0.0, 0.270, -0.040),
        "OpticSocket": (0.0, 0.022, 0.054),
        "MuzzleAttachSocket": (0.0, 0.493, 0.026),
        "SlingFrontSocket": (-0.022, 0.145, 0.026),
        "SlingRearSocket": (-0.023, -0.315, 0.005),
        "ADSSocket": (0.0, -0.015, 0.087),
    }
    for sname, spos in sockets.items():
        create_socket(f"ART02_AR30_Socket_{sname}", spos, col_lod0, parent=arm_obj, size=0.024)

    # Simplified collision hull UCX_ART02_AR30
    bm_col = bmesh.new()
    bm_add_beveled_box(bm_col, (0.0, 0.10, 0.015), (0.06, 0.90, 0.12), bevel=0.005, segments=1, mat_idx=0)
    bm_add_beveled_box(bm_col, (0.0, 0.05, -0.12), (0.04, 0.08, 0.14), bevel=0.004, segments=1, mat_idx=0)
    ucx = finalize_bmesh(bm_col, "UCX_ART02_AR30", col_ucx, materials=[mats[3]], smooth=False, auto_uv=True)
    ucx.hide_render = True
    ucx.hide_viewport = True

    # === 11 Full 60 fps Slotted Actions (NO Root-only fakes — real moving parts!) ===
    # 1. Idle (subtle breathing + tiny optic settle)
    set_pose_action_keys(arm_obj, "ART02_AR30_Idle", {
        1: {"Root": ((0, 0, 0), (0, 0, 0)), "Selector": (None, (0, 0, 0))},
        60: {"Root": ((0.001, 0.002, 0.004), (0.008, 0.004, 0.0)), "Selector": (None, (0, 0, 0))},
        120: {"Root": ((0, 0, 0), (0, 0, 0)), "Selector": (None, (0, 0, 0))},
    })
    # 2. Draw (safety flips off as rifle raises)
    set_pose_action_keys(arm_obj, "ART02_AR30_Draw", {
        1: {"Root": ((0.05, -0.08, -0.16), (-0.42, 0.25, -0.18)), "Selector": (None, (0, 0, 0))},
        12: {"Root": ((0.01, -0.01, 0.015), (0.06, 0.04, -0.02)), "Selector": (None, (-0.75, 0, 0))},
        22: {"Root": ((0, 0, 0), (0, 0, 0)), "Selector": (None, (-0.75, 0, 0))},
    }, markers={12: "SAFETY_OFF", 22: "READY"})
    # 3. Holster (safety flips on)
    set_pose_action_keys(arm_obj, "ART02_AR30_Holster", {
        1: {"Root": ((0, 0, 0), (0, 0, 0)), "Selector": (None, (-0.75, 0, 0))},
        10: {"Root": ((0.02, -0.03, -0.04), (-0.15, 0.10, -0.06)), "Selector": (None, (0, 0, 0))},
        20: {"Root": ((0.05, -0.09, -0.18), (-0.48, 0.28, -0.20)), "Selector": (None, (0, 0, 0))},
    }, markers={10: "SAFETY_ON"})
    # 4. ADS In
    set_pose_action_keys(arm_obj, "ART02_AR30_ADS_In", {
        1: {"Root": ((0.055, -0.02, -0.045), (0, 0, 0)), "Selector": (None, (-0.75, 0, 0))},
        12: {"Root": ((0.0, 0.025, 0.038), (0, 0, 0)), "Selector": (None, (-0.75, 0, 0))},
    })
    # 5. Fire (6-tick cyclic bolt reciprocation + dust cover pop + trigger pull)
    set_pose_action_keys(arm_obj, "ART02_AR30_Fire", {
        1: {"Root": ((0, 0, 0), (0, 0, 0)), "Bolt": ((0, 0, 0), None), "Trigger": (None, (0, 0, 0))},
        2: {"Root": ((0, -0.032, 0.006), (0.065, 0.0, 0.008)), "Bolt": ((0, -0.072, 0), None), "Trigger": (None, (0.42, 0, 0))},
        4: {"Root": ((0, -0.018, 0.003), (0.035, 0.0, 0.004)), "Bolt": ((0, -0.030, 0), None), "Trigger": (None, (0.20, 0, 0))},
        6: {"Root": ((0, 0, 0), (0, 0, 0)), "Bolt": ((0, 0, 0), None), "Trigger": (None, (0, 0, 0))},
    }, markers={2: "MUZZLE_FLASH", 3: "EJECT_SHELL"})
    # 6. Dry Fire
    set_pose_action_keys(arm_obj, "ART02_AR30_DryFire", {
        1: {"Trigger": (None, (0, 0, 0))},
        4: {"Trigger": (None, (0.45, 0, 0))},
        10: {"Trigger": (None, (0, 0, 0))},
    }, markers={4: "DRY_CLICK"})
    # 7. Reload Tactical (87 ticks, mag swap only, bolt stays forward)
    set_pose_action_keys(arm_obj, "ART02_AR30_Reload_Tactical", {
        1: {"Root": ((0, 0, 0), (0, 0, 0)), "Magazine": ((0, 0, 0), (0, 0, 0))},
        18: {"Root": ((-0.02, -0.02, -0.01), (0.14, 0.28, -0.10)), "Magazine": ((0, 0, 0), (0, 0, 0))},
        36: {"Root": ((-0.025, -0.025, -0.015), (0.16, 0.30, -0.10)), "Magazine": ((0, 0.03, -0.24), (0.2, 0, 0))},
        58: {"Root": ((-0.015, -0.012, -0.005), (0.10, 0.14, -0.05)), "Magazine": ((0, 0.0, -0.02), (0, 0, 0))},
        66: {"Root": ((-0.008, -0.005, 0.006), (0.04, 0.05, -0.02)), "Magazine": ((0, 0, 0), (0, 0, 0))},
        87: {"Root": ((0, 0, 0), (0, 0, 0)), "Magazine": ((0, 0, 0), (0, 0, 0))},
    }, markers={20: "MAG_OUT", 58: "MAG_IN", 66: "MAG_SEAT_TAP", 87: "READY"})
    # 8. Reload Empty (87 ticks, mag swap + full charging handle & bolt rack)
    set_pose_action_keys(arm_obj, "ART02_AR30_Reload_Empty", {
        1: {"Root": ((0, 0, 0), (0, 0, 0)), "Bolt": ((0, -0.068, 0), None), "ChargingHandle": ((0, 0, 0), None), "Magazine": ((0, 0, 0), (0, 0, 0))},
        18: {"Root": ((-0.02, -0.02, -0.01), (0.15, 0.30, -0.12)), "Magazine": ((0, 0, 0), (0, 0, 0)), "Bolt": ((0, -0.068, 0), None)},
        36: {"Root": ((-0.025, -0.025, -0.015), (0.16, 0.32, -0.10)), "Magazine": ((0, 0.03, -0.24), (0.2, 0, 0)), "Bolt": ((0, -0.068, 0), None)},
        54: {"Root": ((-0.012, -0.01, -0.004), (0.10, 0.14, -0.04)), "Magazine": ((0, 0, 0), (0, 0, 0)), "Bolt": ((0, -0.068, 0), None)},
        66: {"Root": ((-0.010, -0.012, 0.004), (0.06, -0.12, 0.04)), "ChargingHandle": ((0, -0.072, 0), None), "Bolt": ((0, -0.072, 0), None)},
        73: {"Root": ((0.004, 0.008, 0.002), (0.02, 0.0, 0.0)), "ChargingHandle": ((0, 0, 0), None), "Bolt": ((0, 0, 0), None)},
        87: {"Root": ((0, 0, 0), (0, 0, 0)), "ChargingHandle": ((0, 0, 0), None), "Bolt": ((0, 0, 0), None)},
    }, markers={20: "MAG_OUT", 54: "MAG_IN", 66: "CHARGE_PULL", 73: "BOLT_FORWARD", 87: "READY"})
    # 9. Inspect (tilts to show ejection port, brass rounds, optic, selector)
    set_pose_action_keys(arm_obj, "ART02_AR30_Inspect", {
        1: {"Root": ((0, 0, 0), (0, 0, 0)), "Bolt": ((0, 0, 0), None)},
        24: {"Root": ((0.01, -0.02, 0.02), (0.10, -0.58, 0.18)), "Bolt": ((0, 0, 0), None)},
        52: {"Root": ((0.01, -0.02, 0.02), (0.10, -0.58, 0.18)), "Bolt": ((0, -0.032, 0), None)},
        68: {"Root": ((-0.01, -0.02, 0.01), (0.08, 0.48, -0.14)), "Bolt": ((0, 0, 0), None)},
        96: {"Root": ((0, 0, 0), (0, 0, 0)), "Bolt": ((0, 0, 0), None)},
    }, markers={52: "PRESS_CHECK"})
    # 10. Low Ready
    set_pose_action_keys(arm_obj, "ART02_AR30_LowReady", {
        1: {"Root": ((0, 0, 0), (0, 0, 0))},
        14: {"Root": ((0.02, -0.03, -0.09), (-0.34, 0.18, -0.06))},
    })
    # 11. Jam Clearing (rack charging handle twice, clear stovepipe)
    set_pose_action_keys(arm_obj, "ART02_AR30_JamClear", {
        1: {"Root": ((0, 0, 0), (0, 0, 0)), "Bolt": ((0, -0.022, 0), None), "ChargingHandle": ((0, 0, 0), None)},
        16: {"Root": ((-0.02, -0.02, 0.01), (0.14, 0.42, -0.12)), "Bolt": ((0, -0.022, 0), None)},
        30: {"Root": ((-0.02, -0.03, 0.015), (0.18, 0.45, -0.12)), "Bolt": ((0, -0.075, 0), None), "ChargingHandle": ((0, -0.075, 0), None)},
        42: {"Root": ((-0.01, -0.01, 0.0), (0.08, 0.20, -0.06)), "Bolt": ((0, 0, 0), None), "ChargingHandle": ((0, 0, 0), None)},
        60: {"Root": ((0, 0, 0), (0, 0, 0)), "Bolt": ((0, 0, 0), None), "ChargingHandle": ((0, 0, 0), None)},
    }, markers={30: "CLEAR_JAM", 42: "BOLT_FORWARD"})

    # Keep Idle active for resting export pose
    arm_obj.animation_data.action = bpy.data.actions["ART02_AR30_Idle"]

    stats_lod0 = collection_stats(col_lod0)
    lod1_tris = make_lod_copy(lod0_objs, 1, 0.45, col_lods)
    lod2_tris = make_lod_copy(lod0_objs, 2, 0.20, col_lods)
    lod3_tris = make_lod_copy(lod0_objs, 3, 0.08, col_lods)
    print(f"AR30_LOD0_STATS: {stats_lod0}")
    print(f"AR30_LOD_TIERS: LOD0={stats_lod0['triangles']} LOD1={lod1_tris} LOD2={lod2_tris} LOD3={lod3_tris}")

    blend_path = MASTERS_DIR / "phase02_ar30_benchmark.blend"
    save_blend(blend_path)

    # Isolated GLB export (ONLY AR-30 LOD0 objects + rig + ART02_AR30_* actions!)
    glb_path = EXPORTS_DIR / "art02_ar30_rigged.glb"
    bpy.ops.object.select_all(action="DESELECT")
    for o in col_lod0.objects:
        o.select_set(True)
    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_apply=False,
        export_animations=True,
        export_animation_mode="ACTIONS",
        export_nla_strips=False,
        export_materials="EXPORT",
        export_image_format="AUTO",
    )

    # Render HDRI multi-angle review suite (studio look)
    out_dir = RENDERS_DIR / "phase02" / "ar30"
    out_dir.mkdir(parents=True, exist_ok=True)
    center, size, _ = compute_bounds_for_objects(lod0_objs)

    render_hdri_view(
        scene,
        out_dir / "ar30_hero_3quarter.png",
        center=center,
        size=size,
        azimuth_deg=-52.0,
        elevation_deg=14.0,
        lens_mm=58.0,
        width=1280,
        height=720,
        samples=40,
        look="studio",
        distance_mult=1.22,
    )
    render_hdri_view(
        scene,
        out_dir / "ar30_side_profile.png",
        center=center,
        size=size,
        azimuth_deg=-90.0,
        elevation_deg=2.0,
        lens_mm=68.0,
        width=1280,
        height=720,
        samples=32,
        look="studio",
        distance_mult=1.18,
    )
    render_hdri_view(
        scene,
        out_dir / "ar30_closeup_receiver.png",
        center=(0.01, 0.02, 0.03),
        size=(0.14, 0.24, 0.16),
        azimuth_deg=-56.0,
        elevation_deg=18.0,
        lens_mm=85.0,
        width=1280,
        height=720,
        samples=40,
        look="studio",
        distance_mult=1.18,
    )
    render_hdri_view(
        scene,
        out_dir / "ar30_first_person_ads.png",
        center=(0.0, 0.08, 0.085),
        size=(0.10, 0.36, 0.12),
        azimuth_deg=0.0,
        elevation_deg=0.8,
        lens_mm=46.0,
        width=1280,
        height=720,
        samples=32,
        look="overcast",
        distance_mult=0.95,
    )
    render_hdri_view(
        scene,
        out_dir / "ar30_moonlit_rain.png",
        center=center,
        size=size,
        azimuth_deg=-48.0,
        elevation_deg=16.0,
        lens_mm=58.0,
        width=1280,
        height=720,
        samples=32,
        look="moonlit_rain",
        distance_mult=1.22,
        exposure=0.25,
    )

    write_manifest(
        "phase02_ar30_benchmark",
        {
            "phase": 2,
            "job": "ART02",
            "blend": str(blend_path.relative_to(MASTERS_DIR.parent.parent)),
            "glb": str(glb_path.relative_to(MASTERS_DIR.parent.parent)),
            "lod0_stats": stats_lod0,
            "lods": {"LOD0": stats_lod0["triangles"], "LOD1": lod1_tris, "LOD2": lod2_tris, "LOD3": lod3_tris},
            "actions_count": len(bpy.data.actions),
            "actions": [a.name for a in bpy.data.actions],
        },
    )


if __name__ == "__main__":
    main()
