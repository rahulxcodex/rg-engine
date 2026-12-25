"""Blender -b --factory-startup -P scripts/outbreak/models.py (from repository root)."""

import bpy
import bmesh
import math
from mathutils import Vector, Matrix
from random import Random
from pathlib import Path

import sys

production = "--production" in sys.argv
if production:
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import rigs

rng = Random(82)
bpy.ops.wm.read_factory_settings(use_empty=True)
out = Path.cwd() / "web/outbreak/assets"
materials = {}


def mat(name, color, metal=0, rough=0.75):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    node = m.node_tree.nodes["Principled BSDF"]
    node.inputs["Base Color"].default_value = [
        ((color >> s & 255) / 255) ** 2.2 for s in (16, 8, 0)
    ] + [1]
    node.inputs["Metallic"].default_value = metal
    node.inputs["Roughness"].default_value = rough
    materials[name] = len(materials)


mat("fatigues", 0x394138)
mat("coat", 0x656140)
mat("boot", 0x272624)
mat("skin", 0x978779)
mat("bruise", 0x653D36)
mat("dark", 0x201919)
mat("teeth", 0xCEBF96)
mat("eyes", 0xFF9C23)
mat("steel", 0x4C5050, 0.84, 0.33)
mat("blued", 0x292E30, 0.72, 0.4)
mat("rubber", 0x141818, 0.08, 0.62)
mat("finish", 0x786450, 0.48, 0.45)
mat("mark", 0xEA6122, 0.4, 0.33)
mat("silver", 0xA6A9A5, 0.87, 0.27)
mat("leather", 0x453527)
mat("canvas", 0x59563E)


def start():
    global bm
    bm = bmesh.new()


# Build a single mesh per articulated part, irrespective of detail count.
def shape(kind, name, center, size, angle=0, bevel=0, segments=12):
    previous = set(bm.verts) if bevel else None
    if kind == "box":
        verts = bmesh.ops.create_cube(bm, size=1)["verts"]
        if bevel:
            bmesh.ops.bevel(
                bm,
                geom=list({e for v in verts for e in v.link_edges}),
                offset=bevel,
                segments=3,
                affect="EDGES",
            )
            # Newly beveled faces may reuse indices; select by vertex identity.
            verts = [v for v in bm.verts if v not in previous]
    elif kind == "tube":
        verts = bmesh.ops.create_cone(
            bm,
            cap_ends=True,
            cap_tris=False,
            segments=segments,
            radius1=0.5,
            radius2=0.5,
            depth=1,
        )["verts"]
    else:
        verts = bmesh.ops.create_uvsphere(
            bm, u_segments=segments, v_segments=segments // 2, radius=0.5
        )["verts"]
    rot = Matrix.Rotation(angle, 3, "X")
    for v in verts:
        v.co = rot @ Vector(tuple(v.co[i] * size[i] for i in range(3))) + Vector(center)
        for f in v.link_faces:
            f.material_index = materials[name]
            f.smooth = kind == "ball" or (kind == "tube" and len(f.verts) == 4)


def ball(name, center, size, angle=0, seg=12):
    shape("ball", name, center, size, angle, segments=seg)


def box(name, center, size, bevel=0.08, angle=0):
    shape("box", name, center, size, angle, bevel)


def tube(name, center, length, width):
    shape("tube", name, center, (width, width, length), math.pi / 2, segments=32)


def finish(name):
    mesh = bpy.data.meshes.new(name)
    for m in materials:
        mesh.materials.append(bpy.data.materials[m])
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    mesh.calc_loop_triangles()
    print(name, len(mesh.loop_triangles), "triangles")


def export(name):
    bpy.ops.export_scene.gltf(
        filepath=str(out / (name + ".glb")),
        export_format="GLB",
        export_yup=True,
        export_cameras=False,
    )
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.object.delete()


start()
# Chest, hip, frayed jacket, webbing, neck, skull and sunken facial features.
ball("fatigues", (0, 0, 0.92), (0.39, 0.28, 0.31))
ball("coat", (0, -0.05, 1.22), (0.48, 0.31, 0.65), 0.23, 20)
ball("coat", (0, -0.10, 1.39), (0.57, 0.33, 0.31), 0.23, 16)
ball("boot", (0, -0.01, 1.01), (0.42, 0.31, 0.09))
box("steel", (0, -0.164, 1.01), (0.084, 0.022, 0.052))
box("boot", (0, -0.201, 1.28), (0.024, 0.022, 0.47), 0.02, 0.22)
for s in (-1, 1):
    box("leather", (s * 0.15, -0.187, 1.31), (0.055, 0.055, 0.41), 0.24, 0.21)
    box("fatigues", (s * 0.145, -0.187, 1.18), (0.122, 0.07, 0.15))
    box("canvas", (s * 0.145, -0.23, 1.21), (0.118, 0.03, 0.05))
    for j in range(6):
        ball(
            "bruise" if j % 2 else "fatigues",
            (rng.uniform(-0.14, 0.14), -0.222, 1.25 + j * 0.035),
            (rng.uniform(0.012, 0.08), 0.033, 0.033),
            0.23,
            8,
        )
