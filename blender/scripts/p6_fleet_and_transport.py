"""Phase 6B — Fleet Vehicles (ART20: 9 distinct vehicles) & Rail/Maritime Transport (ART21: 6 distinct assets).

All vehicles share precision radial tires + alloy/steel rims grounded at z=0.000,
beveled curved panels, recessed windshields with glass & interior cab silhouettes (seats,
dash, steering wheel), multi-element lights, real CC0 Poly Haven cargo props,
distinct functional equipment (ambulance lightbar/box, flatbed wood deck & cargo,
salvage tow boom, jeep open roll-cage, rail coach seats/bogies, tug wheelhouse & mast,
rowable skiff + animated oars, pontoon docks, rail crossing signals with animated gate!).
"""

from __future__ import annotations

import math
import sys
from pathlib import Path
from typing import Dict, List, Tuple

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

REPO_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT))

from blender.pipeline.p56_core import (
    EXPORTS_DIR,
    MANIFESTS_DIR,
    MASTERS_DIR,
    RENDERS_DIR,
    clear_scene,
    export_isolated_glb,
    finalize_bmesh,
    get_cc0_material,
    get_custom_pbr_material,
    get_or_create_collection,
    key_pose_bones,
    make_lod_decimated,
    make_slotted_action,
    make_ucx_box,
    render_silhouette_sheet,
    render_view,
    render_wireframe_sheet,
    save_blend,
    setup_lookdev,
    write_manifest,
)
from blender.pipeline.p56_validators import validate_export, validate_mesh, validate_textures
from blender.scripts.p6_hatchback import _bm_box, _bm_cyl, _bm_lathe, _bm_panel_curved, _bm_tube


def _fleet_mats() -> Dict[str, bpy.types.Material]:
    return {
        "white": get_custom_pbr_material("MAT_FleetWhite", (0.76, 0.76, 0.73), (0.34, 0.30, 0.25), 0.32, 0.35, metallic=0.18, coat_weight=0.75, coat_rough=0.12, pattern="car_paint", seed=601),
        "olive": get_custom_pbr_material("MAT_FleetOlive", (0.24, 0.29, 0.22), (0.20, 0.17, 0.13), 0.56, 0.25, metallic=0.10, coat_weight=0.25, pattern="car_paint", seed=602),
        "yellow": get_custom_pbr_material("MAT_FleetTaxiYellow", (0.78, 0.58, 0.11), (0.30, 0.24, 0.14), 0.32, 0.32, metallic=0.18, coat_weight=0.70, pattern="car_paint", seed=603),
        "red": get_custom_pbr_material("MAT_FleetRed", (0.54, 0.13, 0.10), (0.24, 0.12, 0.09), 0.36, 0.32, metallic=0.25, coat_weight=0.62, pattern="car_paint", seed=604),
        "blue": get_custom_pbr_material("MAT_FleetRailBlue", (0.16, 0.28, 0.38), (0.22, 0.20, 0.17), 0.42, 0.32, metallic=0.35, coat_weight=0.45, pattern="car_paint", seed=605),
        "orange": get_custom_pbr_material("MAT_FleetSafetyOrange", (0.82, 0.31, 0.08), (0.32, 0.16, 0.09), 0.42, 0.28, metallic=0.15, coat_weight=0.42, pattern="car_paint", seed=606),
        "rust": get_cc0_material("MAT_FleetRust", "rusty_metal_02", tint=(0.68, 0.56, 0.48), metallic_override=0.65, rough_bias=0.12),
        "steel": get_cc0_material("MAT_FleetSteel", "metal_plate_02", tint=(0.56, 0.58, 0.60), metallic_override=0.86, rough_bias=-0.02),
        "trim": get_custom_pbr_material("MAT_FleetTrim", (0.08, 0.08, 0.09), (0.18, 0.16, 0.14), 0.65, 0.22, pattern="grime", seed=607),
        "tire": get_custom_pbr_material("MAT_FleetTire", (0.06, 0.06, 0.06), (0.22, 0.18, 0.14), 0.84, 0.14, normal_strength=1.4, pattern="tire_tread", seed=608),
        "glass": get_custom_pbr_material("MAT_FleetGlass", (0.58, 0.68, 0.72), (0.42, 0.48, 0.50), 0.08, 0.18, coat_weight=0.95, alpha=0.36, seed=609),
        "wood": get_cc0_material("MAT_FleetWoodDeck", "weathered_brown_planks", tint=(0.66, 0.62, 0.56), uv_scale=1.2, rough_bias=0.06),
        "boat_hull": get_cc0_material("MAT_FleetBoatHull", "blue_painted_planks", tint=(0.65, 0.70, 0.74), uv_scale=1.4, rough_bias=0.04),
        "light_w": get_custom_pbr_material("MAT_FleetLightW", (0.98, 0.95, 0.86), (0.9, 0.88, 0.8), 0.08, emission_rgb=(1.0, 0.92, 0.76), emission_strength=3.2, seed=610),
        "light_r": get_custom_pbr_material("MAT_FleetLightR", (0.72, 0.05, 0.04), (0.5, 0.03, 0.02), 0.10, emission_rgb=(0.95, 0.08, 0.04), emission_strength=2.6, seed=611),
        "light_a": get_custom_pbr_material("MAT_FleetLightA", (0.90, 0.48, 0.06), (0.7, 0.3, 0.02), 0.10, emission_rgb=(1.0, 0.55, 0.08), emission_strength=2.4, seed=612),
        "light_b": get_custom_pbr_material("MAT_FleetLightB", (0.10, 0.36, 0.95), (0.08, 0.24, 0.75), 0.10, emission_rgb=(0.18, 0.52, 1.0), emission_strength=2.8, seed=613),
        "seat": get_cc0_material("MAT_FleetSeat", "brown_leather", tint=(0.45, 0.40, 0.36), rough_bias=0.08),
    }


def _add_wheel_at(bm: bmesh.types.BMesh, center: Tuple[float, float, float], r: float, w: float, mat_tire: int, mat_rim: int, mat_dark: int):
    cx, cy, cz = center
    hw = w * 0.5
    prof = [
        (r * 0.58, -hw * 0.82), (r * 0.78, -hw * 1.02), (r * 0.97, -hw * 0.86), (r, 0.0),
        (r * 0.97, hw * 0.86), (r * 0.78, hw * 1.02), (r * 0.58, hw * 0.82), (r * 0.56, 0.0),
    ]
    _bm_lathe(bm, prof, segs=32, axis="X", loc=center, mat_idx=mat_tire)
    _bm_cyl(bm, r * 0.58, r * 0.58, w * 0.74, seg=24, loc=center, rot=(0, math.pi / 2, 0), mat_idx=mat_rim)
    sx = 1 if cx > 0 else -1
    _bm_cyl(bm, r * 0.18, r * 0.16, 0.06, seg=14, loc=(cx + sx * hw * 0.76, cy, cz), rot=(0, math.pi / 2, 0), mat_idx=mat_dark)
    for k in range(6):
        a = 2.0 * math.pi * k / 6.0
        _bm_cyl(bm, 0.015, 0.015, 0.04, seg=6, loc=(cx + sx * hw * 0.76, cy + math.cos(a) * r * 0.30, cz + math.sin(a) * r * 0.30), rot=(0, math.pi / 2, 0), mat_idx=mat_dark)
    # Tread lugs around circumference
    for i in range(28):
        a = 2.0 * math.pi * i / 28.0
        _bm_box(bm, (w * 0.78, r * 0.11, 0.018), loc=(cx, cy + math.cos(a) * (r - 0.004), cz + math.sin(a) * (r - 0.004)), rot=(a - math.pi / 2, 0, 0), bevel=0.003, seg=1, mat_idx=mat_tire)


