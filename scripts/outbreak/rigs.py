"""Weighted animation controls used by the versioned Blender exports."""

import bpy
from mathutils import Vector


def rig(name, meshes, bones):
    arm = bpy.data.armatures.new(name)
    obj = bpy.data.objects.new(name, arm)
    bpy.context.collection.objects.link(obj)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.mode_set(mode="EDIT")
    for key, (head, parent) in bones.items():
        b = arm.edit_bones.new(key)
        b.head, b.tail = head, Vector(head) + Vector((0, 0, 0.04))
        if parent:
            b.parent = arm.edit_bones[parent]
    bpy.ops.object.mode_set(mode="OBJECT")
    for mesh, weights in meshes:
        groups = {k: mesh.vertex_groups.new(name=k) for k in bones}
        for v in mesh.data.vertices:
            for key, weight in weights(mesh.matrix_world @ v.co):
                if weight > 0:
                    groups[key].add([v.index], weight, "REPLACE")
        mesh.modifiers.new("Deform", "ARMATURE").object = obj
        mesh.parent = obj
    return obj


def gloves():
    bones = {}
    for s, side in [(-1, "Support"), (1, "Grip")]:
        y = 0.34 if s < 0 else 0.076
        z = -0.054 if s < 0 else -0.107
        bones[side + "Sleeve"] = ((s * 0.24, -0.18, -0.37), None)
        bones[side] = ((s * 0.044, y - 0.035, z), side + "Sleeve")
        for i in range(4):
            bones[side + str(i)] = ((s * 0.044, y + 0.052 - i * 0.023, z), side)

    def weights(p):
        side = "Support" if p.y > 0.16 or p.x < -0.03 else "Grip"
        y = 0.34 if side == "Support" else 0.076
        k = max(0, min(1, (p.y - y + 0.24) / 0.18))
        finger = max(0, min(3, round((y + 0.052 - p.y) / 0.023)))
        curled = 0.65 if p.y > y - 0.028 and abs(p.x) < 0.038 else 0
        return [
            (side + "Sleeve", 1 - k),
            (side, k - curled),
            (side + str(finger), curled),
        ]

    rig("Arms", [(bpy.data.objects["gloves"], weights)], bones)
    for name, pos in [
        ("Muzzle", (0, 0.57, 0.006)),
        ("MagazineSocket", (0, 0.184, -0.08)),
        ("GripSocket", (0, 0.076, -0.107)),
        ("SupportSocket", (0, 0.34, -0.054)),
    ]:
        o = bpy.data.objects.new(name, None)
        bpy.context.collection.objects.link(o)
        o.location = pos


def walker():
    bones = {
        "Hips": ((0, 0, 0.94), None),
        "Chest": ((0, 0, 1.05), "Hips"),
        "Head": ((0, -0.16, 1.54), "Chest"),
        "Jaw": ((0, -0.23, 1.64), "Head"),
    }

    def torso(p):
        if p.z > 1.54:
            return [("Jaw" if p.z < 1.623 and p.y < -0.26 else "Head", 1)]
        k = max(0, min(1, (p.z - 0.95) / 0.2))
        return [("Chest", k), ("Hips", 1 - k)]

    meshes = [(bpy.data.objects["torso"], torso)]
    for part, joint, x, y, z, length, parent in [
        ("leg", "Knee", 0.105, 0, 0.94, 0.44, "Hips"),
        ("arm", "Elbow", 0.25, -0.11, 1.4, 0.34, "Chest"),
    ]:
        original = bpy.data.objects[part]
        for s, side in [(-1, "Left"), (1, "Right")]:
            obj = original.copy()
            obj.data = original.data.copy()
            bpy.context.collection.objects.link(obj)
            obj.location = (s * x, y, z)
            key = side + part
            bones[key] = ((s * x, y, z), parent)
            bones[side + joint] = ((s * x, y, z - length), key)

            def weights(p, a=key, b=side + joint, h=z - length):
                k = max(0, min(1, (h + 0.08 - p.z) / 0.16))
                return [(a, 1 - k), (b, k)]

            meshes.append((obj, weights))
        bpy.data.objects.remove(original, do_unlink=True)
    bpy.data.objects.remove(bpy.data.objects["armor"], do_unlink=True)
    bpy.context.view_layer.update()
    rig("Walker", meshes, bones)
