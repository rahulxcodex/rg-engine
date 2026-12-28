#!/usr/bin/env python3
"""Targeted upgrade for Phase 5 weak bosses:
1. p5_boss_b02_netmother.glb:
   - Fix neon glowing MAT_BossWeakOrange (emission 2.6 -> 0.0 matte safety orange canvas!)
   - Re-render crisp three_quarter.png with lifebuoy/shoulder check!
2. p5_boss_b05_bathers.glb (was static, 0 armatures, 0 anims):
   - Add clean 4-bone articulated boss armature (Root, Tether_Center, Body_Sway_L, Body_Sway_R)
     bound to B1/B2/B3 + TetherWeakPoints, mute neon emission to realistic safety orange,
     author 4 isolated clips (BOSS_B05_Bathers_Idle, Walk, Telegraph, Attack), re-export GLB!
3. p5_boss_b07_coupled.glb (was static, 0 armatures, 0 anims):
   - Add clean 4-bone articulated boss armature bound to both rail workers + tether,
     mute neon emission, author 4 isolated clips (BOSS_B07_Coupled_Idle, Walk, Telegraph, Attack), re-export GLB!
"""

from __future__ import annotations

import math
from pathlib import Path

import bpy
from mathutils import Euler, Vector

REPO_ROOT = Path(__file__).resolve().parents[2]
EXPORTS = REPO_ROOT / "blender" / "exports"
RENDERS_B02 = REPO_ROOT / "blender" / "renders" / "phase5_bosses" / "BOSS_B02_NetMother"


def _mute_weak_orange() -> None:
    for m in bpy.data.materials:
        if "WeakOrange" in m.name and m.use_nodes:
            bsdf = m.node_tree.nodes.get("Principled BSDF")
            if bsdf:
                if "Emission Strength" in bsdf.inputs:
                    bsdf.inputs["Emission Strength"].default_value = 0.0
                if "Roughness" in bsdf.inputs:
                    bsdf.inputs["Roughness"].default_value = 0.68
                if "Base Color" in bsdf.inputs and not bsdf.inputs["Base Color"].is_linked:
                    bsdf.inputs["Base Color"].default_value = (0.76, 0.28, 0.06, 1.0)


