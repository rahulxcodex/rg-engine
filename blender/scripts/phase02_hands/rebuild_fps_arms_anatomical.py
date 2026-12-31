#!/usr/bin/env python3
"""Rebuild Phase 2 FPS Arms (V1-V4) from REAL CC0 MakeHuman anatomical forearms, hands,
fingers, and fingernails extracted from p5_inf01_walker.glb.

Replaces tube-finger procedural arms with true anatomical topology, fitted glove/sleeve
shells generated via solidify + smooth normal offsets (hugging real knuckles/wrists/fingers),
healthy living skin PBR maps, matte calibrated fabrics/leather, Subdivision to ~30k-45k tris,
32+ articulated arm/hand/finger bones (<=4 influences), 8 FPS animations, isolated GLBs,
and clean Cycles lookdev renders.

Usage:
  blender -b --factory-startup --python-exit-code 1 -P blender/scripts/phase02_hands/rebuild_fps_arms_anatomical.py -- [V1|V2|V3|V4|all]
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

from p12_core import configure_cycles, setup_lookdev
from p12_render import make_contact_sheet, render_view

SOURCE_GLB = REPO_ROOT / "blender" / "exports" / "p5_inf01_walker.glb"
MASTERS_DIR = REPO_ROOT / "blender" / "masters" / "phase02_hands"
EXPORTS_DIR = REPO_ROOT / "blender" / "exports" / "phase02_hands"
RENDERS_DIR = REPO_ROOT / "blender" / "renders" / "phase02_hands"
TEX_CC0 = REPO_ROOT / "blender" / "textures" / "cc0"
TEX_P1 = REPO_ROOT / "blender" / "textures" / "phase01"
TEX_P2 = REPO_ROOT / "blender" / "textures" / "phase02"
TEX_BAKED = REPO_ROOT / "blender" / "textures" / "phase02" / "arms_anat_baked"
TEX_BAKED.mkdir(parents=True, exist_ok=True)

KEEP_BONE_KEYS = (
    "clavicle_", "upperarm_", "lowerarm_", "hand_",
    "thumb_", "index_", "middle_", "ring_", "pinky_",
)
ARM_SLEEVE_KEYS = ("upperarm_", "lowerarm_")
HAND_KEYS = ("hand_", "thumb_", "index_", "middle_", "ring_", "pinky_")
DISTAL_TIP_KEYS = ("thumb_03_", "index_03_", "middle_03_", "ring_03_", "pinky_03_")


def is_arm_bone(name: str) -> bool:
    return any(name.startswith(k) for k in KEEP_BONE_KEYS)


def _find_cc0(folder: str, keys: tuple[str, ...]) -> Path | None:
    d = TEX_CC0 / folder
    if not d.exists():
        return None
    for p in sorted(d.glob("*")):
        low = p.name.lower()
        if p.suffix.lower() in (".png", ".jpg", ".jpeg") and any(k in low for k in keys):
            return p
    return None


def make_baked_pbr_mat(
    name: str,
    folder: str | None,
    tint: tuple[float, float, float],
    rough_mult: float = 1.0,
    rough_bias: float = 0.0,
    metallic: float = 0.0,
    normal_str: float = 0.85,
    custom_diff: Path | None = None,
    custom_rough: Path | None = None,
    custom_norm: Path | None = None,
    uv_scale: float = 3.0,
    coat_weight: float = 0.0,
) -> bpy.types.Material:
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    nt = mat.node_tree
    nt.nodes.clear()
    out = nt.nodes.new("ShaderNodeOutputMaterial")
    bsdf = nt.nodes.new("ShaderNodeBsdfPrincipled")
    nt.links.new(bsdf.outputs["BSDF"], out.inputs["Surface"])

    diff_p = custom_diff or (_find_cc0(folder, ("color", "diff", "albedo")) if folder else None)
    rough_p = custom_rough or (_find_cc0(folder, ("rough",)) if folder else None)
    norm_p = custom_norm or (_find_cc0(folder, ("normalgl", "nor_gl", "normal")) if folder else None)

    safe = name.replace(".", "_")
    tex_coord = nt.nodes.new("ShaderNodeTexCoord")
    mapping = nt.nodes.new("ShaderNodeMapping")
    mapping.inputs["Scale"].default_value = (uv_scale, uv_scale, 1.0)
    nt.links.new(tex_coord.outputs["UV"], mapping.inputs["Vector"])

    # Bake tinted diffuse to PNG so glTF 2.0 exports exact albedo
    if diff_p and diff_p.exists():
        im = bpy.data.images.load(str(diff_p), check_existing=True)
        cp = im.copy()
        w, h = min(512, cp.size[0]), min(512, cp.size[1])
        if cp.size[0] != w or cp.size[1] != h:
            cp.scale(w, h)
        arr = np.array(cp.pixels[:], dtype=np.float32).reshape((h, w, 4))
        arr[:, :, 0] = np.clip(arr[:, :, 0] * tint[0], 0.0, 1.0)
        arr[:, :, 1] = np.clip(arr[:, :, 1] * tint[1], 0.0, 1.0)
        arr[:, :, 2] = np.clip(arr[:, :, 2] * tint[2], 0.0, 1.0)
        cp.pixels[:] = arr.ravel().tolist()
        out_diff = TEX_BAKED / f"{safe}_diff.png"
        cp.filepath_raw = str(out_diff)
        cp.file_format = "PNG"
        cp.save()
        cp.pack()
        tex_d = nt.nodes.new("ShaderNodeTexImage")
        tex_d.image = cp
        nt.links.new(mapping.outputs["Vector"], tex_d.inputs["Vector"])
        nt.links.new(tex_d.outputs["Color"], bsdf.inputs["Base Color"])
    else:
        sz = 128
        arr = np.ones((sz, sz, 4), dtype=np.float32)
        arr[:, :, :3] = tint
        im = bpy.data.images.new(f"{safe}_diff", sz, sz, alpha=True)
        im.pixels[:] = arr.ravel().tolist()
        out_diff = TEX_BAKED / f"{safe}_diff.png"
        im.filepath_raw = str(out_diff)
        im.file_format = "PNG"
        im.save()
        im.pack()
        tex_d = nt.nodes.new("ShaderNodeTexImage")
        tex_d.image = im
        nt.links.new(tex_d.outputs["Color"], bsdf.inputs["Base Color"])

    if rough_p and rough_p.exists():
        im = bpy.data.images.load(str(rough_p), check_existing=True)
        cp = im.copy()
        cp.colorspace_settings.name = "Non-Color"
        w, h = min(512, cp.size[0]), min(512, cp.size[1])
        if cp.size[0] != w or cp.size[1] != h:
            cp.scale(w, h)
        arr = np.array(cp.pixels[:], dtype=np.float32).reshape((h, w, 4))
        arr[:, :, :3] = np.clip(arr[:, :, :3] * rough_mult + rough_bias, 0.08, 0.96)
        cp.pixels[:] = arr.ravel().tolist()
        out_r = TEX_BAKED / f"{safe}_rough.png"
        cp.filepath_raw = str(out_r)
        cp.file_format = "PNG"
        cp.save()
        cp.pack()
        tex_r = nt.nodes.new("ShaderNodeTexImage")
        tex_r.image = cp
        nt.links.new(mapping.outputs["Vector"], tex_r.inputs["Vector"])
        nt.links.new(tex_r.outputs["Color"], bsdf.inputs["Roughness"])
    else:
        val = max(0.08, min(0.96, rough_bias if rough_bias > 0 else 0.55))
        sz = 64
        arr = np.full((sz, sz, 4), [val, val, val, 1.0], dtype=np.float32)
        im = bpy.data.images.new(f"{safe}_rough", sz, sz, alpha=False)
        im.colorspace_settings.name = "Non-Color"
        im.pixels[:] = arr.ravel().tolist()
        out_r = TEX_BAKED / f"{safe}_rough.png"
        im.filepath_raw = str(out_r)
        im.file_format = "PNG"
        im.save()
        im.pack()
        tex_r = nt.nodes.new("ShaderNodeTexImage")
        tex_r.image = im
        nt.links.new(tex_r.outputs["Color"], bsdf.inputs["Roughness"])

    if norm_p and norm_p.exists():
        im = bpy.data.images.load(str(norm_p), check_existing=True)
        im.colorspace_settings.name = "Non-Color"
        im.pack()
        tex_n = nt.nodes.new("ShaderNodeTexImage")
        tex_n.image = im
        nt.links.new(mapping.outputs["Vector"], tex_n.inputs["Vector"])
        nm = nt.nodes.new("ShaderNodeNormalMap")
        nm.inputs["Strength"].default_value = normal_str
        nt.links.new(tex_n.outputs["Color"], nm.inputs["Color"])
        nt.links.new(nm.outputs["Normal"], bsdf.inputs["Normal"])

    bsdf.inputs["Metallic"].default_value = metallic
    if "Coat Weight" in bsdf.inputs and coat_weight > 0.0:
        bsdf.inputs["Coat Weight"].default_value = coat_weight
        bsdf.inputs["Coat Roughness"].default_value = 0.25
    return mat


def clamp_max_influences(obj: bpy.types.Object, max_inf: int = 4) -> None:
    vgs = obj.vertex_groups
    for v in obj.data.vertices:
        if len(v.groups) > max_inf:
            items = sorted([(g.group, g.weight) for g in v.groups], key=lambda x: x[1], reverse=True)
            keep = items[:max_inf]
            drop = items[max_inf:]
            total = sum(w for _, w in keep) or 1.0
            for gi, _ in drop:
                vgs[gi].remove([v.index])
            for gi, w in keep:
                vgs[gi].add([v.index], w / total, "REPLACE")


def _dominant_bone(obj: bpy.types.Object, v_idx: int) -> tuple[str, float]:
    best_name = ""
    best_w = 0.0
    for g in obj.data.vertices[v_idx].groups:
        if g.weight > best_w:
            best_w = g.weight
            best_name = obj.vertex_groups[g.group].name
    return best_name, best_w


def _extract_region_shell(
    src_obj: bpy.types.Object,
    name: str,
    bone_filter,
    offset_m: float,
    thickness_m: float,
    mat: bpy.types.Material,
    arm: bpy.types.Object,
    box_uv_scale: float = 4.5,
) -> bpy.types.Object:
    """Duplicate faces of the real anatomical body belonging to bone_filter,
    push outward cleanly via Solidify (hugs real knuckles/wrists/fingers!), apply box UV,
    preserve exact skeleton weights."""
    dup = src_obj.copy()
    dup.data = src_obj.data.copy()
    dup.name = name
    bpy.context.scene.collection.objects.link(dup)

    # Identify vertices to KEEP
    keep_verts = set()
    for v in dup.data.vertices:
        bname, w = _dominant_bone(dup, v.index)
        if bone_filter(bname, w, v.co):
            keep_verts.add(v.index)

    bm = bmesh.new()
    bm.from_mesh(dup.data)
    bm.verts.ensure_lookup_table()
    # Keep faces that have ALL verts in keep_verts (clean edge boundary)
    to_del = [f for f in bm.faces if any(v.index not in keep_verts for v in f.verts)]
    bmesh.ops.delete(bm, geom=to_del, context="FACES")
    loose_v = [v for v in bm.verts if not v.link_faces]
    if loose_v:
        bmesh.ops.delete(bm, geom=loose_v, context="VERTS")
    # Recompute clean box UVs for fabric/leather tiling
    uv = bm.loops.layers.uv.verify()
    for f in bm.faces:
        n = f.normal
        ax, ay, az = abs(n.x), abs(n.y), abs(n.z)
        for lp in f.loops:
            co = lp.vert.co
            if az >= ax and az >= ay:
                lp[uv].uv = (co.x * box_uv_scale, co.y * box_uv_scale)
            elif ax >= ay:
                lp[uv].uv = (co.y * box_uv_scale, co.z * box_uv_scale)
            else:
                lp[uv].uv = (co.x * box_uv_scale, co.z * box_uv_scale)
    bm.to_mesh(dup.data)
    bm.free()

    # Replace materials cleanly
    dup.data.materials.clear()
    dup.data.materials.append(mat)
    for p in dup.data.polygons:
        p.material_index = 0
        p.use_smooth = True

    # Smooth outward push + solidify so garment hugs body anatomy cleanly with real rim thickness!
    if offset_m > 0:
        disp = dup.modifiers.new("FitOffset", "DISPLACE")
        disp.strength = offset_m
        disp.mid_level = 0.0
        bpy.context.view_layer.objects.active = dup
        bpy.ops.object.modifier_apply(modifier=disp.name)
    if thickness_m > 0:
        sol = dup.modifiers.new("Thickness", "SOLIDIFY")
        sol.thickness = thickness_m
        sol.offset = 1.0
        sol.use_even_offset = True
        bpy.context.view_layer.objects.active = dup
        bpy.ops.object.modifier_apply(modifier=sol.name)

    clamp_max_influences(dup, 4)
    return dup


def _make_fps_watch(arm: bpy.types.Object, parent_bone: str, mat_case: bpy.types.Material, mat_strap: bpy.types.Material, mat_dial: bpy.types.Material) -> bpy.types.Object:
    """Create a sleek fitted field watch positioned directly at the left wrist bone."""
    pb = arm.data.bones[parent_bone]
    wrist_pos = arm.matrix_world @ pb.head_local
    bm = bmesh.new()
    # Strap ring around wrist
    bmesh.ops.create_cone(bm, cap_ends=False, segments=24, radius1=0.036, radius2=0.036, depth=0.022)
    bmesh.ops.solidify(bm, geom=list(bm.faces), thickness=0.004)
    for f in bm.faces:
        f.material_index = 1
        f.smooth = True
    # Watch case bezel on dorsal side (+Z relative to arm)
    res = bmesh.ops.create_cone(bm, cap_ends=True, segments=24, radius1=0.019, radius2=0.019, depth=0.010, matrix=Matrix.Translation((0.0, 0.0, 0.038)))
    for v in res["verts"]:
        for f in v.link_faces:
            f.material_index = 0
            f.smooth = True
    # Dial face slightly raised
    res_d = bmesh.ops.create_circle(bm, cap_ends=True, segments=24, radius=0.0155, matrix=Matrix.Translation((0.0, 0.0, 0.044)))
    uv = bm.loops.layers.uv.verify()
    for v in res_d["verts"]:
        for f in v.link_faces:
            f.material_index = 2
            for lp in f.loops:
                lp[uv].uv = (lp.vert.co.x / 0.031 + 0.5, lp.vert.co.y / 0.031 + 0.5)
    mesh = bpy.data.meshes.new("FPS_Watch_Mesh")
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new("FPS_Watch", mesh)
    for m in (mat_case, mat_strap, mat_dial):
        obj.data.materials.append(m)
    bpy.context.scene.collection.objects.link(obj)
    vg = obj.vertex_groups.new(name=parent_bone)
    vg.add(list(range(len(mesh.vertices))), 1.0, "REPLACE")
    # Orient along lowerarm axis
    axis = (pb.tail_local - pb.head_local).normalized()
    q = Vector((0, 0, 1)).rotation_difference(axis)
    obj.location = wrist_pos - axis * 0.032
    obj.rotation_mode = "QUATERNION"
    obj.rotation_quaternion = q
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    # Parent to arm with Armature modifier
    obj.parent = arm
    mod = obj.modifiers.new("Armature", "ARMATURE")
    mod.object = arm
    return obj


def _pose_fps_ready(arm: bpy.types.Object) -> None:
    """Natural first-person ready pose: arms raised forward along +Y, elbows bent inward,
    palms angled naturally toward imaginary weapon grip, fingers relaxed curled."""
    for pb in arm.pose.bones:
        pb.rotation_mode = "XYZ"
        pb.rotation_euler = (0.0, 0.0, 0.0)
        pb.location = (0.0, 0.0, 0.0)

    def r(bname: str, rx: float, ry: float, rz: float):
        pb = arm.pose.bones.get(bname)
        if pb:
            pb.rotation_euler = (math.radians(rx), math.radians(ry), math.radians(rz))

    # Bring shoulders slightly forward, elbows raised forward & slightly inward
    r("clavicle_l", 0, 8, -10)
    r("clavicle_r", 0, -8, 10)
    r("upperarm_l", -58, 10, -28)
    r("upperarm_r", -54, -14, 24)
    r("lowerarm_l", -48, -22, 18)
    r("lowerarm_r", -44, 26, -16)
    r("hand_l", -10, -35, 12)
    r("hand_r", -12, 30, -10)

    # Relaxed realistic finger curl (different per finger!)
    for side, sgn in (("l", 1.0), ("r", -1.0)):
        r(f"thumb_01_{side}", 18, sgn * 12, sgn * 10)
        r(f"thumb_02_{side}", 24, 0, 0)
        r(f"thumb_03_{side}", 16, 0, 0)
        for fn, base in (("index", 22), ("middle", 30), ("ring", 36), ("pinky", 42)):
            r(f"{fn}_01_{side}", base, 0, 0)
            r(f"{fn}_02_{side}", base + 14, 0, 0)
            r(f"{fn}_03_{side}", base + 6, 0, 0)


def _author_8_fps_clips(arm: bpy.types.Object, prefix: str) -> list[str]:
    if not arm.animation_data:
        arm.animation_data_create()
    # Base pose snapshot
    _pose_fps_ready(arm)
    base_rot = {pb.name: tuple(pb.rotation_euler) for pb in arm.pose.bones}

    clips_spec = [
        (f"{prefix}_Idle", 60, {
            1: {}, 30: {"upperarm_l": (2.5, 0, 0), "upperarm_r": (2.5, 0, 0), "hand_l": (-2, 0, 0), "hand_r": (-2, 0, 0)}, 60: {}
        }),
        (f"{prefix}_Walk", 32, {
            1: {"upperarm_l": (4, 0, 2), "upperarm_r": (-4, 0, -2)},
            9: {"upperarm_l": (0, 0, 0), "upperarm_r": (0, 0, 0)},
            17: {"upperarm_l": (-4, 0, -2), "upperarm_r": (4, 0, 2)},
            25: {"upperarm_l": (0, 0, 0), "upperarm_r": (0, 0, 0)},
            32: {"upperarm_l": (4, 0, 2), "upperarm_r": (-4, 0, -2)},
        }),
        (f"{prefix}_Sprint", 24, {
            1: {"upperarm_l": (12, 8, -6), "upperarm_r": (-10, -8, 6)},
            12: {"upperarm_l": (-10, -6, 6), "upperarm_r": (12, 6, -6)},
            24: {"upperarm_l": (12, 8, -6), "upperarm_r": (-10, -8, 6)},
        }),
        (f"{prefix}_Inspect", 72, {
            1: {},
            22: {"lowerarm_l": (-18, -32, 12), "hand_l": (8, -28, 16), "index_01_l": (-12, 0, 0), "middle_01_l": (-12, 0, 0)},
            48: {"lowerarm_l": (-14, 24, -10), "hand_l": (-6, 22, -12), "lowerarm_r": (-12, 18, -6)},
            72: {},
        }),
        (f"{prefix}_ADS_Ready", 24, {
            1: {}, 12: {"upperarm_l": (-6, -4, 6), "upperarm_r": (-6, 4, -6), "lowerarm_l": (-6, 0, 4)}, 24: {}
        }),
        (f"{prefix}_Reload_Reach", 48, {
            1: {},
            14: {"upperarm_l": (16, 12, -18), "lowerarm_l": (-26, -12, 12), "hand_l": (-14, 8, -6)},
            28: {"upperarm_l": (-6, 4, -8), "lowerarm_l": (-14, -8, 8)},
            48: {},
        }),
        (f"{prefix}_Melee_Swipe", 28, {
            1: {},
            8: {"upperarm_r": (-18, -24, 16), "lowerarm_r": (-20, 0, 0)},
            15: {"upperarm_r": (24, 22, -26), "lowerarm_r": (24, -18, 12)},
            28: {},
        }),
        (f"{prefix}_Swim_Tread", 48, {
            1: {"upperarm_l": (8, 0, -14), "upperarm_r": (-8, 0, 14)},
            24: {"upperarm_l": (-8, 0, 14), "upperarm_r": (8, 0, -14)},
            48: {"upperarm_l": (8, 0, -14), "upperarm_r": (-8, 0, 14)},
        }),
    ]

    names = []
    for cname, end_f, kf in clips_spec:
        act = bpy.data.actions.new(cname)
        act.use_fake_user = True
        arm.animation_data.action = act
        for f, deltas in kf.items():
            for pb in arm.pose.bones:
                br = base_rot[pb.name]
                d = deltas.get(pb.name, (0, 0, 0))
                pb.rotation_euler = (br[0] + math.radians(d[0]), br[1] + math.radians(d[1]), br[2] + math.radians(d[2]))
                pb.keyframe_insert(data_path="rotation_euler", frame=f)
        tr = arm.animation_data.nla_tracks.new()
        tr.name = cname
        st = tr.strips.new(cname, 1, act)
        st.action_frame_end = end_f
        st.frame_end = end_f
        arm.animation_data.action = None
        names.append(cname)
    _pose_fps_ready(arm)
    return names


VARIANT_SPECS = {
    "V1_OliveField": {
        "sleeve": ("fabric_olive", (0.34, 0.38, 0.28), 0.25, 0.72, 0.0, 1.0),
        "cuff": ("fabric_knit", (0.18, 0.21, 0.15), 0.20, 0.78, 0.0, 1.2),
        "glove": ("leather_dark", (0.22, 0.24, 0.26), 0.40, 0.48, 0.0, 1.1),
        "accent": ("metal_brushed", (0.18, 0.20, 0.22), 0.35, 0.40, 0.55, 0.7),
        "half_finger": False,
        "watch": False,
        "knuckle_guard": True,
    },
    "V2_Mechanic": {
        "sleeve": ("fabric_denim", (0.22, 0.24, 0.27), 0.22, 0.76, 0.0, 1.1),
        "cuff": ("fabric_burlap", (0.38, 0.22, 0.14), 0.22, 0.74, 0.0, 1.2),
        "glove": ("leather_tan", (0.56, 0.38, 0.26), 0.40, 0.44, 0.0, 1.1),
        "accent": ("painted_metal", (0.78, 0.30, 0.10), 0.32, 0.50, 0.05, 0.8),
        "half_finger": False,
        "watch": False,
        "knuckle_guard": True,
    },
    "V3_Climber": {
        "sleeve": ("fabric_olive", (0.78, 0.30, 0.10), 0.14, 0.80, 0.0, 1.0),  # matte rescue-orange softshell
        "cuff": ("rubber", (0.15, 0.16, 0.18), 0.28, 0.62, 0.0, 1.0),
        "glove": ("leather_dark", (0.20, 0.22, 0.25), 0.38, 0.48, 0.0, 1.1),
        "accent": ("metal_brushed", (0.24, 0.27, 0.30), 0.35, 0.38, 0.75, 0.8),
        "half_finger": True,
        "watch": True,
        "knuckle_guard": False,
    },
    "V4_QuarryLeather": {
        "sleeve": ("fabric_burlap", (0.56, 0.51, 0.42), 0.18, 0.78, 0.0, 1.1),
        "cuff": ("leather_dark", (0.30, 0.20, 0.14), 0.35, 0.50, 0.0, 1.2),
        "glove": ("leather_dark", (0.38, 0.24, 0.16), 0.40, 0.44, 0.0, 1.2),
        "accent": ("leather_tan", (0.34, 0.22, 0.14), 0.38, 0.48, 0.0, 1.0),
        "half_finger": False,
        "watch": False,
        "knuckle_guard": False,
    },
}


def build_variant(var: str) -> None:
    spec = VARIANT_SPECS[var]
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(SOURCE_GLB))
    scene = bpy.context.scene

    # Extract ONLY vertices with weight on forearm/hand/finger bones!
    # In MakeHuman exports, hidden arm skin under sleeves is deleted from Body mesh,
    # so we grab the ACTUAL anatomical sleeves from Garment0_male_casualsuit01_LOD0!
    garment_src = next((o for o in bpy.data.objects if o.type == "MESH" and "casualsuit" in o.name.lower()), None)
    body = bpy.data.objects["INF01_Walker_Body_LOD0"]
    arm = bpy.data.objects["INF01_Walker_Rig"]
    for o in list(bpy.data.objects):
        if o not in (body, arm, garment_src):
            bpy.data.objects.remove(o, do_unlink=True)
    for act in list(bpy.data.actions):
        bpy.data.actions.remove(act, do_unlink=True)
    if arm.animation_data:
        for tr in list(arm.animation_data.nla_tracks):
            arm.animation_data.nla_tracks.remove(tr)
        arm.animation_data.action = None

    def keep_only_bones(obj: bpy.types.Object, bone_prefixes: tuple[str, ...], min_w: float = 0.25) -> None:
        bm = bmesh.new()
        bm.from_mesh(obj.data)
        bm.verts.ensure_lookup_table()
        keep_v = set()
        for v in obj.data.vertices:
            bname, w = _dominant_bone(obj, v.index)
            if any(bname.startswith(p) for p in bone_prefixes) and w >= min_w:
                keep_v.add(v.index)
        del_f = [f for f in bm.faces if any(v.index not in keep_v for v in f.verts)]
        bmesh.ops.delete(bm, geom=del_f, context="FACES")
        loose = [v for v in bm.verts if not v.link_faces]
        if loose:
            bmesh.ops.delete(bm, geom=loose, context="VERTS")
        bm.to_mesh(obj.data)
        bm.free()

    # Keep hands + wrists on anatomical Body mesh
    keep_only_bones(body, ("lowerarm_", "hand_", "thumb_", "index_", "middle_", "ring_", "pinky_"), min_w=0.15)
    body.name = f"FPSArms_{var}_Hands"
    arm.name = f"ARM_{var}"

    # Create PBR materials (all baked PNGs for glTF 2.0 fidelity)
    m_skin = make_baked_pbr_mat(
        f"M_{var}_Skin", None, tint=(0.94, 0.78, 0.68), rough_mult=0.55, rough_bias=0.22, normal_str=0.65,
        custom_diff=TEX_P1 / "skin_color.png", custom_rough=TEX_P1 / "skin_roughness.png", custom_norm=TEX_P1 / "skin_normal.png", uv_scale=2.0
    )
    m_nails = make_baked_pbr_mat(f"M_{var}_Nails", None, tint=(0.88, 0.76, 0.72), rough_bias=0.26, coat_weight=0.35)
    m_sleeve = make_baked_pbr_mat(f"M_{var}_Sleeve", spec["sleeve"][0], spec["sleeve"][1], spec["sleeve"][2], spec["sleeve"][3], spec["sleeve"][4], spec["sleeve"][5], uv_scale=3.2)
    m_cuff = make_baked_pbr_mat(f"M_{var}_Cuff", spec["cuff"][0], spec["cuff"][1], spec["cuff"][2], spec["cuff"][3], spec["cuff"][4], spec["cuff"][5], uv_scale=4.0)
    m_glove = make_baked_pbr_mat(f"M_{var}_GloveMain", spec["glove"][0], spec["glove"][1], spec["glove"][2], spec["glove"][3], spec["glove"][4], spec["glove"][5], uv_scale=4.0)
    m_accent = make_baked_pbr_mat(f"M_{var}_Accent", spec["accent"][0], spec["accent"][1], spec["accent"][2], spec["accent"][3], spec["accent"][4], spec["accent"][5], uv_scale=3.0)

    # Assign healthy living skin + fingernails on real anatomical hands
    old_names = [m.name.lower() if m else "" for m in body.data.materials]
    body.data.materials.clear()
    body.data.materials.append(m_skin)
    body.data.materials.append(m_nails)
    for p in body.data.polygons:
        orig = old_names[p.material_index] if p.material_index < len(old_names) else ""
        p.material_index = 1 if "nail" in orig else 0
        p.use_smooth = True
    clamp_max_influences(body, 4)

    parts = [body]

    # Real jacket/shirt sleeves from casualsuit garment mesh (upperarm + lowerarm!)
    if garment_src is not None:
        keep_only_bones(garment_src, ("upperarm_", "lowerarm_"), min_w=0.20)
        garment_src.name = f"FPSArms_{var}_Sleeve"
        # Finer box UVs for crisp ripstop fabric grain
        bm = bmesh.new()
        bm.from_mesh(garment_src.data)
        uv = bm.loops.layers.uv.verify()
        max_x = max((abs(v.co.x) for v in bm.verts), default=0.5)
        for f in bm.faces:
            f.smooth = True
            for lp in f.loops:
                lp[uv].uv = (lp.vert.co.x * 7.5 + 0.5, lp.vert.co.z * 7.5)
        bm.to_mesh(garment_src.data)
        bm.free()
        # Bisect cleanly at both wrist cuff planes so the sleeve->cuff transition is razor-straight (no sawtooth tearing!)
        cuff_cut = max_x * 0.855
        bm = bmesh.new()
        bm.from_mesh(garment_src.data)
        for sign in (-1.0, 1.0):
            geom = list(bm.verts) + list(bm.edges) + list(bm.faces)
            bmesh.ops.bisect_plane(
                bm,
                geom=geom,
                dist=0.0001,
                plane_co=Vector((sign * cuff_cut, 0.0, 0.0)),
                plane_no=Vector((sign, 0.0, 0.0)),
                use_snap_center=False,
                clear_inner=False,
                clear_outer=False,
            )
        bm.to_mesh(garment_src.data)
        bm.free()
        garment_src.data.materials.clear()
        garment_src.data.materials.append(m_sleeve)
        garment_src.data.materials.append(m_cuff)
        for p in garment_src.data.polygons:
            cx = sum(abs(garment_src.data.vertices[vi].co.x) for vi in p.vertices) / len(p.vertices)
            p.material_index = 1 if cx >= cuff_cut - 1e-4 else 0
            p.use_smooth = True
        clamp_max_influences(garment_src, 4)
        parts.append(garment_src)

    # Glove shell directly hugging the real anatomical hands (Displace only — ZERO spiky Solidify artifacts!)
    if spec["half_finger"]:
        def glove_filter(bn: str, w: float, co: Vector) -> bool:
            return bn.startswith(HAND_KEYS) and not bn.startswith(DISTAL_TIP_KEYS)
    else:
        def glove_filter(bn: str, w: float, co: Vector) -> bool:
            return bn.startswith(HAND_KEYS)

    glove = _extract_region_shell(body, f"FPSArms_{var}_Glove", glove_filter, offset_m=0.0022, thickness_m=0.0, mat=m_glove, arm=arm, box_uv_scale=9.0)
    parts.append(glove)

    # Smooth low-profile knuckle plate hugging real metacarpals
    if spec["knuckle_guard"]:
        def knuckle_filter(bn: str, w: float, co: Vector) -> bool:
            return bn.startswith(("hand_",))

        guard = _extract_region_shell(body, f"FPSArms_{var}_KnuckleGuard", knuckle_filter, offset_m=0.0044, thickness_m=0.0, mat=m_accent, arm=arm, box_uv_scale=5.0)
        bm = bmesh.new()
        bm.from_mesh(guard.data)
        xs = [abs(v.co.x) for v in bm.verts]
        mid_x = (min(xs) + max(xs)) * 0.5 if xs else 0.5
        del_f = [f for f in bm.faces if f.normal.y < 0.30 or abs(f.calc_center_median().x) < mid_x - 0.03]
        if del_f and len(del_f) < len(bm.faces):
            bmesh.ops.delete(bm, geom=del_f, context="FACES")
            loose = [v for v in bm.verts if not v.link_faces]
            if loose:
                bmesh.ops.delete(bm, geom=loose, context="VERTS")
        bm.to_mesh(guard.data)
        bm.free()
        if len(guard.data.polygons) > 0:
            parts.append(guard)
        else:
            bpy.data.objects.remove(guard, do_unlink=True)

    # Field watch on left wrist (V3 Climber)
    if spec["watch"]:
        m_dial = make_baked_pbr_mat(f"M_{var}_WatchDial", None, (1, 1, 1), rough_bias=0.22, custom_diff=TEX_P2 / "watch_dial.png", uv_scale=1.0, coat_weight=0.7)
        watch = _make_fps_watch(arm, "hand_l", m_accent, m_cuff, m_dial)
        parts.append(watch)

    # On full-finger variants, remove hidden inner finger skin inside the glove so ZERO skin peeks through,
    # keeping ONLY crisp forearm/wrist skin transition + hitting exact 30k-45k tris target!
    if not spec["half_finger"]:
        bm = bmesh.new()
        bm.from_mesh(body.data)
        bm.verts.ensure_lookup_table()
        drop_v = {v.index for v in body.data.vertices if _dominant_bone(body, v.index)[0].startswith(("thumb_", "index_", "middle_", "ring_", "pinky_"))}
        del_f = [f for f in bm.faces if all(v.index in drop_v for v in f.verts)]
        bmesh.ops.delete(bm, geom=del_f, context="FACES")
        loose = [v for v in bm.verts if not v.link_faces]
        if loose:
            bmesh.ops.delete(bm, geom=loose, context="VERTS")
        bm.to_mesh(body.data)
        bm.free()

    # Smooth 1x Subsurf ONLY on Glove so knuckles & fingertips are silky smooth right around 30k-48k tris!
    for p in parts:
        if p.name.endswith("_Glove"):
            sub = p.modifiers.new("Subsurf", "SUBSURF")
            sub.levels = 1
            sub.render_levels = 1
            bpy.context.view_layer.objects.active = p
            bpy.ops.object.modifier_apply(modifier=sub.name)
        clamp_max_influences(p, 4)

    total_tris = sum(sum(max(0, len(f.vertices) - 2) for f in p.data.polygons) for p in parts)

    # Frame pose & author 8 clips
    _author_8_fps_clips(arm, f"FPSArms_{var}")

    # Save master .blend
    bpy.ops.file.pack_all()
    blend_path = MASTERS_DIR / f"FPSArms_{var}.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(blend_path))

    # Export isolated GLB
    bpy.ops.object.select_all(action="DESELECT")
    for p in parts + [arm]:
        p.select_set(True)
    bpy.context.view_layer.objects.active = arm
    glb_path = EXPORTS_DIR / f"FPSArms_{var}.glb"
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

    # Render crisp lookdev views centered cleanly on posed forearms + hands!
    bpy.context.view_layer.update()
    deps = bpy.context.evaluated_depsgraph_get()
    pts = []
    for p in parts:
        ev = p.evaluated_get(deps)
        for c in ev.bound_box:
            pts.append(ev.matrix_world @ Vector(c))
    mn = Vector((min(v.x for v in pts), min(v.y for v in pts), min(v.z for v in pts)))
    mx = Vector((max(v.x for v in pts), max(v.y for v in pts), max(v.z for v in pts)))
    ctr = (mn + mx) * 0.5
    hand_l_pos = arm.matrix_world @ arm.pose.bones["hand_l"].head
    hand_r_pos = arm.matrix_world @ arm.pose.bones["hand_r"].head
    hands_mid = (hand_l_pos + hand_r_pos) * 0.5
    sh_l_pos = arm.matrix_world @ arm.pose.bones["upperarm_l"].head
    sh_r_pos = arm.matrix_world @ arm.pose.bones["upperarm_r"].head
    sh_mid = (sh_l_pos + sh_r_pos) * 0.5

    out_dir = RENDERS_DIR / f"FPSArms_{var}"
    out_dir.mkdir(parents=True, exist_ok=True)
    configure_cycles(scene, samples=24)
    setup_lookdev(scene, "cold_dawn")

    # True FPS eye point right between shoulders looking forward toward hands!
    fp_eye = sh_mid + Vector((0.0, 0.22, 0.16))
    focus = sh_mid.lerp(hands_mid, 0.58)
    render_view(scene, out_dir / "first_person.png", cam_loc=tuple(fp_eye), target=tuple(hands_mid + Vector((0.0, 0.0, 0.02))), lens=24.0, width=960, height=540, samples=24)
    render_view(scene, out_dir / "three_quarter.png", cam_loc=(focus.x + 0.68, focus.y - 0.58, focus.z + 0.28), target=tuple(focus), lens=34.0, width=960, height=540, samples=24)
    render_view(scene, out_dir / "closeup_hands.png", cam_loc=(hand_l_pos.x - 0.16, hand_l_pos.y - 0.26, hand_l_pos.z + 0.16), target=tuple(hand_l_pos), lens=48.0, width=960, height=540, samples=32)
    render_view(scene, out_dir / "side.png", cam_loc=(focus.x + 0.88, focus.y - 0.05, focus.z + 0.08), target=tuple(focus), lens=34.0, width=960, height=540, samples=24)

    make_contact_sheet(
        [
            ("FIRST PERSON", out_dir / "first_person.png"),
            ("THREE QUARTER", out_dir / "three_quarter.png"),
            ("CLOSEUP HANDS (ANATOMICAL)", out_dir / "closeup_hands.png"),
            ("SIDE PROFILE", out_dir / "side.png"),
        ],
        out_dir / "review_sheet.png",
        cols=2,
        tile_w=640,
        tile_h=360,
        title=f"PHASE 2 (ANATOMICAL HANDS) — {var} ({total_tris:,} tris, Real CC0 MakeHuman)",
    )
    print(f"[DONE] {var}: tris={total_tris:,}, glb={glb_path.stat().st_size / (1024*1024):.2f} MB")


def main() -> None:
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else ["V1"]
    arg = argv[0] if argv else "V1"
    keys = list(VARIANT_SPECS.keys()) if arg == "all" else [k for k in VARIANT_SPECS if k.startswith(arg)]
    for k in keys:
        build_variant(k)


if __name__ == "__main__":
    main()
