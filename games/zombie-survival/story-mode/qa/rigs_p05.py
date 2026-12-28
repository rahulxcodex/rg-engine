"""Run with blender -b --factory-startup --python-exit-code 1 -P qa/rigs_p05.py."""
from pathlib import Path
import bpy
from mathutils import Vector

assets = Path('../../../blender/exports')
files = sorted(assets.glob('p5_inf[0-9][0-9]_*.glb'))
assert len(files) == 10
for path in files:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(path.resolve()))
    rig, = [o for o in bpy.data.objects if o.type == 'ARMATURE']
    rig.location.x = rig.location.y = 0
    assert len(rig.data.bones) >= 40
    assert all(any(clip in a.name for a in bpy.data.actions) for clip in ('Walk','Idle','Attack','Death'))
    meshes = [o for o in bpy.data.objects if o.type == 'MESH' and o.parent is not None]
    assert meshes and all(o.material_slots and all(s.material for s in o.material_slots) for o in meshes)
    scene = bpy.context.scene
    scene.render.engine = 'BLENDER_WORKBENCH'
    scene.display.shading.color_type = 'TEXTURE'
    scene.render.resolution_x = scene.render.resolution_y = 256
    bpy.ops.object.camera_add()
    camera = scene.camera = bpy.context.object
    camera.data.lens = 18
    for distance in (1,10,30):
        camera.location = (0,-distance,.95)
        camera.rotation_euler = (Vector((0,0,.95))-camera.location).to_track_quat('-Z','Y').to_euler()
        scene.render.filepath = f'/tmp/{path.stem}-{distance}.png'
        bpy.ops.render.render(write_still=True)
    print('P05',path.name,len(rig.data.bones),len(meshes))
