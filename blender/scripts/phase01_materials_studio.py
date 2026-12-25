"""Phase 1 (ART12) — AAA CC0 PBR Materials Library, Wet/Dry/Rusty/Damaged Variants & 4 HDRI Looks.

Builds blender/masters/phase01_materials_studio.blend containing:
- All 17 required material classes (metal, painted metal, wood, concrete, asphalt, plaster,
  brick, glass, rubber, plastic, fabric, leather, skin, foliage, soil, mud, water)
- Wet, dry, rusty, and damaged variants
- Sculpted chamfered shader balls with clean UVs (direct ShaderNodeTexImage -> Principled BSDF v2)
- Dedicated 3x3 tiled-plane seam test showcase
- Renders under all 4 real CC0 2K Poly Haven HDRI lighting looks:
  overcast, cold_dawn, sodium_dusk, moonlit_rain (plus close-up macro & tiled seam check)
- GLB export where 100% of PBR texture maps survive natively.
"""

from __future__ import annotations

import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from blender.pipeline.pbr_materials_cc0 import get_cc0_material
from blender.pipeline.render_review import render_hdri_view
from blender.pipeline.scene_utils import (
    EXPORTS_DIR,
    MASTERS_DIR,
    RENDERS_DIR,
    bm_add_beveled_box,
    bm_add_cylinder,
    bm_add_sphere,
    clear_scene,
    collection_stats,
    export_glb,
    finalize_bmesh,
    get_or_create_collection,
    save_blend,
    write_manifest,
)


def build_shader_ball(col: bpy.types.Collection, name: str, mat: bpy.types.Material, x: float, y: float, z: float = 0.0) -> bpy.types.Object:
    """Build a crisp AAA look-dev shader ball with machined chamfered base & stepped crest."""
    bm = bmesh.new()
    # Machined chamfered plinth base with 4 clearly visible metallic corner hex fasteners
    bm_add_beveled_box(bm, (x, y, z + 0.025), (0.46, 0.46, 0.05), bevel=0.012, segments=3, mat_idx=0)
    for bx in (-0.198, 0.198):
        for by in (-0.198, 0.198):
            bm_add_cylinder(bm, (x + bx, y + by, z + 0.055), 0.015, 0.013, 0.014, segments=6, mat_idx=2, bevel_cap=0.002)
    bm_add_cylinder(bm, (x, y, z + 0.085), 0.195, 0.17, 0.07, segments=48, mat_idx=0, bevel_cap=0.008)
    bm_add_cylinder(bm, (x, y, z + 0.125), 0.155, 0.145, 0.02, segments=48, mat_idx=0, bevel_cap=0.005)
    # Primary high-res shader sphere
    bm_add_sphere(bm, (x, y, z + 0.285), (0.175, 0.175, 0.175), u_segments=64, v_segments=40, mat_idx=1)
    # Sculpted chamfered collar ring & top crown groove for grazing specular & AO read
    bm_add_cylinder(bm, (x, y, z + 0.285), 0.184, 0.184, 0.026, segments=64, mat_idx=1, bevel_cap=0.007)
    bm_add_cylinder(bm, (x, y, z + 0.445), 0.072, 0.062, 0.022, segments=48, mat_idx=2, bevel_cap=0.004)
    base_mat = get_cc0_material("pedestal_dark")
    bolt_mat = get_cc0_material("brushed_steel")
    obj = finalize_bmesh(bm, name, col, materials=[base_mat, mat, bolt_mat], smooth=True, auto_uv=True)
    return obj


def build_tiled_plane(col: bpy.types.Collection, name: str, mat: bpy.types.Material, x: float, y: float, z: float, size: float = 1.4, tiles: float = 3.0) -> bpy.types.Object:
    """Create a UV-scaled flat plane (1x1 grid with 3x3 tiled UVs) for seamless tiling inspection."""
    bm = bmesh.new()
    hs = size * 0.5
    v0 = bm.verts.new((x - hs, y - hs, z))
    v1 = bm.verts.new((x + hs, y - hs, z))
    v2 = bm.verts.new((x + hs, y + hs, z))
    v3 = bm.verts.new((x - hs, y + hs, z))
    face = bm.faces.new((v0, v1, v2, v3))
    uv_layer = bm.loops.layers.uv.new("UVMap")
    uvs = [(0.0, 0.0), (tiles, 0.0), (tiles, tiles), (0.0, tiles)]
    for loop, uv in zip(face.loops, uvs):
        loop[uv_layer].uv = uv
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    obj.data.materials.append(mat)
    col.objects.link(obj)
    return obj


