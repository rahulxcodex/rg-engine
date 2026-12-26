"""Build Phase 2 (HANDS ONLY — NO WEAPONS): 4 Geometrically Distinct FPS Arms Variants.

Variants built, rigged, animated, rendered, validated, and exported individually:
1. FPSArms_V1_OliveField    — Olive ripstop field jacket, ribbed knit cuff, hard-knuckle tactical full-finger gloves
2. FPSArms_V2_Mechanic      — Charcoal work shirt, folded flared cuff, tan leather mechanic gloves w/ orange knuckle bumper & pull loop
3. FPSArms_V3_Climber       — Rescue-orange/slate softshell w/ taped seams, field watch on left wrist, half-finger belay gloves w/ exposed nails & carabiner loop
4. FPSArms_V4_QuarryLeather — Rolled linen sleeve cinched w/ helical cloth bandage & clip, hand-stitched weathered leather gauntlet gloves w/ lacing

Zero weapons are generated in this script per user plan.
"""

from __future__ import annotations

import json
import math
import subprocess
import sys
from pathlib import Path
from typing import Dict, List, Optional, Tuple

import bmesh
import bpy
from mathutils import Euler, Matrix, Quaternion, Vector

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT / "blender" / "pipeline"))

from p12_core import (
    CC0_DIR,
    P1_TEX_DIR,
    P2_TEX_DIR,
    configure_cycles,
    create_camera,
    export_isolated_glb,
    make_pbr_material,
    reset_scene,
    setup_lookdev,
)
from p12_render import make_contact_sheet, render_under_looks, render_view
from p12_validators import validate_export, validate_mesh, validate_rig, validate_textures

MASTERS_DIR = REPO_ROOT / "blender" / "masters" / "phase02_hands"
EXPORTS_DIR = REPO_ROOT / "blender" / "exports" / "phase02_hands"
RENDERS_DIR = REPO_ROOT / "blender" / "renders" / "phase02_hands"
MANIFEST_PATH = REPO_ROOT / "blender" / "manifests" / "phase02_hands.json"

for d in (MASTERS_DIR, EXPORTS_DIR, RENDERS_DIR, MANIFEST_PATH.parent):
    d.mkdir(parents=True, exist_ok=True)


# ---------------------------------------------------------------------------
# Procedural loft / organic geometry helpers (clean manifold, UV-mapped)
# ---------------------------------------------------------------------------

def _basis_from_dir(direction: Vector, up_hint: Vector = Vector((0, 0, 1))) -> Tuple[Vector, Vector, Vector]:
    fwd = direction.normalized()
    if abs(fwd.dot(up_hint)) > 0.96:
        up_hint = Vector((1, 0, 0))
    side = fwd.cross(up_hint).normalized()
    up = side.cross(fwd).normalized()
    return side, up, fwd


def _add_loft_tube(
    bm: bmesh.types.BMesh,
    uv_layer,
    rings_spec: List[Tuple[Vector, Vector, Vector, float, float, float]],
    u_segs: int = 24,
    mat_idx: int = 0,
    cap_start: bool = True,
    cap_end: bool = True,
    uv_scale_u: float = 1.0,
    uv_scale_v: float = 1.0,
    wrinkle_amp: float = 0.0,
    wrinkle_freq: float = 6.0,
    phase: float = 0.0,
    bone_tag_layer=None,
    ring_bone_ids: Optional[List[int]] = None,
) -> List[bmesh.types.BMVert]:
    """Build a closed/open organic lofted elliptical tube with clean continuous UVs."""
    rings: List[List[bmesh.types.BMVert]] = []
    n_rings = len(rings_spec)
    all_verts: List[bmesh.types.BMVert] = []

    for r_i, (center, side, up, rx, rz, twist) in enumerate(rings_spec):
        v_coord = r_i / max(1, n_rings - 1)
        ct, st = math.cos(twist), math.sin(twist)
        s_rot = side * ct + up * st
        u_rot = -side * st + up * ct
        ring_verts = []
        for s_i in range(u_segs):
            ang = (s_i / u_segs) * 2.0 * math.pi
            w = 1.0
            if wrinkle_amp > 0.0:
                w += wrinkle_amp * (
                    0.55 * math.sin(v_coord * wrinkle_freq * math.pi + math.sin(ang * 2.0 + phase) * 0.9)
                    + 0.45 * math.sin(ang * 5.0 + v_coord * 9.0 + phase)
                )
            p = center + s_rot * (math.cos(ang) * rx * w) + u_rot * (math.sin(ang) * rz * w)
            vert = bm.verts.new(p)
            ring_verts.append(vert)
            all_verts.append(vert)
            if bone_tag_layer is not None and ring_bone_ids is not None:
                vert[bone_tag_layer] = ring_bone_ids[r_i]
        rings.append(ring_verts)

    for r_i in range(n_rings - 1):
        v0 = (r_i / max(1, n_rings - 1)) * uv_scale_v
        v1 = ((r_i + 1) / max(1, n_rings - 1)) * uv_scale_v
        for s_i in range(u_segs):
            s_next = (s_i + 1) % u_segs
            u0 = (s_i / u_segs) * uv_scale_u
            u1 = ((s_i + 1) / u_segs) * uv_scale_u
            va = rings[r_i][s_i]
            vb = rings[r_i][s_next]
            vc = rings[r_i + 1][s_next]
            vd = rings[r_i + 1][s_i]
            try:
                f = bm.faces.new((va, vb, vc, vd))
                f.material_index = mat_idx
                f.smooth = True
                f.loops[0][uv_layer].uv = (u0, v0)
                f.loops[1][uv_layer].uv = (u1, v0)
                f.loops[2][uv_layer].uv = (u1, v1)
                f.loops[3][uv_layer].uv = (u0, v1)
            except ValueError:
                pass

    if cap_start:
        c0 = rings_spec[0][0]
        vc = bm.verts.new(c0)
        all_verts.append(vc)
        if bone_tag_layer is not None and ring_bone_ids is not None:
            vc[bone_tag_layer] = ring_bone_ids[0]
        for s_i in range(u_segs):
            s_next = (s_i + 1) % u_segs
            try:
                f = bm.faces.new((rings[0][s_next], rings[0][s_i], vc))
                f.material_index = mat_idx
                f.smooth = True
                for lp in f.loops:
                    lp[uv_layer].uv = (0.5, 0.0)
            except ValueError:
                pass

    if cap_end:
        c1 = rings_spec[-1][0]
        vc = bm.verts.new(c1)
        all_verts.append(vc)
        if bone_tag_layer is not None and ring_bone_ids is not None:
            vc[bone_tag_layer] = ring_bone_ids[-1]
        for s_i in range(u_segs):
            s_next = (s_i + 1) % u_segs
            try:
                f = bm.faces.new((rings[-1][s_i], rings[-1][s_next], vc))
                f.material_index = mat_idx
                f.smooth = True
                for lp in f.loops:
                    lp[uv_layer].uv = (0.5, 1.0)
            except ValueError:
                pass

    return all_verts


def _add_beveled_box(
    bm: bmesh.types.BMesh,
    uv_layer,
    center: Vector,
    size: Tuple[float, float, float],
    rot_mat: Matrix,
    mat_idx: int,
    bevel_offset: float = 0.0022,
    segments: int = 2,
) -> List[bmesh.types.BMVert]:
    """Add a smooth beveled box (used for armor pads, buckles, watch case, straps, stitch welts)."""
    res = bmesh.ops.create_cube(bm, size=1.0)
    verts = res["verts"]
    scale_m = Matrix.Diagonal((size[0], size[1], size[2], 1.0))
    xf = Matrix.Translation(center) @ rot_mat.to_4x4() @ scale_m
    bmesh.ops.transform(bm, matrix=xf, verts=verts)
    edges = list({e for v in verts for e in v.link_edges})
    faces = list({f for v in verts for f in v.link_faces})
    for f in faces:
        f.material_index = mat_idx
        f.smooth = True
    if bevel_offset > 0.0:
        b_res = bmesh.ops.bevel(
            bm,
            geom=edges,
            offset=bevel_offset,
            segments=segments,
            affect="EDGES",
            clamp_overlap=True,
        )
        for f in b_res.get("faces", []):
            f.material_index = mat_idx
            f.smooth = True
        for v in b_res.get("verts", []):
            if v not in verts:
                verts.append(v)
    all_faces = list({f for v in verts if v.is_valid for f in v.link_faces} | {f for f in (b_res.get("faces", []) if bevel_offset > 0.0 else []) if f.is_valid})
    for f in all_faces:
        f.material_index = mat_idx
        f.smooth = True
        n = f.normal
        for lp in f.loops:
            p = lp.vert.co
            if abs(n.z) >= abs(n.x) and abs(n.z) >= abs(n.y):
                lp[uv_layer].uv = (p.x * 8.0 + 0.5, p.y * 8.0 + 0.5)
            elif abs(n.x) >= abs(n.y):
                lp[uv_layer].uv = (p.y * 8.0 + 0.5, p.z * 8.0 + 0.5)
            else:
                lp[uv_layer].uv = (p.x * 8.0 + 0.5, p.z * 8.0 + 0.5)
    return verts


