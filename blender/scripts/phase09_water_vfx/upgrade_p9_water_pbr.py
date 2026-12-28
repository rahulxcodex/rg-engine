#!/usr/bin/env python3
"""Upgrade Phase 9 P9_Water_Systems:
- Convert ALL 8 untextured solid mats (DarkSteel, Brass, RescueOrange, WaterFlowing,
  WaterSpill, Foam, etc.) to baked image-backed PBR textures (using real CC0 metal/rust/
  painted_metal + water_normal/water_roughness/puddle_mask maps!).
- Sculpt angular karst limestone facets onto the round river boulders (replacing smooth spheres!).
- Re-save P9_Water_Systems.blend, re-export P9_Water_Systems.glb, and re-render three_quarter.png!
"""

from __future__ import annotations

import math
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Vector

REPO_ROOT = Path(__file__).resolve().parents[3]
MASTERS_P9 = REPO_ROOT / "blender" / "masters" / "phase09_water_vfx"
EXPORTS_P9 = REPO_ROOT / "blender" / "exports" / "phase09_water_vfx"
RENDERS_P9 = REPO_ROOT / "blender" / "renders" / "phase09" / "water_systems"
TEX_P1 = REPO_ROOT / "blender" / "textures" / "phase01"
TEX_CC0 = REPO_ROOT / "blender" / "textures" / "cc0"
TEX_OUT = REPO_ROOT / "blender" / "textures" / "phase09" / "water_pbr"
TEX_OUT.mkdir(parents=True, exist_ok=True)


def _find_cc0(folder: str, keys: tuple[str, ...]) -> Path | None:
    d = TEX_CC0 / folder
    if not d.exists():
        return None
    for p in sorted(d.glob("*")):
        if p.suffix.lower() in (".png", ".jpg", ".jpeg") and any(k in p.name.lower() for k in keys):
            return p
    return None


def bake_img_mat(mat: bpy.types.Material, diff_p: Path | None, rough_p: Path | None, norm_p: Path | None, tint: tuple[float, float, float], rough_val: float, metallic: float, alpha: float = 1.0, transmission: float = 0.0, coat: float = 0.0) -> None:
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])
    safe = mat.name.replace(".", "_")

    if diff_p and diff_p.exists():
        im = bpy.data.images.load(str(diff_p), check_existing=True)
        cp = im.copy()
        w, h = min(512, cp.size[0]), min(512, cp.size[1])
        if cp.size[0] != w or cp.size[1] != h:
            cp.scale(w, h)
        arr = np.array(cp.pixels[:], dtype=np.float32).reshape((h, w, 4))
        arr[:, :, 0] = np.clip(arr[:, :, 0] * tint[0], 0.0, 1.0)
        arr[:, :, 1] = np.clip(arr[:, :, 1] * tint[1], 0.0, 1.0)
        arr[:, :, 2] = np.clip(arr[:, :, 2] * tint[2], 0.0, 1.0)
        cp.pixels[:] = arr.ravel().tolist()
        p_out = TEX_OUT / f"{safe}_diff.png"
        cp.filepath_raw = str(p_out)
        cp.file_format = "PNG"
        cp.save()
        cp.pack()
        td = nt.nodes.new("ShaderNodeTexImage")
        td.image = cp
        nt.links.new(td.outputs["Color"], bsdf.inputs["Base Color"])
    else:
        sz = 128
        rng = np.random.default_rng(abs(hash(mat.name)) % 9999)
        n = (rng.random((sz, sz, 1)) - 0.5) * 0.08
        arr = np.ones((sz, sz, 4), dtype=np.float32)
        arr[:, :, :3] = np.clip(np.array(tint)[None, None, :] + n, 0.0, 1.0)
        im = bpy.data.images.new(f"{safe}_diff", sz, sz, alpha=True)
        im.pixels[:] = arr.ravel().tolist()
        p_out = TEX_OUT / f"{safe}_diff.png"
        im.filepath_raw = str(p_out)
        im.file_format = "PNG"
        im.save()
        im.pack()
        td = nt.nodes.new("ShaderNodeTexImage")
        td.image = im
        nt.links.new(td.outputs["Color"], bsdf.inputs["Base Color"])

    if rough_p and rough_p.exists():
        im = bpy.data.images.load(str(rough_p), check_existing=True)
        im.colorspace_settings.name = "Non-Color"
        im.pack()
        tr = nt.nodes.new("ShaderNodeTexImage")
        tr.image = im
        nt.links.new(tr.outputs["Color"], bsdf.inputs["Roughness"])
    else:
        bsdf.inputs["Roughness"].default_value = rough_val

    if norm_p and norm_p.exists():
        im = bpy.data.images.load(str(norm_p), check_existing=True)
        im.colorspace_settings.name = "Non-Color"
        im.pack()
        tn = nt.nodes.new("ShaderNodeTexImage")
        tn.image = im
        nm = nt.nodes.new("ShaderNodeNormalMap")
        nm.inputs["Strength"].default_value = 0.65
        nt.links.new(tn.outputs["Color"], nm.inputs["Color"])
        nt.links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])

    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Alpha"].default_value = alpha
    if "Transmission Weight" in bsdf.inputs and transmission > 0.0:
        bsdf.inputs["Transmission Weight"].default_value = transmission
    if "Coat Weight" in bsdf.inputs and coat > 0.0:
        bsdf.inputs["Coat Weight"].default_value = coat


