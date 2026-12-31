#!/usr/bin/env python3
"""Shared AAA Blender 4.x/5.x toolkit for Phase 12 Second Bell Districts A & B assets.

Provides:
- Complete image-backed PBR material palette (wraps p78 CC0 materials + custom Phase 12 maps/signs/decals)
- High-detail architectural & mechanical bmesh builders (I-beams, trusses, ducts, curved fans, louvers,
  catenaries, chains, spoked wheels, fluted PA horns, beveled furniture, hanging fabric, grates, ladders)
- Clean glTF 2.0 export + binary GLB inspection stats JSON + 4-angle Cycles OIDN contact sheet rendering
"""
from __future__ import annotations

import json
import math
import random
import struct
import sys
from pathlib import Path
from typing import Dict, List, Optional, Sequence, Tuple

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector
from PIL import Image, ImageDraw, ImageFont

REPO_ROOT = Path(__file__).resolve().parents[3]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from blender.pipeline.p78_geom import (
    bm_box,
    bm_cyl,
    bm_detailed_window,
    bm_loft,
    bm_pitched_shingle_roof,
    bm_prism_gable,
    bm_staircase,
    bm_torus as _p78_bm_torus,
    bm_tube as _p78_bm_tube,
    box_uv,
    clear_scene,
    ensure_node_tree,
    finalize_bm,
    get_col,
    tri_count,
)


def bm_torus(bm, center, major_r, minor_r, major_seg=24, minor_seg=10, rot=(0.0, 0.0, 0.0), mat_idx=0, smooth=True):
    return _p78_bm_torus(bm, center, major_r, minor_r, major_seg=major_seg, minor_seg=minor_seg, rot=rot, mat_idx=mat_idx)


def bm_tube(bm, points, radii, segments=12, mat_idx=0, cap_ends=True, scale_xy=(1.0, 1.0), smooth=True, uv_layer=None, uv_v_scale=1.0):
    if isinstance(radii, (int, float)):
        radii_seq = [float(radii)] * len(points)
    else:
        radii_seq = list(radii)
    return _p78_bm_tube(bm, points, radii_seq, segments=segments, mat_idx=mat_idx, cap_ends=cap_ends, scale_xy=scale_xy, smooth=smooth, uv_layer=uv_layer, uv_v_scale=uv_v_scale)
from blender.pipeline.p78_materials import (
    _load_img,
    _srgb_lin,
    build_p7_material_palette,
    build_p8_material_palette,
    make_alpha_foliage_mat,
    make_cc0_pbr,
    make_glass_mat,
    make_image_card_mat,
)
from blender.pipeline.p78_render import aim_at, configure_cycles, setup_hdri_look

TEX12_DIR = REPO_ROOT / "blender" / "textures" / "phase12"
EXPORTS_12 = REPO_ROOT / "blender" / "exports" / "phase12_ab_assets"
MASTERS_12 = REPO_ROOT / "blender" / "masters" / "phase12_ab_assets"
RENDERS_12 = REPO_ROOT / "blender" / "renders" / "phase12_ab_assets"
for _d in (EXPORTS_12, MASTERS_12, RENDERS_12):
    _d.mkdir(parents=True, exist_ok=True)


def make_phase12_pbr(
    name: str,
    prefix: str,
    metallic: float = 0.0,
    normal_strength: float = 1.25,
    coat: float = 0.0,
    sheen: float = 0.0,
    uv_scale: Tuple[float, float] = (1.0, 1.0),
    rough_mult: float = 1.0,
    alpha_blend: bool = False,
) -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name=name)
    nt = ensure_node_tree(mat)
    nodes, links = nt.nodes, nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    out.location = (640, 0)
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.location = (300, 0)
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    tc = nodes.new("ShaderNodeTexCoord")
    mp = nodes.new("ShaderNodeMapping")
    mp.inputs["Scale"].default_value = (uv_scale[0], uv_scale[1], 1.0)
    links.new(tc.outputs["UV"], mp.inputs["Vector"])

    p_diff = TEX12_DIR / f"{prefix}_diff.png"
    p_rgh = TEX12_DIR / f"{prefix}_rough.png"
    p_nor = TEX12_DIR / f"{prefix}_nor.png"

    if p_diff.exists():
        td = nodes.new("ShaderNodeTexImage")
        td.image = _load_img(p_diff, "sRGB")
        links.new(mp.outputs["Vector"], td.inputs["Vector"])
        links.new(td.outputs["Color"], bsdf.inputs["Base Color"])
        if alpha_blend:
            links.new(td.outputs["Alpha"], bsdf.inputs["Alpha"])
            mat.blend_method = "CLIP" if hasattr(mat, "blend_method") else "OPAQUE"

    if p_rgh.exists():
        tr = nodes.new("ShaderNodeTexImage")
        tr.image = _load_img(p_rgh, "Non-Color")
        links.new(mp.outputs["Vector"], tr.inputs["Vector"])
        if abs(rough_mult - 1.0) > 0.02:
            mm = nodes.new("ShaderNodeMath")
            mm.operation = "MULTIPLY"
            mm.use_clamp = True
            mm.inputs[1].default_value = rough_mult
            links.new(tr.outputs["Color"], mm.inputs[0])
            links.new(mm.outputs["Value"], bsdf.inputs["Roughness"])
        else:
            links.new(tr.outputs["Color"], bsdf.inputs["Roughness"])
    else:
        bsdf.inputs["Roughness"].default_value = 0.6

    if p_nor.exists():
        tn = nodes.new("ShaderNodeTexImage")
        tn.image = _load_img(p_nor, "Non-Color")
        links.new(mp.outputs["Vector"], tn.inputs["Vector"])
        nm = nodes.new("ShaderNodeNormalMap")
        nm.inputs["Strength"].default_value = normal_strength
        links.new(tn.outputs["Color"], nm.inputs["Color"])
        links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])

    bsdf.inputs["Metallic"].default_value = metallic
    if "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = coat
    if "Sheen Weight" in bsdf.inputs:
        bsdf.inputs["Sheen Weight"].default_value = sheen
    return mat


def make_emissive_textured(name: str, hex_col: int, strength: float = 4.0) -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = make_phase12_pbr(name, "gunmetal_dark", metallic=0.0, normal_strength=0.4)
    nt = ensure_node_tree(mat)
    bsdf = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Emission Color"].default_value = _srgb_lin(hex_col)
    bsdf.inputs["Emission Strength"].default_value = strength
    return mat


def make_decal_mat(name: str, png_name: str, roughness: float = 0.85, alpha_clip: bool = False) -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    path = TEX12_DIR / png_name
    mat = bpy.data.materials.new(name=name)
    nt = ensure_node_tree(mat)
    nodes, links = nt.nodes, nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    bsdf.inputs["Roughness"].default_value = roughness
    if path.exists():
        tex = nodes.new("ShaderNodeTexImage")
        tex.image = _load_img(path, "sRGB")
        tex.extension = "CLIP"
        links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
        if alpha_clip:
            links.new(tex.outputs["Alpha"], bsdf.inputs["Alpha"])
            if hasattr(mat, "blend_method"):
                mat.blend_method = "BLEND"
    return mat


