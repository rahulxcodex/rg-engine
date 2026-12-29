#!/usr/bin/env python3
"""Phase 12 — District A/B Equipment & Weapon GLBs + Shared Karst Valley Prop Kits (Iteration 2).

Equipment (matching Second-Bell-Equipment-Atlas.md & Missing-Assets-and-Audio.md):
  IC22_Resin            — amber meniscus glass jar, curved glossy white drips below threaded lid
  IC37_BoltBundle       — six 65cm crossbow bolts, alternating ochre fins, flat cinched web ties
  IC43_Sling            — woven olive sling, flat coil, twin pinned brass D-ring ends, tri-glide buckle
  IC45_PaddedStock      — contoured walnut stock, stitched leather recoil pad, cross-laced eyelets, hollow socket
  IC47_QuiltedJacket    — plum diamond quilted jacket, continuous shoulders, folded corduroy collar, inner cream lining
  IC64_Snowglass_S3     — 112x7x23cm precision rifle, tapered shroud, green felt comb bands,
                          bridge sight, brass 3-step frost range plate, slim tray & hinged felt leaf

Shared Karst Valley Environment & Prop Kits (multi-node semantic splits!):
  P8_Vegetation_Cards            — DryFescue, WetSedge, ShrubFernCards, ReedsCattails, G07_AltVegetation
  P8_RoadModules                 — Road_Straight_Curb, Road_Puddle, Viaduct_Span, Jersey_Barrier_Chevron, Road_Washout_End
  P8_Wayfinding_Signs_Markers    — Signpost_A1_Extractor, Signpost_B2_Lookout, Signpost_Return_Arrow, Route_Markers_Orange
  P10_PA_Outdoor_Horn_Mast_Plinth — bolted plinth, conduit, junction box, swivel-yoke enamel horns (A4/B3)
"""
from __future__ import annotations

import argparse
import math
import random
import sys
from pathlib import Path
from typing import Sequence, Tuple

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from ab_common import (
    bm_box,
    bm_box_xf,
    bm_card_with_uv,
    bm_cyl,
    bm_cyl_xf,
    bm_strut,
    bm_torus,
    bm_tube,
    build_ab_palette,
    clear_scene,
    export_audit_package,
    finalize_bm,
    get_col,
    smart_box_uv_unassigned,
)


def _parse_args() -> str:
    argv = sys.argv
    if "--" in argv:
        argv = argv[argv.index("--") + 1 :]
    else:
        argv = []
    ap = argparse.ArgumentParser()
    ap.add_argument("--asset", default="ALL")
    return ap.parse_args(argv).asset


def _ground_bmesh(bm: bmesh.types.BMesh, target_z: float = 0.0) -> float:
    if not bm.verts:
        return 0.0
    min_z = min(v.co.z for v in bm.verts)
    dz = target_z - min_z
    if abs(dz) > 1e-6:
        bmesh.ops.translate(bm, vec=(0.0, 0.0, dz), verts=bm.verts)
    return dz


def _bm_loft_rings(bm: bmesh.types.BMesh, rings: Sequence[Sequence[Vector]], mat_idx: int = 0, cap_start: bool = True, cap_end: bool = True, smooth: bool = True) -> None:
    v_rings = [[bm.verts.new(p) for p in ring] for ring in rings]
    n = len(v_rings[0])
    for i in range(len(v_rings) - 1):
        r0, r1 = v_rings[i], v_rings[i + 1]
        for s in range(n):
            sn = (s + 1) % n
            f = bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
            f.material_index = mat_idx
            f.smooth = smooth
    if cap_start:
        f = bm.faces.new(list(reversed(v_rings[0])))
        f.material_index = mat_idx
        f.smooth = False
    if cap_end:
        f = bm.faces.new(v_rings[-1])
        f.material_index = mat_idx
        f.smooth = False


def _bm_sign_board(bm: bmesh.types.BMesh, uv_layer, center: Sequence[float], width: float, height: float, mat_front: int, mat_back: int, thickness: float = 0.028, rot_z: float = 0.0) -> None:
    """One-sided UV sign decal on -Y front face, solid metal/wood backing & rim on rear +Y and edges."""
    xf = Matrix.Translation(Vector(center)) @ Euler((0, 0, rot_z), "XYZ").to_matrix().to_4x4()
    hw, hh, ht = width * 0.5, height * 0.5, thickness * 0.5
    # Backing body & raised bezel rim
    bm_box_xf(bm, xf, (0.0, 0.004, 0.0), (width + 0.04, thickness, height + 0.04), bevel=0.008, segs=1, mat_idx=mat_back, smooth=False)
    # Front decal face cleanly proud of backing by 2mm (NO mirrored rear text!)
    pts = [(-hw, -ht - 0.002, -hh), (hw, -ht - 0.002, -hh), (hw, -ht - 0.002, hh), (-hw, -ht - 0.002, hh)]
    vf = [bm.verts.new(xf @ Vector(p)) for p in pts]
    ff = bm.faces.new(vf)
    ff.material_index = mat_front
    ff.smooth = False
    for lp, uv in zip(ff.loops, ((0, 0), (1, 0), (1, 1), (0, 1))):
        lp[uv_layer].uv = uv


def _bm_arched_card(bm: bmesh.types.BMesh, uv_layer, base_center: Sequence[float], width: float, height: float, rot_z: float = 0.0, arch_lean: float = 0.14, segs_v: int = 4, mat_idx: int = 0) -> None:
    """Arched multi-segment botanical alpha card curving gently outward from ground root."""
    xf = Matrix.Translation(Vector(base_center)) @ Euler((0, 0, rot_z), "XYZ").to_matrix().to_4x4()
    hw = width * 0.5
    rows = []
    for iv in range(segs_v + 1):
        v = iv / segs_v
        z = v * height
        y = arch_lean * (v ** 1.8)
        w_cur = hw * (0.94 + 0.08 * math.sin(v * math.pi))
        v0 = bm.verts.new(xf @ Vector((-w_cur, y, z)))
        v1 = bm.verts.new(xf @ Vector((0.0, y - 0.03 * math.sin(v * math.pi), z)))
        v2 = bm.verts.new(xf @ Vector((w_cur, y, z)))
        rows.append((v0, v1, v2, v))
    for iv in range(segs_v):
        r0, r1 = rows[iv], rows[iv + 1]
        for ix, u0, u1 in ((0, 0.0, 0.5), (1, 0.5, 1.0)):
            f = bm.faces.new((r0[ix], r0[ix + 1], r1[ix + 1], r1[ix]))
            f.material_index = mat_idx
            f.smooth = True
            uvs = ((u0, r0[3]), (u1, r0[3]), (u1, r1[3]), (u0, r1[3]))
            for lp, uv in zip(f.loops, uvs):
                lp[uv_layer].uv = uv


def _bm_enamel_pa_horn(bm: bmesh.types.BMesh, base: Sequence[float], aim_rot: Sequence[float], length: float = 1.08, mouth_r: float = 0.44, mat_body: int = 0, mat_dark: int = 1, mat_bracket: int = 2) -> None:
    """High-craft outdoor PA horn with rolled mouth rim, curved swivel yoke, dark throat & central phase plug."""
    xf = Matrix.Translation(Vector(base)) @ Euler(aim_rot, "XYZ").to_matrix().to_4x4()
    segs = 28
    # Outer flare profile + rolled lip bead + inner cavity wall
    profile = [
        (0.0, 0.075), (0.14 * length, 0.088), (0.34 * length, 0.130),
        (0.58 * length, 0.205), (0.82 * length, 0.300), (0.98 * length, mouth_r - 0.01),
        (length, mouth_r + 0.016), (length + 0.018, mouth_r + 0.004), (length + 0.006, mouth_r - 0.022),
        (0.95 * length, mouth_r - 0.036), (0.80 * length, 0.270), (0.55 * length, 0.175),
        (0.28 * length, 0.105),
    ]
    rings = []
    for y, r in profile:
        rings.append([xf @ Vector((math.cos(math.tau * s / segs) * r, y, math.sin(math.tau * s / segs) * r)) for s in range(segs)])
    v_rings = [[bm.verts.new(p) for p in ring] for ring in rings]
    for k in range(len(v_rings) - 1):
        for s in range(segs):
            sn = (s + 1) % segs
            f = bm.faces.new((v_rings[k][s], v_rings[k][sn], v_rings[k + 1][sn], v_rings[k + 1][s]))
            f.material_index = mat_body if k < 8 else mat_dark
            f.smooth = True
    f_back = bm.faces.new(list(reversed(v_rings[0])))
    f_back.material_index = mat_dark
    f_in = bm.faces.new(v_rings[-1])
    f_in.material_index = mat_dark
    # Rear driver housing + cooling collar rings
    bm_cyl_xf(bm, xf, (0, -0.10, 0), 0.098, 0.088, 0.20, segments=20, rot=(math.pi / 2, 0, 0), mat_idx=mat_bracket, smooth=True)
    bm_cyl_xf(bm, xf, (0, -0.21, 0), 0.078, 0.056, 0.05, segments=18, rot=(math.pi / 2, 0, 0), mat_idx=mat_dark, smooth=True)
    # Central conical phase plug inside horn throat
    bm_cyl_xf(bm, xf, (0, 0.42 * length, 0), 0.082, 0.018, 0.34, segments=20, rot=(-math.pi / 2, 0, 0), mat_idx=mat_dark, smooth=True)
    bm_cyl_xf(bm, xf, (0, 0.58 * length, 0), 0.032, 0.016, 0.08, segments=16, rot=(-math.pi / 2, 0, 0), mat_idx=mat_body, smooth=True)
    # Curved swivel U-yoke cradling driver neck
    yoke_pts = [
        xf @ Vector((-0.145, -0.02, 0.0)),
        xf @ Vector((-0.145, -0.02, -0.16)),
        xf @ Vector((-0.09, -0.02, -0.24)),
        xf @ Vector((0.0, -0.02, -0.26)),
        xf @ Vector((0.09, -0.02, -0.24)),
        xf @ Vector((0.145, -0.02, -0.16)),
        xf @ Vector((0.145, -0.02, 0.0)),
    ]
    bm_tube(bm, yoke_pts, 0.018, segments=8, mat_idx=mat_dark, smooth=True)
    for sx in (-0.145, 0.145):
        bm_cyl_xf(bm, xf, (sx, -0.02, 0.0), 0.026, 0.026, 0.036, segments=10, rot=(0, math.pi / 2, 0), mat_idx=mat_bracket, smooth=True)


