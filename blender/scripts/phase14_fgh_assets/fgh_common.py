#!/usr/bin/env python3
"""Shared Blender 4.x toolkit for Phase 14 Second Bell Districts F, G & H assets.

Extends blender/scripts/phase12_ab_assets/ab_common.py and mirrors Phase 13 conventions:
- District F (Civic Steps), G (Crosswire), H (East Works) PBR material palette & narrative decals
- Clean semantic glTF 2.0 export into blender/exports/phase14_fgh_assets/<category>/
- Grounded Z=0 placement, box UVs, topology checks, and Cycles 4-angle contact sheets
"""
from __future__ import annotations

import json
import math
import sys
from pathlib import Path
from typing import Dict, List, Sequence, Tuple

import bmesh
import bpy
from mathutils import Matrix, Vector

REPO_ROOT = Path(__file__).resolve().parents[3]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from blender.scripts.phase12_ab_assets.ab_common import (  # noqa: E402
    _compute_bounds,
    _configure_cycles_safe,
    _mesh_topology_check,
    _parse_glb_header_and_stats,
    bm_box,
    bm_box_xf,
    bm_catenary as _raw_bm_catenary,
    bm_chain,
    bm_corrugated_panel,
    bm_corrugated_roof,
    bm_curtain_drape as _raw_bm_curtain_drape,
    bm_cyl,
    bm_cyl_xf,
    bm_detailed_window,
    bm_ibeam as _raw_bm_ibeam,
    bm_ladder,
    bm_pa_horn_flare,
    bm_pitched_shingle_roof,
    bm_prism_gable as _raw_bm_prism_gable,
    bm_railing,
    bm_staircase as _raw_bm_staircase,
    bm_strut as _raw_bm_strut,
    bm_torus,
    bm_tube,
    build_ab_palette,
    clear_scene,
    ensure_node_tree,
    finalize_bm,
    make_emissive_textured,
    make_sheet,
    smart_box_uv_unassigned,
)


def bm_curtain_drape(bm, center, width=2.0, height=2.2, rot_z=0.0, folds=7, amp=0.1, mat_idx=0):
    xf = Matrix.Translation(Vector(center)) @ Matrix.Rotation(rot_z, 4, "Z")
    n = max(int(folds) * 2, 6)
    hw, hh = width * 0.5, height * 0.5
    thick = 0.03
    for i in range(n):
        t0 = i / n
        t1 = (i + 1) / n
        x0, x1 = -hw + t0 * width, -hw + t1 * width
        y_off = math.sin(t0 * folds * math.pi * 2.0) * amp
        bm_box_xf(bm, xf, ((x0 + x1) * 0.5, y_off, 0.0), ((x1 - x0) * 1.06, thick, height), bevel=0.004, mat_idx=mat_idx)


def bm_catenary(bm, p0, p1, sag=0.6, segs=16, radius=0.025, mat_idx=0):
    _raw_bm_catenary(bm, p0, p1, sag=sag, r=radius, steps=segs, mat_idx=mat_idx)


def bm_strut(bm, p0, p1, r=0.04, segs=8, mat_idx=0):
    _raw_bm_strut(bm, p0, p1, r=r, segs=segs, mat_idx=mat_idx)


def bm_ibeam(bm, p0, p1, h=0.28, w=0.16, t=0.025, mat_idx=0):
    _raw_bm_ibeam(bm, p0, p1, h=h, w=w, t=t, mat_idx=mat_idx)


def bm_prism_gable(bm, center, width_x, depth_y, height_z, axis="Y", mat_idx=0):
    cx, cy, z0 = center
    _raw_bm_prism_gable(bm, cx, cy, z0, width_x, depth_y, height_z, mat_idx=mat_idx, along_y=(axis == "Y"))


