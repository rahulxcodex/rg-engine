"""Run with Blender from the free-roam directory."""
import json, math, sys
from pathlib import Path
from array import array
sys.dont_write_bytecode = True
sys.path.insert(0,str(Path.cwd().parents[2]))
from blender.scripts.phase11_map import build_karst_valley_map as b

world=b.LAYOUT
objects=[]
def add(role,name,path,x,z,angle=0):
    objects.append(dict(role=role,name=name,file=Path(path).name,x=x,z=z,angle=angle))
for key in ['anchors','homes','extra_structures','vehicles']:
    for a in world[key]:
        add(key,a['id'],a['glb_rel_path'],a['east_m'],a['north_m'],a.get('rot_rad',0))
for role,rows in [('npc',b.CAST_NPCS),('boss',b.BOSSES),('prop',b.EXTRA_PROPS)]:
    for row in rows:
        add(role,*row)
for name,x,z in b.PA_MASTS:
    add('prop',name,'P10_PA_Outdoor_Horn_Mast_Plinth.glb',x,z)
for animal, pos in [
    ('RescueDog_E1', b.FEATURES['e1_dog_pos']),
    ('ValleyDeer_B04', b.FEATURES['deer_pair'][0]),
    ('ValleyDeer_B04_Hind', b.FEATURES['deer_pair'][1]),
    ('RiverTrout', (4565,4795)),
    ('RiverEel_L4', b.FEATURES['l4_eel_pos']),
    *(('CarrionCrow', b.FEATURES[k+'_crow_pos']) for k in ('f4','h1','k2')),
]:
    add('wildlife', animal, f'ANIM_{animal}.glb', *pos)
for i,e in enumerate(world['encounters']):
    x,z,*_=b.ANCHORS[e['site']]
    j=0
    for unit,count in e['units']:
        for _ in range(count):
            a=i*1.17+j*1.41
            r=14+j%4*5.5
            add('infected',unit,b.INF_GLBS[unit],x+r*math.cos(a),z+r*math.sin(a),a)
            j+=1
out=Path('app')
out.mkdir(exist_ok=True)
extra_assets=[
    dict(role='civil', name='STRUCT_D3_P9_Spillway', file='P9_Water_Systems.glb', x=6860.0, z=5020.0, angle=0.0),
]
(out/'world.json').write_text(json.dumps(dict(
    objects=objects,
    sites=world['anchors'],
    routes=world['routes'],
    districts=world['districts'],
    features=world.get('features', {}),
    separated_crossings=world.get('separated_crossings', []),
    extra_assets=extra_assets,
)))
with (out/'height.bin').open('wb') as f:
    for z in range(0,6001,10):
        array('f',(b.sample_elevation(x,z) for x in range(0,8001,10))).tofile(f)
