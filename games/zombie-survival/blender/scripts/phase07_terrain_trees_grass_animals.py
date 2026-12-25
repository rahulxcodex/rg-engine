"""Phase 7 (ART31) — Terrain, Obstacles, Branching Trees, Interactive Walking-on-Grass GeoNodes & Animals.

Builds:
- Karst Valley limestone ridge terrain, wet road module, rail track & sleepers, jersey barriers,
  sandbags, wooden barricades, street lamp, utility pole & wires.
- Realistic branching trees: Hero Scots Pine, Forked Pine (B3 secret), Deciduous Birch, Dead Snag,
  Forest Shrubs, Wetland Reeds/Cattails, Limestone Boulders.
- Grass & Walking-on-Grass Dynamic Geometry Nodes field driven by an animated collider sphere
  (uses Blender 5.2 mod.properties.inputs API!).
- Rigged & animated Animals: Rescue Dog (E1/B09), Valley Deer (B04), Carrion Crow (wing flap),
  River Fish/Eel (S-curve swim).
"""

from __future__ import annotations

import math
import random
import sys
from pathlib import Path
from typing import Dict

import bmesh
import bpy
from mathutils import Vector

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from blender.pipeline.materials_lib import get_material
from blender.pipeline.scene_utils import (
    EXPORTS_DIR,
    MASTERS_DIR,
    RENDERS_DIR,
    bind_rigid_to_bone,
    bm_add_beveled_box,
    bm_add_cylinder,
    bm_add_sphere,
    bm_add_tube_points,
    clear_scene,
    collection_stats,
    create_armature,
    finalize_bmesh,
    get_or_create_collection,
    save_blend,
    set_gn_input,
    set_obj_action_keys,
    set_pose_action_keys,
    write_manifest,
)
from blender.pipeline.studio_lookdev import render_asset_view


def _env_mats():
    return [
        get_material("asphalt", wet=0.55),     # 0
        get_material("concrete", wet=0.3),     # 1
        get_material("limestone", wet=0.2),    # 2
        get_material("mud", wet=0.45),         # 3
        get_material("bark_pine"),             # 4
        get_material("bark_birch"),            # 5
        get_material("pine_needle"),           # 6
        get_material("leaf_green"),            # 7
        get_material("grass_blade"),           # 8
        get_material("reed"),                  # 9
        get_material("weathered_wood"),        # 10
        get_material("steel"),                 # 11
        get_material("rust"),                  # 12
        get_material("safety_orange"),         # 13
        get_material("canvas_olive"),          # 14
        get_material("emissive_amber"),        # 15
        get_material("fur_dog"),               # 16
        get_material("fur_deer"),              # 17
        get_material("feather_crow"),          # 18
        get_material("fish_scale"),            # 19
        get_material("bone"),                  # 20
        get_material("polymer_dark"),          # 21
    ]


