"""Blender 4.0.2 visual inspection & technical audit for Phase 8 and Phase 9 GLBs.

Imports each Phase 8/9 boss, story prop, arena rig, equipment item, and landmark GLB,
records bounds/grounding/tris/materials/armatures/actions, and renders clean
3/4 inspection images for visual review.
"""
import json
import sys
from pathlib import Path
import bpy
from mathutils import Vector

REPO = Path(__file__).resolve().parents[4]
OUT_DIR = Path(sys.argv[sys.argv.index("--") + 1]) if "--" in sys.argv else REPO / "games/zombie-survival/story-mode/audits/renders_phase89"
OUT_DIR.mkdir(parents=True, exist_ok=True)

ASSETS = [
    # Boss & arena (Phase 8)
    ("B07_Coupled", "blender/exports/p5_boss_b07_coupled.glb"),
    ("PROP_K_B07_TestWagon", "blender/exports/phase15_ijkl_assets/district_k/PROP_K_B07_Test_Wagon_Rig.glb"),
    # Fragments (Phase 8 & 9)
    ("PROP_G_R08_Insulator", "blender/exports/phase14_fgh_assets/district_g/PROP_G_R08_Insulator_Housing.glb"),
    ("PROP_B_R09_DeadSnag", "blender/exports/phase12_ab_assets/district_b/PROP_B_DeadSnag_R09_Bark.glb"),
    # Key story props & equipment
    ("PROP_K_K3_StampCarousel", "blender/exports/phase15_ijkl_assets/district_k/PROP_K_K3_Stamp_Carousel_Spur.glb"),
    ("PROP_K_K4_ShortLine", "blender/exports/phase15_ijkl_assets/district_k/PROP_K_K4_ShortLine_Board.glb"),
    ("PROP_K_WashoutBridge", "blender/exports/phase15_ijkl_assets/district_k/PROP_K_Washout_Bridge_Vista.glb"),
    ("IC33_HoodedLamp", "blender/exports/phase15_ijkl_assets/equipment/IC33_Hooded_Lamp.glb"),
    # Phase 8 key landmarks
    ("BLDG_G4_RelayTenement", "blender/exports/phase14_fgh_assets/district_g/BLDG_G4_Relay_tenement.glb"),
    ("BLDG_G3_BalconyFlats", "blender/exports/phase14_fgh_assets/district_g/BLDG_G3_Balcony_flats.glb"),
    ("BLDG_G1_ExchangeLift", "blender/exports/phase14_fgh_assets/district_g/BLDG_G1_Exchange_lift.glb"),
    ("BLDG_F3_PublicBaths", "blender/exports/phase14_fgh_assets/district_f/BLDG_F3_Public_baths.glb"),
    ("BLDG_J4_TransformerRow", "blender/exports/phase15_ijkl_assets/district_j/BLDG_J4_Transformer_row.glb"),
    ("BLDG_K3_BaggageRoom", "blender/exports/phase15_ijkl_assets/district_k/BLDG_K3_Baggage_room.glb"),
    ("BLDG_K1_TicketOffice", "blender/exports/phase15_ijkl_assets/district_k/BLDG_K1_Ticket_office.glb"),
    ("BLDG_K4_DispatchPerch", "blender/exports/phase15_ijkl_assets/district_k/BLDG_K4_Dispatch_perch.glb"),
    # Phase 9 key landmarks
    ("BLDG_J2_TinAlley", "blender/exports/phase15_ijkl_assets/district_j/BLDG_J2_Tin_alley.glb"),
    ("BLDG_I2_Sector07Pad", "blender/exports/phase15_ijkl_assets/district_i/BLDG_I2_Sector_07_pad.glb"),
    ("BLDG_E1_SpoilCamp", "blender/exports/phase13_cde_assets/district_e/BLDG_E1_Spoil_camp.glb"),
    ("BLDG_A3_RidgeShelter", "blender/exports/phase12_ab_assets/district_a/BLDG_A3_Ridge_shelter.glb"),
    ("BLDG_A4_ListeningPost", "blender/exports/phase12_ab_assets/district_a/BLDG_A4_Listening_post.glb"),
    ("BLDG_B2_Lookout", "blender/exports/phase12_ab_assets/district_b/BLDG_B2_Lookout_AAA.glb"),
    ("BLDG_B4_Firebreak", "blender/exports/phase12_ab_assets/district_b/BLDG_B4_Firebreak.glb"),
    ("BLDG_C1_ResortGate", "blender/exports/phase13_cde_assets/district_c/BLDG_C1_Resort_gate.glb"),
    ("BLDG_C3_DrownedHotel", "blender/exports/phase13_cde_assets/district_c/BLDG_C3_Drowned_hotel.glb"),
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
        return {"label": label, "path": rel_path, "status": "MISSING_OR_POINTER", "bytes": full.stat().st_size if full.exists() else 0}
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
    radius = max(size.length * 0.5, 0.5)

    cam_data = bpy.data.cameras.new("Cam")
    cam_data.lens = 42
    cam_data.clip_start = 0.05
    cam_data.clip_end = max(500.0, radius * 20.0)
    cam = bpy.data.objects.new("Cam", cam_data)
    scene.collection.objects.link(cam)
    scene.camera = cam

    bpy.ops.mesh.primitive_plane_add(size=max(radius * 3.0, 4.0), location=(center.x, center.y, 0.0))
    ground = bpy.context.active_object
    gmat = bpy.data.materials.new("GroundGrid")
    gmat.diffuse_color = (0.34, 0.36, 0.39, 1.0)
    ground.data.materials.append(gmat)

    dist = radius * 2.55
    eye = center + Vector((dist * 0.78, -dist * 0.82, max(dist * 0.42, size.z * 0.55)))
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
        "action_names": actions[:8],
        "bbox_min": [round(mn.x, 3), round(mn.y, 3), round(mn.z, 3)],
        "bbox_max": [round(mx.x, 3), round(mx.y, 3), round(mx.z, 3)],
        "dimensions_m": [round(size.x, 3), round(size.y, 3), round(size.z, 3)],
        "grounding_z_m": round(mn.z, 4),
        "render": str(out_png),
    }

report = []
for label, rel in ASSETS:
    print(f"[inspect] {label} -> {rel}", flush=True)
    report.append(inspect_one(label, rel))

(OUT_DIR / "report.json").write_text(json.dumps(report, indent=2))
print(f"[done] Inspected {len(report)} assets -> {OUT_DIR / 'report.json'}", flush=True)