ball("skin", (0, -0.17, 1.54), (0.17, 0.19, 0.23), 0.45)
ball("skin", (0, -0.209, 1.68), (0.254, 0.261, 0.321), 0.23, 24)
ball("skin", (0, -0.244, 1.584), (0.19, 0.184, 0.16), 0.45, 16)
ball("dark", (0, -0.335, 1.582), (0.126, 0.035, 0.089), 0.34)
for j in range(7):
    ball(
        "teeth",
        ((j - 3) * 0.014, -0.353, 1.607 + rng.random() * 0.006),
        (0.014, 0.012, 0.021),
        0,
        8,
    )
for s in (-1, 1):
    ball("skin", (s * 0.122, -0.19, 1.648), (0.046, 0.047, 0.085))
    ball("bruise", (s * 0.075, -0.303, 1.639), (0.076, 0.052, 0.055))
    ball("dark", (s * 0.052, -0.327, 1.686), (0.089, 0.034, 0.066), 0.3)
    ball("eyes", (s * 0.052, -0.344, 1.687), (0.037, 0.018, 0.023))
    ball("skin", (s * 0.047, -0.326, 1.717), (0.113, 0.044, 0.035))
for j in range(20):
    a = rng.uniform(-1.1, 1.1)
    ball(
        "dark",
        (
            0.109 * math.sin(a),
            -0.183 + 0.052 * math.cos(a),
            1.77 + rng.random() * 0.028,
        ),
        (0.047, 0.122, 0.093),
        0.5,
        8,
    )
ball("skin", (0, -0.342, 1.656), (0.046, 0.05, 0.085), 0.2)
finish("torso")
start()
ball("coat", (0, 0, -0.138), (0.163, 0.18, 0.415), 0, 16)
ball("skin", (0, -0.055, -0.416), (0.114, 0.119, 0.35), -0.42)
ball("bruise", (0, -0.093, -0.491), (0.10, 0.093, 0.052), -0.42)
ball("skin", (0, -0.139, -0.609), (0.104, 0.079, 0.157), -0.4)
for i in range(5):
    ball(
        "skin",
        ((i - 2) * 0.023, -0.149, -0.689 + abs(i - 2) * 0.014),
        (0.023, 0.023, 0.12),
        0.33,
        8,
    )
finish("arm")
start()
ball("fatigues", (0, 0, -0.218), (0.21, 0.233, 0.54), 0, 16)
ball("fatigues", (0, 0.02, -0.61), (0.17, 0.17, 0.439), 0.09)
box("boot", (0, -0.099, -0.441), (0.139, 0.069, 0.161), 0.27)
ball("boot", (0, 0.036, -0.768), (0.177, 0.174, 0.225))
box("boot", (0, -0.024, -0.862), (0.184, 0.319, 0.13), 0.28)
box("dark", (0, -0.024, -0.91), (0.189, 0.311, 0.04))
finish("leg")
start()
box("steel", (0, -0.07, 1.315), (0.474, 0.391, 0.424), 0.27, 0.21)
for i in range(4):
    box(
        "boot",
        (0, -0.28 + i * 0.019, 1.41 - i * 0.082),
        (0.45, 0.029, 0.057),
        0.09,
        0.21,
    )
ball("steel", (0, -0.2, 1.787), (0.32, 0.33, 0.182), 0, 20)
finish("armor")
if production:
    rigs.walker()
    export("walker-v1")
else:
    export("infected")

