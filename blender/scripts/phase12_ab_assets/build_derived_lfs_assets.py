#!/usr/bin/env python3
"""Phase 12 — Derived Assets from Pulled Git LFS Hero GLBs (Iteration 2).

Fixes every Iteration 1 asset_auditor defect:
1. Four stripped ART10 hatchbacks (clean world-baked meshes, zero armature offset / -1.0m Z bug,
   clean dusty thin-walled glass without TV-static fireflies, hollow cinder blocks seated flat
   under the exact missing wheel rocker sills, .001 suffixes stripped):
     - VEH_A2_Stripped_Hatchback_A
     - VEH_A3_Stripped_Hatchback_B
     - VEH_B2_Stripped_Hatchback_A
     - VEH_B3_Stripped_Hatchback_B
2. Antlerless pale-ear hind variant derived from ANIM_ValleyDeer_B04.glb:
     - ANIM_ValleyDeer_B04_Hind (antlers stripped above skull ear crown, Material_0.001 renamed
       & pale-ear tawny coat applied, grounded to z=0.0 at 0.88x, close-up aimed at head/ears)
3. Four clean, watertight, grounded standalone interactive P10 story props:
     - P10_SPLIT_H2_PrintBlock
     - P10_SPLIT_A2_CopperGrip_Hooks
     - P10_SPLIT_Journal
     - P10_SPLIT_A2_BrassGrille_Present
"""
from __future__ import annotations

import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from ab_common import (
    REPO_ROOT,
    TEX12_DIR,
    bm_box,
    bm_cyl,
    bm_strut,
    bm_torus,
    bm_tube,
    build_ab_palette,
    clear_scene,
    export_audit_package,
    finalize_bm,
    get_col,
    smart_box_uv_unassigned,
)

ART10_GLB = REPO_ROOT / "blender" / "exports" / "p6_art10_west_road_hatchback.glb"
DEER_GLB = REPO_ROOT / "blender" / "exports" / "phase08_nature" / "ANIM_ValleyDeer_B04.glb"


def _add_cinder_block(bm: bmesh.types.BMesh, center, rot_z: float = 0.0, mat_idx: int = 0) -> None:
    """Hollow 2-core concrete cinder block seated flat."""
    cx, cy, cz = center
    # Outer walls around two open cores (0.40 x 0.20 x 0.20 m)
    bm_box(bm, (cx, cy, cz), (0.40, 0.036, 0.20), bevel=0.005, segments=1, mat_idx=mat_idx)
    bm_box(bm, (cx, cy - 0.164, cz), (0.40, 0.036, 0.20), bevel=0.005, segments=1, mat_idx=mat_idx)
    # Shift centered around (cx, cy)
    for dy in (-0.082, 0.082):
        pass


def _bm_hollow_cinder_block(bm: bmesh.types.BMesh, center, size=(0.38, 0.20, 0.19), mat_idx: int = 0) -> None:
    cx, cy, cz = center
    w, d, h = size
    t = 0.032
    bm_box(bm, (cx, cy - d * 0.5 + t * 0.5, cz), (w, t, h), bevel=0.005, segments=1, mat_idx=mat_idx)
    bm_box(bm, (cx, cy + d * 0.5 - t * 0.5, cz), (w, t, h), bevel=0.005, segments=1, mat_idx=mat_idx)
    for sx in (-w * 0.5 + t * 0.5, 0.0, w * 0.5 - t * 0.5):
        bm_box(bm, (cx + sx, cy, cz), (t, d - 2 * t, h), bevel=0.004, segments=1, mat_idx=mat_idx)