def _add_rounded_band(
    bm: bmesh.types.BMesh,
    uv_layer,
    center: Vector,
    side: Vector,
    up: Vector,
    fwd: Vector,
    rx: float,
    rz: float,
    width: float,
    thick: float,
    mat_idx: int,
    u_segs: int = 32,
) -> List[bmesh.types.BMVert]:
    """Build a closed manifold cuff/strap band around an elliptical forearm/wrist cross-section."""
    outer_r = [(rx + thick, rz + thick), (rx + thick, rz + thick)]
    inner_r = [(rx, rz), (rx, rz)]
    y_offs = [-width * 0.5, width * 0.5]
    rings_out = []
    rings_in = []
    all_v = []
    for k in range(2):
        ro, ri = [], []
        c = center + fwd * y_offs[k]
        for i in range(u_segs):
            ang = (i / u_segs) * 2.0 * math.pi
            vo = bm.verts.new(c + side * (math.cos(ang) * outer_r[k][0]) + up * (math.sin(ang) * outer_r[k][1]))
            vi = bm.verts.new(c + side * (math.cos(ang) * inner_r[k][0]) + up * (math.sin(ang) * inner_r[k][1]))
            ro.append(vo)
            ri.append(vi)
            all_v.extend([vo, vi])
        rings_out.append(ro)
        rings_in.append(ri)

    for i in range(u_segs):
        j = (i + 1) % u_segs
        u0, u1 = i / u_segs * 2.0, (i + 1) / u_segs * 2.0
        quads = [
            (rings_out[0][i], rings_out[0][j], rings_out[1][j], rings_out[1][i]),
            (rings_in[1][i], rings_in[1][j], rings_in[0][j], rings_in[0][i]),
            (rings_in[0][i], rings_in[0][j], rings_out[0][j], rings_out[0][i]),
            (rings_out[1][i], rings_out[1][j], rings_in[1][j], rings_in[1][i]),
        ]
        for q_i, q in enumerate(quads):
            try:
                f = bm.faces.new(q)
                f.material_index = mat_idx
                f.smooth = True
                v0 = 0.0 if q_i % 2 == 0 else 0.15
                v1 = 0.45 if q_i % 2 == 0 else 0.30
                f.loops[0][uv_layer].uv = (u0, v0)
                f.loops[1][uv_layer].uv = (u1, v0)
                f.loops[2][uv_layer].uv = (u1, v1)
                f.loops[3][uv_layer].uv = (u0, v1)
            except ValueError:
                pass
    return all_v


# ---------------------------------------------------------------------------
# Hand & Arm Skeleton Definition (39 bones)
# ---------------------------------------------------------------------------

def _hand_frame(side_sign: float) -> dict:
    """Return anatomical anchor points in meters for Left (-1) or Right (+1) arm & hand."""
    # Upper arm stump enters slightly off-camera left/right and angles forward-inward
    shoulder = Vector((side_sign * 0.255, -0.065, -0.175))
    elbow = Vector((side_sign * 0.228, 0.045, -0.158))
    wrist = Vector((side_sign * 0.132, 0.315, -0.095))
    forearm_dir = (wrist - elbow).normalized()
    side, up, fwd = _basis_from_dir(forearm_dir, Vector((0, 0, 1)))
    # Tilt palm slightly inward (~18 deg) for natural resting FPS silhouette
    tilt = Matrix.Rotation(math.radians(-side_sign * 22.0), 3, fwd)
    side = (tilt @ side).normalized()
    up = (tilt @ up).normalized()

    # Palm base & metacarpal knuckles
    palm_mid = wrist + fwd * 0.048
    knuckle_line = wrist + fwd * 0.094

    # Finger definitions: (name, base_local (s_inward, f_off, u_off), seg_lengths, radii, splay_deg, curl_deg)
    # Note: inward means toward body centerline (-side_sign along world X)
    inward = -side_sign
    fingers = {
        "Thumb": {
            "base": wrist + side * (inward * 0.036) + fwd * 0.022 + up * (-0.008),
            "dir_base": (fwd * 0.72 + side * (inward * 0.62) + up * (-0.30)).normalized(),
            "lengths": (0.036, 0.030, 0.024),
            "radii": (0.0125, 0.0110, 0.0094, 0.0076),
            "curls": (14.0, 20.0, 18.0),
        },
        "Index": {
            "base": knuckle_line + side * (inward * 0.030) + up * 0.003,
            "dir_base": (fwd * 0.96 + side * (inward * 0.12) + up * 0.04).normalized(),
            "lengths": (0.041, 0.026, 0.021),
            "radii": (0.0102, 0.0092, 0.0081, 0.0067),
            "curls": (16.0, 24.0, 18.0),
        },
        "Middle": {
            "base": knuckle_line + side * (inward * 0.010) + fwd * 0.004 + up * 0.005,
            "dir_base": (fwd * 0.99 + side * (inward * 0.02) + up * 0.03).normalized(),
            "lengths": (0.045, 0.029, 0.022),
            "radii": (0.0106, 0.0095, 0.0083, 0.0069),
            "curls": (20.0, 28.0, 20.0),
        },
        "Ring": {
            "base": knuckle_line + side * (-inward * 0.011) + fwd * 0.001 + up * 0.003,
            "dir_base": (fwd * 0.97 + side * (-inward * 0.06) + up * 0.01).normalized(),
            "lengths": (0.042, 0.027, 0.021),
            "radii": (0.0100, 0.0089, 0.0078, 0.0064),
            "curls": (24.0, 32.0, 22.0),
        },
        "Pinky": {
            "base": knuckle_line + side * (-inward * 0.030) + fwd * (-0.006) + up * (-0.002),
            "dir_base": (fwd * 0.94 + side * (-inward * 0.16) + up * (-0.03)).normalized(),
            "lengths": (0.033, 0.021, 0.018),
            "radii": (0.0087, 0.0077, 0.0068, 0.0056),
            "curls": (28.0, 36.0, 24.0),
        },
    }

    # Precompute 3D joint positions for every finger phalanx
    for fname, spec in fingers.items():
        pts = [spec["base"]]
        dirs = []
        d = spec["dir_base"].copy()
        # Curl axis bends downward into palm (-up); mirror Thumb bend_axis cleanly by side_sign!
        if fname != "Thumb":
            bend_axis = d.cross(-up).normalized()
        else:
            bend_axis = (up * (0.45 * side_sign) + side * (inward * 0.88)).normalized()
            # Ensure thumb curls toward palm center (dot with palm_mid direction > 0)
            test_d = (Matrix.Rotation(math.radians(30.0), 3, bend_axis) @ d).normalized()
            if (spec["base"] + test_d * 0.03 - palm_mid).length > (spec["base"] + d * 0.03 - palm_mid).length:
                bend_axis = -bend_axis
        for seg_len, curl_deg in zip(spec["lengths"], spec["curls"]):
            rot = Matrix.Rotation(math.radians(curl_deg), 3, bend_axis)
            d = (rot @ d).normalized()
            dirs.append(d)
            pts.append(pts[-1] + d * seg_len)
        spec["points"] = pts
        spec["dirs"] = dirs

    return {
        "side_sign": side_sign,
        "shoulder": shoulder,
        "elbow": elbow,
        "wrist": wrist,
        "side": side,
        "up": up,
        "fwd": fwd,
        "palm_mid": palm_mid,
        "knuckle_line": knuckle_line,
        "fingers": fingers,
    }