def bm_staircase(bm, p0, p1, width=1.4, steps=10, mat_idx=0):
    """Build staircase oriented strictly from p0 -> p1 in XY with stringers, treads, risers & handrail."""
    dx, dy, dz = float(p1[0] - p0[0]), float(p1[1] - p0[1]), float(p1[2] - p0[2])
    run = max(math.hypot(dx, dy), 0.5)
    yaw = math.atan2(dy, dx)
    xf = Matrix.Translation(Vector(p0)) @ Matrix.Rotation(yaw, 4, "Z")
    n = max(int(steps), 2)
    step_run = run / n
    step_rise = dz / n
    for i in range(n):
        sx = (i + 0.5) * step_run
        sz = (i + 1) * step_rise
        bm_box_xf(bm, xf, (sx, 0.0, sz - 0.03), (step_run * 1.08, width, 0.06), bevel=0.006, mat_idx=mat_idx)
        bm_box_xf(bm, xf, (i * step_run + 0.02, 0.0, sz - step_rise * 0.5), (0.04, width * 0.96, abs(step_rise)), mat_idx=mat_idx)
    # Twin sloped stringers
    for sy in (-width * 0.48, width * 0.48):
        ang = -math.atan2(dz, run)
        slen = math.hypot(run, dz)
        bm_box_xf(bm, xf, (run * 0.5, sy, dz * 0.5 - 0.08), (slen, 0.08, 0.20), rot=(0.0, ang, 0.0), mat_idx=mat_idx)
        # Handrail posts & top rail
        for k in (0.0, 0.5, 1.0):
            bm_box_xf(bm, xf, (k * run, sy, k * dz + 0.48), (0.05, 0.05, 0.96), mat_idx=mat_idx)
        bm_box_xf(bm, xf, (run * 0.5, sy, dz * 0.5 + 0.95), (slen, 0.06, 0.06), rot=(0.0, ang, 0.0), mat_idx=mat_idx)


def bm_arch_span(bm, center, span=2.8, height=1.2, thickness=0.34, segs=9, mat_idx=0):
    """Curved semicircular masonry arch between two column capitals."""
    cx, cy, z0 = center
    rx = span * 0.5
    for i in range(segs):
        a0 = math.pi * (i / segs)
        a1 = math.pi * ((i + 1) / segs)
        am = (a0 + a1) * 0.5
        px = cx + math.cos(am) * rx
        pz = z0 + math.sin(am) * height
        seg_len = math.hypot((math.cos(a1) - math.cos(a0)) * rx, (math.sin(a1) - math.sin(a0)) * height) * 1.12
        ang = math.atan2((math.sin(a1) - math.sin(a0)) * height, (math.cos(a1) - math.cos(a0)) * rx)
        bm_box(bm, (px, cy, pz), (seg_len, thickness, 0.28), rot=(0.0, -ang, 0.0), bevel=0.015, mat_idx=mat_idx)


def bm_lattice_pylon(bm, base_center, width=1.4, height=9.2, tiers=5, mat_idx=0):
    """4-leg tapered steel lattice pylon with horizontal girts and X-bracing."""
    cx, cy, z0 = base_center
    hw_bot = width * 0.5
    hw_top = width * 0.34
    for sx in (-1, 1):
        for sy in (-1, 1):
            p_bot = (cx + sx * hw_bot, cy + sy * hw_bot, z0)
            p_top = (cx + sx * hw_top, cy + sy * hw_top, z0 + height)
            bm_strut(bm, p_bot, p_top, r=0.065, segs=6, mat_idx=mat_idx)
    for t in range(tiers):
        f0, f1 = t / tiers, (t + 1) / tiers
        z_a, z_b = z0 + f0 * height, z0 + f1 * height
        w_a = hw_bot + (hw_top - hw_bot) * f0
        w_b = hw_bot + (hw_top - hw_bot) * f1
        corners_a = [(cx - w_a, cy - w_a, z_a), (cx + w_a, cy - w_a, z_a), (cx + w_a, cy + w_a, z_a), (cx - w_a, cy + w_a, z_a)]
        corners_b = [(cx - w_b, cy - w_b, z_b), (cx + w_b, cy - w_b, z_b), (cx + w_b, cy + w_b, z_b), (cx - w_b, cy + w_b, z_b)]
        for k in range(4):
            kn = (k + 1) % 4
            bm_strut(bm, corners_b[k], corners_b[kn], r=0.035, segs=6, mat_idx=mat_idx)
            bm_strut(bm, corners_a[k], corners_b[kn], r=0.028, segs=6, mat_idx=mat_idx)
            bm_strut(bm, corners_a[kn], corners_b[k], r=0.028, segs=6, mat_idx=mat_idx)


