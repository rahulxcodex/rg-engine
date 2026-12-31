#!/usr/bin/env python3
"""Render clean 2x2 studio contact sheets for GLB asset directories (Phase 14 & Phase 15).

Usage:
  blender --background --python-exit-code 1 --python blender/pipeline/render_glb_contact_sheets.py -- \
      blender/exports/phase14_fgh_assets blender/renders/phase14_fgh_assets --samples 12 --tile 320x200
"""
from __future__ import annotations

import math
import sys
from pathlib import Path
from typing import List, Tuple

import bpy
from mathutils import Vector
from PIL import Image, ImageDraw


def _parse_args() -> Tuple[Path, Path, int, int, int, bool]:
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    src = Path(argv[0]) if len(argv) >= 1 else Path("blender/exports/phase14_fgh_assets")
    dst = Path(argv[1]) if len(argv) >= 2 else Path("blender/renders/phase14_fgh_assets")
    samples = 10
    tw, th = 320, 200
    skip_existing = True
    i = 2
    while i < len(argv):
        if argv[i] == "--samples" and i + 1 < len(argv):
            samples = int(argv[i + 1])
            i += 2
        elif argv[i] == "--tile" and i + 1 < len(argv):
            tw, th = (int(x) for x in argv[i + 1].lower().split("x"))
            i += 2
        elif argv[i] == "--overwrite":
            skip_existing = False
            i += 1
        else:
            i += 1
    return src, dst, samples, tw, th, skip_existing


def _clear_scene() -> bpy.types.Scene:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.use_denoising = False
    scene.cycles.max_bounces = 3
    scene.cycles.diffuse_bounces = 2
    scene.cycles.glossy_bounces = 2
    scene.render.image_settings.file_format = "PNG"
    scene.render.film_transparent = False
    scene.view_settings.view_transform = "AgX" if "AgX" in [i.identifier for i in scene.view_settings.bl_rna.properties["view_transform"].enum_items] else "Filmic"
    world = bpy.data.worlds.new("StudioWorld")
    scene.world = world
    world.use_nodes = True
    bg = world.node_tree.nodes.get("Background")
    if bg:
        bg.inputs[0].default_value = (0.34, 0.37, 0.41, 1.0)
        bg.inputs[1].default_value = 0.9
    return scene


def _add_sun(scene: bpy.types.Scene, name: str, rot_euler: Tuple[float, float, float], energy: float, color=(1, 1, 1)) -> None:
    ld = bpy.data.lights.new(name, type="SUN")
    ld.energy = energy
    ld.color = color
    ld.angle = 0.18
    obj = bpy.data.objects.new(name, ld)
    obj.rotation_euler = rot_euler
    scene.collection.objects.link(obj)


def _aim(cam: bpy.types.Object, target: Vector) -> None:
    direction = target - cam.location
    cam.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()


