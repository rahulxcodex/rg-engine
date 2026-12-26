"""Generate the opening cast from the repository G06 body recipes."""
import sys
from pathlib import Path

import bpy

sys.dont_write_bytecode = True
here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent))
from blender.scripts.phase06_characters_zombies_bosses import (
    bind_skinned_auto, create_armature, _humanoid_bones, _build_body_mesh, _char_mats, clear_scene, get_or_create_collection,
)


def weights(point):
    # Blend knees and elbows instead of splitting the limbs at a single vertex row.
    suffix = "_L" if point.x < 0 else "_R"
    if point.z > 1.54:
        return [("Head", 1)]
    if point.z < .9:
        bend = min(1, max(0, (point.z-.425)/.13))
        return [("Shin"+suffix, 1-bend), ("Thigh"+suffix, bend)]
    if abs(point.x) > .19:
        bend = min(1, max(0, (point.z-1.09)/.12))
        return [("UpperArm"+suffix, bend), ("Forearm"+suffix, 1-bend)]
    return [("Chest" if point.z > 1.23 else "Hips", 1)]


clear_scene()
cast = get_or_create_collection("Opening")
materials = _char_mats()
for key, coat, trousers, hair, variant in [
    ("inez", 10, 9, 5, "standard"),
    ("deni", 13, 16, 6, "hat_cap"),
    ("worker", 14, 11, 6, "standard"),
]:
    actor = _build_body_mesh(cast, materials, key, 0, coat, trousers, hair,
                             variant=variant, animate=False)
    rig = create_armature(key+"_rig", _humanoid_bones(), cast)
    bind_skinned_auto(actor, rig, weights)
    bpy.ops.object.select_all(action='DESELECT')
    actor.select_set(True)
    rig.select_set(True)
    bpy.ops.export_scene.gltf(filepath=str(here/'pkg'/(key+'.glb')), use_selection=True,
                              export_animations=False, export_format='GLB')