def _create_armature(name: str, frames: dict) -> bpy.types.Object:
    arm_data = bpy.data.armatures.new(name)
    arm_obj = bpy.data.objects.new(name, arm_data)
    bpy.context.scene.collection.objects.link(arm_obj)
    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.object.mode_set(mode="EDIT")

    root = arm_data.edit_bones.new("Root")
    root.head = (0.0, 0.0, -0.22)
    root.tail = (0.0, 0.14, -0.22)

    for suffix, f in frames.items():
        ua = arm_data.edit_bones.new(f"UpperArm_{suffix}")
        ua.head = f["shoulder"]
        ua.tail = f["elbow"]
        ua.parent = root

        fa = arm_data.edit_bones.new(f"Forearm_{suffix}")
        fa.head = f["elbow"]
        fa.tail = f["elbow"].lerp(f["wrist"], 0.65)
        fa.parent = ua
        fa.use_connect = True

        ft = arm_data.edit_bones.new(f"ForearmTwist_{suffix}")
        ft.head = f["elbow"].lerp(f["wrist"], 0.65)
        ft.tail = f["wrist"]
        ft.parent = fa
        ft.use_connect = True

        wr = arm_data.edit_bones.new(f"Wrist_{suffix}")
        wr.head = f["wrist"]
        wr.tail = f["knuckle_line"]
        wr.parent = ft
        wr.use_connect = True

        for fname, spec in f["fingers"].items():
            pts = spec["points"]
            parent_bone = wr
            for seg_i in range(3):
                bn = arm_data.edit_bones.new(f"{fname}_0{seg_i + 1}_{suffix}")
                bn.head = pts[seg_i]
                bn.tail = pts[seg_i + 1]
                bn.parent = parent_bone
                bn.use_connect = (seg_i > 0)
                parent_bone = bn

    bpy.ops.object.mode_set(mode="OBJECT")
    return arm_obj


