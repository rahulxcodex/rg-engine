"""Build Phase 1: Materials & Lighting Studio (`P1_Materials_And_Lighting.blend`).

Generates:
- 32 image-backed Principled BSDF PBR materials across ALL 17 Master Prompt categories
  (metals, painted metal, wood, concrete, asphalt, plaster, brick, glass, rubber,
   plastic, fabric, leather, skin, foliage, soil, mud, water) with dry, wet, rusty,
   and damaged variants.
- Sculpted beveled UV-mapped material shaderballs + recessed pedestal rings (clean manifold).
- Seamless 3x3m tiled ground/surface planes to prove zero visible tiling seams.
- Studio renders under ALL 4 CC0 HDRI looks: overcast, cold_dawn, sodium_dusk, moonlit_rain.
- Contact sheets + isolated GLB export + full validation JSON report.
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path

import bmesh
import bpy

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT / "blender" / "pipeline"))

from p12_core import (
    CC0_DIR,
    P1_TEX_DIR,
    export_isolated_glb,
    make_pbr_material,
    reset_scene,
    setup_lookdev,
)
from p12_render import make_contact_sheet, render_under_looks, render_view
from p12_validators import validate_export, validate_mesh, validate_textures

MASTERS_DIR = REPO_ROOT / "blender" / "masters" / "phase01_materials"
EXPORTS_DIR = REPO_ROOT / "blender" / "exports" / "phase01_materials"
RENDERS_DIR = REPO_ROOT / "blender" / "renders" / "phase01" / "P1_Materials_And_Lighting"
MANIFEST_PATH = REPO_ROOT / "blender" / "manifests" / "phase01_materials.json"

for d in (MASTERS_DIR, EXPORTS_DIR, RENDERS_DIR, MANIFEST_PATH.parent):
    d.mkdir(parents=True, exist_ok=True)


def build_material_library() -> list[tuple[str, bpy.types.Material]]:
    """Create all 32 Phase 1 PBR materials backed strictly by packed local image maps."""
    specs: list[tuple[str, dict]] = [
        # Row 0: Metals & Painted Metals
        ("M_Metal_Brushed_Dry", dict(folder=CC0_DIR / "metal_brushed", metallic=1.0, roughness_scale=0.80, normal_strength=1.0, uv_scale=(2, 2))),
        ("M_Metal_Brushed_Wet", dict(folder=CC0_DIR / "metal_brushed", metallic=1.0, roughness_scale=0.30, coat_weight=0.95, coat_roughness=0.03, normal_strength=0.9, uv_scale=(2, 2))),
        ("M_Metal_Rusty", dict(folder=CC0_DIR / "rust_metal", metallic=0.65, roughness_scale=1.05, normal_strength=1.45, uv_scale=(2, 2))),
        ("M_PaintedMetal_Enamel_Dry", dict(folder=CC0_DIR / "painted_metal", tint=(0.14, 0.34, 0.24), tint_strength=0.78, metallic=0.38, roughness_scale=0.72, normal_strength=0.85, uv_scale=(2, 2))),
        ("M_PaintedMetal_Enamel_Damaged", dict(folder=CC0_DIR / "rust_metal", tint=(0.64, 0.26, 0.14), tint_strength=0.58, metallic=0.45, roughness_scale=0.90, normal_strength=1.35, uv_scale=(2, 2))),
        ("M_PaintedMetal_Enamel_Wet", dict(folder=CC0_DIR / "painted_metal", tint=(0.82, 0.28, 0.10), tint_strength=0.80, metallic=0.34, roughness_scale=0.28, coat_weight=1.0, coat_roughness=0.03, normal_strength=0.80, uv_scale=(2, 2))),
        ("M_Wood_Planks_Dry", dict(folder=CC0_DIR / "wood_planks", metallic=0.0, roughness_scale=1.05, normal_strength=1.35, uv_scale=(2, 2))),
        ("M_Wood_Planks_Wet", dict(folder=CC0_DIR / "wood_planks", tint=(0.48, 0.42, 0.36), tint_strength=0.62, metallic=0.0, roughness_scale=0.38, coat_weight=0.90, coat_roughness=0.05, normal_strength=1.25, uv_scale=(2, 2))),
        # Row 1: Masonry, Concrete, Asphalt, Plaster (distinct real-world values!)
        ("M_Concrete_Dry", dict(folder=CC0_DIR / "concrete", tint=(0.52, 0.51, 0.49), tint_strength=0.58, roughness_scale=1.02, normal_strength=1.45, uv_scale=(1.6, 1.6))),
        ("M_Concrete_Wet", dict(folder=CC0_DIR / "concrete", tint=(0.24, 0.26, 0.28), tint_strength=0.72, roughness_scale=0.34, coat_weight=0.88, coat_roughness=0.05, normal_strength=1.35, uv_scale=(1.6, 1.6))),
        ("M_Concrete_Damaged", dict(folder=CC0_DIR / "concrete_damaged", tint=(0.46, 0.42, 0.38), tint_strength=0.55, roughness_scale=1.08, normal_strength=1.65, uv_scale=(1.6, 1.6))),
        ("M_Asphalt_Dry", dict(folder=CC0_DIR / "asphalt", tint=(0.40, 0.40, 0.42), tint_strength=0.55, roughness_scale=1.08, normal_strength=1.45, uv_scale=(1.5, 1.5))),
        ("M_Asphalt_Wet", dict(folder=CC0_DIR / "asphalt", tint=(0.18, 0.20, 0.23), tint_strength=0.75, roughness_scale=0.26, coat_weight=1.0, coat_roughness=0.025, normal_strength=1.30, uv_scale=(1.5, 1.5))),
        ("M_Plaster_Dry", dict(folder=CC0_DIR / "plaster", tint=(0.86, 0.74, 0.56), tint_strength=0.62, roughness_scale=1.04, normal_strength=1.35, uv_scale=(1.8, 1.8))),
        ("M_Plaster_Damaged", dict(folder=CC0_DIR / "plaster_damaged", tint=(0.64, 0.46, 0.36), tint_strength=0.58, roughness_scale=1.08, normal_strength=1.55, uv_scale=(1.8, 1.8))),
        ("M_Brick_Dry", dict(folder=CC0_DIR / "red_brick", tint=(0.76, 0.38, 0.28), tint_strength=0.42, roughness_scale=1.02, normal_strength=1.75, uv_scale=(1.5, 1.5))),
        # Row 2: Brick Wet, Glass, Rubber, Plastic, Fabric
        ("M_Brick_Wet", dict(folder=CC0_DIR / "red_brick", tint=(0.44, 0.26, 0.22), tint_strength=0.62, roughness_scale=0.36, coat_weight=0.86, coat_roughness=0.05, normal_strength=1.65, uv_scale=(1.5, 1.5))),
        ("M_Glass_Clear_Dry", dict(base_color=(0.86, 0.93, 0.96, 1.0), metallic=0.0, roughness=0.025, transmission=0.96, ior=1.52, alpha=0.32)),
        ("M_Glass_Rain_Wet", dict(base_color=(0.76, 0.86, 0.92, 1.0), normal_path=P1_TEX_DIR / "rain_glass_normal.png", roughness_path=P1_TEX_DIR / "rain_glass_roughness.png", metallic=0.0, transmission=0.92, ior=1.52, coat_weight=1.0, coat_roughness=0.02, normal_strength=1.25, uv_scale=(2, 2))),
        ("M_Rubber_Dry", dict(folder=CC0_DIR / "rubber", tint=(0.24, 0.24, 0.26), tint_strength=0.55, roughness_scale=1.02, normal_strength=1.15, uv_scale=(2, 2))),
        ("M_Rubber_Wet", dict(folder=CC0_DIR / "rubber", tint=(0.14, 0.15, 0.17), tint_strength=0.65, roughness_scale=0.32, coat_weight=0.94, coat_roughness=0.04, normal_strength=1.15, uv_scale=(2, 2))),
        ("M_Plastic_Matte", dict(folder=CC0_DIR / "plastic", tint=(0.18, 0.22, 0.21), tint_strength=0.72, roughness_scale=0.86, normal_strength=0.95, uv_scale=(2, 2))),
        ("M_Plastic_Scuffed", dict(normal_path=P1_TEX_DIR / "plastic_micro_normal.png", roughness_path=P1_TEX_DIR / "plastic_micro_roughness.png", base_color=(0.24, 0.34, 0.40, 1.0), roughness_scale=1.0, normal_strength=1.2, uv_scale=(3, 3))),
        ("M_Fabric_Olive_Dry", dict(folder=CC0_DIR / "fabric_olive", tint=(0.34, 0.40, 0.24), tint_strength=0.74, roughness_scale=1.10, normal_strength=1.40, uv_scale=(2.5, 2.5))),
        # Row 3: Fabric Wet, Leather, Skin, Foliage, Soil, Mud, Water
        ("M_Fabric_Olive_Wet", dict(folder=CC0_DIR / "fabric_olive", tint=(0.16, 0.20, 0.12), tint_strength=0.78, roughness_scale=0.50, coat_weight=0.45, coat_roughness=0.12, normal_strength=1.35, uv_scale=(2.5, 2.5))),
        ("M_Leather_Dark_Dry", dict(folder=CC0_DIR / "leather_dark", tint=(0.40, 0.30, 0.24), tint_strength=0.50, roughness_scale=0.90, normal_strength=1.25, uv_scale=(2, 2))),
        ("M_Leather_Tan_Worn", dict(folder=CC0_DIR / "leather_tan", tint=(0.74, 0.52, 0.34), tint_strength=0.52, roughness_scale=0.84, normal_strength=1.25, uv_scale=(2, 2))),
        ("M_Skin_Human", dict(color_path=P1_TEX_DIR / "skin_color.png", normal_path=P1_TEX_DIR / "skin_normal.png", roughness_path=P1_TEX_DIR / "skin_roughness.png", subsurface=0.20, roughness_scale=0.94, normal_strength=0.95, uv_scale=(2, 2))),
        ("M_Foliage_Moss", dict(folder=CC0_DIR / "moss_foliage", tint=(0.44, 0.58, 0.28), tint_strength=0.55, roughness_scale=1.08, normal_strength=1.65, uv_scale=(2, 2))),
        ("M_Soil_Dry", dict(folder=CC0_DIR / "forest_floor", tint=(0.68, 0.56, 0.44), tint_strength=0.38, roughness_scale=1.08, normal_strength=1.45, uv_scale=(2, 2))),
        ("M_Mud_Wet", dict(folder=CC0_DIR / "mud_soil", tint=(0.34, 0.28, 0.22), tint_strength=0.65, roughness_scale=0.30, coat_weight=0.96, coat_roughness=0.04, normal_strength=1.45, uv_scale=(2, 2))),
        ("M_Water_Rippled", dict(base_color=(0.10, 0.24, 0.28, 1.0), normal_path=P1_TEX_DIR / "water_normal.png", roughness_path=P1_TEX_DIR / "water_roughness.png", metallic=0.0, transmission=0.92, ior=1.333, coat_weight=1.0, coat_roughness=0.02, normal_strength=1.25, uv_scale=(2.5, 2.5))),
    ]
    mats = []
    for name, kw in specs:
        mats.append((name, make_pbr_material(name, **kw)))
    return mats


def make_shaderball(name: str, loc: tuple[float, float, float], mat: bpy.types.Material, radius: float = 0.27) -> bpy.types.Object:
    """Create a pole-free subdivided quad-sphere (zero top UV ring/pinch!) with box-projected UVs."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=2.0)
    bmesh.ops.subdivide_edges(bm, edges=list(bm.edges), cuts=8, use_grid_fill=True)
    for v in bm.verts:
        n = v.co.normalized()
        v.co = n * radius
        v.co.z += radius + 0.032

    uv_layer = bm.loops.layers.uv.new("UVMap")
    for f in bm.faces:
        f.smooth = True
        n = f.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for loop in f.loops:
            p = loop.vert.co
            pz = p.z - (radius + 0.032)
            if az >= ax and az >= ay:
                loop[uv_layer].uv = (p.x / (2.0 * radius) + 0.5, p.y / (2.0 * radius) + 0.5)
            elif ax >= ay:
                loop[uv_layer].uv = (p.y / (2.0 * radius) + 0.5, pz / (2.0 * radius) + 0.5)
            else:
                loop[uv_layer].uv = (p.x / (2.0 * radius) + 0.5, pz / (2.0 * radius) + 0.5)

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()

    obj = bpy.data.objects.new(name, me)
    obj.location = loc
    obj.data.materials.append(mat)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def make_pedestal_ring(name: str, loc: tuple[float, float, float], mat: bpy.types.Material, radius: float = 0.23) -> bpy.types.Object:
    """Clean revolved smooth stepped plinth ring (zero bevel-pinch tick artifacts)."""
    profile = [
        (0.0, 0.0),
        (radius * 1.14, 0.0),
        (radius * 1.14, 0.012),
        (radius * 1.07, 0.024),
        (radius * 1.02, 0.044),
        (radius * 0.96, 0.056),
        (radius * 0.88, 0.058),
        (0.0, 0.058),
    ]
    segs = 48
    bm = bmesh.new()
    rings = []
    center_bot = bm.verts.new((0.0, 0.0, 0.0))
    center_top = bm.verts.new((0.0, 0.0, profile[-1][1]))
    for r, z in profile[1:-1]:
        ring = []
        for s in range(segs):
            ang = (s / segs) * 2.0 * math.pi
            ring.append(bm.verts.new((math.cos(ang) * r, math.sin(ang) * r, z)))
        rings.append(ring)

    uv_layer = bm.loops.layers.uv.new("UVMap")
    for k in range(len(rings) - 1):
        for s in range(segs):
            sn = (s + 1) % segs
            f = bm.faces.new((rings[k][s], rings[k][sn], rings[k + 1][sn], rings[k + 1][s]))
            f.smooth = True
            for lp in f.loops:
                lp[uv_layer].uv = (lp.vert.co.x * 2.0 + 0.5, lp.vert.co.y * 2.0 + 0.5)
    for s in range(segs):
        sn = (s + 1) % segs
        fb = bm.faces.new((rings[0][sn], rings[0][s], center_bot))
        ft = bm.faces.new((rings[-1][s], rings[-1][sn], center_top))
        fb.smooth = True
        ft.smooth = True
        for f_cap in (fb, ft):
            for lp in f_cap.loops:
                lp[uv_layer].uv = (lp.vert.co.x * 2.0 + 0.5, lp.vert.co.y * 2.0 + 0.5)

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    obj = bpy.data.objects.new(name, me)
    obj.location = loc
    obj.data.materials.append(mat)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def make_tiled_plane(name: str, loc: tuple[float, float, float], size: float, uv_repeat: float, mat: bpy.types.Material) -> bpy.types.Object:
    bm = bmesh.new()
    half = size * 0.5
    v0 = bm.verts.new((-half, -half, 0.0))
    v1 = bm.verts.new((half, -half, 0.0))
    v2 = bm.verts.new((half, half, 0.0))
    v3 = bm.verts.new((-half, half, 0.0))
    f = bm.faces.new((v0, v1, v2, v3))
    uv_layer = bm.loops.layers.uv.new("UVMap")
    uvs = [(0.0, 0.0), (uv_repeat, 0.0), (uv_repeat, uv_repeat), (0.0, uv_repeat)]
    for loop, uv in zip(f.loops, uvs):
        loop[uv_layer].uv = uv
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    obj = bpy.data.objects.new(name, me)
    obj.location = loc
    obj.data.materials.append(mat)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def main() -> None:
    scene = reset_scene()
    mats = build_material_library()
    mat_dict = dict(mats)

    ped_mat = make_pbr_material(
        "M_Studio_Pedestal_Dark",
        folder=CC0_DIR / "metal_brushed",
        tint=(0.14, 0.15, 0.17),
        tint_strength=0.82,
        metallic=0.85,
        roughness_scale=0.62,
        normal_strength=0.5,
    )
    floor_mat = make_pbr_material(
        "M_Studio_Floor_Neutral",
        folder=CC0_DIR / "concrete",
        tint=(0.30, 0.31, 0.33),
        tint_strength=0.65,
        roughness_scale=0.92,
        normal_strength=0.65,
        uv_scale=(6, 6),
    )

    # Neutral calibrated studio infinity cyclorama backdrop (no harsh horizon cutoff!)
    cy_bm = bmesh.new()
    cy_uv = cy_bm.loops.layers.uv.new("UVMap")
    w_half = 24.0
    pts_yz = [(-10.0, -0.002), (6.0, -0.002)]
    # Smooth quarter-circle curve rising up to Z=12m
    for k in range(1, 13):
        ang = (k / 12.0) * (math.pi * 0.5)
        pts_yz.append((6.0 + math.sin(ang) * 8.0, -0.002 + (1.0 - math.cos(ang)) * 8.0))
    pts_yz.append((14.0, 14.0))
    prev_pair = None
    for idx_yz, (yy, zz) in enumerate(pts_yz):
        vl = cy_bm.verts.new((-w_half, yy, zz))
        vr = cy_bm.verts.new((w_half, yy, zz))
        if prev_pair is not None:
            f = cy_bm.faces.new((prev_pair[0], prev_pair[1], vr, vl))
            f.smooth = True
            v0 = (idx_yz - 1) * 0.5
            v1 = idx_yz * 0.5
            f.loops[0][cy_uv].uv = (0.0, v0)
            f.loops[1][cy_uv].uv = (6.0, v0)
            f.loops[2][cy_uv].uv = (6.0, v1)
            f.loops[3][cy_uv].uv = (0.0, v1)
        prev_pair = (vl, vr)
    bmesh.ops.recalc_face_normals(cy_bm, faces=cy_bm.faces)
    cy_me = bpy.data.meshes.new("STUDIO_Cyclorama")
    cy_bm.to_mesh(cy_me)
    cy_bm.free()
    studio_floor = bpy.data.objects.new("STUDIO_Cyclorama", cy_me)
    studio_floor.data.materials.append(floor_mat)
    bpy.context.scene.collection.objects.link(studio_floor)

    export_objs: list[bpy.types.Object] = []
    # Arrange 32 shaderballs in an 8x4 gallery grid
    cols, rows = 8, 4
    sx, sy = 0.78, 0.86
    x_start = -((cols - 1) * sx) * 0.5
    y_start = 1.6

    for idx, (m_name, mat) in enumerate(mats):
        r, c = divmod(idx, cols)
        loc = (x_start + c * sx, y_start + (rows - 1 - r) * sy, 0.0)
        ball = make_shaderball(f"P1_Ball_{m_name}", loc, mat, radius=0.27)
        ring = make_pedestal_ring(f"P1_Ring_{m_name}", loc, ped_mat, radius=0.23)
        export_objs.extend([ball, ring])

    # Add 6 seamless 1.45x1.45m tiled planes in front row (all fit cleanly uncropped in camera!)
    tiled_names = [
        "M_Asphalt_Dry",
        "M_Asphalt_Wet",
        "M_Concrete_Dry",
        "M_Brick_Dry",
        "M_Wood_Planks_Dry",
        "M_Mud_Wet",
    ]
    tx_start = -((len(tiled_names) - 1) * 1.62) * 0.5
    for idx, tname in enumerate(tiled_names):
        tp = make_tiled_plane(f"P1_TiledPlane_{tname}", (tx_start + idx * 1.62, -1.55, 0.01), 1.48, 1.35, mat_dict[tname])
        export_objs.append(tp)

    # Save master .blend
    blend_path = MASTERS_DIR / "P1_Materials_And_Lighting.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(blend_path))

    # Validate mesh & textures
    r_mesh = validate_mesh(export_objs)
    r_tex = validate_textures(export_objs)

    # Export isolated GLB
    glb_path = EXPORTS_DIR / "P1_Materials_Library.glb"
    export_isolated_glb(glb_path, export_objs, export_animations=False)

    # Render gallery under ALL 4 CC0 HDRI lighting looks
    look_paths = render_under_looks(
        scene,
        RENDERS_DIR,
        "materials_gallery",
        cam_loc=(0.0, -3.55, 2.75),
        target=(0.0, 2.78, 0.28),
        looks=("overcast", "cold_dawn", "sodium_dusk", "moonlit_rain"),
        lens=34.0,
        width=1280,
        height=720,
        samples=36,
    )
    make_contact_sheet(
        [(p.stem.replace("materials_gallery_", "").upper(), p) for p in look_paths],
        RENDERS_DIR / "contact_sheet_4_looks.png",
        cols=2,
        tile_w=640,
        tile_h=360,
        title="PHASE 1 — 32 PBR Materials Under 4 Second Bell HDRI Looks",
    )

    # Render close-up hero pair 1: metals, painted enamel, rust, concrete
    setup_lookdev(scene, "cold_dawn")
    render_view(
        scene,
        RENDERS_DIR / "closeup_metals_painted.png",
        cam_loc=(-1.35, 2.35, 0.96),
        target=(-0.95, 4.18, 0.30),
        lens=46.0,
        width=1280,
        height=720,
        samples=40,
    )
    # Render close-up hero pair 2: clear glass, rain glass, water, skin, leather, moss
    setup_lookdev(scene, "sodium_dusk")
    render_view(
        scene,
        RENDERS_DIR / "closeup_organic_glass_water.png",
        cam_loc=(1.95, 0.05, 1.05),
        target=(1.15, 2.15, 0.28),
        lens=38.0,
        width=1280,
        height=720,
        samples=44,
    )

    # Tiled seam check renders (pulled back so ALL 6 planes fit completely uncropped!)
    tiled_paths = render_under_looks(
        scene,
        RENDERS_DIR,
        "tiled_seams",
        cam_loc=(0.0, -5.85, 2.45),
        target=(0.0, -1.55, 0.02),
        looks=("overcast", "sodium_dusk"),
        lens=24.0,
        width=1280,
        height=720,
        samples=32,
    )

    # Validate GLB re-import into empty scene
    r_exp = validate_export(glb_path, expected_actions=[], require_embedded_images=True)

    # Re-bind scene after validate_export called read_factory_settings(use_empty=True)!
    scene = bpy.context.scene
    setup_lookdev(scene, "overcast")
    render_view(
        scene,
        RENDERS_DIR / "glb_reimport_verify.png",
        cam_loc=(0.0, -3.55, 2.75),
        target=(0.0, 2.78, 0.28),
        lens=34.0,
        width=960,
        height=540,
        samples=24,
    )

    manifest = {
        "phase": "Phase 1 — Materials and Lighting",
        "blend": str(blend_path.relative_to(REPO_ROOT)),
        "glb": str(glb_path.relative_to(REPO_ROOT)),
        "material_count": len(mats),
        "materials": [n for n, _ in mats],
        "looks": ["overcast", "cold_dawn", "sodium_dusk", "moonlit_rain"],
        "validation": {
            "mesh": r_mesh,
            "textures": r_tex,
            "export": r_exp,
            "all_pass": bool(r_mesh["pass"] and r_tex["pass"] and r_exp["pass"]),
        },
        "renders": [
            str(p.relative_to(REPO_ROOT))
            for p in (*look_paths, *tiled_paths, RENDERS_DIR / "contact_sheet_4_looks.png", RENDERS_DIR / "closeup_metals_painted.png", RENDERS_DIR / "closeup_organic_glass_water.png", RENDERS_DIR / "glb_reimport_verify.png")
        ],
    }
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2) + "\n")
    print(f"PHASE 1 DONE: {len(mats)} materials, all_pass={manifest['validation']['all_pass']}")
    if not manifest["validation"]["all_pass"]:
        print("MESH ISSUES:", r_mesh["issues"])
        print("TEX ISSUES:", r_tex["issues"])
        print("EXP ISSUES:", r_exp["issues"])
        raise RuntimeError("Phase 1 validation failed!")


if __name__ == "__main__":
    main()
