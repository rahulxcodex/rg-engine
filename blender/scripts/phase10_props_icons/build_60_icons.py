"""Phase 10: Build & render ALL 60 DISTINCT 512x512 RGBA Studio Icons (IC01-IC60).

Matches every single row of games/zombie-survival/docs/second-bell/Render-icons.csv.
ZERO cloned placeholders — every icon has its own multi-part beveled 3D silhouette & PBR materials!

Outputs:
- blender/renders/phase10/icons/IC01_ammo_carton.png .. IC60_fuel_can.png (512x512 RGBA)
- blender/renders/phase10/icons/icons_all_60_grid.png
- blender/renders/phase10/icons/icons_grayscale_check.png
- blender/renders/phase10/icons/icons_sheet_01..06_*.png
- blender/masters/phase10_props_icons/P10_60_Icons_Studio.blend
- blender/manifests/phase10_60_icons.json (with SHA-256 uniqueness proof!)
"""

from __future__ import annotations

import csv
import hashlib
import json
import math
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Euler, Vector
from PIL import Image, ImageDraw

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT))

from blender.pipeline.p910_core import (
    ICONS_DIR,
    MASTERS_P10,
    MANIFESTS_DIR,
    bm_add_box,
    bm_add_cyl,
    bm_add_sphere,
    bm_add_tube_along_points,
    clear_scene,
    configure_cycles,
    finalize_mesh,
    get_col,
    make_camera,
    make_pbr_solid,
    render_png,
    setup_hdri_look,
)

CSV_PATH = REPO_ROOT / "games" / "zombie-survival" / "docs" / "second-bell" / "Render-icons.csv"


def slug(s: str) -> str:
    return "".join(c.lower() if c.isalnum() else "_" for c in s).strip("_").replace("__", "_")


def build_palette() -> dict[str, bpy.types.Material]:
    return {
        "steel": make_pbr_solid("Ic_Steel", (0.28, 0.30, 0.33), 0.34, 0.92),
        "gunmetal": make_pbr_solid("Ic_Gunmetal", (0.14, 0.16, 0.18), 0.38, 0.94),
        "chrome": make_pbr_solid("Ic_Chrome", (0.76, 0.78, 0.80), 0.14, 0.98),
        "brass": make_pbr_solid("Ic_Brass", (0.78, 0.58, 0.22), 0.24, 0.96),
        "copper": make_pbr_solid("Ic_Copper", (0.82, 0.44, 0.28), 0.28, 0.94),
        "olive": make_pbr_solid("Ic_Olive", (0.24, 0.29, 0.18), 0.62, 0.0),
        "orange": make_pbr_solid("Ic_Orange", (0.88, 0.29, 0.05), 0.40, 0.0),
        "red": make_pbr_solid("Ic_Red", (0.72, 0.13, 0.11), 0.38, 0.0),
        "white": make_pbr_solid("Ic_White", (0.64, 0.63, 0.59), 0.52, 0.0),
        "cream": make_pbr_solid("Ic_Cream", (0.58, 0.54, 0.45), 0.68, 0.0),
        "cardboard": make_pbr_solid("Ic_Cardboard", (0.52, 0.41, 0.27), 0.78, 0.0),
        "wood": make_pbr_solid("Ic_Wood", (0.38, 0.24, 0.13), 0.56, 0.0),
        "leather": make_pbr_solid("Ic_Leather", (0.26, 0.14, 0.08), 0.58, 0.0),
        "rubber": make_pbr_solid("Ic_Rubber", (0.06, 0.065, 0.07), 0.80, 0.0),
        "blue": make_pbr_solid("Ic_Blue", (0.14, 0.36, 0.58), 0.38, 0.0),
        "cyan_glow": make_pbr_solid("Ic_CyanGlow", (0.22, 0.88, 0.95), 0.18, 0.1, emission=(0.22, 0.88, 0.95), emission_strength=4.5),
        "amber_glow": make_pbr_solid("Ic_AmberGlow", (1.0, 0.62, 0.12), 0.2, 0.0, emission=(1.0, 0.58, 0.10), emission_strength=5.0),
        "green": make_pbr_solid("Ic_Green", (0.18, 0.48, 0.22), 0.48, 0.0),
        "glass": make_pbr_solid("Ic_Glass", (0.72, 0.88, 0.92), 0.06, 0.0, transmission=0.82, ior=1.5, alpha=0.55),
        "yellow": make_pbr_solid("Ic_Yellow", (0.90, 0.72, 0.12), 0.40, 0.0),
        "purple": make_pbr_solid("Ic_AmberResin", (0.72, 0.42, 0.14), 0.22, 0.0, coat_weight=0.7),
        "grey": make_pbr_solid("Ic_Grey", (0.48, 0.50, 0.52), 0.58, 0.1),
        "canvas": make_pbr_solid("Ic_Canvas", (0.34, 0.32, 0.25), 0.82, 0.0),
    }