for w, name in enumerate(["carbine", "breacher", "sidearm"]):
    if production and w:
        break
    start()
    pistol = w == 2
    end = [0.57, 0.66, 0.264][w]
    box("finish", (0, 0.138, 0), (0.077, 0.246, 0.084), 0.12)
    box("blued", (0, 0.137, -0.056), (0.068, 0.228, 0.05))
    box("rubber", (0, 0.087, -0.127), (0.054, 0.078, 0.151), 0.18, -0.21)
    if not pistol:
        box("rubber", (0, -0.057, 0), (0.061, 0.184, 0.059), 0.23)
        if production:
            finish("Receiver")
            start()
        box("blued", (0, 0.184, -0.148), (0.059, 0.089, 0.211), 0.12, 0.15)
        if production:
            finish("Magazine")
            start()
            box("steel", (0.04, 0.172, 0.012), (0.009, 0.069, 0.017))
            finish("Bolt")
            start()
            box("blued", (0, 0.123, -0.097), (0.012, 0.013, 0.038), 0.15, 0.29)
            finish("Trigger")
            start()
        tube("blued", (0, (end + 0.25) / 2, 0.006), end - 0.25, 0.035)
        for i in range(4):
            tube("steel", (0, end - 0.01 - i * 0.008, 0.006), 0.005, 0.047)
        box("finish", (0, 0.35, -0.002), (0.069, 0.194, 0.075), 0.13)
        if w == 1:
            tube("blued", (0, 0.44, -0.046), 0.41, 0.042)
            tube("rubber", (0, 0.353, -0.044), 0.174, 0.078)
        for i in range(13):
            y = 0.275 + i * 0.013
            for s in (-1, 1):
                box("rubber", (s * 0.034, y, 0.013), (0.003, 0.008, 0.019), 0)
            if w == 1:
                tube("steel", (0, y, -0.044), 0.004, 0.08)
        # Picatinny rail and hooded reflex sight
        for i in range(32):
            box("blued", (0, 0.045 + i * 0.011, 0.047), (0.045, 0.0075, 0.012), 0)
        box("steel", (0, 0.157, 0.061), (0.059, 0.078, 0.017))
        for s in (-1, 1):
            box("blued", (s * 0.027, 0.147, 0.087), (0.007, 0.031, 0.044))
        box("blued", (0, 0.147, 0.111), (0.057, 0.031, 0.008))
        box("blued", (0, end - 0.075, 0.041), (0.01, 0.016, 0.061))
        box("mark", (0, end - 0.075, 0.074), (0.007, 0.016, 0.007))
        tube("steel", (-0.033, 0.141, 0.068), 0.052, 0.022)
    else:
        tube("blued", (0, 0.259, 0.009), 0.027, 0.025)
        for x in [-0.024, 0.024]:
            box("blued", (x, 0.043, 0.049), (0.013, 0.018, 0.014))
            ball("teeth", (x, 0.033, 0.05), (0.006, 0.003, 0.006))
        box("mark", (0, 0.246, 0.05), (0.006, 0.018, 0.017))
    for s in (-1, 1):
        for i in range(9):
            box(
                "blued",
                (s * 0.038, 0.055 + i * 0.007, 0),
                (0.003, 0.003, 0.056),
                0,
                -0.16,
            )
        for y in [0.035, 0.151, 0.242]:
            ball("steel", (s * 0.039, y, -0.023), (0.004, 0.012, 0.012), 0, 16)
    box("blued", (0, 0.012, 0), (0.064, 0.021, 0.069), 0.18)
    tube("steel", (0, 0, 0), 0.009, 0.037)
    tube("rubber", (0, -0.006, 0), 0.005, 0.023)
    box("mark", (-0.022, -0.001, 0.022), (0.005, 0.004, 0.012))
    finish(name)
    start()
    # Gloves and long combat sleeves.
    for s in [-1, 1]:
        y = 0.076 if s > 0 or pistol else 0.34
        z = -0.107 if s > 0 or pistol else -0.054
        x = s * 0.044
        ball("leather", (x, y, z), (0.099, 0.148, 0.113), 0.21, 20)
        for i in range(4):
            ball(
                "rubber",
                (x * 0.57, y + 0.052 - i * 0.023, z - 0.007),
                (0.10, 0.034, 0.062),
                0,
                16,
            )
        ball("leather", (x, y + 0.032, z + 0.035), (0.058, 0.129, 0.058), -0.34, 16)
        a = Vector((x, y - 0.034, z - 0.024))
        b = Vector((s * 0.235 if s > 0 else -0.32, -0.193, -0.37))
        for t, r, m in [
            (0, 0.129, "rubber"),
            (0.1, 0.14, "canvas"),
            (0.16, 0.151, "canvas"),
            (0.23, 0.144, "canvas"),
            (0.28, 0.151, "canvas"),
            (0.35, 0.155, "canvas"),
            (0.5, 0.181, "canvas"),
            (0.67, 0.19, "canvas"),
            (0.84, 0.196, "canvas"),
            (1, 0.208, "canvas"),
        ]:
            ball(m, a.lerp(b, t), (r, r * 1.28, r), 0.51, 16)
    finish("gloves")
    if production:
        rigs.gloves()
        export("ar30-v1")
    else:
        export(name)