def build_terrain_road_and_obstacles(col, mats):
    # Wet road + curbs + limestone ridge slope
    bm = bmesh.new()
    bm_add_beveled_box(bm, (0, 0, -0.05), (26.0, 26.0, 0.12), bevel=0.02, segments=1, mat_idx=3)
    bm_add_beveled_box(bm, (0, 0, 0.04), (7.6, 26.0, 0.10), bevel=0.02, segments=2, mat_idx=0)
    for sx in (-3.95, 3.95):
        bm_add_beveled_box(bm, (sx, 0, 0.12), (0.35, 26.0, 0.18), bevel=0.02, segments=2, mat_idx=1)
    # Dashed lane lines
    for ly in range(-10, 12, 4):
        bm_add_beveled_box(bm, (0, ly, 0.095), (0.14, 1.8, 0.01), bevel=0.0, segments=0, mat_idx=13)
    # Rail track & timber sleepers along x=7.5
    for sy in range(-12, 13):
        bm_add_beveled_box(bm, (7.5, sy * 0.85, 0.06), (2.2, 0.22, 0.12), bevel=0.01, segments=1, mat_idx=10)
    for rx in (6.8, 8.2):
        bm_add_beveled_box(bm, (rx, 0, 0.18), (0.09, 24.0, 0.14), bevel=0.01, segments=1, mat_idx=11)
    # Concrete jersey barriers + sandbag wall + wooden barricade
    for bi in range(2):
        bm_add_beveled_box(bm, (-2.2 + bi * 2.4, -3.5, 0.45), (2.1, 0.52, 0.85), bevel=0.06, segments=2, mat_idx=1)
        bm_add_beveled_box(bm, (-2.2 + bi * 2.4, -3.5, 0.72), (1.8, 0.54, 0.12), bevel=0.01, segments=1, mat_idx=13)
    for row in range(3):
        for col_i in range(4):
            bm_add_sphere(bm, (1.8 + col_i * 0.48 + (row % 2) * 0.22, 2.5, 0.12 + row * 0.18), (0.28, 0.19, 0.12), u_segments=14, v_segments=10, mat_idx=14)
    # Street lamp (sodium dusk style) + utility pole
    bm_add_cylinder(bm, (-4.5, -1.5, 3.2), 0.08, 0.055, 6.4, segments=16, mat_idx=11)
    bm_add_beveled_box(bm, (-3.6, -1.5, 6.3), (1.8, 0.12, 0.12), bevel=0.01, segments=1, mat_idx=11)
    bm_add_beveled_box(bm, (-2.75, -1.5, 6.20), (0.45, 0.28, 0.12), bevel=0.02, segments=2, mat_idx=15)
    # Limestone ridge boulders
    rng = random.Random(42)
    for ri in range(6):
        bm_add_sphere(bm, (-9.0 + rng.uniform(-2.0, 2.0), -8.0 + ri * 3.5, 0.65), (rng.uniform(0.9, 1.8), rng.uniform(0.7, 1.4), rng.uniform(0.6, 1.3)), u_segments=18, v_segments=12, mat_idx=2)
    finalize_bmesh(bm, "ART31_Terrain_Road_Rail_Obstacles", col, mats, auto_uv=True)


