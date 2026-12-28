#!/usr/bin/env python3
"""Rebuild Phase 4 West Road Core Cast (Inez, Deni, LadderWorker) using REAL CC0 MakeHuman
anatomical bodies, heads, hands, fingers, hair, eyes, eyebrows, eyelashes, teeth, clothes,
and shoes extracted from Phase 5 exports — restored to CLEAN LIVING HUMAN PBR skin & eyes!

Replaces capsule/sphere proxies with 35k-65k+ tri anatomical characters, distinct role props
(scarf/strap/badge for Inez, utility vest/belt/pouches for Deni, hard hat/harness/radio for
LadderWorker), <=4 bone influences, 3 isolated animations each (Idle, Walk, Talk_Gesture),
isolated GLBs, master .blend, and PROPERLY FRONT-FACING studio renders!
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Euler, Matrix, Vector

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT / "blender" / "pipeline"))
sys.path.insert(0, str(REPO_ROOT / "blender" / "scripts" / "phase02_hands"))

from p12_core import configure_cycles, setup_lookdev
from p12_render import make_contact_sheet, render_view
from rebuild_fps_arms_anatomical import clamp_max_influences, make_baked_pbr_mat

EXPORTS_P5 = REPO_ROOT / "blender" / "exports"
EXPORTS_P4 = REPO_ROOT / "blender" / "exports" / "phase04"
MASTERS_P4 = REPO_ROOT / "blender" / "masters" / "phase04"
RENDERS_P4 = REPO_ROOT / "blender" / "renders" / "phase04" / "P4_WestRoad_Cast"
TEX_P1 = REPO_ROOT / "blender" / "textures" / "phase01"
TEX_P4 = REPO_ROOT / "blender" / "textures" / "phase04"
MANIFEST_PATH = REPO_ROOT / "blender" / "manifests" / "phase04_westroad_cast.json"

for d in (EXPORTS_P4, MASTERS_P4, RENDERS_P4, TEX_P4):
    d.mkdir(parents=True, exist_ok=True)


def make_living_eye_texture(path: Path, iris_rgb: tuple[int, int, int] = (72, 48, 32)) -> Path:
    """Create a realistic healthy living human eyeball texture matching MakeHuman eye UVs."""
    from PIL import Image, ImageDraw
    sz = 256
    im = Image.new("RGB", (sz, sz), (235, 228, 222))  # natural warm sclera
    dr = ImageDraw.Draw(im)
    cx, cy = sz // 2, sz // 2
    # Subtle sclera corner tint
    for r in range(126, 60, -4):
        t = (r - 60) / 66.0
        c = (int(235 - t * 28), int(228 - t * 38), int(222 - t * 42))
        dr.ellipse((cx - r, cy - r, cx + r, cy + r), outline=c, width=5)
    # Limbal ring + iris
    dr.ellipse((cx - 48, cy - 48, cx + 48, cy + 48), fill=(36, 28, 24))
    dr.ellipse((cx - 43, cy - 43, cx + 43, cy + 43), fill=iris_rgb)
    # Inner radial iris highlight
    hi = (min(255, iris_rgb[0] + 35), min(255, iris_rgb[1] + 28), min(255, iris_rgb[2] + 18))
    dr.ellipse((cx - 32, cy - 32, cx + 32, cy + 32), outline=hi, width=6)
    # Pupil
    dr.ellipse((cx - 18, cy - 18, cx + 18, cy + 18), fill=(12, 12, 14))
    im.save(path)
    return path


def _add_prop_box(name: str, size: tuple[float, float, float], offset_from_bone: tuple[float, float, float], rot: tuple[float, float, float], mat: bpy.types.Material, bone_name: str, arm: bpy.types.Object, bevel: float = 0.006) -> bpy.types.Object:
    b = arm.data.bones.get(bone_name)
    bl = b.head_local if b else Vector((0.0, 0.0, 0.0))
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Diagonal((*size, 1.0)))
    bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, segments=2, affect="EDGES", clamp_overlap=True)
    xf = Matrix.Translation(bl + Vector(offset_from_bone)) @ Euler(rot, "XYZ").to_matrix().to_4x4()
    bmesh.ops.transform(bm, matrix=xf, verts=bm.verts)
    uv = bm.loops.layers.uv.verify()
    for f in bm.faces:
        f.smooth = True
        for lp in f.loops:
            lp[uv].uv = (lp.vert.co.x * 4.0 + 0.5, lp.vert.co.z * 4.0 + 0.5)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    obj = bpy.data.objects.new(name, me)
    obj.data.materials.append(mat)
    bpy.context.scene.collection.objects.link(obj)
    vg = obj.vertex_groups.new(name=bone_name)
    vg.add(list(range(len(me.vertices))), 1.0, "REPLACE")
    obj.parent = arm
    obj.matrix_parent_inverse = Matrix.Identity(4)
    obj.location = (0.0, 0.0, 0.0)
    mod = obj.modifiers.new("Armature", "ARMATURE")
    mod.object = arm
    return obj


def _add_prop_torus_or_shell(name: str, offset_from_bone: tuple[float, float, float], scale: tuple[float, float, float], mat: bpy.types.Material, bone_name: str, arm: bpy.types.Object, half_dome: bool = False) -> bpy.types.Object:
    b = arm.data.bones.get(bone_name)
    bl = b.head_local if b else Vector((0.0, 0.0, 0.0))
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=28, v_segments=16, radius=1.0)
    if half_dome:
        del_v = [v for v in bm.verts if v.co.z < -0.05]
        bmesh.ops.delete(bm, geom=del_v, context="VERTS")
    bmesh.ops.scale(bm, vec=scale, verts=bm.verts)
    bmesh.ops.translate(bm, vec=bl + Vector(offset_from_bone), verts=bm.verts)
    uv = bm.loops.layers.uv.verify()
    for f in bm.faces:
        f.smooth = True
        for lp in f.loops:
            lp[uv].uv = (lp.vert.co.x * 3.0 + 0.5, lp.vert.co.y * 3.0 + 0.5)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    obj = bpy.data.objects.new(name, me)
    obj.data.materials.append(mat)
    bpy.context.scene.collection.objects.link(obj)
    bpy.context.view_layer.update()
    if half_dome:
        sol = obj.modifiers.new("Solidify", "SOLIDIFY")
        sol.thickness = 0.008
        bpy.context.view_layer.objects.active = obj
        bpy.ops.object.modifier_apply(modifier=sol.name)
    vg = obj.vertex_groups.new(name=bone_name)
    vg.add(list(range(len(me.vertices))), 1.0, "REPLACE")
    obj.parent = arm
    obj.matrix_parent_inverse = Matrix.Identity(4)
    mod = obj.modifiers.new("Armature", "ARMATURE")
    mod.object = arm
    return obj


def _dominant_bone(obj: bpy.types.Object, v_idx: int) -> str:
    best_name, best_w = "", 0.0
    for g in obj.data.vertices[v_idx].groups:
        if g.weight > best_w:
            best_w = g.weight
            best_name = obj.vertex_groups[g.group].name
    return best_name


def _make_fitted_garment_band(src_body: bpy.types.Object, name: str, bone_prefixes: tuple[str, ...], z_min: float, z_max: float, offset_m: float, thickness_m: float, mat: bpy.types.Material, arm: bpy.types.Object) -> bpy.types.Object:
    dup = src_body.copy()
    dup.data = src_body.data.copy()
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
    to_del = [f for f in bm.faces if any(v.index not in keep for v in f.verts)]
    bmesh.ops.delete(bm, geom=to_del, context="FACES")
    loose = [v for v in bm.verts if not v.link_faces]
    if loose:
        bmesh.ops.delete(bm, geom=loose, context="VERTS")
    uv = bm.loops.layers.uv.verify()
    for f in bm.faces:
        f.smooth = True
        for lp in f.loops:
            lp[uv].uv = (lp.vert.co.x * 3.5 + 0.5, lp.vert.co.z * 3.5)
    bm.to_mesh(dup.data)
    bm.free()

    dup.data.materials.clear()
    dup.data.materials.append(mat)
    for p in dup.data.polygons:
        p.material_index = 0
        p.use_smooth = True
    bpy.context.view_layer.objects.active = dup
    d = dup.modifiers.new("Off", "DISPLACE")
    d.strength = offset_m
    d.mid_level = 0.0
    bpy.ops.object.modifier_apply(modifier=d.name)
    s = dup.modifiers.new("Sol", "SOLIDIFY")
    s.thickness = thickness_m
    s.offset = 1.0
    bpy.ops.object.modifier_apply(modifier=s.name)
    clamp_max_influences(dup, 4)
    return dup


def _author_3_clips(arm: bpy.types.Object, prefix: str) -> list[str]:
    if not arm.animation_data:
        arm.animation_data_create()
    for pb in arm.pose.bones:
        pb.rotation_mode = "XYZ"
        pb.rotation_euler = (0.0, 0.0, 0.0)
        pb.location = (0.0, 0.0, 0.0)

    def r(bname: str, rx: float, ry: float, rz: float):
        pb = arm.pose.bones.get(bname)
        if pb:
            pb.rotation_euler = (math.radians(rx), math.radians(ry), math.radians(rz))

    # Relaxed living neutral standing stance (A-pose arms lowered neatly to sides!)
    def set_natural_stance():
        for pb in arm.pose.bones:
            pb.rotation_euler = (0.0, 0.0, 0.0)
        r("upperarm_l", 4, 0, -28)
        r("upperarm_r", 4, 0, 28)
        r("lowerarm_l", -10, 0, -6)
        r("lowerarm_r", -10, 0, 6)
        for side in ("l", "r"):
            for fn, b in (("index", 14), ("middle", 20), ("ring", 26), ("pinky", 30)):
                r(f"{fn}_01_{side}", b, 0, 0)
                r(f"{fn}_02_{side}", b + 10, 0, 0)

    set_natural_stance()
    base = {pb.name: tuple(pb.rotation_euler) for pb in arm.pose.bones}

    specs = [
        (f"{prefix}_Idle", 60, {
            1: {},
            30: {"spine_02": (2.2, 0, 0), "head": (-1.5, 0, 3.0), "upperarm_l": (2, 0, -1), "upperarm_r": (-1, 0, 1)},
            60: {},
        }),
        (f"{prefix}_Walk", 32, {
            1: {"pelvis": (0, 3, 0), "spine_02": (2, -5, 0), "thigh_l": (22, 0, 0), "calf_l": (-8, 0, 0), "thigh_r": (-20, 0, 0), "calf_r": (-6, 0, 0), "upperarm_l": (-18, 0, 0), "upperarm_r": (18, 0, 0)},
            9: {"thigh_l": (6, 0, 0), "calf_l": (-22, 0, 0), "thigh_r": (4, 0, 0), "calf_r": (-10, 0, 0)},
            17: {"pelvis": (0, -3, 0), "spine_02": (2, 5, 0), "thigh_l": (-20, 0, 0), "calf_l": (-6, 0, 0), "thigh_r": (22, 0, 0), "calf_r": (-8, 0, 0), "upperarm_l": (18, 0, 0), "upperarm_r": (-18, 0, 0)},
            25: {"thigh_l": (4, 0, 0), "calf_l": (-10, 0, 0), "thigh_r": (6, 0, 0), "calf_r": (-22, 0, 0)},
            32: {"pelvis": (0, 3, 0), "spine_02": (2, -5, 0), "thigh_l": (22, 0, 0), "calf_l": (-8, 0, 0), "thigh_r": (-20, 0, 0), "calf_r": (-6, 0, 0), "upperarm_l": (-18, 0, 0), "upperarm_r": (18, 0, 0)},
        }),
        (f"{prefix}_Talk_Gesture", 48, {
            1: {},
            14: {"spine_02": (3, 4, 0), "head": (-4, 8, 0), "upperarm_r": (-34, -14, -14), "lowerarm_r": (-52, 16, 0), "upperarm_l": (-10, 6, 4)},
            28: {"spine_02": (2, -3, 0), "head": (3, -6, 0), "upperarm_r": (-26, -8, -8), "lowerarm_r": (-38, 12, 0)},
            48: {},
        }),
    ]

    created = []
    for cname, end_f, kf in specs:
        act = bpy.data.actions.new(cname)
        act.use_fake_user = True
        arm.animation_data.action = act
        for f, deltas in kf.items():
            for pb in arm.pose.bones:
                br = base[pb.name]
                d = deltas.get(pb.name, (0, 0, 0))
                pb.rotation_euler = (br[0] + math.radians(d[0]), br[1] + math.radians(d[1]), br[2] + math.radians(d[2]))
                pb.keyframe_insert(data_path="rotation_euler", frame=f)
        tr = arm.animation_data.nla_tracks.new()
        tr.name = cname
        st = tr.strips.new(cname, 1, act)
        st.action_frame_end = end_f
        st.frame_end = end_f
        arm.animation_data.action = None
        created.append(cname)
    set_natural_stance()
    return created


CHARACTERS = [
    {
        "id": "P4_Inez",
        "src_glb": "p5_boss_b02_netmother.glb",
        "role": "inez",
        "skin_tint": (0.88, 0.72, 0.60),
        "iris": (68, 46, 28),
        "hair_tint": (0.14, 0.11, 0.09),
        "garment_folder": "fabric_olive",
        "garment_tint": (0.34, 0.44, 0.24),
        "accent_folder": "fabric_burlap",
        "accent_tint": (0.98, 0.36, 0.06),
    },
    {
        "id": "P4_Deni",
        "src_glb": "p5_inf01_walker.glb",
        "role": "deni",
        "skin_tint": (0.82, 0.64, 0.52),
        "iris": (58, 66, 48),
        "hair_tint": (0.18, 0.14, 0.11),
        "garment_folder": "fabric_denim",
        "garment_tint": (0.28, 0.32, 0.36),
        "accent_folder": "fabric_olive",
        "accent_tint": (0.98, 0.34, 0.06),
    },
    {
        "id": "P4_LadderWorker",
        "src_glb": "p5_inf05_wader.glb",
        "role": "worker",
        "skin_tint": (0.76, 0.58, 0.46),
        "iris": (48, 56, 68),
        "hair_tint": (0.20, 0.16, 0.12),
        "garment_folder": "fabric_denim",
        "garment_tint": (0.24, 0.32, 0.34),
        "accent_folder": "painted_metal",
        "accent_tint": (0.98, 0.32, 0.05),
    },
]


def build_and_export_character(cfg: dict) -> dict:
    cid = cfg["id"]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(EXPORTS_P5 / cfg["src_glb"]))

    # Remove unwanted helper / boss props / actions
    for o in list(bpy.data.objects):
        if o.name == "Icosphere" or "NetAndFloats" in o.name:
            bpy.data.objects.remove(o, do_unlink=True)
    for act in list(bpy.data.actions):
        bpy.data.actions.remove(act, do_unlink=True)

    arm = next(o for o in bpy.data.objects if o.type == "ARMATURE")
    arm.name = f"ARM_{cid}"
    if arm.animation_data:
        for tr in list(arm.animation_data.nla_tracks):
            arm.animation_data.nla_tracks.remove(tr)
        arm.animation_data.action = None

    # Center imported Phase 5 character strictly at world origin (0, 0, 0) BEFORE adding props or exporting!
    bpy.context.view_layer.update()
    pts_init = [o.matrix_world @ Vector(c) for o in bpy.data.objects if o.type == "MESH" and o.name != "Icosphere" for c in o.bound_box]
    if pts_init:
        cx = (min(p.x for p in pts_init) + max(p.x for p in pts_init)) * 0.5
        cy = (min(p.y for p in pts_init) + max(p.y for p in pts_init)) * 0.5
        mz = min(p.z for p in pts_init)
        arm.location -= Vector((cx, cy, mz))
        bpy.context.view_layer.update()

    # Create healthy living materials
    eye_png = make_living_eye_texture(TEX_P4 / f"{cid}_eye.png", cfg["iris"])
    m_skin = make_baked_pbr_mat(f"M_{cid}_Skin", None, cfg["skin_tint"], rough_mult=0.58, rough_bias=0.26, normal_str=0.65,
                                custom_diff=TEX_P1 / "skin_color.png", custom_rough=TEX_P1 / "skin_roughness.png", custom_norm=TEX_P1 / "skin_normal.png", uv_scale=2.0)
    m_lips = make_baked_pbr_mat(f"M_{cid}_Lips", None, (0.76, 0.44, 0.42), rough_bias=0.38)
    m_nails = make_baked_pbr_mat(f"M_{cid}_Nails", None, (0.86, 0.72, 0.68), rough_bias=0.28, coat_weight=0.35)
    m_eye = make_baked_pbr_mat(f"M_{cid}_Eye", None, (1, 1, 1), rough_bias=0.06, custom_diff=eye_png, uv_scale=1.0, coat_weight=0.95)
    m_hair = make_baked_pbr_mat(f"M_{cid}_Hair", "fabric_burlap", cfg["hair_tint"], rough_bias=0.58, rough_mult=0.35, uv_scale=4.0)
    m_garment = make_baked_pbr_mat(f"M_{cid}_Garment", cfg["garment_folder"], cfg["garment_tint"], rough_mult=0.25, rough_bias=0.72, uv_scale=3.2)
    m_shoes = make_baked_pbr_mat(f"M_{cid}_Boots", "leather_dark", (0.28, 0.22, 0.18), rough_mult=0.42, rough_bias=0.44, uv_scale=3.0)
    m_accent = make_baked_pbr_mat(f"M_{cid}_Accent", cfg["accent_folder"], cfg["accent_tint"], rough_mult=0.25, rough_bias=0.64, uv_scale=3.0)
    m_metal = make_baked_pbr_mat(f"M_{cid}_Metal", "metal_brushed", (0.72, 0.68, 0.56), rough_bias=0.30, metallic=0.88, uv_scale=3.0)
    m_leather = make_baked_pbr_mat(f"M_{cid}_Leather", "leather_dark", (0.26, 0.20, 0.16), rough_mult=0.40, rough_bias=0.48, uv_scale=3.5)

    # Re-assign clean living materials to all imported MakeHuman meshes
    body_obj = None
    garment_obj = None
    meshes = [o for o in bpy.data.objects if o.type == "MESH"]
    for o in meshes:
        ln = o.name.lower()
        if "body" in ln:
            body_obj = o
            old_m = [m.name.lower() if m else "" for m in o.data.materials]
            o.data.materials.clear()
            for m in (m_skin, m_lips, m_nails):
                o.data.materials.append(m)
            for p in o.data.polygons:
                orig = old_m[p.material_index] if p.material_index < len(old_m) else ""
                p.material_index = 1 if "lip" in orig else (2 if "nail" in orig else 0)
                p.use_smooth = True
        elif "eye" in ln and "brow" not in ln and "lash" not in ln:
            # Keep original UV-aligned MakeHuman eye texture (just boost healthy crisp brightness!)
            for m in o.data.materials:
                if m and m.use_nodes:
                    bsdf = m.node_tree.nodes.get("Principled BSDF")
                    if bsdf and "Coat Weight" in bsdf.inputs:
                        bsdf.inputs["Coat Weight"].default_value = 0.95
                        bsdf.inputs["Coat Roughness"].default_value = 0.04
        elif "hair" in ln or "brow" in ln or "lash" in ln:
            o.data.materials.clear()
            o.data.materials.append(m_hair)
        elif "garment" in ln or "suit" in ln:
            garment_obj = o
            o.data.materials.clear()
            o.data.materials.append(m_garment)
        elif "boot" in ln or "shoe" in ln:
            o.data.materials.clear()
            o.data.materials.append(m_shoes)
        elif "teeth" in ln:
            o.data.materials.clear()
            o.data.materials.append(m_nails)
        elif "tongue" in ln:
            o.data.materials.clear()
            o.data.materials.append(m_lips)
        clamp_max_influences(o, 4)
        o.name = f"{cid}_{o.name.split('_')[-2]}_{o.name.split('_')[-1]}" if "_" in o.name else f"{cid}_{o.name}"

    shell_src = garment_obj or body_obj
    # Add fitted role-specific storytelling gear anchored in ARMATURE LOCAL SPACE directly to each bone!
    if shell_src is not None:
        if cfg["role"] == "inez":
            _make_fitted_garment_band(body_obj or shell_src, f"{cid}_Scarf", ("neck_", "clavicle_", "spine_03"), 1.36, 1.54, 0.011, 0.008, m_accent, arm)
            _add_prop_box(f"{cid}_Strap", (0.040, 0.23, 0.36), (0.01, -0.02, 0.08), (0.0, 0.56, 0.0), m_leather, "spine_02", arm, 0.006)
            _add_prop_box(f"{cid}_Badge", (0.056, 0.012, 0.038), (-0.085, -0.115, 0.14), (0.0, 0.0, 0.0), m_metal, "spine_03", arm, 0.003)
        elif cfg["role"] == "deni":
            _make_fitted_garment_band(shell_src, f"{cid}_UtilityVest", ("spine_01", "spine_02", "spine_03"), 1.06, 1.43, 0.012, 0.006, m_accent, arm)
            _make_fitted_garment_band(shell_src, f"{cid}_ToolBelt", ("pelvis", "spine_01"), 0.88, 1.02, 0.014, 0.008, m_leather, arm)
            _add_prop_box(f"{cid}_PouchL", (0.06, 0.085, 0.11), (-0.175, -0.04, 0.01), (0, 0, 0), m_leather, "pelvis", arm, 0.008)
            _add_prop_box(f"{cid}_PouchR", (0.06, 0.085, 0.11), (0.175, -0.04, 0.01), (0, 0, 0), m_leather, "pelvis", arm, 0.008)
        else:  # worker
            _add_prop_torus_or_shell(f"{cid}_HardHat", (0.0, 0.0, 0.135), (0.106, 0.118, 0.105), m_accent, "head", arm, half_dome=True)
            _add_prop_box(f"{cid}_HardHatBrim", (0.21, 0.25, 0.014), (0.0, -0.018, 0.130), (0.08, 0, 0), m_accent, "head", arm, 0.004)
            _make_fitted_garment_band(shell_src, f"{cid}_HarnessBand", ("spine_01", "spine_02", "spine_03"), 1.05, 1.40, 0.012, 0.005, m_leather, arm)
            _add_prop_box(f"{cid}_Radio", (0.048, 0.032, 0.095), (-0.115, -0.115, 0.14), (0, 0, 0), m_leather, "spine_03", arm, 0.005)
            _add_prop_box(f"{cid}_RadioAnt", (0.008, 0.008, 0.085), (-0.130, -0.115, 0.22), (0, 0, 0), m_metal, "spine_03", arm, 0.002)

    # Author 3 clean isolated clips
    clips = _author_3_clips(arm, cid)

    all_meshes = [o for o in bpy.data.objects if o.type == "MESH"]
    total_tris = sum(sum(max(0, len(p.vertices) - 2) for p in o.data.polygons) for o in all_meshes)

    bpy.ops.file.pack_all()
    glb_path = EXPORTS_P4 / f"{cid}.glb"
    bpy.ops.object.select_all(action="DESELECT")
    for o in all_meshes + [arm]:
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
    print(f"[EXPORTED] {cid}: tris={total_tris:,}, clips={clips}, size={glb_path.stat().st_size / (1024*1024):.2f} MB")
    return {"id": cid, "glb": str(glb_path.relative_to(REPO_ROOT)), "tris": total_tris, "clips": clips, "size_mb": round(glb_path.stat().st_size / (1024 * 1024), 2)}


def render_combined_lineup(manifest: list[dict]) -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    x_offsets = [-1.0, 0.0, 1.0]
    for cfg, ox in zip(CHARACTERS, x_offsets):
        glb = EXPORTS_P4 / f"{cfg['id']}.glb"
        before = set(bpy.data.objects)
        bpy.ops.import_scene.gltf(filepath=str(glb))
        new_objs = [o for o in bpy.data.objects if o not in before]
        for o in new_objs:
            if o.parent is None and o.type == "ARMATURE":
                o.location.x = ox

    # Ground plane
    bm = bmesh.new()
    bmesh.ops.create_grid(bm, x_segments=1, y_segments=1, size=14.0)
    me = bpy.data.meshes.new("StudioGround")
    bm.to_mesh(me)
    bm.free()
    g = bpy.data.objects.new("StudioGround", me)
    mg = bpy.data.materials.new("GroundMat")
    mg.use_nodes = True
    bsdf = mg.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Base Color"].default_value = (0.28, 0.29, 0.30, 1.0)
    bsdf.inputs["Roughness"].default_value = 0.85
    g.data.materials.append(mg)
    scene.collection.objects.link(g)

    configure_cycles(scene, samples=24)
    setup_lookdev(scene, "overcast")

    render_view(scene, RENDERS_P4 / "lineup_front.png", cam_loc=(0.0, -3.95, 1.15), target=(0.0, 0.0, 0.92), lens=40.0, width=1024, height=576, samples=24)
    render_view(scene, RENDERS_P4 / "lineup_3quarter.png", cam_loc=(2.55, -3.10, 1.28), target=(0.0, 0.0, 0.92), lens=40.0, width=1024, height=576, samples=24)
    render_view(scene, RENDERS_P4 / "lineup_back.png", cam_loc=(0.0, 3.95, 1.15), target=(0.0, 0.0, 0.92), lens=40.0, width=1024, height=576, samples=24)
    render_view(scene, RENDERS_P4 / "faces_closeup.png", cam_loc=(0.0, -2.55, 1.56), target=(0.0, 0.0, 1.48), lens=42.0, width=1024, height=576, samples=32)

    make_contact_sheet(
        [
            ("LINEUP FRONT (ANATOMICAL)", RENDERS_P4 / "lineup_front.png"),
            ("LINEUP 3/4", RENDERS_P4 / "lineup_3quarter.png"),
            ("LINEUP BACK", RENDERS_P4 / "lineup_back.png"),
            ("FACES CLOSEUP", RENDERS_P4 / "faces_closeup.png"),
        ],
        RENDERS_P4 / "phase04_contact_sheet.png",
        cols=2,
        tile_w=640,
        tile_h=360,
        title="PHASE 4 — West Road Core Cast (Upgraded Anatomical CC0 MakeHuman + Living PBR)",
    )
    bpy.ops.wm.save_as_mainfile(filepath=str(MASTERS_P4 / "P4_WestRoad_Cast.blend"))
    MANIFEST_PATH.write_text(json.dumps(manifest, indent=2), encoding="utf-8")


def main() -> None:
    manifest = [build_and_export_character(c) for c in CHARACTERS]
    render_combined_lineup(manifest)
    print("[DONE] Phase 4 Anatomical Cast complete!")


if __name__ == "__main__":
    main()