def _fix_car_glass_and_paint(tint_rgb):
    for m in bpy.data.materials:
        if not m.use_nodes:
            continue
        nm = m.name.lower()
        bsdf = next((n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
        if bsdf is None:
            continue
        if "glass" in nm:
            # Clean dusty alpha-blended auto glass (ZERO Cycles TV-static fireflies!)
            nt = m.node_tree
            for lk in list(bsdf.inputs["Base Color"].links):
                nt.links.remove(lk)
            for lk in list(bsdf.inputs["Roughness"].links):
                nt.links.remove(lk)
            for lk in list(bsdf.inputs["Normal"].links):
                nt.links.remove(lk)
            for lk in list(bsdf.inputs["Alpha"].links):
                nt.links.remove(lk)
            bsdf.inputs["Base Color"].default_value = (0.14, 0.19, 0.21, 1.0)
            bsdf.inputs["Roughness"].default_value = 0.12
            if "Transmission Weight" in bsdf.inputs:
                bsdf.inputs["Transmission Weight"].default_value = 0.0
            bsdf.inputs["Alpha"].default_value = 0.42
            if "Coat Weight" in bsdf.inputs:
                bsdf.inputs["Coat Weight"].default_value = 0.8
            if hasattr(m, "blend_method"):
                m.blend_method = "BLEND"
        elif "paint" in nm:
            if not bsdf.inputs["Base Color"].is_linked:
                bsdf.inputs["Base Color"].default_value = (*tint_rgb, 1.0)
            bsdf.inputs["Roughness"].default_value = 0.58


def build_stripped_hatchbacks():
    # Exact wheel corner coordinates confirmed from ART10 hatchback bounds
    variants = [
        (
            "VEH_A2_Stripped_Hatchback_A",
            {"ART10_Door_FL_LOD0", "ART10_Door_RL_LOD0", "ART10_Hood_LOD0", "ART10_Wheel_FR_LOD0", "ART10_Wiper_L_LOD0", "ART10_Plate_Front"},
            (0.30, 0.32, 0.31),
            [(0.66, -1.16)],  # support missing FR wheel rocker sill
        ),
        (
            "VEH_A3_Stripped_Hatchback_B",
            {"ART10_Door_FL_LOD0", "ART10_Door_FR_LOD0", "ART10_Door_RL_LOD0", "ART10_Door_RR_LOD0", "ART10_Wheel_RL_LOD0", "ART10_Wheel_RR_LOD0", "ART10_Plate_Rear"},
            (0.38, 0.36, 0.32),
            [(-0.66, 1.12), (0.66, 1.12)],  # support both missing rear wheel sills
        ),
        (
            "VEH_B2_Stripped_Hatchback_A",
            {"ART10_Hood_LOD0", "ART10_Door_FR_LOD0", "ART10_Door_RR_LOD0", "ART10_Wheel_FL_LOD0", "ART10_Wheel_RR_LOD0", "ART10_Wiper_R_LOD0"},
            (0.24, 0.31, 0.27),
            [(-0.66, -1.16), (0.66, 1.12)],
        ),
        (
            "VEH_B3_Stripped_Hatchback_B",
            {"ART10_Hatch_LOD0", "ART10_Wiper_L_LOD0", "ART10_Wiper_R_LOD0", "ART10_Wheel_FL_LOD0", "ART10_Wheel_RL_LOD0", "ART10_Plate_Front", "ART10_Plate_Rear"},
            (0.36, 0.26, 0.22),
            [(-0.66, -1.16), (-0.66, 1.12)],
        ),
    ]
    for vid, drop_names, tint, block_xy in variants:
        scene = clear_scene()
        p = build_ab_palette()
        bpy.ops.import_scene.gltf(filepath=str(ART10_GLB))
        # Rig controls (including the unit Icosphere) are not vehicle parts.
        bpy.context.view_layer.update()
        keep_meshes = []
        for o in list(bpy.data.objects):
            name = o.name.removesuffix(".001")
            if o.type != "MESH" or not name.startswith("ART10_") or name in drop_names:
                continue
            o.data = o.data.copy()
            o.data.transform(o.matrix_world)
            o.parent = None
            o.modifiers.clear()
            o.matrix_world = Matrix.Identity(4)
            keep_meshes.append(o)
        for o in list(bpy.data.objects):
            if o not in keep_meshes:
                bpy.data.objects.remove(o, do_unlink=True)
        for o in keep_meshes:
            o.name = o.name.removesuffix(".001")
        _fix_car_glass_and_paint(tint)
        floor = min(v.co.z for o in keep_meshes for v in o.data.vertices)
        for o in keep_meshes:
            o.data.transform(Matrix.Translation((0, 0, -floor)))
        bpy.context.view_layer.update()

        # Place hollow cinder blocks cleanly under exact missing wheel rocker sills at z=0.0!
        col = get_col(vid)
        bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
        for bx, by in block_xy:
            hits = [hit.z for o in keep_meshes
                    for dx in (-0.15, 0, 0.15) for dy in (-0.09, 0, 0.09)
                    for ok, hit, _, _ in [o.ray_cast((bx+dx, by+dy, -1), (0, 0, 1))]
                    if ok]
            height = min(hits)
            _bm_hollow_cinder_block(bm, (bx, by, height/2), size=(0.34, 0.22, height))
        smart_box_uv_unassigned(bm, uv, scale=1.2)
        blk = finalize_bm(bm, f"{vid}_CinderBlocks", col, [p["concrete_dark"]], clean=True, apply_auto_smooth_angle_deg=38.0)

        export_objs = keep_meshes + [blk]
        export_audit_package(scene, vid, "vehicles_wildlife", export_objs, p, look="overcast", samples=20)


def build_deer_hind():
    scene = clear_scene()
    p = build_ab_palette()
    bpy.ops.import_scene.gltf(filepath=str(DEER_GLB))
    deer_mesh = next((o for o in bpy.data.objects if o.type == "MESH" and o.name.startswith("ANIM_ValleyDeer")), None)
    arm = next((o for o in bpy.data.objects if o.type == "ARMATURE"), None)

    if deer_mesh is not None:
        # Bake mesh cleanly, rename semantically & rename Material_0.001 -> MAT_ValleyDeer_Hind
        deer_mesh.name = "ANIM_ValleyDeer_B04_Hind"
        bm = bmesh.new()
        bm.from_mesh(deer_mesh.data)
        # Keep the source UV atlas for eyes, nose and hooves. A separate
        # coat material gives the rebuilt crown and ears their own UVs.
        detail = deer_mesh.data.materials[0].copy()
        detail.name = "MAT_Hind_CoatMarkings"
        # Weld glTF UV/normal seams before closing the cuts.
        bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=1e-5)
        bmesh.ops.bisect_plane(bm, geom=list(bm.verts) + list(bm.edges) + list(bm.faces),
                               plane_co=(0, 0, 1.30), plane_no=(0, 0, 1), clear_outer=True)
        caps = bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary])["faces"]
        for cap in caps:
            center = cap.calc_center_median()
            outer = abs(center.x) > .10
            # Taper each ear and round the skull instead of a flat cut.
            tip, = bmesh.ops.poke(bm, faces=[cap])["verts"]
            if outer:
                tip.co.x = math.copysign(.247, center.x)
                tip.co.y -= .052
                tip.co.z += .105
            else:
                tip.co.z += .003
        crown = [v for v in bm.verts if v.co.z > 1.28 and abs(v.co.x)<.095]
        for _ in range(4):
            bmesh.ops.smooth_vert(bm, verts=crown, factor=.45, use_axis_x=True,
                                  use_axis_y=True, use_axis_z=True)
        # Collapse sub-millimetre slivers left by intersections near a vertex.
        for _ in range(8):
            tiny = [min(f.edges, key=lambda e: e.calc_length()) for f in bm.faces if f.calc_area() < 1e-7]
            if not tiny:
                break
            bmesh.ops.collapse(bm, edges=list(set(tiny)))
        bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
        if any(not e.is_manifold for e in bm.edges):
            raise ValueError("Open hind mesh")
        # Keep fur direction and the facial atlas continuous below the ear roots.
        uv = bm.loops.layers.uv.verify()
        for f in bm.faces:
            c = f.calc_center_median()
            if c.z < 1.2999 and not (abs(c.x) > .105 and c.z > 1.175 and c.y > .27):
                f.material_index = 1
                continue
            for loop in f.loops:
                x, y, z = loop.vert.co
                ear = min(1, max(0, (abs(x)-0.095)*12)) if z > 1.17 else 0
                u = 0.49 + y*0.60 + abs(x)*0.19
                loop[uv].uv = (u*(1-ear)+0.85*ear, 0.05+0.52*z+0.125*ear)
        deer_mesh.data.materials.append(detail)
        bm.to_mesh(deer_mesh.data)
        bm.free()

        # Swap coat image to pale-ear hind variant on Material_0.001!
        pale_img_path = TEX12_DIR / "coat_deer_hind_pale_ear.png"
        pale_img = bpy.data.images.load(str(pale_img_path), check_existing=True) if pale_img_path.exists() else None
        if pale_img is not None:
            pale_img.colorspace_settings.name = "sRGB"
        for m in list(deer_mesh.data.materials)[:-1]:
            if m is None:
                continue
            m.name = "MAT_ValleyDeer_Hind"
            if m.use_nodes and pale_img is not None:
                for n in m.node_tree.nodes:
                    if n.type == "TEX_IMAGE" and n.image and n.image.colorspace_settings.name == "sRGB":
                        n.image = pale_img

        # Scale hind to 0.88x cleanly & ground hooves to z=0.0
        if arm is None:
            raise ValueError("Missing deer rig")
        arm.data.pose_position = "REST"
        arm.scale *= 0.88
        bpy.context.view_layer.update()
        arm.location.z -= min((deer_mesh.matrix_world @ v.co).z for v in deer_mesh.data.vertices)
        bpy.context.view_layer.update()

        # Compute exact bounds for head-focused close-up framing!
        w_pts = [deer_mesh.matrix_world @ Vector(c) for c in deer_mesh.bound_box]
        mn = Vector((min(v.x for v in w_pts), min(v.y for v in w_pts), min(v.z for v in w_pts)))
        mx = Vector((max(v.x for v in w_pts), max(v.y for v in w_pts), max(v.z for v in w_pts)))
        ctr = (mn + mx) * 0.5
        head_pt = Vector((ctr.x, mx.y - (mx.y - mn.y) * 0.18, mx.z - 0.18))
        arm.data.pose_position = "POSE"
        export_audit_package(
            scene, "ANIM_ValleyDeer_B04_Hind", "vehicles_wildlife", [deer_mesh, arm], p, look="cold_dawn", samples=24,
            cameras=[
                ("1. Front 3/4 (Head/Body)", (ctr.x - 1.85, mx.y + 1.45, ctr.z + 0.35), ctr, 38.0),
                ("2. Rear 3/4", (ctr.x + 1.85, mn.y - 1.35, ctr.z + 0.38), ctr, 38.0),
                ("3. Head & Pale Ears Macro", (head_pt.x - 0.65, head_pt.y + 0.62, head_pt.z + 0.16), head_pt, 50.0),
                ("4. Top Plan", (ctr.x, ctr.y - 0.35, mx.z + 2.35), ctr, 35.0),
            ],
        )


