"""Bake a shared alpha-tested crown atlas (left: Scots pine, right: silver birch)
directly from the repository Blender tree exports.

Usage:
  blender -b --factory-startup --python-exit-code 1 -P bake_crown_atlas.py
"""
from pathlib import Path
import sys

sys.dont_write_bytecode = True
import bpy

here = Path(__file__).resolve().parent
exports = here.parents[2] / 'blender/exports/phase08_nature'
out_dir = here / 'pkg'
out_dir.mkdir(exist_ok=True)
out_path = out_dir / 'crown-atlas.png'


def clear_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def render_species_card(glb_path: Path, output_png: Path, size: int = 256):
    clear_scene()
    bpy.ops.import_scene.gltf(filepath=str(glb_path))
    meshes = [o for o in bpy.context.scene.objects if o.type == 'MESH' and not o.name.startswith('COL_')]
    if not meshes:
        raise RuntimeError(f'No renderable meshes in {glb_path}')
    xs = [(o.matrix_world @ v.co).x for o in meshes for v in o.data.vertices]
    ys = [(o.matrix_world @ v.co).y for o in meshes for v in o.data.vertices]
    zs = [(o.matrix_world @ v.co).z for o in meshes for v in o.data.vertices]
    min_x, max_x = min(xs), max(xs)
    min_y, max_y = min(ys), max(ys)
    min_z, max_z = min(zs), max(zs)
    cx = (min_x + max_x) * 0.5
    cy = (min_y + max_y) * 0.5
    cz = (min_z + max_z) * 0.5
    span = max(1.0, max_x - min_x, max_y - min_y, max_z - min_z)

    cam_data = bpy.data.cameras.new('OrthoCam')
    cam_data.type = 'ORTHO'
    cam_data.ortho_scale = span * 1.12
    cam = bpy.data.objects.new('OrthoCam', cam_data)
    bpy.context.scene.collection.objects.link(cam)
    cam.location = (cx, cy - span * 2.0, cz)
    cam.rotation_euler = (1.5707963, 0.0, 0.0)
    bpy.context.scene.camera = cam

    light_data = bpy.data.lights.new('KeySun', type='SUN')
    light_data.energy = 2.6
    light = bpy.data.objects.new('KeySun', light_data)
    bpy.context.scene.collection.objects.link(light)
    light.rotation_euler = (0.7, 0.2, 0.4)

    scene = bpy.context.scene
    scene.render.engine = 'BLENDER_EEVEE_NEXT'
    scene.render.film_transparent = True
    scene.render.resolution_x = size
    scene.render.resolution_y = size
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = 'PNG'
    scene.render.image_settings.color_mode = 'RGBA'
    scene.render.filepath = str(output_png)
    bpy.ops.render.render(write_still=True)


def main():
    pine_tmp = out_dir / '_pine_card.png'
    birch_tmp = out_dir / '_birch_card.png'
    render_species_card(exports / 'P8_Tree_ScotsPine_Hero.glb', pine_tmp, 256)
    render_species_card(exports / 'P8_Tree_Birch.glb', birch_tmp, 256)

    from PIL import Image
    atlas = Image.new('RGBA', (512, 256), (0, 0, 0, 0))
    atlas.paste(Image.open(pine_tmp).convert('RGBA'), (0, 0))
    atlas.paste(Image.open(birch_tmp).convert('RGBA'), (256, 0))
    atlas.save(out_path, optimize=True)
    pine_tmp.unlink(missing_ok=True)
    birch_tmp.unlink(missing_ok=True)
    print(f'Baked crown atlas to {out_path}')


if __name__ == '__main__':
    main()