def main() -> None:
    scene = clear_scene()
    col_balls = get_or_create_collection("ART12_ShaderBalls")
    col_tiles = get_or_create_collection("ART12_TiledPlanes")

    # 3 rows x 9 columns covering all 17 material classes + wet, rusty, damaged variants
    row_specs = [
        # Row 0 (front, y=-0.65): Core hard-surface & architectural (dry)
        ("DryA", -0.65, [
            ("MetalPlate_Dry", "metal_plate", 0.0),
            ("PaintedMetal_Dry", "painted_metal", 0.0),
            ("Walnut_Dry", "wood_walnut", 0.0),
            ("Concrete_Dry", "concrete", 0.0),
            ("Asphalt_Dry", "asphalt", 0.0),
            ("Plaster_Dry", "plaster", 0.0),
            ("Brick_Dry", "brick", 0.0),
            ("Glass_Dry", "glass", 0.0),
            ("Rubber_Dry", "rubber", 0.0),
        ]),
        # Row 1 (middle, y=0.0): Organic, soft, tactical & specialty
        ("DryB", 0.0, [
            ("Plastic_Dry", "plastic_polymer", 0.0),
            ("Fabric_Dry", "fabric_olive", 0.0),
            ("Leather_Dry", "leather", 0.0),
            ("Skin_Dry", "skin", 0.0),
            ("Foliage_Dry", "foliage", 0.0),
            ("Soil_Dry", "soil", 0.0),
            ("Mud_Dry", "mud", 0.0),
            ("Water", "water", 0.0),
            ("RustyMetal", "rusty_metal", 0.0),
        ]),
        # Row 2 (back, y=0.65): Wet / rain-soaked & damaged variants
        ("WetDmg", 0.65, [
            ("MetalPlate_Wet", "metal_plate", 0.85),
            ("PaintedMetal_Wet", "painted_metal", 0.85),
            ("WoodWeath_Wet", "wood_weathered", 0.85),
            ("Concrete_Damaged", "concrete_damaged", 0.0),
            ("Asphalt_Wet", "asphalt", 0.90),
            ("Plaster_Damaged", "plaster_damaged", 0.0),
            ("Brick_Wet", "brick", 0.85),
            ("Glass_Rain", "glass", 0.90),
            ("Mud_Wet", "mud", 0.90),
        ]),
    ]

    spacing_x = 0.62
    for row_tag, ry, items in row_specs:
        for i, (label, mkey, wet) in enumerate(items):
            rx = (i - 4.0) * spacing_x
            mat = get_cc0_material(mkey, wet=wet)
            build_shader_ball(col_balls, f"ART12_{label}", mat, rx, ry, z=0.0)

    # Large clean ground plinth under the shader ball array (no boxy floating roof hiding balls)
    bm_base = bmesh.new()
    bm_add_beveled_box(bm_base, (0.0, 0.0, -0.03), (6.1, 2.35, 0.06), bevel=0.015, segments=3, mat_idx=0)
    # Recessed concrete border apron showing subtle wet/dry transition
    bm_add_beveled_box(bm_base, (0.0, 0.0, -0.058), (6.35, 2.60, 0.03), bevel=0.01, segments=2, mat_idx=1)
    finalize_bmesh(
        bm_base,
        "ART12_Studio_Plinth",
        col_balls,
        materials=[get_cc0_material("asphalt", wet=0.65, uv_scale=(4.0, 2.0)), get_cc0_material("concrete", wet=0.15, uv_scale=(4.0, 2.0))],
        smooth=True,
        auto_uv=True,
    )

    # Tiled seam test grid (hidden during main shader ball shots, rendered separately!)
    tile_mats = [
        ("Asphalt_Tile", "asphalt", 0.0),
        ("Concrete_Tile", "concrete", 0.0),
        ("Brick_Tile", "brick", 0.0),
        ("Plaster_Tile", "plaster", 0.0),
        ("Wood_Tile", "wood_weathered", 0.0),
        ("Mud_Tile", "mud", 0.0),
        ("Soil_Tile", "soil", 0.0),
        ("Foliage_Tile", "foliage", 0.0),
    ]
    for idx, (tname, mkey, wet) in enumerate(tile_mats):
        tx = ((idx % 4) - 1.5) * 1.32
        ty = (0.5 - (idx // 4)) * 1.32
        obj = build_tiled_plane(col_tiles, f"ART12_{tname}", get_cc0_material(mkey, wet=wet), tx, ty, 0.0, size=1.22, tiles=3.0)
        obj.hide_render = True

    stats_balls = collection_stats(col_balls)
    stats_tiles = collection_stats(col_tiles)
    print("PHASE01_BALLS_STATS:", stats_balls)
    print("PHASE01_TILES_STATS:", stats_tiles)

    # Save master blend & export GLB (with embedded PBR textures!)
    blend_path = MASTERS_DIR / "phase01_materials_studio.blend"
    save_blend(blend_path)
    export_glb(EXPORTS_DIR / "art12_materials_pairs.glb", list(col_balls.objects))

    out_dir = RENDERS_DIR / "phase01"
    out_dir.mkdir(parents=True, exist_ok=True)

    # 1. All 4 canonical HDRI lighting looks (grounded on real floor planes, tighter framing!)
    for look in ("overcast", "cold_dawn", "sodium_dusk", "moonlit_rain"):
        render_hdri_view(
            scene,
            out_dir / f"art12_{look}.png",
            center=(0.0, -0.05, 0.24),
            size=(5.4, 2.0, 0.60),
            azimuth_deg=-28.0,
            elevation_deg=20.0,
            lens_mm=48.0,
            width=1280,
            height=720,
            samples=32,
            look=look,
            distance_mult=1.08,
            exposure=-1.25 if look == "moonlit_rain" else (-0.35 if look == "cold_dawn" else (-0.15 if look == "sodium_dusk" else 0.0)),
            add_floor=True,
            floor_z=-0.072,
            clean_camera_bg=True,
        )

    # 2. Macro close-up shot showcasing wet/dry/rusty/wood/leather/glass PBR crispness (clean dark studio!)
    render_hdri_view(
        scene,
        out_dir / "art12_closeup_macro.png",
        center=(-0.62, 0.08, 0.26),
        size=(1.9, 1.2, 0.48),
        azimuth_deg=-24.0,
        elevation_deg=18.0,
        lens_mm=70.0,
        width=1280,
        height=720,
        samples=36,
        look="studio",
        distance_mult=1.02,
        exposure=0.15,
        add_floor=True,
        floor_z=-0.072,
        clean_camera_bg=True,
    )

    # 3. Tiled plane seam inspection render (raking 28-deg angle so normals & bump pop!)
    for o in col_balls.objects:
        o.hide_render = True
    for o in col_tiles.objects:
        o.hide_render = False
    render_hdri_view(
        scene,
        out_dir / "art12_tiled_seam_test.png",
        center=(0.0, 0.0, 0.0),
        size=(5.1, 2.5, 0.2),
        azimuth_deg=-18.0,
        elevation_deg=34.0,
        lens_mm=48.0,
        width=1280,
        height=720,
        samples=32,
        look="cold_dawn",
        distance_mult=1.08,
        exposure=-0.15,
        add_floor=False,
        clean_camera_bg=True,
    )
    # Restore visibility for saved file cleanliness
    for o in col_balls.objects:
        o.hide_render = False
    for o in col_tiles.objects:
        o.hide_render = True
    save_blend(blend_path)

    write_manifest(
        "phase01_materials_studio",
        {
            "phase": 1,
            "jobs": ["ART12"],
            "blend": str(blend_path.relative_to(MASTERS_DIR.parent.parent)),
            "glb": "blender/exports/art12_materials_pairs.glb",
            "balls_stats": stats_balls,
            "tiles_stats": stats_tiles,
            "looks_rendered": ["overcast", "cold_dawn", "sodium_dusk", "moonlit_rain", "closeup_macro", "tiled_seam_test"],
        },
    )


if __name__ == "__main__":
    main()