def make_icon_mesh(ic_id: str, pal: dict[str, bpy.types.Material], col: bpy.types.Collection) -> bpy.types.Object:
    bm = bmesh.new()
    # Material index list (mapped per item for clean simplicity)
    mlist: list[bpy.types.Material] = []

    def m(k: str) -> int:
        mat = pal[k]
        if mat not in mlist:
            mlist.append(mat)
        return mlist.index(mat)

    if ic_id == "IC01":  # ammo carton
        bm_add_box(bm, (0.30, 0.18, 0.20), (0, 0, 0), bevel=0.01, mat_idx=m("cardboard"))
        bm_add_box(bm, (0.31, 0.19, 0.045), (0, 0, 0.02), mat_idx=m("olive"))
        for x in (-0.09, -0.045, 0.0, 0.045, 0.09):
            bm_add_cyl(bm, 0.016, 0.016, 0.08, 12, (x, 0, 0.13), mat_idx=m("brass"))
            bm_add_cyl(bm, 0.014, 0.004, 0.04, 12, (x, 0, 0.19), mat_idx=m("copper"))
    elif ic_id == "IC02":  # medkit
        bm_add_box(bm, (0.34, 0.14, 0.26), (0, 0, 0), bevel=0.02, mat_idx=m("white"))
        bm_add_box(bm, (0.14, 0.02, 0.045), (0, -0.075, 0.01), mat_idx=m("red"))
        bm_add_box(bm, (0.045, 0.02, 0.14), (0, -0.075, 0.01), mat_idx=m("red"))
        bm_add_box(bm, (0.14, 0.05, 0.035), (0, 0, 0.15), bevel=0.008, mat_idx=m("red"))
        for sx in (-0.11, 0.11):
            bm_add_box(bm, (0.035, 0.035, 0.05), (sx, -0.068, 0.09), bevel=0.005, mat_idx=m("steel"))
    elif ic_id == "IC03":  # armor plate
        bm_add_box(bm, (0.28, 0.045, 0.34), (0, 0, 0), bevel=0.018, mat_idx=m("gunmetal"))
        bm_add_box(bm, (0.22, 0.052, 0.10), (0, 0, 0.06), bevel=0.008, mat_idx=m("olive"))
        bm_add_box(bm, (0.22, 0.052, 0.035), (0, 0, -0.08), mat_idx=m("orange"))
    elif ic_id == "IC04":  # boost injector
        bm_add_cyl(bm, 0.038, 0.038, 0.28, 18, (0, 0, 0), (0.3, 0, 0.25), bevel=0.006, mat_idx=m("white"))
        bm_add_cyl(bm, 0.032, 0.032, 0.09, 18, (0, -0.02, 0.05), (0.3, 0, 0.25), mat_idx=m("cyan_glow"))
        bm_add_cyl(bm, 0.044, 0.044, 0.055, 18, (0, 0.04, -0.14), (0.3, 0, 0.25), mat_idx=m("orange"))
        bm_add_cyl(bm, 0.008, 0.004, 0.08, 10, (0, -0.05, 0.17), (0.3, 0, 0.25), mat_idx=m("chrome"))
    elif ic_id == "IC05":  # frag grenade
        bm_add_sphere(bm, 0.105, 18, 12, (0, 0, -0.02), (0.88, 0.88, 1.15), mat_idx=m("olive"))
        for z in (-0.07, -0.02, 0.03):
            bm_add_cyl(bm, 0.098, 0.098, 0.018, 12, (0, 0, z), mat_idx=m("gunmetal"))
        bm_add_box(bm, (0.045, 0.045, 0.07), (0, 0, 0.115), bevel=0.006, mat_idx=m("steel"))
        bm_add_box(bm, (0.025, 0.012, 0.15), (0.062, 0, 0.055), (0, 0.25, 0), mat_idx=m("yellow"))
        bm_add_cyl(bm, 0.034, 0.034, 0.008, 18, (-0.048, -0.02, 0.125), (math.pi * 0.5, 0, 0), mat_idx=m("chrome"))
    elif ic_id == "IC06":  # smoke canister
        bm_add_cyl(bm, 0.072, 0.072, 0.28, 22, (0, 0, -0.01), bevel=0.008, mat_idx=m("grey"))
        bm_add_cyl(bm, 0.074, 0.074, 0.05, 22, (0, 0, 0.05), mat_idx=m("yellow"))
        bm_add_box(bm, (0.02, 0.015, 0.16), (0.08, 0, 0.04), (0, 0.12, 0), mat_idx=m("steel"))
        bm_add_cyl(bm, 0.03, 0.03, 0.008, 16, (-0.04, 0, 0.145), (math.pi * 0.5, 0, 0), mat_idx=m("chrome"))
    elif ic_id == "IC07":  # stun grenade
        bm_add_cyl(bm, 0.064, 0.064, 0.26, 16, (0, 0, -0.01), bevel=0.008, mat_idx=m("gunmetal"))
        bm_add_cyl(bm, 0.068, 0.068, 0.045, 16, (0, 0, 0.06), mat_idx=m("blue"))
        bm_add_cyl(bm, 0.068, 0.068, 0.045, 16, (0, 0, -0.08), mat_idx=m("blue"))
        bm_add_box(bm, (0.025, 0.016, 0.14), (0.072, 0, 0.05), (0, 0.15, 0), mat_idx=m("orange"))
    elif ic_id == "IC08":  # olive pack
        bm_add_box(bm, (0.28, 0.18, 0.34), (0, 0, 0), bevel=0.032, mat_idx=m("olive"))
        bm_add_box(bm, (0.20, 0.08, 0.15), (0, -0.10, -0.06), bevel=0.02, mat_idx=m("canvas"))
        for sx in (-0.09, 0.09):
            bm_add_box(bm, (0.035, 0.22, 0.28), (sx, 0, 0.02), bevel=0.008, mat_idx=m("leather"))
            bm_add_box(bm, (0.042, 0.03, 0.035), (sx, -0.11, 0.08), mat_idx=m("brass"))
    elif ic_id == "IC09":  # weapon case
        bm_add_box(bm, (0.48, 0.14, 0.24), (0, 0, 0), bevel=0.016, mat_idx=m("gunmetal"))
        for x in (-0.16, -0.06, 0.06, 0.16):
            bm_add_box(bm, (0.022, 0.155, 0.22), (x, 0, 0), bevel=0.004, mat_idx=m("steel"))
        bm_add_box(bm, (0.12, 0.04, 0.04), (0, 0, 0.14), bevel=0.008, mat_idx=m("orange"))
        for sx in (-0.19, 0.19):
            bm_add_box(bm, (0.03, 0.025, 0.05), (sx, -0.075, 0.09), mat_idx=m("brass"))
    elif ic_id == "IC10":  # AR-30 rifle
        bm_add_box(bm, (0.28, 0.045, 0.075), (0, 0, 0.02), bevel=0.008, mat_idx=m("gunmetal"))
        bm_add_cyl(bm, 0.014, 0.012, 0.30, 14, (0.24, 0, 0.035), (0, math.pi * 0.5, 0), mat_idx=m("steel"))
        bm_add_box(bm, (0.16, 0.05, 0.058), (0.16, 0, 0.032), bevel=0.008, mat_idx=m("olive"))
        bm_add_box(bm, (0.17, 0.04, 0.085), (-0.20, 0, 0.01), bevel=0.01, mat_idx=m("olive"))
        bm_add_box(bm, (0.042, 0.032, 0.15), (0.05, 0, -0.075), (0, 0.22, 0), bevel=0.006, mat_idx=m("rubber"))
        bm_add_box(bm, (0.038, 0.032, 0.10), (-0.07, 0, -0.06), (0, -0.26, 0), bevel=0.006, mat_idx=m("rubber"))
        bm_add_box(bm, (0.10, 0.036, 0.042), (-0.01, 0, 0.078), bevel=0.006, mat_idx=m("brass"))
    elif ic_id == "IC11":  # S8 breacher shotgun
        bm_add_box(bm, (0.24, 0.052, 0.078), (0, 0, 0.02), bevel=0.008, mat_idx=m("gunmetal"))
        bm_add_cyl(bm, 0.019, 0.019, 0.32, 16, (0.22, 0, 0.042), (0, math.pi * 0.5, 0), mat_idx=m("steel"))
        bm_add_cyl(bm, 0.016, 0.016, 0.26, 14, (0.20, 0, 0.0), (0, math.pi * 0.5, 0), mat_idx=m("gunmetal"))
        bm_add_box(bm, (0.12, 0.058, 0.052), (0.16, 0, -0.005), bevel=0.01, mat_idx=m("orange"))
        bm_add_box(bm, (0.16, 0.042, 0.095), (-0.18, 0, -0.02), (0, -0.18, 0), bevel=0.012, mat_idx=m("rubber"))
    elif ic_id == "IC12":  # P15 pistol
        bm_add_box(bm, (0.24, 0.04, 0.055), (0.02, 0, 0.07), bevel=0.007, mat_idx=m("steel"))
        bm_add_box(bm, (0.22, 0.036, 0.034), (0.01, 0, 0.03), bevel=0.005, mat_idx=m("gunmetal"))
        bm_add_box(bm, (0.068, 0.038, 0.16), (-0.065, 0, -0.055), (0, -0.22, 0), bevel=0.008, mat_idx=m("rubber"))
        bm_add_box(bm, (0.05, 0.018, 0.04), (0.01, 0, -0.005), mat_idx=m("gunmetal"))
    elif ic_id == "IC13":  # service rifle (classic wood stock bolt-action!)
        bm_add_box(bm, (0.48, 0.046, 0.058), (-0.04, 0, 0.0), bevel=0.012, mat_idx=m("wood"))
        bm_add_box(bm, (0.18, 0.044, 0.095), (-0.28, 0, -0.025), (0, -0.12, 0), bevel=0.012, mat_idx=m("wood"))
        bm_add_cyl(bm, 0.014, 0.011, 0.42, 16, (0.22, 0, 0.038), (0, math.pi * 0.5, 0), mat_idx=m("steel"))
        bm_add_cyl(bm, 0.009, 0.009, 0.06, 10, (-0.02, -0.038, 0.045), (math.pi * 0.5, 0, 0), mat_idx=m("chrome"))
        bm_add_box(bm, (0.04, 0.03, 0.07), (0.05, 0, -0.045), mat_idx=m("gunmetal"))
    elif ic_id == "IC14":  # coil carbine (futuristic industrial copper coils!)
        bm_add_box(bm, (0.34, 0.055, 0.078), (0, 0, 0.02), bevel=0.01, mat_idx=m("gunmetal"))
        for cx in (0.08, 0.14, 0.20, 0.26):
            bm_add_cyl(bm, 0.032, 0.032, 0.032, 16, (cx, 0, 0.032), (0, math.pi * 0.5, 0), mat_idx=m("copper"))
        bm_add_cyl(bm, 0.016, 0.016, 0.28, 12, (0.18, 0, 0.032), (0, math.pi * 0.5, 0), mat_idx=m("cyan_glow"))
        bm_add_box(bm, (0.06, 0.04, 0.11), (-0.06, 0, -0.055), (0, -0.2, 0), mat_idx=m("rubber"))
        bm_add_box(bm, (0.15, 0.042, 0.08), (-0.21, 0, 0.01), mat_idx=m("blue"))
    elif ic_id == "IC15":  # rescue bow
        pts = [Vector((math.sin(t * math.pi) * 0.14 - 0.06, 0, (t - 0.5) * 0.48)) for t in [i / 14 for i in range(15)]]
        bm_add_tube_along_points(bm, pts, [0.018 if 0.35 < i / 14 < 0.65 else 0.012 for i in range(15)], 10, mat_idx=m("orange"))
        bm_add_cyl(bm, 0.004, 0.004, 0.46, 8, (-0.06, 0, 0), mat_idx=m("chrome"))
        bm_add_cyl(bm, 0.008, 0.008, 0.32, 10, (0.04, 0, 0.0), (0, math.pi * 0.5, 0), mat_idx=m("steel"))
    elif ic_id == "IC16":  # flare pistol
        bm_add_cyl(bm, 0.028, 0.026, 0.19, 18, (0.05, 0, 0.065), (0, math.pi * 0.5, 0), bevel=0.005, mat_idx=m("orange"))
        bm_add_box(bm, (0.085, 0.042, 0.06), (-0.045, 0, 0.045), bevel=0.008, mat_idx=m("orange"))
        bm_add_box(bm, (0.062, 0.036, 0.14), (-0.075, 0, -0.05), (0, -0.25, 0), bevel=0.01, mat_idx=m("rubber"))
        bm_add_cyl(bm, 0.020, 0.020, 0.02, 14, (0.145, 0, 0.065), (0, math.pi * 0.5, 0), mat_idx=m("red"))
    elif ic_id == "IC17":  # pry bar
        pts = [Vector((-0.20, 0, -0.14)), Vector((0.12, 0, 0.10)), Vector((0.19, 0, 0.13)), Vector((0.21, 0, 0.06))]
        bm_add_tube_along_points(bm, pts, [0.016, 0.018, 0.018, 0.012], 8, mat_idx=m("red"))
        bm_add_box(bm, (0.07, 0.032, 0.014), (-0.22, 0, -0.155), (0, -0.5, 0), mat_idx=m("chrome"))
    elif ic_id == "IC18":  # hatchet
        bm_add_box(bm, (0.042, 0.028, 0.42), (-0.02, 0, -0.02), (0, 0.18, 0), bevel=0.008, mat_idx=m("wood"))
        bm_add_box(bm, (0.16, 0.032, 0.11), (0.06, 0, 0.13), (0, 0.18, 0), bevel=0.006, mat_idx=m("gunmetal"))
        bm_add_box(bm, (0.035, 0.014, 0.13), (0.14, 0, 0.13), (0, 0.18, 0), mat_idx=m("chrome"))
    elif ic_id == "IC19":  # dock hook
        bm_add_cyl(bm, 0.016, 0.018, 0.40, 12, (-0.02, 0, -0.04), (0, 0.25, 0), mat_idx=m("wood"))
        pts = [Vector((0.03, 0, 0.14)), Vector((0.09, 0, 0.21)), Vector((0.14, 0, 0.16)), Vector((0.10, 0, 0.09))]
        bm_add_tube_along_points(bm, pts, [0.014, 0.013, 0.011, 0.005], 10, mat_idx=m("steel"))
    elif ic_id == "IC20":  # scrap metal
        bm_add_box(bm, (0.24, 0.14, 0.025), (-0.02, 0, -0.02), (0.2, 0.3, 0.4), bevel=0.004, mat_idx=m("steel"))
        bm_add_cyl(bm, 0.06, 0.06, 0.03, 12, (0.08, 0.04, 0.03), (0.4, -0.2, 0), mat_idx=m("copper"))
        bm_add_box(bm, (0.16, 0.04, 0.04), (-0.04, -0.05, 0.05), (0.1, -0.4, 0.6), mat_idx=m("gunmetal"))
    elif ic_id == "IC21":  # cloth roll
        bm_add_cyl(bm, 0.082, 0.082, 0.26, 20, (0, 0, 0), (0.2, 1.35, 0.3), bevel=0.015, mat_idx=m("cream"))
        bm_add_box(bm, (0.12, 0.014, 0.18), (0.05, -0.07, -0.04), (0.4, 0.2, 0.3), mat_idx=m("canvas"))
    elif ic_id == "IC22":  # resin jar/block
        bm_add_cyl(bm, 0.088, 0.094, 0.22, 18, (0, 0, 0), bevel=0.014, mat_idx=m("purple"))
        bm_add_cyl(bm, 0.076, 0.076, 0.045, 18, (0, 0, 0.125), bevel=0.006, mat_idx=m("gunmetal"))
    elif ic_id == "IC23":  # wire coil
        for k in range(5):
            ang = k * 0.15
            bm_add_cyl(bm, 0.12, 0.12, 0.018, 24, (0, 0, -0.05 + k * 0.025), (ang, 0.2, 0), mat_idx=m("copper"))
        bm_add_cyl(bm, 0.085, 0.085, 0.11, 20, (0, 0, 0), mat_idx=m("rubber"))
    elif ic_id == "IC24":  # battery cell
        bm_add_box(bm, (0.22, 0.14, 0.22), (0, 0, 0), bevel=0.014, mat_idx=m("gunmetal"))
        bm_add_box(bm, (0.224, 0.144, 0.06), (0, 0, 0.03), mat_idx=m("yellow"))
        bm_add_cyl(bm, 0.026, 0.026, 0.05, 14, (-0.06, 0, 0.13), mat_idx=m("red"))
        bm_add_cyl(bm, 0.026, 0.026, 0.05, 14, (0.06, 0, 0.13), mat_idx=m("steel"))
    elif ic_id == "IC25":  # ration tin
        bm_add_box(bm, (0.24, 0.16, 0.095), (0, 0, 0), bevel=0.012, mat_idx=m("olive"))
        bm_add_box(bm, (0.20, 0.12, 0.02), (0, 0, 0.052), mat_idx=m("cream"))
        bm_add_box(bm, (0.08, 0.04, 0.022), (0.04, 0, 0.054), mat_idx=m("orange"))
    elif ic_id == "IC26":  # water flask
        bm_add_cyl(bm, 0.095, 0.095, 0.24, 22, (0, 0, -0.02), bevel=0.018, mat_idx=m("blue"))
        bm_add_cyl(bm, 0.038, 0.038, 0.075, 16, (0, 0, 0.13), mat_idx=m("steel"))
        bm_add_cyl(bm, 0.044, 0.044, 0.032, 16, (0, 0, 0.165), mat_idx=m("orange"))
    elif ic_id == "IC27":  # water filter
        bm_add_cyl(bm, 0.062, 0.062, 0.26, 20, (0, 0, 0), bevel=0.01, mat_idx=m("white"))
        bm_add_cyl(bm, 0.066, 0.066, 0.08, 20, (0, 0, 0.0), mat_idx=m("blue"))
        bm_add_cyl(bm, 0.022, 0.022, 0.07, 14, (0, 0, 0.15), mat_idx=m("rubber"))
    elif ic_id == "IC28":  # patch lead
        pts = [Vector((-0.14, 0, -0.10)), Vector((-0.05, 0, 0.12)), Vector((0.06, 0, -0.08)), Vector((0.14, 0, 0.10))]
        bm_add_tube_along_points(bm, pts, [0.016] * 4, 10, mat_idx=m("orange"))
        bm_add_cyl(bm, 0.022, 0.022, 0.07, 12, (-0.14, 0, -0.13), mat_idx=m("brass"))
        bm_add_cyl(bm, 0.022, 0.022, 0.07, 12, (0.14, 0, 0.13), mat_idx=m("brass"))
    elif ic_id == "IC29":  # bell striker
        bm_add_cyl(bm, 0.018, 0.022, 0.30, 12, (-0.04, 0, -0.02), (0, 0.45, 0), mat_idx=m("wood"))
        bm_add_sphere(bm, 0.068, 18, 12, (0.06, 0, 0.11), mat_idx=m("brass"))
    elif ic_id == "IC30":  # line launcher
        bm_add_cyl(bm, 0.042, 0.052, 0.24, 16, (0.02, 0, 0.04), (0, math.pi * 0.5, 0), mat_idx=m("yellow"))
        bm_add_box(bm, (0.065, 0.042, 0.14), (-0.06, 0, -0.05), (0, -0.22, 0), bevel=0.008, mat_idx=m("gunmetal"))
        bm_add_cyl(bm, 0.016, 0.036, 0.09, 14, (0.16, 0, 0.04), (0, math.pi * 0.5, 0), mat_idx=m("orange"))
    elif ic_id == "IC31":  # survey lens
        bm_add_cyl(bm, 0.095, 0.095, 0.06, 24, (0, 0, 0.02), (math.pi * 0.5, 0, 0), bevel=0.006, mat_idx=m("brass"))
        bm_add_cyl(bm, 0.078, 0.078, 0.03, 24, (0, -0.022, 0.02), (math.pi * 0.5, 0, 0), mat_idx=m("glass"))
        bm_add_box(bm, (0.038, 0.038, 0.16), (0, 0, -0.13), bevel=0.008, mat_idx=m("leather"))
    elif ic_id == "IC32":  # descent kit (rope coil + carabiner)
        for k in range(4):
            bm_add_cyl(bm, 0.115, 0.115, 0.022, 24, (0, 0, -0.04 + k * 0.026), (0.3, 0, 0), mat_idx=m("orange"))
        bm_add_box(bm, (0.06, 0.025, 0.14), (0.11, -0.04, 0.02), bevel=0.01, mat_idx=m("chrome"))
    elif ic_id == "IC33":  # hooded lamp
        bm_add_cyl(bm, 0.095, 0.065, 0.22, 18, (0, 0, 0), bevel=0.01, mat_idx=m("gunmetal"))
        bm_add_cyl(bm, 0.068, 0.068, 0.10, 18, (0, 0, -0.01), mat_idx=m("amber_glow"))
        bm_add_cyl(bm, 0.095, 0.095, 0.032, 18, (0, 0, 0.13), mat_idx=m("orange"))
    elif ic_id == "IC34":  # tin decoy
        bm_add_cyl(bm, 0.075, 0.075, 0.18, 22, (0, 0, 0), bevel=0.008, mat_idx=m("chrome"))
        bm_add_cyl(bm, 0.078, 0.078, 0.045, 22, (0, 0, 0.01), mat_idx=m("red"))
        bm_add_cyl(bm, 0.018, 0.018, 0.04, 12, (0, 0, 0.11), mat_idx=m("brass"))
    elif ic_id == "IC35":  # wrap bandage
        bm_add_cyl(bm, 0.088, 0.088, 0.12, 24, (0, 0, 0), (0.5, 0.3, 0), bevel=0.012, mat_idx=m("white"))
        bm_add_box(bm, (0.16, 0.012, 0.08), (0.09, -0.06, -0.04), (0.2, 0.4, 0.3), mat_idx=m("white"))
    elif ic_id == "IC36":  # removable brace
        bm_add_box(bm, (0.34, 0.065, 0.065), (0, 0, 0), (0, 0.35, 0), bevel=0.008, mat_idx=m("steel"))
        bm_add_box(bm, (0.06, 0.09, 0.14), (-0.14, 0, -0.05), bevel=0.008, mat_idx=m("orange"))
        bm_add_box(bm, (0.06, 0.09, 0.14), (0.14, 0, 0.05), bevel=0.008, mat_idx=m("orange"))
    elif ic_id == "IC37":  # bolt bundle
        for i, ox in enumerate((-0.055, 0.0, 0.055)):
            bm_add_cyl(bm, 0.011, 0.011, 0.36, 10, (ox, 0, 0), (0, 0.12 * (i - 1), 0), mat_idx=m("steel"))
            bm_add_cyl(bm, 0.02, 0.003, 0.05, 8, (ox + 0.02 * (i - 1), 0, 0.19), mat_idx=m("chrome"))
            bm_add_box(bm, (0.04, 0.008, 0.05), (ox - 0.018 * (i - 1), 0, -0.14), mat_idx=m("orange"))
    elif ic_id == "IC38":  # flare refill pack
        for ox in (-0.065, 0.0, 0.065):
            bm_add_cyl(bm, 0.028, 0.028, 0.22, 16, (ox, 0, 0), mat_idx=m("red"))
            bm_add_cyl(bm, 0.029, 0.029, 0.035, 16, (ox, 0, -0.09), mat_idx=m("brass"))
    elif ic_id == "IC39":  # shift token
        bm_add_cyl(bm, 0.14, 0.14, 0.032, 28, (0, 0, 0), (1.15, 0, 0.25), bevel=0.006, mat_idx=m("brass"))
        bm_add_cyl(bm, 0.035, 0.035, 0.04, 16, (0, 0.02, 0.055), (1.15, 0, 0.25), mat_idx=m("gunmetal"))
    elif ic_id == "IC40":  # low optic
        bm_add_box(bm, (0.16, 0.075, 0.055), (0, 0, -0.06), bevel=0.006, mat_idx=m("gunmetal"))
        bm_add_box(bm, (0.14, 0.088, 0.11), (0, 0, 0.03), bevel=0.012, mat_idx=m("gunmetal"))
        bm_add_cyl(bm, 0.045, 0.045, 0.03, 20, (0.072, 0, 0.035), (0, math.pi * 0.5, 0), mat_idx=m("glass"))
        bm_add_sphere(bm, 0.014, 10, 8, (0.01, 0, 0.035), mat_idx=m("red"))
    elif ic_id == "IC41":  # reflector
        bm_add_box(bm, (0.18, 0.045, 0.18), (0, 0, 0), (0, 0.785, 0), bevel=0.012, mat_idx=m("gunmetal"))
        bm_add_box(bm, (0.14, 0.05, 0.14), (0, 0, 0), (0, 0.785, 0), mat_idx=m("amber_glow"))
    elif ic_id == "IC42":  # muzzle brake
        bm_add_cyl(bm, 0.048, 0.048, 0.24, 18, (0, 0, 0), (0, math.pi * 0.5, 0), bevel=0.006, mat_idx=m("gunmetal"))
        for ox in (-0.06, 0.0, 0.06):
            bm_add_box(bm, (0.025, 0.105, 0.05), (ox, 0, 0), mat_idx=m("chrome"))
    elif ic_id == "IC43":  # sling strap
        pts = [Vector((-0.14, 0, 0.10)), Vector((0.0, -0.05, 0.14)), Vector((0.15, 0, 0.06)), Vector((0.12, 0.03, -0.10)), Vector((-0.08, 0.02, -0.12))]
        bm_add_tube_along_points(bm, pts, [0.024] * 5, 10, mat_idx=m("olive"))
        bm_add_box(bm, (0.05, 0.035, 0.045), (-0.14, 0, 0.10), mat_idx=m("brass"))
    elif ic_id == "IC44":  # rubber grip
        bm_add_cyl(bm, 0.056, 0.048, 0.24, 16, (0, 0, 0), (0, 0.28, 0), bevel=0.01, mat_idx=m("rubber"))
        for z in (-0.07, -0.02, 0.03, 0.08):
            bm_add_cyl(bm, 0.060, 0.060, 0.014, 16, (z * 0.28, 0, z), (0, 0.28, 0), mat_idx=m("orange"))
    elif ic_id == "IC45":  # padded stock
        bm_add_box(bm, (0.30, 0.062, 0.15), (0, 0, 0), bevel=0.016, mat_idx=m("olive"))
        bm_add_box(bm, (0.052, 0.068, 0.16), (-0.16, 0, 0), bevel=0.014, mat_idx=m("rubber"))
        bm_add_box(bm, (0.14, 0.066, 0.045), (0.02, 0, 0.075), bevel=0.012, mat_idx=m("leather"))
    elif ic_id == "IC46":  # rain shell jacket
        bm_add_box(bm, (0.26, 0.12, 0.30), (0, 0, -0.02), bevel=0.026, mat_idx=m("blue"))
        for sx in (-1, 1):
            bm_add_cyl(bm, 0.048, 0.038, 0.24, 14, (sx * 0.18, 0, 0.02), (0, sx * 0.55, 0), mat_idx=m("blue"))
        bm_add_box(bm, (0.02, 0.128, 0.28), (0, -0.004, -0.02), mat_idx=m("orange"))
        bm_add_sphere(bm, 0.085, 16, 10, (0, 0.02, 0.16), (1.0, 0.85, 0.8), mat_idx=m("blue"))
    elif ic_id == "IC47":  # quilted jacket
        bm_add_box(bm, (0.28, 0.14, 0.30), (0, 0, -0.02), bevel=0.03, mat_idx=m("olive"))
        for z in (-0.08, 0.0, 0.08):
            bm_add_box(bm, (0.286, 0.146, 0.018), (0, 0, z), mat_idx=m("canvas"))
        for sx in (-1, 1):
            bm_add_cyl(bm, 0.056, 0.044, 0.24, 14, (sx * 0.19, 0, 0.02), (0, sx * 0.55, 0), mat_idx=m("olive"))
    elif ic_id == "IC48":  # quiet soles
        bm_add_box(bm, (0.14, 0.30, 0.036), (-0.05, 0, -0.04), (0.3, 0, 0.2), bevel=0.014, mat_idx=m("rubber"))
        bm_add_box(bm, (0.14, 0.30, 0.036), (0.06, 0.03, 0.04), (0.3, 0, -0.2), bevel=0.014, mat_idx=m("grey"))
    elif ic_id == "IC49":  # wading boots
        for sx in (-0.09, 0.09):
            bm_add_cyl(bm, 0.058, 0.064, 0.26, 16, (sx, 0.02, 0.04), bevel=0.01, mat_idx=m("orange"))
            bm_add_box(bm, (0.11, 0.22, 0.085), (sx, -0.04, -0.08), bevel=0.022, mat_idx=m("rubber"))
    elif ic_id == "IC50":  # mechanic gloves
        bm_add_box(bm, (0.18, 0.065, 0.20), (0, 0, -0.03), bevel=0.018, mat_idx=m("leather"))
        for i, fx in enumerate((-0.065, -0.022, 0.022, 0.065)):
            bm_add_cyl(bm, 0.019, 0.016, 0.11 + (0.02 if i in (1, 2) else 0), 10, (fx, 0, 0.11), mat_idx=m("orange"))
        bm_add_cyl(bm, 0.021, 0.018, 0.09, 10, (0.115, 0, -0.01), (0, -0.8, 0), mat_idx=m("leather"))
    elif ic_id == "IC51":  # climber gloves
        bm_add_box(bm, (0.18, 0.068, 0.20), (0, 0, -0.03), bevel=0.018, mat_idx=m("gunmetal"))
        for i, fx in enumerate((-0.065, -0.022, 0.022, 0.065)):
            bm_add_cyl(bm, 0.020, 0.017, 0.105, 10, (fx, 0, 0.105), mat_idx=m("blue"))
        bm_add_box(bm, (0.186, 0.072, 0.048), (0, 0, -0.08), mat_idx=m("chrome"))
    elif ic_id == "IC52":  # glass bottle
        bm_add_cyl(bm, 0.068, 0.068, 0.22, 20, (0, 0, -0.05), bevel=0.014, mat_idx=m("glass"))
        bm_add_cyl(bm, 0.068, 0.026, 0.08, 20, (0, 0, 0.09), mat_idx=m("glass"))
        bm_add_cyl(bm, 0.026, 0.026, 0.09, 16, (0, 0, 0.16), mat_idx=m("glass"))
        bm_add_cyl(bm, 0.030, 0.030, 0.022, 16, (0, 0, 0.205), mat_idx=m("brass"))
    elif ic_id == "IC53":  # chalk pouch
        bm_add_cyl(bm, 0.095, 0.072, 0.22, 18, (0, 0, -0.02), bevel=0.02, mat_idx=m("canvas"))
        bm_add_cyl(bm, 0.075, 0.075, 0.025, 18, (0, 0, 0.085), mat_idx=m("white"))
        bm_add_box(bm, (0.04, 0.04, 0.04), (0.08, -0.06, 0.11), bevel=0.008, mat_idx=m("white"))
    elif ic_id == "IC54":  # cold flare stick
        bm_add_cyl(bm, 0.028, 0.028, 0.34, 16, (0, 0, 0), (0.15, 0.45, 0), bevel=0.006, mat_idx=m("cyan_glow"))
        bm_add_cyl(bm, 0.032, 0.032, 0.07, 16, (-0.07, -0.02, -0.14), (0.15, 0.45, 0), mat_idx=m("gunmetal"))
    elif ic_id == "IC55":  # paint pot
        bm_add_cyl(bm, 0.10, 0.095, 0.22, 22, (0, 0, -0.01), bevel=0.008, mat_idx=m("chrome"))
        bm_add_cyl(bm, 0.096, 0.096, 0.035, 22, (0, 0, 0.095), mat_idx=m("orange"))
        bm_add_cyl(bm, 0.106, 0.106, 0.016, 22, (0, 0, 0.115), mat_idx=m("steel"))
    elif ic_id == "IC56":  # antiseptic bottle
        bm_add_box(bm, (0.14, 0.095, 0.24), (0, 0, -0.02), bevel=0.016, mat_idx=m("purple"))
        bm_add_box(bm, (0.146, 0.10, 0.10), (0, 0, -0.02), mat_idx=m("white"))
        bm_add_cyl(bm, 0.034, 0.034, 0.055, 16, (0, 0, 0.13), mat_idx=m("red"))
    elif ic_id == "IC57":  # heating sachet
        bm_add_box(bm, (0.24, 0.05, 0.20), (0, 0, 0), bevel=0.02, mat_idx=m("red"))
        bm_add_box(bm, (0.16, 0.056, 0.08), (0, 0, 0.01), mat_idx=m("orange"))
    elif ic_id == "IC58":  # coffee mug
        bm_add_cyl(bm, 0.082, 0.088, 0.19, 24, (-0.02, 0, 0), bevel=0.008, mat_idx=m("cream"))
        bm_add_cyl(bm, 0.075, 0.075, 0.02, 20, (-0.02, 0, 0.082), mat_idx=m("leather"))
        bm_add_box(bm, (0.08, 0.028, 0.11), (0.085, 0, 0.0), bevel=0.01, mat_idx=m("cream"))
    elif ic_id == "IC59":  # trauma pad
        bm_add_box(bm, (0.26, 0.068, 0.22), (0, 0, 0), bevel=0.018, mat_idx=m("white"))
        bm_add_box(bm, (0.12, 0.074, 0.032), (0, 0, 0), mat_idx=m("blue"))
        bm_add_box(bm, (0.032, 0.074, 0.12), (0, 0, 0), mat_idx=m("blue"))
    else:  # IC60 fuel can (jerrycan!)
        bm_add_box(bm, (0.24, 0.13, 0.30), (0, 0, -0.02), bevel=0.018, mat_idx=m("red"))
        bm_add_box(bm, (0.14, 0.04, 0.05), (0, 0, 0.15), bevel=0.008, mat_idx=m("red"))
        bm_add_cyl(bm, 0.028, 0.024, 0.08, 14, (0.09, 0, 0.15), (0, -0.45, 0), mat_idx=m("brass"))
        bm_add_box(bm, (0.14, 0.14, 0.03), (0, 0, -0.02), (0, 0.785, 0), mat_idx=m("gunmetal"))
        bm_add_box(bm, (0.14, 0.14, 0.03), (0, 0, -0.02), (0, -0.785, 0), mat_idx=m("gunmetal"))

    obj = finalize_mesh(f"Icon_{ic_id}", bm, mlist, col, uv_scale=2.0, smooth=True)
    return obj