def build_ab_palette() -> Dict[str, bpy.types.Material]:
    p = {}
    p.update(build_p7_material_palette())
    p.update({
        "p8_" + k: v for k, v in build_p8_material_palette().items()
    })
    # Image-backed metals (replace flat solid brass/copper!)
    p["brass"] = make_phase12_pbr("AB_Brass_Aged", "brass_aged", metallic=0.88, normal_strength=0.28, rough_mult=1.22)
    p["copper"] = make_phase12_pbr("AB_Copper_Aged", "copper_aged", metallic=0.86, normal_strength=0.35, rough_mult=1.18)
    p["copper_patina"] = make_phase12_pbr("AB_Copper_Patina", "copper_patina", metallic=0.52, normal_strength=0.65)
    p["gunmetal"] = make_phase12_pbr("AB_Gunmetal_Dark", "gunmetal_dark", metallic=0.86, normal_strength=0.45)
    p["hazard_stripe"] = make_phase12_pbr("AB_Hazard_Stripe", "hazard_stripe", metallic=0.10, normal_strength=0.55)
    p["snow"] = make_phase12_pbr("AB_Snow_Frost", "snow_frost", metallic=0.0, normal_strength=0.75, sheen=0.25, rough_mult=1.12)
    p["charred_bark"] = make_phase12_pbr("AB_Charred_Bark", "charred_bark", metallic=0.0, normal_strength=1.6)
    p["scorched_ash"] = make_phase12_pbr("AB_Scorched_Ash", "scorched_ash", metallic=0.0, normal_strength=1.2)
    p["plum_quilted"] = make_phase12_pbr("AB_Plum_Quilted", "plum_quilted", metallic=0.0, normal_strength=1.4, sheen=0.45)
    p["amber_resin"] = make_phase12_pbr("AB_Amber_Resin", "amber_resin", metallic=0.0, normal_strength=0.18, coat=0.95, rough_mult=0.45)
    p["amber_resin_trans"] = make_glass_mat("AB_Amber_Resin_Trans", 0xC86B14, roughness=0.08, dirty=False, warm_lit=False)
    p["resin_drip"] = make_cc0_pbr("AB_Resin_Drip_Gloss", "plaster", tint_hex=0xEAE2CC, tint_mix=0.90, uv_scale=(2.0, 2.0), normal_strength=0.12, rough_mult=0.22, coat=1.0)
    p["stock_walnut"] = make_phase12_pbr("AB_Stock_Walnut", "stock_walnut", metallic=0.0, normal_strength=0.45, coat=0.18)
    p["webbing_olive"] = make_phase12_pbr("AB_Webbing_Olive", "webbing_olive", metallic=0.0, normal_strength=1.0, sheen=0.45)
    p["corduroy_muted"] = make_phase12_pbr("AB_Corduroy_Muted", "corduroy_muted", metallic=0.0, normal_strength=1.1, sheen=0.55)
    p["leather_saddle"] = make_phase12_pbr("AB_Leather_Saddle", "leather_saddle", metallic=0.0, normal_strength=0.75, coat=0.12)
    p["pa_horn_enamel"] = make_phase12_pbr("AB_PA_Horn_Enamel", "pa_horn_enamel", metallic=0.35, normal_strength=0.45, coat=0.15)
    p["gunmetal_brushed"] = make_phase12_pbr("AB_Gunmetal_Brushed", "gunmetal_brushed", metallic=0.88, normal_strength=0.22)
    p["felt_green"] = make_phase12_pbr("AB_Felt_Faded_Green", "felt_faded_green", metallic=0.0, normal_strength=0.8, sheen=0.65)
    p["cream_lining"] = make_phase12_pbr("AB_Cream_Lining", "cream_lining", metallic=0.0, normal_strength=0.7, sheen=0.55)
    p["chalk_dust"] = make_phase12_pbr("AB_Chalk_Dust", "chalk_dust_floor", metallic=0.0, normal_strength=0.8)
    p["ochre_fin"] = make_phase12_pbr("AB_Ochre_Fin", "ochre_fin", metallic=0.0, normal_strength=0.6)
    p["leather_dark"] = make_cc0_pbr("AB_Leather_Dark", "leather_dark", uv_scale=(1.6, 1.6), rough_mult=1.12)
    p["leather_tan"] = make_cc0_pbr("AB_Leather_Tan", "leather_tan", uv_scale=(1.6, 1.6), rough_mult=1.08)
    p["fabric_denim"] = make_cc0_pbr("AB_Fabric_Denim", "fabric_denim", uv_scale=(1.8, 1.8), sheen=0.4)
    p["fabric_knit"] = make_cc0_pbr("AB_Fabric_Knit", "fabric_knit", uv_scale=(2.0, 2.0), sheen=0.5)
    p["rubber"] = make_cc0_pbr("AB_Rubber", "rubber", uv_scale=(1.4, 1.4), rough_mult=1.18)
    p["rock_cliff"] = make_cc0_pbr("AB_Rock_Cliff", "rock_cliff", uv_scale=(0.35, 0.35), normal_strength=1.45)
    p["bark_pine"] = make_cc0_pbr("AB_Bark_Pine", "bark_pine", uv_scale=(1.0, 1.0), normal_strength=1.45)
    p["frosted_glass"] = make_glass_mat("AB_Glass_Frosted", 0xC8B288, roughness=0.42, dirty=True, warm_lit=True)
    p["amber_glass"] = make_glass_mat("AB_Glass_Amber", 0x8A5A28, roughness=0.08, dirty=True, warm_lit=False)
    p["mirror_glass"] = make_phase12_pbr("AB_Mirror_Silver", "gunmetal_dark", metallic=0.98, normal_strength=0.05, rough_mult=0.14, coat=1.0)
    p["beacon_red"] = make_emissive_textured("AB_Beacon_Red", 0xE63828, strength=6.5)
    p["lamp_warm"] = make_emissive_textured("AB_Lamp_Warm", 0xF5BE72, strength=5.0)
    p["lamp_cool"] = make_emissive_textured("AB_Lamp_Cool", 0xB8D8EE, strength=3.6)
    p["red_thread"] = make_cc0_pbr("AB_Red_Thread", "plaster", tint_hex=0xB82420, tint_mix=0.92, uv_scale=(2.5, 2.5), rough_mult=1.1, sheen=0.5)
    p["white_ribbon"] = make_cc0_pbr("AB_White_Ribbon", "plaster", tint_hex=0xEBE7DC, tint_mix=0.88, uv_scale=(2.5, 2.5), rough_mult=1.1, sheen=0.5)
    p["curtain_teal"] = make_cc0_pbr("AB_Curtain_Teal", "plaster", tint_hex=0x3E746C, tint_mix=0.88, uv_scale=(1.6, 1.6), rough_mult=1.15, sheen=0.55)
    p["reeds_card"] = make_alpha_foliage_mat("AB_Reeds_Cattails", TEX12_DIR / "reeds_cattails_card.png", roughness=0.68, subsurface=0.22, alpha_clip=0.35)
    p["g07_card"] = make_alpha_foliage_mat("AB_G07_AltVeg", TEX12_DIR / "g07_alt_vegetation_card.png", roughness=0.64, subsurface=0.25, alpha_clip=0.35)
    p["decal_chalk_scuff"] = make_decal_mat("AB_Decal_Chalk_Scuff", "decal_chalk_scuff.png", roughness=0.96, alpha_clip=True)
    p["decal_empty_recess"] = make_decal_mat("AB_Decal_Empty_Recess", "decal_empty_recess.png", roughness=0.92, alpha_clip=True)
    p["studio_floor"] = make_cc0_pbr("AB_Studio_Floor", "concrete", tint_hex=0x5A5E62, tint_mix=0.62, uv_scale=(0.25, 0.25), normal_strength=0.45, rough_mult=1.35)
    p["note_roofer"] = make_decal_mat("AB_Note_Roofer", "note_roofer_apology.png", roughness=0.85)
    p["s20_wave1"] = make_decal_mat("AB_S20_Wave1", "s20_waveform_card_1.png", roughness=0.78)
    p["s20_wave2"] = make_decal_mat("AB_S20_Wave2", "s20_waveform_card_2.png", roughness=0.78)
    p["canvas_b04"] = make_decal_mat("AB_Canvas_B04_Deer", "canvas_b04_deer.png", roughness=0.82)
    p["b06_slate"] = make_decal_mat("AB_B06_Scorched_Slate", "b06_scorched_slate.png", roughness=0.88)
    p["b2_map"] = make_decal_mat("AB_B2_Map_Case", "b2_map_case.png", roughness=0.30)
    p["ic64_plate"] = make_decal_mat("AB_IC64_RangePlate", "ic64_range_plate.png", roughness=0.32)
    for k in ("a1_extractor", "a2_gallery", "a3_shelter", "a4_listening", "a5_fan_hut",
              "b1_chair", "b2_lookout", "b3_studio", "b4_firebreak", "b5_needle_hut", "return_arrow"):
        p[f"sign_{k}"] = make_decal_mat(f"AB_Sign_{k}", f"sign_{k}.png", roughness=0.55)
    for lbl in ("1", "2", "3", "A4", "B3"):
        p[f"horn_num_{lbl}"] = make_decal_mat(f"AB_HornNum_{lbl}", f"horn_num_{lbl}.png", roughness=0.55)
    return p


