"""Headless Blender audit & collision proxy extractor for P5 bosses (B01-B10)."""
import json
import sys
from pathlib import Path

import bpy
from mathutils import Vector

repo_root = Path(__file__).resolve().parents[4]
exports_dir = repo_root / "blender" / "exports"
out_path = Path(__file__).resolve().parents[1] / "data" / "boss_collision_proxies.json"

results = {}

for num in range(1, 11):
    code = f"B{num:02d}"
    matches = sorted(exports_dir.glob(f"p5_boss_{code.lower()}_*.glb"))
    if not matches:
        results[code] = {"error": f"missing glb for {code}"}
        continue
    glb = matches[0]

    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(glb))

    meshes = [o for o in bpy.data.objects if o.type == "MESH"]
    armatures = [o for o in bpy.data.objects if o.type == "ARMATURE"]
    actions = sorted(a.name for a in bpy.data.actions)

    min_v = Vector((1e9, 1e9, 1e9))
    max_v = Vector((-1e9, -1e9, -1e9))
    vertex_count = 0
    for obj in meshes:
        vertex_count += len(obj.data.vertices)
        for corner in obj.bound_box:
            wc = obj.matrix_world @ Vector(corner)
            min_v.x = min(min_v.x, wc.x)
            min_v.y = min(min_v.y, wc.y)
            min_v.z = min(min_v.z, wc.z)
            max_v.x = max(max_v.x, wc.x)
            max_v.y = max(max_v.y, wc.y)
            max_v.z = max(max_v.z, wc.z)

    if vertex_count == 0:
        min_v = Vector((-0.5, -0.5, 0.0))
        max_v = Vector((0.5, 0.5, 2.0))

    size = max_v - min_v
    center = (min_v + max_v) * 0.5
    radius = round(max(size.x, size.y) * 0.5, 3)
    height = round(size.z, 3)
    bones = sum(len(a.data.bones) for a in armatures)

    has_idle = any(code in name and ("_Idle_" in name or name.endswith("_Idle")) for name in actions)
    has_telegraph = any(code in name and ("_Telegraph_" in name or name.endswith("_Telegraph")) for name in actions)
    has_stagger = any(code in name and ("_Stagger_" in name or name.endswith("_Stagger")) for name in actions)
    has_weak = any(code in name and "WeakPoint" in name for name in actions)

    results[code] = {
        "source": str(glb.relative_to(repo_root)),
        "mesh_count": len(meshes),
        "vertex_count": vertex_count,
        "armature_count": len(armatures),
        "bone_count": bones,
        "actions": actions,
        "clips": {
            "Idle": has_idle,
            "Telegraph": has_telegraph,
            "Stagger": has_stagger,
            "WeakPoint_Expose": has_weak,
        },
        "collision_proxy": {
            "kind": "capsule",
            "radius_m": max(0.35, radius),
            "height_m": max(1.6, height),
            "center_m": [round(center.x, 3), round(center.y, 3), round(center.z, 3)],
            "bounds_min_m": [round(min_v.x, 3), round(min_v.y, 3), round(min_v.z, 3)],
            "bounds_max_m": [round(max_v.x, 3), round(max_v.y, 3), round(max_v.z, 3)],
        },
    }

out_path.write_text(json.dumps(results, indent=2) + "\n")
print(f"Wrote boss collision proxies for {len(results)} bosses -> {out_path}")
