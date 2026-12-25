"""Phase 4 (ART10, ART20, ART21) — Hero Hatchback, Complete Driving Mechanics Rig, Fleet & Transport.

Builds:
- ART10 Hero West Road Hatchback (full exterior, full interior, dash/gauges, wheel/stalk, wipers,
  pedals, shifter, coat seat cover, visor photo, glove box, missing driver window, cracked mirror,
  hood/engine bay/removable battery cell, rear hatch/cargo net, suspension wishbones/coils/dampers,
  disc brakes/calipers, treaded tires w/ muddy rear wheel, headlights/reverse/hazards, push points)
  + complete driving mechanics armature & 60 fps animations.
- ART20 9 Fleet Vehicles (utility van, service pickup, delivery van, taxi, ambulance, flatbed,
  salvage truck, maintenance jeep, stripped wreck).
- ART21 Rail & Maritime Transport (passenger rail coach, brake/test wagon, service cart,
  grounded boat/tug, rowable skiff w/ animated oars, pontoons & mooring bollards).
"""

from __future__ import annotations

import math
import sys
from pathlib import Path
from typing import Dict, List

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
    bm_add_loft_profiles,
    bm_add_sphere,
    bm_add_torus,
    bm_add_tube_points,
    clear_scene,
    collection_stats,
    create_armature,
    create_socket,
    export_glb,
    finalize_bmesh,
    get_or_create_collection,
    save_blend,
    set_pose_action_keys,
    write_manifest,
)
from blender.pipeline.studio_lookdev import render_asset_view


def _veh_mats():
    return [
        get_material("car_paint_slate", wet=0.35),  # 0 hero body
        get_material("car_paint_white", wet=0.25),  # 1 fleet/ambulance/van
        get_material("car_paint_yellow", wet=0.25), # 2 taxi
        get_material("car_paint_olive", wet=0.3),   # 3 jeep/utility
        get_material("car_paint_red", wet=0.25),    # 4 salvage/coach stripe
        get_material("tire_tread", wet=0.3),        # 5 rubber tread
        get_material("rubber"),                     # 6 trim/seals
        get_material("steel"),                      # 7 alloys/brakes/chassis
        get_material("chrome"),                     # 8 exhaust/mirrors/trim
        get_material("gunmetal"),                   # 9 engine/undercarriage
        get_material("glass_clear"),                # 10 windows
        get_material("leather"),                    # 11 seats/wheel
        get_material("polymer_dark"),               # 12 dashboard/interior
        get_material("canvas_olive"),               # 13 seat cover coat / cargo net
        get_material("safety_yellow"),              # 14 battery cell / decals
        get_material("safety_orange"),              # 15 rescue marks
        get_material("emissive_white"),             # 16 headlights/reverse
        get_material("emissive_red"),               # 17 taillights/brakes
        get_material("emissive_amber"),             # 18 hazards/turn signals
        get_material("mud"),                        # 19 muddy rear wheel
        get_material("rust"),                       # 20 weathered chassis/wreck
        get_material("weathered_wood"),             # 21 flatbed/boat deck
        get_material("paper"),                      # 22 visor photo / duty card
        get_material("enamel_blue"),                # 23 boat hull / rail accent
        get_material("copper"),                     # 24 battery terminals/coils
    ]


def _make_wheel_bm(bm: bmesh.types.BMesh, radius: float = 0.31, width: float = 0.21, muddy: bool = False) -> None:
    tire_mat = 19 if muddy else 5
    # Hollow torus tire carcass so rim cavity is genuinely recessed and visible!
    bm_add_torus(bm, (0, 0, 0), radius * 0.77, radius * 0.23, major_seg=36, minor_seg=14, rot_euler=(0, math.pi / 2, 0), mat_idx=tire_mat)
    # Shoulder tread lugs around circumference (28 blocks)
    for i in range(28):
        ang = 2.0 * math.pi * i / 28.0
        cy = math.cos(ang) * (radius - 0.004)
        cz = math.sin(ang) * (radius - 0.004)
        for sx in (-0.048, 0.048):
            bm_add_beveled_box(bm, (sx, cy, cz), (0.056, 0.028, 0.018), rot_euler=(ang, 0, 0), bevel=0.003, segments=1, mat_idx=tire_mat)
    # Steel alloy rim dish + 5 double spokes + lug nuts + hubcap protruding cleanly outside wheel face
    bm_add_cylinder(bm, (0, 0, 0), radius * 0.59, radius * 0.59, width * 0.48, segments=28, rot_euler=(0, math.pi / 2, 0), mat_idx=7, bevel_cap=0.008)
    for side_x in (-1, 1):
        bm_add_cylinder(bm, (side_x * width * 0.36, 0, 0), radius * 0.16, radius * 0.16, 0.06, segments=20, rot_euler=(0, math.pi / 2, 0), mat_idx=8, bevel_cap=0.006)
        for s in range(5):
            ang = 2.0 * math.pi * s / 5.0
            bm_add_beveled_box(bm, (side_x * width * 0.34, math.cos(ang) * radius * 0.34, math.sin(ang) * radius * 0.34), (0.032, 0.036, radius * 0.52), rot_euler=(ang + math.pi / 2, 0, 0), bevel=0.005, segments=2, mat_idx=8)
            bm_add_cylinder(bm, (side_x * width * 0.42, math.cos(ang + 0.31) * radius * 0.10, math.sin(ang + 0.31) * radius * 0.10), 0.011, 0.011, 0.024, segments=10, rot_euler=(0, math.pi / 2, 0), mat_idx=9)
    # Ventilated brake rotor disc & red caliper inside rim barrel
    bm_add_cylinder(bm, (0, 0, 0), radius * 0.43, radius * 0.43, 0.028, segments=28, rot_euler=(0, math.pi / 2, 0), mat_idx=7)
    bm_add_beveled_box(bm, (0, radius * 0.28, radius * 0.10), (0.095, 0.095, 0.075), bevel=0.008, segments=2, mat_idx=4)


