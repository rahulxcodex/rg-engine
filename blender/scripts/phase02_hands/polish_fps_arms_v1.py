#!/usr/bin/env python3
"""Polish FPSArms_V1_OliveField:
1. Clamp & normalize all vertex weights across LOD0-LOD3 to max 4 bone influences.
2. Bake material color/roughness calibration into packed PNGs so glTF 2.0 export preserves exact dark matte tactical look.
3. Re-export isolated GLB with only V1's 8 clips.
4. Re-render first_person, closeup_hands, three_quarter, side, and review_sheet.
"""

from __future__ import annotations

import sys
from pathlib import Path

import bpy
import numpy as np

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT / "blender" / "pipeline"))

from p12_core import export_isolated_glb, setup_lookdev
from p12_render import make_contact_sheet, render_view

BLEND_PATH = REPO_ROOT / "blender" / "masters" / "phase02_hands" / "FPSArms_V1_OliveField.blend"
GLB_PATH = REPO_ROOT / "blender" / "exports" / "phase02_hands" / "FPSArms_V1_OliveField.glb"
RENDERS_DIR = REPO_ROOT / "blender" / "renders" / "phase02_hands" / "FPSArms_V1_OliveField"


def clamp_max_influences(obj: bpy.types.Object, max_inf: int = 4) -> int:
    fixed = 0
    for v in obj.data.vertices:
        groups = [(g.group, g.weight) for g in v.groups if g.weight > 1e-4]
        if len(groups) > max_inf:
            groups.sort(key=lambda x: x[1], reverse=True)
            keep = groups[:max_inf]
            total = sum(w for _, w in keep)
            if total <= 1e-8:
                continue
            drop_ids = {gid for gid, _ in groups[max_inf:]}
            for gid in drop_ids:
                obj.vertex_groups[gid].remove([v.index])
            for gid, w in keep:
                obj.vertex_groups[gid].add([v.index], w / total, "REPLACE")
            fixed += 1
    return fixed


def _tint_image_to_new(src_img: bpy.types.Image, new_name: str, rgb_mult: tuple[float, float, float], gamma: float = 1.0, add_bias: float = 0.0, is_srgb: bool = True) -> bpy.types.Image:
    w, h = src_img.size
    px = np.empty(w * h * 4, dtype=np.float32)
    src_img.pixels.foreach_get(px)
    px = px.reshape((h, w, 4))
    rgb = np.clip(px[:, :, :3], 0.0, 1.0)
    if gamma != 1.0:
        rgb = np.power(np.maximum(rgb, 1e-6), gamma)
    for c in range(3):
        rgb[:, :, c] = np.clip(rgb[:, :, c] * rgb_mult[c] + add_bias, 0.0, 1.0)
    px[:, :, :3] = rgb

    old = bpy.data.images.get(new_name)
    if old:
        bpy.data.images.remove(old)
    out = bpy.data.images.new(new_name, width=w, height=h, alpha=False, float_buffer=False)
    out.colorspace_settings.name = "sRGB" if is_srgb else "Non-Color"
    out.pixels.foreach_set(px.ravel())
    out.pack()
    return out


def calibrate_material_for_gltf(
    mat_name: str,
    albedo_mult: tuple[float, float, float],
    albedo_gamma: float,
    rough_mult: float,
    rough_bias: float,
    normal_strength: float,
    metallic_val: float | None = None,
) -> None:
    mat = bpy.data.materials.get(mat_name)
    if not mat or not mat.node_tree:
        return
    nt = mat.node_tree
    bsdf = next((n for n in nt.nodes if n.type == "BSDF_PRINCIPLED"), None)
    if not bsdf:
        return

    # Identify existing color, roughness, and normal images by their target connection
    img_nodes = [n for n in nt.nodes if n.type == "TEX_IMAGE" and n.image]
    col_node = next((n for n in img_nodes if "color" in n.image.name.lower()), None)
    rgh_node = next((n for n in img_nodes if "rough" in n.image.name.lower()), None)
    nrm_node = next((n for n in img_nodes if "normal" in n.image.name.lower()), None)

    if col_node and col_node.image:
        new_col = _tint_image_to_new(
            col_node.image,
            f"{mat_name}_baked_col.png",
            rgb_mult=albedo_mult,
            gamma=albedo_gamma,
            is_srgb=True,
        )
        col_node.image = new_col
        for lk in list(bsdf.inputs["Base Color"].links):
            nt.links.remove(lk)
        nt.links.new(col_node.outputs["Color"], bsdf.inputs["Base Color"])

    if rgh_node and rgh_node.image:
        new_rgh = _tint_image_to_new(
            rgh_node.image,
            f"{mat_name}_baked_rough.png",
            rgb_mult=(rough_mult, rough_mult, rough_mult),
            gamma=1.0,
            add_bias=rough_bias,
            is_srgb=False,
        )
        rgh_node.image = new_rgh
        for lk in list(bsdf.inputs["Roughness"].links):
            nt.links.remove(lk)
        nt.links.new(rgh_node.outputs["Color"], bsdf.inputs["Roughness"])

    if nrm_node:
        nmap = next((n for n in nt.nodes if n.type == "NORMAL_MAP"), None)
        if nmap:
            nmap.inputs["Strength"].default_value = normal_strength

    if metallic_val is not None:
        bsdf.inputs["Metallic"].default_value = metallic_val

    # Clean up unused Mix/Math nodes left disconnected
    for n in list(nt.nodes):
        if n.type in ("MIX", "MATH") and not any(out.is_linked for out in n.outputs):
            nt.nodes.remove(n)