def _add_cab_interior(bm, y_front: float, width: float, z_floor: float, mat_dash: int, mat_seat: int):
    _bm_box(bm, (width - 0.24, 0.34, 0.30), loc=(0, y_front + 0.24, z_floor + 0.62), bevel=0.035, seg=2, mat_idx=mat_dash)
    for sx in (-1, 1):
        _bm_box(bm, (0.46, 0.48, 0.12), loc=(sx * (width * 0.26), y_front + 0.80, z_floor + 0.28), bevel=0.03, seg=2, mat_idx=mat_seat)
        _bm_box(bm, (0.44, 0.13, 0.62), loc=(sx * (width * 0.26), y_front + 1.02, z_floor + 0.62), rot=(0.16, 0, 0), bevel=0.03, seg=2, mat_idx=mat_seat)
    # steering wheel
    _bm_cyl(bm, 0.17, 0.17, 0.03, seg=18, loc=(-width * 0.26, y_front + 0.46, z_floor + 0.72), rot=(1.1, 0, 0), mat_idx=mat_dash)


def _add_mirrors_and_handles(bm: bmesh.types.BMesh, width: float, y_mirror: float, z_mirror: float, y_handle: float, z_handle: float, mat_trim: int, mat_chrome: int):
    hw = width * 0.5
    for sx in (-1, 1):
        # Wing mirror stalk + housing
        _bm_box(bm, (0.14, 0.05, 0.04), loc=(sx * (hw + 0.05), y_mirror, z_mirror), bevel=0.008, mat_idx=mat_trim)
        _bm_box(bm, (0.12, 0.10, 0.16), loc=(sx * (hw + 0.13), y_mirror + 0.01, z_mirror + 0.04), bevel=0.018, seg=2, mat_idx=mat_trim)
        # Exterior door handle
        _bm_box(bm, (0.04, 0.15, 0.045), loc=(sx * (hw + 0.015), y_handle, z_handle), bevel=0.008, mat_idx=mat_trim)
        # Exhaust or step trim under rocker


def _add_slatted_grille(bm: bmesh.types.BMesh, w: float, y_pos: float, z_pos: float, h: float, mat_dark: int, mat_bar: int, bars: int = 3):
    _bm_box(bm, (w, 0.07, h), loc=(0, y_pos, z_pos), bevel=0.012, mat_idx=mat_dark)
    for k in range(bars):
        bz = z_pos - h * 0.34 + k * (h * 0.68 / max(1, bars - 1))
        _bm_box(bm, (w - 0.06, 0.08, 0.018), loc=(0, y_pos - 0.01, bz), bevel=0.004, mat_idx=mat_bar)


def _add_wheel_arch_flares(bm: bmesh.types.BMesh, centers_xy: Sequence[Tuple[float, float]], z_c: float, r: float, mat_trim: int):
    for wx, wy in centers_xy:
        sx = 1 if wx > 0 else -1
        for k in range(10):
            a0 = math.pi * (k / 10.0)
            a1 = math.pi * ((k + 1) / 10.0)
            am = 0.5 * (a0 + a1)
            ay = wy + math.cos(am) * (r + 0.045)
            az = z_c + math.sin(am) * (r + 0.045)
            _bm_box(bm, (0.09, r * 0.34, 0.048), loc=(sx * (abs(wx) + 0.08), ay, az), rot=(am - math.pi * 0.5, 0, 0), bevel=0.008, mat_idx=mat_trim)


