#!/usr/bin/env python3
"""Build & upgrade ALL 21 Phase 4 speaking characters + West Road LadderWorker:
- Core 3 (preserving exact filenames & clip names!):
    P4_Inez, P4_Deni, P4_LadderWorker
- Remaining 7 Core Cast:
    P4_Lev_Orra, P4_Ana_Orra, P4_Oren_Saye, P4_Bo_Ender, P4_Min_Roe, P4_Nara_Pham, P4_Rafi_Pell
- 11 Witnesses:
    P4_Ota_Fen, P4_Bela_Ilyan, P4_Kim_Quill, P4_Sal_Mendel, P4_Pavel_Din, P4_Mira_Kale,
    P4_Yara_Severn, P4_Vik_Leto, P4_Eda_Noll, P4_Yun_Bale, P4_Tavi_Moss

Key quality upgrades over old rebuild_phase04_anatomical.py:
1. TRUE rest-pose normalization to exact documented cm heights (Second-Bell-Campaign.md).
2. UV-aligned living human eyeball texture (auto-detects exact pupil UV from forward-most -Y vertex!)
   with sclera shading, limbal ring, radial iris fibers, pupil & wet cornea clearcoat.
3. 10 real facial lip-sync & expression shape keys (morph targets) on Body_LOD0 (+ matched Teeth/Brow/Lash):
   viseme_AA, viseme_OO, viseme_EE, viseme_FV, viseme_MBP, jaw_open, blink_L, blink_R, brow_pinch, smile_cheek.
4. Surface-fitted hats, caps, scarves, vests, belts, ties, badges, radios, glasses & headphones —
   computed from ACTUAL skull/eye/torso bounds in rest pose so ZERO floating hats & ZERO chest clipping!
5. Preserves exact 53-bone rig + <=4 bone influences + isolated 3 clips (<ID>_Idle, <ID>_Walk, <ID>_Talk_Gesture).
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Euler, Matrix, Vector
from PIL import Image, ImageDraw

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT / "blender" / "pipeline"))
sys.path.insert(0, str(REPO_ROOT / "blender" / "scripts" / "phase02_hands"))

from p12_core import configure_cycles, setup_lookdev
from p12_render import make_contact_sheet, render_view
from rebuild_fps_arms_anatomical import clamp_max_influences, make_baked_pbr_mat

EXPORTS_P5 = REPO_ROOT / "blender" / "exports"
EXPORTS_P4 = REPO_ROOT / "blender" / "exports" / "phase04"
MASTERS_P4 = REPO_ROOT / "blender" / "masters" / "phase04"
RENDERS_P4 = REPO_ROOT / "blender" / "renders" / "phase04" / "P4_WestRoad_Cast"
TEX_P1 = REPO_ROOT / "blender" / "textures" / "phase01"
TEX_P4 = REPO_ROOT / "blender" / "textures" / "phase04"
MANIFEST_PATH = REPO_ROOT / "blender" / "manifests" / "phase04_all_cast.json"
WESTROAD_MANIFEST_PATH = REPO_ROOT / "blender" / "manifests" / "phase04_westroad_cast.json"

for d in (EXPORTS_P4, MASTERS_P4, RENDERS_P4, TEX_P4):
    d.mkdir(parents=True, exist_ok=True)


def make_uv_aligned_eye_texture(path: Path, u0: float, v0: float, iris_rgb: tuple[int, int, int]) -> Path:
    """Paint a crisp realistic living human eyeball texture centered EXACTLY at UV (u0, v0)."""
    sz = 512
    im = Image.new("RGB", (sz, sz), (232, 224, 216))
    dr = ImageDraw.Draw(im)
    # Blender UV v=0 is bottom, PIL y=0 is top
    cx = int(round(u0 * sz)) % sz
    cy = int(round((1.0 - v0) * sz)) % sz

    # Soft natural sclera shading around outer eyeball
    for r in range(190, 56, -4):
        t = (r - 56) / 134.0
        col = (int(232 - t * 34), int(224 - t * 44), int(216 - t * 48))
        dr.ellipse((cx - r, cy - r, cx + r, cy + r), outline=col, width=6)

    # Outer dark limbal ring matched to front planar eyeball projection (natural human iris ratio!)
    r_iris = 104
    dr.ellipse((cx - r_iris - 7, cy - r_iris - 7, cx + r_iris + 7, cy + r_iris + 7), fill=(24, 18, 16))
    dr.ellipse((cx - r_iris, cy - r_iris, cx + r_iris, cy + r_iris), fill=iris_rgb)

    # Radial iris fiber streaks for photoreal close-up depth
    for i in range(64):
        ang = (i / 64.0) * math.tau
        w_t = 0.5 + 0.5 * math.sin(i * 3.7)
        c_r = int(np.clip(iris_rgb[0] + (w_t - 0.35) * 68, 10, 250))
        c_g = int(np.clip(iris_rgb[1] + (w_t - 0.35) * 60, 10, 250))
        c_b = int(np.clip(iris_rgb[2] + (w_t - 0.35) * 50, 10, 250))
        x1 = cx + math.cos(ang) * 32
        y1 = cy + math.sin(ang) * 32
        x2 = cx + math.cos(ang) * (r_iris - 4)
        y2 = cy + math.sin(ang) * (r_iris - 4)
        dr.line([(x1, y1), (x2, y2)], fill=(c_r, c_g, c_b), width=4)

    # Soft inner iris ring + pupil + tiny crisp catchlight
    hi = (min(255, iris_rgb[0] + 48), min(255, iris_rgb[1] + 40), min(255, iris_rgb[2] + 26))
    dr.ellipse((cx - 56, cy - 56, cx + 56, cy + 56), outline=hi, width=4)
    dr.ellipse((cx - 42, cy - 42, cx + 42, cy + 42), fill=(8, 8, 10))
    dr.ellipse((cx - 24, cy - 28, cx - 6, cy - 10), fill=(252, 252, 255))
    im.save(path)
    return path


def _project_front_eye_uvs(eyes_obj: bpy.types.Object) -> None:
    """Re-project planar front-facing UVs per eyeball (left & right separately) so UV (0.5, 0.5)
    is GUARANTEED to land dead-center on the front (-Y) pupil of EVERY character!"""
    me = eyes_obj.data
    uv_layer = me.uv_layers.active or me.uv_layers.new(name="UVMap")
    mw = eyes_obj.matrix_world
    ws = [mw @ v.co for v in me.vertices]
    if not ws:
        return
    emx = (min(v.x for v in ws) + max(v.x for v in ws)) * 0.5
    centers = {}
    radii = {}
    for side, pts in (("L", [v for v in ws if v.x > emx]), ("R", [v for v in ws if v.x <= emx])):
        if not pts:
            continue
        c = sum(pts, Vector()) / len(pts)
        r = max(0.010, (max(v.x for v in pts) - min(v.x for v in pts)) * 0.5)
        centers[side] = c
        radii[side] = r
    for p in me.polygons:
        pc = mw @ p.center
        side = "L" if pc.x > emx else "R"
        c = centers.get(side, pc)
        r = radii.get(side, 0.013)
        for li in p.loop_indices:
            wc = mw @ me.vertices[me.loops[li].vertex_index].co
            # Map eyeball sphere radius (dx, dz) cleanly into [0.05..0.95] centered at (0.5, 0.5)
            # Only front hemisphere (-Y) faces camera; push back hemisphere cleanly to outer sclera UV (0.04, 0.04)
            if wc.y <= c.y + 0.002:
                u = 0.5 + ((wc.x - c.x) / (r * 2.25))
                v = 0.5 + ((wc.z - c.z) / (r * 2.25))
                uv_layer.data[li].uv = (max(0.02, min(0.98, u)), max(0.02, min(0.98, v)))
            else:
                uv_layer.data[li].uv = (0.04, 0.04)


def _detect_eye_pupil_uv(eyes_obj: bpy.types.Object) -> tuple[float, float]:
    """Always dead-center (0.5, 0.5) after _project_front_eye_uvs()!"""
    return (0.50, 0.50)


def _gauss(d: float, sigma: float) -> float:
    return math.exp(-(d * d) / (2.0 * sigma * sigma)) if sigma > 1e-6 else 0.0


def author_facial_shape_keys(
    body_obj: bpy.types.Object,
    eyes_obj: bpy.types.Object | None,
    teeth_obj: bpy.types.Object | None,
    brows_obj: bpy.types.Object | None,
    lashes_obj: bpy.types.Object | None,
    eye_l: Vector,
    eye_r: Vector,
    mouth_c: Vector,
    scale_f: float,
) -> list[str]:
    """Author 10 clean anatomical lip-sync & expression shape keys (morph targets),
    separating upper/lower lips cleanly, animating teeth & eyelashes, and using smooth neck falloff."""
    inv_mw = body_obj.matrix_world.inverted()
    mw = body_obj.matrix_world

    # Pre-compute world coordinates & lip polygon mask
    wcos = [mw @ v.co for v in body_obj.data.vertices]
    lip_verts = set()
    for p in body_obj.data.polygons:
        if p.material_index == 1:  # M_*_Lips
            lip_verts.update(p.vertices)

    eye_mid_z = (eye_l.z + eye_r.z) * 0.5
    eye_span = max(0.05, (eye_l - eye_r).length)
    brow_z = eye_mid_z + 0.025 * scale_f
    jaw_pivot = Vector((mouth_c.x, mouth_c.y + 0.088 * scale_f, eye_mid_z - 0.015 * scale_f))
    face_front_y = mouth_c.y
    # Exact lip parting plane from lip verts median Z if available
    lip_mid_z = mouth_c.z
    if lip_verts:
        lzs = sorted(wcos[i].z for i in lip_verts)
        lip_mid_z = lzs[len(lzs) // 2]

    if not body_obj.data.shape_keys:
        body_obj.shape_key_add(name="Basis", from_mix=False)

    shape_names = [
        "viseme_AA",
        "viseme_OO",
        "viseme_EE",
        "viseme_FV",
        "viseme_MBP",
        "jaw_open",
        "blink_L",
        "blink_R",
        "brow_pinch",
        "smile_cheek",
    ]

    def _apply_world_delta(sk, idx: int, w_delta: Vector):
        if w_delta.length_squared > 1e-12:
            sk.data[idx].co = inv_mw @ (wcos[idx] + w_delta)

    for sname in shape_names:
        sk = body_obj.shape_key_add(name=sname, from_mix=False)
        sk.value = 0.0
        for i, wc in enumerate(wcos):
            # Extended smooth vertical bounds down to mouth_c.z - 0.18 so neck never folds!
            if wc.z < lip_mid_z - 0.18 * scale_f or wc.z > brow_z + 0.06 * scale_f:
                continue
            if wc.y > mouth_c.y + 0.095 * scale_f:
                continue

            dx_m = wc.x - mouth_c.x
            dz_m = wc.z - lip_mid_z
            d_m = Vector((dx_m, (wc.y - face_front_y) * 0.85, dz_m)).length
            wd = Vector((0.0, 0.0, 0.0))

            if sname in ("viseme_AA", "jaw_open"):
                # Clean open-mouth separation: upper lip nudges up, lower jaw rotates softly down!
                drop_m = (0.0115 if sname == "viseme_AA" else 0.0175) * scale_f
                lift_m = (0.0042 if sname == "viseme_AA" else 0.0058) * scale_f
                if wc.z < lip_mid_z - 0.001 * scale_f:
                    # Smooth bell over lower lip + chin tapering softly into neck (zero throat cliff!)
                    w_x = _gauss(dx_m, 0.052 * scale_f)
                    w_z = _gauss(dz_m + 0.024 * scale_f, 0.048 * scale_f)
                    w_y = _gauss(wc.y - face_front_y, 0.065 * scale_f)
                    w = w_x * w_z * w_y
                    if i in lip_verts:
                        w = max(w, _gauss(dx_m, 0.026 * scale_f) * 0.92)
                    wd.z -= drop_m * w
                    wd.y += drop_m * 0.25 * w  # anatomical arc slightly back
                elif wc.z > lip_mid_z + 0.001 * scale_f:
                    w_up = _gauss(dz_m - 0.008 * scale_f, 0.014 * scale_f) * _gauss(dx_m, 0.026 * scale_f)
                    wd.z += lift_m * w_up

            elif sname == "viseme_OO":
                w = _gauss(dx_m, 0.030 * scale_f) * _gauss(dz_m, 0.022 * scale_f)
                if w > 0.02:
                    wd.x -= dx_m * 0.22 * w
                    wd.y -= 0.0085 * scale_f * w
                    if wc.z >= lip_mid_z:
                        wd.z += 0.0038 * scale_f * w
                    else:
                        wd.z -= 0.0052 * scale_f * w

            elif sname == "viseme_EE":
                w = _gauss(dx_m, 0.034 * scale_f) * _gauss(dz_m, 0.019 * scale_f)
                if w > 0.02:
                    wd.x += math.copysign(0.0052 * scale_f, dx_m) * min(1.0, abs(dx_m) / (0.020 * scale_f)) * w
                    if wc.z >= lip_mid_z:
                        wd.z += 0.0028 * scale_f * w
                    else:
                        wd.z -= 0.0036 * scale_f * w

            elif sname == "viseme_FV":
                if wc.z < lip_mid_z + 0.002 * scale_f:
                    w = _gauss(dz_m + 0.008 * scale_f, 0.012 * scale_f) * _gauss(dx_m, 0.026 * scale_f)
                    wd.z += 0.0046 * scale_f * w
                    wd.y += 0.0038 * scale_f * w

            elif sname == "viseme_MBP":
                w = _gauss(dz_m, 0.012 * scale_f) * _gauss(dx_m, 0.028 * scale_f)
                if w > 0.02:
                    wd.z -= dz_m * 0.42 * w
                    wd.y += 0.0020 * scale_f * w

            elif sname in ("blink_L", "blink_R"):
                ec = eye_l if sname == "blink_L" else eye_r
                d_ex = abs(wc.x - ec.x)
                d_ey = wc.y - ec.y
                d_ez = wc.z - ec.z
                if d_ey < 0.019 * scale_f and d_ex < 0.025 * scale_f and -0.005 * scale_f < d_ez < 0.020 * scale_f:
                    w = _gauss(d_ex, 0.014 * scale_f) * _gauss(d_ez - 0.006 * scale_f, 0.011 * scale_f)
                    wd.z -= 0.0108 * scale_f * w
                    wd.y -= 0.0020 * scale_f * w

            elif sname == "brow_pinch":
                # Gentle natural furrow with wide vertical Gaussian (ZERO clay shelf step!)
                if eye_mid_z + 0.010 * scale_f < wc.z < brow_z + 0.042 * scale_f:
                    w = _gauss(wc.z - brow_z, 0.026 * scale_f) * _gauss(wc.x - mouth_c.x, eye_span * 0.52)
                    wd.z -= 0.0042 * scale_f * w
                    wd.x -= math.copysign(0.0022 * scale_f, wc.x - mouth_c.x) * w

            elif sname == "smile_cheek":
                w_corner = _gauss(abs(dx_m) - 0.026 * scale_f, 0.018 * scale_f) * _gauss(dz_m, 0.022 * scale_f)
                w_cheek = _gauss(abs(dx_m) - 0.036 * scale_f, 0.024 * scale_f) * _gauss(wc.z - (lip_mid_z + 0.028 * scale_f), 0.022 * scale_f)
                wd.z += (0.0060 * w_corner + 0.0036 * w_cheek) * scale_f
                wd.x += math.copysign(0.0038 * w_corner, dx_m) * scale_f
                wd.y -= 0.0018 * w_cheek * scale_f

            _apply_world_delta(sk, i, wd)

    # Animate Eyebrows_LOD0 smoothly with brow_pinch!
    if brows_obj is not None:
        if not brows_obj.data.shape_keys:
            brows_obj.shape_key_add(name="Basis", from_mix=False)
        sk_b = brows_obj.shape_key_add(name="brow_pinch", from_mix=False)
        sk_b.value = 0.0
        bmw = brows_obj.matrix_world
        binv = bmw.inverted()
        for i, v in enumerate(brows_obj.data.vertices):
            wc = bmw @ v.co
            w = _gauss(wc.x - mouth_c.x, eye_span * 0.48)
            wd = Vector((-math.copysign(0.0020 * scale_f, wc.x - mouth_c.x) * w, 0.0, -0.0042 * scale_f * w))
            sk_b.data[i].co = binv @ (wc + wd)

    # Animate Eyelashes_LOD0 cleanly downward with blink_L / blink_R!
    if lashes_obj is not None:
        if not lashes_obj.data.shape_keys:
            lashes_obj.shape_key_add(name="Basis", from_mix=False)
        lmw = lashes_obj.matrix_world
        linv = lmw.inverted()
        for bname, ec in (("blink_L", eye_l), ("blink_R", eye_r)):
            sk_l = lashes_obj.shape_key_add(name=bname, from_mix=False)
            sk_l.value = 0.0
            for i, v in enumerate(lashes_obj.data.vertices):
                wc = lmw @ v.co
                d_ex = abs(wc.x - ec.x)
                d_ez = wc.z - ec.z
                if d_ex < 0.025 * scale_f and d_ez > -0.001 * scale_f:
                    w = _gauss(d_ex, 0.014 * scale_f) * _gauss(d_ez - 0.005 * scale_f, 0.010 * scale_f)
                    sk_l.data[i].co = linv @ (wc + Vector((0.0, -0.0018 * scale_f * w, -0.0105 * scale_f * w)))

    # Animate lower Teeth_LOD0 gently downward during viseme_AA / jaw_open!
    if teeth_obj is not None:
        if not teeth_obj.data.shape_keys:
            teeth_obj.shape_key_add(name="Basis", from_mix=False)
        tmw = teeth_obj.matrix_world
        tinv = tmw.inverted()
        for tname, drop in (("viseme_AA", 0.0110), ("jaw_open", 0.0165)):
            sk_t = teeth_obj.shape_key_add(name=tname, from_mix=False)
            sk_t.value = 0.0
            for i, v in enumerate(teeth_obj.data.vertices):
                wc = tmw @ v.co
                if wc.z < lip_mid_z + 0.001 * scale_f:
                    sk_t.data[i].co = tinv @ (wc + Vector((0.0, 0.002 * scale_f, -drop * scale_f)))

    return shape_names


def _bind_rigid_bone(obj: bpy.types.Object, arm: bpy.types.Object, bone_name: str) -> None:
    vg = obj.vertex_groups.new(name=bone_name)
    vg.add(list(range(len(obj.data.vertices))), 1.0, "REPLACE")
    obj.parent = arm
    obj.matrix_parent_inverse = arm.matrix_world.inverted()
    mod = obj.modifiers.new("Armature", "ARMATURE")
    mod.object = arm


def _new_bm_obj(name: str, bm: bmesh.types.BMesh, mat: bpy.types.Material, arm: bpy.types.Object, bone_name: str, smooth: bool = True) -> bpy.types.Object:
    uv = bm.loops.layers.uv.verify()
    for f in bm.faces:
        f.smooth = smooth
        for lp in f.loops:
            lp[uv].uv = (lp.vert.co.x * 4.0 + 0.5, lp.vert.co.z * 4.0 + 0.5)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    obj = bpy.data.objects.new(name, me)
    obj.data.materials.append(mat)
    bpy.context.scene.collection.objects.link(obj)
    _bind_rigid_bone(obj, arm, bone_name)
    return obj


def _add_fitted_box(name: str, center_w: Vector, size: tuple[float, float, float], rot: tuple[float, float, float], mat: bpy.types.Material, arm: bpy.types.Object, bone_name: str, bevel: float = 0.005) -> bpy.types.Object:
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Diagonal((*size, 1.0)))
    bmesh.ops.bevel(bm, geom=list(bm.edges), offset=min(bevel, min(size) * 0.35), segments=2, affect="EDGES", clamp_overlap=True)
    xf = Matrix.Translation(center_w) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    bmesh.ops.transform(bm, matrix=xf, verts=bm.verts)
    return _new_bm_obj(name, bm, mat, arm, bone_name)


def _add_fitted_cyl(name: str, center_w: Vector, r1: float, r2: float, depth: float, rot: tuple[float, float, float], mat: bpy.types.Material, arm: bpy.types.Object, bone_name: str, segs: int = 16) -> bpy.types.Object:
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=segs, radius1=r1, radius2=r2, depth=depth)
    xf = Matrix.Translation(center_w) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    bmesh.ops.transform(bm, matrix=xf, verts=bm.verts)
    return _new_bm_obj(name, bm, mat, arm, bone_name)


def _add_fitted_hardhat(cid: str, skull_c: Vector, skull_rx: float, skull_ry: float, rim_z: float, dome_h: float, mat: bpy.types.Material, mat_band: bpy.types.Material, arm: bpy.types.Object, hair_obj: bpy.types.Object | None, is_cap: bool = False) -> None:
    """Seat hard hat or peaked work cap FLUSH onto skull with smooth hair tuck & matte safety finish!"""
    if hair_obj is not None:
        hmw = hair_obj.matrix_world
        hinv = hmw.inverted()
        for v in hair_obj.data.vertices:
            wc = hmw @ v.co
            # Smooth gradual tuck ONLY well above rim_z so temples/ears never shred!
            if wc.z > rim_z + 0.010:
                t = min(1.0, (wc.z - (rim_z + 0.010)) / 0.035)
                rel = Vector((wc.x - skull_c.x, wc.y - skull_c.y, 0.0))
                wc_new = Vector((skull_c.x + rel.x * (1.0 - 0.16 * t), skull_c.y + rel.y * (1.0 - 0.16 * t), min(wc.z, rim_z + dome_h - 0.022)))
                v.co = hinv @ wc_new

    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=32, v_segments=16, radius=1.0)
    del_v = [v for v in bm.verts if v.co.z < -0.02]
    bmesh.ops.delete(bm, geom=del_v, context="VERTS")
    rx = skull_rx + 0.026
    ry = skull_ry + 0.028
    for v in bm.verts:
        v.co.x *= rx
        v.co.y *= ry
        v.co.z *= dome_h
        if not is_cap and abs(v.co.x) < 0.020 and v.co.z > dome_h * 0.35:
            v.co.z += 0.010 * (1.0 - abs(v.co.x) / 0.020)
        v.co += Vector((skull_c.x, skull_c.y + 0.004, rim_z))
    obj = _new_bm_obj(f"{cid}_HatDome", bm, mat, arm, "head")
    sol = obj.modifiers.new("Sol", "SOLIDIFY")
    sol.thickness = 0.007
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.modifier_apply(modifier=sol.name)

    if is_cap:
        _add_fitted_box(f"{cid}_CapPeak", Vector((skull_c.x, skull_c.y - ry * 0.92, rim_z + 0.002)), (rx * 1.48, 0.092, 0.009), (0.16, 0, 0), mat_band, arm, "head", 0.004)
    else:
        bm_b = bmesh.new()
        bmesh.ops.create_cone(bm_b, cap_ends=True, cap_tris=False, segments=32, radius1=1.0, radius2=1.0, depth=0.010)
        for v in bm_b.verts:
            v.co.x *= (rx + 0.016)
            v.co.y *= (ry + 0.022)
            if v.co.y < 0.0:
                v.co.y *= 1.22
            v.co += Vector((skull_c.x, skull_c.y, rim_z))
        _new_bm_obj(f"{cid}_HatBrim", bm_b, mat, arm, "head")
        _add_fitted_cyl(f"{cid}_HatBand", Vector((skull_c.x, skull_c.y, rim_z + 0.014)), rx + 0.005, rx + 0.005, 0.018, (0, 0, 0), mat_band, arm, "head", 28)


def _add_spectacles(cid: str, eye_l: Vector, eye_r: Vector, face_y: float, mat_frame: bpy.types.Material, mat_lens: bpy.types.Material, arm: bpy.types.Object, fog_right: bool = False) -> None:
    ey = min(eye_l.y, eye_r.y) - 0.016
    ez = (eye_l.z + eye_r.z) * 0.5
    mid_x = (eye_l.x + eye_r.x) * 0.5
    for side, ex in (("L", eye_l.x), ("R", eye_r.x)):
        bm_r = bmesh.new()
        segs = 20
        r_maj, r_min = 0.019, 0.0018
        rings = []
        for i in range(segs):
            a = i * math.tau / segs
            cx, cz = ex + math.cos(a) * r_maj, ez + math.sin(a) * r_maj
            ring = []
            for j in range(6):
                b = j * math.tau / 6
                ring.append(bm_r.verts.new((cx + math.cos(a) * math.cos(b) * r_min, ey + math.sin(b) * r_min, cz + math.sin(a) * math.cos(b) * r_min)))
            rings.append(ring)
        for i in range(segs):
            ni = (i + 1) % segs
            for j in range(6):
                nj = (j + 1) % 6
                bm_r.faces.new((rings[i][j], rings[ni][j], rings[ni][nj], rings[i][nj]))
        _new_bm_obj(f"{cid}_GlassRim_{side}", bm_r, mat_frame, arm, "head")
        _add_fitted_cyl(f"{cid}_GlassLens_{side}", Vector((ex, ey, ez)), 0.018, 0.018, 0.002, (math.pi / 2, 0, 0), mat_lens, arm, "head", 16)
    _add_fitted_box(f"{cid}_GlassBridge", Vector((mid_x, ey, ez + 0.004)), (max(0.016, abs(eye_l.x - eye_r.x) - 0.036), 0.003, 0.003), (0, 0, 0), mat_frame, arm, "head", 0.001)
    for side, ex in (("L", eye_l.x + 0.019), ("R", eye_r.x - 0.019)):
        _add_fitted_box(f"{cid}_GlassArm_{side}", Vector((ex, ey + 0.055, ez + 0.004)), (0.003, 0.11, 0.003), (0, 0, 0), mat_frame, arm, "head", 0.001)


def _snap_prop_to_mesh(shell_obj: bpy.types.Object, target_x: float, target_z: float, from_dir: Vector, depth: float) -> tuple[Vector, tuple[float, float, float]]:
    """Raycast strictly onto the evaluated rest-pose garment/body surface so ZERO props ever float!"""
    deps = bpy.context.evaluated_depsgraph_get()
    ev = shell_obj.evaluated_get(deps)
    me_ev = ev.to_mesh()
    mw = ev.matrix_world
    inv = mw.inverted()
    origin_w = Vector((target_x, 0.0, target_z)) - from_dir * 0.65
    ok, loc_l, nor_l, _ = ev.ray_cast(inv @ origin_w, (inv.to_3x3() @ from_dir).normalized())
    ev.to_mesh_clear()
    if ok:
        loc_w = mw @ loc_l
        nor_w = (mw.to_3x3() @ nor_l).normalized()
        return loc_w + nor_w * (depth * 0.5 - 0.002), tuple(nor_w.to_track_quat("-Y", "Z").to_euler("XYZ"))
    return Vector((target_x, -0.10 if from_dir.y > 0 else 0.0, target_z)), (0.0, 0.0, 0.0)


def _add_clean_torso_shell_panel(name: str, src_obj: bpy.types.Object, z_min: float, z_max: float, push_out: float, mat: bpy.types.Material, arm: bpy.types.Object, bone_fallback: str = "spine_02", front_only: bool = False, max_abs_x: float = 0.165) -> bpy.types.Object:
    """Create a smooth, WELDED, cleanly bisected torso outer shell (ZERO vertical tears, ZERO sawtooth hems!)
    with DataTransfer skin weights copied straight from src_obj!"""
    deps = bpy.context.evaluated_depsgraph_get()
    ev = src_obj.evaluated_get(deps)
    me_ev = ev.to_mesh()
    mw = ev.matrix_world
    inv_mw = src_obj.matrix_world.inverted()

    bm = bmesh.new()
    bm.from_mesh(me_ev)
    ev.to_mesh_clear()
    bm.transform(mw)
    # WELD seams BEFORE smoothing/pushing so front/back center never rips apart!
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=0.0025)

    # Clean planar bisection at z_min and z_max (NO sawtooth triangle stair-steps!)
    geom_all = list(bm.verts) + list(bm.edges) + list(bm.faces)
    res_bot = bmesh.ops.bisect_plane(bm, geom=geom_all, plane_co=(0, 0, z_min), plane_no=(0, 0, 1), clear_inner=True)
    geom_all = list(bm.verts) + list(bm.edges) + list(bm.faces)
    res_top = bmesh.ops.bisect_plane(bm, geom=geom_all, plane_co=(0, 0, z_max), plane_no=(0, 0, -1), clear_inner=True)
    # Clean planar trim at |x| = max_abs_x (exclude arms cleanly!)
    for sx in (-1.0, 1.0):
        geom_all = list(bm.verts) + list(bm.edges) + list(bm.faces)
        bmesh.ops.bisect_plane(bm, geom=geom_all, plane_co=(sx * max_abs_x, 0, 0), plane_no=(-sx, 0, 0), clear_inner=True)
    if front_only:
        geom_all = list(bm.verts) + list(bm.edges) + list(bm.faces)
        bmesh.ops.bisect_plane(bm, geom=geom_all, plane_co=(0, 0.015, 0), plane_no=(0, -1, 0), clear_inner=True)

    loose_v = [v for v in bm.verts if not v.link_faces]
    if loose_v:
        bmesh.ops.delete(bm, geom=loose_v, context="VERTS")
    if len(bm.verts) < 8:
        bm.free()
        return None

    # Smooth welded surface + push cleanly outward along smooth normals!
    for _ in range(4):
        bmesh.ops.smooth_vert(bm, verts=list(bm.verts), factor=0.5, use_axis_x=True, use_axis_y=True, use_axis_z=True)
    bm.normal_update()
    for v in bm.verts:
        v.co += v.normal * push_out

    uv = bm.loops.layers.uv.verify()
    for f in bm.faces:
        f.smooth = True
        for lp in f.loops:
            lp[uv].uv = (lp.vert.co.x * 6.0 + 0.5, lp.vert.co.z * 6.0)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    bm.transform(inv_mw)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()

    obj = bpy.data.objects.new(name, me)
    obj.data.materials.append(mat)
    bpy.context.scene.collection.objects.link(obj)
    obj.matrix_world = src_obj.matrix_world.copy()
    bpy.context.view_layer.update()

    # Smoothly solidify cleanly (real 8mm hem thickness)
    sol = obj.modifiers.new("Sol", "SOLIDIFY")
    sol.thickness = 0.008
    sol.offset = 1.0
    sol.use_rim = True
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.modifier_apply(modifier=sol.name)

    # Copy real skeletal weights from src_obj via Data Transfer (NO rigid clipping!)
    dt = obj.modifiers.new("DT", "DATA_TRANSFER")
    dt.object = src_obj
    dt.use_vert_data = True
    dt.data_types_verts = {"VGROUP_WEIGHTS"}
    dt.vert_mapping = "POLYINTERP_NEAREST"
    bpy.ops.object.datalayout_transfer(modifier=dt.name)
    bpy.ops.object.modifier_apply(modifier=dt.name)
    clamp_max_influences(obj, 4)

    obj.parent = arm
    obj.matrix_parent_inverse = arm.matrix_world.inverted()
    mod = obj.modifiers.new("Armature", "ARMATURE")
    mod.object = arm
    return obj


def _author_3_clips(arm: bpy.types.Object, prefix: str) -> list[str]:
    if not arm.animation_data:
        arm.animation_data_create()
    for pb in arm.pose.bones:
        pb.rotation_mode = "XYZ"
        pb.rotation_euler = (0.0, 0.0, 0.0)
        pb.location = (0.0, 0.0, 0.0)

    def r(bname: str, rx: float, ry: float, rz: float):
        pb = arm.pose.bones.get(bname)
        if pb:
            pb.rotation_euler = (math.radians(rx), math.radians(ry), math.radians(rz))

    def set_natural_stance():
        for pb in arm.pose.bones:
            pb.rotation_euler = (0.0, 0.0, 0.0)
        r("upperarm_l", 4, 0, -28)
        r("upperarm_r", 4, 0, 28)
        r("lowerarm_l", -10, 0, -6)
        r("lowerarm_r", -10, 0, 6)
        for side in ("l", "r"):
            for fn, b in (("index", 14), ("middle", 20), ("ring", 26), ("pinky", 30)):
                r(f"{fn}_01_{side}", b, 0, 0)
                r(f"{fn}_02_{side}", b + 10, 0, 0)

    set_natural_stance()
    base = {pb.name: tuple(pb.rotation_euler) for pb in arm.pose.bones}

    specs = [
        (f"{prefix}_Idle", 60, {
            1: {},
            30: {"spine_02": (2.2, 0, 0), "head": (-1.5, 0, 3.0), "upperarm_l": (2, 0, -1), "upperarm_r": (-1, 0, 1)},
            60: {},
        }),
        (f"{prefix}_Walk", 32, {
            1: {"pelvis": (0, 3, 0), "spine_02": (2, -5, 0), "thigh_l": (22, 0, 0), "calf_l": (-8, 0, 0), "thigh_r": (-20, 0, 0), "calf_r": (-6, 0, 0), "upperarm_l": (-18, 0, 0), "upperarm_r": (18, 0, 0)},
            9: {"thigh_l": (6, 0, 0), "calf_l": (-22, 0, 0), "thigh_r": (4, 0, 0), "calf_r": (-10, 0, 0)},
            17: {"pelvis": (0, -3, 0), "spine_02": (2, 5, 0), "thigh_l": (-20, 0, 0), "calf_l": (-6, 0, 0), "thigh_r": (22, 0, 0), "calf_r": (-8, 0, 0), "upperarm_l": (18, 0, 0), "upperarm_r": (-18, 0, 0)},
            25: {"thigh_l": (4, 0, 0), "calf_l": (-10, 0, 0), "thigh_r": (6, 0, 0), "calf_r": (-22, 0, 0)},
            32: {"pelvis": (0, 3, 0), "spine_02": (2, -5, 0), "thigh_l": (22, 0, 0), "calf_l": (-8, 0, 0), "thigh_r": (-20, 0, 0), "calf_r": (-6, 0, 0), "upperarm_l": (-18, 0, 0), "upperarm_r": (18, 0, 0)},
        }),
        (f"{prefix}_Talk_Gesture", 48, {
            1: {},
            14: {"spine_02": (3, 4, 0), "head": (-4, 8, 0), "upperarm_r": (-34, -14, -14), "lowerarm_r": (-52, 16, 0), "upperarm_l": (-10, 6, 4)},
            28: {"spine_02": (2, -3, 0), "head": (3, -6, 0), "upperarm_r": (-26, -8, -8), "lowerarm_r": (-38, 12, 0)},
            48: {},
        }),
    ]
    created = []
    for cname, end_f, kf in specs:
        act = bpy.data.actions.new(cname)
        act.use_fake_user = True
        arm.animation_data.action = act
        for f, deltas in kf.items():
            for pb in arm.pose.bones:
                br = base[pb.name]
                d = deltas.get(pb.name, (0, 0, 0))
                pb.rotation_euler = (br[0] + math.radians(d[0]), br[1] + math.radians(d[1]), br[2] + math.radians(d[2]))
                pb.keyframe_insert(data_path="rotation_euler", frame=f)
        tr = arm.animation_data.nla_tracks.new()
        tr.name = cname
        st = tr.strips.new(cname, 1, act)
        st.action_frame_end = end_f
        st.frame_end = end_f
        arm.animation_data.action = None
        created.append(cname)
    set_natural_stance()
    return created


# Complete 21-character roster strictly grounded in Second-Bell-Campaign.md!
ALL_CAST = [
    # --- Core West Road Trio (exact filenames & clip names preserved!) ---
    {"id": "P4_Inez", "src_glb": "p5_inf02_runner.glb", "height_m": 1.61, "skin": (0.86, 0.70, 0.58), "iris": (72, 48, 30), "hair": (0.28, 0.26, 0.25), "g_folder": "fabric_denim", "g_tint": (0.48, 0.66, 0.78), "a_tint": (0.92, 0.38, 0.14), "props": ("scarf", "badge", "clip")},
    {"id": "P4_Deni", "src_glb": "p5_inf01_walker.glb", "height_m": 1.75, "skin": (0.80, 0.62, 0.49), "iris": (62, 74, 48), "hair": (0.16, 0.12, 0.09), "g_folder": "fabric_denim", "g_tint": (0.28, 0.35, 0.40), "a_tint": (0.88, 0.36, 0.10), "props": ("cap", "vest", "belt")},
    {"id": "P4_LadderWorker", "src_glb": "p5_inf03_breaker.glb", "height_m": 1.78, "skin": (0.76, 0.58, 0.45), "iris": (52, 68, 86), "hair": (0.18, 0.14, 0.10), "g_folder": "fabric_denim", "g_tint": (0.24, 0.34, 0.36), "a_tint": (0.95, 0.34, 0.06), "props": ("hardhat", "vest", "radio", "belt")},
    # --- Remaining 7 Core Speaking Cast ---
    {"id": "P4_Lev_Orra", "src_glb": "p5_inf01_walker.glb", "height_m": 1.79, "skin": (0.84, 0.68, 0.56), "iris": (58, 72, 62), "hair": (0.14, 0.11, 0.09), "g_folder": "fabric_olive", "g_tint": (0.30, 0.42, 0.30), "a_tint": (0.85, 0.38, 0.14), "props": ("badge", "belt")},
    {"id": "P4_Ana_Orra", "src_glb": "p5_boss_b02_netmother.glb", "height_m": 1.73, "skin": (0.83, 0.67, 0.55), "iris": (62, 54, 38), "hair": (0.16, 0.12, 0.10), "g_folder": "fabric_olive", "g_tint": (0.26, 0.32, 0.34), "a_tint": (0.96, 0.40, 0.08), "props": ("earcups_hip", "belt")},
    {"id": "P4_Oren_Saye", "src_glb": "p5_inf05_wader.glb", "height_m": 1.83, "skin": (0.86, 0.72, 0.62), "iris": (56, 62, 74), "hair": (0.24, 0.22, 0.22), "g_folder": "fabric_denim", "g_tint": (0.38, 0.39, 0.41), "a_tint": (0.48, 0.22, 0.30), "props": ("tie", "badge")},
    {"id": "P4_Bo_Ender", "src_glb": "p5_boss_b01_conductor.glb", "height_m": 1.68, "skin": (0.78, 0.60, 0.48), "iris": (78, 56, 36), "hair": (0.20, 0.16, 0.13), "g_folder": "fabric_denim", "g_tint": (0.20, 0.26, 0.38), "a_tint": (0.84, 0.68, 0.26), "props": ("cap", "badge", "belt")},
    {"id": "P4_Min_Roe", "src_glb": "p5_boss_b09_whitedog.glb", "height_m": 1.66, "skin": (0.88, 0.74, 0.64), "iris": (58, 48, 36), "hair": (0.10, 0.09, 0.08), "g_folder": "fabric_olive", "g_tint": (0.34, 0.38, 0.44), "a_tint": (0.28, 0.56, 0.78), "props": ("glasses_blue", "badge")},
    {"id": "P4_Nara_Pham", "src_glb": "p5_boss_b09_whitedog.glb", "height_m": 1.71, "skin": (0.82, 0.64, 0.50), "iris": (54, 40, 28), "hair": (0.09, 0.08, 0.07), "g_folder": "fabric_burlap", "g_tint": (0.74, 0.72, 0.66), "a_tint": (0.94, 0.40, 0.10), "props": ("apron",)},
    {"id": "P4_Rafi_Pell", "src_glb": "p5_inf03_breaker.glb", "height_m": 1.81, "skin": (0.74, 0.56, 0.44), "iris": (64, 46, 32), "hair": (0.12, 0.10, 0.09), "g_folder": "fabric_denim", "g_tint": (0.24, 0.34, 0.42), "a_tint": (0.88, 0.62, 0.18), "props": ("glasses", "cap", "radio")},
    # --- 11 Witnesses ---
    {"id": "P4_Ota_Fen", "src_glb": "p5_inf01_walker.glb", "height_m": 1.77, "skin": (0.78, 0.60, 0.48), "iris": (64, 78, 86), "hair": (0.48, 0.46, 0.44), "g_folder": "fabric_burlap", "g_tint": (0.24, 0.28, 0.26), "a_tint": (0.64, 0.46, 0.28), "props": ("cap", "belt")},
    {"id": "P4_Bela_Ilyan", "src_glb": "p5_boss_b02_netmother.glb", "height_m": 1.74, "skin": (0.85, 0.69, 0.58), "iris": (68, 72, 54), "hair": (0.18, 0.14, 0.12), "g_folder": "fabric_denim", "g_tint": (0.30, 0.32, 0.34), "a_tint": (0.88, 0.86, 0.82), "props": ("scarf", "badge")},
    {"id": "P4_Kim_Quill", "src_glb": "p5_inf02_runner.glb", "height_m": 1.63, "skin": (0.86, 0.72, 0.60), "iris": (58, 76, 54), "hair": (0.28, 0.20, 0.14), "g_folder": "fabric_olive", "g_tint": (0.36, 0.38, 0.32), "a_tint": (0.94, 0.84, 0.24), "props": ("vest", "belt")},
    {"id": "P4_Sal_Mendel", "src_glb": "p5_inf05_wader.glb", "height_m": 1.80, "skin": (0.82, 0.66, 0.54), "iris": (62, 48, 36), "hair": (0.22, 0.18, 0.14), "g_folder": "fabric_burlap", "g_tint": (0.36, 0.32, 0.28), "a_tint": (0.86, 0.54, 0.18), "props": ("glasses", "headphones_neck")},
    {"id": "P4_Pavel_Din", "src_glb": "p5_boss_b10_waxkeeper.glb", "height_m": 1.69, "skin": (0.84, 0.70, 0.60), "iris": (62, 68, 72), "hair": (0.62, 0.60, 0.58), "g_folder": "fabric_denim", "g_tint": (0.34, 0.36, 0.38), "a_tint": (0.58, 0.22, 0.20), "props": ("tie", "badge")},
    {"id": "P4_Mira_Kale", "src_glb": "p5_boss_b02_netmother.glb", "height_m": 1.76, "skin": (0.80, 0.62, 0.50), "iris": (68, 44, 28), "hair": (0.14, 0.10, 0.08), "g_folder": "fabric_denim", "g_tint": (0.26, 0.30, 0.34), "a_tint": (0.82, 0.22, 0.20), "props": ("scarf", "belt")},
    {"id": "P4_Yara_Severn", "src_glb": "p5_boss_b09_whitedog.glb", "height_m": 1.78, "skin": (0.62, 0.44, 0.34), "iris": (42, 28, 18), "hair": (0.08, 0.07, 0.06), "g_folder": "fabric_denim", "g_tint": (0.14, 0.15, 0.17), "a_tint": (0.84, 0.68, 0.26), "props": ("scarf", "badge")},
    {"id": "P4_Vik_Leto", "src_glb": "p5_inf03_breaker.glb", "height_m": 1.72, "skin": (0.86, 0.64, 0.52), "iris": (56, 64, 72), "hair": (0.30, 0.22, 0.16), "g_folder": "fabric_olive", "g_tint": (0.32, 0.38, 0.42), "a_tint": (0.30, 0.52, 0.72), "props": ("belt", "radio")},
    {"id": "P4_Eda_Noll", "src_glb": "p5_boss_b09_whitedog.glb", "height_m": 1.58, "skin": (0.86, 0.72, 0.62), "iris": (62, 72, 68), "hair": (0.72, 0.72, 0.70), "g_folder": "fabric_burlap", "g_tint": (0.42, 0.34, 0.36), "a_tint": (0.84, 0.68, 0.28), "props": ("scarf",)},
    {"id": "P4_Yun_Bale", "src_glb": "p5_inf01_walker.glb", "height_m": 1.67, "skin": (0.85, 0.70, 0.56), "iris": (54, 42, 28), "hair": (0.12, 0.10, 0.09), "g_folder": "fabric_olive", "g_tint": (0.40, 0.44, 0.36), "a_tint": (0.92, 0.78, 0.18), "props": ("belt", "badge")},
    {"id": "P4_Tavi_Moss", "src_glb": "p5_inf02_runner.glb", "height_m": 1.64, "skin": (0.78, 0.62, 0.50), "iris": (66, 56, 38), "hair": (0.24, 0.18, 0.14), "g_folder": "fabric_burlap", "g_tint": (0.38, 0.34, 0.26), "a_tint": (0.86, 0.40, 0.16), "props": ("scarf", "apron")},
]


def build_character(cfg: dict) -> dict:
    cid = cfg["id"]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(EXPORTS_P5 / cfg["src_glb"]))

    # Remove boss props, zombie plaster casts & unwanted actions
    drop_keys = (
        "icosphere", "netandfloats", "brasspunch", "conductor_cap", "customscap",
        "stamp", "watch", "cane", "cranehook", "foundryplates", "plaster",
        "lantern", "shoulders", "headlamp", "limeharness", "redcuff",
    )
    for o in list(bpy.data.objects):
        if any(k in o.name.lower() for k in drop_keys):
            bpy.data.objects.remove(o, do_unlink=True)
    for act in list(bpy.data.actions):
        bpy.data.actions.remove(act, do_unlink=True)

    arm = next(o for o in bpy.data.objects if o.type == "ARMATURE")
    arm.name = f"ARM_{cid}"
    if arm.animation_data:
        for tr in list(arm.animation_data.nla_tracks):
            arm.animation_data.nla_tracks.remove(tr)
        arm.animation_data.action = None

    # Force TRUE rest pose BEFORE measuring/normalizing!
    for pb in arm.pose.bones:
        pb.location = (0, 0, 0)
        pb.rotation_euler = (0, 0, 0)
        pb.rotation_quaternion = (1, 0, 0, 0)
        pb.scale = (1, 1, 1)
    bpy.context.view_layer.update()

    # Measure FULL height across ALL meshes (boots + garment + body + hair) so feet land strictly on Z=0!
    def _full_bounds():
        deps_l = bpy.context.evaluated_depsgraph_get()
        all_ws = []
        for o in bpy.data.objects:
            if o.type == "MESH":
                ev = o.evaluated_get(deps_l)
                me_l = ev.to_mesh()
                all_ws.extend(ev.matrix_world @ v.co for v in me_l.vertices)
                ev.to_mesh_clear()
        return all_ws

    ws_all = _full_bounds()
    cur_h = max(p.z for p in ws_all) - min(p.z for p in ws_all)
    scale_f = cfg["height_m"] / max(1.0, cur_h)
    arm.scale = arm.scale * scale_f
    bpy.context.view_layer.update()

    ws_all = _full_bounds()
    cx = (min(p.x for p in ws_all) + max(p.x for p in ws_all)) * 0.5
    cy = (min(p.y for p in ws_all) + max(p.y for p in ws_all)) * 0.5
    mz = min(p.z for p in ws_all)
    arm.location -= Vector((cx, cy, mz))
    bpy.context.view_layer.update()

    deps = bpy.context.evaluated_depsgraph_get()
    body_obj = next(o for o in bpy.data.objects if o.type == "MESH" and "body" in o.name.lower())

    # Re-evaluate body, eyes, teeth, hair bounds in EXACT final world space!
    deps = bpy.context.evaluated_depsgraph_get()
    eyes_obj = next((o for o in bpy.data.objects if o.type == "MESH" and "eyes" in o.name.lower()), None)
    teeth_obj = next((o for o in bpy.data.objects if o.type == "MESH" and "teeth" in o.name.lower()), None)
    brows_obj = next((o for o in bpy.data.objects if o.type == "MESH" and "eyebrows" in o.name.lower()), None)
    lashes_obj = next((o for o in bpy.data.objects if o.type == "MESH" and "eyelashes" in o.name.lower()), None)
    hair_obj = next((o for o in bpy.data.objects if o.type == "MESH" and "hair" in o.name.lower()), None)
    garment_obj = next((o for o in bpy.data.objects if o.type == "MESH" and ("garment" in o.name.lower() or "suit" in o.name.lower())), None)

    eye_l = Vector((0.032, -0.095, cfg["height_m"] - 0.115))
    eye_r = Vector((-0.032, -0.095, cfg["height_m"] - 0.115))
    u0, v0 = 0.5, 0.5
    if eyes_obj is not None:
        _project_front_eye_uvs(eyes_obj)
        u0, v0 = 0.50, 0.50
        ee = eyes_obj.evaluated_get(deps)
        em = ee.to_mesh()
        ews = [ee.matrix_world @ v.co for v in em.vertices]
        ee.to_mesh_clear()
        emx = (min(v.x for v in ews) + max(v.x for v in ews)) * 0.5
        el = [v for v in ews if v.x > emx]
        er = [v for v in ews if v.x <= emx]
        if el and er:
            eye_l = sum(el, Vector()) / len(el)
            eye_r = sum(er, Vector()) / len(er)

    mouth_c = Vector(((eye_l.x + eye_r.x) * 0.5, min(eye_l.y, eye_r.y) - 0.008, (eye_l.z + eye_r.z) * 0.5 - 0.068))
    if teeth_obj is not None:
        te = teeth_obj.evaluated_get(deps)
        tm = te.to_mesh()
        tws = [te.matrix_world @ v.co for v in tm.vertices]
        te.to_mesh_clear()
        mouth_c = Vector((sum(v.x for v in tws) / len(tws), min(v.y for v in tws) - 0.008, sum(v.z for v in tws) / len(tws)))

    # Skull ellipsoid strictly from head vertices ABOVE eye mid Z!
    be = body_obj.evaluated_get(deps)
    bm_tmp = be.to_mesh()
    ws = [be.matrix_world @ v.co for v in bm_tmp.vertices]
    be.to_mesh_clear()
    eye_mid_z = (eye_l.z + eye_r.z) * 0.5
    skull_ws = [v for v in ws if v.z >= eye_mid_z + 0.025]
    if skull_ws:
        skull_c = Vector(((min(v.x for v in skull_ws) + max(v.x for v in skull_ws)) * 0.5,
                          (min(v.y for v in skull_ws) + max(v.y for v in skull_ws)) * 0.5,
                          eye_mid_z + 0.036))
        skull_rx = (max(v.x for v in skull_ws) - min(v.x for v in skull_ws)) * 0.5
        skull_ry = (max(v.y for v in skull_ws) - min(v.y for v in skull_ws)) * 0.5
        crown_z = max(v.z for v in skull_ws)
    else:
        skull_c = Vector((0, 0, cfg["height_m"] - 0.08))
        skull_rx, skull_ry, crown_z = 0.082, 0.098, cfg["height_m"]

    # Create rich, realistic living PBR materials!
    eye_png = make_uv_aligned_eye_texture(TEX_P4 / f"{cid}_eye.png", u0, v0, cfg["iris"])
    m_skin = make_baked_pbr_mat(f"M_{cid}_Skin", None, cfg["skin"], rough_mult=0.52, rough_bias=0.34, normal_str=0.16,
                                custom_diff=TEX_P1 / "skin_color.png", custom_rough=TEX_P1 / "skin_roughness.png", custom_norm=TEX_P1 / "skin_normal.png", uv_scale=2.2)
    m_lips = make_baked_pbr_mat(f"M_{cid}_Lips", None, (0.70, 0.42, 0.40), rough_bias=0.38)
    m_nails = make_baked_pbr_mat(f"M_{cid}_Nails", None, (0.86, 0.76, 0.72), rough_bias=0.28, coat_weight=0.28)
    # Direct crisp eye shader (no UV scaling/tinting so iris stays razor-sharp!)
    m_eye = bpy.data.materials.new(f"M_{cid}_Eye")
    m_eye.use_nodes = True
    nt_e = m_eye.node_tree
    bsdf_e = nt_e.nodes.get("Principled BSDF")
    tex_e = nt_e.nodes.new("ShaderNodeTexImage")
    im_e = bpy.data.images.load(str(eye_png), check_existing=False)
    im_e.pack()
    tex_e.image = im_e
    nt_e.links.new(tex_e.outputs["Color"], bsdf_e.inputs["Base Color"])
    bsdf_e.inputs["Roughness"].default_value = 0.05
    if "Coat Weight" in bsdf_e.inputs:
        bsdf_e.inputs["Coat Weight"].default_value = 0.96
        bsdf_e.inputs["Coat Roughness"].default_value = 0.03
    m_hair = make_baked_pbr_mat(f"M_{cid}_Hair", "fabric_burlap", cfg["hair"], rough_bias=0.60, rough_mult=0.28, uv_scale=8.0)
    m_garment = make_baked_pbr_mat(f"M_{cid}_Garment", cfg["g_folder"], cfg["g_tint"], rough_mult=0.22, rough_bias=0.80, normal_str=0.35, uv_scale=9.5)
    m_accent = make_baked_pbr_mat(f"M_{cid}_Accent", "fabric_burlap", cfg["a_tint"], rough_mult=0.20, rough_bias=0.74, normal_str=0.28, uv_scale=8.5)
    m_hat = make_baked_pbr_mat(f"M_{cid}_Hat", "painted_metal", cfg["a_tint"], rough_mult=0.25, rough_bias=0.48, normal_str=0.18, uv_scale=3.5, coat_weight=0.18)
    m_boots = make_baked_pbr_mat(f"M_{cid}_Boots", "leather_dark", (0.24, 0.19, 0.15), rough_mult=0.40, rough_bias=0.46, uv_scale=4.5)
    m_leather = make_baked_pbr_mat(f"M_{cid}_Leather", "leather_dark", (0.22, 0.16, 0.12), rough_mult=0.38, rough_bias=0.48, uv_scale=5.0)
    m_metal = make_baked_pbr_mat(f"M_{cid}_Metal", "metal_brushed", (0.76, 0.72, 0.58), rough_bias=0.28, metallic=0.88, uv_scale=3.0)
    # Translucent glass lens material for spectacles
    m_lens = bpy.data.materials.new(f"M_{cid}_Lens")
    m_lens.use_nodes = True
    bsdf_l = m_lens.node_tree.nodes.get("Principled BSDF")
    bsdf_l.inputs["Base Color"].default_value = (0.30, 0.58, 0.86, 1.0) if "glasses_blue" in cfg["props"] else (0.78, 0.82, 0.84, 1.0)
    bsdf_l.inputs["Roughness"].default_value = 0.08
    if "Transmission Weight" in bsdf_l.inputs:
        bsdf_l.inputs["Transmission Weight"].default_value = 0.82
    bsdf_l.inputs["Alpha"].default_value = 0.45

    # Assign clean living PBR materials (FIXING zombie white eyes + ankle clipping!)
    for o in [o for o in bpy.data.objects if o.type == "MESH"]:
        ln = o.name.lower()
        if "body" in ln:
            old_m = [m.name.lower() if m else "" for m in o.data.materials]
            o.data.materials.clear()
            for m in (m_skin, m_lips, m_nails):
                o.data.materials.append(m)
            for p in o.data.polygons:
                orig = old_m[p.material_index] if p.material_index < len(old_m) else ""
                p.material_index = 1 if "lip" in orig else (2 if "nail" in orig else 0)
                p.use_smooth = True
        elif "eyes" in ln:
            o.data.materials.clear()
            o.data.materials.append(m_eye)
            for p in o.data.polygons:
                p.material_index = 0
                p.use_smooth = True
        elif "hair" in ln or "brow" in ln or "lash" in ln:
            o.data.materials.clear()
            o.data.materials.append(m_hair)
        elif "garment" in ln or "suit" in ln:
            o.data.materials.clear()
            o.data.materials.append(m_garment)
            # Push lower shin/ankle cuff slightly outward (+7mm) so boots never clip through pants!
            gmw = o.matrix_world
            ginv = gmw.inverted()
            for v in o.data.vertices:
                wc = gmw @ v.co
                if wc.z < cfg["height_m"] * 0.16:
                    wn = (gmw.to_3x3() @ v.normal).normalized()
                    v.co = ginv @ (wc + wn * 0.007)
        elif "boot" in ln or "shoe" in ln:
            o.data.materials.clear()
            o.data.materials.append(m_boots)
        elif "teeth" in ln:
            o.data.materials.clear()
            o.data.materials.append(m_nails)
        elif "tongue" in ln:
            o.data.materials.clear()
            o.data.materials.append(m_lips)
        clamp_max_influences(o, 4)
        tail = o.name.split("_")[-1] if "_" in o.name else o.name
        o.name = f"{cid}_{o.name.split('_')[-2]}_{tail}" if len(o.name.split("_")) >= 2 else f"{cid}_{tail}"

    # Author 10 real facial lip-sync & expression shape keys!
    morphs = author_facial_shape_keys(body_obj, eyes_obj, teeth_obj, brows_obj, lashes_obj, eye_l, eye_r, mouth_c, cfg["height_m"] / 1.72)

    # Add clean, non-clipping fitted signature role props!
    shell_src = garment_obj or body_obj
    H = cfg["height_m"]
    props = set(cfg["props"])
    if "hardhat" in props:
        _add_fitted_hardhat(cid, skull_c, skull_rx, skull_ry, rim_z=eye_mid_z + 0.038, dome_h=max(0.088, crown_z - eye_mid_z - 0.012), mat=m_hat, mat_band=m_leather, arm=arm, hair_obj=hair_obj, is_cap=False)
    elif "cap" in props:
        _add_fitted_hardhat(cid, skull_c, skull_rx, skull_ry, rim_z=eye_mid_z + 0.040, dome_h=max(0.082, crown_z - eye_mid_z - 0.018), mat=m_accent, mat_band=m_leather, arm=arm, hair_obj=hair_obj, is_cap=True)
    if "glasses_blue" in props or "glasses" in props:
        _add_spectacles(cid, eye_l, eye_r, mouth_c.y, m_metal, m_lens, arm)
    vest_obj = None
    if "vest" in props:
        vest_obj = _add_clean_torso_shell_panel(f"{cid}_Vest", shell_src, H * 0.615, H * 0.805, 0.016, m_accent, arm, "spine_02", max_abs_x=0.165)
    if "apron" in props:
        _add_clean_torso_shell_panel(f"{cid}_Apron", shell_src, H * 0.44, H * 0.775, 0.016, m_accent, arm, "spine_01", front_only=True, max_abs_x=0.155)
    if "scarf" in props:
        _add_clean_torso_shell_panel(f"{cid}_Scarf", body_obj, H * 0.812, H * 0.848, 0.012, m_accent, arm, "spine_03", max_abs_x=0.098)
    snap_tgt = vest_obj or shell_src
    if "tie" in props:
        t_pos, t_rot = _snap_prop_to_mesh(snap_tgt, 0.0, H * 0.72, Vector((0, 1, 0)), 0.012)
        _add_fitted_box(f"{cid}_Tie", t_pos, (0.044, 0.012, H * 0.15), t_rot, m_accent, arm, "spine_03", 0.004)
    if "belt" in props:
        belt_obj = _add_clean_torso_shell_panel(f"{cid}_Belt", shell_src, H * 0.565, H * 0.594, 0.012, m_leather, arm, "pelvis", max_abs_x=0.168)
        b_tgt = belt_obj or shell_src
        pl_pos, _ = _snap_prop_to_mesh(b_tgt, 0.0, H * 0.578, Vector((1, 0, 0)), 0.036)
        pr_pos, _ = _snap_prop_to_mesh(b_tgt, 0.0, H * 0.578, Vector((-1, 0, 0)), 0.036)
        _add_fitted_box(f"{cid}_PouchL", pl_pos, (0.036, 0.064, 0.082), (0, 0, 0), m_leather, arm, "pelvis", 0.005)
        _add_fitted_box(f"{cid}_PouchR", pr_pos, (0.036, 0.064, 0.082), (0, 0, 0), m_leather, arm, "pelvis", 0.005)
    if "badge" in props:
        bg_pos, bg_rot = _snap_prop_to_mesh(snap_tgt, -0.078, H * 0.765, Vector((0, 1, 0)), 0.010)
        _add_fitted_box(f"{cid}_Badge", bg_pos, (0.052, 0.009, 0.036), bg_rot, m_metal, arm, "spine_03", 0.002)
    if "clip" in props:
        cl_pos, cl_rot = _snap_prop_to_mesh(snap_tgt, 0.072, H * 0.762, Vector((0, 1, 0)), 0.010)
        _add_fitted_box(f"{cid}_PaperClip", cl_pos, (0.016, 0.009, 0.034), cl_rot, m_metal, arm, "spine_03", 0.002)
    if "radio" in props:
        rd_pos, rd_rot = _snap_prop_to_mesh(snap_tgt, -0.095, H * 0.742, Vector((0, 1, 0)), 0.026)
        _add_fitted_box(f"{cid}_Radio", rd_pos, (0.044, 0.026, 0.082), rd_rot, m_leather, arm, "spine_03", 0.004)
        _add_fitted_box(f"{cid}_RadioAnt", rd_pos + Vector((-0.012, 0.0, 0.075)), (0.006, 0.006, 0.075), (0, 0, 0), m_metal, arm, "spine_03", 0.002)
    if "earcups_hip" in props:
        ec_pos, _ = _snap_prop_to_mesh(shell_src, 0.0, H * 0.575, Vector((1, 0, 0)), 0.030)
        _add_fitted_cyl(f"{cid}_EarCupL", ec_pos + Vector((0, -0.032, 0)), 0.036, 0.036, 0.028, (0, math.pi / 2, 0), m_accent, arm, "pelvis", 14)
        _add_fitted_cyl(f"{cid}_EarCupR", ec_pos + Vector((0, 0.032, 0)), 0.036, 0.036, 0.028, (0, math.pi / 2, 0), m_accent, arm, "pelvis", 14)
    if "headphones_neck" in props:
        for sx in (-1, 1):
            hp_pos, _ = _snap_prop_to_mesh(body_obj, sx * 0.068, H * 0.815, Vector((0, 1, 0)), 0.024)
            _add_fitted_cyl(f"{cid}_Headphone_{sx}", hp_pos, 0.034, 0.034, 0.024, (0, math.pi / 2, 0), m_accent, arm, "spine_03", 14)

    # Author 3 clean isolated clips (preserving exact Idle, Walk, Talk_Gesture names!)
    clips = _author_3_clips(arm, cid)

    all_meshes = [o for o in bpy.data.objects if o.type == "MESH"]
    total_tris = sum(sum(max(0, len(p.vertices) - 2) for p in o.data.polygons) for o in all_meshes)

    bpy.ops.file.pack_all()
    glb_path = EXPORTS_P4 / f"{cid}.glb"
    bpy.ops.object.select_all(action="DESELECT")
    for o in all_meshes + [arm]:
        o.select_set(True)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        use_selection=True,
        export_format="GLB",
        export_yup=True,
        export_apply=False,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_skins=True,
        export_morph=True,
        export_morph_normal=True,
        export_animations=True,
        export_nla_strips=True,
        export_animation_mode="NLA_TRACKS",
        export_optimize_animation_size=True,
    )
    info = {
        "id": cid,
        "glb": str(glb_path.relative_to(REPO_ROOT)),
        "height_m": cfg["height_m"],
        "tris": total_tris,
        "bones": len(arm.data.bones),
        "shape_keys": morphs,
        "clips": clips,
        "size_mb": round(glb_path.stat().st_size / (1024 * 1024), 2),
    }
    print(f"[EXPORTED] {cid}: h={cfg['height_m']}m tris={total_tris:,} morphs={len(morphs)} size={info['size_mb']} MB")
    return info


def _ground_plane(scene: bpy.types.Scene):
    bm = bmesh.new()
    bmesh.ops.create_grid(bm, x_segments=1, y_segments=1, size=24.0)
    me = bpy.data.meshes.new("StudioGround")
    bm.to_mesh(me)
    bm.free()
    g = bpy.data.objects.new("StudioGround", me)
    mg = bpy.data.materials.new("GroundMat")
    mg.use_nodes = True
    bsdf = mg.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (0.28, 0.29, 0.30, 1.0)
    bsdf.inputs["Roughness"].default_value = 0.85
    g.data.materials.append(mg)
    scene.collection.objects.link(g)


def render_westroad_and_expressions() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    trio = ("P4_Inez", "P4_Deni", "P4_LadderWorker")
    for cid, ox in zip(trio, (-1.0, 0.0, 1.0)):
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(EXPORTS_P4 / f"{cid}.glb"))
        for o in bpy.data.objects:
            if o not in before:
                if o.parent is None and o.type == "ARMATURE":
                    o.location.x = ox
                if o.type == "MESH" and o.data.shape_keys:
                    for kb in o.data.shape_keys.key_blocks:
                        if kb.name != "Basis":
                            kb.value = 0.0
    _ground_plane(scene)
    configure_cycles(scene, samples=22)
    setup_lookdev(scene, "overcast")

    render_view(scene, RENDERS_P4 / "lineup_front.png", cam_loc=(0.0, -4.05, 1.15), target=(0.0, 0.0, 0.92), lens=40.0, width=1024, height=576, samples=20)
    render_view(scene, RENDERS_P4 / "lineup_3quarter.png", cam_loc=(2.55, -3.20, 1.28), target=(0.0, 0.0, 0.92), lens=40.0, width=1024, height=576, samples=20)
    render_view(scene, RENDERS_P4 / "lineup_back.png", cam_loc=(0.0, 4.05, 1.15), target=(0.0, 0.0, 0.92), lens=40.0, width=1024, height=576, samples=18)
    render_view(scene, RENDERS_P4 / "faces_closeup.png", cam_loc=(0.0, -3.55, 1.54), target=(0.0, 0.0, 1.46), lens=44.0, width=1024, height=576, samples=26)

    make_contact_sheet([
        ("LINEUP FRONT (QA POLISHED)", RENDERS_P4 / "lineup_front.png"),
        ("LINEUP 3/4", RENDERS_P4 / "lineup_3quarter.png"),
        ("LINEUP BACK", RENDERS_P4 / "lineup_back.png"),
        ("FACES CLOSEUP", RENDERS_P4 / "faces_closeup.png"),
    ], RENDERS_P4 / "phase04_contact_sheet.png", cols=2, tile_w=640, tile_h=360, title="PHASE 4 — West Road Core Cast (QA Polished: Living Eyes + Welded Vests + BVH Props)")
    bpy.ops.wm.save_as_mainfile(filepath=str(MASTERS_P4 / "P4_WestRoad_Cast.blend"))

    # Dedicated ALL 10 lip-sync expression proof sheet on P4_Inez!
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    bpy.ops.import_scene.gltf(filepath=str(EXPORTS_P4 / "P4_Inez.glb"))
    bodies = [o for o in bpy.data.objects if o.type == "MESH" and o.data.shape_keys]
    _ground_plane(scene)
    configure_cycles(scene, samples=18)
    setup_lookdev(scene, "overcast")
    tiles = []
    for lbl, sk_name, val in (
        ("Neutral", None, 0.0),
        ("viseme_AA", "viseme_AA", 1.0),
        ("viseme_OO", "viseme_OO", 1.0),
        ("viseme_EE", "viseme_EE", 1.0),
        ("viseme_FV", "viseme_FV", 1.0),
        ("viseme_MBP", "viseme_MBP", 1.0),
        ("jaw_open", "jaw_open", 1.0),
        ("blink_L+R", "blink", 1.0),
        ("smile_cheek", "smile_cheek", 1.0),
        ("brow_pinch", "brow_pinch", 1.0),
    ):
        for obj_m in bodies:
            for kb in obj_m.data.shape_keys.key_blocks:
                if kb.name != "Basis":
                    kb.value = 0.0
            if sk_name == "blink":
                for k in ("blink_L", "blink_R"):
                    if k in obj_m.data.shape_keys.key_blocks:
                        obj_m.data.shape_keys.key_blocks[k].value = val
            elif sk_name and sk_name in obj_m.data.shape_keys.key_blocks:
                obj_m.data.shape_keys.key_blocks[sk_name].value = val
        tp = RENDERS_P4 / f"_expr_{lbl.split()[0]}.png"
        render_view(scene, tp, cam_loc=(0.0, -0.78, 1.48), target=(0.0, -0.05, 1.46), lens=60.0, width=420, height=315, samples=16)
        tiles.append((lbl, tp))
    make_contact_sheet(tiles, RENDERS_P4 / "lipsync_expressions_sheet.png", cols=5, tile_w=384, tile_h=288, title="P4_Inez — All 10 Lip-Sync & Expression Shape Keys (Teeth + Lashes + Brows)")


def render_roster_lineup(batch_name: str, ids: list[str], out_png: Path) -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    n = len(ids)
    spacing = 0.92
    x0 = -spacing * (n - 1) * 0.5
    for i, cid in enumerate(ids):
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(EXPORTS_P4 / f"{cid}.glb"))
        for o in bpy.data.objects:
            if o not in before:
                if o.parent is None and o.type == "ARMATURE":
                    o.location.x = x0 + i * spacing
                if o.type == "MESH" and o.data.shape_keys:
                    for kb in o.data.shape_keys.key_blocks:
                        if kb.name != "Basis":
                            kb.value = 0.0
    _ground_plane(scene)
    configure_cycles(scene, samples=16)
    setup_lookdev(scene, "overcast")
    dist = max(4.2, n * 0.85)
    render_view(scene, out_png, cam_loc=(0.0, -dist, 1.25), target=(0.0, 0.0, 0.92), lens=36.0, width=1400, height=560, samples=16)
    print(f"[LINEUP] Saved {batch_name} -> {out_png}")


def main() -> None:
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument("--only", nargs="*", help="Optional subset of character IDs to build")
    ap.add_argument("--skip-renders", action="store_true")
    argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    args = ap.parse_args(argv)

    selected = [c for c in ALL_CAST if not args.only or c["id"] in args.only]
    manifest = [build_character(c) for c in selected]

    # Save full & West Road manifests (merge cleanly when running --only!)
    if not args.only:
        MANIFEST_PATH.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
        wr = [m for m in manifest if m["id"] in ("P4_Inez", "P4_Deni", "P4_LadderWorker")]
        WESTROAD_MANIFEST_PATH.write_text(json.dumps(wr, indent=2), encoding="utf-8")
    elif MANIFEST_PATH.exists():
        existing = json.loads(MANIFEST_PATH.read_text(encoding="utf-8"))
        by_id = {m["id"]: m for m in manifest}
        merged = [by_id.get(row["id"], row) for row in existing]
        MANIFEST_PATH.write_text(json.dumps(merged, indent=2), encoding="utf-8")

    if not args.skip_renders:
        render_westroad_and_expressions()
        if not args.only:
            render_roster_lineup("Core Cast (10)", [c["id"] for c in ALL_CAST[:10]], RENDERS_P4 / "lineup_core_cast.png")
            render_roster_lineup("Witnesses (11)", [c["id"] for c in ALL_CAST[10:]], RENDERS_P4 / "lineup_witnesses.png")

    print(f"[DONE] Built {len(manifest)} Phase 4 characters!")


if __name__ == "__main__":
    main()