def _build_hand_mesh_for_variant(
    variant_id: str,
    frames: dict,
    mats: Dict[str, bpy.types.Material],
) -> bpy.types.Object:
    """Build both L/R sleeves, forearms, hands, digits, nails, cuffs, armor pads, straps, watch, stitching."""
    mat_list = [
        mats["sleeve"],        # 0
        mats["cuff"],          # 1
        mats["glove_main"],    # 2
        mats["glove_palm"],    # 3
        mats["accent"],        # 4
        mats["skin"],          # 5
        mats["metal"],         # 6
        mats["nail"],          # 7
        mats["stitch"],        # 8
        mats["watch_dial"],    # 9
        mats["glass"],         # 10
    ]

    bm = bmesh.new()
    uv_layer = bm.loops.layers.uv.new("UVMap")

    for suffix, f in frames.items():
        s_sign = f["side_sign"]
        inward = -s_sign
        shoulder, elbow, wrist = f["shoulder"], f["elbow"], f["wrist"]
        side, up, fwd = f["side"], f["up"], f["fwd"]
        palm_mid, knuckle_line = f["palm_mid"], f["knuckle_line"]

        # 1. SLEEVE (Upper arm + forearm cloth drape with sculpted folds)
        sleeve_end_t = 0.84 if variant_id in ("V2_Mechanic", "V4_QuarryLeather") else 0.90
        sleeve_rings = []
        n_s = 16
        for i in range(n_s):
            t = i / (n_s - 1)
            if t < 0.25:
                pt = shoulder.lerp(elbow, t / 0.25)
                r_x = 0.056 - 0.004 * (t / 0.25)
                r_z = 0.053 - 0.003 * (t / 0.25)
            else:
                tf = ((t - 0.25) / 0.75) * sleeve_end_t
                pt = elbow.lerp(wrist, tf)
                flare = 0.006 * math.sin(tf * math.pi)
                if variant_id == "V2_Mechanic" and tf > 0.70:
                    flare += 0.008 * ((tf - 0.70) / 0.30)
                r_x = 0.052 - 0.015 * tf + flare
                r_z = 0.049 - 0.016 * tf + flare * 0.85
            sleeve_rings.append((pt, side, up, r_x, r_z, 0.0))

        _add_loft_tube(
            bm,
            uv_layer,
            sleeve_rings,
            u_segs=32,
            mat_idx=0,
            cap_start=True,
            cap_end=True,
            uv_scale_u=2.0,
            uv_scale_v=2.0,
            wrinkle_amp=0.048 if variant_id != "V3_Climber" else 0.025,
            wrinkle_freq=7.5 if variant_id != "V3_Climber" else 5.0,
            phase=s_sign * 1.1,
        )

        # 2. Inner arm/wrist skin cylinder (sealed cleanly!)
        skin_start = elbow.lerp(wrist, 0.62)
        skin_end = wrist + fwd * 0.015
        skin_rings = []
        for i in range(8):
            t = i / 7
            pt = skin_start.lerp(skin_end, t)
            rx = 0.034 - 0.004 * t
            rz = 0.028 - 0.005 * t
            skin_rings.append((pt, side, up, rx, rz, 0.0))
        _add_loft_tube(bm, uv_layer, skin_rings, u_segs=24, mat_idx=5, cap_start=True, cap_end=True, uv_scale_u=1.5, uv_scale_v=1.5)

        # 3. VARIANT-SPECIFIC SLEEVE / CUFF GEOMETRY (clear silhouette differences, flush fit!)
        cuff_pt = elbow.lerp(wrist, sleeve_end_t)
        if variant_id == "V1_OliveField":
            # Thick ribbed knit cuff extending past jacket hem + button tab welt
            _add_rounded_band(bm, uv_layer, cuff_pt + fwd * 0.016, side, up, fwd, 0.032, 0.026, 0.042, 0.0062, mat_idx=1, u_segs=32)
            # Jacket hem seam welt ring
            _add_rounded_band(bm, uv_layer, cuff_pt, side, up, fwd, 0.038, 0.032, 0.018, 0.0055, mat_idx=0, u_segs=32)
            rot = Matrix((side, fwd, up)).transposed()
            _add_beveled_box(bm, uv_layer, cuff_pt + side * (-inward * 0.039) + fwd * (-0.002), (0.007, 0.036, 0.015), rot, mat_idx=0, bevel_offset=0.002)
            _add_beveled_box(bm, uv_layer, cuff_pt + side * (-inward * 0.043) + fwd * 0.004, (0.004, 0.010, 0.010), rot, mat_idx=6, bevel_offset=0.0018)

        elif variant_id == "V2_Mechanic":
            # Flared rolled chore-shirt cuff flipped backward showing contrast flannel lining + brass snap
            _add_rounded_band(bm, uv_layer, cuff_pt - fwd * 0.006, side, up, fwd, 0.039, 0.034, 0.036, 0.0068, mat_idx=1, u_segs=32)
            _add_rounded_band(bm, uv_layer, cuff_pt - fwd * 0.024, side, up, fwd, 0.043, 0.037, 0.016, 0.0045, mat_idx=0, u_segs=32)
            rot = Matrix((side, fwd, up)).transposed()
            _add_beveled_box(bm, uv_layer, cuff_pt + side * (-inward * 0.045) - fwd * 0.005, (0.0045, 0.011, 0.011), rot, mat_idx=6, bevel_offset=0.0018)
            loop_c = wrist + up * (-0.024) - fwd * 0.012
            _add_beveled_box(bm, uv_layer, loop_c, (0.012, 0.024, 0.005), rot, mat_idx=4, bevel_offset=0.0016)

        elif variant_id == "V3_Climber":
            # Technical softshell sleeve with FLUSH taped seam strips + velcro storm tab + solid manifold field watch on LEFT wrist
            _add_rounded_band(bm, uv_layer, cuff_pt + fwd * 0.006, side, up, fwd, 0.034, 0.029, 0.032, 0.0052, mat_idx=1, u_segs=32)
            rot = Matrix((side, fwd, up)).transposed()
            # Two flush heat-sealed taped seam strips hugged tightly onto top forearm (no air gap!)
            for st_off in (-0.013, 0.013):
                mid_fa = elbow.lerp(wrist, 0.50) + up * 0.029 + side * st_off
                _add_beveled_box(bm, uv_layer, mid_fa, (0.008, 0.165, 0.007), rot, mat_idx=4, bevel_offset=0.0015)
            # Velcro storm cinch tab hugged tightly onto wrist cuff top
            _add_beveled_box(bm, uv_layer, cuff_pt + fwd * 0.008 + up * 0.031, (0.046, 0.020, 0.006), rot, mat_idx=4, bevel_offset=0.0015)
            if suffix == "R":
                cb_c = wrist + side * (-inward * 0.034) - fwd * 0.010 + up * (-0.006)
                _add_beveled_box(bm, uv_layer, cb_c, (0.006, 0.026, 0.012), rot, mat_idx=6, bevel_offset=0.002)
            # Field watch / compass on LEFT wrist (100% closed manifold cylinders, zero open disks!)
            if suffix == "L":
                wc = wrist - fwd * 0.018 + up * 0.031
                _add_rounded_band(bm, uv_layer, wrist - fwd * 0.018, side, up, fwd, 0.033, 0.028, 0.020, 0.0038, mat_idx=2, u_segs=32)
                _add_beveled_box(bm, uv_layer, wc, (0.034, 0.034, 0.010), rot, mat_idx=6, bevel_offset=0.003, segments=2)
                _add_beveled_box(bm, uv_layer, wc + side * 0.019, (0.005, 0.008, 0.0055), rot, mat_idx=6, bevel_offset=0.0012)
                # Solid thin dial cylinder
                dial_res = bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=28, radius1=0.014, radius2=0.014, depth=0.0025)
                d_verts = dial_res["verts"]
                d_xf = Matrix.Translation(wc + up * 0.0052) @ rot.to_4x4()
                bmesh.ops.transform(bm, matrix=d_xf, verts=d_verts)
                for df in {ff for vv in d_verts for ff in vv.link_faces}:
                    df.material_index = 9
                    df.smooth = True
                    for lp in df.loops:
                        local_p = d_xf.inverted() @ lp.vert.co
                        lp[uv_layer].uv = (local_p.x / 0.029 + 0.5, local_p.y / 0.029 + 0.5)

        elif variant_id == "V4_QuarryLeather":
            # Helical wrapped linen bandage cinching sleeve (no green inner bleed!) + tiny steel clip + tight leather gauntlet
            for b_i in range(3):
                off = -0.026 + b_i * 0.013
                _add_rounded_band(bm, uv_layer, cuff_pt + fwd * off, side, up, fwd, 0.0355 + b_i * 0.0006, 0.030 + b_i * 0.0005, 0.016, 0.0040, mat_idx=1, u_segs=32)
            rot = Matrix((side, fwd, up)).transposed()
            _add_beveled_box(bm, uv_layer, cuff_pt + up * 0.033 - fwd * 0.010, (0.007, 0.020, 0.004), rot, mat_idx=6, bevel_offset=0.0012)
            # Tightly fitted flared leather gauntlet cuff (sits cleanly over sleeve rim with zero bleed!)
            _add_rounded_band(bm, uv_layer, wrist - fwd * 0.014, side, up, fwd, 0.0365, 0.0295, 0.044, 0.0058, mat_idx=2, u_segs=32)
            for lx in (-0.011, 0.0, 0.011):
                _add_beveled_box(bm, uv_layer, wrist - fwd * 0.014 + side * lx + up * 0.0355, (0.0045, 0.032, 0.0045), rot, mat_idx=8, bevel_offset=0.001)

        # 4. PALM (sculpted multi-ring anatomical metacarpal block with palmar arch & thumb ridge)
        palm_mat = 2
        palm_rings = []
        n_p = 10
        for i in range(n_p):
            t = i / (n_p - 1)
            pt = wrist.lerp(knuckle_line, t)
            # anatomical widening toward knuckles + subtle arch dip at center
            rx = 0.031 + 0.0145 * (t ** 0.72) + 0.003 * math.sin(t * math.pi)
            rz = 0.0195 - 0.0045 * t + 0.0032 * math.sin(t * math.pi)
            palm_rings.append((pt, side, up, rx, rz, 0.0))
        _add_loft_tube(bm, uv_layer, palm_rings, u_segs=28, mat_idx=palm_mat, cap_start=True, cap_end=True, uv_scale_u=1.5, uv_scale_v=1.5)

        # Separate reinforced palm leather pad sitting cleanly on palmar face
        rot = Matrix((side, fwd, up)).transposed()
        _add_beveled_box(bm, uv_layer, palm_mid + up * (-0.0145), (0.062, 0.056, 0.006), rot, mat_idx=3, bevel_offset=0.0025, segments=2)

        # Anatomical thenar eminence / webbed thumb muscle mound bridging palm smoothly into thumb!
        t_base = f["fingers"]["Thumb"]["base"]
        t_pt1 = f["fingers"]["Thumb"]["points"][1]
        thenar_rings = [
            (wrist + fwd * 0.018 + side * (inward * 0.016) + up * (-0.004), side, up, 0.022, 0.016, 0.0),
            (t_base.lerp(palm_mid, 0.28) + up * (-0.005), side, up, 0.019, 0.014, 0.0),
            (t_base + (t_pt1 - t_base) * 0.18, side, up, 0.014, 0.012, 0.0),
        ]
        _add_loft_tube(bm, uv_layer, thenar_rings, u_segs=20, mat_idx=2, cap_start=True, cap_end=True, uv_scale_u=1.0, uv_scale_v=1.0)

        # Glove wrist strap (variants V1, V2)
        if variant_id in ("V1_OliveField", "V2_Mechanic"):
            _add_rounded_band(bm, uv_layer, wrist + fwd * 0.004, side, up, fwd, 0.036, 0.025, 0.024, 0.0046, mat_idx=3 if variant_id == "V2_Mechanic" else 4, u_segs=28)
            _add_beveled_box(bm, uv_layer, wrist + fwd * 0.004 + up * 0.0265, (0.022, 0.015, 0.005), rot, mat_idx=6, bevel_offset=0.0018)

        def _add_knuckle_pod(center: Vector, rx: float, ry: float, rz: float, m_idx: int):
            pod = bmesh.ops.create_uvsphere(bm, u_segments=16, v_segments=10, radius=1.0)
            p_verts = pod["verts"]
            xf = Matrix.Translation(center) @ rot.to_4x4() @ Matrix.Diagonal((rx, ry, rz, 1.0))
            bmesh.ops.transform(bm, matrix=xf, verts=p_verts)
            for pf in {ff for vv in p_verts for ff in vv.link_faces}:
                pf.material_index = m_idx
                pf.smooth = True
                for lp in pf.loops:
                    lp[uv_layer].uv = (lp.vert.co.x * 12.0 + 0.5, lp.vert.co.y * 12.0 + 0.5)

        # Knuckle armor / bumper / stitching ridge on dorsal hand (embedded snugly!)
        if variant_id == "V1_OliveField":
            # 4 contoured molded polymer knuckle domes embedded into glove arch + slim bridge bar
            for k_off, k_fwd in ((-0.029, -0.006), (-0.010, -0.003), (0.010, -0.004), (0.028, -0.008)):
                _add_knuckle_pod(knuckle_line + fwd * k_fwd + side * (inward * -k_off) + up * 0.0115, 0.0105, 0.0115, 0.0075, 4)
            _add_beveled_box(bm, uv_layer, knuckle_line - fwd * 0.008 + up * 0.0125, (0.068, 0.016, 0.006), rot, mat_idx=4, bevel_offset=0.0025, segments=2)
        elif variant_id == "V2_Mechanic":
            # Hi-vis rescue orange sculpted knuckle bumper pods + pleated accordion backhand ribs
            for k_off in (-0.028, -0.009, 0.009, 0.028):
                _add_knuckle_pod(knuckle_line - fwd * 0.008 + side * k_off + up * 0.012, 0.011, 0.010, 0.0068, 4)
            for rib_i in range(3):
                _add_beveled_box(bm, uv_layer, palm_mid + fwd * (-0.012 + rib_i * 0.011) + up * 0.0155, (0.062, 0.005, 0.0045), rot, mat_idx=3, bevel_offset=0.0014)
        elif variant_id == "V3_Climber":
            # Breathable curved knuckle pads embedded cleanly along knuckles
            for k_off in (-0.027, -0.009, 0.009, 0.027):
                _add_knuckle_pod(knuckle_line - fwd * 0.005 + side * k_off + up * 0.012, 0.0095, 0.0105, 0.0058, 4)
        elif variant_id == "V4_QuarryLeather":
            # Three raised hand-stitched tendon welt seams sitting cleanly above glove back (zero z-fighting!)
            for s_off in (-0.020, 0.0, 0.020):
                _add_beveled_box(bm, uv_layer, palm_mid + fwd * 0.004 + side * s_off + up * 0.0195, (0.0065, 0.062, 0.0055), rot, mat_idx=8, bevel_offset=0.0016)

        # 5. ARTICULATED FINGERS (smooth lofted 3-phalanx geometry + armor pods or exposed nails!)
        for fname, spec in f["fingers"].items():
            pts = spec["points"]
            rads = spec["radii"]
            # Sample smooth rings along all 3 phalanges with joint crease bulges
            f_rings = []
            ring_mats = []
            n_sub = 4
            for seg_i in range(3):
                p0, p1 = pts[seg_i], pts[seg_i + 1]
                r0, r1 = rads[seg_i], rads[seg_i + 1]
                s_v, u_v, _ = _basis_from_dir(p1 - p0, up)
                for k in range(n_sub):
                    tt = k / n_sub
                    pt = p0.lerp(p1, tt)
                    # Knuckle / IP joint subtle anatomical swell
                    swell = 1.0 + 0.09 * math.exp(-((tt - 0.0) * 4.5) ** 2) + 0.04 * math.sin(tt * math.pi)
                    rx = (r0 + (r1 - r0) * tt) * swell
                    rz = rx * 0.90
                    f_rings.append((pt, s_v, u_v, rx, rz, 0.0))
                    # V3 Climber exposes realistic skin distal phalanx!
                    is_exposed = (variant_id == "V3_Climber" and seg_i >= 2)
                    ring_mats.append(5 if is_exposed else 2)
            # Final tip ring
            p_last = pts[-1]
            s_last, u_last, _ = _basis_from_dir(pts[-1] - pts[-2], up)
            f_rings.append((p_last, s_last, u_last, rads[-1] * 0.85, rads[-1] * 0.72, 0.0))
            ring_mats.append(5 if variant_id == "V3_Climber" else 2)

            if variant_id == "V3_Climber":
                # Split into gloved proximal+mid & exposed skin distal with fingernail (no shared internal cap -> 0 non-manifold edges!)
                split_idx = 2 * n_sub + 1
                _add_loft_tube(bm, uv_layer, f_rings[:split_idx], u_segs=20, mat_idx=2, cap_start=True, cap_end=False, uv_scale_u=1.0, uv_scale_v=1.5)
                # Gloved cuff rim around cut-off finger
                c_pt, c_s, c_u, c_rx, c_rz, _ = f_rings[split_idx - 1]
                c_fwd = (pts[2] - pts[1]).normalized()
                _add_rounded_band(bm, uv_layer, c_pt, c_s, c_u, c_fwd, c_rx + 0.001, c_rz + 0.001, 0.006, 0.0022, mat_idx=3, u_segs=20)
                _add_loft_tube(bm, uv_layer, f_rings[split_idx - 1:], u_segs=20, mat_idx=5, cap_start=False, cap_end=True, uv_scale_u=1.0, uv_scale_v=1.0)
                # Modeled fingernail plate!
                d_fwd = (pts[3] - pts[2]).normalized()
                d_rot = Matrix((s_last, d_fwd, u_last)).transposed()
                nail_c = pts[2].lerp(pts[3], 0.62) + u_last * (rads[3] * 0.76)
                _add_beveled_box(bm, uv_layer, nail_c, (rads[3] * 1.15, (pts[3] - pts[2]).length * 0.56, 0.0024), d_rot, mat_idx=7, bevel_offset=0.0008, segments=1)
            else:
                _add_loft_tube(bm, uv_layer, f_rings, u_segs=20, mat_idx=2, cap_start=True, cap_end=True, uv_scale_u=1.0, uv_scale_v=2.0)
                # Add molded armor pods on V1 proximal phalanges or leather stitch patches on V2/V4
                if variant_id == "V1_OliveField" and fname != "Thumb":
                    p0, p1 = pts[0], pts[1]
                    df = (p1 - p0).normalized()
                    ds, du, _ = _basis_from_dir(df, up)
                    drot = Matrix((ds, df, du)).transposed()
                    _add_beveled_box(bm, uv_layer, p0.lerp(p1, 0.52) + du * (rads[0] * 0.92), (rads[0] * 1.4, (p1 - p0).length * 0.62, 0.0055), drot, mat_idx=4, bevel_offset=0.0018)
                elif variant_id == "V2_Mechanic":
                    # Leather tip wrap accent
                    p0, p1 = pts[2], pts[3]
                    df = (p1 - p0).normalized()
                    ds, du, _ = _basis_from_dir(df, up)
                    drot = Matrix((ds, df, du)).transposed()
                    _add_beveled_box(bm, uv_layer, p0.lerp(p1, 0.5) - du * (rads[2] * 0.72), (rads[2] * 1.25, (p1 - p0).length * 0.68, 0.004), drot, mat_idx=3, bevel_offset=0.0012)

    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=1e-5)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    me = bpy.data.meshes.new(f"FPSArms_{variant_id}")
    bm.to_mesh(me)
    bm.free()

    obj = bpy.data.objects.new(f"FPSArms_{variant_id}_LOD0", me)
    for m in mat_list:
        obj.data.materials.append(m)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def _assign_smooth_weights(mesh_obj: bpy.types.Object, arm_obj: bpy.types.Object) -> None:
    """Assign clean normalized bone weights (max 4 influences, ZERO unweighted verts)."""
    bones = arm_obj.data.bones
    # Build vertex groups for all deform bones
    for b in bones:
        mesh_obj.vertex_groups.new(name=b.name)

    def _dist_to_segment(p: Vector, a: Vector, b: Vector) -> float:
        ab = b - a
        l2 = ab.length_squared
        if l2 < 1e-10:
            return (p - a).length
        t = max(0.0, min(1.0, (p - a).dot(ab) / l2))
        return (p - (a + ab * t)).length

    segs = [(b.name, b.head_local.copy(), b.tail_local.copy()) for b in bones if b.name != "Root"]
    for v in mesh_obj.data.vertices:
        p = v.co
        # Only match same side (left x < 0, right x > 0) for crisp zero-bleed weights!
        side_want = "_L" if p.x < 0.0 else "_R"
        dists = []
        for bname, a, b in segs:
            if not bname.endswith(side_want):
                continue
            d = _dist_to_segment(p, a, b)
            dists.append((d, bname))
        dists.sort(key=lambda x: x[0])
        top = dists[:3]
        # Inverse-distance Gaussian-sharp blend
        weights = []
        for d, bname in top:
            w = 1.0 / ((d + 0.004) ** 3.2)
            weights.append((bname, w))
        wsum = sum(w for _, w in weights)
        for bname, w in weights:
            nw = w / max(wsum, 1e-8)
            if nw > 0.005:
                mesh_obj.vertex_groups[bname].add([v.index], nw, "REPLACE")

    # Parent mesh to armature
    mesh_obj.parent = arm_obj
    mod = mesh_obj.modifiers.new("Armature", type="ARMATURE")
    mod.object = arm_obj


