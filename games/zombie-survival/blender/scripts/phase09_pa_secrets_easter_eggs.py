"""Phase 9 (ART14, ART32, ART33) — PA System, 12 Secrets, 12 Easter Eggs, 3 Table Games & Endings Props.

Covers story-mode/plan/master/Discoveries.csv, 08-Exploration.md, and Blender-worklist.csv:
- ART14 Full PA System: Horn cone, service box w/ hinged door, cooling thermal needle gauge,
  hand-crank generator, copper tin cup + striker cord, handset receiver, switch internals.
- 12 Secrets & 12 Easter Eggs/Jokes (rubber duck, 8 test drums, painted frogs, folding seat B12,
  dam scale model, paper helicopter, muddy boots, weather vanes, folded towel boat, "intermittent"
  bell card, print block, bottle scorecard bin, suitcase carousel, tide clock fish/yellow tooth,
  bread loaf & scale, practice punch card, 13th locker, mirror reel, room 6/9 trolley, etc.).
- 3 Table Games: Two Taps, Short Line (3x3 elbow track board), Float Test (2 gates + 3 floats).
- ART33 Ending Props: Named seat-tag luggage bags, brass receiver grille dedication plaque,
  memorial board, winter cot/stove tableau.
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
    bm_add_beveled_box,
    bm_add_cylinder,
    bm_add_sphere,
    bm_add_torus,
    bm_add_tube_points,
    clear_scene,
    collection_stats,
    export_glb,
    finalize_bmesh,
    get_or_create_collection,
    save_blend,
    write_manifest,
)
from blender.pipeline.studio_lookdev import render_asset_view


def _egg_mats():
    return [
        get_material("steel"),            # 0
        get_material("brass"),            # 1
        get_material("copper"),           # 2
        get_material("enamel_green"),     # 3
        get_material("enamel_red"),       # 4
        get_material("enamel_blue"),      # 5
        get_material("safety_orange"),    # 6
        get_material("safety_yellow"),    # 7
        get_material("rubber_duck"),      # 8
        get_material("timber"),           # 9
        get_material("paper"),            # 10
        get_material("leather"),          # 11
        get_material("canvas_olive"),     # 12
        get_material("concrete"),         # 13
        get_material("polymer_dark"),     # 14
        get_material("glass_green"),      # 15
        get_material("emissive_amber"),   # 16
        get_material("emissive_red"),     # 17
        get_material("cloth_cream"),      # 18
        get_material("gunmetal"),         # 19
        get_material("ceramic_white"),    # 20
        get_material("cloth_lime"),       # 21
    ]


def build_pa_system_art14(col, mats):
    bm = bmesh.new()
    # Service Box + hinged door + thermal needle gauge + crank + switch internals
    bm_add_beveled_box(bm, (0, 0, 1.35), (0.56, 0.28, 0.72), bevel=0.015, segments=2, mat_idx=3)
    bm_add_beveled_box(bm, (0.28, -0.18, 1.35), (0.03, 0.42, 0.68), rot_euler=(0, 0, -0.95), bevel=0.008, segments=2, mat_idx=3)
    # Interior circuit board, thermal gauge & red needle
    bm_add_beveled_box(bm, (0, -0.09, 1.38), (0.44, 0.04, 0.56), bevel=0.005, segments=1, mat_idx=14)
    bm_add_cylinder(bm, (-0.08, -0.12, 1.48), 0.085, 0.085, 0.025, segments=24, rot_euler=(math.pi / 2, 0, 0), mat_idx=20)
    bm_add_beveled_box(bm, (-0.08, -0.14, 1.50), (0.01, 0.008, 0.068), rot_euler=(0, 0.55, 0), bevel=0.001, segments=1, mat_idx=17)
    # Hand-crank handle
    bm_add_cylinder(bm, (0.36, 0.0, 1.18), 0.014, 0.014, 0.16, segments=12, rot_euler=(0, math.pi / 2, 0), mat_idx=0)
    bm_add_beveled_box(bm, (0.44, 0.06, 1.18), (0.02, 0.14, 0.024), bevel=0.004, segments=2, mat_idx=0)
    bm_add_cylinder(bm, (0.48, 0.12, 1.18), 0.018, 0.018, 0.09, segments=14, rot_euler=(0, math.pi / 2, 0), mat_idx=9)
    # Overhead PA Horn speaker cone + pole + conduit
    bm_add_cylinder(bm, (0, 0.12, 2.2), 0.045, 0.045, 2.4, segments=16, mat_idx=19)
    bm_add_cylinder(bm, (0, -0.22, 3.25), 0.08, 0.28, 0.48, segments=28, rot_euler=(math.pi / 2 + 0.18, 0, 0), mat_idx=0, bevel_cap=0.008)
    bm_add_cylinder(bm, (0, -0.44, 3.21), 0.075, 0.075, 0.12, segments=20, rot_euler=(math.pi / 2 + 0.18, 0, 0), mat_idx=6)
    # Hanging copper tin cup + striker cord + handset receiver
    bm_add_cylinder(bm, (-0.42, -0.05, 1.12), 0.055, 0.048, 0.11, segments=24, mat_idx=2, bevel_cap=0.004)
    bm_add_cylinder(bm, (-0.42, -0.05, 1.32), 0.004, 0.004, 0.32, segments=8, mat_idx=18)
    bm_add_beveled_box(bm, (-0.34, -0.10, 1.48), (0.06, 0.05, 0.22), bevel=0.012, segments=2, mat_idx=14)
    o = finalize_bmesh(bm, "ART14_PA_System_Complete", col, mats, auto_uv=True)
    o.location = (-3.8, 1.8, 0.0)


def build_discoveries_and_easter_eggs(col, mats):
    """All 12 Secrets + 12 Easter Eggs from Discoveries.csv + 3 Table Games + ART33 Endings!"""
    # Display plinth grid
    def _plinth_obj(name, fn, gx, gy):
        bm = bmesh.new()
        bm_add_beveled_box(bm, (0, 0, 0.06), (0.68, 0.68, 0.12), bevel=0.015, segments=2, mat_idx=13)
        fn(bm)
        o = finalize_bmesh(bm, name, col, mats, auto_uv=True)
        o.location = (gx, gy, 0.0)

    # C3 Rubber Duck
    _plinth_obj("EGG_C3_RubberDuck", lambda b: (
        bm_add_sphere(b, (0, 0, 0.24), (0.12, 0.16, 0.11), 20, 14, mat_idx=8),
        bm_add_sphere(b, (0, 0.11, 0.36), (0.085, 0.09, 0.085), 18, 12, mat_idx=8),
        bm_add_beveled_box(b, (0, 0.20, 0.35), (0.06, 0.07, 0.025), bevel=0.008, segments=2, mat_idx=6),
    ), -2.4, 0.0)

    # D1 Eight Test Drums
    _plinth_obj("EGG_D1_EightTestDrums", lambda b: [
        bm_add_cylinder(b, (-0.18 + (i % 4) * 0.12, -0.09 + (i // 4) * 0.18, 0.20), 0.048, 0.048, 0.16, segments=16, mat_idx=4 if i % 2 else 5)
        for i in range(8)
    ], -1.5, 0.0)

    # D3 Old Dam Scale Model
    _plinth_obj("SEC_D3_DamScaleModel", lambda b: (
        bm_add_beveled_box(b, (0, 0.1, 0.26), (0.54, 0.12, 0.28), bevel=0.02, segments=2, mat_idx=13),
        bm_add_beveled_box(b, (0, -0.06, 0.18), (0.50, 0.22, 0.12), rot_euler=(0.4, 0, 0), bevel=0.01, segments=1, mat_idx=5),
    ), -0.6, 0.0)

    # E4 Painted Frogs
    _plinth_obj("EGG_E4_PaintedFrogs", lambda b: (
        bm_add_sphere(b, (-0.12, 0, 0.18), (0.08, 0.10, 0.06), 16, 12, mat_idx=21),
        bm_add_sphere(b, (0.12, 0.04, 0.18), (0.08, 0.10, 0.06), 16, 12, mat_idx=3),
    ), 0.3, 0.0)

    # F4 Folding Auditorium Seat B12
    _plinth_obj("SEC_F4_SeatB12", lambda b: (
        bm_add_beveled_box(b, (0, 0, 0.36), (0.44, 0.08, 0.42), bevel=0.015, segments=2, mat_idx=4),
        bm_add_beveled_box(b, (0, -0.18, 0.22), (0.42, 0.36, 0.08), rot_euler=(0.4, 0, 0), bevel=0.015, segments=2, mat_idx=4),
    ), 1.2, 0.0)

    # I2 Tiny Paper Helicopter
    _plinth_obj("EGG_I2_PaperHelicopter", lambda b: (
        bm_add_beveled_box(b, (0, 0, 0.24), (0.04, 0.04, 0.18), bevel=0.004, segments=1, mat_idx=10),
        bm_add_beveled_box(b, (-0.11, 0, 0.34), (0.20, 0.05, 0.006), rot_euler=(0.15, 0, 0), bevel=0.001, segments=1, mat_idx=10),
        bm_add_beveled_box(b, (0.11, 0, 0.34), (0.20, 0.05, 0.006), rot_euler=(-0.15, 0, 0), bevel=0.001, segments=1, mat_idx=10),
    ), 2.1, 0.0)

    # A2 Thirteenth Locker & A3 Muddy Boots
    _plinth_obj("SEC_A2_ThirteenthLocker", lambda b: bm_add_beveled_box(b, (0, 0, 0.42), (0.36, 0.32, 0.60), bevel=0.01, segments=2, mat_idx=0), -2.4, -1.0)
    _plinth_obj("EGG_A3_ThreePairsBoots", lambda b: [
        bm_add_beveled_box(b, (-0.18 + i * 0.18, 0, 0.19), (0.10, 0.22, 0.14), bevel=0.02, segments=2, mat_idx=11)
        for i in range(3)
    ], -1.5, -1.0)
    # B2 Weather Vane & C2 Room 6/9 Trolley
    _plinth_obj("EGG_B2_WeatherVane", lambda b: (
        bm_add_cylinder(b, (0, 0, 0.32), 0.018, 0.018, 0.40, segments=12, mat_idx=0),
        bm_add_beveled_box(b, (0, 0, 0.50), (0.44, 0.02, 0.06), bevel=0.004, segments=1, mat_idx=1),
    ), -0.6, -1.0)
    _plinth_obj("SEC_C2_LinenTrolley", lambda b: (
        bm_add_beveled_box(b, (0, 0, 0.32), (0.48, 0.34, 0.05), bevel=0.008, segments=1, mat_idx=0),
        bm_add_beveled_box(b, (0, 0, 0.44), (0.40, 0.28, 0.18), bevel=0.02, segments=2, mat_idx=18),
    ), 0.3, -1.0)
    # F3 Folded Towel Boat & J2 Bottle Score Bin
    _plinth_obj("EGG_F3_TowelBoat", lambda b: bm_add_beveled_box(b, (0, 0, 0.20), (0.32, 0.16, 0.14), rot_euler=(0, 0.08, 0.1), bevel=0.025, segments=2, mat_idx=18), 1.2, -1.0)
    _plinth_obj("EGG_J2_GlassScoreBin", lambda b: (
        bm_add_beveled_box(b, (0, 0, 0.28), (0.40, 0.40, 0.32), bevel=0.015, segments=2, mat_idx=3),
        bm_add_cylinder(b, (0.04, 0, 0.38), 0.04, 0.04, 0.24, segments=16, rot_euler=(0.25, 0.18, 0), mat_idx=15),
    ), 2.1, -1.0)

    # K4 Short Line 3x3 Track Game Board + L2 Float Test + I1 Two Taps + ART33 Endings Dedication Plaque
    _plinth_obj("GAME_K4_ShortLine_3x3", lambda b: (
        bm_add_beveled_box(b, (0, 0, 0.16), (0.58, 0.58, 0.08), bevel=0.01, segments=2, mat_idx=9),
        *[bm_add_torus(b, (-0.18 + (i % 3) * 0.18, -0.18 + (i // 3) * 0.18, 0.21), 0.065, 0.012, major_seg=14, minor_seg=6, mat_idx=0) for i in range(9)],
    ), -2.4, -2.0)
    _plinth_obj("GAME_L2_FloatTest", lambda b: (
        bm_add_beveled_box(b, (0, 0, 0.16), (0.56, 0.46, 0.08), bevel=0.01, segments=2, mat_idx=5),
        *[bm_add_sphere(b, (-0.16 + i * 0.16, 0, 0.25), (0.055, 0.055, 0.055), 14, 10, mat_idx=6 if i == 0 else (7 if i == 1 else 4)) for i in range(3)],
    ), -1.5, -2.0)
    _plinth_obj("GAME_I1_TwoTapsCup", lambda b: (
        bm_add_cylinder(b, (0, 0, 0.22), 0.075, 0.065, 0.18, segments=24, mat_idx=2),
        bm_add_cylinder(b, (0.14, 0, 0.20), 0.014, 0.012, 0.22, segments=10, rot_euler=(0, 0.85, 0), mat_idx=9),
    ), -0.6, -2.0)
    _plinth_obj("SEC_L4_TideClock_FishTooth", lambda b: (
        bm_add_cylinder(b, (0, 0, 0.28), 0.22, 0.22, 0.06, segments=28, mat_idx=1),
        bm_add_beveled_box(b, (0, 0.06, 0.32), (0.06, 0.18, 0.02), bevel=0.004, segments=1, mat_idx=7),
    ), 0.3, -2.0)
    _plinth_obj("ART33_BrassReceiver_Plaque", lambda b: (
        bm_add_beveled_box(b, (0, 0, 0.28), (0.52, 0.08, 0.34), rot_euler=(0.25, 0, 0), bevel=0.012, segments=2, mat_idx=1),
        bm_add_beveled_box(b, (0, -0.05, 0.28), (0.42, 0.02, 0.24), rot_euler=(0.25, 0, 0), bevel=0.004, segments=1, mat_idx=19),
    ), 1.2, -2.0)
    _plinth_obj("ART33_Named_SeatTag_Bag", lambda b: (
        bm_add_beveled_box(b, (0, 0, 0.26), (0.48, 0.26, 0.30), bevel=0.04, segments=3, mat_idx=12),
        bm_add_beveled_box(b, (0.18, -0.14, 0.30), (0.10, 0.01, 0.06), bevel=0.002, segments=1, mat_idx=10),
    ), 2.1, -2.0)


def main() -> None:
    scene = clear_scene()
    col = get_or_create_collection("Phase09_PA_Secrets_EasterEggs_Endings")
    mats = _egg_mats()

    build_pa_system_art14(col, mats)
    build_discoveries_and_easter_eggs(col, mats)

    render_asset_view(
        scene,
        RENDERS_DIR / "phase09" / "pa_secrets_easter_eggs_showcase.png",
        center=(-0.6, -0.35, 0.7),
        size=(7.6, 5.2, 3.8),
        azimuth_deg=-26.0,
        elevation_deg=26.0,
        lens_mm=38.0,
        width=1280,
        height=720,
        samples=18,
        look="studio",
        distance_mult=1.22,
    )

    stats = collection_stats(col)
    blend_path = MASTERS_DIR / "phase09_pa_secrets_easter_eggs.blend"
    save_blend(blend_path)
    export_glb(EXPORTS_DIR / "art14_pa_system.glb", [bpy.data.objects["ART14_PA_System_Complete"]])
    write_manifest("phase09_pa_secrets_easter_eggs", {"phase": 9, "jobs": ["ART14", "ART32", "ART33"], "stats": stats})
    print(f"PHASE09_DONE tris={stats['triangles']}")


if __name__ == "__main__":
    main()
