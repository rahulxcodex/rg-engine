#!/usr/bin/env python3
"""Build all 19 Phase 3 Consumables, Throwables & Pickups with real-world metric scale,
beveled/modeled detail, CC0 PBR textures baked to packed PNGs for faithful glTF 2.0 export,
individual isolated GLBs, master .blend, and studio review contact sheet.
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

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT / "blender" / "pipeline"))

from p12_core import setup_lookdev
from p12_render import make_contact_sheet, render_view

TEX_ROOT = REPO_ROOT / "blender" / "assets_cc0" / "textures"
MASTER_PATH = REPO_ROOT / "blender" / "masters" / "phase03" / "P3_Consumables_And_Throwables.blend"
EXPORTS_DIR = REPO_ROOT / "blender" / "exports" / "phase03"
RENDERS_DIR = REPO_ROOT / "blender" / "renders" / "phase03" / "P3_Consumables_And_Throwables"
MANIFEST_PATH = REPO_ROOT / "blender" / "manifests" / "phase03_consumables_throwables.json"

EXPORTS_DIR.mkdir(parents=True, exist_ok=True)
RENDERS_DIR.mkdir(parents=True, exist_ok=True)
MASTER_PATH.parent.mkdir(parents=True, exist_ok=True)


def _load_and_bake_img(src_path: Path, name: str, rgb_mult: tuple[float, float, float], gamma: float = 1.0, bias: float = 0.0, is_srgb: bool = True) -> bpy.types.Image:
    old = bpy.data.images.get(name)
    if old:
        return old
    src = bpy.data.images.load(str(src_path), check_existing=True)
    w, h = src.size
    # Downscale to 512px for fast crisp prop textures and compact GLBs
    target = 512
    if w > target or h > target:
        src.scale(target, target)
        w, h = target, target
    px = np.empty(w * h * 4, dtype=np.float32)
    src.pixels.foreach_get(px)
    px = px.reshape((h, w, 4))
    rgb = np.clip(px[:, :, :3], 0.0, 1.0)
    if gamma != 1.0:
        rgb = np.power(np.maximum(rgb, 1e-6), gamma)
    for c in range(3):
        rgb[:, :, c] = np.clip(rgb[:, :, c] * rgb_mult[c] + bias, 0.0, 1.0)
    px[:, :, :3] = rgb

    out = bpy.data.images.new(name, width=w, height=h, alpha=False, float_buffer=False)
    out.colorspace_settings.name = "sRGB" if is_srgb else "Non-Color"
    out.pixels.foreach_set(px.ravel())
    out.pack()
    return out


def make_pbr_mat(
    name: str,
    tex_set: str,
    tint: tuple[float, float, float],
    rough_mult: float = 0.45,
    rough_bias: float = 0.35,
    metallic: float = 0.0,
    normal_str: float = 0.8,
    uv_scale: float = 1.5,
    coat: float = 0.0,
) -> bpy.types.Material:
    old = bpy.data.materials.get(name)
    if old:
        return old
    tdir = TEX_ROOT / tex_set
    diff_p = next(tdir.glob("*diff*.jpg"))
    rgh_p = next(tdir.glob("*rough*.jpg"))
    nrm_p = next(tdir.glob("*nor_gl*.jpg"))

    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    tc = nt.nodes.new("ShaderNodeTexCoord")
    mp = nt.nodes.new("ShaderNodeMapping")
    mp.inputs["Scale"].default_value = (uv_scale, uv_scale, uv_scale)
    nt.links.new(tc.outputs["UV"], mp.inputs["Vector"])

    img_col = _load_and_bake_img(diff_p, f"{name}_col.png", tint, gamma=1.15, is_srgb=True)
    tn_col = nt.nodes.new("ShaderNodeTexImage")
    tn_col.image = img_col
    nt.links.new(mp.outputs["Vector"], tn_col.inputs["Vector"])
    nt.links.new(tn_col.outputs["Color"], bsdf.inputs["Base Color"])

    img_rgh = _load_and_bake_img(rgh_p, f"{name}_rgh.png", (rough_mult, rough_mult, rough_mult), bias=rough_bias, is_srgb=False)
    tn_rgh = nt.nodes.new("ShaderNodeTexImage")
    tn_rgh.image = img_rgh
    nt.links.new(mp.outputs["Vector"], tn_rgh.inputs["Vector"])
    nt.links.new(tn_rgh.outputs["Color"], bsdf.inputs["Roughness"])

    img_nrm = _load_and_bake_img(nrm_p, f"{name}_nrm.png", (1.0, 1.0, 1.0), is_srgb=False)
    tn_nrm = nt.nodes.new("ShaderNodeTexImage")
    tn_nrm.image = img_nrm
    nm = nt.nodes.new("ShaderNodeNormalMap")
    nm.inputs["Strength"].default_value = normal_str
    nt.links.new(mp.outputs["Vector"], tn_nrm.inputs["Vector"])
    nt.links.new(tn_nrm.outputs["Color"], nm.inputs["Color"])
    nt.links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])

    bsdf.inputs["Metallic"].default_value = metallic
    if "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = coat
    return mat


def _finish_obj(name: str, parts: list[bpy.types.Object], col: bpy.types.Collection) -> bpy.types.Object:
    bpy.ops.object.select_all(action="DESELECT")
    for p in parts:
        p.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    if len(parts) > 1:
        bpy.ops.object.join()
    obj = bpy.context.view_layer.objects.active
    obj.name = name
    obj.data.name = f"{name}_Mesh"

    # Ground bottom-center to z=0 and x=0,y=0 in local space
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    bb = [obj.matrix_world @ Vector(c) for c in obj.bound_box]
    min_z = min(v.z for v in bb)
    cx = sum(v.x for v in bb) / 8.0
    cy = sum(v.y for v in bb) / 8.0
    obj.location -= Vector((cx, cy, min_z))
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)

    # Smooth normals + clean box UV unwrap
    for f in obj.data.polygons:
        f.use_smooth = True
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.mesh.remove_doubles(threshold=1e-5)
    bpy.ops.mesh.normals_make_consistent(inside=False)
    bpy.ops.uv.smart_project(angle_limit=math.radians(66.0), island_margin=0.02)
    bpy.ops.object.mode_set(mode="OBJECT")

    # Link strictly to target collection
    for c in list(obj.users_collection):
        c.objects.unlink(obj)
    col.objects.link(obj)
    return obj


def _add_box(name: str, size: tuple[float, float, float], loc: tuple[float, float, float], mat: bpy.types.Material, bevel: float = 0.004, rot: tuple[float, float, float] = (0, 0, 0)) -> bpy.types.Object:
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Diagonal((size[0], size[1], size[2], 1.0)))
    if bevel > 0:
        bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, segments=2, affect="EDGES", clamp_overlap=True)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    obj.location = loc
    obj.rotation_euler = rot
    obj.data.materials.append(mat)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def _add_cyl(name: str, radius: float, depth: float, loc: tuple[float, float, float], mat: bpy.types.Material, segs: int = 24, bevel: float = 0.002, rot: tuple[float, float, float] = (0, 0, 0), r_top: float | None = None) -> bpy.types.Object:
    bm = bmesh.new()
    r2 = radius if r_top is None else r_top
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=segs, radius1=radius, radius2=r2, depth=depth)
    if bevel > 0:
        bmesh.ops.bevel(bm, geom=[e for e in bm.edges if e.is_contiguous and abs(e.verts[0].co.z - e.verts[1].co.z) < 1e-4], offset=bevel, segments=2, affect="EDGES", clamp_overlap=True)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    obj.location = loc
    obj.rotation_euler = rot
    obj.data.materials.append(mat)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def _add_lathe(name: str, profile: list[tuple[float, float]], segs: int, loc: tuple[float, float, float], mat: bpy.types.Material) -> bpy.types.Object:
    bm = bmesh.new()
    rings = []
    for r, z in profile:
        ring = []
        for s in range(segs):
            a = 2.0 * math.pi * s / segs
            ring.append(bm.verts.new((math.cos(a) * r, math.sin(a) * r, z)))
        rings.append(ring)
    for i in range(len(rings) - 1):
        for s in range(segs):
            ns = (s + 1) % segs
            bm.faces.new((rings[i][s], rings[i][ns], rings[i + 1][ns], rings[i + 1][s]))
    # Cap bottom & top
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    obj.location = loc
    obj.data.materials.append(mat)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def _add_torus(name: str, major_r: float, minor_r: float, loc: tuple[float, float, float], mat: bpy.types.Material, rot: tuple[float, float, float] = (0, 0, 0), segs: int = 20, m_segs: int = 10) -> bpy.types.Object:
    bm = bmesh.new()
    rings = []
    for i in range(segs):
        u = 2.0 * math.pi * i / segs
        cu, su = math.cos(u), math.sin(u)
        ring = []
        for j in range(m_segs):
            v = 2.0 * math.pi * j / m_segs
            r = major_r + minor_r * math.cos(v)
            ring.append(bm.verts.new((r * cu, r * su, minor_r * math.sin(v))))
        rings.append(ring)
    for i in range(segs):
        ni = (i + 1) % segs
        for j in range(m_segs):
            nj = (j + 1) % m_segs
            bm.faces.new((rings[i][j], rings[ni][j], rings[ni][nj], rings[i][nj]))
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    obj.location = loc
    obj.rotation_euler = rot
    obj.data.materials.append(mat)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def build_all() -> list[bpy.types.Object]:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    col = bpy.data.collections.new("P3_Consumables_Throwables")
    bpy.context.scene.collection.children.link(col)

    # Shared realistic CC0-backed PBR materials
    M_OLIVE_ENAMEL = make_pbr_mat("M_P3_OliveEnamel", "painted_metal", (0.36, 0.44, 0.34), 0.38, 0.30, 0.35, 0.75, 2.0)
    M_RESCUE_RED = make_pbr_mat("M_P3_RescueRed", "painted_metal", (0.68, 0.16, 0.12), 0.40, 0.32, 0.25, 0.70, 2.0)
    M_RESCUE_ORG = make_pbr_mat("M_P3_RescueOrange", "painted_metal", (0.85, 0.36, 0.12), 0.36, 0.32, 0.10, 0.65, 2.0)
    M_CREAM_LABEL = make_pbr_mat("M_P3_CreamLabel", "plaster", (0.82, 0.77, 0.66), 0.30, 0.62, 0.0, 0.35, 2.5)
    M_DARK_STEEL = make_pbr_mat("M_P3_DarkSteel", "metal_plate", (0.28, 0.30, 0.32), 0.42, 0.28, 0.88, 0.85, 2.5)
    M_BRASS = make_pbr_mat("M_P3_Brass", "metal_plate", (0.80, 0.62, 0.28), 0.38, 0.24, 0.92, 0.65, 2.5)
    M_TIN_RUST = make_pbr_mat("M_P3_TinRust", "rusty_metal", (0.62, 0.56, 0.48), 0.48, 0.36, 0.65, 1.0, 2.0)
    M_RUBBER = make_pbr_mat("M_P3_Rubber", "rubber", (0.16, 0.17, 0.18), 0.45, 0.48, 0.0, 0.9, 2.5)
    M_GAUZE = make_pbr_mat("M_P3_Gauze", "fabric_olive", (0.90, 0.87, 0.78), 0.22, 0.76, 0.0, 1.1, 4.0)
    M_CORDURA = make_pbr_mat("M_P3_Cordura", "fabric_olive", (0.24, 0.27, 0.24), 0.30, 0.66, 0.0, 1.2, 3.5)
    M_GLASS_AMB = make_pbr_mat("M_P3_GlassAmber", "painted_metal", (0.48, 0.22, 0.06), 0.12, 0.08, 0.0, 0.15, 2.0, coat=1.0)
    M_GLASS_GRN = make_pbr_mat("M_P3_GlassGreen", "painted_metal", (0.22, 0.38, 0.24), 0.12, 0.09, 0.0, 0.15, 2.0, coat=1.0)
    M_BLUE_PLAST = make_pbr_mat("M_P3_BluePolymer", "painted_metal", (0.20, 0.38, 0.54), 0.38, 0.34, 0.0, 0.55, 2.5)
    M_KRAFT = make_pbr_mat("M_P3_Kraft", "wood_weathered", (0.64, 0.52, 0.36), 0.28, 0.70, 0.0, 0.85, 2.0)
    M_YELLOW_CAP = make_pbr_mat("M_P3_YellowCap", "painted_metal", (0.86, 0.68, 0.16), 0.38, 0.30, 0.0, 0.4, 2.5)
    M_CHALK = make_pbr_mat("M_P3_Chalk", "plaster", (0.90, 0.88, 0.83), 0.15, 0.82, 0.0, 0.75, 2.5)
    M_GRENADE_CAST = make_pbr_mat("M_P3_GrenadeCast", "rusty_metal", (0.30, 0.34, 0.26), 0.48, 0.42, 0.70, 1.15, 3.0)
    M_ENAMEL_GRN = make_pbr_mat("M_P3_EnamelGreen", "painted_metal", (0.24, 0.44, 0.36), 0.30, 0.24, 0.25, 0.55, 2.0, coat=0.65)

    assets: list[bpy.types.Object] = []

    # --- MEDICAL (6) ---
    # 1. Medkit
    mk_parts = [
        _add_box("mk_base", (0.24, 0.18, 0.052), (0, 0, 0.026), M_OLIVE_ENAMEL, 0.008),
        _add_box("mk_lid", (0.242, 0.182, 0.036), (0, 0, 0.070), M_OLIVE_ENAMEL, 0.008),
        _add_box("mk_seam", (0.245, 0.185, 0.006), (0, 0, 0.052), M_RUBBER, 0.001),
        _add_box("mk_handle", (0.095, 0.018, 0.014), (0, -0.102, 0.048), M_RUBBER, 0.003),
        _add_box("mk_hl", (0.016, 0.022, 0.012), (-0.040, -0.096, 0.048), M_DARK_STEEL, 0.002),
        _add_box("mk_hr", (0.016, 0.022, 0.012), (0.040, -0.096, 0.048), M_DARK_STEEL, 0.002),
        _add_box("mk_clasp_l", (0.028, 0.016, 0.032), (-0.075, -0.092, 0.056), M_DARK_STEEL, 0.002),
        _add_box("mk_clasp_r", (0.028, 0.016, 0.032), (0.075, -0.092, 0.056), M_DARK_STEEL, 0.002),
        _add_box("mk_plaque", (0.085, 0.085, 0.004), (0, 0, 0.089), M_CREAM_LABEL, 0.001),
        _add_box("mk_cx1", (0.058, 0.020, 0.005), (0, 0, 0.090), M_RESCUE_RED, 0.001),
        _add_box("mk_cx2", (0.020, 0.058, 0.005), (0, 0, 0.090), M_RESCUE_RED, 0.001),
    ]
    assets.append(_finish_obj("P3_Medkit_LOD0", mk_parts, col))

    # 2. Bandage wrap
    bw_parts = [
        _add_cyl("bw_roll", 0.040, 0.068, (0, 0, 0.034), M_GAUZE, 28, 0.003),
        _add_cyl("bw_core", 0.016, 0.071, (0, 0, 0.035), M_KRAFT, 20, 0.001),
        _add_cyl("bw_tape", 0.0412, 0.018, (0, 0, 0.034), M_RESCUE_ORG, 28, 0.001),
        _add_box("bw_tail", (0.038, 0.055, 0.004), (0.024, -0.046, 0.002), M_GAUZE, 0.001, (0, 0, 0.25)),
    ]
    assets.append(_finish_obj("P3_BandageWrap_LOD0", bw_parts, col))

    # 3. Antiseptic bottle
    as_prof = [(0.028, 0.0), (0.031, 0.006), (0.031, 0.092), (0.026, 0.112), (0.013, 0.125), (0.013, 0.140)]
    as_parts = [
        _add_lathe("as_body", as_prof, 24, (0, 0, 0), M_GLASS_AMB),
        _add_cyl("as_label", 0.0318, 0.056, (0, 0, 0.054), M_CREAM_LABEL, 24, 0.001),
        _add_cyl("as_stripe", 0.0322, 0.010, (0, 0, 0.074), M_RESCUE_RED, 24, 0.0005),
        _add_cyl("as_cap", 0.0165, 0.022, (0, 0, 0.145), M_RUBBER, 16, 0.002),
    ]
    assets.append(_finish_obj("P3_Antiseptic_LOD0", as_parts, col))

    # 4. Trauma pad
    tp_parts = [
        _add_box("tp_pad", (0.14, 0.11, 0.026), (0, 0, 0.013), M_GAUZE, 0.008),
        _add_box("tp_crimp_l", (0.018, 0.114, 0.004), (-0.076, 0, 0.013), M_CREAM_LABEL, 0.001),
        _add_box("tp_crimp_r", (0.018, 0.114, 0.004), (0.076, 0, 0.013), M_CREAM_LABEL, 0.001),
        _add_box("tp_band", (0.042, 0.112, 0.027), (0, 0, 0.013), M_RESCUE_RED, 0.002),
    ]
    assets.append(_finish_obj("P3_TraumaPad_LOD0", tp_parts, col))

    # 5. Auto injector
    ai_parts = [
        _add_cyl("ai_body", 0.013, 0.125, (0, 0, 0.0625), M_DARK_STEEL, 20, 0.001),
        _add_cyl("ai_grip", 0.0145, 0.042, (0, 0, 0.052), M_RUBBER, 16, 0.002),
        _add_cyl("ai_label", 0.0136, 0.040, (0, 0, 0.095), M_CREAM_LABEL, 20, 0.001),
        _add_cyl("ai_cap", 0.015, 0.028, (0, 0, 0.136), M_YELLOW_CAP, 18, 0.002),
        _add_cyl("ai_tip", 0.012, 0.018, (0, 0, 0.009), M_RESCUE_ORG, 18, 0.002),
    ]
    assets.append(_finish_obj("P3_AutoInjector_LOD0", ai_parts, col))

    # 6. Armor plate (shooter cut)
    ap_bm = bmesh.new()
    pts = [(-0.115, -0.145), (0.115, -0.145), (0.120, 0.045), (0.068, 0.145), (-0.068, 0.145), (-0.120, 0.045)]
    bot = [ap_bm.verts.new((x, y, 0.0)) for x, y in pts]
    top = [ap_bm.verts.new((x, y, 0.028)) for x, y in pts]
    ap_bm.faces.new(list(reversed(bot)))
    ap_bm.faces.new(top)
    for i in range(len(pts)):
        ni = (i + 1) % len(pts)
        ap_bm.faces.new((bot[i], bot[ni], top[ni], top[i]))
    bmesh.ops.bevel(ap_bm, geom=list(ap_bm.edges), offset=0.005, segments=2, affect="EDGES", clamp_overlap=True)
    ap_mesh = bpy.data.meshes.new("ap_plate")
    ap_bm.to_mesh(ap_mesh)
    ap_bm.free()
    ap_obj = bpy.data.objects.new("ap_plate", ap_mesh)
    ap_obj.rotation_euler = (math.radians(78), 0, 0)
    ap_obj.data.materials.append(M_CORDURA)
    bpy.context.scene.collection.objects.link(ap_obj)
    ap_tab = _add_box("ap_tab", (0.055, 0.010, 0.022), (0, -0.028, 0.285), M_RESCUE_ORG, 0.002)
    assets.append(_finish_obj("P3_ArmorPlate_LOD0", [ap_obj, ap_tab], col))

    # --- FOOD & UTILITY (6) ---
    # 7. Ration tin
    rt_parts = [
        _add_box("rt_body", (0.145, 0.095, 0.044), (0, 0, 0.022), M_TIN_RUST, 0.006),
        _add_box("rt_rim_t", (0.150, 0.100, 0.006), (0, 0, 0.044), M_DARK_STEEL, 0.002),
        _add_box("rt_label", (0.1465, 0.0965, 0.028), (0, 0, 0.022), M_CREAM_LABEL, 0.003),
        _add_box("rt_band", (0.1475, 0.0975, 0.008), (0, 0, 0.016), M_OLIVE_ENAMEL, 0.002),
        _add_cyl("rt_tab", 0.014, 0.004, (0.045, 0, 0.048), M_BRASS, 16, 0.001),
    ]
    assets.append(_finish_obj("P3_RationTin_LOD0", rt_parts, col))

    # 8. Water bottle
    wb_prof = [(0.036, 0.0), (0.040, 0.010), (0.040, 0.145), (0.033, 0.175), (0.016, 0.192), (0.016, 0.205)]
    wb_parts = [
        _add_lathe("wb_body", wb_prof, 24, (0, 0, 0), M_BLUE_PLAST),
        _add_torus("wb_rib1", 0.040, 0.003, (0, 0, 0.052), M_BLUE_PLAST),
        _add_torus("wb_rib2", 0.040, 0.003, (0, 0, 0.102), M_BLUE_PLAST),
        _add_cyl("wb_cap", 0.020, 0.022, (0, 0, 0.210), M_RUBBER, 20, 0.002),
        _add_cyl("wb_ring", 0.019, 0.006, (0, 0, 0.194), M_RESCUE_ORG, 20, 0.001),
    ]
    assets.append(_finish_obj("P3_WaterBottle_LOD0", wb_parts, col))

    # 9. Water filter
    wf_parts = [
        _add_cyl("wf_body", 0.022, 0.145, (0, 0, 0.0725), M_BLUE_PLAST, 20, 0.002),
        _add_cyl("wf_grip1", 0.0235, 0.018, (0, 0, 0.050), M_RUBBER, 20, 0.001),
        _add_cyl("wf_grip2", 0.0235, 0.018, (0, 0, 0.095), M_RUBBER, 20, 0.001),
        _add_cyl("wf_top", 0.015, 0.028, (0, 0, 0.156), M_DARK_STEEL, 18, 0.002),
        _add_cyl("wf_bot", 0.018, 0.022, (0, 0, 0.011), M_DARK_STEEL, 18, 0.002),
        _add_torus("wf_lanyard", 0.012, 0.0025, (0.022, 0, 0.145), M_RESCUE_ORG, (math.radians(90), 0, 0)),
    ]
    assets.append(_finish_obj("P3_WaterFilter_LOD0", wf_parts, col))

    # 10. Enamel mug
    em_bm = bmesh.new()
    segs = 28
    r_out, r_in, h = 0.044, 0.040, 0.090
    rings_o = [[em_bm.verts.new((math.cos(2 * math.pi * s / segs) * r_out, math.sin(2 * math.pi * s / segs) * r_out, z)) for s in range(segs)] for z in (0.0, 0.006, 0.084, h)]
    rings_i = [[em_bm.verts.new((math.cos(2 * math.pi * s / segs) * r_in, math.sin(2 * math.pi * s / segs) * r_in, z)) for s in range(segs)] for z in (0.007, 0.084, h)]
    for i in range(len(rings_o) - 1):
        for s in range(segs):
            ns = (s + 1) % segs
            em_bm.faces.new((rings_o[i][s], rings_o[i][ns], rings_o[i + 1][ns], rings_o[i + 1][s]))
    for i in range(len(rings_i) - 1):
        for s in range(segs):
            ns = (s + 1) % segs
            em_bm.faces.new((rings_i[i][ns], rings_i[i][s], rings_i[i + 1][s], rings_i[i + 1][ns]))
    for s in range(segs):
        ns = (s + 1) % segs
        em_bm.faces.new((rings_o[-1][s], rings_o[-1][ns], rings_i[-1][ns], rings_i[-1][s]))
    em_bm.faces.new(list(reversed(rings_o[0])))
    em_bm.faces.new(rings_i[0])
    em_mesh = bpy.data.meshes.new("em_cup")
    em_bm.to_mesh(em_mesh)
    em_bm.free()
    em_cup = bpy.data.objects.new("em_cup", em_mesh)
    em_cup.data.materials.append(M_ENAMEL_GRN)
    bpy.context.scene.collection.objects.link(em_cup)
    em_rim = _add_torus("em_rim", 0.0425, 0.0038, (0, 0, h), M_DARK_STEEL, segs=28, m_segs=8)
    em_hdl = _add_torus("em_hdl", 0.028, 0.0055, (0.044, 0, 0.046), M_ENAMEL_GRN, (math.radians(90), 0, 0), segs=20, m_segs=8)
    assets.append(_finish_obj("P3_EnamelMug_LOD0", [em_cup, em_rim, em_hdl], col))

    # 11. Heating sachet
    hs_parts = [
        _add_box("hs_pouch", (0.125, 0.165, 0.014), (0, 0, 0.007), M_KRAFT, 0.004),
        _add_box("hs_seam_t", (0.128, 0.016, 0.004), (0, 0.080, 0.007), M_TIN_RUST, 0.001),
        _add_box("hs_seam_b", (0.128, 0.016, 0.004), (0, -0.080, 0.007), M_TIN_RUST, 0.001),
        _add_box("hs_stripe", (0.126, 0.024, 0.015), (0, 0.018, 0.007), M_RESCUE_ORG, 0.002),
    ]
    assets.append(_finish_obj("P3_HeatingSachet_LOD0", hs_parts, col))

    # 12. Fuel can (20L jerrycan)
    fc_parts = [
        _add_box("fc_body", (0.165, 0.340, 0.425), (0, 0, 0.2125), M_RESCUE_RED, 0.018),
        _add_box("fc_x1", (0.172, 0.210, 0.022), (0, 0, 0.195), M_RESCUE_RED, 0.004, (math.radians(42), 0, 0)),
        _add_box("fc_x2", (0.172, 0.210, 0.022), (0, 0, 0.195), M_RESCUE_RED, 0.004, (math.radians(-42), 0, 0)),
        _add_box("fc_hdl_l", (0.024, 0.220, 0.022), (-0.048, -0.030, 0.448), M_DARK_STEEL, 0.004),
        _add_box("fc_hdl_c", (0.024, 0.220, 0.022), (0.0, -0.030, 0.448), M_DARK_STEEL, 0.004),
        _add_box("fc_hdl_r", (0.024, 0.220, 0.022), (0.048, -0.030, 0.448), M_DARK_STEEL, 0.004),
        _add_box("fc_post_f", (0.120, 0.022, 0.045), (0, 0.072, 0.432), M_DARK_STEEL, 0.004),
        _add_box("fc_post_b", (0.120, 0.022, 0.045), (0, -0.132, 0.432), M_DARK_STEEL, 0.004),
        _add_cyl("fc_spout", 0.024, 0.048, (0, 0.118, 0.440), M_DARK_STEEL, 20, 0.002, (math.radians(24), 0, 0)),
        _add_cyl("fc_cap", 0.028, 0.018, (0, 0.128, 0.464), M_BRASS, 18, 0.002, (math.radians(24), 0, 0)),
    ]
    assets.append(_finish_obj("P3_FuelCan_LOD0", fc_parts, col))

    # --- THROWABLES (7) ---
    # 13. Frag grenade
    fg_prof = [(0.020, 0.0), (0.030, 0.014), (0.034, 0.038), (0.031, 0.062), (0.018, 0.076), (0.014, 0.088)]
    fg_parts = [
        _add_lathe("fg_body", fg_prof, 16, (0, 0, 0), M_GRENADE_CAST),
        _add_torus("fg_r1", 0.032, 0.004, (0, 0, 0.025), M_GRENADE_CAST, segs=16, m_segs=6),
        _add_torus("fg_r2", 0.0335, 0.004, (0, 0, 0.042), M_GRENADE_CAST, segs=16, m_segs=6),
        _add_torus("fg_r3", 0.030, 0.004, (0, 0, 0.058), M_GRENADE_CAST, segs=16, m_segs=6),
        _add_cyl("fg_fuze", 0.015, 0.026, (0, 0, 0.098), M_BRASS, 16, 0.002),
        _add_box("fg_spoon", (0.018, 0.010, 0.078), (0.034, 0, 0.064), M_DARK_STEEL, 0.002, (0, 0.16, 0)),
        _add_torus("fg_ring", 0.014, 0.0022, (-0.018, 0, 0.098), M_DARK_STEEL, (math.radians(90), 0, 0)),
    ]
    assets.append(_finish_obj("P3_FragGrenade_LOD0", fg_parts, col))

    # 14. Smoke grenade
    sg_parts = [
        _add_cyl("sg_body", 0.032, 0.125, (0, 0, 0.0625), M_OLIVE_ENAMEL, 24, 0.002),
        _add_torus("sg_crimp_b", 0.0325, 0.003, (0, 0, 0.005), M_DARK_STEEL),
        _add_torus("sg_crimp_t", 0.0325, 0.003, (0, 0, 0.120), M_DARK_STEEL),
        _add_cyl("sg_band", 0.0326, 0.022, (0, 0, 0.078), M_RESCUE_ORG, 24, 0.001),
        _add_cyl("sg_fuze", 0.018, 0.024, (0, 0, 0.136), M_DARK_STEEL, 16, 0.002),
        _add_box("sg_spoon", (0.016, 0.010, 0.095), (0.036, 0, 0.095), M_DARK_STEEL, 0.002, (0, 0.06, 0)),
        _add_torus("sg_ring", 0.014, 0.0022, (-0.022, 0, 0.138), M_DARK_STEEL, (math.radians(90), 0, 0)),
    ]
    assets.append(_finish_obj("P3_SmokeGrenade_LOD0", sg_parts, col))

    # 15. Stun grenade
    st_parts = [
        _add_cyl("st_body", 0.022, 0.118, (0, 0, 0.059), M_DARK_STEEL, 12, 0.002),
        _add_cyl("st_hex_b", 0.026, 0.020, (0, 0, 0.012), M_BRASS, 6, 0.002),
        _add_cyl("st_hex_t", 0.026, 0.020, (0, 0, 0.106), M_BRASS, 6, 0.002),
        _add_cyl("st_band", 0.023, 0.016, (0, 0, 0.062), M_YELLOW_CAP, 12, 0.001),
        _add_cyl("st_fuze", 0.015, 0.024, (0, 0, 0.128), M_DARK_STEEL, 16, 0.002),
        _add_box("st_spoon", (0.015, 0.008, 0.088), (0.028, 0, 0.088), M_DARK_STEEL, 0.002),
        _add_torus("st_ring", 0.013, 0.002, (-0.019, 0, 0.128), M_DARK_STEEL, (math.radians(90), 0, 0)),
    ]
    assets.append(_finish_obj("P3_StunGrenade_LOD0", st_parts, col))

    # 16. Glass bottle
    gb_prof = [(0.032, 0.0), (0.036, 0.012), (0.036, 0.115), (0.028, 0.148), (0.013, 0.180), (0.013, 0.228), (0.016, 0.236)]
    gb_parts = [
        _add_lathe("gb_body", gb_prof, 24, (0, 0, 0), M_GLASS_GRN),
        _add_cyl("gb_label", 0.0366, 0.058, (0, 0, 0.068), M_CREAM_LABEL, 24, 0.001),
        _add_cyl("gb_cork", 0.011, 0.018, (0, 0, 0.240), M_KRAFT, 16, 0.002),
    ]
    assets.append(_finish_obj("P3_GlassBottle_LOD0", gb_parts, col))

    # 17. Tin decoy
    td_parts = [
        _add_cyl("td_can", 0.037, 0.098, (0, 0, 0.049), M_TIN_RUST, 24, 0.002),
        _add_torus("td_rib1", 0.0375, 0.0025, (0, 0, 0.028), M_TIN_RUST),
        _add_torus("td_rib2", 0.0375, 0.0025, (0, 0, 0.050), M_TIN_RUST),
        _add_torus("td_rib3", 0.0375, 0.0025, (0, 0, 0.072), M_TIN_RUST),
        _add_torus("td_wire", 0.024, 0.0022, (0, 0, 0.112), M_DARK_STEEL, (math.radians(90), 0, 0)),
    ]
    assets.append(_finish_obj("P3_TinDecoy_LOD0", td_parts, col))

    # 18. Chalk stick
    cs_parts = [
        _add_cyl("cs_body", 0.009, 0.092, (0, 0, 0.046), M_CHALK, 8, 0.001, r_top=0.0075),
        _add_cyl("cs_wrap", 0.0095, 0.048, (0, 0, 0.030), M_KRAFT, 8, 0.0005),
    ]
    assets.append(_finish_obj("P3_ChalkStick_LOD0", cs_parts, col))

    # 19. Road flare
    rf_parts = [
        _add_cyl("rf_body", 0.020, 0.210, (0, 0, 0.105), M_RESCUE_RED, 20, 0.002),
        _add_cyl("rf_stripe", 0.0205, 0.034, (0, 0, 0.115), M_RESCUE_ORG, 20, 0.001),
        _add_cyl("rf_cap", 0.022, 0.032, (0, 0, 0.218), M_DARK_STEEL, 20, 0.002),
        _add_cyl("rf_collar", 0.023, 0.012, (0, 0, 0.185), M_BRASS, 20, 0.001),
    ]
    assets.append(_finish_obj("P3_RoadFlare_LOD0", rf_parts, col))

    return assets


def main() -> None:
    assets = build_all()
    scene = bpy.context.scene

    # Arrange on a neat 3-row studio display grid for lineup render
    # Row 0 (back, y=0.35): Medical (6)
    # Row 1 (mid,  y=0.00): Food & Utility (6)
    # Row 2 (front, y=-0.35): Throwables (7)
    positions: list[tuple[float, float]] = []
    for i in range(6):
        positions.append((-0.75 + i * 0.30, 0.35))
    for i in range(6):
        positions.append((-0.75 + i * 0.30, 0.00))
    for i in range(7):
        positions.append((-0.90 + i * 0.30, -0.35))

    # Export each asset isolated at origin BEFORE laying out for lineup render
    exported_info = []
    for obj in assets:
        bpy.ops.object.select_all(action="DESELECT")
        obj.location = (0, 0, 0)
        obj.select_set(True)
        bpy.context.view_layer.objects.active = obj
        glb_name = obj.name.replace("_LOD0", "") + ".glb"
        glb_path = EXPORTS_DIR / glb_name
        bpy.ops.export_scene.gltf(
            filepath=str(glb_path),
            use_selection=True,
            export_format="GLB",
            export_yup=True,
            export_texcoords=True,
            export_normals=True,
            export_materials="EXPORT",
        )
        tris = sum(max(0, len(p.vertices) - 2) for p in obj.data.polygons)
        exported_info.append({
            "name": obj.name,
            "glb": str(glb_path.relative_to(REPO_ROOT)),
            "tris": tris,
            "size_kb": round(glb_path.stat().st_size / 1024.0, 1),
        })

    # Place in neat lineup grid for studio renders & master blend
    for obj, (px, py) in zip(assets, positions):
        obj.location = (px, py, 0.0)

    # Studio shadow-receiving floor
    bpy.ops.mesh.primitive_plane_add(size=12.0, location=(0, 0, 0))
    floor = bpy.context.active_object
    floor.name = "STUDIO_Floor"
    fm = bpy.data.materials.new("M_Studio_Floor")
    fm.use_nodes = True
    bsdf = fm.node_tree.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = (0.16, 0.165, 0.17, 1.0)
    bsdf.inputs["Roughness"].default_value = 0.78
    floor.data.materials.append(fm)

    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=str(MASTER_PATH))

    setup_lookdev(scene, "overcast")
    render_view(scene, RENDERS_DIR / "lineup_overview.png", cam_loc=(0.0, -2.55, 1.32), target=(0.0, 0.0, 0.10), lens=30.0, width=1280, height=720, samples=32)
    render_view(scene, RENDERS_DIR / "medical_closeup.png", cam_loc=(-0.15, -0.78, 0.56), target=(0.0, 0.35, 0.06), lens=36.0, width=960, height=540, samples=32)
    render_view(scene, RENDERS_DIR / "utility_closeup.png", cam_loc=(0.62, -0.92, 0.56), target=(0.25, 0.0, 0.14), lens=45.0, width=960, height=540, samples=32)
    render_view(scene, RENDERS_DIR / "throwables_closeup.png", cam_loc=(0.0, -1.08, 0.36), target=(0.0, -0.35, 0.08), lens=45.0, width=960, height=540, samples=32)

    make_contact_sheet(
        [
            ("ALL 19 PHASE 3 ITEMS", RENDERS_DIR / "lineup_overview.png"),
            ("MEDICAL (6)", RENDERS_DIR / "medical_closeup.png"),
            ("FOOD & UTILITY (6)", RENDERS_DIR / "utility_closeup.png"),
            ("THROWABLES (7)", RENDERS_DIR / "throwables_closeup.png"),
        ],
        RENDERS_DIR / "phase03_contact_sheet.png",
        cols=2,
        tile_w=640,
        tile_h=360,
        title="PHASE 3 — 19 Consumables, Throwables & Pickups (CC0 PBR, Isolated GLBs)",
    )

    MANIFEST_PATH.write_text(json.dumps({"count": len(exported_info), "items": exported_info}, indent=2) + "\n")
    print(f"PHASE 3 BUILD COMPLETE: {len(exported_info)} isolated GLBs exported")


if __name__ == "__main__":
    main()