def _render_sheet(glb_path: Path, out_sheet: Path, category: str, samples: int, tw: int, th: int) -> None:
    scene = _clear_scene()
    scene.cycles.samples = samples
    scene.render.resolution_x = tw
    scene.render.resolution_y = th
    scene.render.resolution_percentage = 100

    _add_sun(scene, "Key", (math.radians(52), 0.0, math.radians(-38)), 3.2, (1.0, 0.96, 0.90))
    _add_sun(scene, "Fill", (math.radians(64), 0.0, math.radians(142)), 1.2, (0.76, 0.85, 1.0))

    bpy.ops.import_scene.gltf(filepath=str(glb_path))
    meshes = [o for o in scene.objects if o.type == "MESH"]
    if not meshes:
        return

    deps = bpy.context.evaluated_depsgraph_get()
    pts: List[Vector] = []
    tris = 0
    for o in meshes:
        ev = o.evaluated_get(deps)
        tris += sum(max(0, len(p.vertices) - 2) for p in ev.data.polygons)
        for c in ev.bound_box:
            pts.append(ev.matrix_world @ Vector(c))
    mn = Vector((min(v.x for v in pts), min(v.y for v in pts), min(v.z for v in pts)))
    mx = Vector((max(v.x for v in pts), max(v.y for v in pts), max(v.z for v in pts)))
    ctr = (mn + mx) * 0.5
    radius = max(0.35, (mx - mn).length * 0.5)

    # Subtle studio ground disc slightly below mn.z
    bpy.ops.mesh.primitive_plane_add(size=radius * 8.0, location=(ctr.x, ctr.y, mn.z - 0.002))
    ground = bpy.context.active_object
    gm = bpy.data.materials.new("Ground")
    gm.use_nodes = True
    bsdf = gm.node_tree.nodes.get("Principled BSDF")
    if bsdf:
        bsdf.inputs["Base Color"].default_value = (0.28, 0.30, 0.33, 1.0)
        bsdf.inputs["Roughness"].default_value = 0.88
    ground.data.materials.append(gm)

    cd = bpy.data.cameras.new("Cam")
    cd.lens = 42.0
    cd.clip_start = 0.01
    cd.clip_end = max(1000.0, radius * 40.0)
    cam = bpy.data.objects.new("Cam", cd)
    scene.collection.objects.link(cam)
    scene.camera = cam

    views = [
        ("hero_34", math.radians(38), math.radians(24), 2.85),
        ("rear_34", math.radians(218), math.radians(24), 2.85),
        ("side_elev", math.radians(90), math.radians(14), 3.10),
        ("top_diag", math.radians(25), math.radians(56), 2.95),
    ]
    out_sheet.parent.mkdir(parents=True, exist_ok=True)
    header = 34
    pad = 6
    sheet = Image.new("RGB", (tw * 2 + pad * 3, header + th * 2 + pad * 3), (24, 27, 31))
    draw = ImageDraw.Draw(sheet)
    mb = glb_path.stat().st_size / (1024.0 * 1024.0)
    draw.text((10, 10), f"{glb_path.stem}  [{category}]  {tris:,} tris  {mb:.2f} MB", fill=(238, 240, 244))

    tmp_png = out_sheet.parent / "_tmp_view.png"
    for idx, (label, az, el, dist_mul) in enumerate(views):
        d = radius * dist_mul
        cam.location = Vector((
            ctr.x + d * math.cos(el) * math.sin(az),
            ctr.y - d * math.cos(el) * math.cos(az),
            ctr.z + d * math.sin(el),
        ))
        _aim(cam, ctr)
        scene.render.filepath = str(tmp_png)
        bpy.ops.render.render(write_still=True)
        tile = Image.open(tmp_png).convert("RGB")
        r, c = divmod(idx, 2)
        px = pad + c * (tw + pad)
        py = header + pad + r * (th + pad)
        sheet.paste(tile, (px, py))
        draw.rectangle([px + 4, py + 4, px + 82, py + 22], fill=(18, 20, 24))
        draw.text((px + 9, py + 7), label, fill=(242, 184, 92))
    if tmp_png.exists():
        tmp_png.unlink()
    sheet.save(out_sheet, optimize=True)
    print(f"[SHEET] {out_sheet} ({tris:,} tris)")


def main() -> int:
    src_root, dst_root, samples, tw, th, skip_existing = _parse_args()
    glbs = sorted(src_root.rglob("*.glb"))
    print(f"Found {len(glbs)} GLBs under {src_root}")
    for p in glbs:
        if p.stat().st_size < 1024:
            continue
        rel = p.relative_to(src_root)
        category = rel.parts[0] if len(rel.parts) > 1 else "root"
        out_sheet = dst_root / category / p.stem / "contact_sheet.png"
        if skip_existing and out_sheet.exists() and out_sheet.stat().st_size > 2048:
            continue
        _render_sheet(p, out_sheet, category, samples, tw, th)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
