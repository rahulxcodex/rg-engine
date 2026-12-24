"""Blender -b --factory-startup -P scripts/outbreak/models.py (from repository root)."""
import bpy
import bmesh
import math
from mathutils import Vector, Matrix
from random import Random
from pathlib import Path

import sys
production = '--production' in sys.argv
if production:
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import rigs

rng = Random(82)
bpy.ops.wm.read_factory_settings(use_empty=True)
out = Path.cwd() / 'web/outbreak/assets'
materials = {}


def mat(name, color, metal=0, rough=.75):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    node = m.node_tree.nodes['Principled BSDF']
    node.inputs['Base Color'].default_value = [((color >> s & 255)/255)**2.2 for s in (16, 8, 0)] + [1]
    node.inputs['Metallic'].default_value = metal
    node.inputs['Roughness'].default_value = rough
    materials[name] = len(materials)


mat('fatigues', 0x394138)
mat('coat', 0x656140)
mat('boot', 0x272624)
mat('skin', 0x978779)
mat('bruise', 0x653D36)
mat('dark', 0x201919)
mat('teeth', 0xcebf96)
mat('eyes', 0xff9c23)
mat('steel', 0x4c5050, .84, .33)
mat('blued', 0x292e30, .72, .4)
mat('rubber', 0x141818, .08, .62)
mat('finish', 0x786450, .48, .45)
mat('mark', 0xea6122, .4, .33)
mat('silver', 0xa6a9a5, .87, .27)
mat('leather', 0x453527)
mat('canvas', 0x59563e)


def start():
    global bm
    bm = bmesh.new()


# Build a single mesh per articulated part, irrespective of detail count.
def shape(kind, name, center, size, angle=0, bevel=0, segments=12):
    previous = set(bm.verts) if bevel else None
    if kind == 'box':
        verts = bmesh.ops.create_cube(bm, size=1)['verts']
        if bevel:
            bmesh.ops.bevel(bm, geom=list({e for v in verts for e in v.link_edges}),
                            offset=bevel, segments=3, affect='EDGES')
            # Newly beveled faces may reuse indices; select by vertex identity.
            verts = [v for v in bm.verts if v not in previous]
    elif kind == 'tube':
        verts = bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False,
                                      segments=segments, radius1=.5, radius2=.5, depth=1)['verts']
    else:
        verts = bmesh.ops.create_uvsphere(bm, u_segments=segments, v_segments=segments//2,
                                          radius=.5)['verts']
    rot = Matrix.Rotation(angle, 3, 'X')
    for v in verts:
        v.co = rot @ Vector(tuple(v.co[i]*size[i] for i in range(3))) + Vector(center)
        for f in v.link_faces:
            f.material_index = materials[name]
            f.smooth = kind == 'ball' or (kind == 'tube' and len(f.verts) == 4)


def ball(name, center, size, angle=0, seg=12):
    shape('ball', name, center, size, angle, segments=seg)


def box(name, center, size, bevel=.08, angle=0):
    shape('box', name, center, size, angle, bevel)


def tube(name, center, length, width):
    shape('tube', name, center, (width, width, length), math.pi/2, segments=32)


def finish(name):
    mesh = bpy.data.meshes.new(name)
    for m in materials:
        mesh.materials.append(bpy.data.materials[m])
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    mesh.calc_loop_triangles()
    print(name, len(mesh.loop_triangles), 'triangles')


def export(name):
    bpy.ops.export_scene.gltf(filepath=str(out / (name+'.glb')), export_format='GLB',
                              export_yup=True, export_cameras=False)
    bpy.ops.object.select_all(action='SELECT')
    bpy.ops.object.delete()


start()
# Chest, hip, frayed jacket, webbing, neck, skull and sunken facial features.
ball('fatigues',(0,0,.92),(.39,.28,.31))
ball('coat',(0,-.05,1.22),(.48,.31,.65),.23,20)
ball('coat',(0,-.10,1.39),(.57,.33,.31),.23,16)
ball('boot',(0,-.01,1.01),(.42,.31,.09))
box('steel',(0,-.164,1.01),(.084,.022,.052))
box('boot',(0,-.201,1.28),(.024,.022,.47),.02,.22)
for s in (-1,1):
    box('leather',(s*.15,-.187,1.31),(.055,.055,.41),.24,.21)
    box('fatigues',(s*.145,-.187,1.18),(.122,.07,.15))
    box('canvas',(s*.145,-.23,1.21),(.118,.03,.05))
    for j in range(6):
        ball('bruise' if j%2 else 'fatigues',(rng.uniform(-.14,.14),-.222,1.25+j*.035),
             (rng.uniform(.012,.08),.033,.033),.23,8)
ball('skin',(0,-.17,1.54),(.17,.19,.23),.45)
ball('skin',(0,-.209,1.68),(.254,.261,.321),.23,24)
ball('skin',(0,-.244,1.584),(.19,.184,.16),.45,16)
ball('dark',(0,-.335,1.582),(.126,.035,.089),.34)
for j in range(7):
    ball('teeth',((j-3)*.014,-.353,1.607+rng.random()*.006),(.014,.012,.021),0,8)
for s in (-1,1):
    ball('skin',(s*.122,-.19,1.648),(.046,.047,.085))
    ball('bruise',(s*.075,-.303,1.639),(.076,.052,.055))
    ball('dark',(s*.052,-.327,1.686),(.089,.034,.066),.3)
    ball('eyes',(s*.052,-.344,1.687),(.037,.018,.023))
    ball('skin',(s*.047,-.326,1.717),(.113,.044,.035))
for j in range(20):
    a=rng.uniform(-1.1,1.1)
    ball('dark',(.109*math.sin(a),-.183+.052*math.cos(a),1.77+rng.random()*.028),(.047,.122,.093),.5,8)
