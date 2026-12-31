#!/usr/bin/env python3
"""Shared Blender 4.x toolkit for Phase 13 Second Bell Districts C, D & E assets.

Extends blender/scripts/phase12_ab_assets/ab_common.py with:
- District C/D/E PBR material palette & narrative decals
- Clean semantic glTF 2.0 export into blender/exports/phase13_cde_assets/<category>/
- Lean embedded texture scaling (<= 1024px) & Cycles OIDN 4-angle contact sheets
"""
from __future__ import annotations

import json
import math
import sys
from pathlib import Path
from typing import Dict, List, Optional, Sequence, Tuple

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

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
    bm_bunk_bed,
    bm_card_with_uv,
    bm_catenary,
    bm_chain,
    bm_corrugated_panel,
    bm_corrugated_roof,
    bm_curtain_drape,
    bm_cyl,
    bm_cyl_xf,
    bm_detailed_window,
    bm_fan_assembly,
    bm_ibeam,
    bm_ladder,
    bm_loft,
    bm_pa_horn_flare,
    bm_pitched_shingle_roof,
    bm_prism_gable,
    bm_railing,
    bm_ribbon_draped,
    bm_staircase,
    bm_strut,
    bm_torus,
    bm_tube,
    build_ab_palette,
    clear_scene,
    ensure_node_tree,
    finalize_bm,
    get_col,
    make_emissive_textured,
    make_sheet,
    smart_box_uv_unassigned,
    tri_count,
)
from blender.pipeline.p78_materials import _load_img  # noqa: E402
from blender.pipeline.p78_render import aim_at, setup_hdri_look  # noqa: E402

TEX13_DIR = REPO_ROOT / "blender" / "textures" / "phase13"
EXPORTS_13 = REPO_ROOT / "blender" / "exports" / "phase13_cde_assets"
MASTERS_13 = REPO_ROOT / "blender" / "masters" / "phase13_cde_assets"
RENDERS_13 = REPO_ROOT / "blender" / "renders" / "phase13_cde_assets"
for _d in (EXPORTS_13, MASTERS_13, RENDERS_13):
    _d.mkdir(parents=True, exist_ok=True)


def make_p13_pbr(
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

    p_diff = TEX13_DIR / f"{prefix}_diff.png"
    p_rgh = TEX13_DIR / f"{prefix}_rough.png"
    p_nor = TEX13_DIR / f"{prefix}_nor.png"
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
            math_n = nodes.new("ShaderNodeMath")
            math_n.operation = "MULTIPLY"
            math_n.use_clamp = True
            math_n.inputs[1].default_value = rough_mult
            links.new(tr.outputs["Color"], math_n.inputs[0])
            links.new(math_n.outputs["Value"], bsdf.inputs["Roughness"])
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


def make_p13_decal(name: str, png_name: str, roughness: float = 0.72, alpha_clip: bool = False) -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name=name)
    nt = ensure_node_tree(mat)
    nodes, links = nt.nodes, nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    out.location = (560, 0)
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.location = (220, 0)
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    p = TEX13_DIR / png_name
    if p.exists():
        td = nodes.new("ShaderNodeTexImage")
        td.image = _load_img(p, "sRGB")
        links.new(td.outputs["Color"], bsdf.inputs["Base Color"])
        if alpha_clip:
            links.new(td.outputs["Alpha"], bsdf.inputs["Alpha"])
            if hasattr(mat, "blend_method"):
                mat.blend_method = "CLIP"
            if hasattr(mat, "alpha_threshold"):
                mat.alpha_threshold = 0.45
    bsdf.inputs["Roughness"].default_value = roughness
    return mat


def make_water_mat(name: str, color_rgb=(0.14, 0.36, 0.42), roughness: float = 0.08, alpha: float = 0.76) -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name=name)
    nt = ensure_node_tree(mat)
    nodes, links = nt.nodes, nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Base Color"].default_value = (*color_rgb, 1.0)
    bsdf.inputs["Roughness"].default_value = roughness
    bsdf.inputs["Alpha"].default_value = alpha
    if "IOR" in bsdf.inputs:
        bsdf.inputs["IOR"].default_value = 1.333
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    if hasattr(mat, "blend_method"):
        mat.blend_method = "BLEND"
    return mat