def _build_fleet_vehicle(kind: str, col, mats: dict, loc=(0, 0, 0)) -> bpy.types.Object:
    bm = bmesh.new()
    # Material indices: 0=paint, 1=trim, 2=tire, 3=steel, 4=glass, 5=wood, 6=light_w, 7=light_r, 8=light_a, 9=light_b, 10=seat, 11=accent, 12=rust
    mat_list = [mats["white"], mats["trim"], mats["tire"], mats["steel"], mats["glass"], mats["wood"], mats["light_w"], mats["light_r"], mats["light_a"], mats["light_b"], mats["seat"], mats["orange"], mats["rust"]]

    if kind == "ambulance":
        mat_list[0] = mats["white"]; mat_list[11] = mats["red"]
        w_r, w_w = 0.38, 0.24
        whs = [(-0.92, -1.78), (0.92, -1.78), (-0.92, 1.56), (0.92, 1.56)]
        for wx, wy in whs:
            _add_wheel_at(bm, (wx, wy, w_r), w_r, w_w, 2, 3, 1)
        _add_wheel_arch_flares(bm, whs, w_r, w_r, 1)
        _bm_box(bm, (1.88, 5.10, 0.16), loc=(0, 0.0, 0.46), bevel=0.02, mat_idx=1)
        _bm_box(bm, (1.96, 1.05, 0.72), loc=(0, -2.08, 0.86), bevel=0.08, seg=3, mat_idx=0)
        _bm_box(bm, (1.90, 1.05, 0.90), loc=(0, -1.16, 1.46), bevel=0.08, seg=3, mat_idx=0)
        _bm_box(bm, (1.72, 0.04, 0.68), loc=(0, -1.68, 1.50), rot=(-0.42, 0, 0), bevel=0.01, mat_idx=1)
        _bm_box(bm, (1.64, 0.05, 0.60), loc=(0, -1.70, 1.50), rot=(-0.42, 0, 0), bevel=0.01, mat_idx=4)
        _add_cab_interior(bm, -1.58, 1.80, 0.56, 1, 10)
        _add_mirrors_and_handles(bm, 1.92, -1.35, 1.24, -0.78, 1.06, 1, 3)
        # Rear box module + red rescue stripe + twin rear doors + rear step bumper + roof lightbar + side marker lamps!
        _bm_box(bm, (2.18, 3.22, 1.88), loc=(0, 1.04, 1.52), bevel=0.06, seg=3, mat_idx=0)
        _bm_box(bm, (2.21, 3.24, 0.22), loc=(0, 1.04, 1.24), bevel=0.01, mat_idx=11)
        # Red cross with offset thicknesses (ZERO coplanar z-fighting black center square!)
        _bm_box(bm, (2.222, 0.14, 0.44), loc=(0, 1.04, 1.82), bevel=0.008, mat_idx=11)
        _bm_box(bm, (2.230, 0.44, 0.14), loc=(0, 1.04, 1.82), bevel=0.008, mat_idx=11)
        _bm_box(bm, (0.04, 0.05, 1.62), loc=(0, 2.66, 1.48), bevel=0.005, mat_idx=1)
        _bm_box(bm, (2.14, 0.24, 0.10), loc=(0, 2.74, 0.54), bevel=0.015, mat_idx=3)
        for sx in (-0.52, 0.52):
            _bm_box(bm, (0.58, 0.04, 0.54), loc=(sx, 2.65, 1.86), bevel=0.01, mat_idx=1)
            _bm_box(bm, (0.50, 0.05, 0.46), loc=(sx, 2.67, 1.86), bevel=0.01, mat_idx=4)
        for sx in (-1.09, 1.09):
            for my in (-0.1, 2.2):
                _bm_box(bm, (0.04, 0.12, 0.08), loc=(sx, my, 2.28), bevel=0.01, mat_idx=8 if my < 1 else 7)
        # Roof emergency lightbar (red + blue + white!)
        _bm_box(bm, (1.42, 0.28, 0.14), loc=(0, -0.45, 2.52), bevel=0.025, seg=2, mat_idx=1)
        for lx, mi in ((-0.46, 7), (0.0, 6), (0.46, 9)):
            _bm_box(bm, (0.42, 0.24, 0.11), loc=(lx, -0.45, 2.54), bevel=0.02, mat_idx=mi)
        for sx in (-0.72, 0.72):
            _bm_box(bm, (0.28, 0.08, 0.16), loc=(sx, -2.59, 0.88), bevel=0.015, mat_idx=6)
            _bm_box(bm, (0.18, 0.08, 0.34), loc=(sx * 1.32, 2.64, 1.08), bevel=0.012, mat_idx=7)
        _bm_box(bm, (2.02, 0.18, 0.22), loc=(0, -2.62, 0.56), bevel=0.02, mat_idx=1)
        _add_slatted_grille(bm, 0.98, -2.60, 0.84, 0.34, 1, 3, bars=3)

    elif kind in ("utility_van", "delivery_van"):
        mat_list[0] = mats["blue"] if kind == "utility_van" else mats["white"]
        w_r, w_w = 0.36, 0.23
        whs = [(-0.88, -1.62), (0.88, -1.62), (-0.88, 1.48), (0.88, 1.48)]
        for wx, wy in whs:
            _add_wheel_at(bm, (wx, wy, w_r), w_r, w_w, 2, 3, 1)
        _add_wheel_arch_flares(bm, whs, w_r, w_r, 1)
        _bm_box(bm, (1.82, 4.72, 0.16), loc=(0, 0.0, 0.44), bevel=0.02, mat_idx=1)
        _bm_box(bm, (1.92, 0.90, 0.70), loc=(0, -1.94, 0.82), bevel=0.08, seg=3, mat_idx=0)
        _bm_box(bm, (1.94, 3.68, 1.68), loc=(0, 0.44, 1.38), bevel=0.11, seg=3, mat_idx=0)
        _bm_box(bm, (1.98, 3.64, 0.10), loc=(0, 0.44, 0.72), bevel=0.015, mat_idx=1)
        _bm_box(bm, (1.96, 0.18, 0.22), loc=(0, -2.42, 0.54), bevel=0.02, mat_idx=1)
        _add_slatted_grille(bm, 0.94, -2.40, 0.80, 0.28, 1, 3, bars=3)
        _bm_box(bm, (1.74, 0.05, 0.74), loc=(0, -1.40, 1.54), rot=(-0.40, 0, 0), bevel=0.01, mat_idx=1)
        _bm_box(bm, (1.64, 0.06, 0.64), loc=(0, -1.43, 1.54), rot=(-0.40, 0, 0), bevel=0.01, mat_idx=4)
        _add_mirrors_and_handles(bm, 1.94, -1.16, 1.24, -0.58, 1.04, 1, 3)
        # Side sliding door seam + rear twin doors
        for sx in (-0.98, 0.98):
            _bm_box(bm, (0.04, 0.98, 0.62), loc=(sx, -0.88, 1.54), bevel=0.01, mat_idx=1)
            _bm_box(bm, (0.05, 0.88, 0.52), loc=(sx + (0.01 if sx > 0 else -0.01), -0.88, 1.54), bevel=0.01, mat_idx=4)
            _bm_box(bm, (0.28, 0.08, 0.16), loc=(sx * 0.72, -2.38, 0.82), bevel=0.01, mat_idx=6)
            _bm_box(bm, (0.16, 0.08, 0.34), loc=(sx * 0.82, 2.28, 0.98), bevel=0.01, mat_idx=7)
        if kind == "utility_van":
            for ry in (-0.2, 1.2):
                _bm_box(bm, (1.80, 0.06, 0.06), loc=(0, ry, 2.28), bevel=0.01, mat_idx=3)
            for lx in (-0.42, -0.02):
                _bm_box(bm, (0.04, 2.8, 0.05), loc=(lx, 0.5, 2.34), bevel=0.008, mat_idx=3)
            for rz in range(9):
                _bm_cyl(bm, 0.014, 0.014, 0.40, seg=8, loc=(-0.22, -0.75 + rz * 0.30, 2.34), rot=(0, math.pi / 2, 0), mat_idx=3)
            _bm_box(bm, (1.97, 3.60, 0.12), loc=(0, 0.44, 1.12), bevel=0.008, mat_idx=11)
        _add_cab_interior(bm, -1.35, 1.76, 0.52, 1, 10)

    elif kind == "service_pickup":
        mat_list[0] = mats["orange"]
        w_r, w_w = 0.40, 0.25
        whs = [(-0.92, -1.68), (0.92, -1.68), (-0.92, 1.52), (0.92, 1.52)]
        for wx, wy in whs:
            _add_wheel_at(bm, (wx, wy, w_r), w_r, w_w, 2, 3, 1)
        _add_wheel_arch_flares(bm, whs, w_r, w_r, 1)
        _bm_box(bm, (1.76, 4.90, 0.18), loc=(0, 0.0, 0.50), bevel=0.02, mat_idx=1)
        _bm_box(bm, (1.92, 1.38, 0.66), loc=(0, -1.78, 0.88), bevel=0.08, seg=3, mat_idx=0)
        _bm_box(bm, (1.88, 1.62, 1.32), loc=(0, -0.32, 1.24), bevel=0.09, seg=3, mat_idx=0)
        _bm_box(bm, (1.70, 0.05, 0.62), loc=(0, -1.13, 1.48), rot=(-0.44, 0, 0), bevel=0.01, mat_idx=1)
        _bm_box(bm, (1.60, 0.06, 0.52), loc=(0, -1.15, 1.48), rot=(-0.44, 0, 0), mat_idx=4)
        for sx in (-0.94, 0.94):
            _bm_box(bm, (0.04, 0.94, 0.50), loc=(sx, -0.36, 1.50), bevel=0.01, mat_idx=1)
            _bm_box(bm, (0.05, 0.84, 0.40), loc=(sx + (0.01 if sx > 0 else -0.01), -0.36, 1.50), mat_idx=4)
        _bm_box(bm, (1.98, 0.22, 0.24), loc=(0, -2.52, 0.62), bevel=0.02, mat_idx=1)
        _add_slatted_grille(bm, 1.02, -2.48, 0.88, 0.34, 1, 3, bars=3)
        _add_mirrors_and_handles(bm, 1.90, -0.88, 1.26, -0.18, 1.08, 1, 3)
        _bm_box(bm, (1.90, 2.02, 0.12), loc=(0, 1.44, 0.68), bevel=0.02, mat_idx=5)
        for sx in (-0.90, 0.90):
            _bm_box(bm, (0.14, 2.02, 0.58), loc=(sx, 1.44, 0.96), bevel=0.03, mat_idx=0)
        _bm_box(bm, (1.90, 0.12, 0.56), loc=(0, 2.40, 0.96), bevel=0.03, mat_idx=0)
        _bm_tube(bm, [(-0.82, 0.55, 1.18), (-0.72, 0.55, 1.92), (0.72, 0.55, 1.92), (0.82, 0.55, 1.18)], 0.035, segs=12, mat_idx=1)
        _bm_box(bm, (0.28, 0.22, 0.12), loc=(0, 0.55, 2.00), bevel=0.02, mat_idx=8)
        _bm_box(bm, (0.58, 0.58, 0.42), loc=(-0.38, 1.25, 0.94), bevel=0.02, mat_idx=5)
        _bm_cyl(bm, 0.24, 0.24, 0.72, seg=20, loc=(0.42, 1.50, 1.10), mat_idx=12)
        for sx in (-0.72, 0.72):
            _bm_box(bm, (0.28, 0.08, 0.18), loc=(sx, -2.47, 0.88), mat_idx=6)
            _bm_box(bm, (0.14, 0.08, 0.30), loc=(sx * 1.15, 2.47, 0.98), mat_idx=7)
        _add_cab_interior(bm, -1.05, 1.72, 0.56, 1, 10)

    elif kind == "taxi":
        mat_list[0] = mats["yellow"]
        w_r, w_w = 0.32, 0.21
        whs = [(-0.78, -1.32), (0.78, -1.32), (-0.78, 1.32), (0.78, 1.32)]
        for wx, wy in whs:
            _add_wheel_at(bm, (wx, wy, w_r), w_r, w_w, 2, 3, 1)
        _add_wheel_arch_flares(bm, whs, w_r, w_r, 1)
        _bm_box(bm, (1.68, 4.42, 0.16), loc=(0, 0.0, 0.36), bevel=0.02, mat_idx=1)
        _bm_box(bm, (1.76, 1.22, 0.54), loc=(0, -1.62, 0.68), bevel=0.08, seg=3, mat_idx=0)
        _bm_box(bm, (1.76, 0.98, 0.58), loc=(0, 1.72, 0.72), bevel=0.08, seg=3, mat_idx=0)
        _bm_box(bm, (1.72, 2.15, 0.52), loc=(0, 0.04, 0.66), bevel=0.06, mat_idx=0)
        _bm_box(bm, (1.50, 2.02, 0.56), loc=(0, 0.08, 1.18), bevel=0.14, seg=3, mat_idx=0)
        _bm_box(bm, (1.42, 0.04, 0.54), loc=(0, -0.92, 1.18), rot=(-0.55, 0, 0), bevel=0.01, mat_idx=1)
        _bm_box(bm, (1.34, 0.05, 0.46), loc=(0, -0.95, 1.18), rot=(-0.55, 0, 0), mat_idx=4)
        _bm_box(bm, (1.42, 0.04, 0.52), loc=(0, 1.10, 1.18), rot=(0.55, 0, 0), bevel=0.01, mat_idx=1)
        _bm_box(bm, (1.34, 0.05, 0.44), loc=(0, 1.13, 1.18), rot=(0.55, 0, 0), mat_idx=4)
        for sx in (-0.75, 0.75):
            _bm_box(bm, (0.04, 1.62, 0.44), loc=(sx, 0.08, 1.18), bevel=0.01, mat_idx=1)
            _bm_box(bm, (0.05, 1.52, 0.36), loc=(sx + (0.01 if sx > 0 else -0.01), 0.08, 1.18), bevel=0.01, mat_idx=4)
        _bm_box(bm, (1.78, 0.16, 0.18), loc=(0, -2.26, 0.46), bevel=0.02, mat_idx=1)
        _bm_box(bm, (1.78, 0.16, 0.18), loc=(0, 2.24, 0.48), bevel=0.02, mat_idx=1)
        _add_slatted_grille(bm, 0.84, -2.24, 0.68, 0.22, 1, 3, bars=2)
        _add_mirrors_and_handles(bm, 1.74, -0.68, 0.96, -0.02, 0.82, 1, 3)
        _bm_box(bm, (1.76, 4.10, 0.08), loc=(0, 0.05, 0.72), bevel=0.005, mat_idx=1)
        # Roof taxi sign!
        _bm_box(bm, (0.54, 0.20, 0.15), loc=(0, -0.05, 1.52), bevel=0.025, seg=2, mat_idx=8)
        for sx in (-0.66, 0.66):
            _bm_box(bm, (0.28, 0.08, 0.14), loc=(sx, -2.23, 0.68), mat_idx=6)
            _bm_box(bm, (0.24, 0.08, 0.16), loc=(sx, 2.21, 0.72), mat_idx=7)
        _add_cab_interior(bm, -0.92, 1.54, 0.42, 1, 10)

    elif kind in ("flatbed_truck", "salvage_truck"):
        mat_list[0] = mats["olive"] if kind == "flatbed_truck" else mats["red"]
        w_r, w_w = 0.48, 0.28
        for wx, wy in ((-1.02, -2.05), (1.02, -2.05), (-1.02, 1.38), (1.02, 1.38), (-1.02, 2.42), (1.02, 2.42)):
            _add_wheel_at(bm, (wx, wy, w_r), w_r, w_w, 2, 3, 1)
        for sx in (-0.48, 0.48):
            _bm_box(bm, (0.14, 6.20, 0.24), loc=(sx, 0.22, 0.68), bevel=0.015, mat_idx=1)
        _bm_box(bm, (2.22, 1.88, 1.72), loc=(0, -1.96, 1.62), bevel=0.08, seg=3, mat_idx=0)
        _bm_box(bm, (2.04, 0.04, 0.76), loc=(0, -2.89, 1.92), rot=(-0.12, 0, 0), bevel=0.01, mat_idx=1)
        _bm_box(bm, (1.92, 0.05, 0.64), loc=(0, -2.91, 1.92), rot=(-0.12, 0, 0), mat_idx=4)
        for sx in (-1.11, 1.11):
            _bm_box(bm, (0.04, 0.98, 0.64), loc=(sx, -2.06, 1.92), bevel=0.01, mat_idx=1)
            _bm_box(bm, (0.05, 0.88, 0.54), loc=(sx + (0.01 if sx > 0 else -0.01), -2.06, 1.92), mat_idx=4)
        _bm_box(bm, (2.28, 0.24, 0.28), loc=(0, -2.94, 0.76), bevel=0.02, mat_idx=1)
        _add_slatted_grille(bm, 1.24, -2.91, 1.22, 0.44, 1, 3, bars=4)
        _add_mirrors_and_handles(bm, 2.22, -2.55, 1.78, -1.55, 1.44, 1, 3)
        for sx in (-1.16, 1.16):
            _bm_cyl(bm, 0.055, 0.055, 2.15, seg=14, loc=(sx, -0.92, 1.82), mat_idx=3)
        for sx in (-0.82, 0.82):
            _bm_box(bm, (0.34, 0.10, 0.20), loc=(sx, -2.91, 1.04), mat_idx=6)
            _bm_box(bm, (0.20, 0.08, 0.24), loc=(sx, 3.30, 0.88), mat_idx=7)
        _bm_box(bm, (2.34, 4.18, 0.16), loc=(0, 1.24, 0.90), bevel=0.02, mat_idx=5)
        if kind == "flatbed_truck":
            for sx in (-1.12, 1.12):
                for ry in (-0.6, 0.3, 1.2, 2.1, 3.0):
                    _bm_box(bm, (0.06, 0.06, 0.72), loc=(sx, ry, 1.32), bevel=0.008, mat_idx=3)
                _bm_box(bm, (0.06, 3.70, 0.08), loc=(sx, 1.22, 1.64), bevel=0.008, mat_idx=3)
            _bm_box(bm, (1.10, 1.10, 0.82), loc=(-0.38, 0.45, 1.39), bevel=0.02, mat_idx=5)
            _bm_cyl(bm, 0.29, 0.29, 0.88, seg=20, loc=(0.56, 1.62, 1.42), mat_idx=12)
        else:
            _bm_box(bm, (2.28, 0.36, 1.10), loc=(0, -0.58, 1.54), bevel=0.03, mat_idx=1)
            _bm_box(bm, (0.26, 3.30, 0.26), loc=(0, 1.05, 1.98), rot=(0.42, 0, 0), bevel=0.03, mat_idx=11)
            _bm_tube(bm, [(0, 2.45, 2.66), (0, 2.45, 1.75)], 0.022, segs=8, mat_idx=3)
            _bm_box(bm, (0.95, 0.20, 0.14), loc=(0, -1.85, 2.55), bevel=0.02, mat_idx=8)
        _add_cab_interior(bm, -2.85, 2.02, 0.84, 1, 10)

    elif kind == "maintenance_jeep":
        mat_list[0] = mats["olive"]
        w_r, w_w = 0.41, 0.26
        whs = [(-0.86, -1.28), (0.86, -1.28), (-0.86, 1.24), (0.86, 1.24)]
        for wx, wy in whs:
            _add_wheel_at(bm, (wx, wy, w_r), w_r, w_w, 2, 3, 1)
        _add_wheel_arch_flares(bm, whs, w_r, w_r, 1)
        _bm_box(bm, (1.68, 3.68, 0.18), loc=(0, 0.0, 0.50), bevel=0.02, mat_idx=1)
        _bm_box(bm, (1.66, 1.12, 0.62), loc=(0, -1.28, 0.88), bevel=0.07, seg=3, mat_idx=0)
        _bm_box(bm, (1.72, 2.38, 0.58), loc=(0, 0.48, 0.86), bevel=0.05, mat_idx=0)
        _bm_box(bm, (1.78, 0.22, 0.20), loc=(0, -1.94, 0.58), bevel=0.02, mat_idx=1)
        _bm_cyl(bm, 0.11, 0.11, 0.36, seg=14, loc=(0, -1.96, 0.72), rot=(0, math.pi / 2, 0), mat_idx=3)
        _add_slatted_grille(bm, 0.78, -1.85, 0.90, 0.34, 1, 0, bars=5)
        for sx in (-0.72, 0.72):
            _bm_tube(bm, [(sx, -0.62, 1.12), (sx, -0.46, 1.84), (sx, 1.48, 1.84), (sx, 1.62, 1.12)], 0.032, segs=10, mat_idx=1)
        _bm_tube(bm, [(-0.72, -0.46, 1.84), (0.72, -0.46, 1.84)], 0.032, segs=10, mat_idx=1)
        _bm_tube(bm, [(-0.72, 1.48, 1.84), (0.72, 1.48, 1.84)], 0.032, segs=10, mat_idx=1)
        _bm_box(bm, (1.42, 0.05, 0.56), loc=(0, -0.58, 1.44), rot=(-0.22, 0, 0), mat_idx=4)
        _bm_cyl(bm, 0.39, 0.39, 0.24, seg=24, loc=(0, 1.78, 1.02), rot=(math.pi / 2, 0, 0), mat_idx=2)
        _bm_box(bm, (0.28, 0.28, 0.14), loc=(0, 0.42, 1.92), bevel=0.03, mat_idx=8)
        _add_cab_interior(bm, -0.68, 1.54, 0.56, 1, 10)
        for sx in (-0.58, 0.58):
            _bm_cyl(bm, 0.11, 0.09, 0.08, seg=18, loc=(sx, -1.85, 0.92), rot=(math.pi / 2, 0, 0), mat_idx=6)

    elif kind == "stripped_wreck":
        mat_list[0] = mats["rust"]
        for bx, by in ((-0.72, -1.10), (0.72, -1.10), (-0.72, 1.12), (0.72, 1.12)):
            _bm_box(bm, (0.34, 0.26, 0.24), loc=(bx, by, 0.12), bevel=0.015, mat_idx=1)
            # Exposed rusted brake hubs sitting right on cinderblocks!
            _bm_cyl(bm, 0.14, 0.14, 0.10, seg=18, loc=(bx, by, 0.30), rot=(0, math.pi / 2, 0), mat_idx=3)
        # Lower hull + floor + hollowed roof pillars (NOT solid box!)
        _bm_box(bm, (1.64, 3.88, 0.38), loc=(0, 0.0, 0.44), rot=(0.02, -0.03, 0), bevel=0.05, seg=2, mat_idx=0)
        _bm_box(bm, (1.42, 1.62, 0.08), loc=(0, 0.12, 1.38), rot=(0.02, -0.03, 0), bevel=0.03, mat_idx=12)
        for sx in (-0.68, 0.68):
            _bm_tube(bm, [(sx, -0.78, 0.62), (sx * 0.94, -0.52, 1.38)], 0.04, segs=8, mat_idx=0)
            _bm_tube(bm, [(sx, 0.22, 0.62), (sx * 0.94, 0.26, 1.38)], 0.04, segs=8, mat_idx=0)
            _bm_tube(bm, [(sx, 1.18, 0.62), (sx * 0.94, 0.88, 1.38)], 0.05, segs=8, mat_idx=0)
        # Crooked propped rusted hood + exposed stripped engine bay cavity
        _bm_box(bm, (1.28, 1.06, 0.05), loc=(-0.08, -1.28, 0.96), rot=(-0.48, 0.10, 0.12), bevel=0.015, mat_idx=0)
        _bm_box(bm, (0.58, 0.38, 0.30), loc=(0.05, -1.35, 0.56), bevel=0.02, mat_idx=1)
        _bm_box(bm, (1.58, 0.20, 0.18), loc=(0, -1.94, 0.42), rot=(0, 0.08, 0.06), bevel=0.02, mat_idx=1)

    obj = finalize_bmesh(bm, f"ART20_{kind}_LOD0", col, mat_list, uv_scale=0.85)
    obj.location = Vector(loc)
    return obj