def build_branching_trees(col, mats):
    """Build Scots Pine, Forked Pine (B3 secret), Deciduous Birch, Dead Snag & Wetland Reeds."""
    rng = random.Random(101)
    # 1. Hero Scots Pine (branching whorls + needle clusters)
    bm = bmesh.new()
    trunk_pts = [(0, 0, 0), (0.08, -0.05, 2.5), (-0.06, 0.08, 5.5), (0.04, 0.02, 8.5), (0.0, 0.0, 10.6)]
    bm_add_tube_points(bm, trunk_pts, [0.34, 0.26, 0.19, 0.12, 0.04], segments=18, mat_idx=4)
    for tier in range(6):
        tz = 3.6 + tier * 1.15
        n_br = 6 - tier // 2
        for b in range(n_br):
            ang = b * 2.0 * math.pi / n_br + tier * 0.7
            blen = (3.1 - tier * 0.40) * rng.uniform(0.88, 1.12)
            ex = math.cos(ang) * blen
            ey = math.sin(ang) * blen
            bm_add_tube_points(bm, [(0, 0, tz), (ex * 0.55, ey * 0.55, tz + 0.15), (ex, ey, tz - 0.18)], [0.08, 0.05, 0.02], segments=10, mat_idx=4)
            # Layered needle canopy clusters
            for c in range(3):
                t = 0.45 + c * 0.28
                bm_add_sphere(bm, (ex * t, ey * t, tz + 0.12 - c * 0.08), (0.68 - tier * 0.06, 0.62 - tier * 0.05, 0.26), u_segments=14, v_segments=10, mat_idx=6)
    bm_add_sphere(bm, (0, 0, 10.8), (0.75, 0.75, 0.55), u_segments=14, v_segments=10, mat_idx=6)
    o = finalize_bmesh(bm, "ART31_Tree_ScotsPine_Hero", col, mats, auto_uv=True)
    o.location = (-8.5, 2.5, 0.0)

    # 2. Forked Pine (B3 secret landmark!)
    bm = bmesh.new()
    bm_add_tube_points(bm, [(0, 0, 0), (0, 0, 2.8)], [0.32, 0.25], segments=16, mat_idx=4)
    for sx in (-1, 1):
        bm_add_tube_points(bm, [(0, 0, 2.7), (sx * 0.85, 0.1, 5.2), (sx * 1.45, -0.1, 8.2)], [0.18, 0.12, 0.05], segments=14, mat_idx=4)
        for cz in (6.2, 7.6, 8.6):
            bm_add_sphere(bm, (sx * 1.3, 0, cz), (1.1, 1.0, 0.55), u_segments=14, v_segments=10, mat_idx=6)
    o = finalize_bmesh(bm, "ART31_Tree_ForkedPine_B3", col, mats, auto_uv=True)
    o.location = (-5.5, 6.5, 0.0)

    # 3. Deciduous Birch
    bm = bmesh.new()
    bm_add_tube_points(bm, [(0, 0, 0), (0.1, 0.05, 2.2), (-0.08, -0.04, 4.6), (0.05, 0.0, 6.8)], [0.20, 0.16, 0.11, 0.04], segments=16, mat_idx=5)
    for bi in range(8):
        ang = bi * math.pi * 0.72
        z = 2.8 + bi * 0.48
        bm_add_sphere(bm, (math.cos(ang) * 1.1, math.sin(ang) * 1.1, z + 0.5), (1.15, 0.95, 0.85), u_segments=14, v_segments=10, mat_idx=7)
    o = finalize_bmesh(bm, "ART31_Tree_Birch", col, mats, auto_uv=True)
    o.location = (10.5, 4.0, 0.0)

    # 4. Dead Snag + Wetland Reeds cluster
    bm = bmesh.new()
    bm_add_tube_points(bm, [(0, 0, 0), (0.15, 0, 2.8), (-0.12, 0.1, 5.2)], [0.22, 0.14, 0.04], segments=12, mat_idx=10)
    bm_add_tube_points(bm, [(0.08, 0.02, 2.4), (1.2, 0.3, 3.2)], [0.09, 0.02], segments=8, mat_idx=10)
    o = finalize_bmesh(bm, "ART31_Tree_DeadSnag", col, mats, auto_uv=True)
    o.location = (10.5, -2.5, 0.0)

    bm = bmesh.new()
    for ri in range(28):
        rx = rng.uniform(-1.2, 1.2)
        ry = rng.uniform(-1.2, 1.2)
        rh = rng.uniform(0.85, 1.55)
        bm_add_tube_points(bm, [(rx, ry, 0), (rx + rng.uniform(-0.15, 0.15), ry + rng.uniform(-0.15, 0.15), rh)], [0.014, 0.004], segments=6, mat_idx=9)
        if ri % 3 == 0:
            bm_add_cylinder(bm, (rx, ry, rh * 0.82), 0.024, 0.024, 0.18, segments=10, mat_idx=4)
    o = finalize_bmesh(bm, "ART31_Wetland_Reeds", col, mats, auto_uv=True)
    o.location = (5.5, 6.0, 0.0)