def make_mirror_mat(name: str = "P13_Silver_Mirror") -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name=name)
    nt = ensure_node_tree(mat)
    nodes, links = nt.nodes, nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Base Color"].default_value = (0.90, 0.93, 0.95, 1.0)
    bsdf.inputs["Metallic"].default_value = 0.98
    bsdf.inputs["Roughness"].default_value = 0.06
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return mat


def build_cde_palette() -> Dict[str, bpy.types.Material]:
    p = build_ab_palette()
    # District C/D/E PBR sets
    p["pool_tile_aqua"] = make_p13_pbr("P13_PoolTileAqua", "pool_tile_aqua", normal_strength=1.1, uv_scale=(2.0, 2.0), coat=0.35)
    p["pool_tile_red"] = make_p13_pbr("P13_PoolTileRed", "pool_tile_red_chipped", normal_strength=1.25, uv_scale=(2.0, 2.0), coat=0.2)
    p["chalk_limestone"] = make_p13_pbr("P13_ChalkLimestone", "chalk_limestone", normal_strength=1.35, uv_scale=(1.5, 1.5))
    p["dam_concrete_wet"] = make_p13_pbr("P13_DamConcreteWet", "dam_concrete_wet", normal_strength=1.3, uv_scale=(1.2, 1.2))
    p["hazard_yellow"] = make_p13_pbr("P13_HazardYellow", "hazard_yellow_stripe", normal_strength=0.9, uv_scale=(1.5, 1.5))
    p["canvas_slate"] = make_p13_pbr("P13_CanvasSlate", "canvas_slate", normal_strength=1.0, sheen=0.4)
    p["rope_orange"] = make_p13_pbr("P13_RopeOrange", "rope_orange", normal_strength=1.35, sheen=0.25)
    p["lemon_paint"] = make_p13_pbr("P13_LemonPaint", "lemon_survey_paint", normal_strength=0.8)
    p["lake_blue"] = make_p13_pbr("P13_LakeBlue", "lake_blue_painted", normal_strength=0.85)
    p["resort_red"] = make_p13_pbr("P13_ResortRed", "resort_red_canvas", normal_strength=1.0, sheen=0.35)
    p["water_pool"] = make_water_mat("P13_PoolWater", (0.12, 0.44, 0.48), roughness=0.05, alpha=0.72)
    p["water_sump"] = make_water_mat("P13_SumpWater", (0.09, 0.24, 0.28), roughness=0.10, alpha=0.78)
    p["mirror"] = make_mirror_mat("P13_SilverMirror")
    # Clean solid metals/paints (Iteration 2: stop reusing diagonal hazard stripes on non-hazard parts)
    m_py = bpy.data.materials.new("P13_PaintYellow")
    nt_py = ensure_node_tree(m_py)
    bsdf_py = nt_py.nodes.get("Principled BSDF")
    if bsdf_py:
        bsdf_py.inputs["Base Color"].default_value = (0.84, 0.68, 0.14, 1.0)
        bsdf_py.inputs["Roughness"].default_value = 0.42
        bsdf_py.inputs["Metallic"].default_value = 0.08
    p["paint_yellow"] = m_py
    m_br = bpy.data.materials.new("P13_BrassClean")
    nt_br = ensure_node_tree(m_br)
    bsdf_br = nt_br.nodes.get("Principled BSDF")
    if bsdf_br:
        bsdf_br.inputs["Base Color"].default_value = (0.74, 0.56, 0.24, 1.0)
        bsdf_br.inputs["Roughness"].default_value = 0.28
        bsdf_br.inputs["Metallic"].default_value = 0.92
    p["brass_clean"] = m_br
    m_gl = make_water_mat("P13_GlassLens", (0.78, 0.88, 0.90), roughness=0.04, alpha=0.32)
    p["glass_lens"] = m_gl
    # Emissive warning/guide materials
    p["emit_red"] = make_emissive_textured("P13_EmitRed", 0xE63028, strength=5.0)
    p["emit_amber"] = make_emissive_textured("P13_EmitAmber", 0xF0A624, strength=4.5)
    p["emit_luminous"] = make_emissive_textured("P13_EmitLuminous", 0xC8F0A8, strength=3.0)
    p["emit_warm_lamp"] = make_emissive_textured("P13_EmitWarmLamp", 0xFFD27D, strength=4.0)
    # Narrative decals
    p["decal_flood_gauge"] = make_p13_decal("P13_Decal_FloodGauge", "decal_c1_flood_gauge.png")
    p["decal_room_69"] = make_p13_decal("P13_Decal_Room69", "decal_c2_room_digit_69.png")
    p["decal_still_eight"] = make_p13_decal("P13_Decal_StillEight", "decal_d1_still_eight.png")
    p["decal_red_stripe"] = make_p13_decal("P13_Decal_RedStripe", "decal_s23_red_stripe.png")
    p["decal_frog"] = make_p13_decal("P13_Decal_Frog", "decal_e4_painted_frog.png", alpha_clip=True)
    p["decal_handprint"] = make_p13_decal("P13_Decal_Handprint", "decal_b09_white_handprint.png", alpha_clip=True)
    p["decal_lane_1"] = make_p13_decal("P13_Decal_Lane1", "decal_b05_lane_1.png")
    p["decal_lane_2"] = make_p13_decal("P13_Decal_Lane2", "decal_b05_lane_2.png")
    p["decal_lane_3"] = make_p13_decal("P13_Decal_Lane3", "decal_b05_lane_3.png")
    p["decal_lane_4"] = make_p13_decal("P13_Decal_Lane4", "decal_b05_lane_4.png")
    p["decal_survey_map"] = make_p13_decal("P13_Decal_SurveyMap", "decal_survey_map.png")
    p["decal_muster"] = make_p13_decal("P13_Decal_Muster", "decal_d1_muster_board.png")
    p["decal_long_noon"] = make_p13_decal("P13_Decal_LongNoon", "decal_e2_long_noon.png")
    p["decal_choir_bars"] = make_p13_decal("P13_Decal_ChoirBars", "decal_b08_choir_bars.png")
    return p