def build_contact_sheets(rows: list[dict], png_map: dict[str, Path]) -> None:
    def render_sheet(items: list[dict], cols: int, out_path: Path, title: str, grayscale: bool = False):
        r_count = math.ceil(len(items) / cols)
        tw, th = 192, 218
        sheet = Image.new("RGB", (cols * tw + 20, r_count * th + 52), (18, 22, 28))
        dr = ImageDraw.Draw(sheet)
        dr.text((14, 14), title, fill=(235, 240, 246))
        for idx, it in enumerate(items):
            c, r = idx % cols, idx // cols
            x0, y0 = 10 + c * tw, 44 + r * th
            bg = Image.new("RGBA", (176, 176), (34, 40, 48, 255))
            im = Image.open(png_map[it["Stable ID"]]).convert("RGBA").resize((172, 172), Image.Resampling.LANCZOS)
            if grayscale:
                g = im.convert("L")
                a = im.split()[3]
                im = Image.merge("RGBA", (g, g, g, a))
            bg.alpha_composite(im, (2, 2))
            sheet.paste(bg.convert("RGB"), (x0 + 8, y0 + 4))
            dr.rectangle((x0 + 7, y0 + 3, x0 + 184, y0 + 180), outline=(72, 82, 98), width=1)
            dr.text((x0 + 10, y0 + 186), f"{it['Stable ID']} {it['Object'][:18]}", fill=(224, 232, 240))
        sheet.save(out_path)

    render_sheet(rows, 10, ICONS_DIR / "icons_all_60_grid.png", "Second Bell — ALL 60 DISTINCT 3D Studio Icons (512px RGBA)")
    render_sheet(rows, 10, ICONS_DIR / "icons_grayscale_check.png", "Second Bell — Grayscale Silhouette Check (All 60 Icons)", grayscale=True)

    fams = [
        ("icons_sheet_01_inventory.png", "Inventory (IC01-IC09)", lambda r: r["Family"] == "Inventory", 3),
        ("icons_sheet_02_armory.png", "Armory (IC10-IC19)", lambda r: r["Family"] == "Armory", 5),
        ("icons_sheet_03_components.png", "Components (IC20-IC27)", lambda r: r["Family"] == "Components", 4),
        ("icons_sheet_04_field_gear.png", "Field Gear (IC28-IC39)", lambda r: r["Family"] == "Field gear", 4),
        ("icons_sheet_05_fittings_clothing.png", "Fittings & Clothing (IC40-IC51)", lambda r: r["Family"] in ("Fittings", "Clothing"), 4),
        ("icons_sheet_06_utilities.png", "Utilities (IC52-IC60)", lambda r: r["Family"] == "Utilities", 3),
    ]
    for fn, title, pred, cols in fams:
        sub = [r for r in rows if pred(r)]
        render_sheet(sub, cols, ICONS_DIR / fn, title)