# ---------------------------------------------------------------------------
# High-Detail Architectural & Mechanical BMesh Helpers
# ---------------------------------------------------------------------------

def bm_ibeam(bm: bmesh.types.BMesh, p0: Sequence[float], p1: Sequence[float], h: float = 0.28, w: float = 0.16, t: float = 0.025, mat_idx: int = 0) -> None:
    v0, v1 = Vector(p0), Vector(p1)
    d = v1 - v0
    L = d.length
    if L < 1e-4:
        return
    mid = (v0 + v1) * 0.5
    q = Vector((0, 0, 1)).rotation_difference(d.normalized())
    rot = q.to_euler("XYZ")
    xf = Matrix.Translation(mid) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    parts = [
        ((0, 0, 0), (w, t, L)),  # web
        ((0, h * 0.5 - t * 0.5, 0), (w, t, L)),  # wait keep flanges perpendicular
    ]
    # Build in local space: web along X=0, Y in [-h/2,h/2], Z along beam
    for loc, sz in (
        ((0.0, 0.0, 0.0), (t, h - 2 * t, L)),
        ((0.0, h * 0.5 - t * 0.5, 0.0), (w, t, L)),
        ((0.0, -h * 0.5 + t * 0.5, 0.0), (w, t, L)),
    ):
        before = set(bm.verts)
        bf = set(bm.faces)
        res = bmesh.ops.create_cube(bm, size=1.0)
        bmesh.ops.transform(bm, matrix=Matrix.Diagonal((sz[0], sz[1], sz[2], 1.0)), verts=res["verts"])
        edges = list({e for v in res["verts"] for e in v.link_edges})
        bmesh.ops.bevel(bm, geom=edges, offset=min(0.004, t * 0.18), segments=1, affect="EDGES", clamp_overlap=True)
        nv = [v for v in bm.verts if v not in before]
        nf = [f for f in bm.faces if f not in bf]
        bmesh.ops.transform(bm, matrix=xf @ Matrix.Translation(Vector(loc)), verts=nv)
        for f in nf:
            f.material_index = mat_idx


def bm_strut(bm: bmesh.types.BMesh, p0: Sequence[float], p1: Sequence[float], r: float = 0.04, segs: int = 8, mat_idx: int = 0) -> None:
    v0, v1 = Vector(p0), Vector(p1)
    d = v1 - v0
    L = d.length
    if L < 1e-4:
        return
    mid = (v0 + v1) * 0.5
    rot = Vector((0, 0, 1)).rotation_difference(d.normalized()).to_euler("XYZ")
    bm_cyl(bm, mid, r, r, L, segments=segs, rot=rot, mat_idx=mat_idx, smooth=(segs >= 10))


def bm_catenary(bm: bmesh.types.BMesh, p0: Sequence[float], p1: Sequence[float], sag: float = 0.6, r: float = 0.025, steps: int = 16, mat_idx: int = 0) -> None:
    v0, v1 = Vector(p0), Vector(p1)
    pts = []
    for i in range(steps + 1):
        t = i / steps
        p = v0.lerp(v1, t)
        p.z -= 4.0 * sag * t * (1.0 - t)
        pts.append(p)
    bm_tube(bm, pts, r, segments=8, mat_idx=mat_idx, smooth=True)


def bm_corrugated_panel(bm: bmesh.types.BMesh, center: Sequence[float], width: float, height: float, rot: Sequence[float] = (0, 0, 0), ribs: int = 14, depth: float = 0.04, thickness: float = 0.018, mat_idx: int = 0) -> None:
    # Real geometric corrugated sheet (not a flat box!)
    xf = Matrix.Translation(Vector(center)) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    hw, hh = width * 0.5, height * 0.5
    cols = ribs * 2 + 1
    before_f = set(bm.faces)
    front_b, front_t, back_b, back_t = [], [], [], []
    for i in range(cols):
        x = -hw + (i / max(1, cols - 1)) * width
        y = depth * 0.5 if (i % 2 == 0) else -depth * 0.5
        front_b.append(bm.verts.new(xf @ Vector((x, y - thickness * 0.5, -hh))))
        front_t.append(bm.verts.new(xf @ Vector((x, y - thickness * 0.5, hh))))
        back_b.append(bm.verts.new(xf @ Vector((x, y + thickness * 0.5, -hh))))
        back_t.append(bm.verts.new(xf @ Vector((x, y + thickness * 0.5, hh))))
    for i in range(cols - 1):
        bm.faces.new((front_b[i], front_b[i + 1], front_t[i + 1], front_t[i]))
        bm.faces.new((back_b[i + 1], back_b[i], back_t[i], back_t[i + 1]))
        bm.faces.new((front_t[i], front_t[i + 1], back_t[i + 1], back_t[i]))
        bm.faces.new((back_b[i], back_b[i + 1], front_b[i + 1], front_b[i]))
    bm.faces.new((back_b[0], front_b[0], front_t[0], back_t[0]))
    bm.faces.new((front_b[-1], back_b[-1], back_t[-1], front_t[-1]))
    for f in bm.faces:
        if f not in before_f:
            f.material_index = mat_idx


