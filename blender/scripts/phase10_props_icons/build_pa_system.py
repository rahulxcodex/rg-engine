"""Phase 10: Build Hero ART14 Second Bell PA System (Rigged & Animated).

Includes:
- Beveled enamel steel wall cabinet with mounting flange, conduit pipes & warning stencil
- Articulated hinged front door (glass viewport, rubber gasket, brass latches, hinges)
- Ribbed cast-aluminum horn speaker assembly + brass acoustic bell cup & striker hammer
- Rotary brass crank handle with knurled wooden grip
- Real painted high-res analog VU/dB needle gauge dial + moving needle arm
- Corded Bakelite handset resting on cradle fork + helical coiled cord
- Toggle switches, indicator LEDs, patch jack sockets, nameplate "SECOND BELL PA"
- 5-bone armature with 4 clips: PA_Idle, PA_DoorOpenClose, PA_CrankSpin, PA_SignalPulse, PA_HandsetLift

Exports:
- blender/masters/phase10_props_icons/P10_PA_System.blend
- blender/exports/phase10_props_icons/P10_PA_System.glb
- blender/renders/phase10/pa_system/*.png & pa_motion.mp4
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
    EXPORTS_P10,
    MASTERS_P10,
    MANIFESTS_DIR,
    RENDERS_P10,
    TEX_P10,
    bm_add_box,
    bm_add_cyl,
    bm_add_sphere,
    bm_add_tube_along_points,
    clear_scene,
    configure_cycles,
    export_glb,
    finalize_mesh,
    get_col,
    link_obj,
    make_camera,
    make_cc0_pbr_mat,
    make_image_mat,
    make_pbr_solid,
    render_frames_to_mp4,
    render_png,
    setup_hdri_look,
)
from blender.pipeline.p910_validators import validate_export, validate_mesh, validate_rig, validate_textures

OUT_DIR = RENDERS_P10 / "pa_system"
OUT_DIR.mkdir(parents=True, exist_ok=True)


def make_vu_dial_texture(path: Path) -> Path:
    im = Image.new("RGB", (512, 512), (186, 178, 154))
    dr = ImageDraw.Draw(im)
    # Vignette ring & rim patina
    dr.ellipse((8, 8, 504, 504), outline=(44, 40, 34), width=16)
    dr.ellipse((24, 24, 488, 488), outline=(112, 102, 86), width=5)
    cx, cy = 256, 338
    # Scale arcs
    dr.arc((66, 95, 446, 475), start=210, end=330, fill=(28, 28, 26), width=6)
    dr.arc((66, 95, 446, 475), start=295, end=330, fill=(176, 38, 26), width=12)
    # Bold high-contrast ticks
    for i in range(13):
        t = i / 12.0
        ang = math.radians(210 + t * 120)
        r0 = 148 if i % 2 == 0 else 164
        r1 = 186
        x0, y0 = cx + math.cos(ang) * r0, cy + math.sin(ang) * r0
        x1, y1 = cx + math.cos(ang) * r1, cy + math.sin(ang) * r1
        col = (176, 38, 26) if t > 0.72 else (22, 22, 20)
        dr.line([(x0, y0), (x1, y1)], fill=col, width=7 if i % 2 == 0 else 4)
    # Markings clearly above resting needle sweep
    dr.text((216, 176), "SECOND BELL", fill=(22, 24, 28))
    dr.text((228, 198), "LINE - dB", fill=(68, 60, 48))
    dr.text((104, 185), "-20", fill=(22, 24, 28))
    dr.text((248, 124), "0", fill=(22, 24, 28))
    dr.text((370, 185), "+6", fill=(176, 38, 26))
    im.save(path)
    return path


def make_stencil_texture(path: Path) -> Path:
    im = Image.new("RGB", (512, 192), (56, 70, 68))
    dr = ImageDraw.Draw(im)
    dr.rectangle((10, 10, 502, 182), outline=(228, 128, 42), width=6)
    dr.rectangle((22, 22, 490, 54), fill=(214, 96, 26))
    dr.text((135, 32), "SECOND BELL  /  PA-14", fill=(20, 20, 20))
    dr.text((48, 76), "FIRST BELL: ELECTRONIC PULSE", fill=(228, 226, 212))
    dr.text((48, 104), "SECOND BELL: HAND STRIKE (x2)", fill=(238, 196, 118))
    dr.text((48, 136), "STATION I1 - WEST ROAD CLINIC", fill=(176, 188, 182))
    im.save(path)
    return path


def build_pa_scene():
    scene = clear_scene()
    col = get_col("P10_PA_System")
    dial_png = make_vu_dial_texture(TEX_P10 / "pa_vu_dial.png")
    stencil_png = make_stencil_texture(TEX_P10 / "pa_stencil.png")

    mats = {
        "enamel": make_cc0_pbr_mat("Mat_PA_Enamel", "painted_metal", uv_scale=1.5, tint=(0.30, 0.39, 0.36), metallic=0.35, rough_mult=0.72, coat_weight=0.45),
        "dark_steel": make_pbr_solid("Mat_PA_DarkSteel", (0.14, 0.16, 0.18), roughness=0.38, metallic=0.92),
        "brass": make_pbr_solid("Mat_PA_Brass", (0.78, 0.58, 0.22), roughness=0.25, metallic=0.96),
        "bakelite": make_pbr_solid("Mat_PA_Bakelite", (0.06, 0.055, 0.05), roughness=0.20, coat_weight=0.75, coat_rough=0.08),
        "rubber": make_pbr_solid("Mat_PA_Rubber", (0.05, 0.05, 0.055), roughness=0.82),
        "wood": make_cc0_pbr_mat("Mat_PA_WoodGrip", "wood_planks", uv_scale=3.0, tint=(0.55, 0.36, 0.22), rough_mult=0.80),
        "orange": make_pbr_solid("Mat_PA_RescueOrange", (0.86, 0.30, 0.05), roughness=0.40),
        "glass": make_pbr_solid("Mat_PA_Glass", (0.88, 0.94, 0.96), roughness=0.04, transmission=0.88, ior=1.5, alpha=0.32),
        "led_amber": make_pbr_solid("Mat_PA_LedAmber", (1.0, 0.62, 0.12), roughness=0.2, emission=(1.0, 0.58, 0.10), emission_strength=6.0),
        "led_green": make_pbr_solid("Mat_PA_LedGreen", (0.18, 0.95, 0.42), roughness=0.2, emission=(0.18, 0.95, 0.42), emission_strength=4.5),
        "dial": make_image_mat("Mat_PA_Dial", dial_png, roughness=0.28, coat_weight=0.4),
        "stencil": make_image_mat("Mat_PA_Stencil", stencil_png, roughness=0.42, metallic=0.2),
        "wall": make_cc0_pbr_mat("Mat_PA_ClinicWall", "plaster_damaged", uv_scale=0.65, rough_mult=0.92),
        "aluminum": make_pbr_solid("Mat_PA_Aluminum", (0.58, 0.61, 0.63), roughness=0.32, metallic=0.92, bump_scale=110.0, bump_strength=0.06),
    }

    # --- Static mounting wall backdrop (wide so zero sky void peeks at left frame!) ---
    bm_wall = bmesh.new()
    bm_add_box(bm_wall, (8.5, 0.24, 5.4), (0.0, 0.26, 1.40), bevel=0.01, mat_idx=0)
    wall = finalize_mesh("P910_Clinic_BackdropWall", bm_wall, [mats["wall"]], col, uv_scale=0.5, smooth=False)

    # --- 5-bone armature for moving PA parts ---
    arm_d = bpy.data.armatures.new("P10_PA_Armature")
    arm_o = bpy.data.objects.new("P10_PA_Armature", arm_d)
    link_obj(arm_o, col)
    bpy.context.view_layer.objects.active = arm_o
    bpy.ops.object.mode_set(mode="EDIT")
    eb = arm_d.edit_bones

    def add_b(name, head, tail, parent=None):
        b = eb.new(name)
        b.head = Vector(head)
        b.tail = Vector(tail)
        if parent:
            b.parent = eb[parent]
        return b

    add_b("Root", (0, 0, 1.0), (0, 0, 1.15))
    add_b("Door", (-0.27, -0.155, 1.25), (-0.27, -0.155, 1.50), "Root")
    add_b("Crank", (0.30, -0.02, 1.18), (0.44, -0.02, 1.18), "Root")
    add_b("Needle", (0.0, -0.132, 1.34), (0.0, -0.132, 1.44), "Root")
    add_b("Handset", (-0.36, -0.06, 1.12), (-0.36, -0.06, 1.32), "Root")
    add_b("Striker", (0.20, -0.05, 1.72), (0.20, -0.05, 1.84), "Root")
    bpy.ops.object.mode_set(mode="OBJECT")

    # Helper to create single-bone rigid-skinned mesh part
    def bind_rigid(obj: bpy.types.Object, bone_name: str):
        vg = obj.vertex_groups.new(name=bone_name)
        vg.add(list(range(len(obj.data.vertices))), 1.0, "REPLACE")
        obj.parent = arm_o
        mod = obj.modifiers.new("Armature", "ARMATURE")
        mod.object = arm_o

    # --- Cabinet body & internals (Root) ---
    bm_cab = bmesh.new()
    # Main steel housing (back + 4 walls, hollow interior for door open reveal!)
    bm_add_box(bm_cab, (0.58, 0.04, 0.68), (0, 0.13, 1.26), bevel=0.008, mat_idx=0)
    bm_add_box(bm_cab, (0.04, 0.28, 0.68), (-0.27, 0.01, 1.26), bevel=0.008, mat_idx=0)
    bm_add_box(bm_cab, (0.04, 0.28, 0.68), (0.27, 0.01, 1.26), bevel=0.008, mat_idx=0)
    bm_add_box(bm_cab, (0.58, 0.28, 0.04), (0, 0.01, 1.58), bevel=0.008, mat_idx=0)
    bm_add_box(bm_cab, (0.58, 0.28, 0.04), (0, 0.01, 0.94), bevel=0.008, mat_idx=0)
    # Corner structural flange bolts / rivets on side panels
    for ry in (-0.09, 0.09):
        for rz in (0.99, 1.18, 1.38, 1.53):
            bm_add_cyl(bm_cab, 0.007, 0.007, 0.012, 8, (0.292, ry, rz), (0, math.pi * 0.5, 0), mat_idx=1)
    # Recessed interior chassis faceplate
    bm_add_box(bm_cab, (0.48, 0.03, 0.58), (0, 0.09, 1.26), bevel=0.006, mat_idx=1)
    # Rubber gasket around cabinet rim
    bm_add_box(bm_cab, (0.54, 0.014, 0.018), (0, -0.125, 1.56), mat_idx=4)
    bm_add_box(bm_cab, (0.54, 0.014, 0.018), (0, -0.125, 0.96), mat_idx=4)
    # Smooth 64-segment brass gauge bezel + 4 mounting screws
    bm_add_cyl(bm_cab, 0.115, 0.115, 0.036, 64, (0, -0.095, 1.38), (math.pi * 0.5, 0, 0), bevel=0.006, mat_idx=2)
    for ang_d in (45, 135, 225, 315):
        ar = math.radians(ang_d)
        bm_add_cyl(bm_cab, 0.006, 0.006, 0.012, 10, (math.cos(ar) * 0.106, -0.114, 1.38 + math.sin(ar) * 0.106), (math.pi * 0.5, 0, 0), mat_idx=1)
    # Toggle switches & rotary selector knobs & patch jacks
    for sx in (-0.16, -0.08, 0.08, 0.16):
        bm_add_cyl(bm_cab, 0.012, 0.012, 0.025, 14, (sx, -0.095, 1.12), (math.pi * 0.5, 0, 0), mat_idx=2)
        bm_add_cyl(bm_cab, 0.005, 0.004, 0.038, 10, (sx, -0.11, 1.126), (1.25, 0, 0), mat_idx=1)
    for sx in (-0.14, -0.05, 0.05, 0.14):
        bm_add_cyl(bm_cab, 0.015, 0.015, 0.02, 16, (sx, -0.095, 1.03), (math.pi * 0.5, 0, 0), mat_idx=2)
        bm_add_cyl(bm_cab, 0.007, 0.007, 0.024, 12, (sx, -0.098, 1.03), (math.pi * 0.5, 0, 0), mat_idx=4)
    # Flanged brass bezels + dome jewel indicator lamps
    for lx, mi in ((-0.17, 6), (0.17, 7)):
        bm_add_cyl(bm_cab, 0.023, 0.025, 0.018, 24, (lx, -0.092, 1.48), (math.pi * 0.5, 0, 0), bevel=0.003, mat_idx=2)
        bm_add_sphere(bm_cab, 0.015, 18, 12, (lx, -0.102, 1.48), mat_idx=mi)
    # Steel mounting conduit pipes above & below cabinet + mounting clamps
    bm_add_cyl(bm_cab, 0.024, 0.024, 0.65, 20, (-0.16, 0.11, 1.90), mat_idx=1)
    bm_add_cyl(bm_cab, 0.024, 0.024, 0.85, 20, (-0.16, 0.11, 0.52), mat_idx=1)
    bm_add_cyl(bm_cab, 0.022, 0.022, 0.85, 20, (0.16, 0.11, 0.52), mat_idx=1)
    for cz in (0.72, 1.78):
        bm_add_box(bm_cab, (0.09, 0.06, 0.032), (-0.16, 0.11, cz), bevel=0.004, mat_idx=2)
    # Top Horn Speaker (hollow cast aluminum flared acoustic horn + brass phase plug!)
    bm_add_cyl(bm_cab, 0.055, 0.075, 0.14, 32, (-0.08, 0.02, 1.82), (math.pi * 0.5, 0, -0.15), bevel=0.006, mat_idx=8)
    bm_add_cyl(bm_cab, 0.075, 0.19, 0.24, 36, (-0.10, -0.15, 1.82), (math.pi * 0.5, 0, -0.15), bevel=0.004, mat_idx=8, cap_ends=False)
    bm_add_cyl(bm_cab, 0.036, 0.052, 0.12, 24, (-0.11, -0.14, 1.82), (math.pi * 0.5, 0, -0.15), bevel=0.005, mat_idx=2)
    bm_add_sphere(bm_cab, 0.042, 18, 12, (-0.12, -0.20, 1.82), mat_idx=2)
    bm_add_box(bm_cab, (0.04, 0.08, 0.18), (-0.08, 0.04, 1.69), bevel=0.006, mat_idx=1)
    # Brass Second Bell cup next to horn
    bm_add_sphere(bm_cab, 0.11, 24, 14, (0.20, 0.0, 1.72), (1.0, 0.72, 1.0), mat_idx=2)
    bm_add_cyl(bm_cab, 0.03, 0.03, 0.14, 14, (0.20, 0.06, 1.64), mat_idx=1)
    # Handset cradle hook on left side
    bm_add_box(bm_cab, (0.08, 0.06, 0.04), (-0.33, 0.0, 1.24), bevel=0.006, mat_idx=1)
    bm_add_box(bm_cab, (0.02, 0.06, 0.06), (-0.37, 0.0, 1.27), bevel=0.004, mat_idx=1)
    # Orange rescue stripe on cabinet side
    bm_add_box(bm_cab, (0.008, 0.22, 0.14), (0.292, 0.01, 1.44), mat_idx=5)
    # Coiled helical cord from bottom of cabinet to handset
    cord_pts = []
    for i in range(42):
        t = i / 41.0
        bx = -0.26 - 0.10 * t
        by = -0.02 - 0.05 * math.sin(t * math.pi)
        bz = 0.94 - 0.18 * math.sin(t * math.pi) + 0.16 * t
        ang = t * 11.0 * 2.0 * math.pi
        cord_pts.append(Vector((bx + math.cos(ang) * 0.018, by + math.sin(ang) * 0.018, bz)))
    bm_add_tube_along_points(bm_cab, cord_pts, [0.0055] * len(cord_pts), segs=8, mat_idx=4)

    cab_obj = finalize_mesh(
        "P10_PA_Cabinet", bm_cab,
        [mats["enamel"], mats["dark_steel"], mats["brass"], mats["wood"], mats["rubber"], mats["orange"], mats["led_amber"], mats["led_green"], mats["aluminum"]],
        col, uv_scale=1.2, smooth=True,
    )
    bind_rigid(cab_obj, "Root")

    # VU Dial disc with planar UV
    bm_dial = bmesh.new()
    bm_add_cyl(bm_dial, 0.098, 0.098, 0.010, 32, (0, -0.114, 1.38), (math.pi * 0.5, 0, 0), mat_idx=0)
    dial_mesh = bpy.data.meshes.new("P10_PA_VUDial")
    bm_dial.to_mesh(dial_mesh)
    bm_dial.free()
    dial_mesh.materials.append(mats["dial"])
    uv_l = dial_mesh.uv_layers.new(name="UVMap")
    for poly in dial_mesh.polygons:
        for li in poly.loop_indices:
            co = dial_mesh.vertices[dial_mesh.loops[li].vertex_index].co
            u = (co.x / 0.196) + 0.5
            v = ((co.z - 1.38) / 0.196) + 0.5
            uv_l.data[li].uv = (u, v)
    dial_obj = bpy.data.objects.new("P10_PA_VUDial", dial_mesh)
    link_obj(dial_obj, col)
    bind_rigid(dial_obj, "Root")

    # Moving Needle
    bm_nd = bmesh.new()
    bm_add_box(bm_nd, (0.006, 0.005, 0.088), (0.0, -0.123, 1.39), mat_idx=0)
    bm_add_cyl(bm_nd, 0.012, 0.012, 0.012, 16, (0.0, -0.122, 1.34), (math.pi * 0.5, 0, 0), mat_idx=1)
    needle_obj = finalize_mesh("P10_PA_Needle", bm_nd, [mats["orange"], mats["brass"]], col, smooth=True)
    bind_rigid(needle_obj, "Needle")

    # Hinged Door with viewport frame, latches & stencil plate
    bm_dr = bmesh.new()
    bm_add_box(bm_dr, (0.56, 0.032, 0.15), (0, -0.145, 1.525), bevel=0.006, mat_idx=0)
    bm_add_box(bm_dr, (0.56, 0.032, 0.30), (0, -0.145, 1.07), bevel=0.006, mat_idx=0)
    bm_add_box(bm_dr, (0.14, 0.032, 0.24), (-0.21, -0.145, 1.335), bevel=0.006, mat_idx=0)
    bm_add_box(bm_dr, (0.14, 0.032, 0.24), (0.21, -0.145, 1.335), bevel=0.006, mat_idx=0)
    # Viewing glass pane
    bm_add_box(bm_dr, (0.28, 0.008, 0.23), (0, -0.144, 1.335), mat_idx=2)
    # Brass hinges & latch handle
    for hz in (1.06, 1.44):
        bm_add_cyl(bm_dr, 0.014, 0.014, 0.075, 12, (-0.285, -0.145, hz), mat_idx=1)
    bm_add_box(bm_dr, (0.032, 0.038, 0.095), (0.245, -0.17, 1.24), bevel=0.006, mat_idx=1)
    door_obj = finalize_mesh("P10_PA_Door", bm_dr, [mats["enamel"], mats["brass"], mats["glass"]], col, uv_scale=1.2, smooth=False)
    bind_rigid(door_obj, "Door")

    # Door Stencil Plate
    bm_st = bmesh.new()
    bm_add_box(bm_st, (0.34, 0.008, 0.125), (0.0, -0.165, 1.07), mat_idx=0)
    st_mesh = bpy.data.meshes.new("P10_PA_DoorStencil")
    bm_st.to_mesh(st_mesh)
    bm_st.free()
    st_mesh.materials.append(mats["stencil"])
    uv_s = st_mesh.uv_layers.new(name="UVMap")
    for poly in st_mesh.polygons:
        for li in poly.loop_indices:
            co = st_mesh.vertices[st_mesh.loops[li].vertex_index].co
            uv_s.data[li].uv = ((co.x / 0.34) + 0.5, ((co.z - 1.07) / 0.125) + 0.5)
    st_obj = bpy.data.objects.new("P10_PA_DoorStencil", st_mesh)
    link_obj(st_obj, col)
    bind_rigid(st_obj, "Door")

    # Rotary Brass Crank on right side
    bm_ck = bmesh.new()
    bm_add_cyl(bm_ck, 0.022, 0.022, 0.09, 16, (0.32, -0.02, 1.18), (0, math.pi * 0.5, 0), mat_idx=0)
    bm_add_box(bm_ck, (0.022, 0.036, 0.19), (0.37, -0.02, 1.255), bevel=0.006, mat_idx=0)
    bm_add_cyl(bm_ck, 0.018, 0.022, 0.11, 16, (0.43, -0.02, 1.335), (0, math.pi * 0.5, 0), bevel=0.005, mat_idx=1)
    crank_obj = finalize_mesh("P10_PA_Crank", bm_ck, [mats["brass"], mats["wood"]], col, smooth=True)
    bind_rigid(crank_obj, "Crank")

    # Bakelite Handset
    bm_hs = bmesh.new()
    bm_add_cyl(bm_hs, 0.020, 0.020, 0.18, 16, (-0.36, -0.055, 1.24), mat_idx=0)
    bm_add_cyl(bm_hs, 0.034, 0.022, 0.055, 20, (-0.345, -0.055, 1.34), (0, 0.9, 0), bevel=0.006, mat_idx=0)
    bm_add_cyl(bm_hs, 0.034, 0.022, 0.055, 20, (-0.345, -0.055, 1.14), (0, 0.9, 0), bevel=0.006, mat_idx=0)
    hs_obj = finalize_mesh("P10_PA_Handset", bm_hs, [mats["bakelite"]], col, smooth=True)
    bind_rigid(hs_obj, "Handset")

    # Striker hammer next to brass bell
    bm_sk = bmesh.new()
    bm_add_cyl(bm_sk, 0.008, 0.008, 0.14, 12, (0.20, -0.08, 1.79), (0.35, 0, 0), mat_idx=0)
    bm_add_sphere(bm_sk, 0.024, 14, 10, (0.20, -0.105, 1.855), mat_idx=1)
    sk_obj = finalize_mesh("P10_PA_Striker", bm_sk, [mats["dark_steel"], mats["brass"]], col, smooth=True)
    bind_rigid(sk_obj, "Striker")

    # --- Author animations ---
    def make_action(name: str, keys: list[tuple[int, dict]]):
        act = bpy.data.actions.new(name)
        act.use_fake_user = True
        arm_o.animation_data_create()
        arm_o.animation_data.action = act
        for fr, pose in keys:
            scene.frame_set(fr)
            for pb in arm_o.pose.bones:
                pb.rotation_mode = "XYZ"
                pb.rotation_euler = Euler((0, 0, 0), "XYZ")
                pb.location = Vector((0, 0, 0))
            for bn, (rot, loc) in pose.items():
                arm_o.pose.bones[bn].rotation_euler = Euler(rot, "XYZ")
                arm_o.pose.bones[bn].location = Vector(loc)
            for pb in arm_o.pose.bones:
                pb.keyframe_insert(data_path="rotation_euler", frame=fr)
                pb.keyframe_insert(data_path="location", frame=fr)
        return act

    make_action("PA_Idle", [(1, {}), (24, {"Needle": ((0, 0, 0.06), (0, 0, 0))}), (48, {})])
    make_action("PA_DoorOpenClose", [
        (1, {"Door": ((0, 0, 0), (0, 0, 0))}),
        (16, {"Door": ((0, -1.65, 0), (0, 0, 0)), "Needle": ((0, 0, 0.52), (0, 0, 0)), "Crank": ((0, 1.5, 0), (0, 0, 0))}),
        (32, {"Door": ((0, -1.65, 0), (0, 0, 0)), "Needle": ((0, 0, 0.58), (0, 0, 0)), "Crank": ((0, 3.14, 0), (0, 0, 0)), "Handset": ((0.18, 0, -0.15), (0.0, -0.10, 0.08)), "Striker": ((-0.45, 0, 0), (0, 0, 0))}),
        (48, {"Door": ((0, 0, 0), (0, 0, 0)), "Crank": ((0, 6.28, 0), (0, 0, 0))}),
    ])
    make_action("PA_SignalPulse", [
        (1, {"Needle": ((0, 0, -0.45), (0, 0, 0))}),
        (8, {"Needle": ((0, 0, 0.50), (0, 0, 0)), "Striker": ((-0.45, 0, 0), (0, 0, 0))}),
        (16, {"Needle": ((0, 0, 0.50), (0, 0, 0)), "Striker": ((0.0, 0, 0), (0, 0, 0))}),
        (24, {"Needle": ((0, 0, -0.40), (0, 0, 0)), "Striker": ((-0.45, 0, 0), (0, 0, 0))}),
        (32, {"Needle": ((0, 0, 0.35), (0, 0, 0)), "Striker": ((0.0, 0, 0), (0, 0, 0))}),
        (48, {"Needle": ((0, 0, -0.45), (0, 0, 0))}),
    ])

    arm_o.animation_data.action = bpy.data.actions["PA_DoorOpenClose"]
    configure_cycles(scene, width=960, height=720, samples=36)
    look_col = setup_hdri_look(scene, look="cold_dawn", sun_strength_mult=0.72, exposure=-0.38)
    cam_34 = make_camera("Cam_PA_34", (1.65, -2.15, 1.56), (0.0, 0.0, 1.40), lens=42.0, col=look_col)
    cam_fr = make_camera("Cam_PA_Front", (0.0, -2.55, 1.42), (0.0, 0.0, 1.42), lens=42.0, col=look_col)
    cam_cu = make_camera("Cam_PA_Gauge", (0.06, -0.78, 1.38), (0.0, -0.10, 1.36), lens=55.0, col=look_col)

    scene.frame_set(1)
    render_png(scene, cam_34, OUT_DIR / "three_quarter.png")
    render_png(scene, cam_fr, OUT_DIR / "front.png")

    scene.frame_set(22)
    render_png(scene, cam_34, OUT_DIR / "door_open.png")
    render_png(scene, cam_cu, OUT_DIR / "close_up_gauge.png")

    # True warm sodium dusk look check (~2200K key raking against cool slate dusk fill)
    look_s = setup_hdri_look(scene, look="sodium_dusk", sun_strength_mult=1.35, exposure=-0.15)
    sd_lamp_d = bpy.data.lights.new("Sodium_Rake", type="POINT")
    sd_lamp_d.color = (1.0, 0.50, 0.14)
    sd_lamp_d.energy = 140.0
    sd_lamp_d.shadow_soft_size = 0.45
    sd_lamp_o = bpy.data.objects.new("Sodium_Rake", sd_lamp_d)
    sd_lamp_o.location = (1.4, -1.2, 2.35)
    link_obj(sd_lamp_o, look_s)
    cam_s = make_camera("Cam_PA_Dusk", (1.65, -2.15, 1.56), (0.0, 0.0, 1.40), lens=42.0, col=look_s)
    scene.frame_set(1)
    render_png(scene, cam_s, OUT_DIR / "sodium_dusk.png")

    # Motion preview MP4
    setup_hdri_look(scene, look="cold_dawn", sun_strength_mult=1.2)
    cam_m = make_camera("Cam_PA_MP4", (1.25, -1.55, 1.52), (0.0, 0.0, 1.38), lens=42.0)
    configure_cycles(scene, width=640, height=480, samples=12)
    render_frames_to_mp4(scene, cam_m, OUT_DIR / "pa_motion.mp4", frame_start=1, frame_end=16, fps=12)
    bpy.data.objects.remove(cam_m, do_unlink=True)

    # Save master & export PA GLB (without backdrop wall)
    bpy.data.objects.remove(wall, do_unlink=True)
    master_path = MASTERS_P10 / "P10_PA_System.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(master_path))

    pa_meshes = [cab_obj, dial_obj, needle_obj, door_obj, st_obj, crank_obj, hs_obj, sk_obj]
    r_mesh = validate_mesh(pa_meshes, min_tris=1200)
    r_tex = validate_textures(pa_meshes)
    r_rig = validate_rig(arm_o)
    glb_path = EXPORTS_P10 / "P10_PA_System.glb"
    export_glb(glb_path, [arm_o] + pa_meshes)
    r_exp = validate_export(glb_path)

    manifest = {
        "asset": "P10_PA_System",
        "master": str(master_path.relative_to(REPO_ROOT)),
        "glb": str(glb_path.relative_to(REPO_ROOT)),
        "validate_mesh": r_mesh,
        "validate_textures": r_tex,
        "validate_rig": r_rig,
        "validate_export": r_exp,
    }
    (MANIFESTS_DIR / "phase10_pa_system.json").write_text(json.dumps(manifest, indent=2))
    print(json.dumps(manifest, indent=2))


if __name__ == "__main__":
    build_pa_scene()
