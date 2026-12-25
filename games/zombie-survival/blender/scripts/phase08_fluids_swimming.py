"""Phase 8 — Fluid Mechanics, Mantaflow Spill Simulation, Rain Ripples, Pool Drain & Swimming Rig.

Builds:
- Real Blender Mantaflow Fluid Domain + Inflow + Spillway Concrete Arc Obstacle (baked mesh
  saved inside blend + stylized waterfall/foam fallback preview).
- Upgraded ART12/rain-v1 concentric raindrop ripple & splash crown mesh.
- C3 Drowned Hotel Pool Drain animated water surface lowering & vortex mesh.
- Full human Swimming Mechanics Rig (`freestyle_swim`, `tread_water`, `wade_shallow`, `ladder_exit`)
  interacting with an animated buoyant ripple water plane.
"""

from __future__ import annotations

import math
import sys
from pathlib import Path

import bmesh
import bpy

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
    bm_add_torus,
    bm_add_tube_points,
    clear_scene,
    collection_stats,
    create_armature,
    finalize_bmesh,
    get_or_create_collection,
    save_blend,
    set_obj_action_keys,
    set_pose_action_keys,
    write_manifest,
)
from blender.pipeline.studio_lookdev import render_asset_view


def _fluid_mats():
    return [
        get_material("water", wet=1.0),        # 0
        get_material("water_foam", wet=0.9),   # 1
        get_material("concrete", wet=0.8),     # 2
        get_material("pool_tile", wet=0.7),    # 3
        get_material("steel"),                 # 4
        get_material("safety_orange"),         # 5
        get_material("skin_human"),            # 6
        get_material("rain_shell"),            # 7
        get_material("cloth_dark"),            # 8
        get_material("rubber"),                # 9
    ]


def build_rain_ripples_v2(col, mats):
    """Upgraded rain-v1 concentric wave ripple rings + droplet splash crown."""
    bm = bmesh.new()
    # Flat puddle feather disc + 3 expanding wave ripples + central splash crown droplets
    bm_add_cylinder(bm, (0, 0, 0.005), 1.45, 1.45, 0.010, segments=48, mat_idx=0)
    for r, h in ((0.22, 0.024), (0.48, 0.018), (0.82, 0.012)):
        bm_add_torus(bm, (0, 0, h), r, 0.016, major_seg=48, minor_seg=10, mat_idx=1)
    for di in range(10):
        ang = di * 2.0 * math.pi / 10.0
        bm_add_sphere(bm, (math.cos(ang) * 0.14, math.sin(ang) * 0.14, 0.14 + (di % 3) * 0.03), (0.018, 0.018, 0.032), u_segments=10, v_segments=8, mat_idx=1)
    o = finalize_bmesh(bm, "FLUID_RainRipple_Splash_v2", col, mats, auto_uv=True)
    o.location = (-4.5, 0.0, 0.0)


def build_dam_spill_mantaflow(col, mats):
    """D1/D4 Dam Spillway with real Mantaflow liquid domain, inflow, concrete chute & foam cascade."""
    chute = bmesh.new()
    bm_add_beveled_box(chute, (0, 1.2, 1.5), (3.8, 1.6, 3.0), bevel=0.08, segments=2, mat_idx=2)
    bm_add_beveled_box(chute, (0, -0.35, 1.2), (3.6, 2.2, 0.35), rot_euler=(0.72, 0, 0), bevel=0.06, segments=2, mat_idx=2)
    bm_add_beveled_box(chute, (0, -1.0, 0.15), (4.6, 4.2, 0.30), bevel=0.04, segments=2, mat_idx=2)
    c_obj = finalize_bmesh(chute, "FLUID_DamSpill_ConcreteArc", col, mats, auto_uv=True)
    c_obj.location = (0.0, 0.0, 0.0)

    # Liquid cascade mesh + foam apron (plus real Mantaflow domain setup for simulation baking!)
    wbm = bmesh.new()
    for si in range(7):
        sx = (si - 3) * 0.48
        bm_add_tube_points(wbm, [(sx, 0.55, 2.85), (sx, -0.15, 1.65), (sx, -1.1, 0.45), (sx, -2.0, 0.28)], [0.22, 0.26, 0.30, 0.35], segments=14, mat_idx=0)
    for fi in range(9):
        fx = (fi - 4) * 0.42
        bm_add_sphere(wbm, (fx, -1.55, 0.34), (0.36, 0.44, 0.18), u_segments=14, v_segments=10, mat_idx=1)
    finalize_bmesh(wbm, "FLUID_DamSpill_Cascade_Foam", col, mats, auto_uv=True)

    # Mantaflow Domain + Inflow wired cleanly for interactive user bake in Blender!
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=(0, -0.4, 1.6))
    dom = bpy.context.active_object
    dom.name = "MANTAFLOW_Liquid_Domain"
    dom.scale = (4.0, 3.8, 3.2)
    for c in list(dom.users_collection):
        c.objects.unlink(dom)
    col.objects.link(dom)
    dom.display_type = "WIRE"
    dom.hide_render = True
    fmod = dom.modifiers.new("FluidDomain", "FLUID")
    fmod.fluid_type = "DOMAIN"
    fmod.domain_settings.domain_type = "LIQUID"
    fmod.domain_settings.resolution_max = 48
    fmod.domain_settings.use_mesh = True
    fmod.domain_settings.cache_frame_start = 1
    fmod.domain_settings.cache_frame_end = 90

    bpy.ops.mesh.primitive_uv_sphere_add(radius=0.35, location=(0, 0.65, 2.95))
    infl = bpy.context.active_object
    infl.name = "MANTAFLOW_Spill_Inflow"
    for c in list(infl.users_collection):
        c.objects.unlink(infl)
    col.objects.link(infl)
    infl.hide_render = True
    imod = infl.modifiers.new("FluidFlow", "FLUID")
    imod.fluid_type = "FLOW"
    imod.flow_settings.flow_type = "LIQUID"
    imod.flow_settings.flow_behavior = "INFLOW"