# ---------------------------------------------------------------------------
# Equipment Builders (Iteration 2)
# ---------------------------------------------------------------------------

def build_ic22_resin(scene, p):
    col = get_col("IC22_Resin")
    mats = [p[n] for n in ("glass_clear", "amber_resin_trans", "amber_resin", "steel_dark", "resin_drip", "brass")]
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # Lathe profile for real apothecary glass jar (foot bevel, body, shoulder, narrowed threaded neck)
    segs = 36
    jar_prof = [
        (0.000, 0.000), (0.048, 0.000), (0.056, 0.006), (0.060, 0.016),
        (0.061, 0.118), (0.057, 0.138), (0.048, 0.154), (0.040, 0.164),
        (0.039, 0.184), (0.042, 0.186), (0.040, 0.188), (0.039, 0.194),
        (0.035, 0.194), (0.035, 0.166), (0.052, 0.138), (0.055, 0.118),
        (0.054, 0.016), (0.046, 0.010), (0.000, 0.010),
    ]
    rings = []
    for r, z in jar_prof:
        if r < 1e-4:
            rings.append([Vector((0, 0, z)) for _ in range(segs)])
        else:
            rings.append([Vector((math.cos(math.tau * s / segs) * r, math.sin(math.tau * s / segs) * r, z)) for s in range(segs)])
    _bm_loft_rings(bm, rings, mat_idx=0, cap_start=False, cap_end=False, smooth=True)

    # Glass thread bumps on neck
    for tz in (0.169, 0.175, 0.181):
        bm_torus(bm, (0, 0, tz), major_r=0.0405, minor_r=0.0020, major_seg=32, minor_seg=6, mat_idx=0)

    # Amber resin translucent fill + warm glossy meniscus ring
    fill_prof = [(0.053, 0.012), (0.053, 0.112), (0.050, 0.120), (0.044, 0.117), (0.025, 0.116), (0.002, 0.116)]
    f_rings = [[Vector((math.cos(math.tau * s / segs) * r, math.sin(math.tau * s / segs) * r, z)) for s in range(segs)] for r, z in fill_prof]
    _bm_loft_rings(bm, f_rings, mat_idx=1, cap_start=True, cap_end=True, smooth=True)
    # Inner golden meniscus glow rim
    bm_torus(bm, (0, 0, 0.118), major_r=0.047, minor_r=0.0045, major_seg=32, minor_seg=8, mat_idx=2)

    # Threaded metal lid with fine 48-rib brass knurling & recessed stamped top
    bm_cyl(bm, (0, 0, 0.194), 0.0445, 0.0445, 0.026, segments=36, mat_idx=3, smooth=True)
    bm_cyl(bm, (0, 0, 0.207), 0.043, 0.039, 0.005, segments=36, mat_idx=3, smooth=True)
    bm_cyl(bm, (0, 0, 0.209), 0.035, 0.035, 0.002, segments=32, mat_idx=5, smooth=True)
    for k in range(48):
        a = k * math.tau / 48.0
        bm_box(bm, (math.cos(a) * 0.0448, math.sin(a) * 0.0448, 0.194), (0.0022, 0.0018, 0.021), rot=(0, 0, a), bevel=0.0004, mat_idx=5)

    # Curved glossy viscous white resin drips facing Front 3/4 (-X, -Y)
    drip_specs = [
        (-2.35, 0.046, 0.0052, 0.0072),
        (-2.02, 0.028, 0.0044, 0.0058),
        (-2.68, 0.022, 0.0038, 0.0048),
    ]
    for ang, drop_len, r_stem, r_bulb in drip_specs:
        ca, sa = math.cos(ang), math.sin(ang)
        pts, rads = [], []
        for i in range(10):
            t = i / 9.0
            z = 0.181 - t * drop_len
            # Hug shoulder curve outward
            if z > 0.160:
                rr = 0.0415
            elif z > 0.138:
                rr = 0.0415 + (0.160 - z) * 0.85
            else:
                rr = 0.0602
            pts.append((ca * rr, sa * rr, z))
            rad = r_stem * (0.85 + 0.25 * math.sin(t * math.pi))
            if t > 0.72:
                rad = r_bulb * math.sin(((t - 0.72) / 0.28) * math.pi * 0.72 + 0.28)
            rads.append(max(0.0018, rad))
        bm_tube(bm, pts, rads, segments=12, mat_idx=4, smooth=True)
    # Glossy white meniscus bead under lid rim
    bm_torus(bm, (0, 0, 0.1805), major_r=0.0408, minor_r=0.0028, major_seg=32, minor_seg=8, mat_idx=4)

    _ground_bmesh(bm, 0.0)
    smart_box_uv_unassigned(bm, uv, scale=3.0)
    obj = finalize_bm(bm, "IC22_Resin", col, mats, clean=True, apply_auto_smooth_angle_deg=45.0)
    return export_audit_package(
        scene, "IC22_Resin", "equipment", [obj], p, look="studio", samples=26,
        cameras=[
            ("1. Front 3/4 (Drips)", (-0.28, -0.26, 0.17), (0, 0, 0.105), 50.0),
            ("2. Rear 3/4", (0.28, 0.26, 0.18), (0, 0, 0.105), 50.0),
            ("3. Lid & Drip Macro", (-0.17, -0.15, 0.20), (-0.02, -0.02, 0.165), 60.0),
            ("4. Top Plan", (-0.06, -0.12, 0.42), (0, 0, 0.11), 48.0),
        ],
    )


