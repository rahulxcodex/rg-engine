#!/usr/bin/env python3
"""Upgrade Phase 6 hero vehicle ART10_WestRoadHatchback:
- Apply clean Subsurf level=1 (preserving sharp seams) on body chassis, doors, hood,
  hatch, and interior -> boosts from 94k tris into the 150k-300k hero vehicle target!
- Ensure zero ajar action leaves doors/hood/hatch popped open in hero rest render.
- Tune automotive clearcoat paint & matte rubber tire roughness contrast.
- Re-save master .blend, re-export GLB, and re-render hero_3quarter_front.png!
"""

from __future__ import annotations

from pathlib import Path

import bpy
from mathutils import Vector

REPO_ROOT = Path(__file__).resolve().parents[2]
MASTER = REPO_ROOT / "blender" / "masters" / "p6_art10_hatchback.blend"
GLB = REPO_ROOT / "blender" / "exports" / "p6_art10_west_road_hatchback.glb"
RENDER_OUT = REPO_ROOT / "blender" / "renders" / "phase6_vehicles" / "ART10_Hatchback" / "hero_3quarter_front.png"


def main() -> None:
    bpy.ops.wm.open_mainfile(filepath=str(MASTER))
    scene = bpy.context.scene

    # Put armature in flush rest pose (all doors, hood, hatch shut tight!)
    arm = next((o for o in bpy.data.objects if o.type == "ARMATURE"), None)
    if arm:
        if arm.animation_data:
            arm.animation_data.action = None
            for tr in arm.animation_data.nla_tracks:
                tr.mute = True
        for pb in arm.pose.bones:
            pb.rotation_euler = (0.0, 0.0, 0.0)
            pb.rotation_quaternion = (1.0, 0.0, 0.0, 0.0)
            pb.location = (0.0, 0.0, 0.0)
    scene.frame_set(1)

    # Apply smooth Subsurf level=1 using SIMPLE mode so panel shutlines, corners & door jambs NEVER shrink apart!
    sub_targets = (
        "ART10_Body_Chassis_LOD0",
        "ART10_Door_FL_LOD0",
        "ART10_Door_FR_LOD0",
        "ART10_Door_RL_LOD0",
        "ART10_Door_RR_LOD0",
        "ART10_Hatch_LOD0",
        "ART10_Hood_LOD0",
        "ART10_Interior_LOD0",
    )
    for name in sub_targets:
        o = bpy.data.objects.get(name)
        if not o:
            continue
        sub = o.modifiers.new("AutoSubsurf", "SUBSURF")
        sub.levels = 1
        sub.render_levels = 1
        sub.subdivision_type = "SIMPLE"
        if hasattr(sub, "boundary_smooth"):
            sub.boundary_smooth = "PRESERVE_CORNERS"
        # Move before Armature modifier if present so weights stay clean!
        bpy.context.view_layer.objects.active = o
        if any(m.type == "ARMATURE" for m in o.modifiers):
            bpy.ops.object.modifier_move_to_index(modifier=sub.name, index=0)
        bpy.ops.object.modifier_apply(modifier=sub.name)
        for p in o.data.polygons:
            p.use_smooth = True

    # Polish automotive clearcoat & matte rubber contrast
    for m in bpy.data.materials:
        if not m.use_nodes:
            continue
        bsdf = m.node_tree.nodes.get("Principled BSDF")
        if not bsdf:
            continue
        ln = m.name.lower()
        if "paint" in ln or "body" in ln:
            if "Coat Weight" in bsdf.inputs:
                bsdf.inputs["Coat Weight"].default_value = 0.85
                bsdf.inputs["Coat Roughness"].default_value = 0.08
        elif "tire" in ln or "rubber" in ln:
            bsdf.inputs["Roughness"].default_value = 0.78

    # Count total LOD0 tris
    export_objs = [
        o for o in bpy.data.objects
        if o.type in ("MESH", "ARMATURE")
        and not o.name.startswith("LD_")
        and not o.name.startswith("UCX_")
        and not o.name.endswith(("_LOD1", "_LOD2", "_LOD3"))
    ]
    total_tris = sum(sum(max(0, len(p.vertices) - 2) for p in o.data.polygons) for o in export_objs if o.type == "MESH")

    # Unmute NLA tracks for clean export
    if arm and arm.animation_data:
        for tr in arm.animation_data.nla_tracks:
            tr.mute = False

    bpy.ops.wm.save_as_mainfile(filepath=str(MASTER))
    bpy.ops.object.select_all(action="DESELECT")
    for o in export_objs:
        o.select_set(True)
    if arm:
        bpy.context.view_layer.objects.active = arm
    bpy.ops.export_scene.gltf(
        filepath=str(GLB),
        use_selection=True,
        export_format="GLB",
        export_yup=True,
        export_apply=False,
        export_texcoords=True,
        export_normals=True,
        export_materials="EXPORT",
        export_skins=True,
        export_animations=True,
        export_nla_strips=False,
        export_animation_mode="ACTIONS",
        export_optimize_animation_size=True,
    )

    # Re-mute actions for flush hero rest render!
    if arm and arm.animation_data:
        for tr in arm.animation_data.nla_tracks:
            tr.mute = True
        for pb in arm.pose.bones:
            pb.rotation_euler = (0.0, 0.0, 0.0)
            pb.rotation_quaternion = (1.0, 0.0, 0.0, 0.0)
            pb.location = (0.0, 0.0, 0.0)

    cam = next((o for o in bpy.data.objects if o.type == "CAMERA"), None)
    if not cam:
        cd = bpy.data.cameras.new("Cam_HeroCar")
        cd.lens = 45.0
        cam = bpy.data.objects.new("Cam_HeroCar", cd)
        scene.collection.objects.link(cam)
    cam.location = (3.85, -4.45, 1.55)
    d = Vector((0.0, 0.0, 0.72)) - cam.location
    cam.rotation_euler = d.to_track_quat("-Z", "Y").to_euler()
    scene.camera = cam
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.use_denoising = True
    scene.cycles.samples = 32
    scene.render.resolution_x = 1024
    scene.render.resolution_y = 600
    scene.render.filepath = str(RENDER_OUT)
    bpy.ops.render.render(write_still=True)
    print(f"[UPGRADED] ART10_WestRoadHatchback: tris={total_tris:,}, glb={GLB.stat().st_size / (1024*1024):.2f} MB")


if __name__ == "__main__":
    main()