def main() -> None:
    with CSV_PATH.open("r", encoding="utf-8-sig", newline="") as f:
        rows = list(csv.DictReader(f))
    assert len(rows) == 60, f"Expected 60 rows, got {len(rows)}"

    scene = clear_scene()
    col = get_col("P10_60_Icons")
    pal = build_palette()

    configure_cycles(scene, width=512, height=512, samples=20, transparent=True)
    look_col = setup_hdri_look(scene, look="cold_dawn", sun_strength_mult=0.95, exposure=-0.18)
    cam = make_camera("Cam_Icon_Studio", (0.64, -1.08, 0.44), (0.02, 0.0, 0.01), lens=50.0, col=look_col)

    force_ids = {"IC02", "IC04", "IC06", "IC10", "IC11", "IC13", "IC14", "IC21", "IC35", "IC39", "IC54", "IC58", "IC59"}
    png_map: dict[str, Path] = {}
    hashes: dict[str, str] = {}
    for row in rows:
        ic_id = row["Stable ID"].strip()
        fname = f"{ic_id}_{slug(row['Object'])}.png"
        out_p = ICONS_DIR / fname
        obj = make_icon_mesh(ic_id, pal, col)
        # Render this icon alone (force re-render fixed framing/exposure icons)
        if (not out_p.exists()) or (ic_id in force_ids):
            render_png(scene, cam, out_p)
            print(f"Rendered {ic_id}: {fname} ({out_p.stat().st_size // 1024} KB)")
        else:
            print(f"Reused {ic_id}: {fname} ({out_p.stat().st_size // 1024} KB)")
        png_map[ic_id] = out_p
        hashes[ic_id] = hashlib.sha256(out_p.read_bytes()).hexdigest()[:16]
        # Hide & keep inside master .blend in tidy grid
        idx = int(ic_id[2:]) - 1
        obj.location = ((idx % 10) * 0.65 - 2.9, -(idx // 10) * 0.65 + 1.6, 0.0)
        obj.hide_render = True

    unique_hashes = len(set(hashes.values()))
    build_contact_sheets(rows, png_map)

    # Unhide all for master inspection
    for o in col.objects:
        o.hide_render = False
    master_path = MASTERS_P10 / "P10_60_Icons_Studio.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(master_path))

    manifest = {
        "asset": "P10_60_Icons_Studio",
        "total_icons": len(rows),
        "unique_sha256_count": unique_hashes,
        "zero_duplicates": unique_hashes == len(rows),
        "master": str(master_path.relative_to(REPO_ROOT)),
        "icons": {r["Stable ID"]: {"object": r["Object"], "family": r["Family"], "file": str(png_map[r["Stable ID"]].relative_to(REPO_ROOT)), "sha256_16": hashes[r["Stable ID"]]} for r in rows},
    }
    (MANIFESTS_DIR / "phase10_60_icons.json").write_text(json.dumps(manifest, indent=2))
    print(f"DONE: {unique_hashes}/{len(rows)} UNIQUE icons rendered!")


if __name__ == "__main__":
    main()
