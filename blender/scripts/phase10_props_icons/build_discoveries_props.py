"""Phase 10: Build Discoveries, Secrets, Easter Eggs, Table Games & Ending Props Showcase.

Represents key unique props from Discoveries.csv, Fragments.csv, 08-Exploration.md & 10-Resonance.md:
Row 1 (Secrets & Fragments):
- R01_BlackChip_Wristband (split intake cuff + black microchip)
- L4_TideClock_Dial (fish & yellow tooth rotating dial)
- D3_DamModel_Diorama (miniature concrete dam crest + basin)
- H2_PrintBlock_CopperGrip (wood engraving block + rare copper grip finish)
- A2_ThirteenthLocker_Hook (hook rail with loose 13th hook)

Row 2 (Easter Eggs, Jokes & Table Games):
- C3_RubberDuck (classic high-water mark yellow rubber duck)
- E4_PaintedFrog_Handwheel (green frog valve wheel)
- K4_ShortLine_3x3_TrackBoard (3x3 rotatable elbow rail tile board!)
- I1_TwoTaps_OpeningCup (ceramic enamel cup + brass tapping spoon)
- L2_FloatTest_SealedFloats (3 sealed colored river floats)
- I2_PaperHelicopter (folded paper helicopter)

Row 3 (Ending & Dedication Props):
- K2_Backlit_SeatBoard (glowing backlit 12-district route board)
- Punched_Journal_12Letters (open leather field journal with punched holes)
- Brass_Receiver_Grille_Present (cosmetic reward perforated brass grille)
- C2_Room9_Trolley (miniature linen service trolley)
- K3_UnclaimedSuitcase (leather vintage suitcase with spur tag)

Exports:
- blender/masters/phase10_props_icons/P10_Discoveries_And_StoryProps.blend
- blender/exports/phase10_props_icons/P10_Discoveries_And_StoryProps.glb
- blender/renders/phase10/discoveries_props/*.png
"""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path

import bmesh
import bpy
from PIL import Image, ImageDraw

REPO_ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(REPO_ROOT))

from blender.pipeline.p910_core import (
    EXPORTS_P10,
    MASTERS_P10,
    MANIFESTS_DIR,
    RENDERS_P10,
    TEX_P10,
    bm_add_box,
    bm_add_cyl,
    bm_add_sphere,
    clear_scene,
    configure_cycles,
    export_glb,
    finalize_mesh,
    get_col,
    link_obj,
    make_camera,
    make_cc0_pbr_mat,
    make_image_mat,
    make_pbr_solid,
    render_png,
    setup_hdri_look,
)
from blender.pipeline.p910_validators import validate_export, validate_mesh, validate_textures

OUT_DIR = RENDERS_P10 / "discoveries_props"
OUT_DIR.mkdir(parents=True, exist_ok=True)


def make_tide_clock_tex(path: Path) -> Path:
    im = Image.new("RGB", (512, 512), (222, 214, 192))
    dr = ImageDraw.Draw(im)
    dr.ellipse((20, 20, 492, 492), outline=(42, 58, 72), width=14)
    dr.ellipse((46, 46, 466, 466), outline=(170, 152, 118), width=4)
    # Yellow tooth marker at top
    dr.polygon([(256, 62), (232, 128), (280, 128)], fill=(238, 194, 42))
    # Stylized fish silhouette
    dr.ellipse((190, 260, 326, 332), fill=(46, 98, 128))
    dr.polygon([(318, 296), (368, 264), (368, 328)], fill=(46, 98, 128))
    dr.ellipse((212, 282, 224, 294), fill=(240, 240, 240))
    dr.text((196, 154), "L4 TIDE CLOCK", fill=(36, 42, 48))
    im.save(path)
    return path