def build_ic37_bolt_bundle(scene, p):
    col = get_col("IC37_BoltBundle")
    mats = [p[n] for n in ("gunmetal_brushed", "brass", "ochre_fin", "webbing_olive", "steel_dark")]
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # Six 65cm crossbow bolts arranged in tight hex cluster around (0, 0, 0.024)
    cz = 0.028
    hex_r = 0.0128
    offsets = [(math.cos(i * math.tau / 6.0) * hex_r, math.sin(i * math.tau / 6.0) * hex_r) for i in range(6)]
    for i, (ox, oz) in enumerate(offsets):
        ang_out = i * math.tau / 6.0
        # 65cm carbon/steel bolt shaft along +Y
        bm_cyl(bm, (ox, 0.0, cz + oz), 0.0046, 0.0046, 0.65, segments=14, rot=(math.pi / 2, 0, 0), mat_idx=0, smooth=True)
        # Stepped broadhead ferrule + sleek 3-blade triangular tip
        bm_cyl(bm, (ox, 0.332, cz + oz), 0.0056, 0.0042, 0.018, segments=12, rot=(-math.pi / 2, 0, 0), mat_idx=1, smooth=True)
        bm_cyl(bm, (ox, 0.355, cz + oz), 0.0085, 0.0010, 0.036, segments=6, rot=(-math.pi / 2, 0, 0), mat_idx=4, smooth=False)
        for b in range(3):
            ba = ang_out + b * math.tau / 3.0
            bm_box(bm, (ox + math.cos(ba) * 0.0045, 0.350, cz + oz + math.sin(ba) * 0.0045), (0.008, 0.032, 0.0012), rot=(0, ba, 0), bevel=0.0, mat_idx=4)
        # Slender beveled brass nock collar & moon-nock groove
        bm_cyl(bm, (ox, -0.322, cz + oz), 0.0055, 0.0048, 0.018, segments=12, rot=(math.pi / 2, 0, 0), mat_idx=1, smooth=True)
        bm_cyl(bm, (ox, -0.334, cz + oz), 0.0046, 0.0042, 0.010, segments=10, rot=(math.pi / 2, 0, 0), mat_idx=4, smooth=True)
        # Three thin swept parabolic fletching vanes oriented OUTWARD so they never clip neighbor shafts!
        vane_angles = (ang_out, ang_out + 0.55, ang_out - 0.55)
        for f_idx, va in enumerate(vane_angles):
            ca, sa = math.cos(va), math.sin(va)
            v_mat = 2 if (f_idx == 0 or i % 2 == 0) else 3
            # Parabolic vane quad strip
            pts_in = [(0.0044, -0.300), (0.0044, -0.265), (0.0044, -0.228), (0.0044, -0.205)]
            pts_out = [(0.0120, -0.296), (0.0195, -0.262), (0.0165, -0.232), (0.0068, -0.208)]
            thick = 0.0007
            nx, nz = -sa * thick, ca * thick
            vl0 = [bm.verts.new((ox + ca * r + nx, y, cz + oz + sa * r + nz)) for r, y in pts_in]
            vl1 = [bm.verts.new((ox + ca * r + nx, y, cz + oz + sa * r + nz)) for r, y in pts_out]
            vr0 = [bm.verts.new((ox + ca * r - nx, y, cz + oz + sa * r - nz)) for r, y in pts_in]
            vr1 = [bm.verts.new((ox + ca * r - nx, y, cz + oz + sa * r - nz)) for r, y in pts_out]
            for s in range(len(pts_in) - 1):
                for quad in ((vl0[s], vl0[s + 1], vl1[s + 1], vl1[s]), (vr0[s + 1], vr0[s], vr1[s], vr1[s + 1]), (vl1[s], vl1[s + 1], vr1[s + 1], vr1[s])):
                    fc = bm.faces.new(quad)
                    fc.material_index = v_mat
                    fc.smooth = False
            bm.faces.new((vl0[0], vr0[0], vr1[0], vl1[0])).material_index = v_mat
            bm.faces.new((vl0[-1], vl1[-1], vr1[-1], vr0[-1])).material_index = v_mat

    # Two FLAT cinched olive webbing straps wrapped tightly around the hex cluster
    for wy in (-0.11, 0.13):
        strap_r = hex_r + 0.0062
        segs = 28
        for w_half in (-0.014, 0.014):
            pass
        rings = []
        for dy in (-0.015, 0.015):
            ring = []
            for s in range(segs):
                a = math.tau * s / segs
                # Slight hex conformance so it hugs bolts cleanly
                rr = strap_r + 0.0014 * math.cos(a * 6.0)
                ring.append(Vector((math.cos(a) * rr, wy + dy, cz + math.sin(a) * rr)))
            rings.append(ring)
        inner_rings = []
        for dy in (-0.015, 0.015):
            ring = []
            for s in range(segs):
                a = math.tau * s / segs
                rr = strap_r - 0.0022 + 0.0014 * math.cos(a * 6.0)
                ring.append(Vector((math.cos(a) * rr, wy + dy, cz + math.sin(a) * rr)))
            inner_rings.append(ring)
        _bm_loft_rings(bm, [rings[0], rings[1]], mat_idx=3, cap_start=False, cap_end=False, smooth=True)
        _bm_loft_rings(bm, [inner_rings[1], inner_rings[0]], mat_idx=3, cap_start=False, cap_end=False, smooth=True)
        _bm_loft_rings(bm, [rings[0], inner_rings[0]], mat_idx=3, cap_start=False, cap_end=False, smooth=False)
        _bm_loft_rings(bm, [inner_rings[1], rings[1]], mat_idx=3, cap_start=False, cap_end=False, smooth=False)
        # Small brass cinch keeper slide atop strap
        bm_box(bm, (0.0, wy, cz + strap_r + 0.0018), (0.016, 0.033, 0.0045), bevel=0.001, mat_idx=1)

    _ground_bmesh(bm, 0.0)
    smart_box_uv_unassigned(bm, uv, scale=4.0)
    obj = finalize_bm(bm, "IC37_BoltBundle", col, mats, clean=True, apply_auto_smooth_angle_deg=42.0)
    return export_audit_package(
        scene, "IC37_BoltBundle", "equipment", [obj], p, look="studio", samples=26,
        cameras=[
            ("1. Front 3/4 Full Bundle", (-0.42, -0.44, 0.22), (0, 0.02, 0.03), 46.0),
            ("2. Rear 3/4 (Fletching)", (0.36, -0.46, 0.18), (0, -0.18, 0.03), 52.0),
            ("3. Broadhead & Tie Macro", (-0.22, 0.28, 0.10), (0, 0.22, 0.03), 58.0),
            ("4. Top Plan", (0.0, -0.02, 0.85), (0, 0.01, 0.03), 44.0),
        ],
    )


def build_ic43_sling(scene, p):
    col = get_col("IC43_Sling")
    mats = [p[n] for n in ("webbing_olive", "leather_saddle", "brass", "gunmetal_brushed")]
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # Flat resting S-loop/open-coil rifle sling lying cleanly on z=0.0
    pts = []
    for i in range(48):
        t = i / 47.0
        ang = -0.35 + t * math.pi * 1.72
        x = math.cos(ang) * 0.155
        y = math.sin(ang) * 0.235
        z = 0.008 + 0.0018 * math.sin(t * math.pi * 2.0)
        pts.append((x, y, z))
    bm_tube(bm, pts, 0.019, segments=10, scale_xy=(1.0, 0.22), mat_idx=0, smooth=True)

    # Matching TWIN PINNED ENDS: leather tab -> brass rivet pin -> external D-ring swivel (ZERO clipping!)
    for idx, (ep, neighbor) in enumerate(((pts[0], pts[1]), (pts[-1], pts[-2]))):
        ev, nv = Vector(ep), Vector(neighbor)
        tangent = (ev - nv).normalized()
        yaw = math.atan2(tangent.y, tangent.x) - math.pi * 0.5
        xf = Matrix.Translation(ev) @ Euler((0, 0, yaw), "XYZ").to_matrix().to_4x4()
        # Leather end tab wrapped neatly over webbing end
        bm_box_xf(bm, xf, (0.0, 0.028, 0.002), (0.044, 0.068, 0.012), bevel=0.0035, segs=2, mat_idx=1, smooth=True)
        # Dual stitched keeper bars / brass rivets pinning leather to webbing
        for ry in (0.008, 0.026):
            bm_cyl_xf(bm, xf, (0.0, ry, 0.009), 0.0052, 0.0052, 0.004, segments=12, mat_idx=2, smooth=True)
            bm_cyl_xf(bm, xf, (0.0, ry, -0.005), 0.0052, 0.0052, 0.004, segments=12, mat_idx=2, smooth=True)
        # Leather loop fold holding D-ring bar clearly OUTSIDE leather tab end
        bm_cyl_xf(bm, xf, (0.0, 0.063, 0.002), 0.0072, 0.0072, 0.036, segments=10, rot=(0, math.pi / 2, 0), mat_idx=1, smooth=True)
        # Brass D-ring clearly past the leather fold
        bm_strut(bm, xf @ Vector((-0.020, 0.066, 0.002)), xf @ Vector((0.020, 0.066, 0.002)), r=0.0036, segs=8, mat_idx=2)
        d_pts = []
        for s in range(13):
            da = -math.pi * 0.5 + (s / 12.0) * math.pi
            d_pts.append(xf @ Vector((math.sin(da) * 0.020, 0.066 + math.cos(da) * 0.024, 0.002)))
        bm_tube(bm, d_pts, 0.0036, segments=8, mat_idx=2, smooth=True)
        # Swivel mounting pin stud at apex
        bm_cyl_xf(bm, xf, (0.0, 0.097, 0.002), 0.0055, 0.0055, 0.015, segments=10, rot=(math.pi / 2, 0, 0), mat_idx=3, smooth=True)

    # Contoured hollow brass tri-glide buckle slide mounted at mid-sling apex
    mid_p = Vector(pts[22])
    mid_t = (Vector(pts[23]) - Vector(pts[21])).normalized()
    myaw = math.atan2(mid_t.y, mid_t.x) - math.pi * 0.5
    bxf = Matrix.Translation(mid_p + Vector((0, 0, 0.005))) @ Euler((0, 0, myaw), "XYZ").to_matrix().to_4x4()
    for sx in (-0.024, 0.024):
        bm_box_xf(bm, bxf, (sx, 0.0, 0.0), (0.0055, 0.038, 0.012), bevel=0.0018, segs=1, mat_idx=2, smooth=True)
    for sy in (-0.016, 0.0, 0.016):
        bm_box_xf(bm, bxf, (0.0, sy, 0.0), (0.052, 0.0055, 0.010), bevel=0.0018, segs=1, mat_idx=2, smooth=True)

    _ground_bmesh(bm, 0.0)
    smart_box_uv_unassigned(bm, uv, scale=4.0)
    obj = finalize_bm(bm, "IC43_Sling", col, mats, clean=True, apply_auto_smooth_angle_deg=45.0)
    return export_audit_package(
        scene, "IC43_Sling", "equipment", [obj], p, look="studio", samples=26,
        cameras=[
            ("1. Front 3/4 Resting Coil", (-0.34, -0.36, 0.30), (0, 0.0, 0.015), 48.0),
            ("2. Rear 3/4 (Buckle)", (0.34, 0.36, 0.28), (0, 0.02, 0.015), 48.0),
            ("3. Twin Pinned Ends Macro", (0.24, -0.26, 0.14), (0.12, -0.06, 0.01), 58.0),
            ("4. Top Plan", (0.0, -0.02, 0.68), (0, 0.0, 0.01), 46.0),
        ],
    )