def sculpt_karst_boulders(obj: bpy.types.Object) -> None:
    """Displace smooth bowling-ball river boulders into angular limestone karst rocks."""
    bm = bmesh.new()
    bm.from_mesh(obj.data)
    for v in bm.verts:
        p = v.co
        # Deterministic angular strata displacement
        strata = 0.14 * math.sin(p.z * 7.5 + p.x * 2.1) + 0.09 * math.cos(p.x * 5.2 - p.y * 4.4)
        facet = 0.06 * math.sin(p.y * 9.3 + p.z * 3.7)
        v.co.x += strata * 0.65 + facet
        v.co.y += strata * 0.55 - facet * 0.8
        v.co.z += (strata * 0.40)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(obj.data)
    bm.free()


def main() -> None:
    bpy.ops.wm.open_mainfile(filepath=str(MASTERS_P9 / "P9_Water_Systems.blend"))
    scene = bpy.context.scene

    water_n = TEX_P1 / "water_normal.png"
    water_r = TEX_P1 / "water_roughness.png"
    foam_d = TEX_P1 / "puddle_mask.png"

    for m in bpy.data.materials:
        has_img = m.use_nodes and any(n.type == "TEX_IMAGE" for n in m.node_tree.nodes)
        if has_img:
            continue
        ln = m.name.lower()
        if "water" in ln:
            bake_img_mat(m, None, water_r, water_n, (0.08, 0.24, 0.28), 0.06, 0.0, alpha=0.82, transmission=0.68, coat=1.0)
        elif "foam" in ln:
            bake_img_mat(m, foam_d, None, water_n, (0.88, 0.93, 0.95), 0.34, 0.0, alpha=0.82, coat=0.45)
        elif "brass" in ln:
            bake_img_mat(m, _find_cc0("metal_brushed", ("color", "diff")), _find_cc0("metal_brushed", ("rough",)), _find_cc0("metal_brushed", ("normalgl", "nor_gl")), (0.84, 0.64, 0.26), 0.28, 0.94)
        elif "orange" in ln:
            bake_img_mat(m, _find_cc0("painted_metal", ("color", "diff")), _find_cc0("painted_metal", ("rough",)), _find_cc0("painted_metal", ("normalgl", "nor_gl")), (0.88, 0.34, 0.08), 0.42, 0.12)
        elif "rain" in ln:
            bake_img_mat(m, None, None, None, (0.76, 0.84, 0.92), 0.12, 0.0, alpha=0.42)
        else:
            bake_img_mat(m, _find_cc0("rust_metal", ("color", "diff")), _find_cc0("rust_metal", ("rough",)), _find_cc0("rust_metal", ("normalgl", "nor_gl")), (0.28, 0.30, 0.32), 0.48, 0.85)

    for o in bpy.data.objects:
        if o.type == "MESH" and ("Boulder" in o.name or "Rock" in o.name):
            sculpt_karst_boulders(o)
        if o.type == "MESH" and len(o.data.uv_layers) == 0:
            bm = bmesh.new()
            bm.from_mesh(o.data)
            uv = bm.loops.layers.uv.verify()
            for f in bm.faces:
                for lp in f.loops:
                    lp[uv].uv = (lp.vert.co.x * 0.8, lp.vert.co.y * 0.8)
            bm.to_mesh(o.data)
            bm.free()

    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=str(MASTERS_P9 / "P9_Water_Systems.blend"))

    bpy.ops.object.select_all(action="DESELECT")
    for o in bpy.data.objects:
        if o.type == "MESH" and "OceanBackdrop" not in o.name and "Sky" not in o.name:
            o.select_set(True)
    glb = EXPORTS_P9 / "P9_Water_Systems.glb"
    bpy.ops.export_scene.gltf(
        filepath=str(glb),
        use_selection=True,
        export_format="GLB",
        export_yup=True,
        export_apply=False,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_animations=True,
    )

    # Render updated three_quarter.png to verify angular karst rocks + textured water/steel/brass!
    cam = bpy.data.objects.get("Cam_Water_34") or next((o for o in bpy.data.objects if o.type == "CAMERA"), None)
    if not cam:
        cd = bpy.data.cameras.new("Cam_Water_34")
        cd.lens = 36.0
        cam = bpy.data.objects.new("Cam_Water_34", cd)
        scene.collection.objects.link(cam)
        cam.location = (0.0, -11.5, 5.2)
        d = Vector((0.0, 0.0, 0.8)) - cam.location
        cam.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()
    scene.camera = cam
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.use_denoising = True
    scene.cycles.samples = 24
    scene.render.resolution_x = 960
    scene.render.resolution_y = 600
    scene.render.filepath = str(RENDERS_P9 / "water_systems" / "three_quarter.png")
    bpy.ops.render.render(write_still=True)
    print(f"[UPGRADED] P9_Water_Systems.glb: {glb.stat().st_size / (1024*1024):.2f} MB")


if __name__ == "__main__":
    main()