def bm_corrugated_roof(bm: bmesh.types.BMesh, center: Sequence[float], width_x: float, depth_y: float, pitch_x: float = 0.0, pitch_y: float = 0.0, ribs: int = 18, depth: float = 0.06, thickness: float = 0.022, mat_idx: int = 0) -> None:
    """Guaranteed HORIZONTAL/pitched corrugated roof sheet: width along X, depth along Y, corrugations run along Y."""
    # NOTE: In Euler XYZ, local X = width_x, local Z = depth_y, local Y = sheet normal.
    # X = pi/2 lays the sheet flat with height running along world +Y.
    # Adding pitch_y around X pitches front-to-back along Y; adding pitch_x tilts side-to-side around world Y (local Z after X=pi/2).
    bm_corrugated_panel(
        bm, center, width=width_x, height=depth_y,
        rot=(math.pi * 0.5 + pitch_y, pitch_x, 0.0),
        ribs=ribs, depth=depth, thickness=thickness, mat_idx=mat_idx,
    )


def bm_railing(bm: bmesh.types.BMesh, p0: Sequence[float], p1: Sequence[float], height: float = 1.08, posts: int = 4, mat_idx: int = 0) -> None:
    v0, v1 = Vector(p0), Vector(p1)
    for z in (height, height * 0.52, 0.10):
        bm_strut(bm, (v0.x, v0.y, v0.z + z), (v1.x, v1.y, v1.z + z), r=0.024 if z > 0.9 else 0.018, segs=8, mat_idx=mat_idx)
    for i in range(max(2, posts)):
        t = i / max(1, posts - 1)
        p = v0.lerp(v1, t)
        bm_strut(bm, p, (p.x, p.y, p.z + height), r=0.026, segs=8, mat_idx=mat_idx)


def bm_ladder(bm: bmesh.types.BMesh, base: Sequence[float], height: float, width: float = 0.48, rot_z: float = 0.0, mat_idx: int = 0) -> None:
    xf = Matrix.Translation(Vector(base)) @ Euler((0, 0, rot_z), "XYZ").to_matrix().to_4x4()
    hw = width * 0.5
    for sx in (-hw, hw):
        bm_strut(bm, xf @ Vector((sx, 0, 0)), xf @ Vector((sx, 0, height)), r=0.024, segs=8, mat_idx=mat_idx)
    n = max(3, int(height / 0.30))
    for i in range(1, n):
        z = (i / n) * height
        bm_strut(bm, xf @ Vector((-hw, 0, z)), xf @ Vector((hw, 0, z)), r=0.014, segs=8, mat_idx=mat_idx)


def bm_fan_assembly(bm: bmesh.types.BMesh, center: Sequence[float], radius: float = 1.45, depth: float = 0.95, blades: int = 7, rot: Sequence[float] = (0, 0, 0), mat_housing: int = 0, mat_blade: int = 1, mat_accent: int = 2) -> None:
    xf = Matrix.Translation(Vector(center)) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    segs = 28
    ri, ro = radius * 0.90, radius * 1.04
    hd = depth * 0.5
    profile = [(ro, -hd), (ro, hd), (ri * 1.03, hd), (ri, hd * 0.7), (ri, -hd * 0.7), (ri * 1.03, -hd)]
    rings = []
    for px, pz in profile:
        ring = []
        for s in range(segs):
            a = math.tau * s / segs
            ring.append(bm.verts.new(xf @ Vector((math.cos(a) * px, math.sin(a) * px, pz))))
        rings.append(ring)
    for k in range(len(rings)):
        r0 = rings[k]
        r1 = rings[(k + 1) % len(rings)]
        for s in range(segs):
            sn = (s + 1) % segs
            f = bm.faces.new((r0[s], r0[sn], r1[sn], r1[s]))
            f.material_index = mat_housing
            f.smooth = True
    for fz in (-hd, hd):
        for s in range(16):
            a = math.tau * s / 16
            bp = xf @ Vector((math.cos(a) * (ro - 0.03), math.sin(a) * (ro - 0.03), fz))
            bm_cyl(bm, bp, 0.025, 0.025, 0.04, segments=6, rot=rot, mat_idx=mat_accent)
    bm_cyl(bm, xf @ Vector((0, 0, 0)), radius * 0.24, radius * 0.24, depth * 0.45, segments=18, rot=rot, mat_idx=mat_housing, smooth=True)
    bm_cyl(bm, xf @ Vector((0, 0, depth * 0.28)), radius * 0.22, 0.04, depth * 0.24, segments=18, rot=rot, mat_idx=mat_accent, smooth=True)
    for i in range(blades):
        a = math.tau * i / blades
        bxf = xf @ Euler((0, 0, a), "XYZ").to_matrix().to_4x4() @ Matrix.Translation((radius * 0.56, 0, 0)) @ Euler((0.46, 0, 0), "XYZ").to_matrix().to_4x4()
        before = set(bm.verts)
        bf = set(bm.faces)
        res = bmesh.ops.create_cube(bm, size=1.0)
        bmesh.ops.transform(bm, matrix=Matrix.Diagonal((radius * 0.68, radius * 0.22, 0.035, 1.0)), verts=res["verts"])
        bmesh.ops.bevel(bm, geom=list({e for v in res["verts"] for e in v.link_edges}), offset=0.012, segments=2, affect="EDGES", clamp_overlap=True)
        nv = [v for v in bm.verts if v not in before]
        nf = [f for f in bm.faces if f not in bf]
        bmesh.ops.transform(bm, matrix=bxf, verts=nv)
        for f in nf:
            f.material_index = mat_blade
            f.smooth = True
    for s in range(4):
        a = math.tau * s / 4 + 0.39
        p0 = xf @ Vector((-math.cos(a) * ri, -math.sin(a) * ri, hd * 0.85))
        p1 = xf @ Vector((math.cos(a) * ri, math.sin(a) * ri, hd * 0.85))
        bm_strut(bm, p0, p1, r=0.022, segs=8, mat_idx=mat_housing)


def bm_pa_horn_flare(bm: bmesh.types.BMesh, base: Sequence[float], aim_rot: Sequence[float], length: float = 0.72, mouth_r: float = 0.36, mat_body: int = 0, mat_dark: int = 1, mat_bracket: int = 2) -> None:
    xf = Matrix.Translation(Vector(base)) @ Euler(aim_rot, "XYZ").to_matrix().to_4x4()
    segs = 24
    radii = [
        (0.0, 0.09), (0.14 * length, 0.10), (0.34 * length, 0.14),
        (0.58 * length, 0.21), (0.82 * length, 0.30), (length, mouth_r),
        (length, mouth_r - 0.028), (0.82 * length, 0.275), (0.58 * length, 0.185),
        (0.30 * length, 0.11),
    ]
    rings = []
    for y, r in radii:
        ring = []
        for s in range(segs):
            a = math.tau * s / segs
            ring.append(bm.verts.new(xf @ Vector((math.cos(a) * r, y, math.sin(a) * r))))
        rings.append(ring)
    for k in range(len(rings) - 1):
        for s in range(segs):
            sn = (s + 1) % segs
            f = bm.faces.new((rings[k][s], rings[k][sn], rings[k + 1][sn], rings[k + 1][s]))
            f.material_index = mat_body if k < 6 else mat_dark
            f.smooth = True
    f_back = bm.faces.new(list(reversed(rings[0])))
    f_back.material_index = mat_dark
    f_in = bm.faces.new(rings[-1])
    f_in.material_index = mat_dark
    bm_cyl_xf(bm, xf, (0, -0.10, 0), 0.11, 0.10, 0.20, segments=18, rot=(math.pi / 2, 0, 0), mat_idx=mat_bracket, smooth=True)
    bm_cyl_xf(bm, xf, (0, 0.44 * length, 0), 0.072, 0.025, 0.22, segments=16, rot=(math.pi / 2, 0, 0), mat_idx=mat_dark, smooth=True)