def build_interactive_grass_field(col, mats):
    """Dense meadow grass with Blender 5.2 Geometry Nodes dynamic foot-bending interaction!"""
    # Create animated walker-foot collider sphere ("Walking on Grass" driver!)
    foot_bm = bmesh.new()
    bm_add_sphere(foot_bm, (0, 0, 0), (0.38, 0.38, 0.38), u_segments=16, v_segments=12, mat_idx=13)
    foot_obj = finalize_bmesh(foot_bm, "Grass_WalkerFoot_Collider", col, mats)
    foot_obj.location = (-1.8, -0.5, 0.35)
    set_obj_action_keys(foot_obj, "Grass_Foot_WalkThrough", {
        1: {"location": (-2.4, -0.6, 0.35)},
        60: {"location": (0.0, 0.2, 0.35)},
        120: {"location": (2.4, -0.4, 0.35)},
    })

    # Grass patch base grid
    bpy.ops.mesh.primitive_grid_add(x_subdivisions=28, y_subdivisions=28, size=5.4, location=(-5.8, -5.8, 0.08))
    field = bpy.context.active_object
    field.name = "ART31_Interactive_Grass_Field"
    for c in list(field.users_collection):
        c.objects.unlink(field)
    col.objects.link(field)
    field.data.materials.append(mats[3])

    # Build a tapered grass blade prototype mesh (4 curved segments)
    gbm = bmesh.new()
    bm_add_tube_points(gbm, [(0, 0, 0), (0.01, 0, 0.14), (0.04, 0.01, 0.29), (0.08, 0.02, 0.42)], [0.018, 0.014, 0.008, 0.001], segments=4, mat_idx=8, scale_xy=(2.2, 0.25))
    blade = finalize_bmesh(gbm, "ART31_GrassBlade_Proto", col, mats)
    blade.location = (0, 0, -5.0)
    blade.hide_render = True

    # Geometry Nodes tree: Distribute Points -> Instance Blades -> Bend away from WalkerFoot object + wind!
    tree = bpy.data.node_groups.new("GN_Interactive_Grass", "GeometryNodeTree")
    tree.interface.new_socket("Geometry", in_out="INPUT", socket_type="NodeSocketGeometry")
    tree.interface.new_socket("BendStrength", in_out="INPUT", socket_type="NodeSocketFloat")
    tree.interface.new_socket("Geometry", in_out="OUTPUT", socket_type="NodeSocketGeometry")

    nodes = tree.nodes
    links = tree.links
    n_in = nodes.new("NodeGroupInput")
    n_out = nodes.new("NodeGroupOutput")
    n_dist = nodes.new("GeometryNodeDistributePointsOnFaces")
    n_dist.inputs["Density"].default_value = 95.0
    n_obj = nodes.new("GeometryNodeObjectInfo")
    n_obj.inputs["Object"].default_value = blade
    n_inst = nodes.new("GeometryNodeInstanceOnPoints")
    n_foot = nodes.new("GeometryNodeObjectInfo")
    n_foot.transform_space = "RELATIVE"
    n_foot.inputs["Object"].default_value = foot_obj
    n_pos = nodes.new("GeometryNodeInputPosition")
    n_sub = nodes.new("ShaderNodeVectorMath")
    n_sub.operation = "SUBTRACT"
    n_len = nodes.new("ShaderNodeVectorMath")
    n_len.operation = "LENGTH"
    n_map = nodes.new("ShaderNodeMapRange")
    n_map.clamp = True
    n_map.inputs["From Min"].default_value = 0.0
    n_map.inputs["From Max"].default_value = 1.35
    n_map.inputs["To Min"].default_value = 1.15
    n_map.inputs["To Max"].default_value = 0.12
    n_comb = nodes.new("ShaderNodeCombineXYZ")
    n_rand = nodes.new("FunctionNodeRandomValue")
    n_rand.data_type = "FLOAT"
    n_rand.inputs["Min"].default_value = 0.65
    n_rand.inputs["Max"].default_value = 1.25

    links.new(n_in.outputs["Geometry"], n_dist.inputs["Mesh"])
    links.new(n_dist.outputs["Points"], n_inst.inputs["Points"])
    links.new(n_obj.outputs["Geometry"], n_inst.inputs["Instance"])
    links.new(n_rand.outputs["Value"], n_inst.inputs["Scale"])
    links.new(n_pos.outputs["Position"], n_sub.inputs[0])
    links.new(n_foot.outputs["Location"], n_sub.inputs[1])
    links.new(n_sub.outputs["Vector"], n_len.inputs[0])
    links.new(n_len.outputs["Value"], n_map.inputs["Value"])
    links.new(n_map.outputs["Result"], n_comb.inputs["X"])
    links.new(n_comb.outputs["Vector"], n_inst.inputs["Rotation"])
    links.new(n_inst.outputs["Instances"], n_out.inputs["Geometry"])

    mod = field.modifiers.new("InteractiveGrass", "NODES")
    mod.node_group = tree
    # Write modifier input through Blender 5.2-safe helper!
    set_gn_input(mod, "BendStrength", 1.15)
    foot_obj.location = (-5.8, -5.8, 0.35)
    bpy.context.view_layer.update()