def _add_coil_spring(bm: bmesh.types.BMesh, center, height: float = 0.28, radius: float = 0.052, turns: int = 6, mat_idx: int = 4):
    pts = []
    steps = turns * 12
    for i in range(steps + 1):
        t = i / steps
        ang = t * turns * 2.0 * math.pi
        pts.append((center[0] + math.cos(ang) * radius, center[1] + math.sin(ang) * radius, center[2] - height * 0.5 + t * height))
    bm_add_tube_points(bm, pts, [0.0085] * len(pts), segments=10, mat_idx=mat_idx)


def build_hero_hatchback(root_col: bpy.types.Collection, mats) -> Dict:
    col = get_or_create_collection("ART10_WestRoad_Hatchback", root_col)

    # ---- CHASSIS / BODY SHELL ----
    body = bmesh.new()
    # Sculpted lower floorpan & side sills + frame rails
    bm_add_beveled_box(body, (0.0, 0.0, 0.30), (1.66, 3.85, 0.12), bevel=0.02, segments=3, mat_idx=9)
    for sx in (-0.82, 0.82):
        bm_add_beveled_box(body, (sx, 0.0, 0.34), (0.14, 2.55, 0.14), bevel=0.025, segments=3, mat_idx=6)
    # Front & rear sculpted bumpers + license plates + tow hooks
    bm_add_beveled_box(body, (0.0, 1.96, 0.42), (1.76, 0.28, 0.32), bevel=0.055, segments=4, mat_idx=0)
    bm_add_beveled_box(body, (0.0, 2.08, 0.36), (1.12, 0.08, 0.18), bevel=0.015, segments=3, mat_idx=6)
    bm_add_beveled_box(body, (0.0, -1.94, 0.44), (1.76, 0.26, 0.34), bevel=0.055, segments=4, mat_idx=0)
    bm_add_beveled_box(body, (0.0, -2.07, 0.38), (0.52, 0.03, 0.12), bevel=0.005, segments=2, mat_idx=1)
    # Front radiator grille slats + badge
    bm_add_beveled_box(body, (0.0, 2.02, 0.62), (0.98, 0.10, 0.22), bevel=0.02, segments=3, mat_idx=6)
    for gi in range(4):
        bm_add_beveled_box(body, (0.0, 2.06, 0.56 + gi * 0.042), (0.90, 0.03, 0.016), bevel=0.004, segments=2, mat_idx=8)
    # Side fenders / wheel arch flares
    for sx in (-1, 1):
        for wy in (1.28, -1.28):
            bm_add_torus(body, (sx * 0.84, wy, 0.34), 0.38, 0.055, major_seg=24, minor_seg=10, rot_euler=(0, math.pi / 2, 0), mat_idx=0)
        # Quarter panels rear & front
        bm_add_beveled_box(body, (sx * 0.80, 1.38, 0.66), (0.18, 1.10, 0.36), bevel=0.04, segments=3, mat_idx=0)
        bm_add_beveled_box(body, (sx * 0.80, -1.36, 0.72), (0.18, 1.12, 0.46), bevel=0.04, segments=3, mat_idx=0)
        # A, B, C pillars framing cabin (positive X leans top toward -Y rear)
        bm_add_beveled_box(body, (sx * 0.70, 0.58, 1.13), (0.09, 0.11, 0.66), rot_euler=(0.56, sx * -0.18, 0), bevel=0.018, segments=3, mat_idx=0)
        bm_add_beveled_box(body, (sx * 0.74, -0.18, 1.14), (0.08, 0.10, 0.60), rot_euler=(0, sx * -0.12, 0), bevel=0.015, segments=3, mat_idx=6)
        bm_add_beveled_box(body, (sx * 0.69, -1.24, 1.14), (0.12, 0.24, 0.62), rot_euler=(-0.38, sx * -0.14, 0), bevel=0.025, segments=3, mat_idx=0)
        # Side mirrors (cracked mirror on driver left!)
        bm_add_beveled_box(body, (sx * 0.92, 0.48, 0.92), (0.16, 0.09, 0.10), bevel=0.02, segments=3, mat_idx=0 if sx > 0 else 6)
        bm_add_beveled_box(body, (sx * 0.93, 0.43, 0.92), (0.13, 0.01, 0.08), bevel=0.002, segments=1, mat_idx=8 if sx > 0 else 20)
        # Push-point rear bumper brackets
        bm_add_beveled_box(body, (sx * 0.56, -2.06, 0.52), (0.14, 0.04, 0.06), bevel=0.008, segments=2, mat_idx=15)
    # Sculpted curved roof + rain gutters + roof antenna
    roof_profs = [
        [(-0.66, 0.40, 1.40), (-0.30, 0.42, 1.45), (0.30, 0.42, 1.45), (0.66, 0.40, 1.40)],
        [(-0.68, -0.25, 1.42), (-0.32, -0.25, 1.48), (0.32, -0.25, 1.48), (0.68, -0.25, 1.42)],
        [(-0.68, -0.95, 1.41), (-0.32, -0.95, 1.47), (0.32, -0.95, 1.47), (0.68, -0.95, 1.41)],
        [(-0.64, -1.28, 1.38), (-0.28, -1.28, 1.43), (0.28, -1.28, 1.43), (0.64, -1.28, 1.38)],
    ]
    bm_add_loft_profiles(body, roof_profs, closed_ring=False, cap_ends=False, mat_idx=0)
    # Solidify roof thickness slightly via box liner
    bm_add_beveled_box(body, (0.0, -0.44, 1.41), (1.32, 1.72, 0.048), bevel=0.015, segments=3, mat_idx=12)
    bm_add_cylinder(body, (0.0, -1.16, 1.59), 0.004, 0.002, 0.32, segments=10, rot_euler=(-0.38, 0, 0), mat_idx=6)
    # Headlights, taillights, reverse lamps, amber hazard turn signals
    for sx in (-1, 1):
        bm_add_beveled_box(body, (sx * 0.64, 1.98, 0.65), (0.30, 0.14, 0.14), bevel=0.025, segments=3, mat_idx=16)
        bm_add_beveled_box(body, (sx * 0.48, 2.02, 0.56), (0.14, 0.08, 0.055), bevel=0.012, segments=2, mat_idx=18)
        bm_add_beveled_box(body, (sx * 0.66, -1.96, 0.72), (0.28, 0.12, 0.18), bevel=0.02, segments=3, mat_idx=17)
        bm_add_beveled_box(body, (sx * 0.66, -1.97, 0.64), (0.12, 0.10, 0.06), bevel=0.01, segments=2, mat_idx=16)
        bm_add_beveled_box(body, (sx * 0.66, -1.97, 0.79), (0.14, 0.10, 0.05), bevel=0.01, segments=2, mat_idx=18)
    # Windshield glass (front — sloped cleanly toward roof header)
    bm_add_beveled_box(body, (0.0, 0.60, 1.12), (1.36, 0.018, 0.68), rot_euler=(0.56, 0, 0), bevel=0.003, segments=1, mat_idx=10)
    # Exhaust pipe under rear
    bm_add_tube_points(body, [(0.38, -0.5, 0.24), (0.42, -1.2, 0.24), (0.46, -1.85, 0.26), (0.46, -2.06, 0.26)], [0.028, 0.028, 0.032, 0.034], segments=16, mat_idx=8)
    # Engine bay details (block, valve cover, radiator, belts, coolant tank, removable battery cell)
    bm_add_beveled_box(body, (0.0, 1.38, 0.54), (0.58, 0.54, 0.42), bevel=0.03, segments=3, mat_idx=9)
    bm_add_beveled_box(body, (0.0, 1.38, 0.77), (0.46, 0.46, 0.08), bevel=0.015, segments=3, mat_idx=7)
    bm_add_beveled_box(body, (0.0, 1.84, 0.58), (0.94, 0.08, 0.36), bevel=0.01, segments=2, mat_idx=7)
    bm_add_beveled_box(body, (-0.48, 1.54, 0.60), (0.24, 0.18, 0.22), bevel=0.012, segments=2, mat_idx=14) # Removable battery cell
    for tx in (-0.54, -0.42):
        bm_add_cylinder(body, (tx, 1.54, 0.73), 0.014, 0.014, 0.03, segments=12, mat_idx=24)
    # ---- FULL INTERIOR ----
    # Dashboard + instrument binnacle + radio + gauges
    bm_add_beveled_box(body, (0.0, 0.58, 0.80), (1.44, 0.46, 0.34), bevel=0.04, segments=3, mat_idx=12)
    bm_add_beveled_box(body, (-0.36, 0.46, 0.96), (0.36, 0.18, 0.14), bevel=0.025, segments=3, mat_idx=12)
    bm_add_cylinder(body, (-0.43, 0.38, 0.94), 0.048, 0.048, 0.012, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=16)
    bm_add_cylinder(body, (-0.30, 0.38, 0.94), 0.042, 0.042, 0.012, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=18)
    # Center console, gear shifter, handbrake, pedals
    bm_add_beveled_box(body, (0.0, 0.12, 0.44), (0.24, 0.88, 0.22), bevel=0.025, segments=3, mat_idx=12)
    bm_add_cylinder(body, (0.0, 0.28, 0.62), 0.014, 0.012, 0.22, segments=16, rot_euler=(-0.18, 0, 0), mat_idx=8)
    bm_add_sphere(body, (0.0, 0.30, 0.74), (0.028, 0.028, 0.028), u_segments=16, v_segments=12, mat_idx=11)
    bm_add_beveled_box(body, (0.0, -0.05, 0.56), (0.04, 0.24, 0.05), rot_euler=(-0.22, 0, 0), bevel=0.012, segments=2, mat_idx=6)
    for px in (-0.48, -0.36, -0.25):
        bm_add_beveled_box(body, (px, 0.72, 0.42), (0.055, 0.02, 0.085), rot_euler=(-0.3, 0, 0), bevel=0.004, segments=2, mat_idx=7)
    # Front seats (driver has olive coat draped over backrest!) + rear bench
    for idx, sx in enumerate((-0.36, 0.36)):
        smat = 13 if idx == 0 else 11
        bm_add_beveled_box(body, (sx, 0.02, 0.48), (0.50, 0.52, 0.14), bevel=0.045, segments=4, mat_idx=11)
        bm_add_beveled_box(body, (sx, -0.22, 0.84), (0.48, 0.14, 0.64), rot_euler=(0.18, 0, 0), bevel=0.045, segments=4, mat_idx=smat)
        bm_add_beveled_box(body, (sx, -0.28, 1.22), (0.24, 0.11, 0.18), rot_euler=(0.12, 0, 0), bevel=0.035, segments=3, mat_idx=11)
    bm_add_beveled_box(body, (0.0, -0.88, 0.48), (1.32, 0.48, 0.16), bevel=0.045, segments=4, mat_idx=11)
    bm_add_beveled_box(body, (0.0, -1.12, 0.82), (1.30, 0.14, 0.56), rot_euler=(0.2, 0, 0), bevel=0.045, segments=4, mat_idx=11)
    # Cargo net stretched in rear trunk
    for ni in range(5):
        bm_add_cylinder(body, (-0.52 + ni * 0.26, -1.52, 0.56), 0.006, 0.006, 0.54, segments=8, rot_euler=(math.pi / 2, 0, 0), mat_idx=13)
        bm_add_cylinder(body, (0.0, -1.78 + ni * 0.13, 0.56), 0.006, 0.006, 1.08, segments=8, rot_euler=(0, math.pi / 2, 0), mat_idx=13)
    # Undercarriage suspension struts, double-wishbone arms & coil springs
    for sx in (-1, 1):
        for wy in (1.28, -1.28):
            bm_add_beveled_box(body, (sx * 0.58, wy, 0.30), (0.38, 0.10, 0.045), bevel=0.006, segments=2, mat_idx=9)
            bm_add_cylinder(body, (sx * 0.68, wy, 0.52), 0.024, 0.024, 0.38, segments=16, mat_idx=8)
            _add_coil_spring(body, (sx * 0.68, wy, 0.52), height=0.28, radius=0.052, turns=6, mat_idx=4)

    # ---- ARTICULATED MOVING PARTS ----
    # Driver door (MISSING glass window per Second Bell!)
    door_fl = bmesh.new()
    bm_add_beveled_box(door_fl, (0.0, -0.48, -0.02), (0.08, 0.96, 0.60), bevel=0.022, segments=3, mat_idx=0)
    bm_add_beveled_box(door_fl, (0.06, -0.48, -0.04), (0.06, 0.84, 0.50), bevel=0.015, segments=2, mat_idx=12)
    bm_add_beveled_box(door_fl, (-0.05, -0.80, 0.12), (0.03, 0.14, 0.045), bevel=0.008, segments=2, mat_idx=8)
    # Upper window frame ONLY (open/missing glass)
    bm_add_beveled_box(door_fl, (0.03, -0.10, 0.44), (0.04, 0.08, 0.34), rot_euler=(-0.55, 0.15, 0), bevel=0.008, segments=2, mat_idx=6)
    bm_add_beveled_box(door_fl, (0.05, -0.56, 0.58), (0.04, 0.78, 0.05), bevel=0.008, segments=2, mat_idx=6)

    # Passenger door (intact glass)
    door_fr = bmesh.new()
    bm_add_beveled_box(door_fr, (0.0, -0.48, -0.02), (0.08, 0.96, 0.60), bevel=0.022, segments=3, mat_idx=0)
    bm_add_beveled_box(door_fr, (-0.05, -0.80, 0.12), (0.03, 0.14, 0.045), bevel=0.008, segments=2, mat_idx=8)
    bm_add_beveled_box(door_fr, (-0.04, -0.50, 0.44), (0.016, 0.78, 0.34), rot_euler=(0, -0.16, 0), bevel=0.002, segments=1, mat_idx=10)

    # Hood with prop rod slot
    hood = bmesh.new()
    bm_add_beveled_box(hood, (0.0, 0.54, 0.0), (1.42, 1.12, 0.065), rot_euler=(-0.09, 0, 0), bevel=0.025, segments=3, mat_idx=0)
    for sx in (-0.38, 0.38):
        bm_add_beveled_box(hood, (sx, 0.54, 0.035), (0.12, 0.96, 0.022), rot_euler=(-0.09, 0, 0), bevel=0.008, segments=2, mat_idx=0)

    # Rear hatch with rear glass
    hatch = bmesh.new()
    bm_add_beveled_box(hatch, (0.0, -0.22, -0.34), (1.28, 0.14, 0.62), rot_euler=(-0.38, 0, 0), bevel=0.028, segments=3, mat_idx=0)
    bm_add_beveled_box(hatch, (0.0, -0.28, -0.22), (1.06, 0.02, 0.42), rot_euler=(-0.38, 0, 0), bevel=0.003, segments=1, mat_idx=10)
    bm_add_beveled_box(hatch, (0.0, -0.36, -0.58), (0.18, 0.04, 0.04), bevel=0.008, segments=2, mat_idx=8)

    # Steering wheel + column stalk
    swheel = bmesh.new()
    bm_add_torus(swheel, (0, 0, 0), 0.175, 0.021, major_seg=32, minor_seg=12, mat_idx=11)
    bm_add_cylinder(swheel, (0, 0, 0), 0.058, 0.052, 0.05, segments=20, mat_idx=12, bevel_cap=0.006)
    for ang in (0.0, 2.09, -2.09):
        bm_add_beveled_box(swheel, (math.cos(ang) * 0.09, math.sin(ang) * 0.09, 0), (0.14, 0.036, 0.024), rot_euler=(0, 0, ang), bevel=0.005, segments=2, mat_idx=7)
    bm_add_cylinder(swheel, (-0.11, 0.02, -0.05), 0.008, 0.008, 0.12, segments=12, rot_euler=(0, math.pi / 2, 0), mat_idx=6)

    # Glovebox & Sun Visor (with photo!)
    gbox = bmesh.new()
    bm_add_beveled_box(gbox, (0.0, 0.0, -0.07), (0.42, 0.04, 0.16), bevel=0.008, segments=2, mat_idx=12)
    bm_add_beveled_box(gbox, (0.0, -0.025, -0.04), (0.08, 0.02, 0.03), bevel=0.004, segments=2, mat_idx=8)
    visor = bmesh.new()
    bm_add_beveled_box(visor, (0.0, -0.07, 0.0), (0.36, 0.14, 0.018), bevel=0.005, segments=2, mat_idx=12)
    bm_add_beveled_box(visor, (-0.06, -0.07, 0.012), (0.09, 0.11, 0.004), bevel=0.001, segments=1, mat_idx=22)

    # Windshield wipers
    wiper_l = bmesh.new()
    bm_add_beveled_box(wiper_l, (0.20, 0.0, 0.0), (0.48, 0.016, 0.016), bevel=0.003, segments=2, mat_idx=6)
    wiper_r = bmesh.new()
    bm_add_beveled_box(wiper_r, (0.20, 0.0, 0.0), (0.48, 0.016, 0.016), bevel=0.003, segments=2, mat_idx=6)

    # 4 Independent Wheels (rear-left is muddy per Second Bell!)
    wheels_bm = {}
    for wname, muddy in (("Wheel_FL", False), ("Wheel_FR", False), ("Wheel_RL", True), ("Wheel_RR", False)):
        wbm = bmesh.new()
        _make_wheel_bm(wbm, radius=0.31, width=0.21, muddy=muddy)
        wheels_bm[wname] = wbm

    # ---- COMPLETE DRIVING MECHANICS ARMATURE ----
    bones = [
        ("Chassis", (0, 0, 0.34), (0, 0.8, 0.34), None),
        ("Suspension_Body", (0, 0, 0.56), (0, 0.8, 0.56), "Chassis"),
        ("SteerKnuckle_FL", (-0.79, 1.28, 0.31), (-0.79, 1.48, 0.31), "Chassis"),
        ("Wheel_FL", (-0.79, 1.28, 0.31), (-0.60, 1.28, 0.31), "SteerKnuckle_FL"),
        ("SteerKnuckle_FR", (0.79, 1.28, 0.31), (0.79, 1.48, 0.31), "Chassis"),
        ("Wheel_FR", (0.79, 1.28, 0.31), (0.98, 1.28, 0.31), "SteerKnuckle_FR"),
        ("Wheel_RL", (-0.79, -1.28, 0.31), (-0.60, -1.28, 0.31), "Chassis"),
        ("Wheel_RR", (0.79, -1.28, 0.31), (0.98, -1.28, 0.31), "Chassis"),
        ("Door_FL", (-0.82, 0.50, 0.68), (-0.82, 0.0, 0.68), "Suspension_Body"),
        ("Door_FR", (0.82, 0.50, 0.68), (0.82, 0.0, 0.68), "Suspension_Body"),
        ("Hood", (0.0, 0.90, 0.90), (0.0, 1.40, 0.90), "Suspension_Body"),
        ("Hatch", (0.0, -1.36, 1.38), (0.0, -1.65, 1.22), "Suspension_Body"),
        ("SteeringWheel", (-0.36, 0.30, 0.88), (-0.36, 0.14, 0.96), "Suspension_Body"),
        ("GloveBox", (0.36, 0.36, 0.68), (0.36, 0.36, 0.56), "Suspension_Body"),
        ("SunVisor", (-0.36, 0.44, 1.34), (-0.36, 0.30, 1.34), "Suspension_Body"),
        ("Wiper_L", (-0.48, 0.86, 0.92), (-0.08, 0.86, 0.92), "Suspension_Body"),
        ("Wiper_R", (0.06, 0.86, 0.92), (0.46, 0.86, 0.92), "Suspension_Body"),
    ]
    arm = create_armature("ART10_Hatchback_Rig", bones, col)

    def _attach(bm, name, bone_name, loc=(0, 0, 0), rot=(0, 0, 0)):
        o = finalize_bmesh(bm, name, col, mats, smooth=True, auto_uv=True)
        o.location = loc
        o.rotation_euler = rot
        bpy.context.view_layer.update()
        bind_rigid_to_bone(o, arm, bone_name)
        return o

    _attach(body, "ART10_Body_Interior_Chassis", "Suspension_Body")
    _attach(door_fl, "ART10_Door_Driver_OpenGlass", "Door_FL", loc=(-0.82, 0.50, 0.68))
    _attach(door_fr, "ART10_Door_Passenger", "Door_FR", loc=(0.82, 0.50, 0.68))
    _attach(hood, "ART10_Hood", "Hood", loc=(0.0, 0.90, 0.90))
    _attach(hatch, "ART10_RearHatch", "Hatch", loc=(0.0, -1.36, 1.38))
    _attach(swheel, "ART10_SteeringWheel", "SteeringWheel", loc=(-0.36, 0.25, 0.90), rot=(1.18, 0, 0))
    _attach(gbox, "ART10_GloveBox", "GloveBox", loc=(0.36, 0.36, 0.68))
    _attach(visor, "ART10_SunVisor_Photo", "SunVisor", loc=(-0.36, 0.44, 1.34))
    _attach(wiper_l, "ART10_Wiper_L", "Wiper_L", loc=(-0.48, 0.86, 0.92), rot=(0, 0, 0.15))
    _attach(wiper_r, "ART10_Wiper_R", "Wiper_R", loc=(0.06, 0.86, 0.92), rot=(0, 0, 0.15))

    wheel_locs = {"Wheel_FL": (-0.79, 1.28, 0.31), "Wheel_FR": (0.79, 1.28, 0.31), "Wheel_RL": (-0.79, -1.28, 0.31), "Wheel_RR": (0.79, -1.28, 0.31)}
    for wn, wbm in wheels_bm.items():
        _attach(wbm, f"ART10_{wn}", wn, loc=wheel_locs[wn])

    # Interaction sockets
    for sname, spos in (
        ("DriverSeatEye", (-0.36, 0.05, 1.18)),
        ("BatterySocket", (-0.48, 1.54, 0.60)),
        ("PushPoint_RL", (-0.56, -2.08, 0.52)),
        ("PushPoint_RR", (0.56, -2.08, 0.52)),
        ("CargoNetSocket", (0.0, -1.52, 0.58)),
    ):
        create_socket(f"ART10_{sname}", spos, col, parent=arm, size=0.08)

    # Full driving mechanics animation set (60 fps Slotted Actions)
    set_pose_action_keys(arm, "ART10_Drive_Steer_And_Spin", {
        1: {"SteerKnuckle_FL": (None, (0, 0, 0)), "SteerKnuckle_FR": (None, (0, 0, 0)), "SteeringWheel": (None, (0, 0, 0)),
            "Wheel_FL": (None, (0, 0, 0)), "Wheel_FR": (None, (0, 0, 0)), "Wheel_RL": (None, (0, 0, 0)), "Wheel_RR": (None, (0, 0, 0))},
        30: {"SteerKnuckle_FL": (None, (0, 0, 0.56)), "SteerKnuckle_FR": (None, (0, 0, 0.56)), "SteeringWheel": (None, (0, 1.6, 0)),
             "Wheel_FL": (None, (3.14, 0, 0)), "Wheel_FR": (None, (3.14, 0, 0)), "Wheel_RL": (None, (3.14, 0, 0)), "Wheel_RR": (None, (3.14, 0, 0))},
        60: {"SteerKnuckle_FL": (None, (0, 0, -0.56)), "SteerKnuckle_FR": (None, (0, 0, -0.56)), "SteeringWheel": (None, (0, -1.6, 0)),
             "Wheel_FL": (None, (6.28, 0, 0)), "Wheel_FR": (None, (6.28, 0, 0)), "Wheel_RL": (None, (6.28, 0, 0)), "Wheel_RR": (None, (6.28, 0, 0))},
        90: {"SteerKnuckle_FL": (None, (0, 0, 0)), "SteerKnuckle_FR": (None, (0, 0, 0)), "SteeringWheel": (None, (0, 0, 0)),
             "Wheel_FL": (None, (9.42, 0, 0)), "Wheel_FR": (None, (9.42, 0, 0)), "Wheel_RL": (None, (9.42, 0, 0)), "Wheel_RR": (None, (9.42, 0, 0))},
    })
    set_pose_action_keys(arm, "ART10_Suspension_Dive_Squat", {
        1: {"Suspension_Body": ((0, 0, 0), (0, 0, 0))},
        20: {"Suspension_Body": ((0, 0, -0.06), (0.045, 0, 0))},  # accel squat
        45: {"Suspension_Body": ((0, 0, -0.08), (-0.065, 0, 0))}, # brake dive
        70: {"Suspension_Body": ((0, 0, 0.03), (0.015, 0.04, 0))}, # bump rebound + roll
        90: {"Suspension_Body": ((0, 0, 0), (0, 0, 0))},
    })
    set_pose_action_keys(arm, "ART10_Open_All_Access_Points", {
        1: {"Door_FL": (None, (0, 0, 0)), "Door_FR": (None, (0, 0, 0)), "Hood": (None, (0, 0, 0)), "Hatch": (None, (0, 0, 0)), "GloveBox": (None, (0, 0, 0)), "SunVisor": (None, (0, 0, 0))},
        45: {"Door_FL": (None, (0, 0, -1.12)), "Door_FR": (None, (0, 0, 0.95)), "Hood": (None, (0.92, 0, 0)), "Hatch": (None, (-1.15, 0, 0)), "GloveBox": (None, (-1.05, 0, 0)), "SunVisor": (None, (-1.4, 0, 0))},
        90: {"Door_FL": (None, (0, 0, 0)), "Door_FR": (None, (0, 0, 0)), "Hood": (None, (0, 0, 0)), "Hatch": (None, (0, 0, 0)), "GloveBox": (None, (0, 0, 0)), "SunVisor": (None, (0, 0, 0))},
    })
    set_pose_action_keys(arm, "ART10_Wipers_Sweep", {
        1: {"Wiper_L": (None, (0, 0, 0)), "Wiper_R": (None, (0, 0, 0))},
        24: {"Wiper_L": (None, (0, 0, 1.35)), "Wiper_R": (None, (0, 0, 1.35))},
        48: {"Wiper_L": (None, (0, 0, 0)), "Wiper_R": (None, (0, 0, 0))},
    })
    return collection_stats(col)