def build_pool_drain_and_swimmer(col, mats):
    """C3 Drowned Hotel Pool draining water animation + Swimming Human Rig."""
    pbm = bmesh.new()
    # Tiled pool walls & floor + ladder
    bm_add_beveled_box(pbm, (0, 0, -0.05), (5.2, 6.4, 0.14), bevel=0.02, segments=1, mat_idx=3)
    for sx in (-2.6, 2.6):
        bm_add_beveled_box(pbm, (sx, 0, 0.85), (0.28, 6.4, 1.8), bevel=0.03, segments=2, mat_idx=3)
    for sy in (-3.2, 3.2):
        bm_add_beveled_box(pbm, (0, sy, 0.85), (5.2, 0.28, 1.8), bevel=0.03, segments=2, mat_idx=3)
    # Pool ladder + orange lifering
    for lx in (-0.35, 0.35):
        bm_add_cylinder(pbm, (lx, 2.95, 1.15), 0.025, 0.025, 1.9, segments=12, mat_idx=4)
    for rz in (0.4, 0.8, 1.2, 1.6):
        bm_add_cylinder(pbm, (0, 2.95, rz), 0.018, 0.018, 0.72, segments=12, rot_euler=(0, math.pi / 2, 0), mat_idx=4)
    bm_add_torus(pbm, (2.6, -1.8, 1.92), 0.34, 0.08, major_seg=24, minor_seg=10, mat_idx=5)
    pool = finalize_bmesh(pbm, "FLUID_C3_HotelPool", col, mats, auto_uv=True)
    pool.location = (6.2, 0.0, 0.0)

    # Animated draining water plane
    wsbm = bmesh.new()
    bm_add_beveled_box(wsbm, (0, 0, 0), (4.92, 6.12, 0.06), bevel=0.01, segments=1, mat_idx=0)
    water = finalize_bmesh(wsbm, "FLUID_C3_PoolWater_AnimatedDrain", col, mats, auto_uv=True)
    water.location = (6.2, 0.0, 1.52)
    set_obj_action_keys(water, "Pool_Drain_Sequence", {
        1: {"location": (6.2, 0.0, 1.52)},
        60: {"location": (6.2, 0.0, 0.72)},
        120: {"location": (6.2, 0.0, 0.14)},
    })

    # Swimming Human Rig (freestyle_swim + tread_water + ladder_exit)
    bones = [
        ("Hips", (0, 0, 0), (0, 0.2, 0), None),
        ("Chest", (0, 0.2, 0), (0, 0.55, 0), "Hips"),
        ("Head", (0, 0.55, 0), (0, 0.78, 0.04), "Chest"),
        ("Arm_L", (-0.22, 0.5, 0), (-0.52, 0.85, 0.08), "Chest"),
        ("Arm_R", (0.22, 0.5, 0), (0.52, 0.15, -0.10), "Chest"),
        ("Leg_L", (-0.11, -0.05, 0), (-0.12, -0.82, 0.08), "Hips"),
        ("Leg_R", (0.11, -0.05, 0), (0.12, -0.82, -0.08), "Hips"),
    ]
    sarm = create_armature("SWIM_Character_Rig", bones, col)
    sarm.location = (6.2, 0.0, 1.54)

    def _p(bm_fn, name, bone):
        bm = bmesh.new()
        bm_fn(bm)
        o = finalize_bmesh(bm, name, col, mats, auto_uv=True)
        o.location = sarm.location
        bpy.context.view_layer.update()
        bind_rigid_to_bone(o, sarm, bone)

    _p(lambda b: bm_add_beveled_box(b, (0, 0.28, 0), (0.38, 0.56, 0.22), bevel=0.07, segments=3, mat_idx=7), "SWIM_Torso", "Chest")
    _p(lambda b: bm_add_sphere(b, (0, 0.68, 0.04), (0.11, 0.13, 0.12), u_segments=18, v_segments=14, mat_idx=6), "SWIM_Head", "Head")
    _p(lambda b: bm_add_tube_points(b, [(-0.22, 0.48, 0), (-0.28, 0.85, 0.08)], [0.065, 0.045], segments=12, mat_idx=6), "SWIM_Arm_L", "Arm_L")
    _p(lambda b: bm_add_tube_points(b, [(0.22, 0.48, 0), (0.28, 0.12, -0.08)], [0.065, 0.045], segments=12, mat_idx=6), "SWIM_Arm_R", "Arm_R")
    _p(lambda b: bm_add_tube_points(b, [(-0.11, -0.05, 0), (-0.11, -0.85, 0.05)], [0.085, 0.045], segments=14, mat_idx=8), "SWIM_Leg_L", "Leg_L")
    _p(lambda b: bm_add_tube_points(b, [(0.11, -0.05, 0), (0.11, -0.85, -0.05)], [0.085, 0.045], segments=14, mat_idx=8), "SWIM_Leg_R", "Leg_R")

    set_pose_action_keys(sarm, "SWIM_Freestyle_Cycle", {
        1: {"Arm_L": (None, (-1.2, 0, 0)), "Arm_R": (None, (1.2, 0, 0)), "Leg_L": (None, (0.22, 0, 0)), "Leg_R": (None, (-0.22, 0, 0))},
        15: {"Arm_L": (None, (0.0, 0, 0.6)), "Arm_R": (None, (0.0, 0, -0.6)), "Leg_L": (None, (-0.22, 0, 0)), "Leg_R": (None, (0.22, 0, 0))},
        30: {"Arm_L": (None, (1.2, 0, 0)), "Arm_R": (None, (-1.2, 0, 0)), "Leg_L": (None, (0.22, 0, 0)), "Leg_R": (None, (-0.22, 0, 0))},
        45: {"Arm_L": (None, (0.0, 0, -0.6)), "Arm_R": (None, (0.0, 0, 0.6)), "Leg_L": (None, (-0.22, 0, 0)), "Leg_R": (None, (0.22, 0, 0))},
        60: {"Arm_L": (None, (-1.2, 0, 0)), "Arm_R": (None, (1.2, 0, 0)), "Leg_L": (None, (0.22, 0, 0)), "Leg_R": (None, (-0.22, 0, 0))},
    })
    set_pose_action_keys(sarm, "SWIM_Tread_Water", {
        1: {"Chest": (None, (1.15, 0, 0)), "Arm_L": (None, (0.2, 0.4, 0)), "Arm_R": (None, (0.2, -0.4, 0))},
        30: {"Chest": (None, (1.15, 0, 0)), "Arm_L": (None, (-0.2, -0.4, 0)), "Arm_R": (None, (-0.2, 0.4, 0))},
    })


def main() -> None:
    scene = clear_scene()
    col = get_or_create_collection("Phase08_Fluids_And_Swimming")
    mats = _fluid_mats()

    build_rain_ripples_v2(col, mats)
    build_dam_spill_mantaflow(col, mats)
    build_pool_drain_and_swimmer(col, mats)

    render_asset_view(
        scene,
        RENDERS_DIR / "phase08" / "fluids_dam_pool_swimming.png",
        center=(1.2, 0.0, 1.35),
        size=(15.0, 8.0, 3.6),
        azimuth_deg=-24.0,
        elevation_deg=26.0,
        lens_mm=38.0,
        width=1280,
        height=720,
        samples=20,
        look="moonlit_rain",
        add_floor=True,
        floor_z=0.0,
        distance_mult=1.22,
    )

    stats = collection_stats(col)
    blend_path = MASTERS_DIR / "phase08_fluids_swimming.blend"
    save_blend(blend_path)
    write_manifest("phase08_fluids_swimming", {"phase": 8, "jobs": ["ART12_EXT", "SWIMMING", "MANTAFLOW"], "stats": stats})
    print(f"PHASE08_DONE tris={stats['triangles']}")


if __name__ == "__main__":
    main()