def bm_table_legged(bm, center, sx=1.4, sy=0.76, z_top=0.82, z_floor=0.28, m_top=0, m_leg=0):
    cx, cy = center[0], center[1]
    h = z_top - z_floor
    bm_box(bm, (cx, cy, z_top - 0.03), (sx, sy, 0.06), bevel=0.01, mat_idx=m_top)
    for lx in (-sx * 0.42, sx * 0.42):
        for ly in (-sy * 0.40, sy * 0.40):
            bm_box(bm, (cx + lx, cy + ly, z_floor + h * 0.5 - 0.02), (0.06, 0.06, h - 0.04), mat_idx=m_leg)


def bm_chair_legged(bm, center, rot_z=0.0, z_floor=0.28, m_wood=0):
    xf = Matrix.Translation(Vector((center[0], center[1], z_floor))) @ Matrix.Rotation(rot_z, 4, "Z")
    bm_box_xf(bm, xf, (0, 0, 0.46), (0.48, 0.46, 0.05), bevel=0.008, mat_idx=m_wood)
    for lx in (-0.20, 0.20):
        for ly in (-0.19, 0.19):
            bm_box_xf(bm, xf, (lx, ly, 0.22), (0.05, 0.05, 0.44), mat_idx=m_wood)
        bm_box_xf(bm, xf, (lx, -0.20, 0.72), (0.05, 0.05, 0.50), mat_idx=m_wood)
    bm_box_xf(bm, xf, (0, -0.20, 0.88), (0.46, 0.05, 0.22), bevel=0.008, mat_idx=m_wood)


def bm_framed_window(bm, center, width=1.1, height=1.1, rot_z=0.0, m_frame=0, m_glass=1, m_mullion=2):
    xf = Matrix.Translation(Vector(center)) @ Matrix.Rotation(rot_z, 4, "Z")
    bm_box_xf(bm, xf, (0, 0, height * 0.5), (width + 0.12, 0.10, 0.09), mat_idx=m_frame)
    bm_box_xf(bm, xf, (0, 0, -height * 0.5), (width + 0.18, 0.14, 0.10), mat_idx=m_frame)
    for sx in (-width * 0.5, width * 0.5):
        bm_box_xf(bm, xf, (sx, 0, 0), (0.09, 0.10, height), mat_idx=m_frame)
    bm_box_xf(bm, xf, (0, 0, 0), (width - 0.06, 0.03, height - 0.06), mat_idx=m_glass)
    bm_box_xf(bm, xf, (0, 0.02, 0), (0.04, 0.04, height - 0.06), mat_idx=m_mullion)
    bm_box_xf(bm, xf, (0, 0.02, 0), (width - 0.06, 0.04, 0.04), mat_idx=m_mullion)
from blender.pipeline.p78_materials import _load_img  # noqa: E402
from blender.pipeline.p78_render import aim_at, setup_hdri_look  # noqa: E402

TEX14_DIR = REPO_ROOT / "blender" / "textures" / "phase14"
EXPORTS_14 = REPO_ROOT / "blender" / "exports" / "phase14_fgh_assets"
MASTERS_14 = REPO_ROOT / "blender" / "masters" / "phase14_fgh_assets"
RENDERS_14 = REPO_ROOT / "blender" / "renders" / "phase14_fgh_assets"
for _d in (EXPORTS_14, MASTERS_14, RENDERS_14):
    _d.mkdir(parents=True, exist_ok=True)


def make_solid_pbr(
    name: str,
    rgb: Tuple[float, float, float],
    roughness: float = 0.55,
    metallic: float = 0.0,
    alpha: float = 1.0,
) -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name=name)
    nt = ensure_node_tree(mat)
    bsdf = nt.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = (*rgb, 1.0)
        bsdf.inputs["Roughness"].default_value = roughness
        bsdf.inputs["Metallic"].default_value = metallic
        bsdf.inputs["Alpha"].default_value = alpha
    if alpha < 0.99 and hasattr(mat, "blend_method"):
        mat.blend_method = "BLEND"
    return mat


