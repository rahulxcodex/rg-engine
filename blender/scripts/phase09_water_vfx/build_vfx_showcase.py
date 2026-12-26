"""Phase 9: Build VFX Flipbooks 3D Showcase Scene & GLB.

Maps all 8 baked 4x4 RGBA flipbook atlases onto crossed UV-animated billboard cards
on a dark moody wet-concrete industrial test stage with dynamic colored accent lights.

Exports:
- blender/masters/phase09_water_vfx/P9_VFX_Flipbooks.blend
- blender/exports/phase09_water_vfx/P9_VFX_Flipbooks.glb
- blender/renders/phase09/vfx_flipbooks/vfx_showcase.png & vfx_loop.mp4
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

import bmesh
import bpy

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT))

from blender.pipeline.p910_core import (
    EXPORTS_P9,
    FLIPBOOK_DIR,
    MASTERS_P9,
    MANIFESTS_DIR,
    RENDERS_P9,
    bm_add_box,
    clear_scene,
    configure_cycles,
    ensure_node_tree,
    export_glb,
    finalize_mesh,
    get_col,
    link_obj,
    make_camera,
    make_cc0_pbr_mat,
    render_frames_to_mp4,
    render_png,
    setup_hdri_look,
)
from blender.pipeline.p910_validators import validate_export, validate_mesh, validate_textures

OUT_DIR = RENDERS_P9 / "vfx_flipbooks"
OUT_DIR.mkdir(parents=True, exist_ok=True)


def make_flipbook_mat(name: str, atlas_path: Path, emission_strength: float = 0.0, cell_index: int = 5) -> bpy.types.Material:
    mat = bpy.data.materials.new(name)
    nt = ensure_node_tree(mat)
    nodes, links = nt.nodes, nt.links
    nodes.clear()
    out = nodes.new("ShaderNodeOutputMaterial")
    bsdf = nodes.new("ShaderNodeBsdfPrincipled")
    bsdf.inputs["Roughness"].default_value = 0.85

    tc = nodes.new("ShaderNodeTexCoord")
    mp = nodes.new("ShaderNodeMapping")
    mp.name = "FlipbookMap"
    col_i = cell_index % 4
    row_i = cell_index // 4
    mp.inputs["Scale"].default_value = (0.25, 0.25, 1.0)
    mp.inputs["Location"].default_value = (col_i * 0.25, (3 - row_i) * 0.25, 0.0)

    t_img = nodes.new("ShaderNodeTexImage")
    im = bpy.data.images.load(str(atlas_path), check_existing=True)
    im.colorspace_settings.name = "sRGB"
    t_img.image = im
    t_img.extension = "CLIP"

    links.new(tc.outputs["UV"], mp.inputs["Vector"])
    links.new(mp.outputs["Vector"], t_img.inputs["Vector"])
    links.new(t_img.outputs["Color"], bsdf.inputs["Base Color"])
    links.new(t_img.outputs["Alpha"], bsdf.inputs["Alpha"])
    if emission_strength > 0.0:
        links.new(t_img.outputs["Color"], bsdf.inputs["Emission Color"])
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    return mat


def make_crossed_card(name: str, center, size: float, mat: bpy.types.Material, col: bpy.types.Collection, horizontal: bool = False) -> bpy.types.Object:
    bm = bmesh.new()
    uv_l = bm.loops.layers.uv.new("UVMap")
    hs = size * 0.5
    cx, cy, cz = center

    def add_quad(pts):
        vs = [bm.verts.new(p) for p in pts]
        f = bm.faces.new(vs)
        f.loops[0][uv_l].uv = (0, 0)
        f.loops[1][uv_l].uv = (1, 0)
        f.loops[2][uv_l].uv = (1, 1)
        f.loops[3][uv_l].uv = (0, 1)

    if horizontal:
        add_quad([(cx - hs, cy - hs, cz), (cx + hs, cy - hs, cz), (cx + hs, cy + hs, cz), (cx - hs, cy + hs, cz)])
    else:
        add_quad([(cx - hs, cy, cz), (cx + hs, cy, cz), (cx + hs, cy, cz + size), (cx - hs, cy, cz + size)])

    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    mesh.materials.append(mat)
    obj = bpy.data.objects.new(name, mesh)
    obj.visible_shadow = False
    link_obj(obj, col)
    return obj


def main() -> None:
    scene = clear_scene()
    col = get_col("P9_VFX_Flipbooks")

    # Dark wet concrete stage floor with subtle plinth pads
    bm_floor = bmesh.new()
    bm_add_box(bm_floor, (13.0, 7.5, 0.2), (0, 0, -0.1), bevel=0.02, mat_idx=0)
    floor = finalize_mesh(
        "P9_VFX_Stage_Floor", bm_floor,
        [make_cc0_pbr_mat("Mat_P9_VFX_Asphalt", "asphalt", uv_scale=0.5, rough_mult=0.45, coat_weight=0.65)],
        col, uv_scale=0.5, smooth=False,
    )

    specs = [
        ("fx_fire_flipbook", (-4.2, 1.0, 0.02), 1.85, 8.5, 6, False, (1.0, 0.42, 0.08), 55.0),
        ("fx_smoke_flipbook", (-1.4, 1.0, 0.02), 1.95, 0.0, 7, False, None, 0.0),
        ("fx_sparks_flipbook", (1.4, 1.0, 0.02), 1.85, 11.0, 6, False, (1.0, 0.65, 0.20), 40.0),
        ("fx_dust_flipbook", (4.2, 1.0, 0.02), 1.95, 0.0, 7, False, None, 0.0),
        ("fx_muzzle_flipbook", (-4.2, -1.6, 0.35), 1.45, 14.0, 3, False, (1.0, 0.72, 0.25), 75.0),
        ("fx_explosion_flipbook", (-1.4, -1.6, 0.02), 1.95, 9.5, 4, False, (1.0, 0.45, 0.12), 85.0),
        ("fx_splash_flipbook", (1.4, -1.6, 0.02), 1.85, 0.3, 6, False, (0.55, 0.85, 1.0), 18.0),
        ("fx_ripple_foam_flipbook", (4.2, -1.6, 0.06), 2.1, 0.4, 6, True, (0.55, 0.85, 1.0), 15.0),
    ]

    fx_mats = []
    for name, pos, sz, em, start_cell, horiz, lcol, lpow in specs:
        atlas = FLIPBOOK_DIR / f"{name}.png"
        m = make_flipbook_mat(f"Mat_{name}", atlas, emission_strength=em, cell_index=start_cell)
        fx_mats.append((m, start_cell))
        make_crossed_card(f"P9_FX_{name}", pos, sz, m, col, horizontal=horiz)
        if lcol is not None:
            ld = bpy.data.lights.new(f"L_{name}", type="POINT")
            ld.color = lcol
            ld.energy = lpow
            ld.shadow_soft_size = 0.25
            lo = bpy.data.objects.new(f"L_{name}", ld)
            lo.location = (pos[0], pos[1], pos[2] + (0.65 if not horiz else 0.35))
            link_obj(lo, col)

    # Animate UV offset stepping through all 16 flipbook cells over frames 1..16
    for m, offset in fx_mats:
        mp = m.node_tree.nodes["FlipbookMap"]
        for fr in range(1, 17):
            idx = (fr - 1 + offset) % 16
            c = idx % 4
            r = idx // 4
            mp.inputs["Location"].default_value = (c * 0.25, (3 - r) * 0.25, 0.0)
            mp.inputs["Location"].keyframe_insert(data_path="default_value", frame=fr)

    configure_cycles(scene, width=1152, height=640, samples=28)
    look_col = setup_hdri_look(scene, look="moonlit_rain", sun_strength_mult=0.55, exposure=0.15)
    cam = make_camera("Cam_VFX_Showcase", (0.0, -11.8, 5.2), (0.0, -0.2, 0.85), lens=32.0, col=look_col)

    scene.frame_set(1)
    render_png(scene, cam, OUT_DIR / "vfx_showcase.png")

    configure_cycles(scene, width=768, height=432, samples=14)
    render_frames_to_mp4(scene, cam, OUT_DIR / "vfx_loop.mp4", frame_start=1, frame_end=16, fps=10)

    master_path = MASTERS_P9 / "P9_VFX_Flipbooks.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(master_path))

    r_mesh = validate_mesh()
    r_tex = validate_textures()
    glb_path = EXPORTS_P9 / "P9_VFX_Flipbooks.glb"
    export_glb(glb_path)
    r_exp = validate_export(glb_path)

    manifest = {
        "asset": "P9_VFX_Flipbooks",
        "flipbooks_dir": str(FLIPBOOK_DIR.relative_to(REPO_ROOT)),
        "master": str(master_path.relative_to(REPO_ROOT)),
        "glb": str(glb_path.relative_to(REPO_ROOT)),
        "validate_mesh": r_mesh,
        "validate_textures": r_tex,
        "validate_export": r_exp,
    }
    (MANIFESTS_DIR / "phase09_vfx_flipbooks.json").write_text(json.dumps(manifest, indent=2))
    print(json.dumps(manifest, indent=2))


if __name__ == "__main__":
    main()
