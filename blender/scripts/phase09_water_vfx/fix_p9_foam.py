#!/usr/bin/env python3
"""Fix hard-edged rectangular white foam patch on P9_Water_Systems river wake
using a smooth radial-faded noise RGBA PNG mask, re-export GLB, and copy render up."""

from __future__ import annotations

import math
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector

REPO_ROOT = Path(__file__).resolve().parents[3]
MASTER = REPO_ROOT / "blender" / "masters" / "phase09_water_vfx" / "P9_Water_Systems.blend"
GLB = REPO_ROOT / "blender" / "exports" / "phase09_water_vfx" / "P9_Water_Systems.glb"
TEX_OUT = REPO_ROOT / "blender" / "textures" / "phase09" / "water_pbr" / "foam_soft_rgba.png"
RENDER_OUT = REPO_ROOT / "blender" / "renders" / "phase09" / "water_systems" / "three_quarter.png"


def make_soft_foam_rgba(path: Path) -> Path:
    sz = 256
    y, x = np.mgrid[0:sz, 0:sz].astype(np.float32) / sz
    dx = (x - 0.5) * 2.0
    dy = (y - 0.5) * 2.0
    r = np.sqrt(dx * dx + dy * dy)
    rng = np.random.default_rng(7)
    n1 = np.sin(x * 19.0 + np.cos(y * 13.0) * 1.4) * 0.5 + 0.5
    n2 = np.cos(y * 27.0 - np.sin(x * 23.0) * 1.2) * 0.5 + 0.5
    n3 = rng.random((sz, sz)).astype(np.float32) * 0.15
    turb = 0.45 * n1 + 0.40 * n2 + n3
    env = np.clip(1.0 - r * 1.15, 0.0, 1.0) ** 1.8
    alpha = np.clip(env * (turb * 1.45 - 0.12), 0.0, 0.92)
    arr = np.ones((sz, sz, 4), dtype=np.float32)
    arr[:, :, 0] = 0.88
    arr[:, :, 1] = 0.93
    arr[:, :, 2] = 0.96
    arr[:, :, 3] = alpha
    im = bpy.data.images.new("foam_soft_rgba", sz, sz, alpha=True)
    im.pixels[:] = arr.ravel().tolist()
    path.parent.mkdir(parents=True, exist_ok=True)
    im.filepath_raw = str(path)
    im.file_format = "PNG"
    im.save()
    im.pack()
    return path


def main() -> None:
    bpy.ops.wm.open_mainfile(filepath=str(MASTER))
    scene = bpy.context.scene
    fp = make_soft_foam_rgba(TEX_OUT)
    im = bpy.data.images.load(str(fp), check_existing=True)
    im.pack()

    for m in bpy.data.materials:
        if "foam" in m.name.lower():
            m.use_nodes = True
            nt = m.node_tree
            nt.nodes.clear()
            out = nt.nodes.new("ShaderNodeOutputMaterial")
            bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
            td = nt.nodes.new("ShaderNodeTexImage")
            td.image = im
            nt.links.new(td.outputs["Color"], bsdf.inputs["Base Color"])
            nt.links.new(td.outputs["Alpha"], bsdf.inputs["Alpha"])
            bsdf.inputs["Roughness"].default_value = 0.30
            nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=str(MASTER))

    bpy.ops.object.select_all(action="DESELECT")
    for o in bpy.data.objects:
        if o.type == "MESH" and "OceanBackdrop" not in o.name and "Sky" not in o.name:
            o.select_set(True)
    bpy.ops.export_scene.gltf(
        filepath=str(GLB),
        use_selection=True,
        export_format="GLB",
        export_yup=True,
        export_apply=False,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_animations=True,
    )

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
    scene.render.filepath = str(RENDER_OUT)
    bpy.ops.render.render(write_still=True)
    print(f"[FIXED] P9_Water_Systems soft foam mask -> {GLB.stat().st_size / (1024*1024):.2f} MB")


if __name__ == "__main__":
    main()