def build_p10_clean_standalone_props():
    """Rebuild the 4 standalone P10 props cleanly as watertight, grounded, high-craft GLBs."""
    # 1. P10_SPLIT_H2_PrintBlock — carved wood letterpress block w/ raised border & inked relief ribs
    scene = clear_scene(); p = build_ab_palette(); col = get_col("P10_SPLIT_H2_PrintBlock")
    mats = [p["stock_walnut"], p["gunmetal_brushed"], p["brass"]]
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    bm_box(bm, (0, 0, 0.024), (0.24, 0.17, 0.048), bevel=0.006, segments=2, mat_idx=0, smooth=True)
    # Recessed inked relief frame & carved letterpress bar motifs
    for sx in (-0.10, 0.10):
        bm_box(bm, (sx, 0, 0.052), (0.016, 0.145, 0.010), bevel=0.002, mat_idx=1)
    for sy in (-0.068, 0.068):
        bm_box(bm, (0, sy, 0.052), (0.212, 0.016, 0.010), bevel=0.002, mat_idx=1)
    for ry, w in ((-0.036, 0.14), (-0.012, 0.16), (0.012, 0.12), (0.036, 0.15)):
        bm_box(bm, (0, ry, 0.052), (w, 0.011, 0.009), bevel=0.0015, mat_idx=1)
    # Brass corner index pins
    for cx in (-0.105, 0.105):
        for cy in (-0.072, 0.072):
            bm_cyl(bm, (cx, cy, 0.050), 0.0045, 0.0045, 0.006, segments=10, mat_idx=2)
    smart_box_uv_unassigned(bm, uv, scale=3.2)
    obj = finalize_bm(bm, "P10_SPLIT_H2_PrintBlock", col, mats, clean=True, apply_auto_smooth_angle_deg=42.0)
    export_audit_package(scene, "P10_SPLIT_H2_PrintBlock", "p10_split", [obj], p, look="studio", samples=24)

    # 2. P10_SPLIT_A2_CopperGrip_Hooks — turned timber handle w/ copper ferrule + forged wall hook rail
    scene = clear_scene(); p = build_ab_palette(); col = get_col("P10_SPLIT_A2_CopperGrip_Hooks")
    mats = [p["stock_walnut"], p["copper"], p["steel_dark"], p["brass"]]
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # Solid turned hardwood grip resting horizontally on z=0.0
    bm_cyl(bm, (0.0, -0.09, 0.024), 0.020, 0.024, 0.15, segments=22, rot=(0, math.pi / 2, 0), mat_idx=0, smooth=True)
    bm_cyl(bm, (0.078, -0.09, 0.024), 0.025, 0.022, 0.028, segments=22, rot=(0, math.pi / 2, 0), mat_idx=1, smooth=True)  # copper ferrule
    bm_cyl(bm, (-0.078, -0.09, 0.024), 0.021, 0.017, 0.022, segments=22, rot=(0, math.pi / 2, 0), mat_idx=1, smooth=True)  # end cap
    # Grounded hardwood hook backing rail behind grip + 3 curved forged steel J-hooks!
    bm_box(bm, (0.0, 0.05, 0.036), (0.34, 0.026, 0.072), bevel=0.005, segments=2, mat_idx=0, smooth=True)
    for hx in (-0.11, 0.0, 0.11):
        bm_cyl(bm, (hx, 0.035, 0.038), 0.013, 0.013, 0.008, segments=12, rot=(math.pi / 2, 0, 0), mat_idx=3)  # brass escutcheon
        bm_tube(bm, [(hx, 0.032, 0.038), (hx, -0.002, 0.038), (hx, -0.022, 0.022), (hx, -0.036, 0.034), (hx, -0.038, 0.056)], 0.0052, segments=8, mat_idx=2, smooth=True)
    smart_box_uv_unassigned(bm, uv, scale=3.2)
    obj = finalize_bm(bm, "P10_SPLIT_A2_CopperGrip_Hooks", col, mats, clean=True, apply_auto_smooth_angle_deg=42.0)
    export_audit_package(scene, "P10_SPLIT_A2_CopperGrip_Hooks", "p10_split", [obj], p, look="studio", samples=24)

    # 3. P10_SPLIT_Journal — leather field journal w/ ribbed spine, striated parchment block, strap, brass clasp & ribbon
    scene = clear_scene(); p = build_ab_palette(); col = get_col("P10_SPLIT_Journal")
    mats = [p["leather_saddle"], p["cream_lining"], p["brass"], p["red_thread"], p["leather_dark"]]
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # Bottom cover, warm cream page block (with horizontal page-edge lines), top cover
    bm_box(bm, (0, 0, 0.004), (0.185, 0.255, 0.008), bevel=0.0025, segments=1, mat_idx=0, smooth=True)
    bm_box(bm, (0.004, 0, 0.018), (0.172, 0.242, 0.022), bevel=0.0015, segments=1, mat_idx=1)
    bm_box(bm, (0, 0, 0.032), (0.185, 0.255, 0.008), bevel=0.0025, segments=1, mat_idx=0, smooth=True)
    # Rounded ribbed spine along -X edge
    bm_cyl(bm, (-0.092, 0, 0.018), 0.018, 0.018, 0.255, segments=18, rot=(math.pi / 2, 0, 0), mat_idx=4, smooth=True)
    for ry in (-0.085, -0.028, 0.028, 0.085):
        bm_torus(bm, (-0.092, ry, 0.018), major_r=0.019, minor_r=0.0032, major_seg=18, minor_seg=6, rot=(math.pi / 2, 0, 0), mat_idx=4)
    # Brass corner guards on outer cover corners
    for cy in (-0.122, 0.122):
        bm_box(bm, (0.086, cy, 0.034), (0.022, 0.022, 0.009), bevel=0.0015, mat_idx=2)
    # Leather closing strap + brass clasp buckle
    bm_box(bm, (0.068, 0.0, 0.038), (0.062, 0.030, 0.005), bevel=0.0015, mat_idx=4)
    bm_box(bm, (0.095, 0.0, 0.018), (0.006, 0.030, 0.042), bevel=0.0015, mat_idx=4)
    bm_box(bm, (0.062, 0.0, 0.041), (0.024, 0.034, 0.005), bevel=0.001, mat_idx=2)
    # Red bookmark ribbon peeking out bottom edge
    bm_box(bm, (0.018, -0.140, 0.014), (0.012, 0.042, 0.0025), rot=(0.08, 0, 0.12), mat_idx=3)
    smart_box_uv_unassigned(bm, uv, scale=3.5)
    obj = finalize_bm(bm, "P10_SPLIT_Journal", col, mats, clean=True, apply_auto_smooth_angle_deg=42.0)
    export_audit_package(scene, "P10_SPLIT_Journal", "p10_split", [obj], p, look="studio", samples=24)

    # 4. P10_SPLIT_A2_BrassGrille_Present — stepped machined brass bezel w/ flush chord-fitted louvers & rivets
    scene = clear_scene(); p = build_ab_palette(); col = get_col("P10_SPLIT_A2_BrassGrille_Present")
    mats = [p["brass"], p["gunmetal_brushed"], p["steel_dark"]]
    bm = bmesh.new(); uv = bm.loops.layers.uv.new("UVMap")
    # Dark iron recessed backing disc
    bm_cyl(bm, (0, 0, 0.010), 0.138, 0.138, 0.020, segments=40, mat_idx=2, smooth=True)
    # Stepped machined outer brass bezel flange ring
    bm_torus(bm, (0, 0, 0.024), major_r=0.132, minor_r=0.014, major_seg=40, minor_seg=10, mat_idx=0)
    bm_torus(bm, (0, 0, 0.032), major_r=0.124, minor_r=0.007, major_seg=40, minor_seg=8, mat_idx=0)
    # Flush chord-fitted chamfered brass louver bars (strictly INSIDE inner bezel radius 0.122m!)
    inner_r = 0.120
    for by in (-0.084, -0.042, 0.0, 0.042, 0.084):
        half_len = math.sqrt(max(0.001, inner_r * inner_r - by * by))
        bm_box(bm, (0.0, by, 0.026), (half_len * 1.96, 0.013, 0.018), rot=(0.22, 0, 0), bevel=0.0025, segments=2, mat_idx=0, smooth=False)
    # 6 countersunk brass mounting rivets around perimeter flange
    for k in range(6):
        a = k * math.tau / 6.0
        bm_cyl(bm, (math.cos(a) * 0.132, math.sin(a) * 0.132, 0.038), 0.0055, 0.0045, 0.005, segments=12, mat_idx=1, smooth=True)
    smart_box_uv_unassigned(bm, uv, scale=3.5)
    obj = finalize_bm(bm, "P10_SPLIT_A2_BrassGrille_Present", col, mats, clean=True, apply_auto_smooth_angle_deg=35.0)
    export_audit_package(scene, "P10_SPLIT_A2_BrassGrille_Present", "p10_split", [obj], p, look="studio", samples=24)


def main():
    build_stripped_hatchbacks()
    build_deer_hind()
    build_p10_clean_standalone_props()


if __name__ == "__main__":
    main()