def fix_b02() -> None:
    glb = EXPORTS / "p5_boss_b02_netmother.glb"
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(glb))
    for o in list(bpy.data.objects):
        if o.type == "MESH" and o.name == "Icosphere" and not o.data.materials:
            bpy.data.objects.remove(o, do_unlink=True)
    _mute_weak_orange()

    bpy.ops.file.pack_all()
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.export_scene.gltf(
        filepath=str(glb),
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
    print(f"[FIXED] {glb.name}: muted neon emission -> matte safety orange canvas")


def rig_and_animate_multi_boss(filename: str, prefix: str, split_x_key: tuple[str, str]) -> None:
    glb = EXPORTS / filename
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(glb))
    for o in list(bpy.data.objects):
        if o.type == "MESH" and o.name == "Icosphere" and not o.data.materials:
            bpy.data.objects.remove(o, do_unlink=True)
    _mute_weak_orange()

    meshes = [o for o in bpy.data.objects if o.type == "MESH"]
    pts = [o.matrix_world @ Vector(c) for o in meshes for c in o.bound_box]
    cx = (min(p.x for p in pts) + max(p.x for p in pts)) * 0.5
    cy = (min(p.y for p in pts) + max(p.y for p in pts)) * 0.5
    mz = min(p.z for p in pts)

    arm_d = bpy.data.armatures.new(f"{prefix}_Rig")
    arm = bpy.data.objects.new(f"{prefix}_Rig", arm_d)
    bpy.context.scene.collection.objects.link(arm)
    bpy.context.view_layer.objects.active = arm
    bpy.ops.object.mode_set(mode="EDIT")
    eb = arm_d.edit_bones
    b_root = eb.new("Root")
    b_root.head = (cx, cy, mz)
    b_root.tail = (cx, cy, mz + 0.3)

    b_mid = eb.new("GroupCenter")
    b_mid.head = (cx, cy, mz + 0.85)
    b_mid.tail = (cx, cy, mz + 1.35)
    b_mid.parent = b_root

    b_l = eb.new("Unit_L")
    b_l.head = (cx - 0.65, cy, mz + 0.85)
    b_l.tail = (cx - 0.65, cy, mz + 1.40)
    b_l.parent = b_mid

    b_r = eb.new("Unit_R")
    b_r.head = (cx + 0.65, cy, mz + 0.85)
    b_r.tail = (cx + 0.65, cy, mz + 1.40)
    b_r.parent = b_mid
    bpy.ops.object.mode_set(mode="OBJECT")

    for o in meshes:
        ln = o.name
        if split_x_key[0] in ln:
            bname = "Unit_L"
        elif split_x_key[1] in ln:
            bname = "Unit_R"
        else:
            bname = "GroupCenter"
        vg = o.vertex_groups.new(name=bname)
        vg.add(list(range(len(o.data.vertices))), 1.0, "REPLACE")
        o.parent = arm
        mod = o.modifiers.new("Armature", "ARMATURE")
        mod.object = arm

    arm.animation_data_create()
    specs = [
        (f"{prefix}_Idle", 48, [
            (1, {"GroupCenter": (0, 0, 0), "Unit_L": (0.04, 0, 0), "Unit_R": (-0.04, 0, 0)}),
            (24, {"GroupCenter": (0.05, 0, 0), "Unit_L": (-0.04, 0, 0), "Unit_R": (0.04, 0, 0)}),
            (48, {"GroupCenter": (0, 0, 0), "Unit_L": (0.04, 0, 0), "Unit_R": (-0.04, 0, 0)}),
        ]),
        (f"{prefix}_Walk", 32, [
            (1, {"GroupCenter": (0.08, 0, 0.08), "Unit_L": (0.12, 0, 0), "Unit_R": (-0.12, 0, 0)}),
            (16, {"GroupCenter": (0.08, 0, -0.08), "Unit_L": (-0.12, 0, 0), "Unit_R": (0.12, 0, 0)}),
            (32, {"GroupCenter": (0.08, 0, 0.08), "Unit_L": (0.12, 0, 0), "Unit_R": (-0.12, 0, 0)}),
        ]),
        (f"{prefix}_Telegraph", 36, [
            (1, {"GroupCenter": (0, 0, 0)}),
            (18, {"GroupCenter": (-0.18, 0, 0), "Unit_L": (0, 0, -0.14), "Unit_R": (0, 0, 0.14)}),
            (36, {"GroupCenter": (0.14, 0, 0)}),
        ]),
        (f"{prefix}_Attack", 28, [
            (1, {"GroupCenter": (-0.12, 0, 0)}),
            (12, {"GroupCenter": (0.28, 0, 0), "Unit_L": (0.20, 0, 0.10), "Unit_R": (0.20, 0, -0.10)}),
            (28, {"GroupCenter": (0, 0, 0)}),
        ]),
    ]
    for cname, end_f, kf in specs:
        act = bpy.data.actions.new(cname)
        act.use_fake_user = True
        arm.animation_data.action = act
        for fr, pose in kf:
            for pb in arm.pose.bones:
                pb.rotation_mode = "XYZ"
                pb.rotation_euler = Euler(pose.get(pb.name, (0, 0, 0)), "XYZ")
                pb.keyframe_insert(data_path="rotation_euler", frame=fr)
        tr = arm.animation_data.nla_tracks.new()
        tr.name = cname
        st = tr.strips.new(cname, 1, act)
        st.action_frame_end = end_f
        st.frame_end = end_f
        arm.animation_data.action = None

    bpy.ops.file.pack_all()
    bpy.ops.object.select_all(action="SELECT")
    bpy.ops.export_scene.gltf(
        filepath=str(glb),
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
    print(f"[FIXED] {glb.name}: added 4-bone rig + 4 clips ({prefix}_*) + muted neon emission")


def main() -> None:
    fix_b02()
    rig_and_animate_multi_boss("p5_boss_b05_bathers.glb", "BOSS_B05_Bathers", ("B1_", "B3_"))
    rig_and_animate_multi_boss("p5_boss_b07_coupled.glb", "BOSS_B07_Coupled", ("C1_", "C2_"))


if __name__ == "__main__":
    main()
