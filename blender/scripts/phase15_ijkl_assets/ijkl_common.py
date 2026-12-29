#!/usr/bin/env python3
"""Shared Blender 4.x toolkit for Phase 15 Second Bell Districts I, J, K & L assets.

Reuses geometry primitives from phase12/phase14 and provides:
- Cohesive District I (West Road), J (Ration Row), K (Rail End), L (Reed Port) PBR materials
- Narrative signage decals & helipad surface texture
- Grounded Z=0 glTF 2.0 export, topology validation, stats JSON, and Cycles 4-angle contact sheets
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

from blender.scripts.phase14_fgh_assets.fgh_common import (  # noqa: E402
    _compute_bounds,
    _configure_cycles_safe,
    _mesh_topology_check,
    _parse_glb_header_and_stats,
    add_bm_obj,
    bm_arch_span,
    bm_box,
    bm_box_xf,
    bm_catenary,
    bm_chain,
    bm_chair_legged,
    bm_corrugated_panel,
    bm_corrugated_roof,
    bm_curtain_drape,
    bm_cyl,
    bm_cyl_xf,
    bm_detailed_window,
    bm_framed_window,
    bm_ibeam,
    bm_ladder,
    bm_lattice_pylon,
    bm_pa_horn_flare as _raw_bm_pa_horn_flare,
    bm_pitched_shingle_roof,
    bm_prism_gable,
    bm_railing,
    bm_staircase,
    bm_strut,
    bm_table_legged,
    bm_torus as _raw_bm_torus,
    bm_tube,
    build_outpost_2bay as build_outpost_bay_2x4,
    build_salvage_cabinet,
    build_walkup_home_shell,
    clear_scene,
    ensure_node_tree,
    make_emissive_textured,
    make_sheet,
    make_solid_pbr,
    smart_box_uv_unassigned,
)
from blender.pipeline.p78_materials import _load_img  # noqa: E402
from blender.pipeline.p78_render import aim_at, setup_hdri_look  # noqa: E402


def clear_scene():
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.object.delete(use_global=False)
    for col in (bpy.data.meshes, bpy.data.lights, bpy.data.cameras, bpy.data.curves):
        for datablock in list(col):
            if datablock.users == 0:
                col.remove(datablock)


def bm_torus(bm, center, major_r, minor_r, segs_maj=24, segs_min=10, rot=(0.0, 0.0, 0.0), mat_idx=0, smooth=True):
    _raw_bm_torus(bm, center, major_r, minor_r, major_seg=segs_maj, minor_seg=segs_min, rot=rot, mat_idx=mat_idx, smooth=smooth)


def bm_pa_horn_flare(bm, base, rot=(0.0, 0.0, 0.0), length=0.72, mouth_r=0.36, mat_idx=0, mat_dark=0):
    _raw_bm_pa_horn_flare(bm, base, aim_rot=rot, length=length, mouth_r=mouth_r, mat_body=mat_idx, mat_dark=mat_dark, mat_bracket=mat_dark)

TEX15_DIR = REPO_ROOT / "blender" / "textures" / "phase15"
EXPORTS_15 = REPO_ROOT / "blender" / "exports" / "phase15_ijkl_assets"
MASTERS_15 = REPO_ROOT / "blender" / "masters" / "phase15_ijkl_assets"
RENDERS_15 = REPO_ROOT / "blender" / "renders" / "phase15_ijkl_assets"
for _d in (EXPORTS_15, MASTERS_15, RENDERS_15):
    _d.mkdir(parents=True, exist_ok=True)


def make_p15_pbr(
    name: str,
    prefix: str,
    metallic: float = 0.0,
    normal_strength: float = 1.2,
    uv_scale: Tuple[float, float] = (1.0, 1.0),
    rough_mult: float = 1.0,
    coat: float = 0.0,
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

    p_diff = TEX15_DIR / f"{prefix}_diff.png"
    p_rgh = TEX15_DIR / f"{prefix}_rough.png"
    p_nor = TEX15_DIR / f"{prefix}_nor.png"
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
            mul = nodes.new("ShaderNodeMath")
            mul.operation = "MULTIPLY"
            mul.use_clamp = True
            mul.inputs[1].default_value = rough_mult
            links.new(tr.outputs["Color"], mul.inputs[0])
            links.new(mul.outputs["Value"], bsdf.inputs["Roughness"])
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
    if coat > 0.0 and "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = coat
    return mat


def make_p15_decal(name: str, filename: str, roughness: float = 0.48) -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name=name)
    nt = ensure_node_tree(mat)
    nodes, links = nt.nodes, nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Roughness"].default_value = roughness
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    p = TEX15_DIR / filename
    if p.exists():
        tex = nodes.new("ShaderNodeTexImage")
        tex.image = _load_img(p, "sRGB")
        tex.extension = "CLIP"
        links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
    return mat


def make_p15_emissive(name: str, rgb: Tuple[float, float, float], strength: float = 4.0) -> bpy.types.Material:
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    mat = bpy.data.materials.new(name=name)
    nt = ensure_node_tree(mat)
    bsdf = nt.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = (*rgb, 1.0)
        bsdf.inputs["Roughness"].default_value = 0.25
        if "Emission Color" in bsdf.inputs:
            bsdf.inputs["Emission Color"].default_value = (*rgb, 1.0)
            bsdf.inputs["Emission Strength"].default_value = strength
    return mat


def build_ijkl_palette() -> Dict[str, bpy.types.Material]:
    """Full PBR material palette shared across Districts I, J, K, L."""
    return {
        # District I
        "asphalt_wet": make_p15_pbr("IJKL_AsphaltWet", "wet_slate_asphalt", rough_mult=0.85, coat=0.25),
        "clinic_cream": make_p15_pbr("IJKL_ClinicCream", "clinic_cream_render"),
        "laundry_blue": make_p15_pbr("IJKL_LaundryBlue", "laundry_blue_plaster"),
        "garden_plaster": make_p15_pbr("IJKL_GardenPlaster", "garden_plaster_warm"),
        # District J
        "awning_orange": make_p15_pbr("IJKL_AwningOrange", "awning_dull_orange", rough_mult=1.05),
        "flour_timber": make_p15_pbr("IJKL_FlourTimber", "flour_dust_timber"),
        "frost_steel": make_p15_pbr("IJKL_FrostSteel", "freezer_frost_steel", metallic=0.55, coat=0.2),
        "market_brick": make_p15_pbr("IJKL_MarketBrick", "market_brick_soot"),
        # District K
        "galv_steel": make_p15_pbr("IJKL_GalvSteel", "galvanized_corrugated", metallic=0.72),
        "ballast_grease": make_p15_pbr("IJKL_BallastGrease", "greasy_ballast", normal_strength=1.5),
        "rail_red": make_p15_pbr("IJKL_RailRed", "rail_painted_red", metallic=0.18, coat=0.25),
        "coach_wood": make_p15_pbr("IJKL_CoachWood", "coach_varnish_wood", coat=0.35),
        # District L
        "pontoon_yellow": make_p15_pbr("IJKL_PontoonYellow", "pontoon_faded_yellow", rough_mult=0.95),
        "dock_timber": make_p15_pbr("IJKL_DockTimber", "reed_mud_timber"),
        "tug_hull": make_p15_pbr("IJKL_TugHull", "tug_hull_weathered", metallic=0.52),
        "tide_stripes": make_p15_pbr("IJKL_TideStripes", "tide_paint_stripes"),
        # Core solids & metals
        "concrete": make_solid_pbr("IJKL_Concrete", (0.50, 0.50, 0.48), roughness=0.82),
        "dark_iron": make_p15_pbr("IJKL_DarkIron", "brushed_dark_iron", metallic=0.85, normal_strength=1.1),
        "brass": make_p15_pbr("IJKL_Brass", "aged_brass_metal", metallic=0.92, normal_strength=1.0),
        "copper": make_p15_pbr("IJKL_Copper", "oxidized_copper", metallic=0.90, normal_strength=1.0),
        "glass": make_solid_pbr("IJKL_Glass", (0.62, 0.76, 0.84), roughness=0.08, metallic=0.05, alpha=0.38),
        "white_ring": make_solid_pbr("IJKL_WhiteRing", (0.92, 0.91, 0.88), roughness=0.55),
        "safety_green": make_solid_pbr("IJKL_SafetyGreen", (0.14, 0.48, 0.30), roughness=0.48),
        "wax_red": make_solid_pbr("IJKL_WaxRed", (0.62, 0.10, 0.10), roughness=0.28, metallic=0.0),
        "ochre_rope": make_solid_pbr("IJKL_OchreRope", (0.76, 0.56, 0.22), roughness=0.88),
        "teal_shell": make_p15_pbr("IJKL_TealShell", "teal_rain_shell", normal_strength=1.1, coat=0.18),
        "olive_canvas": make_p15_pbr("IJKL_OliveCanvas", "olive_canvas_weave", normal_strength=1.2),
        "rubber_blue": make_p15_pbr("IJKL_RubberBlue", "wader_rubber_blue", normal_strength=1.0, coat=0.15),
        "rubber_black": make_p15_pbr("IJKL_RubberBlack", "matte_rubber_black", normal_strength=0.9),
        "cream_phone": make_solid_pbr("IJKL_CreamPhone", (0.86, 0.82, 0.70), roughness=0.32),
        "blue_cable": make_solid_pbr("IJKL_BlueCable", (0.16, 0.42, 0.76), roughness=0.42),
        "reed_silver": make_solid_pbr("IJKL_ReedSilver", (0.62, 0.64, 0.54), roughness=0.86),
        "paper_cream": make_p15_pbr("IJKL_PaperCream", "cream_paper_grain", normal_strength=0.8),
        "ice_frost": make_solid_pbr("IJKL_IceFrost", (0.78, 0.90, 0.96), roughness=0.18, alpha=0.82),
        "blue_lid": make_solid_pbr("IJKL_BlueLid", (0.16, 0.38, 0.72), roughness=0.36),
        "amber_resin": make_solid_pbr("IJKL_AmberResin", (0.82, 0.50, 0.12), roughness=0.14, alpha=0.88),
        # Emissives
        "emit_amber": make_p15_emissive("IJKL_EmitAmber", (1.0, 0.72, 0.24), strength=5.0),
        "emit_blue": make_p15_emissive("IJKL_EmitBlue", (0.28, 0.68, 1.0), strength=5.5),
        "emit_red": make_p15_emissive("IJKL_EmitRed", (1.0, 0.20, 0.16), strength=5.5),
        "emit_green": make_p15_emissive("IJKL_EmitGreen", (0.22, 0.92, 0.44), strength=5.0),
        # Decals
        "decal_helipad": make_p15_decal("IJKL_DecalHelipad", "decal_i2_sector07_h.png", roughness=0.65),
        "decal_i1": make_p15_decal("IJKL_DecalI1", "decal_i1_intake.png"),
        "decal_i2_board": make_p15_decal("IJKL_DecalI2Board", "decal_i2_weather_board.png"),
        "decal_i3": make_p15_decal("IJKL_DecalI3", "decal_i3_laundry_drum.png"),
        "decal_j1": make_p15_decal("IJKL_DecalJ1", "decal_j1_ration_72.png"),
        "decal_j2": make_p15_decal("IJKL_DecalJ2", "decal_j2_bottle_score.png"),
        "decal_j3": make_p15_decal("IJKL_DecalJ3", "decal_j3_cold_store.png"),
        "decal_j4": make_p15_decal("IJKL_DecalJ4", "decal_j4_feed_symbols.png"),
        "decal_k1": make_p15_decal("IJKL_DecalK1", "decal_k1_ticket_schedule.png"),
        "decal_k2": make_p15_decal("IJKL_DecalK2", "decal_k2_48_seats.png"),
        "decal_k3": make_p15_decal("IJKL_DecalK3", "decal_k3_baggage_spur.png"),
        "decal_k4": make_p15_decal("IJKL_DecalK4", "decal_k4_dispatch_points.png"),
        "decal_l1": make_p15_decal("IJKL_DecalL1", "decal_l1_knot_board.png"),
        "decal_l2": make_p15_decal("IJKL_DecalL2", "decal_l2_mooring_rings.png"),
        "decal_l3": make_p15_decal("IJKL_DecalL3", "decal_l3_compass_drawer.png"),
        "decal_l4": make_p15_decal("IJKL_DecalL4", "decal_l4_tide_clock.png"),
    }


def add_sign_panel(name: str, center, size_wh: Tuple[float, float], mat: bpy.types.Material, rot_euler=(math.pi * 0.5, 0.0, 0.0), thickness: float = 0.025) -> bpy.types.Object:
    """Create a watertight, manifold 3D decal sign plaque with UVs cleanly mapped on both faces."""
    bm = bmesh.new()
    uv_layer = bm.loops.layers.uv.new("UVMap")
    hw, hh, ht = size_wh[0] * 0.5, size_wh[1] * 0.5, thickness * 0.5
    # Front (z=+ht) and back (z=-ht) vertices
    f0 = bm.verts.new((-hw, -hh, ht))
    f1 = bm.verts.new((hw, -hh, ht))
    f2 = bm.verts.new((hw, hh, ht))
    f3 = bm.verts.new((-hw, hh, ht))
    b0 = bm.verts.new((-hw, -hh, -ht))
    b1 = bm.verts.new((hw, -hh, -ht))
    b2 = bm.verts.new((hw, hh, -ht))
    b3 = bm.verts.new((-hw, hh, -ht))
    ff = bm.faces.new((f0, f1, f2, f3))
    fb = bm.faces.new((b3, b2, b1, b0))
    sides = [
        bm.faces.new((b0, b1, f1, f0)),
        bm.faces.new((b1, b2, f2, f1)),
        bm.faces.new((b2, b3, f3, f2)),
        bm.faces.new((b3, b0, f0, f3)),
    ]
    uvs = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
    for loop, uv in zip(ff.loops, uvs):
        loop[uv_layer].uv = uv
    for loop, uv in zip(fb.loops, uvs):
        loop[uv_layer].uv = uv
    for s in sides:
        for loop in s.loops:
            loop[uv_layer].uv = (0.02, 0.02)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    obj = add_bm_obj(name, bm, [mat])
    obj.location = Vector(center)
    obj.rotation_euler = rot_euler
    return obj


def export_ijkl_package(
    asset_id: str,
    category: str,
    objs: Sequence[bpy.types.Object],
    render_sheet: bool = False,
    samples: int = 12,
    tile_size: Tuple[int, int] = (480, 300),
    hero_angle_deg: float = 35.0,
    ground_to_z0: bool = True,
) -> dict:
    """Export GLB + stats JSON (+ optional 4-angle Cycles contact sheet) into phase15_ijkl_assets."""
    out_dir = EXPORTS_15 / category
    ren_dir = RENDERS_15 / category / asset_id
    out_dir.mkdir(parents=True, exist_ok=True)
    if render_sheet:
        ren_dir.mkdir(parents=True, exist_ok=True)

    mesh_objs = [o for o in objs if o.type == "MESH"]
    if ground_to_z0 and mesh_objs:
        bpy.context.view_layer.update()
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