def _pick_mat(pal: Dict[str, bpy.types.Material], *keys: str) -> bpy.types.Material:
    for k in keys:
        if k in pal:
            return pal[k]
    return next(iter(pal.values()))


def export_cde_package(
    asset_id: str,
    category: str,
    objs: Sequence[bpy.types.Object],
    render_sheet: bool = True,
    samples: int = 16,
    tile_size: Tuple[int, int] = (480, 300),
    hero_angle_deg: float = 35.0,
    ground_to_z0: bool = True,
) -> dict:
    """Export GLB, stats JSON, and optional 4-angle Cycles contact sheet."""
    out_dir = EXPORTS_13 / category
    ren_dir = RENDERS_13 / category / asset_id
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
    """Reusable 2-bay outpost shell with rear gap, corrugated lean-to roof, bench & salvage cabinet."""
    bm = bmesh.new()
    # Concrete slab
    bm_box(bm, (0, 0, 0.14), (7.6, 5.2, 0.28), bevel=0.02, mat_idx=m_conc)
    # 6 structural steel posts (2 bays)
    for px in (-3.5, 0.0, 3.5):
        for py in (-2.3, 2.3):
            bm_box(bm, (px, py, 1.85), (0.18, 0.18, 3.14), bevel=0.01, mat_idx=m_metal)
    # Back wall with rear gap on right bay
    bm_corrugated_panel(bm, (-1.75, -2.3, 1.72), 3.35, 2.86, rot=(math.pi * 0.5, 0, 0), ribs=14, mat_idx=m_wall)
    bm_corrugated_panel(bm, (2.35, -2.3, 1.72), 2.15, 2.86, rot=(math.pi * 0.5, 0, 0), ribs=9, mat_idx=m_wall)
    # Side walls (partial open front)
    bm_corrugated_panel(bm, (-3.5, -0.3, 1.72), 3.9, 2.86, rot=(math.pi * 0.5, 0, math.pi * 0.5), ribs=14, mat_idx=m_wall)
    bm_corrugated_panel(bm, (3.5, -0.8, 1.72), 2.9, 2.86, rot=(math.pi * 0.5, 0, math.pi * 0.5), ribs=10, mat_idx=m_wall)
    # Sloped corrugated roof with fascia
    bm_corrugated_roof(bm, (0, 0, 3.42), 8.2, 5.9, pitch_y=0.09, ribs=22, depth=0.06, mat_idx=m_roof)
    for py in (-2.85, 2.85):
        bm_box(bm, (0, py, 3.30 + (-0.25 if py > 0 else 0.25)), (8.2, 0.08, 0.20), bevel=0.01, mat_idx=m_accent)
    # Workbench + salvage cabinet
    bm_box(bm, (-2.1, -1.65, 0.90), (2.2, 0.72, 0.08), bevel=0.01, mat_idx=m_wood)
    for lx in (-3.05, -1.15):
        bm_box(bm, (lx, -1.65, 0.54), (0.08, 0.64, 0.72), bevel=0.008, mat_idx=m_metal)
    build_salvage_cabinet(bm, (2.4, -1.8, 0.28), 0.0, m_metal, m_accent, m_dark)
    if extra_fn is not None:
        extra_fn(bm)
    return add_bm_obj(name, bm, mats)