def build_ic45_padded_stock(scene, p):
    col = get_col("IC45_PaddedStock")
    mats = [p[n] for n in ("leather_saddle", "leather_dark", "brass", "stock_walnut", "gunmetal_brushed", "cream_lining")]
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # Contoured lofted walnut rifle buttstock (sleek wrist -> flaring buttplate, NO plank seams!)
    y_stations = [
        (0.18, 0.018, 0.026, 0.092),
        (0.11, 0.021, 0.036, 0.088),
        (0.02, 0.023, 0.050, 0.080),
        (-0.08, 0.024, 0.060, 0.074),
        (-0.16, 0.025, 0.066, 0.070),
    ]
    segs = 20
    rings = []
    for y, rx, rz, zc in y_stations:
        ring = []
        for s in range(segs):
            a = math.tau * s / segs
            # Slightly flattened sides & rounded top comb/bottom toe
            px = math.cos(a) * rx
            pz = zc + math.sin(a) * rz
            ring.append(Vector((px, y, pz)))
        rings.append(ring)
    _bm_loft_rings(bm, rings, mat_idx=3, cap_start=True, cap_end=True, smooth=True)

    # Stitched dark leather recoil butt pad wrapping rear heel/toe
    pad_rings = []
    for y, rx, rz, zc in ((-0.155, 0.0265, 0.069, 0.070), (-0.182, 0.0275, 0.070, 0.070), (-0.194, 0.023, 0.064, 0.070)):
        pad_rings.append([Vector((math.cos(math.tau * s / segs) * rx, y, zc + math.sin(math.tau * s / segs) * rz)) for s in range(segs)])
    _bm_loft_rings(bm, pad_rings, mat_idx=1, cap_start=True, cap_end=True, smooth=True)
    # Raised seam piping bead around recoil pad edge
    pipe_pts = [Vector((math.cos(math.tau * s / segs) * 0.027, -0.156, 0.070 + math.sin(math.tau * s / segs) * 0.0695)) for s in range(segs + 1)]
    bm_tube(bm, pipe_pts, 0.0024, segments=6, mat_idx=0, smooth=True)

    # Saddle-leather padded cheek riser wrapping top comb & upper flanks
    ch_rings = []
    for y, rx, rz, zc in ((0.08, 0.0245, 0.022, 0.112), (-0.01, 0.0272, 0.027, 0.116), (-0.10, 0.0278, 0.029, 0.118), (-0.15, 0.0272, 0.027, 0.116)):
        ring = []
        for s in range(13):
            a = -0.25 + (s / 12.0) * (math.pi + 0.50)
            ring.append(Vector((math.cos(a) * rx, y, zc + math.sin(a) * rz)))
        ch_rings.append(ring)
    # Thicken cheek wrap nicely using box-wrapped side skirts
    bm_box(bm, (0.0, -0.035, 0.118), (0.052, 0.21, 0.052), rot=(0.08, 0, 0), bevel=0.016, segments=3, mat_idx=0, smooth=True)
    # Modeled thread stitching ticks along both lower skirts of cheek pad
    for side in (-1, 1):
        for sy_i in range(10):
            sy = -0.125 + sy_i * 0.020
            sz = 0.098 + (sy + 0.035) * 0.08
            bm_box(bm, (side * 0.0268, sy, sz), (0.0022, 0.009, 0.0022), mat_idx=5)

    # Brass lacing eyelets with dark recessed bores + cross-lacing cord underneath!
    eye_ys = (-0.105, -0.055, -0.005, 0.045)
    for ey in eye_ys:
        ez = 0.092 + (ey + 0.035) * 0.07
        for side in (-1, 1):
            bm_torus(bm, (side * 0.0268, ey, ez), major_r=0.0052, minor_r=0.0016, major_seg=14, minor_seg=6, rot=(0, math.pi / 2, 0), mat_idx=2)
            bm_cyl(bm, (side * 0.0258, ey, ez), 0.0038, 0.0038, 0.003, segments=10, rot=(0, math.pi / 2, 0), mat_idx=1)
    # Zig-zag lacing cord wrapping under the stock between eyelets
    for i in range(len(eye_ys) - 1):
        y0, y1 = eye_ys[i], eye_ys[i + 1]
        z0 = 0.092 + (y0 + 0.035) * 0.07
        z1 = 0.092 + (y1 + 0.035) * 0.07
        bm_tube(bm, [(-0.027, y0, z0), (-0.022, (y0 + y1) * 0.5, 0.028), (0.022, (y0 + y1) * 0.5, 0.028), (0.027, y1, z1)], 0.0018, segments=6, mat_idx=5, smooth=True)
        bm_tube(bm, [(0.027, y0, z0), (0.022, (y0 + y1) * 0.5, 0.026), (-0.022, (y0 + y1) * 0.5, 0.026), (-0.027, y1, z1)], 0.0018, segments=6, mat_idx=5, smooth=True)

    # Hollow machined rear socket collar (outer & inner walls, open bore!)
    s_segs = 20
    outer_r0, outer_r1, inner_r = 0.021, 0.021, 0.0145
    y_a, y_b = 0.175, 0.215
    o0 = [Vector((math.cos(math.tau * s / s_segs) * outer_r0, y_a, 0.092 + math.sin(math.tau * s / s_segs) * outer_r0)) for s in range(s_segs)]
    o1 = [Vector((math.cos(math.tau * s / s_segs) * outer_r1, y_b, 0.092 + math.sin(math.tau * s / s_segs) * outer_r1)) for s in range(s_segs)]
    i1 = [Vector((math.cos(math.tau * s / s_segs) * inner_r, y_b, 0.092 + math.sin(math.tau * s / s_segs) * inner_r)) for s in range(s_segs)]
    i0 = [Vector((math.cos(math.tau * s / s_segs) * inner_r, y_a, 0.092 + math.sin(math.tau * s / s_segs) * inner_r)) for s in range(s_segs)]
    _bm_loft_rings(bm, [o0, o1, i1, i0], mat_idx=4, cap_start=False, cap_end=False, smooth=True)
    # Recessed cross-bolt locking pin across collar
    bm_cyl(bm, (0, 0.196, 0.092), 0.004, 0.004, 0.048, segments=10, rot=(0, math.pi / 2, 0), mat_idx=2)

    _ground_bmesh(bm, 0.0)
    smart_box_uv_unassigned(bm, uv, scale=3.2)
    obj = finalize_bm(bm, "IC45_PaddedStock", col, mats, clean=True, apply_auto_smooth_angle_deg=44.0)
    return export_audit_package(
        scene, "IC45_PaddedStock", "equipment", [obj], p, look="studio", samples=26,
        cameras=[
            ("1. Front 3/4 Profile", (-0.34, -0.32, 0.16), (0, 0.0, 0.075), 48.0),
            ("2. Rear 3/4 (Socket)", (0.30, 0.34, 0.18), (0, 0.04, 0.08), 48.0),
            ("3. Grommets & Stitch Macro", (-0.18, -0.05, 0.10), (0, -0.03, 0.085), 60.0),
            ("4. Top Plan", (0.0, -0.02, 0.56), (0, 0.01, 0.075), 46.0),
        ],
    )