def _add_sockets(arm_obj: bpy.types.Object, frames: dict) -> list[bpy.types.Object]:
    """Add named empty attachment sockets for future weapon/item plans."""
    sockets = []
    specs = [
        ("SOCK_Grip_R", "Wrist_R", frames["R"]["palm_mid"] + frames["R"]["up"] * (-0.032)),
        ("SOCK_Support_L", "Wrist_L", frames["L"]["palm_mid"] + frames["L"]["up"] * (-0.032)),
        ("SOCK_Item_R", "Wrist_R", frames["R"]["fingers"]["Index"]["points"][2]),
        ("SOCK_Watch_L", "ForearmTwist_L", frames["L"]["wrist"] - frames["L"]["fwd"] * 0.022 + frames["L"]["up"] * 0.034),
    ]
    for sname, bone_name, world_pos in specs:
        emp = bpy.data.objects.new(sname, None)
        emp.empty_display_type = "ARROWS"
        emp.empty_display_size = 0.025
        emp.location = world_pos
        emp.parent = arm_obj
        emp.parent_type = "BONE"
        emp.parent_bone = bone_name
        # Reset offset in bone space
        bpy.context.scene.collection.objects.link(emp)
        sockets.append(emp)
    return sockets


def _make_lod_copy(src: bpy.types.Object, arm_obj: bpy.types.Object, suffix: str, ratio: float) -> bpy.types.Object:
    dup = src.copy()
    dup.data = src.data.copy()
    dup.name = src.name.replace("_LOD0", f"_{suffix}")
    bpy.context.scene.collection.objects.link(dup)
    dec = dup.modifiers.new("Decimate", type="DECIMATE")
    dec.ratio = ratio
    bpy.context.view_layer.objects.active = dup
    bpy.ops.object.modifier_apply(modifier=dec.name)
    dup.parent = arm_obj
    # Move off-screen hidden from render by default so LOD0 stays clean
    dup.hide_render = True
    return dup