def add_shed_roof_sealed(
    bm: bmesh.types.BMesh,
    roof_z: float,
    pitch: float,
    width_x: float,
    depth_y: float,
    wall_half_x: float,
    wall_half_y: float,
    wall_top_z: float,
    wall_thick: float,
    mat_roof: int,
    mat_fascia: int,
    mat_wall: int,
) -> None:
    """Build a watertight shed roof with exact fascia eaves, sloped side gable wedges, and high-edge frieze wall."""
    from mathutils import Euler as _Euler, Vector as _Vec

    _rm = _Euler((math.pi * 0.5 + pitch, 0.0, 0.0), "XYZ").to_matrix()
    half_d = depth_y * 0.5 - 0.04
    _p_pos = _Vec((0, 0, roof_z)) + _rm @ _Vec((0, 0, half_d))
    _p_neg = _Vec((0, 0, roof_z)) + _rm @ _Vec((0, 0, -half_d))
    bm_corrugated_roof(bm, (0, 0, roof_z), width_x, depth_y, pitch_y=pitch, ribs=18, mat_idx=mat_roof)
    bm_box(bm, (0, _p_pos.y, _p_pos.z - 0.06), (width_x + 0.04, 0.09, 0.22), bevel=0.008, mat_idx=mat_fascia)
    bm_box(bm, (0, _p_neg.y, _p_neg.z - 0.06), (width_x + 0.04, 0.09, 0.22), bevel=0.008, mat_idx=mat_fascia)

    # Exact roof underside Z at any world Y (derived from verified rm: s=-y/cos(p) => z=roof_z + y*tan(p))
    tan_p = math.tan(pitch)
    z_low = max(wall_top_z + 0.02, roof_z - wall_half_y * tan_p - 0.05)
    z_high = max(wall_top_z + 0.02, roof_z + wall_half_y * tan_p - 0.05)
    ht = wall_thick * 0.5

    # Closed sloped trapezoidal gable infill prisms on left & right walls
    for sx in (-wall_half_x, wall_half_x):
        pts_in = [
            (sx - ht, -wall_half_y, wall_top_z - 0.02),
            (sx - ht,  wall_half_y, wall_top_z - 0.02),
            (sx - ht,  wall_half_y, z_high),
            (sx - ht, -wall_half_y, z_low),
        ]
        pts_out = [(x + wall_thick, y, z) for (x, y, z) in pts_in]
        vi = [bm.verts.new(p) for p in pts_in]
        vo = [bm.verts.new(p) for p in pts_out]
        for face_vs in (
            (vi[0], vi[3], vi[2], vi[1]),
            (vo[0], vo[1], vo[2], vo[3]),
            (vi[0], vi[1], vo[1], vo[0]),
            (vi[1], vi[2], vo[2], vo[1]),
            (vi[2], vi[3], vo[3], vo[2]),
            (vi[3], vi[0], vo[0], vo[3]),
        ):
            f = bm.faces.new(face_vs)
            f.material_index = mat_wall

    # Sealed frieze header above the high (+Y) front wall meeting the roof underside flush
    frieze_h = max(0.06, z_high - (wall_top_z - 0.02))
    bm_box(
        bm,
        (0.0, wall_half_y - 0.0, (wall_top_z - 0.02) + frieze_h * 0.5),
        (wall_half_x * 2.0 + wall_thick, wall_thick, frieze_h),
        bevel=0.006,
        mat_idx=mat_wall,
    )
    # Sealed low-side (-Y) closure header if small clearance gap exists
    low_h = z_low - (wall_top_z - 0.02)
    if low_h > 0.02:
        bm_box(
            bm,
            (0.0, -wall_half_y, (wall_top_z - 0.02) + low_h * 0.5),
            (wall_half_x * 2.0 + wall_thick, wall_thick, low_h),
            bevel=0.004,
            mat_idx=mat_wall,
        )