def bm_cyl_xf(bm: bmesh.types.BMesh, xf: Matrix, center, r1: float, r2: float, depth: float, segments: int = 16, rot=(0, 0, 0), mat_idx: int = 0, smooth: bool = True):
    before_v = set(bm.verts)
    before_f = set(bm.faces)
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=segments, radius1=r1, radius2=r2, depth=depth)
    lxf = xf @ Matrix.Translation(Vector(center)) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    for v in bm.verts:
        if v not in before_v:
            v.co = lxf @ v.co
    for f in bm.faces:
        if f not in before_f:
            f.material_index = mat_idx
            f.smooth = smooth


def bm_chain(bm: bmesh.types.BMesh, pts: Sequence[Sequence[float]], link_len: float = 0.14, link_r: float = 0.016, mat_idx: int = 0) -> None:
    vecs = [Vector(p) for p in pts]
    toggle = 0
    for i in range(len(vecs) - 1):
        a, b = vecs[i], vecs[i + 1]
        d = b - a
        seg_l = d.length
        if seg_l < 1e-4:
            continue
        t = 0.0
        step = link_len * 0.62
        while t < seg_l:
            p = a.lerp(b, t / seg_l)
            q = Vector((0, 0, 1)).rotation_difference(d.normalized())
            spin = Euler((0, 0, math.pi * 0.5 if toggle % 2 else 0.0), "XYZ").to_quaternion()
            bm_torus(bm, p, major_r=link_len * 0.44, minor_r=link_r, major_seg=12, minor_seg=6, rot=(q @ spin).to_euler("XYZ"), mat_idx=mat_idx)
            t += step
            toggle += 1


def bm_ribbon_draped(bm: bmesh.types.BMesh, top: Sequence[float], length: float = 1.6, width: float = 0.16, sway: float = 0.28, pull_y: float = 0.0, seed: int = 1, mat_idx: int = 0) -> None:
    """Thin tattered cloth ribbon pulled inward by airflow, with split frayed tail strips."""
    rng = random.Random(seed)
    tx, ty, tz = top
    segs = 12
    hw = width * 0.5
    thick = 0.0025
    rows_f, rows_b = [], []
    for i in range(segs + 1):
        t = i / segs
        w = hw * (1.0 - 0.18 * t)
        sx = math.sin(t * 5.2 + seed) * sway * (t ** 1.15)
        sy = pull_y * (t ** 1.35) + math.cos(t * 3.8 + seed) * sway * 0.35 * t
        twist = math.sin(t * 4.0 + seed) * 0.55 * t
        ct, st = math.cos(twist), math.sin(twist)
        z = tz - t * length
        lx, ly = -w * ct, -w * st
        rx, ry = w * ct, w * st
        rows_f.append((bm.verts.new((tx + sx + lx, ty + sy + ly - thick, z)), bm.verts.new((tx + sx + rx, ty + sy + ry - thick, z))))
        rows_b.append((bm.verts.new((tx + sx + lx, ty + sy + ly + thick, z)), bm.verts.new((tx + sx + rx, ty + sy + ry + thick, z))))
    for i in range(segs):
        bm.faces.new((rows_f[i][0], rows_f[i][1], rows_f[i + 1][1], rows_f[i + 1][0])).material_index = mat_idx
        bm.faces.new((rows_b[i][1], rows_b[i][0], rows_b[i + 1][0], rows_b[i + 1][1])).material_index = mat_idx
        bm.faces.new((rows_f[i][0], rows_b[i][0], rows_b[i + 1][0], rows_f[i + 1][0])).material_index = mat_idx
        bm.faces.new((rows_b[i][1], rows_f[i][1], rows_f[i + 1][1], rows_b[i + 1][1])).material_index = mat_idx
    bm.faces.new((rows_f[0][0], rows_b[0][0], rows_b[0][1], rows_f[0][1])).material_index = mat_idx
    bm.faces.new((rows_f[-1][1], rows_b[-1][1], rows_b[-1][0], rows_f[-1][0])).material_index = mat_idx
    # 3 thin split frayed tail shreds dangling from ribbon tip
    base_mid = rows_f[-1][0].co.lerp(rows_f[-1][1].co, 0.5)
    for fi in (-1, 0, 1):
        fl = length * (0.20 + rng.random() * 0.14)
        fx = base_mid.x + fi * width * 0.34
        fy = base_mid.y + pull_y * 0.12
        fz = base_mid.z
        bm_box(bm, (fx + fi * 0.025, fy, fz - fl * 0.5), (width * 0.22, 0.004, fl), rot=(0.25, fi * 0.18, rng.uniform(-0.3, 0.3)), bevel=0.0, segments=0, mat_idx=mat_idx)


def bm_curtain_drape(bm: bmesh.types.BMesh, center: Sequence[float], width: float = 2.0, height: float = 2.2, rot_z: float = 0.0, folds: int = 7, mat_idx: int = 0) -> None:
    xf = Matrix.Translation(Vector(center)) @ Euler((0, 0, rot_z), "XYZ").to_matrix().to_4x4()
    nx, nz = folds * 2 + 1, 10
    hw, hh = width * 0.5, height * 0.5
    fg, bg = [], []
    for iz in range(nz + 1):
        vz = -hh + (iz / nz) * height
        rf, rb = [], []
        for ix in range(nx):
            t = ix / (nx - 1)
            vx = -hw + t * width
            amp = 0.085 * (0.30 + 0.70 * (1.0 - iz / nz))
            vy = math.sin(t * folds * math.tau) * amp
            rf.append(bm.verts.new(xf @ Vector((vx, vy - 0.010, vz))))
            rb.append(bm.verts.new(xf @ Vector((vx, vy + 0.010, vz))))
        fg.append(rf)
        bg.append(rb)
    for iz in range(nz):
        for ix in range(nx - 1):
            f1 = bm.faces.new((fg[iz][ix], fg[iz][ix + 1], fg[iz + 1][ix + 1], fg[iz + 1][ix]))
            f2 = bm.faces.new((bg[iz][ix + 1], bg[iz][ix], bg[iz + 1][ix], bg[iz + 1][ix + 1]))
            f1.material_index = mat_idx
            f2.material_index = mat_idx
            f1.smooth = True
            f2.smooth = True
    for ix in range(nx - 1):
        bm.faces.new((fg[0][ix + 1], fg[0][ix], bg[0][ix], bg[0][ix + 1])).material_index = mat_idx
        bm.faces.new((fg[-1][ix], fg[-1][ix + 1], bg[-1][ix + 1], bg[-1][ix])).material_index = mat_idx
    for iz in range(nz):
        bm.faces.new((bg[iz][0], fg[iz][0], fg[iz + 1][0], bg[iz + 1][0])).material_index = mat_idx
        bm.faces.new((fg[iz][-1], bg[iz][-1], bg[iz + 1][-1], fg[iz + 1][-1])).material_index = mat_idx