def _make_animations(arm_obj: bpy.types.Object) -> list[str]:
    """Author 8 clean weapon-agnostic FPS hand animation clips as NLA tracks."""
    arm_obj.animation_data_create()
    pb = arm_obj.pose.bones
    for b in pb:
        b.rotation_mode = "XYZ"

    def _reset_pose():
        for b in pb:
            b.location = (0, 0, 0)
            b.rotation_euler = (0, 0, 0)

    def _key_all(frame: int, names: Optional[list[str]] = None):
        for b in pb:
            if names is None or b.name in names:
                b.keyframe_insert(data_path="rotation_euler", frame=frame)
                if b.name in ("Root", "UpperArm_L", "UpperArm_R", "Forearm_L", "Forearm_R", "Wrist_L", "Wrist_R"):
                    b.keyframe_insert(data_path="location", frame=frame)

    def _curl_fingers(side: str, amt: float, thumb_amt: float = 0.0, index_amt: Optional[float] = None):
        for fn in ("Thumb", "Index", "Middle", "Ring", "Pinky"):
            a = thumb_amt if fn == "Thumb" else (index_amt if (fn == "Index" and index_amt is not None) else amt)
            for s in (1, 2, 3):
                b = pb.get(f"{fn}_0{s}_{side}")
                if b:
                    b.rotation_euler = (math.radians(a * (0.9 if s == 1 else 1.15)), 0.0, 0.0)

    def _author(name: str, end_f: int, pose_fn):
        act = bpy.data.actions.new(name=name)
        arm_obj.animation_data.action = act
        pose_fn(end_f)
        track = arm_obj.animation_data.nla_tracks.new()
        track.name = name
        strip = track.strips.new(name, 1, act)
        strip.action_frame_start = 1
        strip.action_frame_end = end_f
        strip.mute = False
        arm_obj.animation_data.action = None
        return name

    names = []

    def p_idle(end_f):
        for f, z_off, wr in ((1, 0.0, 0.0), (15, 0.004, 2.2), (30, 0.0, 0.0), (45, -0.003, -1.8), (60, 0.0, 0.0)):
            _reset_pose()
            pb["Root"].location = (0.0, 0.0, z_off)
            pb["Wrist_L"].rotation_euler = (math.radians(wr), 0, 0)
            pb["Wrist_R"].rotation_euler = (math.radians(-wr), 0, 0)
            _key_all(f)
    names.append(_author("Idle", 60, p_idle))

    def p_fist(end_f):
        _reset_pose()
        _key_all(1)
        _reset_pose()
        pb["UpperArm_L"].rotation_euler = (math.radians(14), math.radians(16), math.radians(-18))
        pb["UpperArm_R"].rotation_euler = (math.radians(16), math.radians(-14), math.radians(18))
        _curl_fingers("L", 52.0, thumb_amt=34.0)
        _curl_fingers("R", 54.0, thumb_amt=36.0)
        _key_all(14)
        _key_all(28)
        _reset_pose()
        _key_all(end_f)
    names.append(_author("Fist_Brace", 40, p_fist))

    def p_shove(end_f):
        _reset_pose()
        _key_all(1)
        _reset_pose()
        pb["Root"].location = (0, -0.03, 0.0)
        pb["Wrist_L"].rotation_euler = (math.radians(-38), 0, 0)
        pb["Wrist_R"].rotation_euler = (math.radians(-38), 0, 0)
        _key_all(10)
        _reset_pose()
        pb["Root"].location = (0, 0.14, 0.03)
        pb["Wrist_L"].rotation_euler = (math.radians(-46), 0, 0)
        pb["Wrist_R"].rotation_euler = (math.radians(-46), 0, 0)
        _key_all(18)
        _reset_pose()
        _key_all(end_f)
    names.append(_author("Shove", 36, p_shove))

    def p_grip_pistol(end_f):
        _reset_pose()
        _key_all(1)
        _reset_pose()
        pb["Wrist_R"].rotation_euler = (math.radians(8), math.radians(-8), 0)
        pb["UpperArm_L"].rotation_euler = (math.radians(6), math.radians(12), math.radians(-14))
        _curl_fingers("R", 52.0, thumb_amt=28.0, index_amt=12.0)
        _curl_fingers("L", 40.0, thumb_amt=18.0)
        _key_all(16)
        _key_all(28)
        _reset_pose()
        _key_all(end_f)
    names.append(_author("Grip_Pistol", 40, p_grip_pistol))

    def p_grip_rifle(end_f):
        _reset_pose()
        _key_all(1)
        _reset_pose()
        pb["UpperArm_L"].location = (0.04, 0.11, 0.02)
        pb["Wrist_L"].rotation_euler = (math.radians(-10), math.radians(24), math.radians(12))
        pb["Wrist_R"].rotation_euler = (math.radians(10), math.radians(-6), 0)
        _curl_fingers("R", 50.0, thumb_amt=30.0, index_amt=14.0)
        _curl_fingers("L", 34.0, thumb_amt=14.0)
        _key_all(16)
        _key_all(28)
        _reset_pose()
        _key_all(end_f)
    names.append(_author("Grip_Rifle", 40, p_grip_rifle))

    def p_inspect(end_f):
        _reset_pose()
        _key_all(1)
        _reset_pose()
        pb["Wrist_L"].rotation_euler = (math.radians(-14), math.radians(-78), math.radians(12))
        pb["Wrist_R"].rotation_euler = (math.radians(-14), math.radians(78), math.radians(-12))
        _key_all(22)
        _reset_pose()
        pb["Wrist_L"].rotation_euler = (math.radians(16), math.radians(52), math.radians(-8))
        pb["Wrist_R"].rotation_euler = (math.radians(16), math.radians(-52), math.radians(8))
        _key_all(44)
        _reset_pose()
        _key_all(end_f)
    names.append(_author("Inspect_Hands", 64, p_inspect))

    def p_pickup(end_f):
        _reset_pose()
        _key_all(1)
        _reset_pose()
        pb["UpperArm_R"].location = (-0.04, 0.13, -0.04)
        pb["Wrist_R"].rotation_euler = (math.radians(22), 0, 0)
        _curl_fingers("R", 12.0, thumb_amt=8.0)
        _key_all(16)
        _curl_fingers("R", 48.0, thumb_amt=36.0)
        _key_all(28)
        _reset_pose()
        _key_all(end_f)
    names.append(_author("PickUp_Reach", 48, p_pickup))

    def p_door(end_f):
        _reset_pose()
        _key_all(1)
        _reset_pose()
        pb["UpperArm_R"].location = (-0.03, 0.11, 0.02)
        _curl_fingers("R", 46.0, thumb_amt=28.0)
        _key_all(14)
        pb["Wrist_R"].rotation_euler = (0.0, math.radians(52), 0.0)
        _key_all(26)
        pb["UpperArm_R"].location = (0.02, -0.05, 0.01)
        _key_all(36)
        _reset_pose()
        _key_all(end_f)
    names.append(_author("Open_Door", 48, p_door))

    return names