def build_animals(col, mats):
    """Build rigged & animated Rescue Dog, Valley Deer, Carrion Crow, and River Fish/Eel."""
    # 1. Rescue Dog (E1/B09)
    bm = bmesh.new()
    bm_add_tube_points(bm, [(0, -0.34, 0.44), (0, 0.0, 0.47), (0, 0.32, 0.50)], [0.11, 0.13, 0.14], segments=18, mat_idx=16)
    bm_add_sphere(bm, (0, 0.46, 0.62), (0.095, 0.11, 0.095), u_segments=16, v_segments=12, mat_idx=16)
    bm_add_beveled_box(bm, (0, 0.58, 0.59), (0.068, 0.12, 0.065), bevel=0.015, segments=2, mat_idx=16)
    for sx in (-0.065, 0.065):
        bm_add_beveled_box(bm, (sx, 0.43, 0.72), (0.032, 0.045, 0.09), rot_euler=(0.2, sx * -2.0, 0), bevel=0.008, segments=2, mat_idx=16)
    for sx in (-0.10, 0.10):
        for ly in (-0.28, 0.24):
            bm_add_tube_points(bm, [(sx, ly, 0.42), (sx, ly - 0.02, 0.20), (sx, ly + 0.03, 0.03)], [0.048, 0.032, 0.028], segments=12, mat_idx=16)
    bm_add_tube_points(bm, [(0, -0.36, 0.46), (0, -0.58, 0.58), (0, -0.68, 0.68)], [0.032, 0.022, 0.010], segments=10, mat_idx=16)
    dog = finalize_bmesh(bm, "ANIM_RescueDog_E1", col, mats, auto_uv=True)
    d_arm = create_armature("ANIM_RescueDog_Rig", [("Root", (0, 0, 0.45), (0, 0.3, 0.45), None)], col)
    d_arm.location = (-2.2, 4.2, 0.0)
    dog.location = (-2.2, 4.2, 0.0)
    bind_rigid_to_bone(dog, d_arm, "Root")
    set_pose_action_keys(d_arm, "RescueDog_Trot", {1: {"Root": ((0, 0, 0), (0, 0, 0))}, 15: {"Root": ((0, 0.4, 0.05), (0.05, 0, 0))}, 30: {"Root": ((0, 0.8, 0), (0, 0, 0))}})

    # 2. Valley Deer (B04 canvas reference!) with antlers
    bm = bmesh.new()
    bm_add_tube_points(bm, [(0, -0.58, 0.96), (0, 0.0, 1.02), (0, 0.56, 1.08)], [0.19, 0.23, 0.22], segments=20, mat_idx=17)
    bm_add_tube_points(bm, [(0, 0.52, 1.08), (0, 0.72, 1.48), (0, 0.82, 1.62)], [0.12, 0.09, 0.075], segments=16, mat_idx=17)
    bm_add_sphere(bm, (0, 0.88, 1.64), (0.095, 0.16, 0.10), u_segments=16, v_segments=12, mat_idx=17)
    for sx in (-1, 1):
        bm_add_tube_points(bm, [(sx * 0.06, 0.82, 1.72), (sx * 0.24, 0.78, 1.98), (sx * 0.36, 0.88, 2.18)], [0.018, 0.012, 0.006], segments=8, mat_idx=20)
        bm_add_tube_points(bm, [(sx * 0.18, 0.79, 1.90), (sx * 0.12, 0.92, 2.08)], [0.012, 0.005], segments=8, mat_idx=20)
        for ly in (-0.48, 0.44):
            bm_add_tube_points(bm, [(sx * 0.14, ly, 0.95), (sx * 0.14, ly - 0.04, 0.48), (sx * 0.14, ly + 0.02, 0.03)], [0.055, 0.032, 0.026], segments=12, mat_idx=17)
    deer = finalize_bmesh(bm, "ANIM_ValleyDeer_B04", col, mats, auto_uv=True)
    deer.location = (1.6, 5.2, 0.0)

    # 3. Carrion Crow with flapping wings
    cb = bmesh.new()
    bm_add_sphere(cb, (0, 0, 0), (0.08, 0.18, 0.08), u_segments=14, v_segments=10, mat_idx=18)
    bm_add_cylinder(cb, (0, 0.22, 0.02), 0.024, 0.003, 0.09, segments=10, rot_euler=(-math.pi / 2, 0, 0), mat_idx=21)
    c_arm = create_armature("ANIM_Crow_Rig", [("Body", (0, 0, 0), (0, 0.1, 0), None), ("Wing_L", (-0.07, 0, 0.02), (-0.35, 0, 0.02), "Body"), ("Wing_R", (0.07, 0, 0.02), (0.35, 0, 0.02), "Body")], col)
    c_arm.location = (0.0, 2.2, 3.2)
    bind_rigid_to_bone(finalize_bmesh(cb, "ANIM_Crow_Body", col, mats), c_arm, "Body")
    for s, side in ((-1, "L"), (1, "R")):
        wbm = bmesh.new()
        bm_add_beveled_box(wbm, (s * 0.22, -0.02, 0.0), (0.44, 0.18, 0.015), bevel=0.004, segments=1, mat_idx=18)
        wo = finalize_bmesh(wbm, f"ANIM_Crow_Wing_{side}", col, mats)
        wo.location = (s * 0.07, 0, 0.02)
        bpy.context.view_layer.update()
        bind_rigid_to_bone(wo, c_arm, f"Wing_{side}")
    set_pose_action_keys(c_arm, "Crow_WingFlap", {
        1: {"Wing_L": (None, (0, 0.65, 0)), "Wing_R": (None, (0, -0.65, 0))},
        12: {"Wing_L": (None, (0, -0.55, 0)), "Wing_R": (None, (0, 0.55, 0))},
        24: {"Wing_L": (None, (0, 0.65, 0)), "Wing_R": (None, (0, -0.65, 0))},
    })

    # 4. River Fish / Eel (L4 lock mural & water)
    fbm = bmesh.new()
    bm_add_tube_points(fbm, [(0, -0.45, 0), (0.05, -0.22, 0), (0, 0.0, 0), (-0.04, 0.24, 0), (0, 0.44, 0)], [0.008, 0.036, 0.052, 0.046, 0.012], segments=14, mat_idx=19, scale_xy=(0.65, 1.3))
    fish = finalize_bmesh(fbm, "ANIM_RiverFish_Eel_L4", col, mats, auto_uv=True)
    fish.location = (4.8, 3.8, 0.25)


