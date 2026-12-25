"""Run from the repository root with blender -b -P scripts/outbreak/clinic.py."""

from pathlib import Path
import bpy

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.unit_settings.system = "METRIC"
materials = {}


def material(name, color, roughness, metal=0):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    p = m.node_tree.nodes["Principled BSDF"].inputs
    p["Base Color"].default_value = [
        ((color >> s & 255) / 255) ** 2.2 for s in (16, 8, 0)
    ] + [1]
    p["Roughness"].default_value = roughness
    p["Metallic"].default_value = metal
    materials[name] = m


material("enamel", 0x487766, 0.39)
material("trim", 0xE7DECA, 0.72)
material("steel", 0x999A94, 0.27, 0.91)
material("seal", 0xC65F38, 0.53)
material("case", 0x81342B, 0.6)
material("water", 0x565F62, 0.1)


def part(name, xyz, size, mat, radius=0.004):
    bpy.ops.mesh.primitive_cube_add(size=1, location=xyz)
    o = bpy.context.object
    o.name = name
    o.dimensions = size
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    o.data.materials.append(materials[mat])
    bevel = o.modifiers.new("Edge wear", "BEVEL")
    bevel.width = radius
    bevel.segments = 3
    bevel.harden_normals = True


def export(name):
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.export_scene.gltf(
        filepath=str(Path("web/outbreak/assets") / (name + "-v1.glb")),
        export_format="GLB",
        export_apply=True,
        use_selection=True,
    )
    bpy.ops.object.delete()


for side in [-1, 1]:
    x = side * 1.04
    part("Jamb", (x, 0, 1.32), (0.14, 0.44, 2.64), "enamel", 0.012)
    part("Kick plate", (x, 0, 0.17), (0.15, 0.45, 0.34), "steel")
    for z in [0.42, 2.13]:
        part("Hinge", (side * 0.974, 0, z), (0.036, 0.096, 0.15), "steel")
    for y in [-0.24, 0.24]:
        part("Grab rail", (x, y, 1.05), (0.034, 0.035, 0.42), "steel", 0.016)
        for z in [0.85, 1.25]:
            part("Flange", (x, y * 0.92, z), (0.045, 0.07, 0.035), "steel")
part("Lintel", (0, 0, 2.59), (2.2, 0.43, 0.12), "enamel")
part("Threshold", (0, 0, 0.023), (1.94, 0.47, 0.046), "steel")
export("door")
part("Shell", (0, 0, 0.104), (0.39, 0.27, 0.208), "case", 0.028)
part("Lid", (0, 0, 0.202), (0.398, 0.278, 0.066), "trim", 0.014)
part("Seal", (0, 0, 0.17), (0.397, 0.277, 0.012), "seal")
for x in [-0.126, 0.126]:
    part("Clip", (x, -0.142, 0.17), (0.043, 0.016, 0.058), "steel")
for w, h in [(0.106, 0.031), (0.031, 0.106)]:
    part("Badge", (0, -0.136, 0.09), (w, 0.006, h), "trim")
    part("Top", (0, 0, 0.236), (w, h, 0.005), "case")
part("Grip", (0, 0.1, 0.259), (0.16, 0.025, 0.022), "enamel")
for x in [-0.07, 0.07]:
    part("Grip mount", (x, 0.1, 0.246), (0.02, 0.02, 0.036), "enamel")
export("medkit")
bpy.ops.mesh.primitive_uv_sphere_add(segments=32, ring_count=8, location=(0, 0, 0))
o = bpy.context.object
o.name = "Puddle"
o.scale = (1.6, 0.85, 0.003)
o.data.materials.append(materials["water"])
export("rain")

# Waist-height and ground-level props. The origins sit on the supporting plane.
material("olive", 0x575E42, 0.92)
material("webbing", 0x34382A, 0.84)
material("piping", 0x989068, 0.93)
material("carton", 0x96734F, 0.9)
material("can", 0x4A5655, 0.48)
part("Canvas", (0, 0, 0.252), (0.39, 0.24, 0.504), "olive", 0.065)
part("Lower pocket", (0, -0.133, 0.133), (0.323, 0.117, 0.234), "olive", 0.04)
part("Flap", (0, -0.138, 0.216), (0.337, 0.127, 0.081), "webbing", 0.025)
part("Zipper", (0, -0.194, 0.216), (0.282, 0.018, 0.012), "piping")
part("Pull tab", (0.12, -0.208, 0.196), (0.012, 0.012, 0.044), "steel")
part("Upper pocket", (0, -0.127, 0.363), (0.32, 0.072, 0.146), "olive", 0.025)
for x in [-0.108, 0.108]:
    part("Strap", (x, -0.157, 0.36), (0.04, 0.024, 0.25), "webbing")
    part("Buckle", (x, -0.178, 0.31), (0.051, 0.021, 0.048), "steel", 0.007)
    part("Buckle insert", (x, -0.19, 0.31), (0.032, 0.009, 0.027), "webbing")
    part("Padded back", (x, 0.118, 0.263), (0.072, 0.076, 0.434), "webbing", 0.033)
    for i in range(7):
        part(
            "Stitch",
            (x + 0.012, -0.17, 0.35 + i * 0.014),
            (0.002, 0.002, 0.008),
            "piping",
            0,
        )
for x in [-0.19, 0.19]:
    part("Side pocket", (x, 0, 0.161), (0.08, 0.208, 0.26), "olive", 0.036)
    part("Side band", (x, 0, 0.23), (0.09, 0.216, 0.034), "webbing", 0.012)
for x in [-0.062, 0.062]:
    part("Loop", (x, 0, 0.526), (0.021, 0.032, 0.069), "webbing")
part("Handle", (0, 0, 0.557), (0.14, 0.032, 0.021), "webbing")
part("Patch", (0, -0.17, 0.392), (0.12, 0.01, 0.046), "piping")
export("pack")
part("Ammo carton", (0, 0, 0.085), (0.34, 0.21, 0.17), "carton", 0.006)
part("Folded lid", (0, 0, 0.158), (0.345, 0.218, 0.046), "piping")
part("Label", (0, -0.108, 0.079), (0.181, 0.009, 0.082), "trim")
for i in range(6):
    part(
        "Code", (-0.073 + i * 0.012, -0.114, 0.079), (0.004, 0.004, 0.066), "webbing", 0
    )
for x in [-0.13, 0.13]:
    part("Tape", (x, 0, 0.092), (0.021, 0.222, 0.184), "webbing")
export("ammo")
for z, r, h, m in [
    (0, 0.064, 0.19, "can"),
    (-0.091, 0.066, 0.009, "steel"),
    (0.091, 0.066, 0.01, "steel"),
    (0, 0.065, 0.062, "trim"),
    (0.108, 0.031, 0.04, "webbing"),
]:
    bpy.ops.mesh.primitive_cylinder_add(
        vertices=24, radius=r, depth=h, location=(0, 0, z)
    )
    bpy.context.object.data.materials.append(materials[m])
part("Lever", (0.036, 0, 0.137), (0.097, 0.03, 0.012), "steel")
part("Spoon", (0.079, 0, 0.072), (0.012, 0.03, 0.134), "steel")
bpy.ops.mesh.primitive_torus_add(
    major_segments=20,
    minor_segments=6,
    major_radius=0.029,
    minor_radius=0.003,
    location=(-0.04, 0, 0.124),
    rotation=(1.570796, 0, 0),
)
bpy.context.object.data.materials.append(materials["steel"])
export("smoke")
