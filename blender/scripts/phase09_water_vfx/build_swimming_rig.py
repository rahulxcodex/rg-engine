"""Phase 9: Build Rigged Swimmer & 8 Swimming Animation Clips.

Clips authored cleanly on a 22-bone armature:
- Enter
- Tread
- Freestyle
- Breaststroke
- Dive
- Surface
- ClimbOut
- Wading

Exports:
- blender/masters/phase09_water_vfx/P9_Swimming_Rig.blend
- blender/exports/phase09_water_vfx/P9_Swimming_Rig.glb
- blender/renders/phase09/swimming_rig/*.png & swimming_loop.mp4
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Euler, Vector
from PIL import Image, ImageDraw

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT))

from blender.pipeline.p910_core import (
    EXPORTS_P9,
    MASTERS_P9,
    MANIFESTS_DIR,
    RENDERS_P9,
    bm_add_box,
    bm_add_cyl,
    bm_add_sphere,
    clear_scene,
    configure_cycles,
    ensure_node_tree,
    export_glb,
    finalize_mesh,
    get_col,
    link_obj,
    make_camera,
    make_cc0_pbr_mat,
    make_pbr_solid,
    render_frames_to_mp4,
    render_png,
    set_smooth,
    setup_hdri_look,
)
from blender.pipeline.p910_validators import validate_export, validate_mesh, validate_rig, validate_textures

OUT_DIR = RENDERS_P9 / "swimming_rig"
OUT_DIR.mkdir(parents=True, exist_ok=True)


def make_swimmer_mesh_and_rig(col: bpy.types.Collection) -> tuple[bpy.types.Object, bpy.types.Object]:
    mats = [
        make_pbr_solid("Mat_Swimmer_Neoprene", (0.09, 0.11, 0.13), roughness=0.48, bump_scale=120.0, bump_strength=0.06),
        make_pbr_solid("Mat_Swimmer_RescueOrange", (0.88, 0.30, 0.05), roughness=0.42, bump_scale=90.0, bump_strength=0.05),
        make_pbr_solid("Mat_Swimmer_Skin", (0.62, 0.44, 0.34), roughness=0.46, coat_weight=0.35, coat_rough=0.14),
        make_pbr_solid("Mat_Swimmer_GoggleLens", (0.10, 0.45, 0.62), roughness=0.05, metallic=0.25, coat_weight=1.0),
        make_pbr_solid("Mat_Swimmer_Strap", (0.18, 0.20, 0.22), roughness=0.62),
    ]

    # Create articulated armature first
    arm_data = bpy.data.armatures.new("P9_Swimmer_Armature")
    arm_obj = bpy.data.objects.new("P9_Swimmer_Armature", arm_data)
    link_obj(arm_obj, col)
    bpy.context.view_layer.objects.active = arm_obj
    bpy.ops.object.mode_set(mode="EDIT")
    eb = arm_data.edit_bones

    def add_bone(name, head, tail, parent=None, connect=False):
        b = eb.new(name)
        b.head = Vector(head)
        b.tail = Vector(tail)
        if parent is not None:
            b.parent = eb[parent]
            b.use_connect = connect
        return b

    add_bone("Root", (0, 0, 0), (0, 0, 0.2))
    add_bone("Pelvis", (0, 0, 0.94), (0, 0, 1.06), "Root")
    add_bone("Spine", (0, 0, 1.06), (0, 0, 1.26), "Pelvis", True)
    add_bone("Chest", (0, 0, 1.26), (0, 0, 1.46), "Spine", True)
    add_bone("Neck", (0, 0, 1.46), (0, 0, 1.56), "Chest", True)
    add_bone("Head", (0, 0, 1.56), (0, 0, 1.77), "Neck", True)

    for side, sx in (("L", 1.0), ("R", -1.0)):
        add_bone(f"Shoulder_{side}", (sx * 0.08, 0, 1.42), (sx * 0.21, 0, 1.41), "Chest")
        add_bone(f"UpperArm_{side}", (sx * 0.21, 0, 1.41), (sx * 0.23, 0, 1.12), f"Shoulder_{side}", True)
        add_bone(f"Forearm_{side}", (sx * 0.23, 0, 1.12), (sx * 0.24, 0, 0.85), f"UpperArm_{side}", True)
        add_bone(f"Hand_{side}", (sx * 0.24, 0, 0.85), (sx * 0.24, 0, 0.72), f"Forearm_{side}", True)

        add_bone(f"Thigh_{side}", (sx * 0.105, 0, 0.93), (sx * 0.11, 0, 0.50), "Pelvis")
        add_bone(f"Shin_{side}", (sx * 0.11, 0, 0.50), (sx * 0.11, 0, 0.08), f"Thigh_{side}", True)
        add_bone(f"Foot_{side}", (sx * 0.11, 0, 0.08), (sx * 0.11, -0.18, 0.03), f"Shin_{side}", True)

    bpy.ops.object.mode_set(mode="OBJECT")

    # Build anatomical multi-part swimmer geometry bound cleanly to named bone vertex groups
    bm = bmesh.new()
    vgroup_map: list[tuple[bmesh.types.BMVert, str]] = []

    def tag(faces, gname):
        seen = set()
        for f in faces:
            for v in f.verts:
                if v not in seen:
                    seen.add(v)
                    vgroup_map.append((v, gname))

    # Pelvis & torso (neoprene wetsuit + rescue orange side panels/stripes)
    tag(bm_add_sphere(bm, 0.145, 18, 12, (0, 0, 0.95), (1.08, 0.76, 0.82), mat_idx=0), "Pelvis")
    tag(bm_add_cyl(bm, 0.135, 0.155, 0.24, 20, (0, 0, 1.15), mat_idx=0), "Spine")
    tag(bm_add_sphere(bm, 0.165, 22, 14, (0, 0, 1.35), (1.16, 0.74, 0.95), mat_idx=0), "Chest")
    # Rescue orange shoulder & chest double-stripe
    tag(bm_add_box(bm, (0.31, 0.19, 0.055), (0, -0.02, 1.39), bevel=0.014, mat_idx=1), "Chest")
    tag(bm_add_box(bm, (0.29, 0.18, 0.032), (0, -0.02, 1.31), bevel=0.008, mat_idx=1), "Chest")
    # Neck & head + swim goggles
    tag(bm_add_cyl(bm, 0.058, 0.054, 0.12, 16, (0, 0, 1.51), mat_idx=2), "Neck")
    tag(bm_add_sphere(bm, 0.108, 22, 16, (0, -0.01, 1.66), (0.88, 1.02, 1.12), mat_idx=2), "Head")
    # Neoprene swim cap
    tag(bm_add_sphere(bm, 0.111, 22, 12, (0, 0.002, 1.695), (0.89, 1.03, 0.90), mat_idx=1), "Head")
    # Goggles
    for sx in (-1.0, 1.0):
        tag(bm_add_sphere(bm, 0.028, 14, 10, (sx * 0.038, -0.102, 1.665), (1.15, 0.55, 0.85), mat_idx=3), "Head")
    tag(bm_add_cyl(bm, 0.104, 0.104, 0.022, 20, (0, -0.005, 1.665), mat_idx=4), "Head")

    for side, sx in (("L", 1.0), ("R", -1.0)):
        tag(bm_add_sphere(bm, 0.068, 14, 10, (sx * 0.20, 0, 1.41), (1.0, 0.95, 1.0), mat_idx=0), f"UpperArm_{side}")
        tag(bm_add_cyl(bm, 0.048, 0.056, 0.29, 16, (sx * 0.22, 0, 1.26), mat_idx=0), f"UpperArm_{side}")
        tag(bm_add_cyl(bm, 0.038, 0.046, 0.27, 14, (sx * 0.235, 0, 0.98), mat_idx=0), f"Forearm_{side}")
        # Orange wrist cuff
        tag(bm_add_cyl(bm, 0.040, 0.040, 0.036, 14, (sx * 0.24, 0, 0.87), mat_idx=1), f"Forearm_{side}")
        # Paddle hand
        tag(bm_add_box(bm, (0.042, 0.088, 0.13), (sx * 0.24, -0.005, 0.785), bevel=0.015, mat_idx=2), f"Hand_{side}")
        # Legs
        tag(bm_add_cyl(bm, 0.066, 0.092, 0.43, 18, (sx * 0.108, 0, 0.715), mat_idx=0), f"Thigh_{side}")
        tag(bm_add_cyl(bm, 0.046, 0.064, 0.42, 16, (sx * 0.11, 0, 0.29), mat_idx=0), f"Shin_{side}")
        # Swim bootie/foot
        tag(bm_add_box(bm, (0.086, 0.22, 0.064), (sx * 0.11, -0.065, 0.042), bevel=0.02, mat_idx=0), f"Foot_{side}")

    # Create mesh without removing tagged verts index correspondence:
    mesh = bpy.data.meshes.new("P9_Swimmer_Body")
    bm.normal_update()
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.verts.index_update()
    vg_by_idx: dict[int, str] = {}
    for v, g in vgroup_map:
        vg_by_idx[v.index] = g
    bm.to_mesh(mesh)
    bm.free()

    for m in mats:
        mesh.materials.append(m)
    set_smooth(mesh, True)
    # Box UV
    uv_l = mesh.uv_layers.new(name="UVMap")
    for poly in mesh.polygons:
        for li in poly.loop_indices:
            co = mesh.vertices[mesh.loops[li].vertex_index].co
            uv_l.data[li].uv = (co.x * 2.0 + 0.5, co.z * 1.2)

    body = bpy.data.objects.new("P9_Swimmer_Body", mesh)
    link_obj(body, col)
    for bname in arm_data.bones.keys():
        body.vertex_groups.new(name=bname)
    for vi, gname in vg_by_idx.items():
        body.vertex_groups[gname].add([vi], 1.0, "REPLACE")
    # Ensure zero unweighted verts
    for v in mesh.vertices:
        if len(v.groups) == 0:
            body.vertex_groups["Pelvis"].add([v.index], 1.0, "REPLACE")

    body.parent = arm_obj
    mod = body.modifiers.new("Armature", "ARMATURE")
    mod.object = arm_obj
    return arm_obj, body


def set_pose(arm: bpy.types.Object, rots: dict, pelvis_loc=(0.0, 0.0, 0.0)) -> None:
    for pb in arm.pose.bones:
        pb.rotation_mode = "XYZ"
        pb.rotation_euler = Euler((0.0, 0.0, 0.0), "XYZ")
        pb.location = Vector((0.0, 0.0, 0.0))
    for bname, rot in rots.items():
        if bname in arm.pose.bones:
            arm.pose.bones[bname].rotation_euler = Euler(rot, "XYZ")
    if "Pelvis" in arm.pose.bones:
        arm.pose.bones["Pelvis"].location = Vector(pelvis_loc)


def author_all_8_clips(arm: bpy.types.Object) -> list[str]:
    clips = {}

    def make_clip(name: str, frame_poses: list[tuple[int, dict, tuple[float, float, float]]]):
        act = bpy.data.actions.new(name)
        act.use_fake_user = True
        arm.animation_data_create()
        arm.animation_data.action = act
        for fr, rots, ploc in frame_poses:
            bpy.context.scene.frame_set(fr)
            set_pose(arm, rots, ploc)
            for pb in arm.pose.bones:
                pb.keyframe_insert(data_path="rotation_euler", frame=fr)
            arm.pose.bones["Pelvis"].keyframe_insert(data_path="location", frame=fr)
        clips[name] = act

    # 1. Enter (step into water)
    make_clip("Swim_Enter", [
        (1, {"UpperArm_L": (0.4, 0, 0.35), "UpperArm_R": (0.4, 0, -0.35), "Thigh_L": (-0.6, 0, 0), "Shin_L": (0.5, 0, 0)}, (0, 0, 0.32)),
        (12, {"UpperArm_L": (-0.8, 0, 0.45), "UpperArm_R": (-0.8, 0, -0.45), "Thigh_L": (-0.9, 0, 0), "Thigh_R": (0.2, 0, 0)}, (0, -0.35, -0.05)),
        (24, {"UpperArm_L": (-0.4, 0, 0.85), "UpperArm_R": (-0.4, 0, -0.85), "Thigh_L": (-0.25, 0, 0), "Thigh_R": (0.25, 0, 0)}, (0, -0.55, -0.35)),
    ])
    # 2. Tread
    make_clip("Swim_Tread", [
        (1, {"UpperArm_L": (-0.5, 0, 0.9), "Forearm_L": (-0.6, 0, 0), "UpperArm_R": (-0.5, 0, -0.9), "Forearm_R": (-0.6, 0, 0), "Thigh_L": (-0.45, 0, 0.15), "Shin_L": (0.8, 0, 0), "Thigh_R": (-0.15, 0, -0.15), "Shin_R": (0.3, 0, 0)}, (0, 0, -0.25)),
        (13, {"UpperArm_L": (-0.6, 0, 0.5), "Forearm_L": (-0.8, 0, 0), "UpperArm_R": (-0.6, 0, -0.5), "Forearm_R": (-0.8, 0, 0), "Thigh_L": (-0.15, 0, 0.15), "Shin_L": (0.3, 0, 0), "Thigh_R": (-0.45, 0, -0.15), "Shin_R": (0.8, 0, 0)}, (0, 0, -0.16)),
        (25, {"UpperArm_L": (-0.5, 0, 0.9), "Forearm_L": (-0.6, 0, 0), "UpperArm_R": (-0.5, 0, -0.9), "Forearm_R": (-0.6, 0, 0), "Thigh_L": (-0.45, 0, 0.15), "Shin_L": (0.8, 0, 0), "Thigh_R": (-0.15, 0, -0.15), "Shin_R": (0.3, 0, 0)}, (0, 0, -0.25)),
    ])
    # 3. Freestyle (horizontal prone flutter kick + alternating over-arm stroke)
    make_clip("Swim_Freestyle", [
        (1, {"Pelvis": (1.48, 0.12, 0), "Chest": (0, -0.22, 0), "Head": (-0.65, 0.25, 0), "UpperArm_L": (-2.65, 0, 0.18), "UpperArm_R": (0.45, 0, -0.25), "Thigh_L": (0.32, 0, 0), "Thigh_R": (-0.32, 0, 0)}, (0, 0, -0.05)),
        (13, {"Pelvis": (1.48, -0.12, 0), "Chest": (0, 0.22, 0), "Head": (-0.65, -0.25, 0), "UpperArm_L": (0.45, 0, 0.25), "UpperArm_R": (-2.65, 0, -0.18), "Thigh_L": (-0.32, 0, 0), "Thigh_R": (0.32, 0, 0)}, (0, -0.2, -0.04)),
        (25, {"Pelvis": (1.48, 0.12, 0), "Chest": (0, -0.22, 0), "Head": (-0.65, 0.25, 0), "UpperArm_L": (-2.65, 0, 0.18), "UpperArm_R": (0.45, 0, -0.25), "Thigh_L": (0.32, 0, 0), "Thigh_R": (-0.32, 0, 0)}, (0, -0.4, -0.05)),
    ])
    # 4. Breaststroke
    make_clip("Swim_Breaststroke", [
        (1, {"Pelvis": (1.42, 0, 0), "Head": (-0.7, 0, 0), "UpperArm_L": (-2.5, 0, 0.18), "UpperArm_R": (-2.5, 0, -0.18), "Thigh_L": (0.05, 0, 0.05), "Thigh_R": (0.05, 0, -0.05)}, (0, 0, -0.05)),
        (12, {"Pelvis": (1.28, 0, 0), "Head": (-0.5, 0, 0), "UpperArm_L": (-1.1, 0, 1.05), "Forearm_L": (-0.8, 0, 0), "UpperArm_R": (-1.1, 0, -1.05), "Forearm_R": (-0.8, 0, 0), "Thigh_L": (-0.6, 0, 0.48), "Shin_L": (1.35, 0, 0), "Thigh_R": (-0.6, 0, -0.48), "Shin_R": (1.35, 0, 0)}, (0, -0.2, 0.04)),
        (25, {"Pelvis": (1.42, 0, 0), "Head": (-0.7, 0, 0), "UpperArm_L": (-2.5, 0, 0.18), "UpperArm_R": (-2.5, 0, -0.18), "Thigh_L": (0.05, 0, 0.05), "Thigh_R": (0.05, 0, -0.05)}, (0, -0.4, -0.05)),
    ])
    # 5. Dive
    make_clip("Swim_Dive", [
        (1, {"Pelvis": (2.35, 0, 0), "UpperArm_L": (-2.95, 0, 0.08), "UpperArm_R": (-2.95, 0, -0.08), "Thigh_L": (0.12, 0, 0), "Thigh_R": (0.12, 0, 0)}, (0, 0, 0.25)),
        (16, {"Pelvis": (2.05, 0, 0), "UpperArm_L": (-2.85, 0, 0.12), "UpperArm_R": (-2.85, 0, -0.12), "Thigh_L": (0.28, 0, 0), "Thigh_R": (-0.28, 0, 0)}, (0, -0.5, -0.55)),
    ])
    # 6. Surface
    make_clip("Swim_Surface", [
        (1, {"Pelvis": (0.55, 0, 0), "UpperArm_L": (-2.2, 0, 0.35), "UpperArm_R": (-2.2, 0, -0.35), "Thigh_L": (-0.3, 0, 0), "Thigh_R": (0.2, 0, 0)}, (0, 0, -0.65)),
        (16, {"Pelvis": (0.05, 0, 0), "Head": (-0.22, 0, 0), "UpperArm_L": (-0.2, 0, 0.8), "UpperArm_R": (-0.2, 0, -0.8)}, (0, 0, -0.12)),
    ])
    # 7. ClimbOut
    make_clip("Swim_ClimbOut", [
        (1, {"Spine": (0.35, 0, 0), "UpperArm_L": (-1.55, 0, 0.15), "Forearm_L": (-0.4, 0, 0), "UpperArm_R": (-1.55, 0, -0.15), "Forearm_R": (-0.4, 0, 0), "Thigh_L": (-0.95, 0, 0), "Shin_L": (1.1, 0, 0)}, (0, 0, -0.18)),
        (16, {"Spine": (0.25, 0, 0), "UpperArm_L": (0.15, 0, 0.25), "UpperArm_R": (0.15, 0, -0.25), "Thigh_L": (-0.35, 0, 0), "Thigh_R": (-0.15, 0, 0)}, (0, -0.32, 0.35)),
    ])
    # 8. Wading
    make_clip("Swim_Wading", [
        (1, {"Spine": (0.18, 0, 0), "UpperArm_L": (-0.4, 0, 0.52), "UpperArm_R": (0.25, 0, -0.48), "Thigh_L": (-0.65, 0, 0), "Shin_L": (0.72, 0, 0), "Thigh_R": (0.35, 0, 0)}, (0, 0, -0.18)),
        (13, {"Spine": (0.18, 0, 0), "UpperArm_L": (0.25, 0, 0.48), "UpperArm_R": (-0.4, 0, -0.52), "Thigh_L": (0.35, 0, 0), "Thigh_R": (-0.65, 0, 0), "Shin_R": (0.72, 0, 0)}, (0, 0, -0.15)),
        (25, {"Spine": (0.18, 0, 0), "UpperArm_L": (-0.4, 0, 0.52), "UpperArm_R": (0.25, 0, -0.48), "Thigh_L": (-0.65, 0, 0), "Shin_L": (0.72, 0, 0), "Thigh_R": (0.35, 0, 0)}, (0, 0, -0.18)),
    ])

    arm.animation_data.action = clips["Swim_Freestyle"]
    return list(clips.keys())


def build_water_stage(col: bpy.types.Collection) -> bpy.types.Object:
    bm = bmesh.new()
    nx, ny = 30, 30
    verts = []
    for j in range(ny):
        y = -3.5 + 7.0 * j / (ny - 1)
        row = []
        for i in range(nx):
            x = -3.5 + 7.0 * i / (nx - 1)
            r = math.sqrt(x * x + y * y)
            z = 0.90 + 0.03 * math.sin(r * 7.0) * math.exp(-r * 0.45)
            row.append(bm.verts.new((x, y, z)))
        verts.append(row)
    uv_l = bm.loops.layers.uv.new("UVMap")
    for j in range(ny - 1):
        for i in range(nx - 1):
            f = bm.faces.new((verts[j][i], verts[j][i + 1], verts[j + 1][i + 1], verts[j + 1][i]))
            f.loops[0][uv_l].uv = (i / (nx - 1), j / (ny - 1))
            f.loops[1][uv_l].uv = ((i + 1) / (nx - 1), j / (ny - 1))
            f.loops[2][uv_l].uv = ((i + 1) / (nx - 1), (j + 1) / (ny - 1))
            f.loops[3][uv_l].uv = (i / (nx - 1), (j + 1) / (ny - 1))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new("P9_Swim_WaterSurface")
    bm.to_mesh(mesh)
    bm.free()
    mat = make_pbr_solid("Mat_P9_SwimWater", (0.06, 0.28, 0.34), roughness=0.04, transmission=0.72, ior=1.333, alpha=0.78, bump_scale=12.0, bump_strength=0.14)
    mesh.materials.append(mat)
    set_smooth(mesh, True)
    obj = bpy.data.objects.new("P9_Swim_WaterSurface", mesh)
    link_obj(obj, col)
    return obj


def main() -> None:
    scene = clear_scene()
    col = get_col("P9_Swimming_Rig")
    arm, body = make_swimmer_mesh_and_rig(col)
    clip_names = author_all_8_clips(arm)
    water = build_water_stage(col)

    configure_cycles(scene, width=960, height=640, samples=32)
    look_col = setup_hdri_look(scene, look="cold_dawn", sun_strength_mult=1.2)
    cam_34 = make_camera("Cam_Swim34", (2.6, -2.9, 2.15), (0.0, 0.0, 0.92), lens=44.0, col=look_col)
    cam_side = make_camera("Cam_SwimSide", (3.6, 0.0, 1.35), (0.0, 0.0, 0.92), lens=44.0, col=look_col)

    # Render hero Freestyle mid-stroke
    arm.animation_data.action = bpy.data.actions["Swim_Freestyle"]
    scene.frame_set(1)
    render_png(scene, cam_34, OUT_DIR / "three_quarter.png")
    render_png(scene, cam_side, OUT_DIR / "side_freestyle.png")

    # Render all 8 poses into a 4x2 contact sheet
    tile_paths = []
    configure_cycles(scene, width=480, height=360, samples=16)
    for cname in clip_names:
        arm.animation_data.action = bpy.data.actions[cname]
        scene.frame_set(12 if cname != "Swim_Enter" else 1)
        tp = OUT_DIR / f"_pose_{cname}.png"
        render_png(scene, cam_34, tp)
        tile_paths.append((cname, tp))

    sheet = Image.new("RGB", (4 * 480 + 20, 2 * 392 + 16), (14, 17, 22))
    dr = ImageDraw.Draw(sheet)
    for idx, (label, tp) in enumerate(tile_paths):
        c, r = idx % 4, idx // 4
        x0, y0 = 10 + c * 480, 10 + r * 392
        im = Image.open(tp).convert("RGB")
        sheet.paste(im, (x0, y0))
        dr.rectangle((x0, y0, x0 + 479, y0 + 359), outline=(72, 82, 98), width=1)
        dr.text((x0 + 8, y0 + 366), f"{label}", fill=(228, 234, 242))
        tp.unlink()
    sheet.save(OUT_DIR / "swimming_8_poses_sheet.png")

    # Render looping Freestyle MP4
    arm.animation_data.action = bpy.data.actions["Swim_Freestyle"]
    configure_cycles(scene, width=640, height=400, samples=12)
    render_frames_to_mp4(scene, cam_34, OUT_DIR / "swimming_loop.mp4", frame_start=1, frame_end=13, fps=12)

    # Save master & validate
    master_path = MASTERS_P9 / "P9_Swimming_Rig.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(master_path))

    r_mesh = validate_mesh([body], min_tris=1200)
    r_tex = validate_textures([body])
    r_rig = validate_rig(arm)
    glb_path = EXPORTS_P9 / "P9_Swimming_Rig.glb"
    export_glb(glb_path, [arm, body])
    r_exp = validate_export(glb_path)

    manifest = {
        "asset": "P9_Swimming_Rig",
        "clips": clip_names,
        "master": str(master_path.relative_to(REPO_ROOT)),
        "glb": str(glb_path.relative_to(REPO_ROOT)),
        "validate_mesh": r_mesh,
        "validate_textures": r_tex,
        "validate_rig": r_rig,
        "validate_export": r_exp,
    }
    (MANIFESTS_DIR / "phase09_swimming_rig.json").write_text(json.dumps(manifest, indent=2))
    print(json.dumps(manifest, indent=2))


if __name__ == "__main__":
    main()