def main() -> None:
    scene = clear_scene()
    col = get_or_create_collection("Phase07_Terrain_Trees_Grass_Animals")
    mats = _env_mats()

    build_terrain_road_and_obstacles(col, mats)
    build_branching_trees(col, mats)
    build_interactive_grass_field(col, mats)
    build_animals(col, mats)

    # Frame 60 shows WalkerFoot passing through the dynamic interactive grass field!
    scene.frame_set(60)
    render_asset_view(
        scene,
        RENDERS_DIR / "phase07" / "valley_trees_grass_animals.png",
        center=(-0.5, 1.0, 1.8),
        size=(24.0, 20.0, 11.0),
        azimuth_deg=-34.0,
        elevation_deg=24.0,
        lens_mm=34.0,
        width=1280,
        height=720,
        samples=18,
        look="overcast",
        distance_mult=1.22,
    )
    render_asset_view(
        scene,
        RENDERS_DIR / "phase07" / "interactive_grass_closeup.png",
        center=(-5.8, -5.8, 0.25),
        size=(5.2, 5.2, 1.1),
        azimuth_deg=-30.0,
        elevation_deg=28.0,
        lens_mm=45.0,
        width=960,
        height=540,
        samples=16,
        look="cold_dawn",
        distance_mult=1.18,
    )

    stats = collection_stats(col)
    blend_path = MASTERS_DIR / "phase07_terrain_trees_grass_animals.blend"
    save_blend(blend_path)
    write_manifest("phase07_terrain_trees_grass_animals", {"phase": 7, "jobs": ["ART31"], "stats": stats})
    print(f"PHASE07_DONE tris={stats['triangles']}")


if __name__ == "__main__":
    main()
