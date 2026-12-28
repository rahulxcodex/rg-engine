#!/usr/bin/env python3
"""Upgrade C4_Suspended_Basket.glb and R00_Shard_Master.glb with proper metric box UVs
and embedded CC0 PBR image textures (fixing 0-image procedural exports)."""

from __future__ import annotations

import math
from pathlib import Path

import bmesh
import bpy

REPO_ROOT = Path(__file__).resolve().parents[3]
EXPORTS_P3 = REPO_ROOT / "blender" / "exports" / "phase03"
TEX_CC0 = REPO_ROOT / "blender" / "textures" / "cc0"


def apply_box_uv(obj: bpy.types.Object, scale: float = 1.5) -> None:
    me = obj.data
    bm = bmesh.new()
    bm.from_mesh(me)
    uv = bm.loops.layers.uv.verify()
    for f in bm.faces:
        n = f.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for lp in f.loops:
            co = lp.vert.co
            if az >= ax and az >= ay:
                lp[uv].uv = (co.x * scale, co.y * scale)
            elif ax >= ay:
                lp[uv].uv = (co.y * scale, co.z * scale)
            else:
                lp[uv].uv = (co.x * scale, co.z * scale)
    bm.to_mesh(me)
    bm.free()


def find_tex(folder: str, keys: tuple[str, ...]) -> Path | None:
    d = TEX_CC0 / folder
    if not d.exists():
        return None
    for p in sorted(d.glob("*")):
        low = p.name.lower()
        if p.suffix.lower() in (".png", ".jpg", ".jpeg") and any(k in low for k in keys):
            return p
    return None


def rebuild_cc0_mat(
    mat: bpy.types.Material,
    folder: str,
    tint: tuple[float, float, float] = (1.0, 1.0, 1.0),
    metallic: float = 0.0,
    rough_val: float | None = None,
    rough_mult: float = 1.0,
    emission: tuple[float, float, float] | None = None,
    emission_str: float = 0.0,
) -> None:
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    diff_p = find_tex(folder, ("color", "diff", "albedo"))
    rough_p = find_tex(folder, ("rough",))
    norm_p = find_tex(folder, ("normalgl", "nor_gl", "normal"))

    if diff_p:
        im = bpy.data.images.load(str(diff_p), check_existing=True)
        # Bake tint into packed copy so glTF exports exact albedo color without dropping Mix nodes
        import numpy as np
        cp = im.copy()
        cp.name = f"{mat.name}_diff"
        w, h = min(512, cp.size[0]), min(512, cp.size[1])
        if cp.size[0] != w or cp.size[1] != h:
            cp.scale(w, h)
        arr = np.array(cp.pixels[:], dtype=np.float32).reshape((h, w, 4))
        arr[:, :, 0] = np.clip(arr[:, :, 0] * tint[0], 0.0, 1.0)
        arr[:, :, 1] = np.clip(arr[:, :, 1] * tint[1], 0.0, 1.0)
        arr[:, :, 2] = np.clip(arr[:, :, 2] * tint[2], 0.0, 1.0)
        cp.pixels[:] = arr.ravel().tolist()
        out_p = REPO_ROOT / "blender" / "textures" / "phase03" / f"{mat.name}_diff.png"
        out_p.parent.mkdir(parents=True, exist_ok=True)
        cp.filepath_raw = str(out_p)
        cp.file_format = "PNG"
        cp.save()
        cp.pack()
        tex = nt.nodes.new("ShaderNodeTexImage")
        tex.image = cp
        nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
    else:
        bsdf.inputs["Base Color"].default_value = (*tint, 1.0)

    if rough_p:
        im = bpy.data.images.load(str(rough_p), check_existing=True)
        import numpy as np
        cp = im.copy()
        cp.name = f"{mat.name}_rough"
        cp.colorspace_settings.name = "Non-Color"
        w, h = min(512, cp.size[0]), min(512, cp.size[1])
        if cp.size[0] != w or cp.size[1] != h:
            cp.scale(w, h)
        arr = np.array(cp.pixels[:], dtype=np.float32).reshape((h, w, 4))
        base = rough_val if rough_val is not None else 1.0
        arr[:, :, :3] = np.clip(arr[:, :, :3] * rough_mult * base, 0.06, 0.98)
        cp.pixels[:] = arr.ravel().tolist()
        out_p = REPO_ROOT / "blender" / "textures" / "phase03" / f"{mat.name}_rough.png"
        out_p.parent.mkdir(parents=True, exist_ok=True)
        cp.filepath_raw = str(out_p)
        cp.file_format = "PNG"
        cp.save()
        cp.pack()
        tex = nt.nodes.new("ShaderNodeTexImage")
        tex.image = cp
        nt.links.new(tex.outputs["Color"], bsdf.inputs["Roughness"])
    elif rough_val is not None:
        bsdf.inputs["Roughness"].default_value = rough_val

    if norm_p:
        im = bpy.data.images.load(str(norm_p), check_existing=True)
        im.colorspace_settings.name = "Non-Color"
        im.pack()
        tex = nt.nodes.new("ShaderNodeTexImage")
        tex.image = im
        nm = nt.nodes.new("ShaderNodeNormalMap")
        nm.inputs["Strength"].default_value = 0.75
        nt.links.new(tex.outputs["Color"], nm.inputs["Color"])
        nt.links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])

    bsdf.inputs["Metallic"].default_value = metallic
    if emission is not None:
        bsdf.inputs["Emission Color"].default_value = (*emission, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_str


def upgrade_glb(name: str, mat_specs: dict[str, dict]) -> None:
    glb = EXPORTS_P3 / name
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(glb))

    for o in bpy.data.objects:
        if o.type == "MESH" and o.name != "Icosphere":
            if len(o.data.uv_layers) == 0:
                apply_box_uv(o, scale=1.5)

    for mname, spec in mat_specs.items():
        mat = bpy.data.materials.get(mname)
        if mat:
            rebuild_cc0_mat(mat, **spec)

    bpy.ops.file.pack_all()
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.export_scene.gltf(
        filepath=str(glb),
        use_selection=True,
        export_format="GLB",
        export_yup=True,
        export_apply=False,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_skins=True,
        export_animations=True,
    )
    print(f"[UPGRADED] {name}: {glb.stat().st_size / (1024*1024):.2f} MB")