def bm_card_with_uv(bm: bmesh.types.BMesh, uv_layer, center: Sequence[float], width: float, height: float, rot: Sequence[float] = (0, 0, 0), mat_idx: int = 0, double_sided_thickness: float = 0.016) -> None:
    xf = Matrix.Translation(Vector(center)) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    hw, hh, ht = width * 0.5, height * 0.5, max(0.002, double_sided_thickness * 0.5)
    pts = [(-hw, -ht, -hh), (hw, -ht, -hh), (hw, -ht, hh), (-hw, -ht, hh)]
    vf = [bm.verts.new(xf @ Vector(p)) for p in pts]
    ff = bm.faces.new(vf)
    ff.material_index = mat_idx
    for lp, uv in zip(ff.loops, ((0, 0), (1, 0), (1, 1), (0, 1))):
        lp[uv_layer].uv = uv
    pts_b = [(-hw, ht, -hh), (hw, ht, -hh), (hw, ht, hh), (-hw, ht, hh)]
    vb = [bm.verts.new(xf @ Vector(p)) for p in pts_b]
    fb = bm.faces.new(list(reversed(vb)))
    fb.material_index = mat_idx
    for lp, uv in zip(fb.loops, ((1, 0), (0, 0), (0, 1), (1, 1))):
        lp[uv_layer].uv = uv
    for i in range(4):
        ni = (i + 1) % 4
        fs = bm.faces.new((vf[i], vb[i], vb[ni], vf[ni]))
        fs.material_index = mat_idx


def bm_bunk_bed(bm: bmesh.types.BMesh, center: Sequence[float], rot_z: float = 0.0, mat_frame: int = 0, mat_mattress: int = 1, mat_blanket: int = 2) -> None:
    xf = Matrix.Translation(Vector(center)) @ Euler((0, 0, rot_z), "XYZ").to_matrix().to_4x4()
    w, l, h = 0.96, 2.02, 1.92
    hw, hl = w * 0.5, l * 0.5
    for sx in (-hw, hw):
        for sy in (-hl, hl):
            bm_strut(bm, xf @ Vector((sx, sy, 0)), xf @ Vector((sx, sy, h)), r=0.028, segs=8, mat_idx=mat_frame)
    for bz in (0.42, 1.38):
        for sx in (-hw, hw):
            bm_strut(bm, xf @ Vector((sx, -hl, bz)), xf @ Vector((sx, hl, bz)), r=0.024, segs=8, mat_idx=mat_frame)
        for sy in (-hl, hl):
            bm_strut(bm, xf @ Vector((-hw, sy, bz)), xf @ Vector((hw, sy, bz)), r=0.024, segs=8, mat_idx=mat_frame)
        bm_box_xf(bm, xf, (0, 0, bz + 0.08), (w - 0.06, l - 0.08, 0.14), bevel=0.03, segs=2, mat_idx=mat_mattress, smooth=True)
        bm_box_xf(bm, xf, (0, -l * 0.16, bz + 0.115), (w - 0.04, l * 0.58, 0.16), bevel=0.04, segs=2, mat_idx=mat_blanket, smooth=True)
        bm_box_xf(bm, xf, (0, l * 0.34, bz + 0.19), (w * 0.62, 0.34, 0.10), bevel=0.035, segs=2, mat_idx=mat_mattress, smooth=True)
    bm_strut(bm, xf @ Vector((-hw, -hl, 1.66)), xf @ Vector((-hw, hl, 1.66)), r=0.018, segs=8, mat_idx=mat_frame)
    for lz in (0.42, 0.72, 1.02, 1.32, 1.56):
        bm_strut(bm, xf @ Vector((hw + 0.03, 0.35, lz)), xf @ Vector((hw + 0.03, 0.85, lz)), r=0.014, segs=8, mat_idx=mat_frame)


def bm_work_boot(bm: bmesh.types.BMesh, pos: Sequence[float], rot_z: float = 0.0, mat_leather: int = 0, mat_sole: int = 1, mat_stitch: int = 2, scale: float = 1.0, is_right: bool = False, filled_mat: int = -1) -> None:
    """Anatomical mine work boot with curved toe, heel stack, lug tread, angled vamp, laced collar & optional filler."""
    mirror_x = -1.0 if is_right else 1.0
    xf = Matrix.Translation(Vector(pos)) @ Euler((0, 0, rot_z), "XYZ").to_matrix().to_4x4() @ Matrix.Diagonal((scale * mirror_x, scale, scale, 1.0))
    # Lugged rubber sole & stacked heel
    bm_box_xf(bm, xf, (0.008, 0.025, 0.018), (0.112, 0.285, 0.032), bevel=0.012, segs=2, mat_idx=mat_sole, smooth=True)
    bm_box_xf(bm, xf, (0.0, -0.092, 0.024), (0.106, 0.088, 0.044), bevel=0.012, segs=2, mat_idx=mat_sole, smooth=True)
    # Welt stitch seam ring
    bm_box_xf(bm, xf, (0.006, 0.025, 0.038), (0.114, 0.278, 0.012), bevel=0.005, segs=1, mat_idx=mat_stitch, smooth=True)
    # Curved domed toe box + instep vamp
    bm_box_xf(bm, xf, (0.012, 0.095, 0.068), (0.104, 0.132, 0.068), rot=(-0.08, 0, 0.06), bevel=0.030, segs=3, mat_idx=mat_leather, smooth=True)
    bm_box_xf(bm, xf, (0.004, 0.015, 0.098), (0.096, 0.138, 0.072), rot=(0.38, 0, 0), bevel=0.024, segs=2, mat_idx=mat_leather, smooth=True)
    # Sculpted heel counter + tall ankle shaft (elliptical)
    bm_box_xf(bm, xf, (0.0, -0.072, 0.125), (0.098, 0.108, 0.155), bevel=0.032, segs=3, mat_idx=mat_leather, smooth=True)
    bm_cyl_xf(bm, xf, (0.0, -0.052, 0.185), 0.055, 0.050, 0.145, segments=16, rot=(-0.06, 0, 0), mat_idx=mat_leather, smooth=True)
    # Contrast padded ankle collar + criss-cross lace bars
    bm_torus(bm, xf @ Vector((0.0, -0.054, 0.252)), major_r=0.050, minor_r=0.010, major_seg=16, minor_seg=6, rot=(-0.06, 0, 0), mat_idx=mat_stitch)
    for li in range(4):
        lz = 0.105 + li * 0.032
        ly = 0.032 - li * 0.016
        bm_box_xf(bm, xf, (0.0, ly, lz), (0.052, 0.012, 0.007), rot=(0, 0.15 if li % 2 else -0.15, 0), bevel=0.002, segs=1, mat_idx=mat_stitch)
    # Optional stuffed wool/cloth filler sticking out of top (for filled scout boots!)
    if filled_mat >= 0:
        bm_box_xf(bm, xf, (0.0, -0.050, 0.278), (0.072, 0.078, 0.068), rot=(0.15, 0.12, 0.22), bevel=0.024, segs=2, mat_idx=filled_mat, smooth=True)