def build_ic47_quilted_jacket(scene, p):
    col = get_col("IC47_QuiltedJacket")
    mats = [p[n] for n in ("plum_quilted", "cream_lining", "corduroy_muted", "brass", "leather_dark")]
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # Sculpted plum diamond quilted torso loft (waist -> chest -> rounded sloped shoulder yoke!)
    segs = 28
    torso_stations = [
        (0.015, 0.205, 0.115),
        (0.110, 0.215, 0.122),
        (0.280, 0.208, 0.122),
        (0.450, 0.225, 0.130),
        (0.565, 0.238, 0.120),
        (0.625, 0.215, 0.098),
        (0.655, 0.130, 0.082),
    ]
    t_rings = []
    for z, rx, ry in torso_stations:
        ring = []
        for s in range(segs):
            a = math.tau * s / segs
            # Gently flatten chest & back for realistic garment drape
            px = math.cos(a) * rx
            py = math.sin(a) * ry * (0.94 if math.sin(a) < 0 else 1.0)
            ring.append(Vector((px, py, z)))
        t_rings.append(ring)
    _bm_loft_rings(bm, t_rings, mat_idx=0, cap_start=True, cap_end=False, smooth=True)

    # Cream sherpa lining visible ONLY inside open throat cavity & subtle lower hem reveal
    inner_rings = [
        [Vector((math.cos(math.tau * s / segs) * 0.092, math.sin(math.tau * s / segs) * 0.070, 0.560)) for s in range(segs)],
        [Vector((math.cos(math.tau * s / segs) * 0.098, math.sin(math.tau * s / segs) * 0.074, 0.655)) for s in range(segs)],
        [Vector((math.cos(math.tau * s / segs) * 0.112, math.sin(math.tau * s / segs) * 0.082, 0.695)) for s in range(segs)],
    ]
    _bm_loft_rings(bm, list(reversed(inner_rings)), mat_idx=1, cap_start=False, cap_end=True, smooth=True)
    # Subtle cream lining hem rim peeking underneath front waist
    bm_torus(bm, (0, 0, 0.018), major_r=0.145, minor_r=0.016, major_seg=24, minor_seg=8, mat_idx=1)

    # Folded MUTED CORDUROY collar with open front throat V-notch!
    c_segs = 24
    c_outer, c_top, c_inner = [], [], []
    for s in range(c_segs):
        # Leave front gap at -Y (around -pi/2)
        t = s / (c_segs - 1)
        a = -math.pi * 0.36 + t * (math.tau - math.pi * 0.28)
        c_outer.append(bm.verts.new(Vector((math.cos(a) * 0.132, math.sin(a) * 0.096, 0.655))))
        c_top.append(bm.verts.new(Vector((math.cos(a) * 0.138, math.sin(a) * 0.102, 0.728))))
        c_inner.append(bm.verts.new(Vector((math.cos(a) * 0.102, math.sin(a) * 0.076, 0.712))))
    for i in range(c_segs - 1):
        f1 = bm.faces.new((c_outer[i], c_outer[i + 1], c_top[i + 1], c_top[i]))
        f1.material_index = 2; f1.smooth = True
        f2 = bm.faces.new((c_top[i], c_top[i + 1], c_inner[i + 1], c_inner[i]))
        f2.material_index = 2; f2.smooth = True
        f3 = bm.faces.new((c_inner[i], c_inner[i + 1], c_outer[i + 1], c_outer[i]))
        f3.material_index = 1; f3.smooth = True  # cream inside collar!

    # Subtle vertical cream inner placket strip tucked neatly inside front storm flap
    bm_box(bm, (-0.008, -0.123, 0.335), (0.022, 0.010, 0.56), bevel=0.003, segments=1, mat_idx=1, smooth=True)
    # Plum outer snap storm placket on front centerline
    bm_box(bm, (0.016, -0.127, 0.335), (0.044, 0.016, 0.58), bevel=0.006, segments=2, mat_idx=0, smooth=True)
    # Flat low-profile brass snap buttons down placket (ZERO pocket collision!)
    for bz in (0.12, 0.24, 0.36, 0.48, 0.58):
        bm_cyl(bm, (0.016, -0.136, bz), 0.0095, 0.0095, 0.005, segments=14, rot=(math.pi / 2, 0, 0), mat_idx=3, smooth=True)

    # Continuous bridged sculpted shoulders & tapered quilted sleeves (NO flat cylinder tops!)
    for side in (-1, 1):
        pts = [
            (side * 0.175, 0.0, 0.575),
            (side * 0.235, -0.005, 0.545),
            (side * 0.285, -0.015, 0.435),
            (side * 0.315, -0.035, 0.305),
            (side * 0.330, -0.052, 0.175),
        ]
        rads = [0.082, 0.084, 0.074, 0.064, 0.052]
        bm_tube(bm, pts, rads, segments=18, mat_idx=0, smooth=True)
        # Folded corduroy cuff band
        bm_torus(bm, (side * 0.332, -0.054, 0.162), major_r=0.050, minor_r=0.014, major_seg=18, minor_seg=8, mat_idx=2)

    # Contoured angled patch waist pockets with snap flaps spaced cleanly outside center placket
    for side in (-1, 1):
        bm_box(bm, (side * 0.122, -0.116, 0.185), (0.098, 0.022, 0.115), rot=(0, 0, -side * 0.22), bevel=0.008, segments=2, mat_idx=4, smooth=True)
        bm_box(bm, (side * 0.122, -0.120, 0.242), (0.104, 0.024, 0.032), rot=(0.08, 0, -side * 0.22), bevel=0.006, segments=2, mat_idx=2, smooth=True)

    _ground_bmesh(bm, 0.0)
    smart_box_uv_unassigned(bm, uv, scale=2.2)
    obj = finalize_bm(bm, "IC47_QuiltedJacket", col, mats, clean=True, apply_auto_smooth_angle_deg=45.0)
    return export_audit_package(
        scene, "IC47_QuiltedJacket", "equipment", [obj], p, look="studio", samples=26,
        cameras=[
            ("1. Front 3/4 Hero", (-0.82, -0.96, 0.56), (0, 0, 0.36), 44.0),
            ("2. Rear 3/4", (0.82, 0.96, 0.58), (0, 0, 0.36), 44.0),
            ("3. Collar & Lining Close-Up", (-0.28, -0.46, 0.72), (0, 0.0, 0.62), 54.0),
            ("4. Top Plan", (0.0, -0.14, 1.32), (0, 0, 0.36), 42.0),
        ],
    )