def make_p14_pbr(
    name: str,
    prefix: str,
    metallic: float = 0.0,
    normal_strength: float = 1.2,
    uv_scale: Tuple[float, float] = (1.0, 1.0),
    rough_mult: float = 1.0,
    coat: float = 0.0,
    sheen: float = 0.0,
) -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name=name)
    nt = ensure_node_tree(mat)
    nodes, links = nt.nodes, nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    out.location = (600, 0)
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.location = (260, 0)
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    tc = nodes.new("ShaderNodeTexCoord")
    mp = nodes.new("ShaderNodeMapping")
    mp.inputs["Scale"].default_value = (uv_scale[0], uv_scale[1], 1.0)
    links.new(tc.outputs["UV"], mp.inputs["Vector"])

    p_diff = TEX14_DIR / f"{prefix}_diff.png"
    p_rgh = TEX14_DIR / f"{prefix}_rough.png"
    p_nor = TEX14_DIR / f"{prefix}_nor.png"
    if p_diff.exists():
        td = nodes.new("ShaderNodeTexImage")
        td.image = _load_img(p_diff, "sRGB")
        links.new(mp.outputs["Vector"], td.inputs["Vector"])
        links.new(td.outputs["Color"], bsdf.inputs["Base Color"])
    if p_rgh.exists():
        tr = nodes.new("ShaderNodeTexImage")
        tr.image = _load_img(p_rgh, "Non-Color")
        links.new(mp.outputs["Vector"], tr.inputs["Vector"])
        if abs(rough_mult - 1.0) > 1e-3:
            mn = nodes.new("ShaderNodeMath")
            mn.operation = "MULTIPLY"
            mn.use_clamp = True
            mn.inputs[1].default_value = rough_mult
            links.new(tr.outputs["Color"], mn.inputs[0])
            links.new(mn.outputs["Value"], bsdf.inputs["Roughness"])
        else:
            links.new(tr.outputs["Color"], bsdf.inputs["Roughness"])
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


def make_p14_decal(name: str, png_name: str, roughness: float = 0.70) -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name=name)
    nt = ensure_node_tree(mat)
    nodes, links = nt.nodes, nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    p = TEX14_DIR / png_name
    if p.exists():
        td = nodes.new("ShaderNodeTexImage")
        td.image = _load_img(p, "sRGB")
        links.new(td.outputs["Color"], bsdf.inputs["Base Color"])
    bsdf.inputs["Roughness"].default_value = roughness
    return mat