def main() -> None:
    upgrade_glb(
        "C4_Suspended_Basket.glb",
        {
            "MAT_BlueSteel": {"folder": "painted_metal", "tint": (0.38, 0.56, 0.70), "metallic": 0.65, "rough_mult": 0.85},
            "MAT_DeckGrate": {"folder": "rust_metal", "tint": (0.55, 0.52, 0.48), "metallic": 0.82, "rough_mult": 0.90},
            "MAT_FootStencil": {"folder": "plaster_damaged", "tint": (0.95, 0.88, 0.65), "metallic": 0.0, "rough_mult": 0.95},
            "MAT_OchreService": {"folder": "painted_metal", "tint": (0.92, 0.66, 0.24), "metallic": 0.25, "rough_mult": 0.80},
            "MAT_WornEnamel": {"folder": "painted_metal", "tint": (0.35, 0.46, 0.42), "metallic": 0.35, "rough_mult": 0.78},
        },
    )
    upgrade_glb(
        "R00_Shard_Master.glb",
        {
            "MAT_Empty_Socket": {"folder": "concrete_damaged", "tint": (0.36, 0.35, 0.32), "metallic": 0.15, "rough_mult": 0.90},
            "MAT_Rubbing_Card": {"folder": "fabric_burlap", "tint": (0.86, 0.80, 0.68), "metallic": 0.0, "rough_mult": 0.96},
            "MAT_Shard_BlackGlass": {"folder": "metal_brushed", "tint": (0.08, 0.10, 0.12), "metallic": 0.35, "rough_val": 0.18},
            "MAT_Shard_SilverSeam": {"folder": "metal_brushed", "tint": (0.82, 0.85, 0.88), "metallic": 0.95, "rough_val": 0.24},
        },
    )


if __name__ == "__main__":
    main()