def build_ic64_snowglass_s3(scene, p):
    """Exact ~112 x 7 x 23 cm precision rifle from Second-Bell-Equipment-Atlas.md."""
    col = get_col("IC64_Snowglass_S3")
    mats = [p[n] for n in ("gunmetal_brushed", "steel_dark", "felt_green", "brass", "ic64_plate", "stock_walnut", "glass_clear")]
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # Receiver housing (center)
    bm_box(bm, (0, 0.0, 0.132), (0.044, 0.30, 0.062), bevel=0.008, segments=2, mat_idx=0, smooth=True)
    # Narrow tapered barrel shroud extending to +0.56m
    bm_cyl(bm, (0, 0.355, 0.138), 0.022, 0.014, 0.43, segments=24, rot=(-math.pi / 2, 0, 0), mat_idx=0, smooth=True)
    bm_cyl(bm, (0, 0.565, 0.138), 0.010, 0.010, 0.075, segments=18, rot=(math.pi / 2, 0, 0), mat_idx=1, smooth=True)
    bm_cyl(bm, (0, 0.600, 0.138), 0.013, 0.013, 0.022, segments=18, rot=(math.pi / 2, 0, 0), mat_idx=1, smooth=True)  # thread protector cap
    # Continuous walnut/birch high-comb buttstock (total rifle length ~1.12m!)
    bm_box(bm, (0, -0.325, 0.105), (0.042, 0.39, 0.098), rot=(0.04, 0, 0), bevel=0.015, segments=3, mat_idx=5, smooth=True)
    bm_box(bm, (0, -0.315, 0.165), (0.036, 0.24, 0.046), bevel=0.012, segments=3, mat_idx=5, smooth=True)  # high cheek comb
    bm_box(bm, (0, -0.522, 0.096), (0.044, 0.022, 0.116), rot=(0.04, 0, 0), bevel=0.006, segments=2, mat_idx=1, smooth=True)  # rubber buttplate
    # Two bands of FADED GREEN FELT wrapped around high comb
    for fy in (-0.365, -0.265):
        bm_box(bm, (0, fy, 0.166), (0.043, 0.038, 0.052), bevel=0.007, segments=2, mat_idx=2, smooth=True)
    # Sculpted pistol grip, open trigger guard loop & curved trigger shoe!
    bm_box(bm, (0, -0.125, 0.052), (0.034, 0.052, 0.108), rot=(0.38, 0, 0), bevel=0.010, segments=2, mat_idx=5, smooth=True)
    bm_torus(bm, (0, -0.048, 0.072), major_r=0.026, minor_r=0.0042, major_seg=18, minor_seg=6, rot=(0, math.pi / 2, 0), mat_idx=1)
    bm_tube(bm, [(0, -0.042, 0.096), (0, -0.048, 0.078), (0, -0.044, 0.064)], 0.0032, segments=6, mat_idx=3, smooth=True)
    # Slim numbered 3-shot side tray (below frame center)
    bm_box(bm, (0, 0.020, 0.076), (0.032, 0.106, 0.042), bevel=0.004, segments=1, mat_idx=1)
    bm_box(bm, (0.0185, 0.020, 0.076), (0.006, 0.030, 0.020), bevel=0.0015, segments=1, mat_idx=3)
    bm_box(bm, (-0.0185, 0.020, 0.076), (0.006, 0.030, 0.020), bevel=0.0015, segments=1, mat_idx=3)

    # Open rectangular bridge sight + hinged green felt Hush leaf WITH hinge barrel!
    bm_box(bm, (-0.020, 0.145, 0.194), (0.008, 0.024, 0.060), bevel=0.0015, mat_idx=1)
    bm_box(bm, (0.020, 0.145, 0.194), (0.008, 0.024, 0.060), bevel=0.0015, mat_idx=1)
    bm_box(bm, (0.0, 0.145, 0.224), (0.048, 0.024, 0.010), bevel=0.0015, mat_idx=1)
    bm_cyl(bm, (0.025, 0.145, 0.220), 0.0042, 0.0042, 0.038, segments=10, rot=(math.pi / 2, 0, 0), mat_idx=3, smooth=True)  # hinge barrel
    bm_box(bm, (0.031, 0.145, 0.200), (0.009, 0.042, 0.038), rot=(0, 0.35, 0), bevel=0.0025, mat_idx=2, smooth=True)

    # 2.5x glass optic tube with objective/ocular bells, BOTH front & rear mount rings, and recessed lenses!
    bm_cyl(bm, (0, 0.005, 0.204), 0.017, 0.017, 0.190, segments=24, rot=(math.pi / 2, 0, 0), mat_idx=0, smooth=True)
    bm_cyl(bm, (0, 0.105, 0.204), 0.023, 0.018, 0.040, segments=24, rot=(math.pi / 2, 0, 0), mat_idx=0, smooth=True)  # objective bell
    bm_cyl(bm, (0, -0.095, 0.204), 0.018, 0.021, 0.036, segments=24, rot=(math.pi / 2, 0, 0), mat_idx=0, smooth=True)  # ocular bell
    bm_cyl(bm, (0, 0.123, 0.204), 0.019, 0.019, 0.005, segments=22, rot=(math.pi / 2, 0, 0), mat_idx=6)  # front lens
    bm_cyl(bm, (0, -0.111, 0.204), 0.017, 0.017, 0.005, segments=22, rot=(math.pi / 2, 0, 0), mat_idx=6)  # rear lens
    # Front & rear optic mounting rings firmly anchored to receiver top rail!
    for my in (-0.055, 0.058):
        bm_torus(bm, (0, my, 0.204), major_r=0.019, minor_r=0.005, major_seg=20, minor_seg=8, rot=(math.pi / 2, 0, 0), mat_idx=1)
        bm_box(bm, (0, my, 0.175), (0.024, 0.020, 0.036), bevel=0.002, mat_idx=1)
    # Windage / elevation turret drums
    bm_cyl(bm, (0, 0.005, 0.225), 0.009, 0.009, 0.016, segments=14, mat_idx=3, smooth=True)
    bm_cyl(bm, (0.020, 0.005, 0.204), 0.009, 0.009, 0.016, segments=14, rot=(0, math.pi / 2, 0), mat_idx=3, smooth=True)

    # Brass range plate with 3 frost-white steps (50m / 98m / 128m) on left receiver flank
    bm_card_with_uv(bm, uv, (-0.025, 0.020, 0.132), 0.072, 0.050, rot=(0, 0, -math.pi / 2), mat_idx=4, double_sided_thickness=0.005)
    # Swept bent bolt handle tucked cleanly to keep total rifle width ~7 cm!
    bm_tube(bm, [(0.020, -0.045, 0.136), (0.032, -0.055, 0.134), (0.034, -0.068, 0.112)], 0.0046, segments=8, mat_idx=1, smooth=True)
    bm_cyl(bm, (0.034, -0.070, 0.108), 0.0085, 0.0085, 0.014, segments=14, mat_idx=3, smooth=True)

    _ground_bmesh(bm, 0.0)
    smart_box_uv_unassigned(bm, uv, scale=2.2)
    obj = finalize_bm(bm, "IC64_Snowglass_S3", col, mats, clean=True, apply_auto_smooth_angle_deg=44.0)
    return export_audit_package(
        scene, "IC64_Snowglass_S3", "equipment", [obj], p, look="studio", samples=26,
        cameras=[
            ("1. Left 3/4 Full Rifle", (-1.18, -0.78, 0.30), (0, 0.04, 0.11), 36.0),
            ("2. Right 3/4 Full (Bolt)", (1.18, 0.72, 0.30), (0, 0.04, 0.11), 36.0),
            ("3. Optic & Range Plate Macro", (-0.36, -0.10, 0.21), (0.0, 0.04, 0.15), 48.0),
            ("4. Top Plan", (0.0, -0.08, 1.38), (0, 0.04, 0.11), 35.0),
        ],
    )


# ---------------------------------------------------------------------------
# Shared Valley Environment & Prop Kits (Iteration 2)
# ---------------------------------------------------------------------------

def build_p8_vegetation_cards(scene, p):
    col = get_col("P8_Vegetation_Cards")
    specs = [
        ("DryFescue", -3.4, p["p8_grass_dry"], 0.72, 0.78, 3, 0.12),
        ("WetSedge", -1.7, p["p8_grass_sedge"], 0.78, 0.92, 3, 0.14),
        ("ShrubFernCards", 0.0, p["p8_fern_frond"], 0.62, 0.72, 6, 0.36),  # radial fern rosette!
        ("ReedsCattails", 1.7, p["reeds_card"], 0.88, 1.48, 3, 0.10),
        ("G07_AltVegetation", 3.4, p["g07_card"], 0.96, 1.08, 3, 0.12),
    ]
    objs = []
    for name, cx, mat, w, h, count, lean in specs:
        bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
        for k in range(count):
            a = k * (math.tau if count >= 5 else math.pi) / count
            _bm_arched_card(bm, uv, (cx, 0.0, 0.0), w, h, rot_z=a, arch_lean=lean, segs_v=5, mat_idx=0)
        objs.append(finalize_bm(bm, name, col, [mat], clean=True, apply_auto_smooth_angle_deg=45.0))
    return export_audit_package(
        scene, "P8_Vegetation_Cards", "shared_valley", objs, p, look="overcast", samples=22,
        cameras=[
            ("1. Front Row (All 5 Clumps)", (-0.6, -7.2, 1.45), (0.0, 0.0, 0.58), 35.0),
            ("2. Rear 3/4 Elevated", (4.8, 5.2, 2.2), (0.0, 0.0, 0.55), 35.0),
            ("3. Reeds & G07 Close-Up", (2.5, -2.8, 1.05), (2.55, 0.0, 0.62), 42.0),
            ("4. Top Plan (Rosette Check)", (0.0, -0.8, 5.8), (0.0, 0.0, 0.4), 34.0),
        ],
    )