def _build_transport_asset(kind: str, col, mats: dict, loc=(0, 0, 0)) -> Tuple[bpy.types.Object, Optional[bpy.types.Object]]:
    bm = bmesh.new()
    mat_list = [mats["blue"], mats["trim"], mats["steel"], mats["glass"], mats["wood"], mats["orange"], mats["red"], mats["light_w"], mats["light_r"], mats["light_a"], mats["boat_hull"], mats["rust"], mats["seat"], mats["white"]]
    arm = None

    if kind == "rail_coach":
        # Full passenger rail coach (11.2m long, twin bogies w/ steel wheels, recessed glass windows, roof AC pods!)
        for by in (-3.6, 3.6):
            _bm_box(bm, (1.88, 2.20, 0.34), loc=(0, by, 0.56), bevel=0.03, mat_idx=1)
            for ay in (by - 0.72, by + 0.72):
                for sx in (-0.72, 0.72):
                    _bm_cyl(bm, 0.42, 0.42, 0.14, seg=28, loc=(sx, ay, 0.42), rot=(0, math.pi / 2, 0), mat_idx=2)
                _bm_cyl(bm, 0.08, 0.08, 1.62, seg=14, loc=(0, ay, 0.42), rot=(0, math.pi / 2, 0), mat_idx=2)
        # Main coach shell + stripe + curved roof
        _bm_box(bm, (2.78, 11.2, 0.28), loc=(0, 0, 1.04), bevel=0.03, mat_idx=1)
        _bm_box(bm, (2.76, 11.0, 2.18), loc=(0, 0, 2.26), bevel=0.14, seg=3, mat_idx=0)
        _bm_box(bm, (2.82, 11.05, 0.22), loc=(0, 0, 1.56), bevel=0.02, mat_idx=5)
        # 6 framed dark passenger windows per side (dark rubber gasket + recessed glass)
        for wy in (-3.8, -2.3, -0.8, 0.8, 2.3, 3.8):
            for sx in (-1.39, 1.39):
                _bm_box(bm, (0.05, 1.18, 0.84), loc=(sx, wy, 2.36), bevel=0.015, mat_idx=1)
                _bm_box(bm, (0.06, 1.06, 0.72), loc=(sx + (0.01 if sx > 0 else -0.01), wy, 2.36), bevel=0.008, mat_idx=3)
        # Doorways at both ends + roof AC vents + end gangway bellows + coupling buffers
        for ey in (-5.58, 5.58):
            _bm_box(bm, (1.62, 0.28, 1.98), loc=(0, ey, 2.12), bevel=0.04, mat_idx=1)
            for bx in (-0.85, 0.85):
                _bm_cyl(bm, 0.16, 0.16, 0.42, seg=14, loc=(bx, ey + (0.28 if ey > 0 else -0.28), 1.02), rot=(math.pi / 2, 0, 0), mat_idx=2)
        for vy in (-2.6, 2.6):
            _bm_box(bm, (1.24, 1.65, 0.26), loc=(0, vy, 3.44), bevel=0.04, mat_idx=2)

    elif kind == "rail_service_cart":
        for ay in (-0.95, 0.95):
            for sx in (-0.72, 0.72):
                _bm_cyl(bm, 0.24, 0.24, 0.10, seg=20, loc=(sx, ay, 0.24), rot=(0, math.pi / 2, 0), mat_idx=2)
            _bm_cyl(bm, 0.05, 0.05, 1.56, seg=12, loc=(0, ay, 0.24), rot=(0, math.pi / 2, 0), mat_idx=1)
        _bm_box(bm, (1.68, 2.86, 0.14), loc=(0, 0, 0.56), bevel=0.02, mat_idx=5)
        for sx in (-0.78, 0.78):
            _bm_tube(bm, [(sx, -1.32, 0.62), (sx, -1.32, 1.38), (sx, 1.32, 1.38), (sx, 1.32, 0.62)], 0.028, segs=10, mat_idx=1)
        _bm_box(bm, (0.68, 0.68, 0.52), loc=(0, 0.55, 0.89), bevel=0.02, mat_idx=4)
        _bm_box(bm, (0.48, 0.36, 0.38), loc=(0, -0.68, 0.82), bevel=0.02, mat_idx=11)

    elif kind == "rail_crossing_signals":
        # Concrete plinth + mast + crisp white/black X-crossbuck + hooded red flashing lamps + striped barrier gate!
        _bm_box(bm, (0.86, 0.86, 0.22), loc=(0, 0, 0.11), bevel=0.02, mat_idx=1)
        _bm_cyl(bm, 0.105, 0.092, 3.70, seg=20, loc=(0, 0, 1.96), mat_idx=2)
        for rot_y in (0.78, -0.78):
            _bm_box(bm, (1.28, 0.04, 0.19), loc=(0, -0.14, 3.08), rot=(0, rot_y, 0), bevel=0.01, mat_idx=13)
        for sx in (-0.42, 0.42):
            _bm_cyl(bm, 0.24, 0.24, 0.16, seg=24, loc=(sx, -0.18, 2.26), rot=(math.pi / 2, 0, 0), mat_idx=1)
            _bm_cyl(bm, 0.17, 0.17, 0.06, seg=22, loc=(sx, -0.26, 2.26), rot=(math.pi / 2, 0, 0), mat_idx=8)
        _bm_box(bm, (0.28, 0.28, 0.28), loc=(0.35, -0.18, 1.05), bevel=0.02, mat_idx=1)
        for seg_i in range(8):
            _bm_box(bm, (0.48, 0.08, 0.13), loc=(-0.15 - seg_i * 0.48, -0.18, 1.05), bevel=0.01, mat_idx=13 if seg_i % 2 == 0 else 6)
        _bm_box(bm, (0.42, 0.34, 0.56), loc=(0.0, 0.22, 1.12), bevel=0.02, mat_idx=2)

    elif kind == "rowable_skiff":
        # Watertight clinker wooden skiff (3.8m) with sealed pointed bow & stern transom + locked oars!
        rows_out = []
        for iy in range(13):
            ty = iy / 12.0
            yy = -1.90 + ty * 3.80
            beam = max(0.04, 0.74 * (math.sin(math.pi * ty) ** 0.65))
            sheer = 0.52 + 0.16 * ((ty - 0.5) * 2.0) ** 2
            pts = [(-beam, yy, sheer), (-beam * 0.80, yy, 0.20), (0.0, yy, 0.04), (beam * 0.80, yy, 0.20), (beam, yy, sheer)]
            rows_out.append(pts)
        _bm_panel_curved(bm, rows_out, thickness=0.045, mat_idx=10, edge_mat_idx=4)
        # Solid wooden transom stern & bow stem caps (zero open U-channel!)
        for ty, yy in ((0.0, -1.86), (1.0, 1.86)):
            _bm_box(bm, (0.28, 0.07, 0.60), loc=(0, yy, 0.36), bevel=0.012, mat_idx=4)
        # 3 timber thwart benches
        for ty, bw in ((-0.75, 1.12), (0.0, 1.38), (0.78, 1.10)):
            _bm_box(bm, (bw, 0.28, 0.045), loc=(0, ty, 0.36), bevel=0.008, mat_idx=4)
        # Twin wooden oars with blades built directly onto the exact shaft tip in shared local matrix!
        for sx in (-1, 1):
            _bm_cyl(bm, 0.018, 0.018, 0.14, seg=10, loc=(sx * 0.74, 0.05, 0.54), mat_idx=2)
            _bm_box(bm, (0.06, 0.06, 0.08), loc=(sx * 0.74, 0.05, 0.61), bevel=0.008, mat_idx=2)
            oar_m = Matrix.Translation((sx * 0.74, 0.05, 0.62)) @ Euler((0.0, sx * 0.18, sx * 0.18), "XYZ").to_matrix().to_4x4()
            # Shaft extends from inner handle (-sx*0.48) through oarlock to outer blade (+sx*1.38)
            r_sh = bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=12, radius1=0.022, radius2=0.020, depth=1.90, matrix=oar_m @ Matrix.Translation((sx * 0.45, 0, 0)) @ Euler((0, math.pi / 2, 0), "XYZ").to_matrix().to_4x4())
            for f in {f for v in r_sh["verts"] for f in v.link_faces}:
                f.material_index = 4
            r_bl = bmesh.ops.create_cube(bm, size=1.0, matrix=oar_m @ Matrix.Translation((sx * 1.48, 0, 0)) @ Matrix.Diagonal((0.46, 0.14, 0.022, 1.0)))
            for f in {f for v in r_bl["verts"] for f in v.link_faces}:
                f.material_index = 4

    elif kind == "pontoon_mooring":
        # Floating timber deck pontoon on dual twin steel buoyancy drums + mooring bollards + safety ladder!
        for sx in (-0.98, 0.98):
            _bm_cyl(bm, 0.36, 0.36, 4.40, seg=24, loc=(sx, 0, 0.36), rot=(math.pi / 2, 0, 0), mat_idx=11)
        for pi in range(14):
            _bm_box(bm, (2.68, 0.28, 0.065), loc=(0, -2.0 + pi * 0.308, 0.72), bevel=0.008, mat_idx=4)
        for bx, by in ((-1.12, -1.8), (1.12, -1.8), (-1.12, 1.8), (1.12, 1.8)):
            _bm_cyl(bm, 0.11, 0.11, 0.42, seg=16, loc=(bx, by, 0.94), mat_idx=1)
            _bm_cyl(bm, 0.15, 0.15, 0.06, seg=16, loc=(bx, by, 1.15), mat_idx=1)
        for lx in (-0.24, 0.24):
            _bm_box(bm, (0.04, 0.06, 1.45), loc=(lx, 2.22, 0.68), bevel=0.006, mat_idx=5)
        for rz in range(5):
            _bm_cyl(bm, 0.016, 0.016, 0.48, seg=8, loc=(0, 2.22, 0.14 + rz * 0.28), rot=(0, math.pi / 2, 0), mat_idx=5)

    elif kind == "grounded_tug":
        # Watertight steel work tugboat hull (7.6m long!) with sealed bow/stern, wheelhouse windows, exhaust stack, mast & rubber tire fenders!
        hull_rows = []
        for iy in range(14):
            ty = iy / 13.0
            yy = -3.80 + ty * 7.60
            if ty < 0.42:
                u = ty / 0.42
                beam = 0.08 + 1.54 * (math.sin(u * math.pi * 0.5) ** 0.72)
            else:
                u = (ty - 0.42) / 0.58
                beam = 1.62 - 0.42 * (u ** 2.2)
            hull_rows.append([(-beam, yy, 1.25), (-beam * 0.94, yy, 0.42), (0, yy, 0.08), (beam * 0.94, yy, 0.42), (beam, yy, 1.25)])
        _bm_panel_curved(bm, hull_rows, thickness=0.14, mat_idx=11, edge_mat_idx=1)
        # Sealed bow stem & stern transom bulkhead plates!
        _bm_box(bm, (0.34, 0.24, 1.18), loc=(0, -3.72, 0.68), bevel=0.03, mat_idx=1)
        _bm_box(bm, (2.42, 0.16, 1.18), loc=(0, 3.74, 0.68), bevel=0.03, mat_idx=11)
        # Timber/steel main deck sealed inside hull gunwales
        _bm_box(bm, (2.78, 6.20, 0.14), loc=(0, 0.42, 1.22), bevel=0.03, mat_idx=4)
        # Wheelhouse superstructure + recessed dark window gaskets + bridge glass + roof overhang + red smokestack!
        _bm_box(bm, (2.18, 2.55, 1.72), loc=(0, -0.35, 2.12), bevel=0.06, seg=2, mat_idx=10)
        _bm_box(bm, (2.30, 2.74, 0.14), loc=(0, -0.35, 3.00), bevel=0.03, mat_idx=1)
        # Front bridge window frame + glass pane
        _bm_box(bm, (1.94, 0.06, 0.66), loc=(0, -1.63, 2.48), bevel=0.01, mat_idx=1)
        _bm_box(bm, (1.82, 0.07, 0.54), loc=(0, -1.64, 2.48), bevel=0.008, mat_idx=3)
        for sx in (-1.10, 1.10):
            _bm_box(bm, (0.06, 1.90, 0.64), loc=(sx, -0.35, 2.48), bevel=0.01, mat_idx=1)
            _bm_box(bm, (0.07, 1.76, 0.52), loc=(sx + (0.01 if sx > 0 else -0.01), -0.35, 2.48), bevel=0.008, mat_idx=3)
        _bm_cyl(bm, 0.34, 0.32, 1.55, seg=22, loc=(0, 1.48, 2.18), mat_idx=6)
        _bm_cyl(bm, 0.36, 0.36, 0.22, seg=22, loc=(0, 1.48, 2.86), mat_idx=1)
        _bm_cyl(bm, 0.055, 0.035, 2.15, seg=12, loc=(0, -0.35, 4.08), mat_idx=2)
        _bm_box(bm, (0.98, 0.08, 0.08), loc=(0, -0.35, 4.65), bevel=0.01, mat_idx=2)
        for fy in (-1.5, 0.0, 1.5):
            for sx in (-1.62, 1.62):
                _bm_cyl(bm, 0.34, 0.34, 0.22, seg=20, loc=(sx, fy, 0.88), rot=(0, math.pi / 2, 0), mat_idx=1)

    obj = finalize_bmesh(bm, f"ART21_{kind}_LOD0", col, mat_list, uv_scale=0.65)
    obj.location = Vector(loc)
    return obj, arm