ball('skin',(0,-.342,1.656),(.046,.05,.085),.2)
finish('torso')
start()
ball('coat',(0,0,-.138),(.163,.18,.415),0,16)
ball('skin',(0,-.055,-.416),(.114,.119,.35),-.42)
ball('bruise',(0,-.093,-.491),(.10,.093,.052),-.42)
ball('skin',(0,-.139,-.609),(.104,.079,.157),-.4)
for i in range(5):
    ball('skin',((i-2)*.023,-.149,-.689+abs(i-2)*.014),(.023,.023,.12),.33,8)
finish('arm')
start()
ball('fatigues',(0,0,-.218),(.21,.233,.54),0,16)
ball('fatigues',(0,.02,-.61),(.17,.17,.439),.09)
box('boot',(0,-.099,-.441),(.139,.069,.161),.27)
ball('boot',(0,.036,-.768),(.177,.174,.225))
box('boot',(0,-.024,-.862),(.184,.319,.13),.28)
box('dark',(0,-.024,-.91),(.189,.311,.04))
finish('leg')
start()
box('steel',(0,-.07,1.315),(.474,.391,.424),.27,.21)
for i in range(4):
    box('boot',(0,-.28+i*.019,1.41-i*.082),(.45,.029,.057),.09,.21)
ball('steel',(0,-.2,1.787),(.32,.33,.182),0,20)
finish('armor')
if production:
    rigs.walker()
    export('walker-v1')
else:
    export('infected')

for w, name in enumerate(['carbine','breacher','sidearm']):
    if production and w:
        break
    start()
    pistol=w==2
    end=[.57,.66,.264][w]
    box('finish', (0,.138,0),(.077,.246,.084),.12)
    box('blued',(0,.137,-.056),(.068,.228,.05))
    box('rubber',(0,.087,-.127),(.054,.078,.151),.18,-.21)
    if not pistol:
        box('rubber',(0,-.057,0),(.061,.184,.059),.23)
        if production:
            finish('Receiver')
            start()
        box('blued',(0,.184,-.148),(.059,.089,.211),.12,.15)
        if production:
            finish('Magazine')
            start()
            box('steel',(.04,.172,.012),(.009,.069,.017))
            finish('Bolt')
            start()
            box('blued',(0,.123,-.097),(.012,.013,.038),.15,.29)
            finish('Trigger')
            start()
        tube('blued',(0,(end+.25)/2,.006),end-.25,.035)
        for i in range(4):
            tube('steel',(0,end-.01-i*.008,.006),.005,.047)
        box('finish',(0,.35,-.002),(.069,.194,.075),.13)
        if w==1:
            tube('blued',(0,.44,-.046),.41,.042)
            tube('rubber',(0,.353,-.044),.174,.078)
        for i in range(13):
            y=.275+i*.013
            for s in (-1,1):
                box('rubber',(s*.034,y,.013),(.003,.008,.019),0)
            if w==1:
                tube('steel',(0,y,-.044),.004,.08)
        # Picatinny rail and hooded reflex sight
        for i in range(32):
            box('blued',(0,.045+i*.011,.047),(.045,.0075,.012),0)
        box('steel',(0,.157,.061),(.059,.078,.017))
        for s in (-1,1):
            box('blued',(s*.027,.147,.087),(.007,.031,.044))
        box('blued',(0,.147,.111),(.057,.031,.008))
        box('blued',(0,end-.075,.041),(.01,.016,.061))
        box('mark',(0,end-.075,.074),(.007,.016,.007))
        tube('steel',(-.033,.141,.068),.052,.022)
    else:
        tube('blued',(0,.259,.009),.027,.025)
        for x in [-.024,.024]:
            box('blued',(x,.043,.049),(.013,.018,.014))
            ball('teeth',(x,.033,.05),(.006,.003,.006))
        box('mark',(0,.246,.05),(.006,.018,.017))
    for s in (-1,1):
        for i in range(9):
            box('blued',(s*.038,.055+i*.007,0),(.003,.003,.056),0,-.16)
        for y in [.035,.151,.242]:
            ball('steel',(s*.039,y,-.023),(.004,.012,.012),0,16)
    box('blued',(0,.012,0),(.064,.021,.069),.18)
    tube('steel',(0,0,0),.009,.037)
    tube('rubber',(0,-.006,0),.005,.023)
    box('mark',(-.022,-.001,.022),(.005,.004,.012))
    finish(name)
    start()
    # Gloves and long combat sleeves.
    for s in [-1,1]:
        y=.076 if s>0 or pistol else .34
        z=-.107 if s>0 or pistol else -.054
        x=s*.044
        ball('leather',(x,y,z),(.099,.148,.113),.21,20)
        for i in range(4):
            ball('rubber',(x*.57,y+.052-i*.023,z-.007),(.10,.034,.062),0,16)
        ball('leather',(x,y+.032,z+.035),(.058,.129,.058),-.34,16)
        a=Vector((x,y-.034,z-.024))
        b=Vector((s*.235 if s>0 else -.32,-.193,-.37))
        for t,r,m in [(0,.129,'rubber'),(.1,.14,'canvas'),(.16,.151,'canvas'),(.23,.144,'canvas'),(.28,.151,'canvas'),(.35,.155,'canvas'),(.5,.181,'canvas'),(.67,.19,'canvas'),(.84,.196,'canvas'),(1,.208,'canvas')]:
            ball(m,a.lerp(b,t),(r,r*1.28,r),.51,16)
    finish('gloves')
    if production:
        rigs.gloves()
        export('ar30-v1')
    else:
        export(name)