def build_fgh_palette() -> Dict[str, bpy.types.Material]:
    p = build_ab_palette()
    # District F (Civic Steps)
    p["plaster_plum"] = make_p14_pbr("P14_PlasterPlum", "plaster_plum", normal_strength=1.1, uv_scale=(1.2, 1.2))
    p["plaster_cream"] = make_p14_pbr("P14_PlasterCream", "plaster_civic_cream", normal_strength=1.0, uv_scale=(1.2, 1.2))
    p["bath_green"] = make_p14_pbr("P14_BathGreen", "bath_tile_green", normal_strength=1.2, uv_scale=(2.0, 2.0), coat=0.35)
    p["velvet_crimson"] = make_p14_pbr("P14_VelvetCrimson", "velvet_crimson", normal_strength=1.1, sheen=0.65)
    p["canvas_cream"] = make_p14_pbr("P14_CanvasCream", "canvas_cream", normal_strength=0.9, sheen=0.35)
    # District G (Crosswire)
    p["plaster_peach"] = make_p14_pbr("P14_PlasterPeach", "plaster_peach", normal_strength=1.0, uv_scale=(1.2, 1.2))
    p["ceramic_blue"] = make_p14_pbr("P14_CeramicBlue", "ceramic_blue", normal_strength=0.9, coat=0.65)
    # District H (East Works)
    p["oxide_red"] = make_p14_pbr("P14_OxideRed", "oxide_red_steel", metallic=0.62, normal_strength=1.25)
    p["copper"] = make_p14_pbr("P14_CopperWinding", "copper_winding", metallic=0.88, normal_strength=1.35)
    p["foundry_slag"] = make_p14_pbr("P14_FoundrySlag", "foundry_slag", normal_strength=1.3)
    p["pressed_paper"] = make_p14_pbr("P14_PressedPaper", "pressed_paper", normal_strength=1.15)
    p["foundry_conc"] = make_p14_pbr("P14_FoundryConc", "foundry_concrete", normal_strength=1.25, uv_scale=(1.2, 1.2))
    # Solid utility PBR materials
    p["brass"] = make_solid_pbr("P14_Brass", (0.76, 0.58, 0.24), roughness=0.26, metallic=0.92)
    p["steel_dark"] = make_solid_pbr("P14_SteelDark", (0.20, 0.22, 0.24), roughness=0.46, metallic=0.86)
    p["steel_galv"] = make_solid_pbr("P14_SteelGalv", (0.62, 0.64, 0.66), roughness=0.38, metallic=0.78)
    p["wood_warm"] = make_solid_pbr("P14_WoodWarm", (0.44, 0.30, 0.18), roughness=0.62)
    p["wood_dark"] = make_solid_pbr("P14_WoodDark", (0.22, 0.15, 0.10), roughness=0.68)
    p["violet_flag"] = make_solid_pbr("P14_VioletFlag", (0.46, 0.28, 0.56), roughness=0.82)
    p["safety_yellow"] = make_solid_pbr("P14_SafetyYellow", (0.86, 0.68, 0.14), roughness=0.42)
    p["rubber_black"] = make_solid_pbr("P14_RubberBlack", (0.09, 0.09, 0.10), roughness=0.82)
    p["slate_fabric"] = make_solid_pbr("P14_SlateFabric", (0.28, 0.32, 0.36), roughness=0.84)
    p["cream_felt"] = make_solid_pbr("P14_CreamFelt", (0.82, 0.78, 0.70), roughness=0.92)
    p["paint_red"] = make_solid_pbr("P14_PaintRed", (0.72, 0.18, 0.16), roughness=0.38)
    p["glass_clear"] = make_solid_pbr("P14_GlassClear", (0.78, 0.88, 0.90), roughness=0.05, alpha=0.34)
    p["steam_sheet"] = make_solid_pbr("P14_SteamSheet", (0.88, 0.92, 0.94), roughness=0.95, alpha=0.38)
    # Emissive accents
    p["emit_slag"] = make_emissive_textured("P14_EmitSlag", 0xFF6A1A, strength=5.5)
    p["emit_green"] = make_emissive_textured("P14_EmitGreen", 0x42D678, strength=4.0)
    p["emit_amber"] = make_emissive_textured("P14_EmitAmber", 0xF5A828, strength=4.2)
    p["emit_red"] = make_emissive_textured("P14_EmitRed", 0xE63428, strength=4.5)
    p["emit_sodium"] = make_emissive_textured("P14_EmitSodium", 0xFFD47A, strength=4.2)
    # Decals
    p["decal_f1_hooks"] = make_p14_decal("P14_Decal_F1Hooks", "decal_f1_hooks.png")
    p["decal_f2_tag"] = make_p14_decal("P14_Decal_F2Tag", "decal_f2_registry_tag.png")
    p["decal_f4_b12"] = make_p14_decal("P14_Decal_F4B12", "decal_f4_seat_b12.png")
    p["decal_f5_stamp"] = make_p14_decal("P14_Decal_F5Stamp", "decal_f5_stamp.png")
    p["decal_g2_patch"] = make_p14_decal("P14_Decal_G2Patch", "decal_g2_phone_patch.png")
    p["decal_g3_bell"] = make_p14_decal("P14_Decal_G3Bell", "decal_g3_doorbell.png")
    p["decal_h1_convoy"] = make_p14_decal("P14_Decal_H1Convoy", "decal_h1_convoy.png")
    p["decal_h2_press"] = make_p14_decal("P14_Decal_H2Press", "decal_h2_press.png")
    p["decal_h4_voltage"] = make_p14_decal("P14_Decal_H4Voltage", "decal_h4_voltage.png")
    return p


def _pick_mat(pal: Dict[str, bpy.types.Material], *keys: str) -> bpy.types.Material:
    for k in keys:
        if k in pal:
            return pal[k]
    return next(iter(pal.values()))


def add_bm_obj(name: str, bm: bmesh.types.BMesh, mats: Sequence[bpy.types.Material], col=None, uv_scale: float = 0.5) -> bpy.types.Object:
    uv_layer = bm.loops.layers.uv.verify()
    smart_box_uv_unassigned(bm, uv_layer, scale=uv_scale)
    target_col = col if col is not None else bpy.context.scene.collection
    return finalize_bm(bm, name, target_col, list(mats))


