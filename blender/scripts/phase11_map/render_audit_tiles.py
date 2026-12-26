"""Render 500 m x 500 m audit tiles and full-valley overview from Karst_Valley_8x6km.blend.

Usage:
  blender --background blender/masters/phase11_map/Karst_Valley_8x6km.blend \
    --python blender/scripts/phase11_map/render_audit_tiles.py -- full
"""
import sys
from pathlib import Path

import bpy

ROOT = Path(__file__).resolve().parents[3]
OUT_DIR = ROOT / "blender/renders/phase11_map"
TILE_DIR = OUT_DIR / "tiles_500m"
TILE_DIR.mkdir(parents=True, exist_ok=True)

TILE_SIZE = 500.0
NX = 16  # 8000 / 500
NY = 12  # 6000 / 500


def setup_render(res_x, res_y, samples=4):
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = samples
    scene.cycles.use_denoising = False
    scene.cycles.max_bounces = 2
    scene.cycles.diffuse_bounces = 1
    scene.cycles.glossy_bounces = 1
    scene.render.resolution_x = res_x
    scene.render.resolution_y = res_y
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.use_persistent_data = True


def make_ortho_cam(name, x, y, z, scale):
    cam_data = bpy.data.cameras.new(name)
    cam_data.type = "ORTHO"
    cam_data.ortho_scale = scale
    cam_data.clip_start = 1.0
    cam_data.clip_end = 5000.0
    cam_obj = bpy.data.objects.new(name, cam_data)
    bpy.context.scene.collection.objects.link(cam_obj)
    cam_obj.location = (x, y, z)
    cam_obj.rotation_euler = (0.0, 0.0, 0.0)
    return cam_obj


def main():
    scene = bpy.context.scene
    args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    mode = args[0] if args else "sample"

    # 1. Full 8x6 km valley overview
    setup_render(1024, 768, samples=6)
    cam = make_ortho_cam("AUDIT_CAM_Overview", 4000.0, 3000.0, 1200.0, 8200.0)
    scene.camera = cam
    scene.render.filepath = str(OUT_DIR / "valley_overview.png")
    bpy.ops.render.render(write_still=True)

    # 2. 500 m x 500 m grid tiles
    setup_render(384, 384, samples=4)
    cam_tile = make_ortho_cam("AUDIT_CAM_Tile", 250.0, 250.0, 800.0, TILE_SIZE)
    scene.camera = cam_tile

    if mode == "full":
        coords = [(ix, iy) for iy in range(NY) for ix in range(NX)]
    else:
        coords = [
            (1, 10), (5, 9), (10, 10), (13, 9),
            (3, 4), (7, 5), (9, 4), (13, 5),
            (1, 1), (5, 2), (9, 2), (13, 3),
        ]

    total = len(coords)
    for idx, (ix, iy) in enumerate(coords, 1):
        cx = (ix + 0.5) * TILE_SIZE
        cy = (iy + 0.5) * TILE_SIZE
        cam_tile.location = (cx, cy, 800.0)
        out_path = TILE_DIR / f"tile_E{ix*500:04d}_N{iy*500:04d}.png"
        scene.render.filepath = str(out_path)
        bpy.ops.render.render(write_still=True)
        if idx % 16 == 0 or idx == total:
            print(f"[{idx}/{total}] Rendered {out_path.name}", flush=True)


if __name__ == "__main__":
    main()
