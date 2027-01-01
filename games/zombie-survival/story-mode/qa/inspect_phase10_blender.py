"""Blender 4.0.2 visual inspection & technical audit for Phase 10 (M37-M40, B08 The Choir).

Imports each Phase 10 boss, story prop, arena rig, and landmark GLB,
records bounds/grounding/tris/materials/armatures/actions, and renders clean
3/4 inspection images for visual review.
"""
import json
import sys
from pathlib import Path
import bpy
from mathutils import Vector

REPO = Path(__file__).resolve().parents[4]
OUT_DIR = (
    Path(sys.argv[sys.argv.index("--") + 1])
    if "--" in sys.argv
    else REPO / "games/zombie-survival/story-mode/audits/renders_phase10"
)
OUT_DIR.mkdir(parents=True, exist_ok=True)

ASSETS = [
    # Boss & arena (Phase 10)
    ("B08_Choir", "blender/exports/p5_boss_b08_choir.glb"),
    ("PROP_D_B08_ChoirGantry", "blender/exports/phase13_cde_assets/district_d/PROP_D_B08_Choir_Gantry_Rig.glb"),
    # Key Phase 10 landmarks (C4, D1, D2, D3, D4, K2, I1)
    ("BLDG_C4_CableLanding", "blender/exports/phase13_cde_assets/district_c/BLDG_C4_Cable_landing.glb"),
    ("BLDG_D1_CrestHouse", "blender/exports/phase13_cde_assets/district_d/BLDG_D1_Crest_house.glb"),
    ("BLDG_D2_CounterweightHall", "blender/exports/phase13_cde_assets/district_d/BLDG_D2_Counterweight_hall.glb"),
    ("BLDG_D3_PenstockStairs", "blender/exports/phase13_cde_assets/district_d/BLDG_D3_Penstock_stairs.glb"),
    ("BLDG_D4_MasterRelayInterior", "blender/exports/phase13_cde_assets/district_d/BLDG_D4_Master_relay_Interior.glb"),
    ("BLDG_D5_GaugeShed", "blender/exports/phase13_cde_assets/district_d/BLDG_D5_Gauge_shed.glb"),
    ("BLDG_D_ArrivalHut8Lamps", "blender/exports/phase13_cde_assets/district_d/BLDG_D_Arrival_Hut_8Lamps.glb"),
    ("BLDG_K2_CoachShed", "blender/exports/phase15_ijkl_assets/district_k/BLDG_K2_Coach_shed.glb"),
    # Key Phase 10 story props & PA system
    ("PROP_C_S22_NoBallast", "blender/exports/phase13_cde_assets/district_c/PROP_C_S22_No_Ballast.glb"),
    ("PROP_D_S23_RedStripe", "blender/exports/phase13_cde_assets/district_d/PROP_D_S23_Red_Stripe.glb"),
    ("PROP_D_S24_SpareVoice", "blender/exports/phase13_cde_assets/district_d/PROP_D_S24_Spare_Voice.glb"),
    ("HOME_D04_ValveWheelTable", "blender/exports/phase13_cde_assets/homes/HOME_D04_Valve_Wheel_Table.glb"),
    ("P10_PA_System", "blender/exports/phase10_props_icons/P10_PA_System.glb"),
    ("P10_PA_HornMast", "blender/exports/phase12_ab_assets/shared_valley/P10_PA_Outdoor_Horn_Mast_Plinth.glb"),
    ("C4_SuspendedBasket", "blender/exports/phase03/C4_Suspended_Basket.glb"),
    ("ART09_I1_Clinic", "blender/exports/phase07_buildings/ART09_I1_WestRoad_Clinic.glb"),
]


def reset_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_WORKBENCH"
    scene.display.shading.light = "STUDIO"
    scene.display.shading.color_type = "TEXTURE"
    scene.display.shading.show_shadows = True
    scene.display.shading.show_cavity = True
    scene.render.resolution_x = 640
    scene.render.resolution_y = 480
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.view_settings.view_transform = "Standard"
    world = bpy.data.worlds.new("AuditWorld")
    world.color = (0.18, 0.21, 0.25)
    scene.world = world
    return scene


def world_bbox(meshes):
    depsgraph = bpy.context.evaluated_depsgraph_get()
    pts = []
    for obj in meshes:
        ev = obj.evaluated_get(depsgraph)
        for corner in ev.bound_box:
            pts.append(ev.matrix_world @ Vector(corner))
    if not pts:
        return Vector((0, 0, 0)), Vector((0, 0, 0))
    mn = Vector((min(p.x for p in pts), min(p.y for p in pts), min(p.z for p in pts)))
    mx = Vector((max(p.x for p in pts), max(p.y for p in pts), max(p.z for p in pts)))
    return mn, mx


def aim_camera(cam, eye, target):
    cam.location = eye
    direction = target - eye
    cam.rotation_euler = direction.to_track_quat("-Z", "Y").to_euler()


def inspect_one(label, rel_path):
    full = REPO / rel_path
    if not full.exists() or full.stat().st_size < 1024:
        return {
            "label": label,
            "path": rel_path,
            "status": "MISSING_OR_POINTER",
            "bytes": full.stat().st_size if full.exists() else 0,
        }
    scene = reset_scene()
    bpy.ops.import_scene.gltf(filepath=str(full))
    meshes = [o for o in scene.objects if o.type == "MESH"]
    armatures = [o for o in scene.objects if o.type == "ARMATURE"]
    tris = sum(sum(max(0, len(p.vertices) - 2) for p in o.data.polygons) for o in meshes)
    mats = {slot.material.name for o in meshes for slot in o.material_slots if slot.material}
    imgs = [img.name for img in bpy.data.images if img.size[0] > 0]
    bones = sum(len(a.data.bones) for a in armatures)
    actions = [act.name for act in bpy.data.actions]
    mn, mx = world_bbox(meshes)
    size = mx - mn
    center = (mn + mx) * 0.5
    radius = max(size.x, size.y, size.z, 0.5) * 0.5

    cam_data = bpy.data.cameras.new("AuditCam")
    cam_data.clip_start = 0.05
    cam_data.clip_end = max(500.0, radius * 20.0)
    cam = bpy.data.objects.new("AuditCam", cam_data)
    scene.collection.objects.link(cam)
    scene.camera = cam

    dist = max(radius * 2.75, 1.4)
    eye = center + Vector((dist * 0.78, -dist * 0.85, dist * 0.52))
    aim_camera(cam, eye, center)

    out_png = OUT_DIR / f"{label}.png"
    scene.render.filepath = str(out_png)
    bpy.ops.render.render(write_still=True)

    return {
        "label": label,
        "path": rel_path,
        "status": "OK",
        "bytes": full.stat().st_size,
        "meshes": len(meshes),
        "tris": tris,
        "materials": len(mats),
        "textures": len(imgs),
        "armatures": len(armatures),
        "bones": bones,
        "actions": len(actions),
        "bbox_min": [round(mn.x, 3), round(mn.y, 3), round(mn.z, 3)],
        "bbox_max": [round(mx.x, 3), round(mx.y, 3), round(mx.z, 3)],
        "size": [round(size.x, 3), round(size.y, 3), round(size.z, 3)],
        "render": str(out_png.relative_to(REPO)),
    }


def main():
    results = []
    for label, rel in ASSETS:
        print(f"=== Inspecting {label} ===")
        info = inspect_one(label, rel)
        results.append(info)
        print(json.dumps(info))
    report_path = OUT_DIR / "audit_metrics.json"
    report_path.write_text(json.dumps(results, indent=2))
    print(f"Wrote {report_path}")


if __name__ == "__main__":
    main()
