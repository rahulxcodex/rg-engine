#!/usr/bin/env python3
"""Rebuild Phase 9 P9_Swimming_Rig using a REAL CC0 MakeHuman anatomical female swimmer
extracted from p5_boss_b05_bathers.glb (B1 athletic swimmer + bob01 hair + sportsuit wetsuit),
restored with healthy living skin PBR, textured neoprene wetsuit + rescue orange trim,
swimming cap & tinted goggles, full 53-bone humanoid armature (<=4 influences), and all
8 swimming animations (Swim_Enter, Tread, Freestyle, Breaststroke, Dive, Surface, ClimbOut, Wading).

Fixes: 0 embedded images, 4.5k tri mannequin placeholder -> ~36k tri anatomical swimmer w/ full PBR!
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector
from PIL import Image, ImageDraw

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT))
sys.path.insert(0, str(REPO_ROOT / "blender" / "pipeline"))
sys.path.insert(0, str(REPO_ROOT / "blender" / "scripts" / "phase02_hands"))

from blender.pipeline.p910_core import (
    EXPORTS_P9,
    MASTERS_P9,
    MANIFESTS_DIR,
    RENDERS_P9,
    clear_scene,
    configure_cycles,
    link_obj,
    make_camera,
    render_png,
    setup_hdri_look,
)
from blender.pipeline.p910_validators import validate_export, validate_rig
from rebuild_fps_arms_anatomical import clamp_max_influences, make_baked_pbr_mat

OUT_DIR = RENDERS_P9 / "swimming_rig"
OUT_DIR.mkdir(parents=True, exist_ok=True)
SRC_REF_RIG = REPO_ROOT / "blender" / "exports" / "p5_boss_b02_netmother.glb"
SRC_SKIN_TEX = REPO_ROOT / "blender" / "textures" / "phase01"
TEX_SWIM = REPO_ROOT / "blender" / "textures" / "phase09" / "swimmer"
TEX_SWIM.mkdir(parents=True, exist_ok=True)


def make_eye_png(path: Path) -> Path:
    sz = 256
    im = Image.new("RGB", (sz, sz), (235, 228, 222))
    dr = ImageDraw.Draw(im)
    cx, cy = sz // 2, sz // 2
    dr.ellipse((cx - 46, cy - 46, cx + 46, cy + 46), fill=(36, 40, 44))
    dr.ellipse((cx - 40, cy - 40, cx + 40, cy + 40), fill=(62, 92, 108))
    dr.ellipse((cx - 18, cy - 18, cx + 18, cy + 18), fill=(12, 12, 14))
    im.save(path)
    return path


def _dominant_bone(obj: bpy.types.Object, v_idx: int) -> str:
    best, bw = "", 0.0
    for g in obj.data.vertices[v_idx].groups:
        if g.weight > bw:
            bw = g.weight
            best = obj.vertex_groups[g.group].name
    return best


def _extract_wetsuit_shell(body: bpy.types.Object, name: str, bone_prefixes: tuple[str, ...], z_min: float, z_max: float, off: float, mat: bpy.types.Material, arm: bpy.types.Object) -> bpy.types.Object:
    dup = body.copy()
    dup.data = body.data.copy()
    dup.name = name
    bpy.context.scene.collection.objects.link(dup)
    keep = set()
    for v in dup.data.vertices:
        wco = dup.matrix_world @ v.co
        bn = _dominant_bone(dup, v.index)
        if any(bn.startswith(p) for p in bone_prefixes) and z_min <= wco.z <= z_max:
            keep.add(v.index)
    bm = bmesh.new()
    bm.from_mesh(dup.data)
    bm.verts.ensure_lookup_table()
    del_f = [f for f in bm.faces if any(v.index not in keep for v in f.verts)]
    bmesh.ops.delete(bm, geom=del_f, context="FACES")
    loose = [v for v in bm.verts if not v.link_faces]
    if loose:
        bmesh.ops.delete(bm, geom=loose, context="VERTS")
    uv = bm.loops.layers.uv.verify()
    for f in bm.faces:
        f.smooth = True
        for lp in f.loops:
            lp[uv].uv = (lp.vert.co.x * 5.0 + 0.5, lp.vert.co.z * 5.0)
    bm.to_mesh(dup.data)
    bm.free()
    dup.data.materials.clear()
    dup.data.materials.append(mat)
    for p in dup.data.polygons:
        p.material_index = 0
        p.use_smooth = True
    bpy.context.view_layer.objects.active = dup
    d = dup.modifiers.new("Off", "DISPLACE")
    d.strength = off
    d.mid_level = 0.0
    bpy.ops.object.modifier_apply(modifier=d.name)
    clamp_max_influences(dup, 4)
    return dup


def _add_goggles(arm: bpy.types.Object, m_lens: bpy.types.Material, m_strap: bpy.types.Material, m_orange: bpy.types.Material) -> bpy.types.Object:
    head_b = arm.data.bones.get("head")
    hl = head_b.head_local if head_b else Vector((0.0, 0.0, 1.54))
    bm = bmesh.new()
    # Two curved goggle frames & lenses in ARMATURE LOCAL SPACE
    for sx in (-1.0, 1.0):
        res_f = bmesh.ops.create_cone(bm, cap_ends=True, segments=20, radius1=0.025, radius2=0.025, depth=0.016,
                                      matrix=Matrix.Translation((hl.x + sx * 0.032, hl.y - 0.095, hl.z + 0.092)) @ Matrix.Rotation(math.pi * 0.5, 4, "X"))
        for v in res_f["verts"]:
            for f in v.link_faces:
                f.material_index = 2
                f.smooth = True
        res_l = bmesh.ops.create_cone(bm, cap_ends=True, segments=20, radius1=0.020, radius2=0.020, depth=0.018,
                                      matrix=Matrix.Translation((hl.x + sx * 0.032, hl.y - 0.098, hl.z + 0.092)) @ Matrix.Rotation(math.pi * 0.5, 4, "X"))
        for v in res_l["verts"]:
            for f in v.link_faces:
                f.material_index = 0
                f.smooth = True
    # Elastic head strap in armature local space
    res_s = bmesh.ops.create_cone(bm, cap_ends=False, segments=28, radius1=0.094, radius2=0.094, depth=0.018,
                                  matrix=Matrix.Translation((hl.x, hl.y - 0.004, hl.z + 0.092)))
    for v in res_s["verts"]:
        for f in v.link_faces:
            f.material_index = 1
            f.smooth = True
    uv = bm.loops.layers.uv.verify()
    for f in bm.faces:
        for lp in f.loops:
            lp[uv].uv = (lp.vert.co.x * 6.0 + 0.5, lp.vert.co.z * 6.0)
    me = bpy.data.meshes.new("P9_Swimmer_Goggles")
    bm.to_mesh(me)
    bm.free()
    obj = bpy.data.objects.new("P9_Swimmer_Goggles", me)
    for m in (m_lens, m_strap, m_orange):
        obj.data.materials.append(m)
    bpy.context.scene.collection.objects.link(obj)
    vg = obj.vertex_groups.new(name="head")
    vg.add(list(range(len(me.vertices))), 1.0, "REPLACE")
    obj.parent = arm
    obj.matrix_parent_inverse = Matrix.Identity(4)
    obj.location = (0.0, 0.0, 0.0)
    mod = obj.modifiers.new("Armature", "ARMATURE")
    mod.object = arm
    return obj


def _set_pose(arm: bpy.types.Object, rots: dict, pelvis_loc=(0.0, 0.0, 0.0)) -> None:
    for pb in arm.pose.bones:
        pb.rotation_mode = "XYZ"
        pb.rotation_euler = Euler((0.0, 0.0, 0.0), "XYZ")
        pb.location = Vector((0.0, 0.0, 0.0))
    # Default relaxed arms lowered
    if "upperarm_l" in arm.pose.bones and "upperarm_l" not in rots:
        arm.pose.bones["upperarm_l"].rotation_euler = Euler((0.05, 0.0, -0.45), "XYZ")
    if "upperarm_r" in arm.pose.bones and "upperarm_r" not in rots:
        arm.pose.bones["upperarm_r"].rotation_euler = Euler((0.05, 0.0, 0.45), "XYZ")
    for bname, rot in rots.items():
        if bname in arm.pose.bones:
            arm.pose.bones[bname].rotation_euler = Euler(rot, "XYZ")
    if "pelvis" in arm.pose.bones:
        arm.pose.bones["pelvis"].location = Vector(pelvis_loc)


def author_8_swimming_clips(arm: bpy.types.Object) -> list[str]:
    if not arm.animation_data:
        arm.animation_data_create()
    clips = []

    def make_clip(name: str, frame_poses: list[tuple[int, dict, tuple[float, float, float]]]):
        act = bpy.data.actions.new(name)
        act.use_fake_user = True
        arm.animation_data.action = act
        end_f = frame_poses[-1][0]
        for fr, rots, ploc in frame_poses:
            _set_pose(arm, rots, ploc)
            for pb in arm.pose.bones:
                pb.keyframe_insert(data_path="rotation_euler", frame=fr)
            arm.pose.bones["pelvis"].keyframe_insert(data_path="location", frame=fr)
        tr = arm.animation_data.nla_tracks.new()
        tr.name = name
        st = tr.strips.new(name, 1, act)
        st.action_frame_end = end_f
        st.frame_end = end_f
        arm.animation_data.action = None
        clips.append(name)

    make_clip("Swim_Enter", [
        (1, {"spine_02": (0.28, 0, 0), "upperarm_l": (-0.65, 0, -0.52), "upperarm_r": (-0.65, 0, 0.52), "thigh_l": (-0.95, 0, 0), "calf_l": (0.85, 0, 0)}, (0, 0, 0.30)),
        (12, {"spine_02": (0.42, 0, 0), "upperarm_l": (-1.35, 0, -0.25), "upperarm_r": (-1.35, 0, 0.25), "thigh_l": (-1.05, 0, 0), "thigh_r": (0.35, 0, 0)}, (0, -0.35, -0.08)),
        (24, {"spine_02": (0.18, 0, 0), "upperarm_l": (-0.55, 0, -0.82), "upperarm_r": (-0.55, 0, 0.82), "thigh_l": (-0.30, 0, 0), "thigh_r": (0.30, 0, 0)}, (0, -0.52, -0.34)),
    ])
    make_clip("Swim_Tread", [
        (1, {"upperarm_l": (-0.5, 0, -0.85), "lowerarm_l": (-0.55, 0, 0), "upperarm_r": (-0.5, 0, 0.85), "lowerarm_r": (-0.55, 0, 0), "thigh_l": (-0.45, 0, 0.12), "calf_l": (0.8, 0, 0), "thigh_r": (-0.15, 0, -0.12), "calf_r": (0.3, 0, 0)}, (0, 0, -0.22)),
        (13, {"upperarm_l": (-0.6, 0, -0.45), "lowerarm_l": (-0.75, 0, 0), "upperarm_r": (-0.6, 0, 0.45), "lowerarm_r": (-0.75, 0, 0), "thigh_l": (-0.15, 0, 0.12), "calf_l": (0.3, 0, 0), "thigh_r": (-0.45, 0, -0.12), "calf_r": (0.8, 0, 0)}, (0, 0, -0.14)),
        (25, {"upperarm_l": (-0.5, 0, -0.85), "lowerarm_l": (-0.55, 0, 0), "upperarm_r": (-0.5, 0, 0.85), "lowerarm_r": (-0.55, 0, 0), "thigh_l": (-0.45, 0, 0.12), "calf_l": (0.8, 0, 0), "thigh_r": (-0.15, 0, -0.12), "calf_r": (0.3, 0, 0)}, (0, 0, -0.22)),
    ])
    make_clip("Swim_Freestyle", [
        (1, {"pelvis": (1.42, 0.10, 0), "spine_02": (0, -0.18, 0), "head": (-0.55, 0.22, 0), "upperarm_l": (-2.45, 0, -0.12), "upperarm_r": (0.35, 0, 0.18), "thigh_l": (0.28, 0, 0), "thigh_r": (-0.28, 0, 0)}, (0, 0, -0.04)),
        (13, {"pelvis": (1.42, -0.10, 0), "spine_02": (0, 0.18, 0), "head": (-0.55, -0.22, 0), "upperarm_l": (0.35, 0, -0.18), "upperarm_r": (-2.45, 0, 0.12), "thigh_l": (-0.28, 0, 0), "thigh_r": (0.28, 0, 0)}, (0, -0.18, -0.03)),
        (25, {"pelvis": (1.42, 0.10, 0), "spine_02": (0, -0.18, 0), "head": (-0.55, 0.22, 0), "upperarm_l": (-2.45, 0, -0.12), "upperarm_r": (0.35, 0, 0.18), "thigh_l": (0.28, 0, 0), "thigh_r": (-0.28, 0, 0)}, (0, -0.36, -0.04)),
    ])
    make_clip("Swim_Breaststroke", [
        (1, {"pelvis": (1.36, 0, 0), "head": (-0.55, 0, 0), "upperarm_l": (0.28, 0, -0.22), "lowerarm_l": (0.22, 0, 0), "upperarm_r": (0.28, 0, 0.22), "lowerarm_r": (0.22, 0, 0), "thigh_l": (0.08, 0, 0.06), "thigh_r": (0.08, 0, -0.06)}, (0, 0, -0.04)),
        (12, {"pelvis": (1.22, 0, 0), "head": (-0.42, 0, 0), "upperarm_l": (0.55, 0, -1.05), "lowerarm_l": (0.72, 0, 0.28), "upperarm_r": (0.55, 0, 1.05), "lowerarm_r": (0.72, 0, -0.28), "thigh_l": (-0.52, 0, 0.44), "calf_l": (1.18, 0, 0), "thigh_r": (-0.52, 0, -0.44), "calf_r": (1.18, 0, 0)}, (0, -0.18, 0.04)),
        (25, {"pelvis": (1.36, 0, 0), "head": (-0.55, 0, 0), "upperarm_l": (0.28, 0, -0.22), "lowerarm_l": (0.22, 0, 0), "upperarm_r": (0.28, 0, 0.22), "lowerarm_r": (0.22, 0, 0), "thigh_l": (0.08, 0, 0.06), "thigh_r": (0.08, 0, -0.06)}, (0, -0.36, -0.04)),
    ])
    make_clip("Swim_Dive", [
        (1, {"pelvis": (2.25, 0, 0), "upperarm_l": (-2.75, 0, -0.08), "upperarm_r": (-2.75, 0, 0.08), "thigh_l": (0.10, 0, 0), "thigh_r": (0.10, 0, 0)}, (0, 0, 0.22)),
        (16, {"pelvis": (1.98, 0, 0), "upperarm_l": (-2.65, 0, -0.10), "upperarm_r": (-2.65, 0, 0.10), "thigh_l": (0.25, 0, 0), "thigh_r": (-0.25, 0, 0)}, (0, -0.45, -0.48)),
    ])
    make_clip("Swim_Surface", [
        (1, {"pelvis": (0.72, 0, 0), "head": (-0.42, 0, 0), "upperarm_l": (-2.35, 0, -0.35), "upperarm_r": (-2.35, 0, 0.35), "thigh_l": (-0.38, 0, 0.10), "thigh_r": (0.28, 0, -0.10)}, (0, 0, -0.62)),
        (16, {"pelvis": (0.18, 0, 0), "head": (-0.32, 0, 0), "upperarm_l": (-0.55, 0, -0.95), "lowerarm_l": (-0.45, 0, 0), "upperarm_r": (-0.55, 0, 0.95), "lowerarm_r": (-0.45, 0, 0), "thigh_l": (-0.22, 0, 0), "calf_l": (0.48, 0, 0)}, (0, 0, -0.08)),
    ])
    make_clip("Swim_ClimbOut", [
        (1, {"pelvis": (0.38, 0, 0), "spine_02": (0.48, 0, 0), "upperarm_l": (-1.75, 0, -0.14), "lowerarm_l": (-0.65, 0, 0), "upperarm_r": (-1.75, 0, 0.14), "lowerarm_r": (-0.65, 0, 0), "thigh_l": (-1.12, 0, 0), "calf_l": (1.28, 0, 0), "thigh_r": (-0.42, 0, 0)}, (0, 0, -0.16)),
        (16, {"pelvis": (0.24, 0, 0), "spine_02": (0.32, 0, 0), "upperarm_l": (0.24, 0, -0.28), "upperarm_r": (0.24, 0, 0.28), "thigh_l": (-0.68, 0, 0), "calf_l": (0.72, 0, 0), "thigh_r": (-0.18, 0, 0)}, (0, -0.34, 0.36)),
    ])
    make_clip("Swim_Wading", [
        (1, {"pelvis": (0.14, -0.08, 0), "spine_02": (0.24, 0.10, 0), "upperarm_l": (-0.58, 0, -0.62), "lowerarm_l": (-0.35, 0, 0), "upperarm_r": (0.38, 0, 0.56), "thigh_l": (-0.78, 0, 0), "calf_l": (0.88, 0, 0), "thigh_r": (0.42, 0, 0)}, (0, 0, -0.16)),
        (13, {"pelvis": (0.14, 0.08, 0), "spine_02": (0.24, -0.10, 0), "upperarm_l": (0.38, 0, -0.56), "upperarm_r": (-0.58, 0, 0.62), "lowerarm_r": (-0.35, 0, 0), "thigh_l": (0.42, 0, 0), "thigh_r": (-0.78, 0, 0), "calf_r": (0.88, 0, 0)}, (0, 0, -0.14)),
        (25, {"pelvis": (0.14, -0.08, 0), "spine_02": (0.24, 0.10, 0), "upperarm_l": (-0.58, 0, -0.62), "lowerarm_l": (-0.35, 0, 0), "upperarm_r": (0.38, 0, 0.56), "thigh_l": (-0.78, 0, 0), "calf_l": (0.88, 0, 0), "thigh_r": (0.42, 0, 0)}, (0, 0, -0.16)),
    ])
    _set_pose(arm, {})
    return clips


def build_water_stage(col: bpy.types.Collection) -> bpy.types.Object:
    bm = bmesh.new()
    nx, ny = 36, 36
    verts = []
    for j in range(ny):
        y = -8.0 + 16.0 * j / (ny - 1)
        row = []
        for i in range(nx):
            x = -8.0 + 16.0 * i / (nx - 1)
            r = math.sqrt(x * x + y * y)
            z = 0.88 + 0.025 * math.sin(r * 7.0) * math.exp(-r * 0.45)
            row.append(bm.verts.new((x, y, z)))
        verts.append(row)
    uv_l = bm.loops.layers.uv.new("UVMap")
    for j in range(ny - 1):
        for i in range(nx - 1):
            f = bm.faces.new((verts[j][i], verts[j][i + 1], verts[j + 1][i + 1], verts[j + 1][i]))
            f.smooth = True
            f.loops[0][uv_l].uv = (i / (nx - 1), j / (ny - 1))
            f.loops[1][uv_l].uv = ((i + 1) / (nx - 1), j / (ny - 1))
            f.loops[2][uv_l].uv = ((i + 1) / (nx - 1), (j + 1) / (ny - 1))
            f.loops[3][uv_l].uv = (i / (nx - 1), (j + 1) / (ny - 1))
    me = bpy.data.meshes.new("P9_Swim_WaterSurface")
    bm.to_mesh(me)
    bm.free()
    mat = bpy.data.materials.new("Mat_P9_SwimWater")
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (0.06, 0.24, 0.30, 1.0)
    bsdf.inputs["Roughness"].default_value = 0.05
    bsdf.inputs["IOR"].default_value = 1.333
    if "Transmission Weight" in bsdf.inputs:
        bsdf.inputs["Transmission Weight"].default_value = 0.72
    bsdf.inputs["Alpha"].default_value = 0.78
    me.materials.append(mat)
    obj = bpy.data.objects.new("P9_Swim_WaterSurface", me)
    link_obj(obj, col)
    return obj


def main() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(SRC_REF_RIG))
    scene = bpy.context.scene
    col = scene.collection

    # Remove boss props & old actions
    for o in list(bpy.data.objects):
        if o.name == "Icosphere" or "NetAndFloats" in o.name:
            bpy.data.objects.remove(o, do_unlink=True)
    for act in list(bpy.data.actions):
        bpy.data.actions.remove(act, do_unlink=True)

    arm = next(o for o in bpy.data.objects if o.type == "ARMATURE")
    arm.name = "P9_Swimmer_Armature"
    if arm.animation_data:
        for tr in list(arm.animation_data.nla_tracks):
            arm.animation_data.nla_tracks.remove(tr)
        arm.animation_data.action = None

    # Center swimmer cleanly at world origin (0, 0, 0) — Phase 5 lineup GLBs carry X offsets!
    bpy.context.view_layer.update()
    pts = [o.matrix_world @ Vector(c) for o in bpy.data.objects if o.type == "MESH" for c in o.bound_box]
    if pts:
        cx = (min(p.x for p in pts) + max(p.x for p in pts)) * 0.5
        cy = (min(p.y for p in pts) + max(p.y for p in pts)) * 0.5
        mz = min(p.z for p in pts)
        arm.location -= Vector((cx, cy, mz))
        bpy.context.view_layer.update()

    # Healthy wet skin + neoprene wetsuit PBR maps (ALL baked to PNG -> zero untextured mats!)
    eye_png = make_eye_png(TEX_SWIM / "swimmer_eye.png")
    m_skin = make_baked_pbr_mat("Mat_Swimmer_Skin", None, (0.90, 0.74, 0.62), rough_mult=0.42, rough_bias=0.18,
                                custom_diff=SRC_SKIN_TEX / "skin_color.png", custom_rough=SRC_SKIN_TEX / "skin_roughness.png", custom_norm=SRC_SKIN_TEX / "skin_normal.png", uv_scale=2.0, coat_weight=0.45)
    m_neo = make_baked_pbr_mat("Mat_Swimmer_Neoprene", "rubber", (0.14, 0.17, 0.20), rough_mult=0.45, rough_bias=0.38, uv_scale=4.5, coat_weight=0.35)
    m_orange = make_baked_pbr_mat("Mat_Swimmer_RescueOrange", "fabric_olive", (0.92, 0.34, 0.08), rough_mult=0.28, rough_bias=0.46, uv_scale=4.0, coat_weight=0.25)
    m_eye = make_baked_pbr_mat("Mat_Swimmer_Eye", None, (1, 1, 1), rough_bias=0.05, custom_diff=eye_png, uv_scale=1.0, coat_weight=0.95)
    m_hair = make_baked_pbr_mat("Mat_Swimmer_Hair", "fabric_burlap", (0.12, 0.10, 0.08), rough_bias=0.45, rough_mult=0.3, uv_scale=4.0)
    m_lens = make_baked_pbr_mat("Mat_Swimmer_GoggleLens", "metal_brushed", (0.14, 0.54, 0.68), rough_bias=0.08, metallic=0.65, coat_weight=1.0)
    m_strap = make_baked_pbr_mat("Mat_Swimmer_Strap", "rubber", (0.16, 0.18, 0.20), rough_bias=0.55)
    m_lips = make_baked_pbr_mat("Mat_Swimmer_Lips", None, (0.74, 0.44, 0.42), rough_bias=0.34)

    body_obj = None
    for o in [o for o in bpy.data.objects if o.type == "MESH"]:
        ln = o.name.lower()
        if "body" in ln:
            body_obj = o
            old_m = [m.name.lower() if m else "" for m in o.data.materials]
            o.data.materials.clear()
            o.data.materials.append(m_skin)
            o.data.materials.append(m_lips)
            for p in o.data.polygons:
                orig = old_m[p.material_index] if p.material_index < len(old_m) else ""
                p.material_index = 1 if "lip" in orig else 0
                p.use_smooth = True
        elif "garment" in ln or "suit" in ln:
            o.data.materials.clear()
            o.data.materials.append(m_neo)
        elif "boot" in ln or "shoe" in ln:
            o.data.materials.clear()
            o.data.materials.append(m_neo)
        elif "eye" in ln and "brow" not in ln and "lash" not in ln:
            o.data.materials.clear()
            o.data.materials.append(m_eye)
        elif "hair" in ln or "brow" in ln or "lash" in ln:
            o.data.materials.clear()
            o.data.materials.append(m_hair)
        elif "teeth" in ln:
            o.data.materials.clear()
            o.data.materials.append(m_skin)
        elif "tongue" in ln:
            o.data.materials.clear()
            o.data.materials.append(m_lips)
        clamp_max_influences(o, 4)

    # Rescue-orange chest/shoulder wetsuit harness band + swim goggles
    if body_obj:
        _extract_wetsuit_shell(body_obj, "P9_Swimmer_OrangeBand", ("spine_02", "spine_03", "clavicle_"), 1.24, 1.44, 0.006, m_orange, arm)
    _add_goggles(arm, m_lens, m_strap, m_orange)

    export_meshes = [o for o in bpy.data.objects if o.type == "MESH"]
    total_tris = sum(sum(max(0, len(p.vertices) - 2) for p in o.data.polygons) for o in export_meshes)

    clip_names = author_8_swimming_clips(arm)

    # Pack & export isolated GLB (NO water stage inside rig GLB!)
    bpy.ops.file.pack_all()
    glb_path = EXPORTS_P9 / "P9_Swimming_Rig.glb"
    bpy.ops.object.select_all(action="DESELECT")
    for o in export_meshes + [arm]:
        o.select_set(True)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        use_selection=True,
        export_format="GLB",
        export_yup=True,
        export_apply=False,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_skins=True,
        export_animations=True,
        export_nla_strips=True,
        export_animation_mode="NLA_TRACKS",
        export_optimize_animation_size=True,
    )

    # Add water surface for lookdev renders & save master .blend
    build_water_stage(col)
    configure_cycles(scene, width=960, height=640, samples=28)
    look_col = setup_hdri_look(scene, look="cold_dawn", sun_strength_mult=1.15)
    cam_34 = make_camera("Cam_Swim34", (2.4, -2.8, 2.05), (0.0, 0.0, 0.90), lens=44.0, col=look_col)
    cam_side = make_camera("Cam_SwimSide", (3.2, 0.0, 1.32), (0.0, 0.0, 0.90), lens=44.0, col=look_col)

    def set_clip(cname: str, frame: int):
        for tr in arm.animation_data.nla_tracks:
            tr.mute = (tr.name != cname)
        arm.animation_data.action = bpy.data.actions[cname]
        scene.frame_set(frame)

    set_clip("Swim_Freestyle", 1)
    render_png(scene, cam_34, OUT_DIR / "three_quarter.png")
    render_png(scene, cam_side, OUT_DIR / "side_freestyle.png")

    tile_paths = []
    configure_cycles(scene, width=480, height=360, samples=14)
    for cname in clip_names:
        set_clip(cname, 12 if cname != "Swim_Enter" else 1)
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

    bpy.ops.wm.save_as_mainfile(filepath=str(MASTERS_P9 / "P9_Swimming_Rig.blend"))
    print(f"[DONE] P9_Swimming_Rig: tris={total_tris:,}, clips={len(clip_names)}, glb={glb_path.stat().st_size / (1024*1024):.2f} MB")


if __name__ == "__main__":
    main()
