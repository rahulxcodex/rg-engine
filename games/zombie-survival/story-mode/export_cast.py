"""Generate the opening cast from the repository G06 body recipes with animations and sockets."""
import json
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


def add_idle_breath_action(rig, name):
    """Ensure opening cast GLBs carry a grounded Idle breath clip instead of a rigid bind pose."""
    if not rig.animation_data:
        rig.animation_data_create()
    action = bpy.data.actions.new(name=f"{name}_Idle")
    rig.animation_data.action = action
    bpy.ops.object.mode_set(mode='POSE')
    scene = bpy.context.scene
    scene.frame_start = 1
    scene.frame_end = 120
    chest = rig.pose.bones.get("Chest")
    head = rig.pose.bones.get("Head")
    if chest:
        for frame, rot_x in [(1, 0.0), (60, 0.024), (120, 0.0)]:
            chest.rotation_mode = 'XYZ'
            chest.rotation_euler = (rot_x, 0.0, 0.0)
            chest.keyframe_insert(data_path="rotation_euler", frame=frame)
    if head:
        for frame, rot_z in [(1, -0.02), (60, 0.02), (120, -0.02)]:
            head.rotation_mode = 'XYZ'
            head.rotation_euler = (0.0, 0.0, rot_z)
            head.keyframe_insert(data_path="rotation_euler", frame=frame)
    bpy.ops.object.mode_set(mode='OBJECT')


out_dir = here / 'pkg'
out_dir.mkdir(parents=True, exist_ok=True)
clear_scene()
cast = get_or_create_collection("Opening")
materials = _char_mats()
socket_manifest = {}
for key, coat, trousers, hair, variant in [
    ("inez", 10, 9, 5, "standard"),
    ("deni", 13, 16, 6, "hat_cap"),
    ("worker", 14, 11, 6, "standard"),
]:
    actor = _build_body_mesh(cast, materials, key, 0, coat, trousers, hair,
                             variant=variant, animate=False)
    rig = create_armature(key+"_rig", _humanoid_bones(), cast)
    bind_skinned_auto(actor, rig, weights)
    add_idle_breath_action(rig, key)
    bpy.ops.object.select_all(action='DESELECT')
    actor.select_set(True)
    rig.select_set(True)
    bpy.ops.export_scene.gltf(filepath=str(out_dir/(key+'.glb')), use_selection=True,
                              export_animations=True, export_format='GLB')
    socket_manifest[key] = {
        "bones": [b.name for b in rig.data.bones],
        "sockets": {
            "palm_r": "Hand_R",
            "palm_l": "Hand_L",
            "hip": "Hips",
            "breast": "Chest",
            "head": "Head",
        },
        "animation": f"{key}_Idle",
    }

(out_dir / 'opening_cast_sockets.json').write_text(
    json.dumps(socket_manifest, indent=2) + "\n", encoding="utf-8"
)
