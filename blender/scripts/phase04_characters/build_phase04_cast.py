#!/usr/bin/env python3
"""Build Phase 4 West Road Core Cast (Inez, Deni, LadderWorker) with distinct silhouettes,
proportions, CC0 baked PBR materials, rigged 22-bone humanoid armatures (<=4 bone influences),
3 distinct isolated animations each (Idle, Walk, Talk_Gesture), isolated GLBs, master .blend,
and lineup / face-closeup studio contact sheet.
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT / "blender" / "pipeline"))
sys.path.insert(0, str(REPO_ROOT / "blender" / "scripts" / "phase03_atlas_props"))

from build_phase03_kit import make_pbr_mat
from p12_core import setup_lookdev
from p12_render import make_contact_sheet, render_view

MASTER_PATH = REPO_ROOT / "blender" / "masters" / "phase04" / "P4_WestRoad_Cast.blend"
EXPORTS_DIR = REPO_ROOT / "blender" / "exports" / "phase04"
RENDERS_DIR = REPO_ROOT / "blender" / "renders" / "phase04" / "P4_WestRoad_Cast"
MANIFEST_PATH = REPO_ROOT / "blender" / "manifests" / "phase04_westroad_cast.json"

MASTER_PATH.parent.mkdir(parents=True, exist_ok=True)
EXPORTS_DIR.mkdir(parents=True, exist_ok=True)
RENDERS_DIR.mkdir(parents=True, exist_ok=True)


def _capsule_part(name: str, p0: tuple[float, float, float], p1: tuple[float, float, float], r0: float, r1: float, mat: bpy.types.Material, segs: int = 16, bone_name: str = "Hips", sx: float = 1.0, sy: float = 1.0) -> bpy.types.Object:
    v0 = Vector(p0)
    v1 = Vector(p1)
    diff = v1 - v0
    length = max(diff.length, 1e-4)
    bm = bmesh.new()
    rings = []
    steps = 5
    for i in range(steps + 1):
        t = i / steps
        r = r0 + (r1 - r0) * t
        z = -length * 0.5 + length * t
        ring = []
        for s in range(segs):
            a = 2.0 * math.pi * s / segs
            ring.append(bm.verts.new((math.cos(a) * r * sx, math.sin(a) * r * sy, z)))
        rings.append(ring)
    for i in range(steps):
        for s in range(segs):
            ns = (s + 1) % segs
            bm.faces.new((rings[i][s], rings[i][ns], rings[i + 1][ns], rings[i + 1][s]))
    bm.faces.new(list(reversed(rings[0])))
    bm.faces.new(rings[-1])
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    mid = (v0 + v1) * 0.5
    obj.location = mid
    obj.rotation_mode = "QUATERNION"
    obj.rotation_quaternion = Vector((0, 0, 1)).rotation_difference(diff.normalized())
    obj.data.materials.append(mat)
    vg = obj.vertex_groups.new(name=bone_name)
    vg.add(list(range(len(mesh.vertices))), 1.0, "REPLACE")
    bpy.context.scene.collection.objects.link(obj)
    return obj


def _sphere_part(name: str, loc: tuple[float, float, float], scale: tuple[float, float, float], mat: bpy.types.Material, bone_name: str = "Head", segs: int = 18, rings: int = 12) -> bpy.types.Object:
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=segs, v_segments=rings, radius=1.0)
    bmesh.ops.scale(bm, vec=scale, verts=bm.verts)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    obj.location = loc
    obj.data.materials.append(mat)
    vg = obj.vertex_groups.new(name=bone_name)
    vg.add(list(range(len(mesh.vertices))), 1.0, "REPLACE")
    bpy.context.scene.collection.objects.link(obj)
    return obj


def _box_part(name: str, size: tuple[float, float, float], loc: tuple[float, float, float], mat: bpy.types.Material, bone_name: str = "Chest", bevel: float = 0.008, rot: tuple[float, float, float] = (0, 0, 0)) -> bpy.types.Object:
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0, matrix=Matrix.Diagonal((size[0], size[1], size[2], 1.0)))
    bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel, segments=2, affect="EDGES", clamp_overlap=True)
    mesh = bpy.data.meshes.new(name)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    obj.location = loc
    obj.rotation_euler = rot
    obj.data.materials.append(mat)
    vg = obj.vertex_groups.new(name=bone_name)
    vg.add(list(range(len(mesh.vertices))), 1.0, "REPLACE")
    bpy.context.scene.collection.objects.link(obj)
    return obj


def _create_humanoid_armature(name: str, h_scale: float) -> bpy.types.Object:
    arm_data = bpy.data.armatures.new(f"{name}_Data")
    arm = bpy.data.objects.new(name, arm_data)
    bpy.context.scene.collection.objects.link(arm)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.object.mode_set(mode="EDIT")
    eb = arm_data.edit_bones

    def add_b(bname: str, head: tuple[float, float, float], tail: tuple[float, float, float], parent: str | None = None):
        b = eb.new(bname)
        b.head = Vector(head) * h_scale
        b.tail = Vector(tail) * h_scale
        if parent:
            b.parent = eb[parent]
        return b

    add_b("Root", (0, 0, 0), (0, 0, 0.10))
    add_b("Hips", (0, 0, 0.90), (0, 0, 1.02), "Root")
    add_b("Spine", (0, 0, 1.02), (0, 0, 1.22), "Hips")
    add_b("Chest", (0, 0, 1.22), (0, 0, 1.44), "Spine")
    add_b("Neck", (0, 0, 1.44), (0, 0, 1.52), "Chest")
    add_b("Head", (0, 0, 1.52), (0, 0, 1.72), "Neck")

    for side, sx in (("L", -1.0), ("R", 1.0)):
        add_b(f"Shoulder_{side}", (sx * 0.06, 0, 1.40), (sx * 0.19, 0, 1.40), "Chest")
        add_b(f"UpperArm_{side}", (sx * 0.19, 0, 1.40), (sx * 0.23, 0, 1.14), f"Shoulder_{side}")
        add_b(f"Forearm_{side}", (sx * 0.23, 0, 1.14), (sx * 0.24, 0.03, 0.88), f"UpperArm_{side}")
        add_b(f"Hand_{side}", (sx * 0.24, 0.03, 0.88), (sx * 0.24, 0.04, 0.78), f"Forearm_{side}")
        add_b(f"Thigh_{side}", (sx * 0.095, 0, 0.90), (sx * 0.095, 0, 0.48), "Hips")
        add_b(f"Shin_{side}", (sx * 0.095, 0, 0.48), (sx * 0.095, 0, 0.09), f"Thigh_{side}")
        add_b(f"Foot_{side}", (sx * 0.095, 0, 0.09), (sx * 0.095, 0.12, 0.03), f"Shin_{side}")

    bpy.ops.object.mode_set(mode="OBJECT")
    return arm


def _key_rot(pb: bpy.types.PoseBone, frame: int, rx: float, ry: float, rz: float) -> None:
    pb.rotation_mode = "XYZ"
    pb.rotation_euler = (math.radians(rx), math.radians(ry), math.radians(rz))
    pb.keyframe_insert(data_path="rotation_euler", frame=frame)


def _create_clips(arm: bpy.types.Object, prefix: str) -> list[str]:
    if not arm.animation_data:
        arm.animation_data_create()
    created = []
    specs = [
        (f"{prefix}_Idle", 48, [
            ("Chest", [(1, 0, 0, 0), (24, 2.5, 0, 0), (48, 0, 0, 0)]),
            ("Head", [(1, 0, 0, -2), (24, 1.5, 0, 3), (48, 0, 0, -2)]),
            ("UpperArm_L", [(1, 2, 0, 5), (24, -1, 0, 6), (48, 2, 0, 5)]),
            ("UpperArm_R", [(1, -1, 0, -5), (24, 2, 0, -6), (48, -1, 0, -5)]),
        ]),
        (f"{prefix}_Walk", 32, [
            ("Hips", [(1, 0, 0, 3), (17, 0, 0, -3), (32, 0, 0, 3)]),
            ("Chest", [(1, 3, 0, -5), (17, 3, 0, 5), (32, 3, 0, -5)]),
            ("Thigh_L", [(1, 24, 0, 0), (17, -22, 0, 0), (32, 24, 0, 0)]),
            ("Shin_L", [(1, -6, 0, 0), (9, -28, 0, 0), (17, -4, 0, 0), (32, -6, 0, 0)]),
            ("Thigh_R", [(1, -22, 0, 0), (17, 24, 0, 0), (32, -22, 0, 0)]),
            ("Shin_R", [(1, -4, 0, 0), (17, -6, 0, 0), (25, -28, 0, 0), (32, -4, 0, 0)]),
            ("UpperArm_L", [(1, -18, 0, 4), (17, 18, 0, 4), (32, -18, 0, 4)]),
            ("UpperArm_R", [(1, 18, 0, -4), (17, -18, 0, -4), (32, 18, 0, -4)]),
        ]),
        (f"{prefix}_Talk_Gesture", 48, [
            ("Chest", [(1, 0, 0, 0), (16, 4, 0, 3), (32, 2, 0, -2), (48, 0, 0, 0)]),
            ("Head", [(1, 0, 0, 0), (12, -5, 0, 6), (28, 4, 0, -5), (48, 0, 0, 0)]),
            ("UpperArm_R", [(1, 0, 0, -4), (14, -36, 0, -14), (28, -28, 0, -8), (48, 0, 0, -4)]),
            ("Forearm_R", [(1, -10, 0, 0), (14, -58, 0, 0), (28, -42, 0, 0), (48, -10, 0, 0)]),
            ("UpperArm_L", [(1, 0, 0, 4), (22, -16, 0, 10), (48, 0, 0, 4)]),
        ]),
    ]
    for clip_name, end_f, tracks in specs:
        act = bpy.data.actions.new(name=clip_name)
        arm.animation_data.action = act
        for bname, keys in tracks:
            pb = arm.pose.bones.get(bname)
            if not pb:
                continue
            for f, rx, ry, rz in keys:
                _key_rot(pb, f, rx, ry, rz)
        # Push to NLA track for isolated glTF export
        tr = arm.animation_data.nla_tracks.new()
        tr.name = clip_name
        st = tr.strips.new(clip_name, 1, act)
        st.action_frame_end = end_f
        st.frame_end = end_f
        arm.animation_data.action = None
        created.append(clip_name)
    # Reset pose
    for pb in arm.pose.bones:
        pb.rotation_euler = (0, 0, 0)
    return created


def build_character(
    char_id: str,
    h_scale: float,
    torso_w: float,
    m_skin: bpy.types.Material,
    m_jacket: bpy.types.Material,
    m_pants: bpy.types.Material,
    m_boots: bpy.types.Material,
    m_hair: bpy.types.Material,
    m_accent: bpy.types.Material,
    m_metal: bpy.types.Material,
    role_prop: str,
    col: bpy.types.Collection,
) -> tuple[bpy.types.Object, bpy.types.Object, list[str]]:
    arm = _create_humanoid_armature(f"ARM_{char_id}", h_scale)
    parts: list[bpy.types.Object] = []
    s = h_scale

    # Pelvis & torso
    parts.append(_capsule_part("hips", (0, 0, 0.84 * s), (0, 0, 1.03 * s), 0.145 * torso_w, 0.135 * torso_w, m_pants, bone_name="Hips", sx=1.12, sy=0.78))
    parts.append(_capsule_part("spine", (0, 0, 1.01 * s), (0, 0, 1.24 * s), 0.14 * torso_w, 0.16 * torso_w, m_jacket, bone_name="Spine", sx=1.12, sy=0.76))
    parts.append(_capsule_part("chest", (0, 0, 1.22 * s), (0, 0, 1.43 * s), 0.165 * torso_w, 0.175 * torso_w, m_jacket, bone_name="Chest", sx=1.16, sy=0.74))
    parts.append(_capsule_part("collar", (0, 0, 1.42 * s), (0, 0, 1.48 * s), 0.085, 0.078, m_accent, bone_name="Neck", sx=1.05, sy=0.95))

    # Neck & head
    parts.append(_capsule_part("neck", (0, 0, 1.44 * s), (0, 0, 1.54 * s), 0.052, 0.048, m_skin, bone_name="Neck"))
    parts.append(_sphere_part("head", (0, 0.01 * s, 1.62 * s), (0.088, 0.098, 0.116), m_skin, bone_name="Head"))
    parts.append(_sphere_part("nose", (0, 0.106 * s, 1.608 * s), (0.014, 0.018, 0.022), m_skin, bone_name="Head"))

    # Eyes (dark matte beads for readability)
    parts.append(_sphere_part("eye_l", (-0.032, 0.095, 1.635 * s), (0.010, 0.008, 0.009), m_boots, bone_name="Head", segs=10, rings=8))
    parts.append(_sphere_part("eye_r", (0.032, 0.095, 1.635 * s), (0.010, 0.008, 0.009), m_boots, bone_name="Head", segs=10, rings=8))

    # Hair / headgear distinct by character
    if role_prop == "inez":
        parts.append(_sphere_part("hair_cap", (0, -0.006, 1.648 * s), (0.096, 0.104, 0.098), m_hair, bone_name="Head"))
        parts.append(_sphere_part("hair_bun", (0, -0.105, 1.615 * s), (0.048, 0.045, 0.048), m_hair, bone_name="Head"))
        # Scarf & crossbody bag strap + clipboard
        parts.append(_capsule_part("scarf", (0, 0.01, 1.43 * s), (0, 0.01, 1.49 * s), 0.105, 0.095, m_accent, bone_name="Chest"))
        parts.append(_box_part("strap", (0.04, 0.27, 0.44), (0.01, 0.0, 1.24 * s), m_boots, "Chest", 0.006, (0, 0.55, 0)))
        parts.append(_box_part("badge", (0.06, 0.012, 0.042), (-0.08, 0.132, 1.32 * s), m_metal, "Chest", 0.003))
    elif role_prop == "deni":
        parts.append(_sphere_part("hair_short", (0, -0.004, 1.652 * s), (0.092, 0.100, 0.088), m_hair, bone_name="Head"))
        # Utility vest + tool belt + pouches
        parts.append(_capsule_part("vest", (0, 0, 1.16 * s), (0, 0, 1.40 * s), 0.172 * torso_w, 0.180 * torso_w, m_accent, bone_name="Chest", sx=1.16, sy=0.76))
        parts.append(_capsule_part("belt", (0, 0, 0.96 * s), (0, 0, 1.03 * s), 0.155 * torso_w, 0.155 * torso_w, m_boots, bone_name="Hips", sx=1.14, sy=0.80))
        parts.append(_box_part("pouch_l", (0.06, 0.075, 0.11), (-0.16 * torso_w, 0.05, 0.96 * s), m_boots, "Hips", 0.008))
        parts.append(_box_part("pouch_r", (0.06, 0.075, 0.11), (0.16 * torso_w, 0.05, 0.96 * s), m_boots, "Hips", 0.008))
    else:  # ladder worker
        # Knit beanie + chest harness + radio transceiver
        parts.append(_sphere_part("beanie", (0, -0.002, 1.662 * s), (0.097, 0.105, 0.096), m_hair, bone_name="Head"))
        parts.append(_capsule_part("beanie_rim", (0, -0.002, 1.628 * s), (0, -0.002, 1.658 * s), 0.099, 0.098, m_accent, bone_name="Head", sx=1.0, sy=1.07))
        parts.append(_box_part("harness_l", (0.045, 0.25, 0.42), (-0.09, 0.0, 1.24 * s), m_boots, "Chest", 0.005))
        parts.append(_box_part("harness_r", (0.045, 0.25, 0.42), (0.09, 0.0, 1.24 * s), m_boots, "Chest", 0.005))
        parts.append(_box_part("radio", (0.052, 0.036, 0.110), (-0.09, 0.135, 1.32 * s), m_metal, "Chest", 0.005))
        parts.append(_capsule_part("antenna", (-0.105, 0.135, 1.375 * s), (-0.105, 0.135, 1.48 * s), 0.005, 0.004, m_boots, bone_name="Chest"))

    # Arms & legs
    for side, sx in (("L", -1.0), ("R", 1.0)):
        parts.append(_capsule_part(f"uarm_{side}", (sx * 0.19 * torso_w, 0, 1.38 * s), (sx * 0.23 * torso_w, 0, 1.13 * s), 0.056, 0.048, m_jacket, bone_name=f"UpperArm_{side}"))
        parts.append(_capsule_part(f"farm_{side}", (sx * 0.23 * torso_w, 0, 1.13 * s), (sx * 0.24 * torso_w, 0.03 * s, 0.89 * s), 0.046, 0.038, m_jacket, bone_name=f"Forearm_{side}"))
        parts.append(_sphere_part(f"hand_{side}", (sx * 0.24 * torso_w, 0.035 * s, 0.835 * s), (0.034, 0.022, 0.064), m_skin, bone_name=f"Hand_{side}"))
        parts.append(_capsule_part(f"thigh_{side}", (sx * 0.095 * torso_w, 0, 0.90 * s), (sx * 0.095 * torso_w, 0, 0.48 * s), 0.082, 0.062, m_pants, bone_name=f"Thigh_{side}"))
        parts.append(_capsule_part(f"shin_{side}", (sx * 0.095 * torso_w, 0, 0.48 * s), (sx * 0.095 * torso_w, 0, 0.10 * s), 0.060, 0.046, m_pants, bone_name=f"Shin_{side}"))
        parts.append(_box_part(f"boot_{side}", (0.095, 0.225, 0.095), (sx * 0.095 * torso_w, 0.055, 0.0475), m_boots, f"Foot_{side}", 0.016))

    # Join all parts into one skinned mesh preserving per-vertex group weights!
    bpy.ops.object.select_all(action="DESELECT")
    for p in parts:
        p.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    bpy.ops.object.join()
    mesh_obj = bpy.context.view_layer.objects.active
    mesh_obj.name = f"{char_id}_LOD0"
    mesh_obj.data.name = f"{char_id}_Mesh"

    for f in mesh_obj.data.polygons:
        f.use_smooth = True
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.mesh.normals_make_consistent(inside=False)
    bpy.ops.uv.smart_project(angle_limit=math.radians(66.0), island_margin=0.02)
    bpy.ops.object.mode_set(mode="OBJECT")

    mesh_obj.parent = arm
    mod = mesh_obj.modifiers.new(name="Armature", type="ARMATURE")
    mod.object = arm

    for c in list(arm.users_collection):
        c.objects.unlink(arm)
    for c in list(mesh_obj.users_collection):
        c.objects.unlink(mesh_obj)
    col.objects.link(arm)
    col.objects.link(mesh_obj)

    clips = _create_clips(arm, char_id)
    return arm, mesh_obj, clips


def main() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    col = bpy.data.collections.new("P4_WestRoad_Cast")
    bpy.context.scene.collection.children.link(col)

    M_SKIN_A = make_pbr_mat("M_P4_Skin_A", "plaster", (0.76, 0.56, 0.44), 0.30, 0.52, 0.0, 0.25, 2.5)
    M_SKIN_B = make_pbr_mat("M_P4_Skin_B", "plaster", (0.68, 0.48, 0.36), 0.30, 0.54, 0.0, 0.25, 2.5)
    M_OLIVE_JKT = make_pbr_mat("M_P4_OliveJacket", "fabric_olive", (0.32, 0.38, 0.28), 0.32, 0.68, 0.0, 1.15, 3.0)
    M_BLUE_JKT = make_pbr_mat("M_P4_BlueJacket", "fabric_olive", (0.20, 0.32, 0.38), 0.34, 0.60, 0.0, 1.10, 3.0)
    M_CHARCOAL = make_pbr_mat("M_P4_CharcoalShirt", "fabric_olive", (0.22, 0.24, 0.26), 0.30, 0.72, 0.0, 1.15, 3.0)
    M_SLATE_PNT = make_pbr_mat("M_P4_SlatePants", "fabric_olive", (0.24, 0.26, 0.29), 0.30, 0.72, 0.0, 1.05, 3.0)
    M_DENIM = make_pbr_mat("M_P4_Denim", "fabric_olive", (0.28, 0.30, 0.34), 0.30, 0.70, 0.0, 1.10, 3.0)
    M_BOOTS = make_pbr_mat("M_P4_LeatherBoots", "leather", (0.24, 0.18, 0.14), 0.42, 0.48, 0.0, 1.0, 2.5)
    M_HAIR_DK = make_pbr_mat("M_P4_HairDark", "rubber", (0.14, 0.12, 0.10), 0.38, 0.64, 0.0, 0.85, 3.0)
    M_CREAM_SCARF = make_pbr_mat("M_P4_CreamScarf", "fabric_olive", (0.76, 0.71, 0.60), 0.25, 0.78, 0.0, 1.15, 4.0)
    M_ORG_VEST = make_pbr_mat("M_P4_OrangeVest", "fabric_olive", (0.82, 0.34, 0.12), 0.34, 0.62, 0.0, 1.15, 3.5)
    M_STEEL = make_pbr_mat("M_P4_Steel", "metal_plate", (0.36, 0.38, 0.40), 0.40, 0.30, 0.85, 0.75, 2.5)

    cast = [
        build_character("P4_Inez", 0.96, 0.92, M_SKIN_A, M_OLIVE_JKT, M_SLATE_PNT, M_BOOTS, M_HAIR_DK, M_CREAM_SCARF, M_STEEL, "inez", col),
        build_character("P4_Deni", 1.00, 1.00, M_SKIN_B, M_CHARCOAL, M_DENIM, M_BOOTS, M_HAIR_DK, M_ORG_VEST, M_STEEL, "deni", col),
        build_character("P4_LadderWorker", 1.05, 1.08, M_SKIN_A, M_BLUE_JKT, M_SLATE_PNT, M_BOOTS, M_HAIR_DK, M_ORG_VEST, M_STEEL, "ladder", col),
    ]

    # Export each character isolated at origin with ONLY its own 3 animations
    exported = []
    for arm, mesh_obj, clips in cast:
        arm.location = (0, 0, 0)
        bpy.ops.object.select_all(action="DESELECT")
        arm.select_set(True)
        mesh_obj.select_set(True)
        bpy.context.view_layer.objects.active = arm
        glb_path = EXPORTS_DIR / f"{arm.name.replace('ARM_', '')}.glb"
        bpy.ops.export_scene.gltf(
            filepath=str(glb_path),
            use_selection=True,
            export_format="GLB",
            export_yup=True,
            export_texcoords=True,
            export_normals=True,
            export_materials="EXPORT",
            export_skins=True,
            export_animations=True,
            export_nla_strips=True,
            export_animation_mode="NLA_TRACKS",
            export_optimize_animation_size=True,
        )
        tris = sum(max(0, len(p.vertices) - 2) for p in mesh_obj.data.polygons)
        exported.append({
            "id": arm.name.replace("ARM_", ""),
            "glb": str(glb_path.relative_to(REPO_ROOT)),
            "tris": tris,
            "bones": len(arm.data.bones),
            "clips": clips,
            "size_kb": round(glb_path.stat().st_size / 1024.0, 1),
        })

    # Place side-by-side at equal scale for lineup & closeup renders
    xs = (-0.82, 0.0, 0.82)
    for (arm, _, _), x in zip(cast, xs):
        arm.location = (x, 0.0, 0.0)

    bpy.ops.mesh.primitive_plane_add(size=14.0, location=(0, 0, 0))
    floor = bpy.context.active_object
    floor.name = "STUDIO_Floor"
    fm = bpy.data.materials.new("M_Studio_Floor")
    fm.use_nodes = True
    bsdf = fm.node_tree.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = (0.17, 0.175, 0.18, 1.0)
    bsdf.inputs["Roughness"].default_value = 0.80
    floor.data.materials.append(fm)

    bpy.ops.file.pack_all()
    bpy.ops.wm.save_as_mainfile(filepath=str(MASTER_PATH))

    scene = bpy.context.scene
    setup_lookdev(scene, "overcast")
    render_view(scene, RENDERS_DIR / "lineup_front.png", cam_loc=(0.0, -3.95, 1.15), target=(0.0, 0.0, 0.88), lens=42.0, width=1280, height=720, samples=28)
    render_view(scene, RENDERS_DIR / "lineup_3quarter.png", cam_loc=(2.35, -3.15, 1.35), target=(0.0, 0.0, 0.88), lens=42.0, width=960, height=540, samples=28)
    render_view(scene, RENDERS_DIR / "lineup_back.png", cam_loc=(0.0, 3.85, 1.15), target=(0.0, 0.0, 0.88), lens=42.0, width=960, height=540, samples=24)
    render_view(scene, RENDERS_DIR / "faces_closeup.png", cam_loc=(0.0, -1.75, 1.62), target=(0.0, 0.0, 1.56), lens=48.0, width=960, height=540, samples=28)

    make_contact_sheet(
        [
            ("LINEUP FRONT", RENDERS_DIR / "lineup_front.png"),
            ("LINEUP 3/4", RENDERS_DIR / "lineup_3quarter.png"),
            ("LINEUP BACK", RENDERS_DIR / "lineup_back.png"),
            ("HEAD / PROP CLOSEUP", RENDERS_DIR / "faces_closeup.png"),
        ],
        RENDERS_DIR / "phase04_contact_sheet.png",
        cols=2,
        tile_w=640,
        tile_h=360,
        title="PHASE 4 — West Road Core Cast (Inez, Deni, LadderWorker — Rigged, 3 Clips Each)",
    )

    MANIFEST_PATH.write_text(json.dumps({"count": len(exported), "characters": exported}, indent=2) + "\n")
    print(f"PHASE 4 BUILD COMPLETE: {len(exported)} rigged characters exported")


if __name__ == "__main__":
    main()
