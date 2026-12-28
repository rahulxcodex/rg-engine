#!/usr/bin/env python3
"""Strip 50 leaked cross-asset actions from art17_coil_carbine_rigged.glb,
art17_flare_pistol_rigged.glb, and art17_rescue_bow_rigged.glb; bake image textures
onto any untextured lens/emissive materials; re-export cleanly isolated GLBs.
"""

from __future__ import annotations

import os
import sys
from pathlib import Path

import bpy
import numpy as np

REPO_ROOT = Path(__file__).resolve().parents[3]
EXPORTS_DIR = REPO_ROOT / "blender" / "exports"
TEX_OUT = REPO_ROOT / "blender" / "textures" / "phase02"
TEX_OUT.mkdir(parents=True, exist_ok=True)


def _make_solid_png_mat(mat: bpy.types.Material, rgba: tuple[float, float, float, float], rough: float, met: float, emissive_rgb: tuple[float, float, float] | None = None, emissive_str: float = 0.0) -> None:
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    # Create tiny deterministic baked texture (64x64) with subtle micro-variation
    name_base = f"baked_{mat.name.replace('.', '_')}"
    img_col_path = TEX_OUT / f"{name_base}_diff.png"
    img_r_path = TEX_OUT / f"{name_base}_rough.png"

    sz = 64
    rng = np.random.default_rng(abs(hash(mat.name)) % 10000)
    noise = (rng.random((sz, sz, 1)) - 0.5) * 0.04
    col_arr = np.clip(np.array(rgba, dtype=np.float32)[None, None, :] + np.concatenate([noise, noise, noise, np.zeros_like(noise)], axis=2), 0.0, 1.0)
    r_arr = np.clip(np.full((sz, sz, 4), [rough, rough, rough, 1.0], dtype=np.float32) + np.concatenate([noise * 0.5, noise * 0.5, noise * 0.5, np.zeros_like(noise)], axis=2), 0.04, 0.98)

    img_col = bpy.data.images.new(f"{name_base}_diff", sz, sz, alpha=True)
    img_col.pixels[:] = col_arr.ravel().tolist()
    img_col.filepath_raw = str(img_col_path)
    img_col.file_format = "PNG"
    img_col.save()
    img_col.pack()

    img_r = bpy.data.images.new(f"{name_base}_rough", sz, sz, alpha=False)
    img_r.colorspace_settings.name = "Non-Color"
    img_r.pixels[:] = r_arr.ravel().tolist()
    img_r.filepath_raw = str(img_r_path)
    img_r.file_format = "PNG"
    img_r.save()
    img_r.pack()

    tex_c = nt.nodes.new("ShaderNodeTexImage")
    tex_c.image = img_col
    nt.links.new(tex_c.outputs["Color"], bsdf.inputs["Base Color"])

    tex_r = nt.nodes.new("ShaderNodeTexImage")
    tex_r.image = img_r
    nt.links.new(tex_r.outputs["Color"], bsdf.inputs["Roughness"])

    bsdf.inputs["Metallic"].default_value = met
    if emissive_rgb is not None:
        bsdf.inputs["Emission Color"].default_value = (*emissive_rgb, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emissive_str


def fix_weapon_glb(filename: str, prefix: str) -> None:
    glb_path = EXPORTS_DIR / filename
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(glb_path))

    # Remove leaked Icosphere helper added by glTF importer if unreferenced
    for o in list(bpy.data.objects):
        if o.type == "MESH" and o.name == "Icosphere" and len(o.data.polygons) == 80 and not o.data.materials:
            bpy.data.objects.remove(o, do_unlink=True)

    # Remove all actions that do NOT match this weapon's prefix
    keep_acts = []
    for act in list(bpy.data.actions):
        if act.name.startswith(prefix):
            act.use_fake_user = True
            keep_acts.append(act)
        else:
            bpy.data.actions.remove(act, do_unlink=True)

    # Find armature and clean NLA tracks so ONLY own actions export
    arm = next((o for o in bpy.data.objects if o.type == "ARMATURE"), None)
    if arm:
        if not arm.animation_data:
            arm.animation_data_create()
        arm.animation_data.action = None
        for tr in list(arm.animation_data.nla_tracks):
            arm.animation_data.nla_tracks.remove(tr)
        for act in sorted(keep_acts, key=lambda a: a.name):
            tr = arm.animation_data.nla_tracks.new()
            tr.name = act.name
            end_f = max(2, int(round(act.frame_range[1])))
            st = tr.strips.new(act.name, 1, act)
            st.action_frame_end = end_f
            st.frame_end = end_f

    # Convert untextured special materials (emissive / optic lens) to baked PNG PBR
    for mat in bpy.data.materials:
        if mat.name == "DZ_CC0_emissive_red":
            _make_solid_png_mat(mat, (0.85, 0.14, 0.08, 1.0), rough=0.25, met=0.1, emissive_rgb=(1.0, 0.18, 0.08), emissive_str=4.0)
        elif mat.name == "DZ_CC0_optic_lens":
            _make_solid_png_mat(mat, (0.08, 0.24, 0.30, 1.0), rough=0.05, met=0.85)

    bpy.ops.file.pack_all()
    bpy.ops.object.select_all(action="SELECT")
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
        export_animations=True,
        export_nla_strips=True,
        export_animation_mode="NLA_TRACKS",
        export_optimize_animation_size=True,
    )
    print(f"[FIXED] {filename}: kept {len(keep_acts)} actions ({prefix}*), size={glb_path.stat().st_size / (1024*1024):.2f} MB")


def main() -> None:
    targets = [
        ("art17_coil_carbine_rigged.glb", "ART17_CoilCarbine_"),
        ("art17_flare_pistol_rigged.glb", "ART17_Flare_"),
        ("art17_rescue_bow_rigged.glb", "ART17_Bow_"),
    ]
    for fn, pfx in targets:
        fix_weapon_glb(fn, pfx)


if __name__ == "__main__":
    main()
