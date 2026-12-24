"""Run from the repository root with blender -b -P scripts/outbreak/clinic.py."""
from pathlib import Path
import bpy

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.unit_settings.system = 'METRIC'
materials = {}


def material(name, color, roughness, metal=0):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    p = m.node_tree.nodes['Principled BSDF'].inputs
    p['Base Color'].default_value = [((color >> s & 255)/255)**2.2 for s in (16, 8, 0)] + [1]
    p['Roughness'].default_value = roughness
    p['Metallic'].default_value = metal
    materials[name] = m


material('enamel', 0x487766, .39)
material('trim', 0xe7deca, .72)
material('steel', 0x999a94, .27, .91)
material('seal', 0xc65f38, .53)
material('case', 0x81342b, .6)
material('water', 0x565f62, .1)


def part(name, xyz, size, mat, radius=.004):
    bpy.ops.mesh.primitive_cube_add(size=1, location=xyz)
    o = bpy.context.object
    o.name = name
    o.dimensions = size
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    o.data.materials.append(materials[mat])
    bevel = o.modifiers.new('Edge wear', 'BEVEL')
    bevel.width = radius
    bevel.segments = 3
    bevel.harden_normals = True


def export(name):
    bpy.ops.object.select_all(action='SELECT')
    bpy.ops.export_scene.gltf(filepath=str(Path('web/outbreak/assets') / (name+'-v1.glb')),
                              export_format='GLB', export_apply=True, use_selection=True)
    bpy.ops.object.delete()


for side in [-1, 1]:
    x = side*1.04
    part('Jamb', (x,0,1.32), (.14,.44,2.64), 'enamel', .012)
    part('Kick plate', (x,0,.17), (.15,.45,.34), 'steel')
    for z in [.42, 2.13]:
        part('Hinge', (side*.974,0,z), (.036,.096,.15), 'steel')
    for y in [-.24,.24]:
        part('Grab rail', (x,y,1.05), (.034,.035,.42), 'steel', .016)
        for z in [.85,1.25]:
            part('Flange', (x,y*.92,z), (.045,.07,.035), 'steel')
part('Lintel',(0,0,2.59),(2.2,.43,.12),'enamel')
part('Threshold',(0,0,.023),(1.94,.47,.046),'steel')
export('door')
part('Shell',(0,0,.104),(.39,.27,.208),'case',.028)
part('Lid',(0,0,.202),(.398,.278,.066),'trim',.014)
part('Seal',(0,0,.17),(.397,.277,.012),'seal')
for x in [-.126,.126]:
    part('Clip',(x,-.142,.17),(.043,.016,.058),'steel')
for w,h in [(.106,.031),(.031,.106)]:
    part('Badge',(0,-.136,.09),(w,.006,h),'trim')
    part('Top',(0,0,.236),(w,h,.005),'case')
part('Grip',(0,.1,.259),(.16,.025,.022),'enamel')
for x in [-.07,.07]:
    part('Grip mount',(x,.1,.246),(.02,.02,.036),'enamel')
export('medkit')
bpy.ops.mesh.primitive_uv_sphere_add(segments=32,ring_count=8,location=(0,0,0))
o = bpy.context.object
o.name = 'Puddle'
o.scale = (1.6,.85,.003)
o.data.materials.append(materials['water'])
export('rain')