def bm_box_xf(bm: bmesh.types.BMesh, xf: Matrix, center, size, rot=(0, 0, 0), bevel=0.01, segs=1, mat_idx=0, smooth=False):
    before_v = set(bm.verts)
    before_f = set(bm.faces)
    res = bmesh.ops.create_cube(bm, size=1.0)
    bmesh.ops.transform(bm, matrix=Matrix.Diagonal((size[0], size[1], size[2], 1.0)), verts=res["verts"])
    if bevel > 0 and segs > 0:
        bw = min(bevel, min(size) * 0.4)
        if bw > 1e-5:
            bmesh.ops.bevel(bm, geom=list({e for v in res["verts"] for e in v.link_edges}), offset=bw, segments=segs, affect="EDGES", clamp_overlap=True)
    lxf = xf @ Matrix.Translation(Vector(center)) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    for v in bm.verts:
        if v not in before_v:
            v.co = lxf @ v.co
    for f in bm.faces:
        if f not in before_f:
            f.material_index = mat_idx
            f.smooth = smooth


def smart_box_uv_unassigned(bm: bmesh.types.BMesh, uv_layer, scale: float = 0.5) -> None:
    """Apply metric tri-planar box UVs ONLY to faces whose UVs are all (0, 0), preserving custom card UVs."""
    for f in bm.faces:
        if any(abs(lp[uv_layer].uv.x) > 1e-5 or abs(lp[uv_layer].uv.y) > 1e-5 for lp in f.loops):
            continue
        n = f.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for lp in f.loops:
            co = lp.vert.co
            if az >= ax and az >= ay:
                lp[uv_layer].uv = (co.x * scale, co.y * scale)
            elif ax >= ay:
                lp[uv_layer].uv = (co.y * scale, co.z * scale)
            else:
                lp[uv_layer].uv = (co.x * scale, co.z * scale)


# ---------------------------------------------------------------------------
# GLB Export, Inspection & Multi-Angle Cycles Contact Sheet
# ---------------------------------------------------------------------------

def _parse_glb_header_and_stats(glb_path: Path) -> dict:
    raw = glb_path.read_bytes()
    magic, version, length = struct.unpack_from("<4sII", raw, 0)
    jlen, jtype = struct.unpack_from("<II", raw, 12)
    gltf = json.loads(raw[20 : 20 + jlen].decode("utf-8"))
    accessors = gltf.get("accessors", [])
    total_tris = 0
    total_verts = 0
    has_uv = False
    has_normal = False
    mesh_names = []
    for m in gltf.get("meshes", []):
        mesh_names.append(m.get("name", ""))
        for prim in m.get("primitives", []):
            attrs = prim.get("attributes", {})
            if "POSITION" in attrs:
                total_verts += int(accessors[attrs["POSITION"]]["count"])
            if "TEXCOORD_0" in attrs:
                has_uv = True
            if "NORMAL" in attrs:
                has_normal = True
            if "indices" in prim:
                total_tris += int(accessors[prim["indices"]]["count"]) // 3
            elif "POSITION" in attrs:
                total_tris += int(accessors[attrs["POSITION"]]["count"]) // 3
    return {
        "file_path": str(glb_path.relative_to(REPO_ROOT)),
        "size_bytes": len(raw),
        "size_mb": round(len(raw) / (1024 * 1024), 2),
        "glb_magic": magic.decode("ascii", errors="replace"),
        "gltf_version": version,
        "total_tris": total_tris,
        "total_verts": total_verts,
        "mesh_count": len(mesh_names),
        "node_count": len(gltf.get("nodes", [])),
        "node_names": [n.get("name", "") for n in gltf.get("nodes", [])][:40],
        "material_count": len(gltf.get("materials", [])),
        "material_names": [m.get("name", "") for m in gltf.get("materials", [])],
        "embedded_image_count": len(gltf.get("images", [])),
        "texture_count": len(gltf.get("textures", [])),
        "has_uv": has_uv,
        "has_normals": has_normal,
    }


def _compute_bounds(objs: Sequence[bpy.types.Object]) -> Tuple[Vector, Vector]:
    mn = Vector((1e9, 1e9, 1e9))
    mx = Vector((-1e9, -1e9, -1e9))
    for o in objs:
        if o.type != "MESH":
            continue
        for c in o.data.vertices:
            wc = o.matrix_world @ c.co
            mn.x, mn.y, mn.z = min(mn.x, wc.x), min(mn.y, wc.y), min(mn.z, wc.z)
            mx.x, mx.y, mx.z = max(mx.x, wc.x), max(mx.y, wc.y), max(mx.z, wc.z)
    if mn.x > mx.x:
        return Vector((0, 0, 0)), Vector((1, 1, 1))
    return mn, mx


def _mesh_topology_check(objs: Sequence[bpy.types.Object]) -> dict:
    non_manifold = 0
    zero_area = 0
    bad_scale = []
    for o in objs:
        if o.type != "MESH":
            continue
        if any(abs(s - 1.0) > 1e-3 for s in o.scale):
            bad_scale.append(o.name)
        bm = bmesh.new()
        bm.from_mesh(o.data)
        for e in bm.edges:
            if not e.is_manifold:
                non_manifold += 1
        for f in bm.faces:
            if f.calc_area() < 1e-7:
                zero_area += 1
        bm.free()
    return {
        "non_manifold_edges": non_manifold,
        "zero_area_faces": zero_area,
        "unapplied_scale_objects": bad_scale,
    }


def make_sheet(tiles: Sequence[Tuple[str, Path]], out_path: Path, title: str, tw: int = 640, th: int = 400) -> Path:
    cols = 2
    rows = (len(tiles) + 1) // 2
    pad = 12
    hdr = 46
    canvas = Image.new("RGB", (cols * tw + (cols + 1) * pad, hdr + rows * th + (rows + 1) * pad), (18, 20, 22))
    dr = ImageDraw.Draw(canvas)
    try:
        f_title = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 22)
        f_lbl = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 16)
    except Exception:
        f_title = ImageFont.load_default()
        f_lbl = f_title
    dr.text((pad, 11), title, fill=(232, 226, 214), font=f_title)
    for i, (lbl, path) in enumerate(tiles):
        r, c = divmod(i, cols)
        x = pad + c * (tw + pad)
        y = hdr + pad + r * (th + pad)
        if path.exists():
            im = Image.open(path).convert("RGB").resize((tw, th), Image.Resampling.LANCZOS)
            canvas.paste(im, (x, y))
        bbox = dr.textbbox((0, 0), lbl, font=f_lbl)
        pill_w = (bbox[2] - bbox[0]) + 18
        dr.rectangle([x, y, x + pill_w, y + 26], fill=(18, 20, 22))
        dr.text((x + 8, y + 4), lbl, fill=(226, 130, 56), font=f_lbl)
    canvas.save(out_path)
    return out_path