def make_seatboard_tex(path: Path) -> Path:
    im = Image.new("RGB", (640, 384), (24, 34, 42))
    dr = ImageDraw.Draw(im)
    dr.rectangle((14, 14, 626, 370), outline=(235, 178, 74), width=5)
    # Glowing 12-district route map I1 -> A2
    pts = [(90, 310), (165, 275), (240, 280), (310, 215), (390, 195), (465, 145), (545, 95)]
    dr.line(pts, fill=(255, 198, 92), width=8)
    letters = ["I", "J", "K", "L", "H", "G", "F", "E", "D", "C", "B", "A"]
    for i, ch in enumerate(letters):
        cx = 72 + (i % 6) * 98
        cy = 100 + (i // 6) * 145
        dr.ellipse((cx - 24, cy - 24, cx + 24, cy + 24), outline=(255, 214, 118), width=3)
        dr.text((cx - 4, cy - 6), ch, fill=(255, 236, 176))
    dr.text((205, 328), "K2 BACKLIT SEAT BOARD - 12 PUNCHES", fill=(255, 208, 120))
    im.save(path)
    return path


def add_plinth(bm, cx, cy, w=0.9, d=0.9, h=0.22, mat_idx=0):
    bm_add_box(bm, (w, d, h), (cx, cy, h * 0.5), bevel=0.015, mat_idx=mat_idx)


def main() -> None:
    scene = clear_scene()
    col = get_col("P10_Discoveries_And_StoryProps")
    tide_png = make_tide_clock_tex(TEX_P10 / "tide_clock_dial.png")
    board_png = make_seatboard_tex(TEX_P10 / "k2_seatboard.png")

    mats = {
        "plinth": make_cc0_pbr_mat("Mat_Disc_Plinth", "concrete", uv_scale=1.0, tint=(0.68, 0.70, 0.72), rough_mult=0.82),
        "wood": make_cc0_pbr_mat("Mat_Disc_Wood", "wood_planks", uv_scale=2.2, rough_mult=0.75),
        "brass": make_pbr_solid("Mat_Disc_Brass", (0.78, 0.58, 0.22), roughness=0.24, metallic=0.96),
        "copper": make_pbr_solid("Mat_Disc_Copper", (0.82, 0.45, 0.28), roughness=0.26, metallic=0.95),
        "steel": make_pbr_solid("Mat_Disc_Steel", (0.28, 0.30, 0.32), roughness=0.36, metallic=0.90),
        "rubber_yellow": make_pbr_solid("Mat_Disc_DuckYellow", (0.94, 0.76, 0.10), roughness=0.34, coat_weight=0.35),
        "orange": make_pbr_solid("Mat_Disc_Orange", (0.88, 0.30, 0.05), roughness=0.38),
        "frog_green": make_pbr_solid("Mat_Disc_FrogGreen", (0.18, 0.54, 0.24), roughness=0.42),
        "leather": make_pbr_solid("Mat_Disc_Leather", (0.26, 0.15, 0.09), roughness=0.58),
        "cream": make_pbr_solid("Mat_Disc_Cream", (0.84, 0.81, 0.73), roughness=0.48),
        "chip_black": make_pbr_solid("Mat_Disc_Chip", (0.04, 0.045, 0.05), roughness=0.18, metallic=0.65, coat_weight=0.8),
        "blue": make_pbr_solid("Mat_Disc_Blue", (0.12, 0.36, 0.58), roughness=0.38),
        "red": make_pbr_solid("Mat_Disc_Red", (0.72, 0.16, 0.14), roughness=0.40),
        "tide": make_image_mat("Mat_Disc_TideDial", tide_png, roughness=0.28, coat_weight=0.5),
        "seatboard": make_image_mat("Mat_Disc_SeatBoard", board_png, roughness=0.25, emission_strength=2.2),
    }

    # --- Display plinths table ---
    bm_pl = bmesh.new()
    bm_add_box(bm_pl, (6.2, 4.2, 0.12), (0, 0, -0.06), bevel=0.015, mat_idx=0)
    coords = [(-2.0, 1.15), (-0.75, 1.15), (0.5, 1.15), (1.75, 1.15),
              (-2.0, -0.15), (-0.75, -0.15), (0.5, -0.15), (1.75, -0.15),
              (-1.4, -1.35), (0.0, -1.35), (1.4, -1.35)]
    for cx, cy in coords:
        add_plinth(bm_pl, cx, cy, 0.82, 0.76, 0.16, mat_idx=0)
    finalize_mesh("P10_Display_Plinths", bm_pl, [mats["plinth"]], col, uv_scale=0.8, smooth=False)

    # --- Row 1: Secrets & Fragments ---
    # R01 BlackChip Wristband
    bm = bmesh.new()
    bm_add_cyl(bm, 0.11, 0.11, 0.065, 24, (-2.0, 1.15, 0.27), (0.3, 0, 0), bevel=0.008, mat_idx=0)
    bm_add_box(bm, (0.05, 0.05, 0.012), (-1.91, 1.04, 0.20), bevel=0.002, mat_idx=1)
    bm_add_box(bm, (0.025, 0.025, 0.006), (-1.91, 1.04, 0.21), mat_idx=2)
    finalize_mesh("P10_R01_BlackChip_Wristband", bm, [mats["cream"], mats["chip_black"], mats["brass"]], col, smooth=True)

    # L4 Tide Clock Dial (bezel + image face)
    bm = bmesh.new()
    bm_add_cyl(bm, 0.22, 0.22, 0.05, 32, (-0.75, 1.15, 0.38), (1.15, 0, 0), bevel=0.008, mat_idx=0)
    bm_add_box(bm, (0.18, 0.04, 0.16), (-0.75, 1.24, 0.24), bevel=0.006, mat_idx=1)
    finalize_mesh("P10_L4_TideClock_Frame", bm, [mats["brass"], mats["wood"]], col, smooth=True)
    bm_tf = bmesh.new()
    bm_add_cyl(bm_tf, 0.195, 0.195, 0.012, 32, (-0.75, 1.125, 0.39), (1.15, 0, 0), mat_idx=0)
    tf_m = bpy.data.meshes.new("P10_L4_TideClock_Face")
    bm_tf.to_mesh(tf_m)
    bm_tf.free()
    tf_m.materials.append(mats["tide"])
    uv_t = tf_m.uv_layers.new(name="UVMap")
    for p in tf_m.polygons:
        for li in p.loop_indices:
            co = tf_m.vertices[tf_m.loops[li].vertex_index].co
            uv_t.data[li].uv = ((co.x + 0.75) / 0.39 + 0.5, (co.z - 0.39) / 0.39 + 0.5)
    link_obj(bpy.data.objects.new("P10_L4_TideClock_Face", tf_m), col)

    # D3 Dam Model Diorama
    bm = bmesh.new()
    bm_add_box(bm, (0.58, 0.42, 0.04), (0.5, 1.15, 0.18), bevel=0.005, mat_idx=0)
    bm_add_box(bm, (0.54, 0.14, 0.26), (0.5, 1.24, 0.32), bevel=0.008, mat_idx=1)
    for sx in (-0.18, 0.18):
        bm_add_box(bm, (0.06, 0.22, 0.20), (0.5 + sx, 1.12, 0.28), bevel=0.006, mat_idx=1)
    bm_add_box(bm, (0.30, 0.18, 0.05), (0.5, 1.07, 0.21), mat_idx=2)
    finalize_mesh("P10_D3_DamModel_Diorama", bm, [mats["wood"], mats["plinth"], mats["blue"]], col, smooth=False)

    # H2 Print Block + Copper Grip + A2 Hook Rail
    bm = bmesh.new()
    bm_add_box(bm, (0.28, 0.22, 0.065), (1.62, 1.15, 0.195), bevel=0.006, mat_idx=0)
    bm_add_cyl(bm, 0.036, 0.042, 0.18, 18, (1.88, 1.15, 0.25), bevel=0.006, mat_idx=1)
    bm_add_box(bm, (0.56, 0.04, 0.09), (1.75, 1.38, 0.36), bevel=0.005, mat_idx=0)
    for k in range(5):
        bm_add_cyl(bm, 0.01, 0.01, 0.07, 10, (1.55 + k * 0.10, 1.34, 0.34), (0.8, 0, 0), mat_idx=2)
    finalize_mesh("P10_H2_A2_PrintBlock_CopperGrip_Hooks", bm, [mats["wood"], mats["copper"], mats["steel"]], col, smooth=True)

    # --- Row 2: Easter Eggs & Table Games ---
    # C3 Rubber Duck
    bm = bmesh.new()
    bm_add_sphere(bm, 0.115, 22, 14, (-2.0, -0.15, 0.26), (1.05, 1.25, 0.85), mat_idx=0)
    bm_add_sphere(bm, 0.078, 20, 14, (-2.0, -0.25, 0.39), (0.95, 1.0, 0.95), mat_idx=0)
    bm_add_box(bm, (0.062, 0.055, 0.025), (-2.0, -0.34, 0.385), bevel=0.01, mat_idx=1)
    for sx in (-0.032, 0.032):
        bm_add_sphere(bm, 0.012, 10, 8, (-2.0 + sx, -0.315, 0.415), mat_idx=2)
    finalize_mesh("P10_C3_RubberDuck", bm, [mats["rubber_yellow"], mats["orange"], mats["chip_black"]], col, smooth=True)

    # E4 Painted Frog Handwheel
    bm = bmesh.new()
    bm_add_cyl(bm, 0.04, 0.04, 0.16, 16, (-0.75, -0.15, 0.24), mat_idx=0)
    for seg in range(14):
        a = 2.0 * math.pi * seg / 14.0
        bm_add_cyl(bm, 0.020, 0.020, 0.11, 10, (-0.75 + math.cos(a) * 0.20, -0.15 + math.sin(a) * 0.20, 0.32), (math.pi * 0.5, 0, a), mat_idx=1)
    for sp in range(4):
        bm_add_cyl(bm, 0.015, 0.015, 0.38, 10, (-0.75, -0.15, 0.32), (0, math.pi * 0.5, math.pi * sp / 4.0), mat_idx=1)
    bm_add_sphere(bm, 0.055, 16, 12, (-0.75, -0.15, 0.36), (1.0, 1.15, 0.72), mat_idx=2)
    finalize_mesh("P10_E4_PaintedFrog_Handwheel", bm, [mats["steel"], mats["red"], mats["frog_green"]], col, smooth=True)

    # K4 Short Line 3x3 Track Board
    bm = bmesh.new()
    bm_add_box(bm, (0.60, 0.60, 0.05), (0.5, -0.15, 0.185), bevel=0.008, mat_idx=0)
    for gx in range(3):
        for gy in range(3):
            tx = 0.5 + (gx - 1) * 0.175
            ty = -0.15 + (gy - 1) * 0.175
            bm_add_box(bm, (0.158, 0.158, 0.024), (tx, ty, 0.222), bevel=0.004, mat_idx=1)
            # Raised brass elbow rail tracks
            ang = ((gx + gy) % 4) * (math.pi * 0.5)
            bm_add_box(bm, (0.085, 0.018, 0.014), (tx + math.cos(ang) * 0.036, ty + math.sin(ang) * 0.036, 0.24), (0, 0, ang), mat_idx=2)
            bm_add_box(bm, (0.018, 0.085, 0.014), (tx + math.cos(ang + 1.57) * 0.036, ty + math.sin(ang + 1.57) * 0.036, 0.24), (0, 0, ang), mat_idx=2)
    finalize_mesh("P10_K4_ShortLine_TrackBoard", bm, [mats["wood"], mats["steel"], mats["brass"]], col, smooth=False)

    # L2 Float Test (3 sealed floats) + I1 Two Taps Cup
    bm = bmesh.new()
    for i, (ox, mi) in enumerate(((-0.18, 0), (0.0, 1), (0.18, 2))):
        bm_add_cyl(bm, 0.055, 0.055, 0.22, 18, (1.75 + ox, -0.15, 0.27), bevel=0.008, mat_idx=mi)
        bm_add_cyl(bm, 0.02, 0.02, 0.06, 12, (1.75 + ox, -0.15, 0.40), mat_idx=3)
    bm_add_cyl(bm, 0.055, 0.062, 0.12, 20, (1.75, -0.34, 0.22), bevel=0.006, mat_idx=4)
    finalize_mesh("P10_L2_I1_Floats_And_OpeningCup", bm, [mats["orange"], mats["blue"], mats["rubber_yellow"], mats["brass"], mats["cream"]], col, smooth=True)

    # --- Row 3: Ending & Dedication Props ---
    # K2 Backlit Seat Board
    bm_bf = bmesh.new()
    bm_add_box(bm_bf, (0.76, 0.06, 0.48), (-1.4, -1.35, 0.40), bevel=0.01, mat_idx=0)
    finalize_mesh("P10_K2_SeatBoard_Frame", bm_bf, [mats["steel"]], col, smooth=False)
    bm_bp = bmesh.new()
    bm_add_box(bm_bp, (0.68, 0.012, 0.41), (-1.4, -1.385, 0.40), mat_idx=0)
    bp_m = bpy.data.meshes.new("P10_K2_SeatBoard_Panel")
    bm_bp.to_mesh(bp_m)
    bm_bp.free()
    bp_m.materials.append(mats["seatboard"])
    uv_b = bp_m.uv_layers.new(name="UVMap")
    for p in bp_m.polygons:
        for li in p.loop_indices:
            co = bp_m.vertices[bp_m.loops[li].vertex_index].co
            uv_b.data[li].uv = ((co.x + 1.4) / 0.68 + 0.5, (co.z - 0.40) / 0.41 + 0.5)
    link_obj(bpy.data.objects.new("P10_K2_SeatBoard_Panel", bp_m), col)

    # Punched Leather Journal + Brass Receiver Grille "Present"
    bm = bmesh.new()
    bm_add_box(bm, (0.28, 0.36, 0.045), (-0.12, -1.35, 0.185), bevel=0.008, mat_idx=0)
    bm_add_box(bm, (0.25, 0.33, 0.032), (-0.12, -1.35, 0.21), bevel=0.004, mat_idx=1)
    # Brass receiver grille
    bm_add_cyl(bm, 0.14, 0.14, 0.025, 28, (0.22, -1.35, 0.18), bevel=0.005, mat_idx=2)
    for k in range(-2, 3):
        bm_add_box(bm, (0.22, 0.014, 0.032), (0.22, -1.35 + k * 0.042, 0.195), mat_idx=2)
    finalize_mesh("P10_Journal_And_BrassGrille_Present", bm, [mats["leather"], mats["cream"], mats["brass"]], col, smooth=True)

    # K3 Unclaimed Vintage Suitcase
    bm = bmesh.new()
    bm_add_box(bm, (0.56, 0.19, 0.38), (1.4, -1.35, 0.35), bevel=0.016, mat_idx=0)
    bm_add_box(bm, (0.14, 0.04, 0.06), (1.4, -1.35, 0.57), bevel=0.008, mat_idx=1)
    for sx in (-0.18, 0.18):
        bm_add_box(bm, (0.045, 0.205, 0.385), (1.4 + sx, -1.35, 0.35), bevel=0.004, mat_idx=2)
    finalize_mesh("P10_K3_Unclaimed_Suitcase", bm, [mats["leather"], mats["brass"], mats["orange"]], col, smooth=True)

    configure_cycles(scene, width=1024, height=640, samples=34)
    look_col = setup_hdri_look(scene, look="cold_dawn", sun_strength_mult=1.2)
    cam_ov = make_camera("Cam_Disc_Overview", (0.0, -5.8, 3.85), (0.0, 0.0, 0.28), lens=36.0, col=look_col)
    cam_r1 = make_camera("Cam_Disc_Row1", (-0.15, -0.55, 1.15), (-0.15, 1.15, 0.28), lens=40.0, col=look_col)
    cam_r2 = make_camera("Cam_Disc_Row2", (0.0, -2.05, 1.15), (0.0, -0.15, 0.28), lens=40.0, col=look_col)
    cam_r3 = make_camera("Cam_Disc_Row3", (0.0, -3.55, 1.15), (0.0, -1.35, 0.32), lens=40.0, col=look_col)

    render_png(scene, cam_ov, OUT_DIR / "hero_overview.png")
    render_png(scene, cam_r1, OUT_DIR / "secrets_closeup.png")
    render_png(scene, cam_r2, OUT_DIR / "table_games_easter_eggs.png")
    render_png(scene, cam_r3, OUT_DIR / "ending_props_closeup.png")

    master_path = MASTERS_P10 / "P10_Discoveries_And_StoryProps.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(master_path))

    r_mesh = validate_mesh(min_tris=2000)
    r_tex = validate_textures()
    glb_path = EXPORTS_P10 / "P10_Discoveries_And_StoryProps.glb"
    export_glb(glb_path)
    r_exp = validate_export(glb_path)

    manifest = {
        "asset": "P10_Discoveries_And_StoryProps",
        "master": str(master_path.relative_to(REPO_ROOT)),
        "glb": str(glb_path.relative_to(REPO_ROOT)),
        "validate_mesh": r_mesh,
        "validate_textures": r_tex,
        "validate_export": r_exp,
    }
    (MANIFESTS_DIR / "phase10_discoveries_props.json").write_text(json.dumps(manifest, indent=2))
    print(json.dumps(manifest, indent=2))


if __name__ == "__main__":
    main()