def build_salvage_cabinet(bm: bmesh.types.BMesh, center: Sequence[float], rot_z: float, m_metal: int, m_accent: int, m_dark: int) -> None:
    xf = Matrix.Translation(Vector(center)) @ Matrix.Rotation(rot_z, 4, "Z")
    bm_box_xf(bm, xf, (0, 0, 0.92), (1.05, 0.52, 1.84), bevel=0.015, mat_idx=m_metal)
    for sx in (-0.25, 0.25):
        bm_box_xf(bm, xf, (sx, 0.27, 0.94), (0.46, 0.03, 1.66), bevel=0.008, mat_idx=m_accent)
        bm_box_xf(bm, xf, (sx + (0.16 if sx < 0 else -0.16), 0.30, 0.95), (0.04, 0.04, 0.16), bevel=0.005, mat_idx=m_dark)
    bm_box_xf(bm, xf, (0, 0.0, 1.87), (1.10, 0.56, 0.05), bevel=0.008, mat_idx=m_dark)


def build_outpost_2bay(
    name: str,
    mats: Sequence[bpy.types.Material],
    m_conc: int,
    m_wall: int,
    m_roof: int,
    m_metal: int,
    m_accent: int,
    m_wood: int,
    m_dark: int,
    extra_fn=None,
) -> bpy.types.Object:
    bm = bmesh.new()
    bm_box(bm, (0, 0, 0.14), (7.6, 5.2, 0.28), bevel=0.02, mat_idx=m_conc)
    for px in (-3.5, 0.0, 3.5):
        for py in (-2.3, 2.3):
            bm_box(bm, (px, py, 1.85), (0.18, 0.18, 3.14), bevel=0.01, mat_idx=m_metal)
    bm_corrugated_panel(bm, (-1.75, -2.3, 1.72), 3.35, 2.86, rot=(math.pi * 0.5, 0, 0), ribs=14, mat_idx=m_wall)
    bm_corrugated_panel(bm, (2.35, -2.3, 1.72), 2.15, 2.86, rot=(math.pi * 0.5, 0, 0), ribs=9, mat_idx=m_wall)
    bm_corrugated_panel(bm, (-3.5, -0.3, 1.72), 3.9, 2.86, rot=(math.pi * 0.5, 0, math.pi * 0.5), ribs=14, mat_idx=m_wall)
    bm_corrugated_panel(bm, (3.5, -0.8, 1.72), 2.9, 2.86, rot=(math.pi * 0.5, 0, math.pi * 0.5), ribs=10, mat_idx=m_wall)
    bm_corrugated_roof(bm, (0, 0, 3.42), 8.2, 5.9, pitch_y=0.09, ribs=22, depth=0.06, mat_idx=m_roof)
    for py in (-2.85, 2.85):
        bm_box(bm, (0, py, 3.30 + (-0.25 if py > 0 else 0.25)), (8.2, 0.08, 0.20), bevel=0.01, mat_idx=m_accent)
    bm_box(bm, (-2.1, -1.65, 0.90), (2.2, 0.72, 0.08), bevel=0.01, mat_idx=m_wood)
    for lx in (-3.05, -1.15):
        bm_box(bm, (lx, -1.65, 0.54), (0.08, 0.64, 0.72), bevel=0.008, mat_idx=m_metal)
    build_salvage_cabinet(bm, (2.4, -1.8, 0.28), 0.0, m_metal, m_accent, m_dark)
    if extra_fn is not None:
        extra_fn(bm)
    return add_bm_obj(name, bm, mats)


