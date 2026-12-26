"""Run with Blender in background mode. Keep the authored masters untouched."""
from pathlib import Path
import sys

sys.dont_write_bytecode = True
import bpy

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[2]))
from blender.scripts.phase07_buildings.build_50plus_buildings_catalog import build_catalog

bpy.ops.wm.read_factory_settings(use_empty=True)
objects = build_catalog(bpy.context.scene, playable_csv=here / 'plan/master/Locations.csv')
assert len(objects) == 66
for obj in objects:
    obj.location = (0, 0, 0)
# Limit only the in-memory export copy. The original CC0 images stay full resolution.
for image in bpy.data.images:
    if image.source == 'FILE' and max(image.size) > 512:
        ratio = 512 / max(image.size)
        image.scale(*(max(1, round(s * ratio)) for s in image.size))
        image.pack()
bpy.ops.export_scene.gltf(filepath=str(here/'pkg/catalog.glb'), export_format='GLB',
                          export_animations=False, export_cameras=False, export_lights=False)