def _configure_cycles_safe(scene: bpy.types.Scene, width: int = 560, height: int = 350, samples: int = 24) -> None:
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_adaptive_sampling = True
    scene.cycles.adaptive_threshold = 0.04
    denoisers = [i.identifier for i in scene.cycles.bl_rna.properties["denoiser"].enum_items]
    if "OPENIMAGEDENOISE" in denoisers:
        scene.cycles.use_denoising = True
        scene.cycles.denoiser = "OPENIMAGEDENOISE"
    elif len(denoisers) > 0:
        scene.cycles.use_denoising = True
        scene.cycles.denoiser = denoisers[0]
    else:
        scene.cycles.use_denoising = False
    scene.cycles.max_bounces = 4
    scene.cycles.diffuse_bounces = 2
    scene.cycles.glossy_bounces = 2
    scene.cycles.transmission_bounces = 3
    scene.cycles.transparent_max_bounces = 16
    scene.render.resolution_x = width
    scene.render.resolution_y = height
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = False
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGB"
    vts = [i.identifier for i in scene.view_settings.bl_rna.properties["view_transform"].enum_items]
    scene.view_settings.view_transform = "AgX" if "AgX" in vts else "Standard"
    looks = [i.identifier for i in scene.view_settings.bl_rna.properties["look"].enum_items]
    scene.view_settings.look = "AgX - Medium High Contrast" if "AgX - Medium High Contrast" in looks else "None"
    scene.view_settings.exposure = 0.0


def export_audit_package(
    scene: bpy.types.Scene,
    asset_id: str,
    category: str,
    objs: Sequence[bpy.types.Object],
    palette: Dict[str, bpy.types.Material],
    cameras: Optional[Sequence[Tuple[str, Sequence[float], Sequence[float], float]]] = None,
    look: str = "overcast",
    samples: int = 20,
    tile_w: int = 560,
    tile_h: int = 350,
    add_interior_light: Optional[Sequence[Tuple[Sequence[float], float, Tuple[float, float, float]]]] = None,
    save_blend_master: bool = False,
) -> Tuple[Path, Path, Path]:
    """Export GLB + write technical stats JSON + render 4-angle Cycles OIDN audit sheet."""
    out_dir_exp = EXPORTS_12 / category
    out_dir_ren = RENDERS_12 / category
    out_dir_mst = MASTERS_12 / category
    for d in (out_dir_exp, out_dir_ren, out_dir_mst):
        d.mkdir(parents=True, exist_ok=True)

    # Ensure every mesh object has valid UVMap & applied scale
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    if objs and not any(o.type == "ARMATURE" for o in objs):
        bpy.context.view_layer.objects.active = objs[0]
        bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    for o in objs:
        if o.type == "MESH" and len(o.data.uv_layers) == 0 and len(o.data.polygons) > 0:
            box_uv(o.data, scale=0.5)

    # Limit decoded GPU footprint, including imported packed ART10 textures.
    for image in {n.image for o in objs if o.type == "MESH"
                  for m in o.data.materials if m and m.use_nodes
                  for n in m.node_tree.nodes if n.type == "TEX_IMAGE" and n.image}:
        w, h = image.size
        if max(w, h) > 1024:
            ratio = 1024 / max(w, h)
            image.scale(max(1, round(w * ratio)), max(1, round(h * ratio)))

    # 1. Export GLB
    glb_path = out_dir_exp / f"{asset_id}.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_apply=True,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_image_format="JPEG",
        export_jpeg_quality=92,
    )

    from blender.pipeline.glb_budget import limit_textures
    limit_textures(glb_path)

    if save_blend_master:
        bpy.ops.wm.save_as_mainfile(filepath=str(out_dir_mst / f"{asset_id}.blend"), compress=True)

    # 2. Stats JSON
    mn, mx = _compute_bounds(objs)
    size_m = mx - mn
    glb_stats = _parse_glb_header_and_stats(glb_path)
    topo = _mesh_topology_check(objs)
    stats = {
        "asset_id": asset_id,
        "category": category,
        **glb_stats,
        "bbox_min_m": [round(mn.x, 3), round(mn.y, 3), round(mn.z, 3)],
        "bbox_max_m": [round(mx.x, 3), round(mx.y, 3), round(mx.z, 3)],
        "dimensions_m": [round(size_m.x, 3), round(size_m.y, 3), round(size_m.z, 3)],
        "topology": topo,
        "blender_version": bpy.app.version_string,
    }
    stats_path = out_dir_ren / f"{asset_id}_stats.json"
    stats_path.write_text(json.dumps(stats, indent=2), encoding="utf-8")

    import os
    if os.getenv("RG_SKIP_SHEETS") == "1":
        return

    # 3. Render 4-angle contact sheet (Ubuntu apt Blender 4.0.2 lacks OIDN enum)
    center = (mn + mx) * 0.5
    rad = max(size_m.x, size_m.y, size_m.z, 0.4)
    _configure_cycles_safe(scene, width=tile_w, height=tile_h, samples=max(samples, 26))
    ground_mat = palette.get("studio_floor") or palette.get("concrete_dark")
    rig_col = setup_hdri_look(scene, look=look, ground_mat=ground_mat, ground_size=max(40.0, rad * 10.0), ground_z=mn.z - 0.005, center=center)

    if add_interior_light:
        for idx, (lpos, energy, col_rgb) in enumerate(add_interior_light):
            ld = bpy.data.lights.new(f"IntFill_{idx}", type="POINT")
            ld.energy = energy
            ld.color = col_rgb
            ld.shadow_soft_size = 0.25
            lo = bpy.data.objects.new(f"IntFill_{idx}", ld)
            lo.location = lpos
            rig_col.objects.link(lo)

    if cameras is None:
        dist = rad * 1.48
        cameras = [
            ("1. Front 3/4 Hero", (center.x - dist * 0.78, center.y - dist * 0.85, center.z + dist * 0.42), center, 34.0),
            ("2. Rear 3/4", (center.x + dist * 0.80, center.y + dist * 0.82, center.z + dist * 0.46), center, 34.0),
            ("3. Close-Up Detail", (center.x + dist * 0.35, center.y - dist * 0.62, center.z + dist * 0.16), center, 42.0),
            ("4. Elevated Plan", (center.x - dist * 0.12, center.y - dist * 0.55, center.z + dist * 1.32), center, 32.0),
        ]

    tiles = []
    cam_data = bpy.data.cameras.new("AuditCam")
    cam_obj = bpy.data.objects.new("AuditCam", cam_data)
    rig_col.objects.link(cam_obj)
    scene.camera = cam_obj
    for idx, (lbl, loc, tgt, lens) in enumerate(cameras):
        cam_obj.location = Vector(loc)
        cam_data.lens = lens
        cam_data.clip_end = 1000.0
        cam_data.clip_start = 0.05
        aim_at(cam_obj, Vector(tgt))
        tp = out_dir_ren / f"_{asset_id}_t{idx}.png"
        scene.render.filepath = str(tp)
        bpy.ops.render.render(write_still=True)
        tiles.append((lbl, tp))

    sheet_path = out_dir_ren / f"{asset_id}_sheet.png"
    title = f"{asset_id}  |  {glb_stats['total_tris']:,} tris  |  {glb_stats['size_mb']} MB  |  {glb_stats['embedded_image_count']} imgs  |  {round(size_m.x,1)}x{round(size_m.y,1)}x{round(size_m.z,1)} m"
    make_sheet(tiles, sheet_path, title, tw=tile_w, th=tile_h)
    for _, tp in tiles:
        if tp.exists():
            tp.unlink()

    print(f"[EXPORTED] {asset_id}: {glb_stats['total_tris']:,} tris, {glb_stats['size_mb']} MB, {glb_stats['embedded_image_count']} imgs -> {glb_path.name}")
    return glb_path, stats_path, sheet_path