def main() -> None:
    bpy.ops.wm.open_mainfile(filepath=str(BLEND_PATH))
    scene = bpy.context.scene

    # 1. Fix >4 bone influences across all LODs
    total_fixed = 0
    for obj in sorted(bpy.data.objects, key=lambda o: o.name):
        if obj.type == "MESH" and obj.name.startswith("FPSArms_V1_OliveField"):
            n = clamp_max_influences(obj, 4)
            total_fixed += n
            print(f"Clamped weights on {obj.name}: {n} vertices fixed")
    print(f"Total vertices clamped to <=4 influences: {total_fixed}")

    # 2. Calibrate & bake material maps directly to Principled BSDF for faithful GLB export
    calibrate_material_for_gltf(
        "M_V1_OliveField_Accent",
        albedo_mult=(0.24, 0.27, 0.24),
        albedo_gamma=1.35,
        rough_mult=0.55,
        rough_bias=0.38,
        normal_strength=1.25,
        metallic_val=0.08,
    )
    calibrate_material_for_gltf(
        "M_V1_OliveField_GloveMain",
        albedo_mult=(0.22, 0.23, 0.24),
        albedo_gamma=1.25,
        rough_mult=0.45,
        rough_bias=0.42,
        normal_strength=1.40,
        metallic_val=0.0,
    )
    calibrate_material_for_gltf(
        "M_V1_OliveField_GlovePalm",
        albedo_mult=(0.20, 0.21, 0.20),
        albedo_gamma=1.20,
        rough_mult=0.40,
        rough_bias=0.48,
        normal_strength=1.35,
        metallic_val=0.0,
    )
    calibrate_material_for_gltf(
        "M_V1_OliveField_Sleeve",
        albedo_mult=(0.34, 0.39, 0.30),
        albedo_gamma=1.30,
        rough_mult=0.30,
        rough_bias=0.62,
        normal_strength=1.40,
        metallic_val=0.0,
    )
    calibrate_material_for_gltf(
        "M_V1_OliveField_Cuff",
        albedo_mult=(0.24, 0.27, 0.20),
        albedo_gamma=1.25,
        rough_mult=0.25,
        rough_bias=0.68,
        normal_strength=1.35,
        metallic_val=0.0,
    )

    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=str(BLEND_PATH))
    print(f"Saved polished blend: {BLEND_PATH.name}")

    # 3. Export isolated GLB with LOD0 + Armature + 8 actions
    arm = bpy.data.objects["ARM_V1_OliveField"]
    lod0 = bpy.data.objects["FPSArms_V1_OliveField_LOD0"]
    # Keep sockets if present
    sockets = [o for o in bpy.data.objects if o.name.startswith("SOCK_") and o.parent == arm]
    export_objs = [arm, lod0] + sockets
    bpy.ops.object.select_all(action="DESELECT")
    for o in export_objs:
        o.hide_viewport = False
        o.select_set(True)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.export_scene.gltf(
        filepath=str(GLB_PATH),
        use_selection=True,
        export_format="GLB",
        export_yup=True,
        export_apply=False,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_skins=True,
        export_animations=True,
        export_nla_strips=True,
        export_animation_mode="NLA_TRACKS",
        export_optimize_animation_size=True,
    )
    print(f"Exported polished GLB: {GLB_PATH.name} ({GLB_PATH.stat().st_size / (1024*1024):.2f} MB)")

    # 4. Re-render key review shots under cold_dawn
    setup_lookdev(scene, "cold_dawn")
    # Ensure LOD0 is rendered, LOD1-3 hidden
    for o in bpy.data.objects:
        if o.type == "MESH" and o.name.startswith("FPSArms_V1_OliveField"):
            o.hide_render = not o.name.endswith("_LOD0")

    scene.frame_set(1)
    # Use bounds to keep exact crisp framing
    render_view(scene, RENDERS_DIR / "first_person.png", cam_loc=(0.0, -0.05, 0.08), target=(0.0, 0.42, -0.04), lens=32.0, width=960, height=540, samples=32)
    render_view(scene, RENDERS_DIR / "three_quarter.png", cam_loc=(0.48, 0.06, 0.24), target=(0.02, 0.34, -0.05), lens=42.0, width=960, height=540, samples=32)
    render_view(scene, RENDERS_DIR / "side.png", cam_loc=(0.68, 0.28, 0.02), target=(0.0, 0.28, -0.04), lens=42.0, width=960, height=540, samples=32)
    render_view(scene, RENDERS_DIR / "closeup_hands.png", cam_loc=(0.30, 0.56, 0.14), target=(0.14, 0.44, -0.03), lens=65.0, width=1024, height=640, samples=48)

    make_contact_sheet(
        [
            ("FIRST PERSON", RENDERS_DIR / "first_person.png"),
            ("THREE QUARTER", RENDERS_DIR / "three_quarter.png"),
            ("CLOSEUP HANDS", RENDERS_DIR / "closeup_hands.png"),
            ("SIDE PROFILE", RENDERS_DIR / "side.png"),
        ],
        RENDERS_DIR / "review_sheet.png",
        cols=2,
        tile_w=640,
        tile_h=360,
        title="PHASE 2 (HANDS) — V1_OliveField (Polished PBR + Clamped Weights)",
    )
    print("FPSArms_V1_OliveField polish & render COMPLETE")


if __name__ == "__main__":
    main()