def build_p8_road_modules(scene, p):
    col = get_col("P8_RoadModules")
    mats = [p[n] for n in ("asphalt_wet", "concrete", "concrete_dark", "p8_puddle_water", "p8_jersey_chevron", "safety_orange", "rust_iron", "steel_dark")]
    objs = []

    # 1. Road_Straight_Curb
    bm1 = bmesh.new(); uv1 = bm1.loops.layers.uv.new("UVMap")
    bm_box(bm1, (0, 0, 0.10), (7.6, 8.0, 0.20), bevel=0.02, mat_idx=0)
    for sx in (-3.95, 3.95):
        bm_box(bm1, (sx, 0, 0.22), (0.34, 8.0, 0.28), bevel=0.03, mat_idx=1)
        for dy in (-2.0, 0.0, 2.0):
            bm_box(bm1, (sx, dy, 0.365), (0.36, 0.03, 0.015), mat_idx=2)  # expansion joint
    smart_box_uv_unassigned(bm1, uv1, scale=0.4)
    objs.append(finalize_bm(bm1, "Road_Straight_Curb", col, mats, clean=True, apply_auto_smooth_angle_deg=38.0))

    # 2. Road_Puddle (irregular organic recessed puddle w/ darker wet halo!)
    bm2 = bmesh.new(); uv2 = bm2.loops.layers.uv.new("UVMap")
    p_verts = []
    halo_verts = []
    for s in range(24):
        a = math.tau * s / 24.0
        r = 1.25 + 0.32 * math.sin(a * 3.0 + 0.4) + 0.18 * math.cos(a * 5.0)
        p_verts.append(bm2.verts.new((-1.2 + math.cos(a) * r, -1.0 + math.sin(a) * r * 0.78, 0.208)))
        halo_verts.append(bm2.verts.new((-1.2 + math.cos(a) * (r + 0.32), -1.0 + math.sin(a) * (r + 0.32) * 0.78, 0.203)))
    bm2.faces.new(p_verts).material_index = 3
    for s in range(24):
        sn = (s + 1) % 24
        f = bm2.faces.new((p_verts[s], p_verts[sn], halo_verts[sn], halo_verts[s]))
        f.material_index = 2
    smart_box_uv_unassigned(bm2, uv2, scale=0.5)
    objs.append(finalize_bm(bm2, "Road_Puddle", col, mats, clean=True, apply_auto_smooth_angle_deg=42.0))

    # 3. Viaduct_Span (box girders, flared pier caps & steel guardrails!)
    bm3 = bmesh.new(); uv3 = bm3.loops.layers.uv.new("UVMap")
    bm_box(bm3, (10.2, 0, 1.85), (6.4, 8.0, 0.46), bevel=0.05, mat_idx=2)
    for sx in (7.15, 13.25):
        bm_box(bm3, (sx, 0, 2.28), (0.28, 8.0, 0.42), bevel=0.03, mat_idx=1)  # parapet curb
        for gy in range(-3, 4, 2):
            bm_strut(bm3, (sx, gy, 2.48), (sx, gy, 3.12), r=0.04, mat_idx=7)
        bm_strut(bm3, (sx, -3.9, 3.08), (sx, 3.9, 3.08), r=0.035, mat_idx=7)
        bm_strut(bm3, (sx, -3.9, 2.76), (sx, 3.9, 2.76), r=0.025, mat_idx=7)
    for gx in (8.3, 10.2, 12.1):
        bm_box(bm3, (gx, 0, 1.44), (0.48, 8.0, 0.38), bevel=0.03, mat_idx=1)  # box girders
    for sx in (8.2, 12.2):
        bm_box(bm3, (sx, 0, 1.18), (1.35, 1.55, 0.24), bevel=0.04, mat_idx=1)  # flared pier cap
        bm_box(bm3, (sx, 0, 0.54), (0.95, 1.15, 1.08), bevel=0.05, mat_idx=1)  # pier column
    smart_box_uv_unassigned(bm3, uv3, scale=0.4)
    objs.append(finalize_bm(bm3, "Viaduct_Span", col, mats, clean=True, apply_auto_smooth_angle_deg=38.0))

    # 4. Jersey_Barrier_Chevron (real sloped F-profile concrete barrier w/ crisp chevron strip!)
    bm4 = bmesh.new(); uv4 = bm4.loops.layers.uv.new("UVMap")
    prof_xz = [(-0.34, 0.0), (0.34, 0.0), (0.34, 0.14), (0.20, 0.36), (0.13, 0.92), (-0.13, 0.92), (-0.20, 0.36), (-0.34, 0.14)]
    for cy in (-2.2, 0.0, 2.2):
        r0 = [Vector((-6.0 + x, cy - 0.92, z)) for x, z in prof_xz]
        r1 = [Vector((-6.0 + x, cy + 0.92, z)) for x, z in prof_xz]
        _bm_loft_rings(bm4, [r0, r1], mat_idx=1, cap_start=True, cap_end=True, smooth=False)
        bm_card_with_uv(bm4, uv4, (-6.15, cy, 0.72), 1.62, 0.24, rot=(0, 0, math.pi / 2), mat_idx=4, double_sided_thickness=0.02)
        bm_card_with_uv(bm4, uv4, (-5.85, cy, 0.72), 1.62, 0.24, rot=(0, 0, -math.pi / 2), mat_idx=4, double_sided_thickness=0.02)
    smart_box_uv_unassigned(bm4, uv4, scale=0.6)
    objs.append(finalize_bm(bm4, "Jersey_Barrier_Chevron", col, mats, clean=True, apply_auto_smooth_angle_deg=38.0))

    # 5. Road_Washout_End (stepped broken asphalt + rubble + exposed rusted rebar!)
    bm5 = bmesh.new(); uv5 = bm5.loops.layers.uv.new("UVMap")
    rng = random.Random(55)
    bm_box(bm5, (-6.0, 4.45, 0.16), (2.4, 1.35, 0.32), bevel=0.06, mat_idx=2)
    for k in range(10):
        rx = -7.0 + k * 0.22
        bm_box(bm5, (rx, 5.18 + rng.uniform(-0.18, 0.24), 0.18 + rng.uniform(-0.04, 0.08)), (rng.uniform(0.22, 0.42), rng.uniform(0.25, 0.48), rng.uniform(0.14, 0.26)), rot=(rng.uniform(-0.3, 0.3), rng.uniform(-0.2, 0.2), rng.uniform(-0.4, 0.4)), bevel=0.03, mat_idx=2 if k % 2 else 1)
    for rx in (-6.85, -6.35, -5.85, -5.35):
        bm_strut(bm5, (rx, 4.85, 0.24), (rx + rng.uniform(-0.08, 0.08), 5.82, 0.14 + rng.uniform(-0.06, 0.08)), r=0.016, mat_idx=6)
    bm_strut(bm5, (-6.0, 4.4, 0.32), (-6.0, 4.4, 1.55), r=0.04, mat_idx=5)
    smart_box_uv_unassigned(bm5, uv5, scale=0.5)
    objs.append(finalize_bm(bm5, "Road_Washout_End", col, mats, clean=True, apply_auto_smooth_angle_deg=38.0))

    return export_audit_package(
        scene, "P8_RoadModules", "shared_valley", objs, p, look="overcast", samples=20,
        cameras=[
            ("1. Front 3/4 Modular Kit", (-11.5, -13.5, 6.2), (1.8, 0.4, 0.8), 32.0),
            ("2. Rear 3/4 (Washout & Viaduct)", (15.5, 13.5, 6.8), (1.8, 0.6, 0.9), 32.0),
            ("3. Jersey & Washout Macro", (-10.8, 2.2, 2.1), (-6.0, 1.8, 0.55), 40.0),
            ("4. Elevated Plan", (1.8, -5.5, 18.5), (1.8, 0.4, 0.6), 30.0),
        ],
    )


def build_p8_wayfinding_signs(scene, p):
    col = get_col("P8_Wayfinding_Signs_Markers")
    mats = [p[n] for n in ("steel_dark", "wood_weathered", "safety_orange", "concrete", "sign_a1_extractor", "sign_b2_lookout", "sign_return_arrow")]
    objs = []

    def _add_signpost(name: str, x: float, post_h: float, board_w: float, board_h: float, board_z: float, mat_post: int, mat_sign: int):
        bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
        bm_cyl(bm, (x, 0, 0.08), 0.19, 0.16, 0.16, segments=14, mat_idx=3, smooth=True)  # concrete collar
        bm_cyl(bm, (x, 0, 0.17), 0.12, 0.12, 0.025, segments=12, mat_idx=0, smooth=True)  # steel flange
        for ba in range(4):
            a = ba * math.pi * 0.5 + 0.785
            bm_cyl(bm, (x + math.cos(a) * 0.085, math.sin(a) * 0.085, 0.192), 0.012, 0.012, 0.020, segments=6, mat_idx=0)
        bm_strut(bm, (x, 0, 0.17), (x, 0, post_h), r=0.052, mat_idx=mat_post)
        bm_cyl(bm, (x, 0, post_h + 0.015), 0.058, 0.052, 0.03, segments=12, mat_idx=0)  # post cap
        # U-brackets tying board to post
        for bz in (board_z - board_h * 0.28, board_z + board_h * 0.28):
            bm_box(bm, (x, -0.04, bz), (0.28, 0.09, 0.045), bevel=0.005, mat_idx=0)
        _bm_sign_board(bm, uv, (x, -0.085, board_z), board_w, board_h, mat_front=mat_sign, mat_back=0, thickness=0.028)
        smart_box_uv_unassigned(bm, uv, scale=0.8)
        objs.append(finalize_bm(bm, name, col, mats, clean=True, apply_auto_smooth_angle_deg=38.0))

    _add_signpost("Signpost_A1_Extractor", -2.5, 2.55, 1.58, 0.64, 2.08, 0, 4)
    _add_signpost("Signpost_B2_Lookout", -0.2, 2.55, 1.58, 0.64, 2.08, 1, 5)
    _add_signpost("Signpost_Return_Arrow", 2.0, 2.15, 1.32, 0.52, 1.75, 0, 6)

    # Route_Markers_Orange: 3 varied route markers (tall snow pole, beveled bollard, trail-blaze chevron post)
    bm_m = bmesh.new(); uv_m = bm_m.loops.layers.uv.new("UVMap")
    # Tall snow pole w/ collar
    bm_cyl(bm_m, (3.45, 0, 0.06), 0.14, 0.12, 0.12, segments=12, mat_idx=3)
    bm_cyl(bm_m, (3.45, 0, 0.90), 0.036, 0.032, 1.68, segments=12, mat_idx=2, smooth=True)
    bm_cyl(bm_m, (3.45, 0, 1.55), 0.040, 0.040, 0.14, segments=12, mat_idx=3, smooth=True)
    # Beveled safety bollard
    bm_cyl(bm_m, (4.05, -0.35, 0.45), 0.095, 0.082, 0.90, segments=14, mat_idx=2, smooth=True)
    bm_cyl(bm_m, (4.05, -0.35, 0.91), 0.084, 0.052, 0.05, segments=14, mat_idx=0, smooth=True)
    # Trail-blaze wooden post w/ angled orange arrow plate
    bm_box(bm_m, (4.65, 0.18, 0.58), (0.11, 0.11, 1.16), bevel=0.012, mat_idx=1)
    bm_box(bm_m, (4.65, 0.11, 0.96), (0.28, 0.025, 0.16), rot=(0, -0.25, 0), bevel=0.005, mat_idx=2)
    smart_box_uv_unassigned(bm_m, uv_m, scale=1.0)
    objs.append(finalize_bm(bm_m, "Route_Markers_Orange", col, mats, clean=True, apply_auto_smooth_angle_deg=38.0))

    return export_audit_package(
        scene, "P8_Wayfinding_Signs_Markers", "shared_valley", objs, p, look="overcast", samples=22,
        cameras=[
            ("1. Front 3/4 (Readable Signs)", (-0.4, -7.2, 1.85), (0.85, 0.0, 1.32), 36.0),
            ("2. Rear 3/4 (Solid Backing)", (2.2, 6.2, 2.0), (0.85, 0.0, 1.35), 36.0),
            ("3. Orange Markers & Bases", (4.1, -3.2, 0.95), (3.85, 0.0, 0.72), 42.0),
            ("4. Elevated Plan", (0.8, -2.5, 6.8), (0.85, 0.0, 1.0), 34.0),
        ],
    )


