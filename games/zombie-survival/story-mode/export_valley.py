"""Run with Blender in background mode. Keep the authored masters untouched.

Supports optional --split-districts to export district manifests and shared home
prototypes with stable node names, local origins, and floor/door markers alongside
the backward-compatible pkg/catalog.glb.
"""
import json
from pathlib import Path
import re
import sys

sys.dont_write_bytecode = True
import bpy

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[2]))
from blender.scripts.phase07_buildings.build_50plus_buildings_catalog import build_catalog

split_districts = '--split-districts' in sys.argv[1:]
out_dir = here / 'pkg'
out_dir.mkdir(exist_ok=True)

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
for mat in bpy.data.materials:
    if not mat.use_nodes or not mat.node_tree:
        continue
    for node in mat.node_tree.nodes:
        if node.type == 'BSDF_PRINCIPLED':
            for sock_name in ('Roughness', 'Metallic'):
                sock = node.inputs.get(sock_name)
                if sock and not sock.is_linked and isinstance(sock.default_value, (int, float)):
                    sock.default_value = max(0.0, min(1.0, float(sock.default_value)))

# Build stable catalog metadata: node names, local origins, floor markers, facadeOnly flags.
hero_interiors = {
    'I1': {
        'id': 'I1',
        'name': 'West Road Clinic',
        'floorMarkerLocalM': 0.24,
        'doors': [
            {'name': 'I1_Door_South', 'localPos': [0.0, 0.24, -6.15], 'widthM': 2.0, 'hingePivot': [-1.0, 0.24, -6.15], 'jambWidthM': 0.14},
            {'name': 'I1_Door_North', 'localPos': [0.0, 0.24, 6.15], 'widthM': 2.0, 'hingePivot': [-1.0, 0.24, 6.15], 'jambWidthM': 0.14},
        ],
        'facadeOnly': False,
    },
    'I01': {
        'id': 'I01',
        'name': "Deni's Cottage",
        'floorMarkerLocalM': 0.32,
        'upperFloorMarkerLocalM': 3.05,
        'doors': [
            {'name': 'I01_Door_South', 'localPos': [0.0, 0.32, -5.9], 'widthM': 1.06, 'hingePivot': [-0.53, 0.32, -5.9], 'jambWidthM': 0.12},
            {'name': 'I01_Door_North', 'localPos': [1.2, 0.32, 5.9], 'widthM': 1.06, 'hingePivot': [0.67, 0.32, 5.9], 'jambWidthM': 0.12},
        ],
        'facadeOnly': False,
    },
}

is_i1 = lambda name: bool(re.search(r'(^|_)I1(_|$)', name))
is_i01 = lambda name: bool(re.search(r'(^|_)I01(_|$)', name))

manifest = {'totalObjects': len(objects), 'heroInteriors': hero_interiors, 'districts': {}, 'homePrototypes': []}
for obj in objects:
    entry = {
        'nodeName': obj.name,
        'localOrigin': [0.0, 0.0, 0.0],
        'floorMarkerLocalM': 0.32 if obj.name.startswith('HOME_') else 0.24 if is_i1(obj.name) else 0.0,
        'facadeOnly': not (obj.name.startswith('HOME_') or is_i1(obj.name) or is_i01(obj.name)),
    }
    if obj.name.startswith('HOME_'):
        manifest['homePrototypes'].append(entry)
    else:
        parts = obj.name.split('_')
        district = parts[1][0] if len(parts) > 1 and parts[1] else 'X'
        manifest['districts'].setdefault(district, []).append(entry)

(out_dir / 'catalog_manifest.json').write_text(json.dumps(manifest, indent=2), encoding='utf8')

if split_districts:
    dist_dir = out_dir / 'districts'
    dist_dir.mkdir(exist_ok=True)
    # Export shared home prototypes bundle separately from district landmark packs.
    bpy.ops.object.select_all(action='DESELECT')
    home_objs = [o for o in objects if o.name.startswith('HOME_')]
    for o in home_objs:
        o.select_set(True)
    if home_objs:
        bpy.ops.export_scene.gltf(filepath=str(dist_dir / 'homes_shared.glb'), use_selection=True,
                                  export_format='GLB', export_animations=False, export_cameras=False, export_lights=False)
    for district_code, entries in sorted(manifest['districts'].items()):
        names = {e['nodeName'] for e in entries}
        bpy.ops.object.select_all(action='DESELECT')
        selected = [o for o in objects if o.name in names]
        for o in selected:
            o.select_set(True)
            # Keep attached details such as the I2 landing pad in the split pack.
            for child in o.children_recursive:
                child.select_set(True)
        if selected:
            bpy.ops.export_scene.gltf(filepath=str(dist_dir / f'district_{district_code}.glb'), use_selection=True,
                                      export_format='GLB', export_animations=False, export_cameras=False, export_lights=False)

bpy.ops.object.select_all(action='SELECT')
bpy.ops.export_scene.gltf(filepath=str(out_dir / 'catalog.glb'), export_format='GLB',
                          export_animations=False, export_cameras=False, export_lights=False)