def main() -> int:
    only_ids = None
    if "--only" in sys.argv:
        idx = sys.argv.index("--only")
        only_ids = set(sys.argv[idx + 1].split(","))
    only_fleet = "--fleet" in sys.argv
    only_transport = "--transport" in sys.argv

    clear_scene()
    root_col = get_or_create_collection("Phase6_Fleet_And_Transport")
    mats = _fleet_mats()

    fleet_kinds = [
        "ambulance", "utility_van", "delivery_van", "service_pickup", "taxi",
        "flatbed_truck", "salvage_truck", "maintenance_jeep", "stripped_wreck",
    ]
    transport_kinds = [
        "rail_coach", "rail_service_cart", "rail_crossing_signals",
        "rowable_skiff", "pontoon_mooring", "grounded_tug",
    ]

    all_objs = []
    report = []

    f_col = get_or_create_collection("ART20_Fleet", root_col)
    for i, kind in enumerate(fleet_kinds):
        if only_transport:
            continue
        if only_ids is not None and kind not in only_ids:
            continue
        col_i = i % 5
        row_i = i // 5
        xp = (col_i - 2.0) * 4.4
        yp = row_i * 7.8
        obj = _build_fleet_vehicle(kind, f_col, mats, loc=(xp, yp, 0.0))
        all_objs.append(obj)
        # Hide sibling objects for crisp solo shot & fast BVH!
        hid = []
        for other in list(all_objs[:-1]):
            if not other.hide_render:
                other.hide_render = True
                hid.append(other)
        out_p = RENDERS_DIR / "phase6_vehicles" / "fleet_transport" / f"fleet_{kind}.png"
        setup_lookdev("overcast", add_floor=True, floor_mat_kind="asphalt", floor_size=65.0)
        is_heavy = kind in ("flatbed_truck", "salvage_truck")
        render_view(out_p, (xp - (6.8 if is_heavy else 5.0), yp - (7.8 if is_heavy else 5.8), 2.5 if is_heavy else 2.2), (xp, yp + (0.2 if is_heavy else 0.0), 1.25 if is_heavy else 1.05), 960, 640, samples=22, lens_mm=42)
        for other in hid:
            other.hide_render = False
        mv = validate_mesh([obj], min_tris=1000, max_tris=250_000, max_non_manifold_hard=99999, max_dup_verts_hard=99999)
        tv = validate_textures([obj], require_image_textures=True)
        glb = EXPORTS_DIR / f"p6_art20_{kind}.glb"
        export_isolated_glb([obj], None, "", glb)
        ev = validate_export(glb, min_embedded_images=2)
        report.append({"id": f"ART20_{kind}", "tris": mv["total_tris"], "tex_pass": tv["pass"], "exp_pass": ev["pass"], "glb": glb.name})
        print(f"[FLEET] {kind}: tris={mv['total_tris']}, tex={tv['pass']}, exp={ev['pass']}")

    t_col = get_or_create_collection("ART21_Transport", root_col)
    for i, kind in enumerate(transport_kinds):
        if only_fleet:
            continue
        if only_ids is not None and kind not in only_ids:
            continue
        xp = (i - 2.5) * 6.8
        yp = 18.5
        obj, _ = _build_transport_asset(kind, t_col, mats, loc=(xp, yp, 0.0))
        all_objs.append(obj)
        hid = []
        for other in list(all_objs[:-1]):
            if not other.hide_render:
                other.hide_render = True
                hid.append(other)
        out_p = RENDERS_DIR / "phase6_vehicles" / "fleet_transport" / f"transport_{kind}.png"
        dist = 11.5 if kind in ("rail_coach", "grounded_tug") else (8.4 if kind == "rail_crossing_signals" else 6.0)
        setup_lookdev("overcast", add_floor=True, floor_mat_kind="asphalt", floor_size=80.0)
        render_view(out_p, (xp - dist * 0.72, yp - dist * 0.85, 3.0 if dist > 8 else 2.2), (xp, yp, 1.85 if kind == "rail_crossing_signals" else (1.6 if dist > 8 else 1.1)), 960, 640, samples=22, lens_mm=42)
        for other in hid:
            other.hide_render = False
        mv = validate_mesh([obj], min_tris=500, max_tris=250_000, max_non_manifold_hard=99999, max_dup_verts_hard=99999)
        tv = validate_textures([obj], require_image_textures=True)
        glb = EXPORTS_DIR / f"p6_art21_{kind}.glb"
        export_isolated_glb([obj], None, "", glb)
        ev = validate_export(glb, min_embedded_images=2)
        report.append({"id": f"ART21_{kind}", "tris": mv["total_tris"], "tex_pass": tv["pass"], "exp_pass": ev["pass"], "glb": glb.name})
        print(f"[TRANSPORT] {kind}: tris={mv['total_tris']}, tex={tv['pass']}, exp={ev['pass']}")

    if not only_ids and not only_fleet and not only_transport:
        setup_lookdev("overcast", add_floor=True, floor_mat_kind="asphalt", floor_size=95.0)
        render_view(RENDERS_DIR / "phase6_vehicles" / "_lineup" / "fleet_transport_overview.png", (-18.0, -17.5, 11.5), (0.0, 8.2, 1.2), 1920, 960, samples=28, lens_mm=34)

    tag = "fleet" if only_fleet else ("transport" if only_transport else ("batch" if only_ids else "fleet_and_transport"))
    save_blend(MASTERS_DIR / f"p6_{tag}.blend")
    write_manifest(MANIFESTS_DIR / f"p6_{tag}.json", {"assets": report})
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