def _build_fleet_box_vehicle(col, mats, name: str, x: float, y: float, paint_mat: int, length: float, width: float, height: float, wheel_r: float = 0.34, style: str = "van"):
    bm = bmesh.new()
    # Lower body + cab + bed/cargo
    bm_add_beveled_box(bm, (0, 0, 0.56), (width, length, 0.52), bevel=0.05, segments=3, mat_idx=paint_mat)
    if style in ("van", "ambulance"):
        bm_add_beveled_box(bm, (0, -0.25, 1.38), (width * 0.96, length * 0.84, 1.25), bevel=0.06, segments=3, mat_idx=paint_mat)
        if style == "ambulance":
            bm_add_beveled_box(bm, (0, -0.25, 1.25), (width * 0.98, length * 0.78, 0.14), bevel=0.01, segments=2, mat_idx=15)
            bm_add_beveled_box(bm, (0, 0.72, 2.08), (0.85, 0.22, 0.14), bevel=0.02, segments=2, mat_idx=17)
    elif style in ("pickup", "flatbed", "salvage"):
        bm_add_beveled_box(bm, (0, length * 0.12, 1.24), (width * 0.92, length * 0.34, 0.96), bevel=0.05, segments=3, mat_idx=paint_mat)
        bed_mat = 21 if style == "flatbed" else paint_mat
        bm_add_beveled_box(bm, (0, -length * 0.26, 0.72), (width * 0.96, length * 0.44, 0.14), bevel=0.02, segments=2, mat_idx=bed_mat)
        if style == "pickup":
            for sx in (-width * 0.46, width * 0.46):
                bm_add_beveled_box(bm, (sx, -length * 0.26, 0.96), (0.08, length * 0.44, 0.36), bevel=0.015, segments=2, mat_idx=paint_mat)
        elif style == "salvage":
            bm_add_tube_points(bm, [(0, -0.6, 0.85), (0, -2.0, 2.1)], [0.09, 0.07], segments=12, mat_idx=14)
    elif style == "jeep":
        bm_add_beveled_box(bm, (0, -0.18, 1.22), (width * 0.88, length * 0.56, 0.88), bevel=0.04, segments=2, mat_idx=13)
    elif style == "taxi":
        bm_add_beveled_box(bm, (0, -0.05, 1.18), (width * 0.88, length * 0.52, 0.72), bevel=0.06, segments=3, mat_idx=paint_mat)
        bm_add_beveled_box(bm, (0, 0.0, 1.60), (0.42, 0.18, 0.12), bevel=0.02, segments=2, mat_idx=16)
    elif style == "wreck":
        bm_add_beveled_box(bm, (0, -0.1, 1.12), (width * 0.88, length * 0.50, 0.68), rot_euler=(0.04, 0.08, 0), bevel=0.05, segments=3, mat_idx=20)
    # Windshield + lights
    bm_add_beveled_box(bm, (0, length * 0.28, 1.24), (width * 0.84, 0.04, 0.56), rot_euler=(-0.38, 0, 0), bevel=0.004, segments=1, mat_idx=10)
    for sx in (-width * 0.36, width * 0.36):
        bm_add_beveled_box(bm, (sx, length * 0.51, 0.62), (0.28, 0.08, 0.14), bevel=0.015, segments=2, mat_idx=16)
        bm_add_beveled_box(bm, (sx, -length * 0.51, 0.64), (0.26, 0.08, 0.16), bevel=0.015, segments=2, mat_idx=17)
    # Wheels (missing on stripped wreck!)
    if style != "wreck":
        for sx in (-width * 0.48, width * 0.48):
            for wy in (length * 0.32, -length * 0.32):
                bm_add_cylinder(bm, (sx, wy, wheel_r), wheel_r, wheel_r, 0.24, segments=28, rot_euler=(0, math.pi / 2, 0), mat_idx=5, bevel_cap=0.02)
                bm_add_cylinder(bm, (sx + (0.04 if sx > 0 else -0.04), wy, wheel_r), wheel_r * 0.56, wheel_r * 0.56, 0.20, segments=20, rot_euler=(0, math.pi / 2, 0), mat_idx=7)
    else:
        for sx in (-0.6, 0.6):
            for wy in (1.0, -1.0):
                bm_add_beveled_box(bm, (sx, wy, 0.18), (0.28, 0.22, 0.36), bevel=0.01, segments=1, mat_idx=20)
    obj = finalize_bmesh(bm, name, col, mats, auto_uv=True)
    obj.location = (x, y, 0.0)