def _build_variant_materials(variant_id: str) -> Dict[str, bpy.types.Material]:
    common = {
        "skin": make_pbr_material(f"M_{variant_id}_Skin", color_path=P1_TEX_DIR / "skin_color.png", normal_path=P1_TEX_DIR / "skin_normal.png", roughness_path=P1_TEX_DIR / "skin_roughness.png", subsurface=0.16, roughness_scale=0.96, normal_strength=0.95),
        "nail": make_pbr_material(f"M_{variant_id}_Nail", color_path=P1_TEX_DIR / "skin_color.png", tint=(0.92, 0.80, 0.72), tint_strength=0.45, roughness=0.30, coat_weight=0.40),
        "metal": make_pbr_material(f"M_{variant_id}_Metal", folder=CC0_DIR / "metal_brushed", tint=(0.20, 0.21, 0.23), tint_strength=0.82, metallic=0.92, roughness_scale=0.52),
        "stitch": make_pbr_material(f"M_{variant_id}_Stitch", color_path=P2_TEX_DIR / "stitch_color.png", normal_path=P2_TEX_DIR / "stitch_normal.png", roughness_path=P2_TEX_DIR / "stitch_roughness.png", normal_strength=1.45),
        "watch_dial": make_pbr_material(f"M_{variant_id}_WatchDial", color_path=P2_TEX_DIR / "watch_dial.png", roughness=0.25),
        "glass": make_pbr_material(f"M_{variant_id}_Glass_Clear", base_color=(0.90, 0.94, 0.96, 1.0), roughness=0.04, transmission=0.92, ior=1.52, alpha=0.28),
    }

    if variant_id == "V1_OliveField":
        specific = {
            "sleeve": make_pbr_material(f"M_{variant_id}_Sleeve", folder=CC0_DIR / "fabric_olive", tint=(0.15, 0.20, 0.11), tint_strength=0.94, roughness_scale=1.18, normal_strength=1.45, uv_scale=(2, 2)),
            "cuff": make_pbr_material(f"M_{variant_id}_Cuff", folder=CC0_DIR / "fabric_knit", tint=(0.10, 0.12, 0.08), tint_strength=0.95, roughness_scale=1.22, normal_strength=1.55, uv_scale=(3, 3)),
            "glove_main": make_pbr_material(f"M_{variant_id}_GloveMain", folder=CC0_DIR / "leather_dark", tint=(0.11, 0.10, 0.09), tint_strength=0.90, roughness_scale=1.18, normal_strength=1.65),
            "glove_palm": make_pbr_material(f"M_{variant_id}_GlovePalm", folder=CC0_DIR / "rubber", tint=(0.08, 0.08, 0.085), tint_strength=0.92, roughness_scale=1.16, normal_strength=1.35),
            "accent": make_pbr_material(f"M_{variant_id}_Accent", folder=CC0_DIR / "plastic", tint=(0.09, 0.11, 0.09), tint_strength=0.96, roughness_scale=0.88, normal_strength=1.1),
        }
    elif variant_id == "V2_Mechanic":
        specific = {
            "sleeve": make_pbr_material(f"M_{variant_id}_Sleeve", folder=CC0_DIR / "fabric_denim", tint=(0.13, 0.16, 0.20), tint_strength=0.92, roughness_scale=1.18, normal_strength=1.45, uv_scale=(2, 2)),
            "cuff": make_pbr_material(f"M_{variant_id}_Cuff", folder=CC0_DIR / "fabric_burlap", tint=(0.36, 0.16, 0.12), tint_strength=0.88, roughness_scale=1.15, normal_strength=1.4, uv_scale=(2, 2)),
            "glove_main": make_pbr_material(f"M_{variant_id}_GloveMain", folder=CC0_DIR / "leather_tan", tint=(0.56, 0.36, 0.20), tint_strength=0.78, roughness_scale=1.12, normal_strength=1.5),
            "glove_palm": make_pbr_material(f"M_{variant_id}_GlovePalm", folder=CC0_DIR / "leather_dark", tint=(0.24, 0.16, 0.10), tint_strength=0.85, roughness_scale=1.15, normal_strength=1.55),
            "accent": make_pbr_material(f"M_{variant_id}_Accent", folder=CC0_DIR / "fabric_olive", tint=(0.76, 0.24, 0.06), tint_strength=0.95, roughness_scale=1.05, normal_strength=1.2),
        }
    elif variant_id == "V3_Climber":
        specific = {
            "sleeve": make_pbr_material(f"M_{variant_id}_Sleeve", folder=CC0_DIR / "fabric_olive", tint=(0.72, 0.22, 0.06), tint_strength=0.95, roughness_scale=0.88, coat_weight=0.18, normal_strength=1.15, uv_scale=(2, 2)),
            "cuff": make_pbr_material(f"M_{variant_id}_Cuff", folder=CC0_DIR / "plastic", tint=(0.10, 0.12, 0.14), tint_strength=0.95, roughness_scale=0.90, normal_strength=1.0),
            "glove_main": make_pbr_material(f"M_{variant_id}_GloveMain", folder=CC0_DIR / "fabric_denim", tint=(0.10, 0.11, 0.13), tint_strength=0.94, roughness_scale=1.15, normal_strength=1.4),
            "glove_palm": make_pbr_material(f"M_{variant_id}_GlovePalm", folder=CC0_DIR / "leather_tan", tint=(0.38, 0.28, 0.20), tint_strength=0.80, roughness_scale=1.12, normal_strength=1.45),
            "accent": make_pbr_material(f"M_{variant_id}_Accent", folder=CC0_DIR / "rubber", tint=(0.08, 0.09, 0.10), tint_strength=0.94, roughness_scale=0.90, normal_strength=1.1),
        }
    else:  # V4_QuarryLeather
        specific = {
            "sleeve": make_pbr_material(f"M_{variant_id}_Sleeve", folder=CC0_DIR / "fabric_burlap", tint=(0.56, 0.52, 0.44), tint_strength=0.86, roughness_scale=1.18, normal_strength=1.45, uv_scale=(2, 2)),
            "cuff": make_pbr_material(f"M_{variant_id}_Cuff", folder=CC0_DIR / "fabric_burlap", tint=(0.74, 0.68, 0.56), tint_strength=0.88, roughness_scale=1.20, normal_strength=1.5, uv_scale=(3, 3)),
            "glove_main": make_pbr_material(f"M_{variant_id}_GloveMain", folder=CC0_DIR / "leather_dark", tint=(0.30, 0.19, 0.11), tint_strength=0.78, roughness_scale=1.08, coat_weight=0.08, normal_strength=1.55),
            "glove_palm": make_pbr_material(f"M_{variant_id}_GlovePalm", folder=CC0_DIR / "leather_dark", tint=(0.15, 0.10, 0.07), tint_strength=0.88, roughness_scale=1.15, normal_strength=1.55),
            "accent": make_pbr_material(f"M_{variant_id}_Accent", folder=CC0_DIR / "leather_tan", tint=(0.50, 0.34, 0.20), tint_strength=0.78, roughness_scale=1.05, normal_strength=1.4),
        }
    return {**common, **specific}