def build_walkup_home_shell(
    name: str,
    mats: Sequence[bpy.types.Material],
    m_conc: int,
    m_wall: int,
    m_roof: int,
    m_wood: int,
    m_metal: int,
    m_accent: int,
    m_glass: int,
    interior_fn=None,
) -> bpy.types.Object:
    """Walkable 6.4x5.2m single-bay hero home with recessed front doorway, side windows, raised roof + closed gables."""
    bm = bmesh.new()
    # Floor slab
    bm_box(bm, (0, 0, 0.14), (6.4, 5.2, 0.28), bevel=0.02, mat_idx=m_conc)
    # Rear wall
    bm_box(bm, (0, -2.50, 1.72), (6.4, 0.22, 2.88), bevel=0.015, mat_idx=m_wall)
    # Side walls
    bm_box(bm, (-3.10, 0, 1.72), (0.22, 4.98, 2.88), bevel=0.015, mat_idx=m_wall)
    bm_box(bm, (3.10, 0, 1.72), (0.22, 4.98, 2.88), bevel=0.015, mat_idx=m_wall)
    # Front wall split around doorway opening (x in [-0.65, 0.65])
    bm_box(bm, (-1.92, 2.50, 1.72), (2.56, 0.22, 2.88), bevel=0.015, mat_idx=m_wall)
    bm_box(bm, (1.92, 2.50, 1.72), (2.56, 0.22, 2.88), bevel=0.015, mat_idx=m_wall)
    bm_box(bm, (0, 2.50, 2.74), (1.36, 0.22, 0.84), bevel=0.012, mat_idx=m_wall)
    # Door frame + timber step
    bm_box(bm, (-0.68, 2.50, 1.32), (0.10, 0.26, 2.08), mat_idx=m_wood)
    bm_box(bm, (0.68, 2.50, 1.32), (0.10, 0.26, 2.08), mat_idx=m_wood)
    bm_box(bm, (0, 2.50, 2.34), (1.46, 0.26, 0.10), mat_idx=m_wood)
    bm_box(bm, (0, 2.86, 0.08), (1.6, 0.56, 0.16), bevel=0.01, mat_idx=m_conc)
    # Front, side & rear mullioned windows for 360-degree silhouettes
    for sx in (-2.05, 2.05):
        bm_framed_window(bm, (sx, 2.63, 1.62), width=1.08, height=1.02, rot_z=0.0, m_frame=m_wood, m_glass=m_glass, m_mullion=m_metal)
        bm_framed_window(bm, (sx, -2.63, 1.68), width=0.96, height=0.88, rot_z=math.pi, m_frame=m_wood, m_glass=m_glass, m_mullion=m_metal)
    for side in (-1, 1):
        bm_framed_window(bm, (side * 3.22, -0.35, 1.65), width=1.02, height=0.94, rot_z=side * math.pi * 0.5, m_frame=m_wood, m_glass=m_glass, m_mullion=m_metal)
    # Closed gable infill triangles (fixes Phase 13 roof gap feedback!)
    bm_prism_gable(bm, (0, 0, 3.16), 6.4, 5.2, 1.05, axis="Y", mat_idx=m_wall)
    # Raised sloped corrugated roof halves with overhanging eaves
    for side in (-1, 1):
        ang = side * 0.31
        bm_box(bm, (side * 1.72, 0, 3.68), (3.72, 5.8, 0.12), rot=(0, ang, 0), bevel=0.015, mat_idx=m_roof)
        # Exterior eaves gutter
        bm_cyl(bm, (side * 3.48, 0, 3.12), 0.06, 0.06, 5.8, segments=8, rot=(math.pi * 0.5, 0, 0), mat_idx=m_metal)
    # Downspout pipe on front-right corner
    bm_cyl(bm, (3.40, 2.65, 1.66), 0.045, 0.045, 2.95, segments=8, mat_idx=m_metal)
    # Exterior brick/concrete chimney stack + cap
    bm_box(bm, (-2.15, -1.65, 4.18), (0.68, 0.68, 1.75), bevel=0.02, mat_idx=m_conc)
    bm_box(bm, (-2.15, -1.65, 5.08), (0.82, 0.82, 0.12), bevel=0.015, mat_idx=m_accent)
    # Ridge cap & interior ceiling beam
    bm_box(bm, (0, 0, 4.28), (0.28, 5.9, 0.14), bevel=0.01, mat_idx=m_accent)
    bm_box(bm, (0, 0, 3.12), (6.1, 0.18, 0.18), mat_idx=m_wood)
    if interior_fn is not None:
        interior_fn(bm)
    return add_bm_obj(name, bm, mats)