def build_p10_pa_outdoor_horn_mast(scene, p):
    col = get_col("P10_PA_Outdoor_Horn_Mast_Plinth")
    mats = [p[n] for n in ("concrete", "steel_dark", "rust_iron", "pa_horn_enamel", "safety_orange", "horn_num_A4", "horn_num_B3", "hazard_stripe")]
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # Heavy concrete mounting plinth w/ chamfered top cap & side-only hazard band (NOT covering top!)
    bm_box(bm, (0, 0, 0.42), (1.36, 1.36, 0.84), bevel=0.05, mat_idx=0)
    bm_box(bm, (0, 0, 0.88), (1.42, 1.42, 0.12), bevel=0.03, mat_idx=0)
    for sx, sy, wx, wy in ((0, -0.688, 1.32, 0.016), (0, 0.688, 1.32, 0.016), (-0.688, 0, 0.016, 1.32), (0.688, 0, 0.016, 1.32)):
        bm_box(bm, (sx, sy, 0.74), (wx, wy, 0.13), mat_idx=7)

    # Bolted steel baseplate flange, 4 triangular gusset ribs & 8 anchor hex nuts
    bm_box(bm, (0, 0, 0.96), (0.68, 0.68, 0.04), bevel=0.008, mat_idx=1)
    for ga in (0, math.pi * 0.5, math.pi, math.pi * 1.5):
        ca, sa = math.cos(ga), math.sin(ga)
        bm_box(bm, (ca * 0.21, sa * 0.21, 1.12), (0.14, 0.025, 0.30), rot=(0, 0, ga), bevel=0.004, mat_idx=1)
    for bx in (-0.26, 0.0, 0.26):
        for by in (-0.26, 0.0, 0.26):
            if bx == 0 and by == 0:
                continue
            bm_cyl(bm, (bx, by, 1.00), 0.026, 0.026, 0.038, segments=6, mat_idx=2)

    # Tapered galvanized/dark steel outdoor PA mast (7.6m total height)
    bm_cyl(bm, (0, 0, 4.30), 0.155, 0.095, 6.64, segments=22, mat_idx=1, smooth=True)
    bm_cyl(bm, (0, 0, 7.62), 0.125, 0.105, 0.08, segments=20, mat_idx=1, smooth=True)  # top cap flange

    # Continuous vertical conduit pipe from junction box up to horn drivers
    bm_cyl(bm, (-0.175, 0.0, 4.25), 0.022, 0.022, 6.0, segments=10, mat_idx=2, smooth=True)
    for cz in (2.0, 3.5, 5.0, 6.5):
        bm_box(bm, (-0.14, 0.0, cz), (0.09, 0.06, 0.04), bevel=0.004, mat_idx=1)

    # Hinged steel junction box w/ latch handle & orange warning plaque
    bm_box(bm, (0.24, 0, 1.72), (0.36, 0.44, 0.56), bevel=0.02, mat_idx=2)
    bm_box(bm, (0.425, 0, 1.72), (0.02, 0.40, 0.52), bevel=0.005, mat_idx=1)  # hinged door leaf
    bm_box(bm, (0.442, -0.14, 1.72), (0.022, 0.04, 0.12), mat_idx=2)  # latch handle
    bm_box(bm, (0.440, 0.04, 1.80), (0.012, 0.14, 0.16), mat_idx=4)  # orange placard
    bm_tube(bm, [(0.24, 0, 1.44), (0.24, 0, 0.96)], 0.024, segments=8, mat_idx=2, smooth=True)

    # Twin opposing matte olive-grey enamel PA horns mounted on horizontal cross-arm at top
    bm_strut(bm, (-0.55, 0, 7.20), (0.55, 0, 7.20), r=0.036, mat_idx=1)
    _bm_enamel_pa_horn(bm, (0, 0.16, 7.20), aim_rot=(0.12, 0, 0.0), length=1.08, mouth_r=0.44, mat_body=3, mat_dark=1, mat_bracket=2)
    _bm_enamel_pa_horn(bm, (0, -0.16, 7.20), aim_rot=(0.12, 0, math.pi), length=1.08, mouth_r=0.44, mat_body=3, mat_dark=1, mat_bracket=2)

    # Number cards A4 & B3 mounted cleanly on opposite sides of cross-arm collar (ZERO overlap!)
    _bm_sign_board(bm, uv, (0.0, -0.34, 6.42), 0.54, 0.54, mat_front=5, mat_back=1, thickness=0.026, rot_z=0.0)
    _bm_sign_board(bm, uv, (0.0, 0.34, 6.42), 0.54, 0.54, mat_front=6, mat_back=1, thickness=0.026, rot_z=math.pi)
    bm_strut(bm, (0.0, -0.32, 6.42), (0.0, 0.32, 6.42), r=0.024, mat_idx=1)

    _ground_bmesh(bm, 0.0)
    smart_box_uv_unassigned(bm, uv, scale=0.6)
    obj = finalize_bm(bm, "P10_PA_Outdoor_Horn_Mast_Plinth", col, mats, clean=True, apply_auto_smooth_angle_deg=40.0)
    return export_audit_package(
        scene, "P10_PA_Outdoor_Horn_Mast_Plinth", "shared_valley", [obj], p, look="overcast", samples=22,
        cameras=[
            ("1. Front 3/4 Full Mast (A4)", (-5.8, -6.4, 4.6), (0, 0, 3.85), 32.0),
            ("2. Rear 3/4 Full Mast (B3)", (5.8, 6.4, 4.6), (0, 0, 3.85), 32.0),
            ("3. Horn Cluster & Plate Macro", (-1.9, -2.5, 7.15), (0.0, 0.0, 6.95), 44.0),
            ("4. Plinth & Baseplate Detail", (-2.4, -2.6, 1.55), (0.05, 0.0, 1.05), 40.0),
        ],
    )


BUILDERS = {
    "IC22_Resin": build_ic22_resin,
    "IC37_BoltBundle": build_ic37_bolt_bundle,
    "IC43_Sling": build_ic43_sling,
    "IC45_PaddedStock": build_ic45_padded_stock,
    "IC47_QuiltedJacket": build_ic47_quilted_jacket,
    "IC64_Snowglass_S3": build_ic64_snowglass_s3,
    "P8_Vegetation_Cards": build_p8_vegetation_cards,
    "P8_RoadModules": build_p8_road_modules,
    "P8_Wayfinding_Signs_Markers": build_p8_wayfinding_signs,
    "P10_PA_Outdoor_Horn_Mast_Plinth": build_p10_pa_outdoor_horn_mast,
}


def main():
    target = _parse_args()
    keys = list(BUILDERS.keys()) if target == "ALL" else [k.strip() for k in target.split(",")]
    for key in keys:
        scene = clear_scene()
        p = build_ab_palette()
        BUILDERS[key](scene, p)


if __name__ == "__main__":
    main()