def _render_variant_suite(scene: bpy.types.Scene, variant_id: str, arm_obj: bpy.types.Object, lod0_obj: bpy.types.Object, out_dir: Path) -> dict:
    out_dir.mkdir(parents=True, exist_ok=True)
    setup_lookdev(scene, "cold_dawn")
    # Standard review angles
    views = {
        "first_person": ((0.0, 0.0, 0.0), (0.0, 0.38, -0.09), 34.0),
        "front": ((0.0, 0.88, -0.04), (0.0, 0.28, -0.10), 48.0),
        "three_quarter": ((0.52, 0.62, 0.20), (0.0, 0.28, -0.10), 45.0),
        "side": ((0.78, 0.28, -0.04), (0.0, 0.26, -0.10), 48.0),
        "closeup_hands": ((0.18, 0.64, 0.12), (0.08, 0.34, -0.09), 58.0),
    }
    rendered = {}
    for vname, (loc, tgt, lens) in views.items():
        p = out_dir / f"{vname}.png"
        render_view(scene, p, loc, tgt, lens=lens, width=1024, height=640, samples=28)
        rendered[vname] = p

    # 3 lighting looks comparison on first-person view
    look_paths = render_under_looks(
        scene,
        out_dir,
        "fp_look",
        cam_loc=(0.0, 0.0, 0.0),
        target=(0.0, 0.38, -0.09),
        looks=("overcast", "sodium_dusk", "moonlit_rain"),
        lens=34.0,
        width=960,
        height=540,
        samples=24,
    )
    make_contact_sheet(
        [
            ("FIRST PERSON", rendered["first_person"]),
            ("THREE QUARTER", rendered["three_quarter"]),
            ("CLOSEUP HANDS", rendered["closeup_hands"]),
            ("SIDE PROFILE", rendered["side"]),
        ],
        out_dir / "review_sheet.png",
        cols=2,
        tile_w=640,
        tile_h=360,
        title=f"PHASE 2 (HANDS ONLY) — {variant_id}",
    )

    # Render short MP4 video for Inspect_Hands clip (32 frames at 16fps -> smooth 2s turntable motion!)
    mp4_path = out_dir / "inspect_hands.mp4"
    frames_dir = out_dir / "_tmp_frames"
    frames_dir.mkdir(parents=True, exist_ok=True)
    setup_lookdev(scene, "overcast")
    cam = create_camera("CAM_Anim", (0.0, 0.0, 0.0), (0.0, 0.38, -0.09), lens=34.0)
    scene.camera = cam
    configure_cycles(scene, samples=14, width=640, height=360)

    # Mute all NLA tracks except Inspect_Hands
    for tr in arm_obj.animation_data.nla_tracks:
        tr.mute = (tr.name != "Inspect_Hands")

    for step_i, fr in enumerate(range(1, 65, 4)):
        scene.frame_set(fr)
        scene.render.filepath = str(frames_dir / f"frame_{step_i:03d}.png")
        bpy.ops.render.render(write_still=True)

    # Restore all tracks unmuted
    for tr in arm_obj.animation_data.nla_tracks:
        tr.mute = False
    scene.frame_set(1)
    bpy.data.objects.remove(cam, do_unlink=True)

    # Encode MP4 with ffmpeg
    subprocess.run(
        [
            "ffmpeg", "-y", "-framerate", "10",
            "-i", str(frames_dir / "frame_%03d.png"),
            "-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "22",
            str(mp4_path),
        ],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    # Clean temporary frame PNGs so repo stays clean
    for fp in frames_dir.glob("*.png"):
        fp.unlink()
    frames_dir.rmdir()

    return {
        "views": {k: str(v.relative_to(REPO_ROOT)) for k, v in rendered.items()},
        "looks": [str(p.relative_to(REPO_ROOT)) for p in look_paths],
        "review_sheet": str((out_dir / "review_sheet.png").relative_to(REPO_ROOT)),
        "video": str(mp4_path.relative_to(REPO_ROOT)),
    }


def build_variant(variant_id: str) -> dict:
    scene = reset_scene()
    mats = _build_variant_materials(variant_id)
    frames = {"L": _hand_frame(-1.0), "R": _hand_frame(1.0)}
    arm_obj = _create_armature(f"ARM_{variant_id}", frames)
    lod0_obj = _build_hand_mesh_for_variant(variant_id, frames, mats)
    _assign_smooth_weights(lod0_obj, arm_obj)
    sockets = _add_sockets(arm_obj, frames)

    # LOD1–LOD3 runtime tiers
    lod1 = _make_lod_copy(lod0_obj, arm_obj, "LOD1", 0.50)
    lod2 = _make_lod_copy(lod0_obj, arm_obj, "LOD2", 0.22)
    lod3 = _make_lod_copy(lod0_obj, arm_obj, "LOD3", 0.10)

    # Animations (8 weapon-agnostic hand clips!)
    action_names = _make_animations(arm_obj)

    # Save master .blend
    blend_path = MASTERS_DIR / f"FPSArms_{variant_id}.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(blend_path))

    # Run mesh, texture & rig validators
    r_mesh = validate_mesh([lod0_obj, lod1, lod2, lod3], min_lod0_tris=12000, max_lod0_tris=52000, require_lods=True)
    r_tex = validate_textures([lod0_obj])
    r_rig = validate_rig(arm_obj, [lod0_obj], required_actions=action_names, max_influences=4)

    # Export isolated GLB (LOD0 + armature + sockets + embedded textures + 8 clips)
    glb_path = EXPORTS_DIR / f"FPSArms_{variant_id}.glb"
    export_isolated_glb(glb_path, [arm_obj, lod0_obj, *sockets], export_animations=True)

    # Renders + MP4 animation preview
    renders = _render_variant_suite(scene, variant_id, arm_obj, lod0_obj, RENDERS_DIR / f"FPSArms_{variant_id}")

    # Validate GLB re-import in clean empty scene
    r_exp = validate_export(glb_path, expected_actions=action_names, require_embedded_images=True)

    all_pass = bool(r_mesh["pass"] and r_tex["pass"] and r_rig["pass"] and r_exp["pass"])
    print(f"VARIANT {variant_id}: lod0_tris={r_mesh['total_lod0_tris']}, all_pass={all_pass}")
    if not all_pass:
        print("  MESH:", r_mesh["issues"])
        print("  TEX :", r_tex["issues"])
        print("  RIG :", r_rig["issues"])
        print("  EXP :", r_exp["issues"])
    return {
        "variant_id": variant_id,
        "blend": str(blend_path.relative_to(REPO_ROOT)),
        "glb": str(glb_path.relative_to(REPO_ROOT)),
        "lod0_tris": r_mesh["total_lod0_tris"],
        "actions": action_names,
        "validation": {"mesh": r_mesh, "textures": r_tex, "rig": r_rig, "export": r_exp, "all_pass": all_pass},
        "renders": renders,
    }


def main() -> None:
    all_variants = ["V1_OliveField", "V2_Mechanic", "V3_Climber", "V4_QuarryLeather"]
    selected = list(all_variants)
    if "--variants" in sys.argv:
        idx = sys.argv.index("--variants")
        if idx + 1 < len(sys.argv):
            selected = [v.strip() for v in sys.argv[idx + 1].split(",") if v.strip()]

    prev_results = {}
    if MANIFEST_PATH.exists():
        try:
            for item in json.loads(MANIFEST_PATH.read_text()).get("variants", []):
                prev_results[item["variant_id"]] = item
        except Exception:
            pass

    for vid in selected:
        prev_results[vid] = build_variant(vid)

    results = [prev_results[v] for v in all_variants if v in prev_results]

    # Build a 4-variant side-by-side comparison sheet (first-person + close-up)
    fp_tiles = [(vid, RENDERS_DIR / f"FPSArms_{vid}" / "first_person.png") for vid in all_variants]
    cu_tiles = [(vid, RENDERS_DIR / f"FPSArms_{vid}" / "closeup_hands.png") for vid in all_variants]
    fp_sheet = make_contact_sheet(
        fp_tiles,
        RENDERS_DIR / "lineup_4_variants_fp.png",
        cols=2,
        tile_w=640,
        tile_h=400,
        title="PHASE 2 (HANDS ONLY) — 4 Geometrically Distinct FPS Arms Variants (First-Person)",
    )
    cu_sheet = make_contact_sheet(
        cu_tiles,
        RENDERS_DIR / "lineup_4_variants_closeup.png",
        cols=2,
        tile_w=640,
        tile_h=400,
        title="PHASE 2 (HANDS ONLY) — 4 Variants Close-Up Comparison (Cuffs, Gloves, Nails, Watch)",
    )

    manifest = {
        "phase": "Phase 2 — FPS Arms & Hands Only (NO weapons per user plan)",
        "variants_count": len(results),
        "all_pass": bool(len(results) == 4 and all(r["validation"]["all_pass"] for r in results)),
        "lineup_fp": str(fp_sheet.relative_to(REPO_ROOT)),
        "lineup_closeup": str(cu_sheet.relative_to(REPO_ROOT)),
        "variants": results,
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2) + "\n")
    print(f"PHASE 2 (HANDS) DONE: {len(results)} variants, all_pass={manifest['all_pass']}")


if __name__ == "__main__":
    main()