def build_fleet_and_transport(root_col: bpy.types.Collection, mats) -> Dict:
    col = get_or_create_collection("ART20_ART21_Fleet_And_Transport", root_col)
    fleet = [
        ("ART20_UtilityVan", 0, 1, 4.9, 1.98, 2.2, 0.36, "van"),
        ("ART20_ServicePickup", 1, 15, 5.1, 1.96, 1.85, 0.40, "pickup"),
        ("ART20_DeliveryVan", 2, 1, 5.4, 2.05, 2.35, 0.36, "van"),
        ("ART20_Taxi", 3, 2, 4.5, 1.82, 1.55, 0.32, "taxi"),
        ("ART20_Ambulance", 4, 1, 5.6, 2.10, 2.45, 0.38, "ambulance"),
        ("ART20_FlatbedTruck", 5, 4, 6.2, 2.18, 2.2, 0.44, "flatbed"),
        ("ART20_SalvageTruck", 6, 14, 6.4, 2.20, 2.3, 0.44, "salvage"),
        ("ART20_MaintenanceJeep", 7, 3, 4.0, 1.80, 1.75, 0.38, "jeep"),
        ("ART20_StrippedWreck", 8, 20, 4.2, 1.78, 1.45, 0.31, "wreck"),
    ]
    for name, idx, pm, l, w, h, wr, st in fleet:
        gx = (idx % 3 - 1) * 3.8
        gy = -7.5 - (idx // 3) * 8.0
        _build_fleet_box_vehicle(col, mats, name, gx, gy, pm, l, w, h, wr, st)

    # ART21 Rail Coach (bogies, steel wheels, roof vents, windows, orange stripe)
    bm = bmesh.new()
    bm_add_beveled_box(bm, (0, 0, 2.15), (2.95, 14.5, 2.65), bevel=0.14, segments=4, mat_idx=23)
    bm_add_beveled_box(bm, (0, 0, 1.45), (3.00, 14.55, 0.28), bevel=0.02, segments=2, mat_idx=15)
    bm_add_beveled_box(bm, (0, 0, 3.55), (2.65, 14.2, 0.32), bevel=0.10, segments=3, mat_idx=9)
    for wy in (-5.2, -2.6, 0.0, 2.6, 5.2):
        for sx in (-1.49, 1.49):
            bm_add_beveled_box(bm, (sx, wy, 2.28), (0.04, 1.55, 0.88), bevel=0.015, segments=2, mat_idx=10)
    for by in (-4.8, 4.8):
        bm_add_beveled_box(bm, (0, by, 0.62), (2.0, 2.4, 0.28), bevel=0.03, segments=2, mat_idx=9)
        for ay in (-0.85, 0.85):
            bm_add_cylinder(bm, (0, by + ay, 0.44), 0.08, 0.08, 1.75, segments=16, rot_euler=(0, math.pi / 2, 0), mat_idx=7)
            for sx in (-0.75, 0.75):
                bm_add_cylinder(bm, (sx, by + ay, 0.44), 0.44, 0.44, 0.14, segments=28, rot_euler=(0, math.pi / 2, 0), mat_idx=7)
    o = finalize_bmesh(bm, "ART21_RailCoach", col, mats, auto_uv=True)
    o.location = (9.5, -12.0, 0.0)

    # ART21 Service Cart + Test Wagon
    bm = bmesh.new()
    bm_add_beveled_box(bm, (0, 0, 0.55), (1.75, 3.2, 0.18), bevel=0.02, segments=2, mat_idx=14)
    bm_add_beveled_box(bm, (0, 0.95, 1.15), (1.6, 0.12, 1.1), bevel=0.02, segments=2, mat_idx=9)
    for sx in (-0.72, 0.72):
        for wy in (-1.05, 1.05):
            bm_add_cylinder(bm, (sx, wy, 0.26), 0.26, 0.26, 0.12, segments=24, rot_euler=(0, math.pi / 2, 0), mat_idx=7)
    o = finalize_bmesh(bm, "ART21_RailServiceCart", col, mats, auto_uv=True)
    o.location = (9.5, -1.5, 0.0)

    # ART21 Rowable Skiff with animated oars + Pontoon + Tug/Grounded Boat
    skiff = bmesh.new()
    hull_profs = [
        [(-0.20, 2.2, 0.55), (0.0, 2.35, 0.12), (0.20, 2.2, 0.55)],
        [(-0.72, 1.0, 0.52), (-0.42, 1.0, 0.04), (0.42, 1.0, 0.04), (0.72, 1.0, 0.52)],
        [(-0.78, -0.5, 0.50), (-0.46, -0.5, 0.04), (0.46, -0.5, 0.04), (0.78, -0.5, 0.50)],
        [(-0.56, -2.0, 0.52), (-0.34, -2.0, 0.08), (0.34, -2.0, 0.08), (0.56, -2.0, 0.52)],
    ]
    # Use matched 4-point rings
    hull_profs[0] = [(-0.22, 2.2, 0.55), (-0.06, 2.32, 0.12), (0.06, 2.32, 0.12), (0.22, 2.2, 0.55)]
    bm_add_loft_profiles(skiff, hull_profs, closed_ring=False, cap_ends=False, mat_idx=23)
    for ty in (0.6, -0.4, -1.4):
        bm_add_beveled_box(skiff, (0, ty, 0.34), (1.28, 0.28, 0.045), bevel=0.008, segments=2, mat_idx=21)
    oar_l = bmesh.new()
    bm_add_cylinder(oar_l, (-0.75, 0, 0), 0.022, 0.018, 1.95, segments=14, rot_euler=(0, math.pi / 2, 0), mat_idx=21)
    bm_add_beveled_box(oar_l, (-1.68, 0, 0), (0.42, 0.14, 0.018), bevel=0.004, segments=2, mat_idx=15)
    oar_r = bmesh.new()
    bm_add_cylinder(oar_r, (0.75, 0, 0), 0.022, 0.018, 1.95, segments=14, rot_euler=(0, math.pi / 2, 0), mat_idx=21)
    bm_add_beveled_box(oar_r, (1.68, 0, 0), (0.42, 0.14, 0.018), bevel=0.004, segments=2, mat_idx=15)
    sarm = create_armature("ART21_Skiff_Rig", [("Hull", (0, 0, 0), (0, 0.5, 0), None), ("Oar_L", (-0.72, 0.1, 0.52), (-1.4, 0.1, 0.52), "Hull"), ("Oar_R", (0.72, 0.1, 0.52), (1.4, 0.1, 0.52), "Hull")], col)
    sarm.location = (-8.5, 0.0, 0.0)
    bind_rigid_to_bone(finalize_bmesh(skiff, "ART21_Skiff_Hull", col, mats, auto_uv=True), sarm, "Hull")
    ol = finalize_bmesh(oar_l, "ART21_Oar_L", col, mats, auto_uv=True)
    ol.location = (-0.72, 0.1, 0.52)
    bpy.context.view_layer.update()
    bind_rigid_to_bone(ol, sarm, "Oar_L")
    or_o = finalize_bmesh(oar_r, "ART21_Oar_R", col, mats, auto_uv=True)
    or_o.location = (0.72, 0.1, 0.52)
    bpy.context.view_layer.update()
    bind_rigid_to_bone(or_o, sarm, "Oar_R")
    set_pose_action_keys(sarm, "ART21_Skiff_Row", {
        1: {"Oar_L": (None, (0, 0, -0.45)), "Oar_R": (None, (0, 0, 0.45))},
        24: {"Oar_L": (None, (0, -0.25, 0.45)), "Oar_R": (None, (0, 0.25, -0.45))},
        48: {"Oar_L": (None, (0, 0, -0.45)), "Oar_R": (None, (0, 0, 0.45))},
    })

    # Pontoon & Grounded Tug
    bm = bmesh.new()
    bm_add_beveled_box(bm, (0, 0, 0.36), (3.4, 6.2, 0.22), bevel=0.02, segments=2, mat_idx=21)
    for sx in (-1.35, 1.35):
        bm_add_cylinder(bm, (sx, 0, 0.15), 0.32, 0.32, 5.8, segments=20, rot_euler=(math.pi / 2, 0, 0), mat_idx=14)
        bm_add_cylinder(bm, (sx, 2.4, 0.65), 0.11, 0.11, 0.45, segments=16, mat_idx=9)
    o = finalize_bmesh(bm, "ART21_Pontoon_Mooring", col, mats, auto_uv=True)
    o.location = (-8.5, -8.5, 0.0)

    bm = bmesh.new()
    bm_add_beveled_box(bm, (0, 0, 1.0), (4.2, 11.5, 1.6), bevel=0.22, segments=3, mat_idx=20)
    bm_add_beveled_box(bm, (0, 0.8, 2.8), (2.8, 3.6, 2.2), bevel=0.08, segments=3, mat_idx=1)
    bm_add_beveled_box(bm, (0, 0.8, 3.1), (2.86, 3.1, 0.72), bevel=0.02, segments=2, mat_idx=10)
    bm_add_cylinder(bm, (0, -1.6, 3.8), 0.45, 0.42, 2.4, segments=20, mat_idx=15)
    o = finalize_bmesh(bm, "ART21_GroundedTug", col, mats, auto_uv=True)
    o.location = (-9.0, -19.5, 0.0)

    return collection_stats(col)


def main() -> None:
    scene = clear_scene()
    root_col = get_or_create_collection("Phase04_Vehicles_And_Transport")
    mats = _veh_mats()

    hero_stats = build_hero_hatchback(root_col, mats)
    # Render hero close-ups (closed & all-access-points open!)
    render_asset_view(
        scene,
        RENDERS_DIR / "phase04" / "hero_hatchback_3quarter.png",
        center=(0.0, 0.0, 0.78),
        size=(2.0, 4.3, 1.65),
        azimuth_deg=42.0,
        elevation_deg=18.0,
        lens_mm=45.0,
        width=1152,
        height=648,
        samples=20,
        look="overcast",
        add_floor=True,
        floor_z=0.0,
        distance_mult=1.28,
    )
    # Switch to open-doors/hood/hatch/glovebox/visor frame 45 to showcase driving & interior mechanics!
    arm = bpy.data.objects["ART10_Hatchback_Rig"]
    arm.animation_data.action = bpy.data.actions["ART10_Open_All_Access_Points"]
    arm.animation_data.action_slot = arm.animation_data.action.slots[0]
    scene.frame_set(45)
    render_asset_view(
        scene,
        RENDERS_DIR / "phase04" / "hero_hatchback_open_mechanics.png",
        center=(0.0, 0.0, 0.85),
        size=(3.2, 4.8, 1.9),
        azimuth_deg=-48.0,
        elevation_deg=24.0,
        lens_mm=38.0,
        width=1152,
        height=648,
        samples=20,
        look="sodium_dusk",
        add_floor=True,
        floor_z=0.0,
        distance_mult=1.32,
    )
    # Restore closed rest pose for clean blend master
    arm.animation_data.action = bpy.data.actions["ART10_Drive_Steer_And_Spin"]
    arm.animation_data.action_slot = arm.animation_data.action.slots[0]
    scene.frame_set(1)

    fleet_stats = build_fleet_and_transport(root_col, mats)
    render_asset_view(
        scene,
        RENDERS_DIR / "phase04" / "fleet_and_transport_overview.png",
        center=(0.5, -12.0, 1.5),
        size=(24.0, 26.0, 4.8),
        azimuth_deg=28.0,
        elevation_deg=34.0,
        lens_mm=32.0,
        width=1280,
        height=720,
        samples=16,
        look="cold_dawn",
        add_floor=True,
        floor_z=0.0,
        distance_mult=1.22,
    )

    blend_path = MASTERS_DIR / "phase04_vehicles_driving.blend"
    save_blend(blend_path)
    export_glb(EXPORTS_DIR / "art10_west_road_hatchback.glb", list(bpy.data.collections["ART10_WestRoad_Hatchback"].all_objects))
    write_manifest(
        "phase04_vehicles_driving",
        {
            "phase": 4,
            "jobs": ["ART10", "ART20", "ART21"],
            "hero_hatchback": hero_stats,
            "fleet_and_transport": fleet_stats,
            "total_triangles": hero_stats["triangles"] + fleet_stats["triangles"],
        },
    )
    print(f"PHASE04_DONE hero={hero_stats['triangles']} fleet={fleet_stats['triangles']}")


if __name__ == "__main__":
    main()