def export_fgh_package(
    asset_id: str,
    category: str,
    objs: Sequence[bpy.types.Object],
    render_sheet: bool = False,
    samples: int = 12,
    tile_size: Tuple[int, int] = (480, 300),
    hero_angle_deg: float = 35.0,
    ground_to_z0: bool = True,
) -> dict:
    """Export GLB + stats JSON (+ optional 4-angle contact sheet)."""
    out_dir = EXPORTS_14 / category
    ren_dir = RENDERS_14 / category / asset_id
    out_dir.mkdir(parents=True, exist_ok=True)
    if render_sheet:
        ren_dir.mkdir(parents=True, exist_ok=True)

    mesh_objs = [o for o in objs if o.type == "MESH"]
    if ground_to_z0 and mesh_objs:
        gmin, _ = _compute_bounds(mesh_objs)
        dz = -float(gmin.z)
        if abs(dz) > 1e-4:
            for o in objs:
                o.location.z += dz
            bpy.context.view_layer.update()

    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    if mesh_objs:
        bpy.context.view_layer.objects.active = mesh_objs[0]

    glb_path = out_dir / f"{asset_id}.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        export_format="GLB",
        use_selection=True,
        export_apply=True,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_image_format="AUTO",
        export_yup=True,
    )

    stats = _parse_glb_header_and_stats(glb_path)
    topo = _mesh_topology_check(mesh_objs)
    bmin, bmax = _compute_bounds(mesh_objs)
    dims = (round(bmax.x - bmin.x, 3), round(bmax.y - bmin.y, 3), round(bmax.z - bmin.z, 3))
    record = {
        "asset_id": asset_id,
        "category": category,
        "path": str(glb_path.relative_to(REPO_ROOT)),
        "dims_xyz_m": list(dims),
        "bounds_min": [round(bmin.x, 3), round(bmin.y, 3), round(bmin.z, 3)],
        "bounds_max": [round(bmax.x, 3), round(bmax.y, 3), round(bmax.z, 3)],
        **stats,
        **topo,
    }

    if render_sheet and mesh_objs:
        scene = bpy.context.scene
        _configure_cycles_safe(scene, width=tile_size[0], height=tile_size[1], samples=samples)
        setup_hdri_look(scene)
        center = (bmin + bmax) * 0.5
        radius = max((bmax - bmin).length * 0.55, 0.8)

        cam_data = bpy.data.cameras.new("AuditCam")
        cam_data.lens = 38.0
        cam_obj = bpy.data.objects.new("AuditCam", cam_data)
        scene.collection.objects.link(cam_obj)
        scene.camera = cam_obj

        views = [
            ("hero_34", math.radians(hero_angle_deg), math.radians(22), 2.15),
            ("rear_34", math.radians(hero_angle_deg + 165), math.radians(20), 2.2),
            ("side_elev", math.radians(hero_angle_deg + 88), math.radians(14), 2.25),
            ("top_diag", math.radians(hero_angle_deg - 42), math.radians(52), 2.35),
        ]
        tiles: List[Tuple[str, Path]] = []
        for label, az, el, dist_mul in views:
            d = radius * dist_mul
            cam_obj.location = Vector((
                center.x + d * math.cos(el) * math.sin(az),
                center.y - d * math.cos(el) * math.cos(az),
                center.z + d * math.sin(el),
            ))
            aim_at(cam_obj, center)
            p_out = ren_dir / f"{label}.png"
            scene.render.filepath = str(p_out)
            bpy.ops.render.render(write_still=True)
            tiles.append((label, p_out))

        sheet_path = ren_dir / "contact_sheet.png"
        make_sheet(tiles, sheet_path, f"{asset_id}  [{category}]  {stats['total_tris']} tris  {stats['size_mb']:.2f} MB", tw=tile_size[0], th=tile_size[1])
        record["contact_sheet"] = str(sheet_path.relative_to(REPO_ROOT))
        bpy.data.objects.remove(cam_obj, do_unlink=True)
        bpy.data.cameras.remove(cam_data, do_unlink=True)

    (out_dir / f"{asset_id}.stats.json").write_text(json.dumps(record, indent=2))
    print(f"[EXPORTED] {category}/{asset_id}: {stats.get('total_tris', 0)} tris, {stats.get('size_mb', 0):.2f} MB, glTFv{stats.get('gltf_version', 0)}")
    return record
