#!/usr/bin/env python3
"""Build & export all 9 District F/G/H Equipment GLBs, IC63 512px shaded icon matte, and 5 seamless VFX 4x4 flipbooks (Iteration 2)."""
from __future__ import annotations

import json
import math
import sys
from pathlib import Path
from typing import List

import bmesh
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

REPO_ROOT = Path(__file__).resolve().parents[3]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from blender.scripts.phase14_fgh_assets.fgh_common import (  # noqa: E402
    EXPORTS_14,
    _pick_mat,
    add_bm_obj,
    bm_box,
    bm_cyl,
    bm_torus,
    build_fgh_palette,
    clear_scene,
    export_fgh_package,
)

VFX_OUT = EXPORTS_14 / "vfx_textures"
ICON_OUT = EXPORTS_14 / "icons"
VFX_OUT.mkdir(parents=True, exist_ok=True)
ICON_OUT.mkdir(parents=True, exist_ok=True)


def _mats():
    p = build_fgh_palette()
    return [
        _pick_mat(p, "steel_dark"),    # 0: matte gunmetal
        _pick_mat(p, "steel_galv"),    # 1: brushed steel
        _pick_mat(p, "brass"),         # 2: brass accent
        _pick_mat(p, "wood_warm"),     # 3: stock/grip wood
        _pick_mat(p, "wood_dark"),     # 4: dark leather/rubber
        _pick_mat(p, "slate_fabric"),  # 5: canvas shoe/glove
        _pick_mat(p, "cream_felt"),    # 6: pale felt tread / coffee label
        _pick_mat(p, "paint_red"),     # 7: red enamel dot / paint lid
        _pick_mat(p, "glass_clear"),   # 8: optic/reflector glass
        _pick_mat(p, "copper"),        # 9: PBR copper coil
        _pick_mat(p, "ceramic_blue"),  # 10: PBR Rainline blue shroud
        _pick_mat(p, "oxide_red"),     # 11: PBR Kiln Bell oxide body
        _pick_mat(p, "pressed_paper"), # 12: PBR weathered label/wrap
    ]


def build_ic40_low_optic() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_cyl(bm, (0, 0, 0.055), 0.028, 0.028, 0.19, segments=20, rot=(0, math.pi * 0.5, 0), mat_idx=0)
    bm_cyl(bm, (0.095, 0, 0.055), 0.031, 0.031, 0.02, segments=20, rot=(0, math.pi * 0.5, 0), mat_idx=8)
    bm_cyl(bm, (-0.095, 0, 0.055), 0.033, 0.030, 0.028, segments=20, rot=(0, math.pi * 0.5, 0), mat_idx=4)
    bm_box(bm, (0.095, 0, 0.092), (0.012, 0.058, 0.058), rot=(0, -0.5, 0), mat_idx=0)
    # Windage & elevation turrets + rail clamp
    bm_cyl(bm, (0.0, 0.0, 0.090), 0.014, 0.014, 0.022, segments=14, mat_idx=2)
    bm_cyl(bm, (0.0, 0.036, 0.055), 0.014, 0.014, 0.022, segments=14, rot=(math.pi * 0.5, 0, 0), mat_idx=2)
    bm_box(bm, (0, 0, 0.016), (0.12, 0.044, 0.032), bevel=0.004, mat_idx=1)
    obj = add_bm_obj("IC40_Low_Optic", bm, m, uv_scale=3.0)
    return export_fgh_package("IC40_Low_Optic", "equipment", [obj])


def build_ic48_quiet_soles() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    for sx in (-0.088, 0.088):
        bm_box(bm, (sx, 0, 0.018), (0.096, 0.25, 0.024), bevel=0.008, mat_idx=6)
        bm_box(bm, (sx, -0.02, 0.072), (0.090, 0.22, 0.088), bevel=0.018, mat_idx=5)
        bm_box(bm, (sx, -0.132, 0.096), (0.032, 0.024, 0.042), mat_idx=12)
        for ly in (0.02, 0.045, 0.07):
            bm_box(bm, (sx, ly, 0.118), (0.056, 0.010, 0.008), mat_idx=6)
    obj = add_bm_obj("IC48_Quiet_Soles", bm, m, uv_scale=3.0)
    return export_fgh_package("IC48_Quiet_Soles", "equipment", [obj])


def build_ic58_coffee() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_cyl(bm, (0, 0, 0.09), 0.062, 0.062, 0.16, segments=22, mat_idx=0)
    bm_cyl(bm, (0, 0, 0.09), 0.064, 0.064, 0.082, segments=22, mat_idx=12)
    bm_cyl(bm, (0, 0, 0.178), 0.066, 0.066, 0.022, segments=22, mat_idx=2)
    bm_torus(bm, (0, 0, 0.165), 0.066, 0.006, major_seg=22, minor_seg=6, mat_idx=1)
    obj = add_bm_obj("IC58_Coffee", bm, m, uv_scale=3.0)
    return export_fgh_package("IC58_Coffee", "equipment", [obj])


def build_ic41_reflector() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    # Rail clamp + open sight hood + sloped glass + red enamel dot
    bm_box(bm, (0, 0, 0.018), (0.092, 0.058, 0.032), bevel=0.005, mat_idx=0)
    for sy in (-0.026, 0.026):
        bm_box(bm, (0.006, sy, 0.056), (0.072, 0.008, 0.054), bevel=0.002, mat_idx=0)
    bm_box(bm, (0.006, 0, 0.082), (0.072, 0.060, 0.008), bevel=0.002, mat_idx=0)
    bm_box(bm, (0.024, 0, 0.056), (0.044, 0.046, 0.006), rot=(0, 0.42, 0), mat_idx=8)
    bm_cyl(bm, (0.026, 0, 0.060), 0.007, 0.007, 0.005, segments=12, mat_idx=7)
    obj = add_bm_obj("IC41_Reflector", bm, m, uv_scale=3.0)
    return export_fgh_package("IC41_Reflector", "equipment", [obj])


def build_ic55_paint_pot() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    bm_cyl(bm, (0, 0, 0.095), 0.075, 0.075, 0.18, segments=22, mat_idx=1)
    bm_cyl(bm, (0, 0, 0.095), 0.077, 0.077, 0.09, segments=22, mat_idx=12)
    bm_cyl(bm, (0, 0, 0.188), 0.078, 0.078, 0.018, segments=22, mat_idx=7)
    bm_torus(bm, (0, 0, 0.155), 0.082, 0.006, major_seg=22, minor_seg=6, rot=(0.5, 0, 0), mat_idx=0)
    obj = add_bm_obj("IC55_Paint_Pot", bm, m, uv_scale=3.0)
    return export_fgh_package("IC55_Paint_Pot", "equipment", [obj])


def build_ic62_rainline_r18() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    # Signature Rainline R18 rifle: receiver, shrouded PBR blue barrel, wood stock+buttpad, trigger/guard, sights, curved mag, optic
    bm_box(bm, (0, 0, 0.11), (0.42, 0.055, 0.095), bevel=0.008, mat_idx=0)
    bm_cyl(bm, (0.39, 0, 0.125), 0.016, 0.018, 0.46, segments=18, rot=(0, math.pi * 0.5, 0), mat_idx=1)
    bm_box(bm, (0.28, 0, 0.115), (0.24, 0.050, 0.062), bevel=0.006, mat_idx=10)
    # Iron sights + charging handle
    bm_box(bm, (0.58, 0, 0.154), (0.022, 0.016, 0.032), mat_idx=0)
    bm_cyl(bm, (0.06, 0.042, 0.132), 0.009, 0.009, 0.04, segments=10, rot=(math.pi * 0.5, 0, 0), mat_idx=2)
    # Buttstock + rubber buttpad
    bm_box(bm, (-0.34, 0, 0.095), (0.32, 0.046, 0.105), bevel=0.01, mat_idx=3)
    bm_box(bm, (-0.505, 0, 0.095), (0.024, 0.048, 0.112), bevel=0.005, mat_idx=4)
    # Grip + trigger guard + trigger
    bm_box(bm, (-0.08, 0, 0.03), (0.045, 0.042, 0.11), rot=(0, -0.22, 0), mat_idx=4)
    bm_box(bm, (-0.02, 0, 0.042), (0.068, 0.016, 0.008), mat_idx=0)
    bm_box(bm, (-0.01, 0, 0.056), (0.012, 0.012, 0.026), rot=(0, -0.35, 0), mat_idx=2)
    # Curved magazine + rail optic
    bm_box(bm, (0.09, 0, 0.018), (0.068, 0.036, 0.16), rot=(0, 0.18, 0), mat_idx=0)
    bm_cyl(bm, (-0.02, 0, 0.182), 0.020, 0.020, 0.14, segments=16, rot=(0, math.pi * 0.5, 0), mat_idx=2)
    bm_cyl(bm, (0.05, 0, 0.182), 0.021, 0.021, 0.012, segments=16, rot=(0, math.pi * 0.5, 0), mat_idx=8)
    obj = add_bm_obj("IC62_Rainline_R18", bm, m, uv_scale=2.5)
    return export_fgh_package("IC62_Rainline_R18", "equipment", [obj])


def build_ic42_muzzle_brake() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    # Hollow segmented brake body with 3 dark recessed lateral baffle chambers
    bm_cyl(bm, (-0.040, 0, 0.03), 0.024, 0.024, 0.024, segments=18, rot=(0, math.pi * 0.5, 0), mat_idx=0)
    bm_cyl(bm, (0.040, 0, 0.03), 0.024, 0.024, 0.024, segments=18, rot=(0, math.pi * 0.5, 0), mat_idx=0)
    for ox in (-0.018, 0.0, 0.018):
        bm_cyl(bm, (ox, 0, 0.03), 0.016, 0.016, 0.012, segments=16, rot=(0, math.pi * 0.5, 0), mat_idx=4)
        bm_box(bm, (ox + 0.009, 0, 0.03), (0.008, 0.046, 0.046), mat_idx=0)
    obj = add_bm_obj("IC42_Muzzle_Brake", bm, m, uv_scale=4.0)
    return export_fgh_package("IC42_Muzzle_Brake", "equipment", [obj])


def build_ic50_mechanic_gloves() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    # World/3P pair with reinforced knuckle seams AND articulated thumbs!
    for side in (-1, 1):
        ox = side * 0.115
        bm_box(bm, (ox, 0, 0.028), (0.095, 0.13, 0.042), bevel=0.012, mat_idx=4)
        bm_box(bm, (ox, 0.042, 0.050), (0.088, 0.028, 0.014), bevel=0.004, mat_idx=1)
        bm_box(bm, (ox, -0.095, 0.030), (0.088, 0.075, 0.044), bevel=0.01, mat_idx=4)
        for fi in range(4):
            fx = ox - 0.034 + fi * 0.022
            bm_cyl(bm, (fx, 0.095, 0.028), 0.010, 0.009, 0.068, segments=10, rot=(math.pi * 0.5, 0, 0), mat_idx=4)
        # Thumb
        bm_cyl(bm, (ox - side * 0.064, 0.028, 0.028), 0.012, 0.010, 0.058, segments=10, rot=(math.pi * 0.5, 0, side * 0.62), mat_idx=4)
    obj = add_bm_obj("IC50_Mechanic_Gloves", bm, m, uv_scale=3.0)
    return export_fgh_package("IC50_Mechanic_Gloves", "equipment", [obj])


def build_ic63_kiln_bell_k4() -> dict:
    clear_scene()
    m = _mats()
    bm = bmesh.new()
    # Signature Kiln Bell K4 heavy foundry coil-launcher with helical copper coils, brass bell muzzle, trigger/guard, sights & buttpad
    bm_box(bm, (0, 0, 0.12), (0.46, 0.082, 0.115), bevel=0.01, mat_idx=11)
    bm_cyl(bm, (0.34, 0, 0.12), 0.046, 0.046, 0.34, segments=20, rot=(0, math.pi * 0.5, 0), mat_idx=9)
    for ci in range(5):
        bm_torus(bm, (0.22 + ci * 0.062, 0, 0.12), 0.052, 0.011, major_seg=20, minor_seg=8, rot=(0, math.pi * 0.5, 0), mat_idx=9)
    bm_cyl(bm, (0.55, 0, 0.12), 0.044, 0.074, 0.14, segments=22, rot=(0, math.pi * 0.5, 0), mat_idx=2)
    bm_torus(bm, (0.618, 0, 0.12), 0.074, 0.008, major_seg=22, minor_seg=8, rot=(0, math.pi * 0.5, 0), mat_idx=2)
    # Stock + rubber buttpad + grip + trigger guard
    bm_box(bm, (-0.34, 0, 0.10), (0.28, 0.056, 0.105), bevel=0.01, mat_idx=3)
    bm_box(bm, (-0.49, 0, 0.10), (0.024, 0.058, 0.112), mat_idx=4)
    bm_box(bm, (-0.06, 0, 0.035), (0.052, 0.046, 0.12), rot=(0, -0.20, 0), mat_idx=4)
    bm_box(bm, (0.02, 0, 0.045), (0.074, 0.018, 0.010), mat_idx=0)
    bm_box(bm, (0.03, 0, 0.062), (0.014, 0.012, 0.028), rot=(0, -0.3, 0), mat_idx=2)
    bm_box(bm, (0.14, 0, 0.184), (0.024, 0.020, 0.024), mat_idx=0)
    obj = add_bm_obj("IC63_Kiln_Bell_K4", bm, m, uv_scale=2.5)
    return export_fgh_package("IC63_Kiln_Bell_K4", "equipment", [obj])


def generate_ic63_icon() -> dict:
    """2x supersampled shaded metallic matte icon for Kiln Bell K4 (1024 -> 512 LANCZOS)."""
    W = 1024
    im = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    # Subtle warm radial backing shadow
    shadow = Image.new("RGBA", (W, W), (0, 0, 0, 0))
    sd = ImageDraw.Draw(shadow)
    sd.ellipse([140, 620, 884, 710], fill=(18, 12, 10, 110))
    shadow = shadow.filter(ImageFilter.GaussianBlur(radius=22))
    im.alpha_composite(shadow)

    # Stock with wood grain highlight
    d.polygon([(220, 444), (92, 476), (92, 624), (224, 572)], fill=(122, 82, 48, 255), outline=(36, 20, 16, 255), width=8)
    d.polygon([(92, 476), (118, 470), (118, 616), (92, 624)], fill=(42, 40, 40, 255))
    d.line([(128, 496), (214, 470)], fill=(158, 112, 68, 255), width=10)
    # Grip & trigger guard
    d.polygon([(380, 566), (336, 730), (412, 730), (446, 566)], fill=(54, 48, 44, 255), outline=(28, 22, 20, 255), width=8)
    d.arc([436, 560, 526, 650], start=0, end=180, fill=(44, 42, 42, 255), width=10)
    d.line([(476, 566), (464, 614)], fill=(214, 168, 72, 255), width=10)
    # Oxide red receiver body with bevel highlight + rivets
    d.rounded_rectangle([188, 412, 622, 578], radius=24, fill=(148, 56, 44, 255), outline=(38, 20, 18, 255), width=10)
    d.rounded_rectangle([206, 428, 604, 466], radius=12, fill=(184, 82, 64, 255))
    d.rectangle([206, 536, 604, 562], fill=(104, 36, 28, 255))
    for rx in (242, 326, 502, 582):
        d.ellipse([rx - 9, 490, rx + 9, 508], fill=(208, 198, 184, 255), outline=(42, 28, 24, 255), width=4)
    # Top iron sight rail
    d.rectangle([396, 376, 456, 414], fill=(58, 56, 58, 255), outline=(28, 24, 24, 255), width=6)
    # Copper coil shroud with 6 wrapped wire striations
    d.rectangle([612, 434, 796, 558], fill=(178, 102, 54, 255), outline=(38, 20, 16, 255), width=10)
    for cx in range(628, 790, 26):
        d.rounded_rectangle([cx, 424, cx + 18, 568], radius=8, fill=(212, 132, 76, 255), outline=(68, 36, 20, 255), width=4)
        d.line([(cx + 6, 434), (cx + 6, 480)], fill=(246, 186, 128, 255), width=4)
    # Flared brass kiln bell muzzle with specular band
    d.polygon([(792, 434), (924, 366), (924, 626), (792, 558)], fill=(204, 158, 66, 255), outline=(44, 30, 16, 255), width=10)
    d.polygon([(804, 456), (912, 404), (912, 452), (804, 476)], fill=(244, 214, 134, 255))
    d.ellipse([904, 368, 938, 624], fill=(64, 44, 22, 255), outline=(44, 30, 16, 255), width=6)

    out = im.resize((512, 512), resample=Image.LANCZOS)
    p_out = ICON_OUT / "IC63_Kiln_Bell_K4_icon_512_matte.png"
    out.save(p_out)
    return {
        "asset_id": "IC63_Kiln_Bell_K4_icon_512_matte",
        "type": "icon_512_matte",
        "path": str(p_out.relative_to(REPO_ROOT)),
        "resolution": "512x512",
        "size_kb": round(p_out.stat().st_size / 1024.0, 2),
    }


def _blur_alpha_only(tile_rgb: tuple[int, int, int], alpha_mask: Image.Image, radius: float) -> Image.Image:
    """Blur alpha channel ONLY on a clean RGB field — completely eliminates dark-grey halo fringes."""
    a_blur = alpha_mask.filter(ImageFilter.GaussianBlur(radius=radius))
    arr_a = np.asarray(a_blur, dtype=np.uint8).copy()
    arr_a[:4, :] = 0
    arr_a[-4:, :] = 0
    arr_a[:, :4] = 0
    arr_a[:, -4:] = 0
    rgb = np.zeros((arr_a.shape[0], arr_a.shape[1], 3), dtype=np.uint8)
    rgb[:, :, 0] = tile_rgb[0]
    rgb[:, :, 1] = tile_rgb[1]
    rgb[:, :, 2] = tile_rgb[2]
    rgba = np.dstack([rgb, arr_a])
    return Image.fromarray(rgba, mode="RGBA")


def generate_vfx_flipbooks() -> List[dict]:
    """Generate 5 seamless-looping 1024x1024 4x4 RGBA flipbooks with zero dark halos and zero blank frames."""
    specs = [
        ("VFX_Bath_Steam_Curtain_4x4", "bath_steam"),
        ("VFX_Coolant_Steam_Sheet_4x4", "coolant_steam"),
        ("VFX_Slag_Ember_Glow_4x4", "slag_ember"),
        ("VFX_Phone_Ring_Pulse_4x4", "phone_pulse"),
        ("VFX_Paper_Ash_Float_4x4", "paper_ash"),
    ]
    out_records = []
    cell = 256
    for name, kind in specs:
        atlas = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
        seed_rng = np.random.default_rng(abs(hash(name)) & 0xFFFF)
        # Pre-seed seamless looping particle attributes so frames 0 & 15 stay full of motion!
        n_p = 14
        p_phase = seed_rng.uniform(0.0, 1.0, n_p)
        p_x = seed_rng.uniform(-44.0, 44.0, n_p)
        p_r = seed_rng.uniform(16.0, 32.0, n_p)
        p_j = seed_rng.uniform(-1.0, 1.0, n_p)

        for frame in range(16):
            t = frame / 16.0  # seamless cyclic [0, 1)
            cx, cy = (frame % 4) * cell, (frame // 4) * cell
            am = Image.new("L", (cell, cell), 0)
            d = ImageDraw.Draw(am)

            if kind in ("bath_steam", "coolant_steam"):
                col = (228, 240, 234) if kind == "bath_steam" else (210, 232, 244)
                for i in range(n_p):
                    ph = (t + p_phase[i]) % 1.0
                    ox = 128 + int(p_x[i] + math.sin(ph * math.pi * 2.0 + p_j[i] * 3.0) * 14.0)
                    oy = (182 - int(ph * 108.0)) if kind == "bath_steam" else (74 + int(ph * 108.0))
                    rr = int(p_r[i] * (0.72 + 0.55 * ph))
                    ox = max(28 + rr, min(228 - rr, ox))
                    oy = max(28 + rr, min(228 - rr, oy))
                    alpha = int(max(0, 138 * math.sin(ph * math.pi)))
                    d.ellipse([ox - rr, oy - rr, ox + rr, oy + rr], fill=alpha)
                tile = _blur_alpha_only(col, am, radius=10.5)
            elif kind == "slag_ember":
                for i in range(n_p):
                    ph = (t + p_phase[i]) % 1.0
                    ox = int(np.clip(128 + p_x[i] * 1.15 + math.sin(ph * 6.28 + i) * 10.0, 26, 230))
                    oy = int(np.clip(192 - ph * 128.0, 28, 224))
                    rr = int(4 + (i % 4) * 2)
                    alpha = int(max(0, 235 * math.sin(ph * math.pi)))
                    d.line([(ox, oy + rr * 2), (ox + int(p_j[i] * 4), oy - rr)], fill=alpha, width=max(3, rr))
                tile = _blur_alpha_only((255, 168, 56), am, radius=3.0)
            elif kind == "phone_pulse":
                for ring in range(2):
                    ph = (t + ring * 0.5) % 1.0
                    rad = int(20 + ph * 68)
                    alpha = int(max(0, 225 * (1.0 - ph * 0.72) * math.sin(min(1.0, ph * 3.0) * math.pi * 0.5)))
                    d.ellipse([128 - rad, 128 - rad, 128 + rad, 128 + rad], outline=alpha, width=8)
                d.ellipse([108, 108, 148, 148], fill=215)
                tile = _blur_alpha_only((252, 194, 72), am, radius=3.8)
            else:  # paper_ash
                for i in range(n_p):
                    ph = (t + p_phase[i]) % 1.0
                    ox = int(np.clip(128 + p_x[i] * 1.2 + math.sin(ph * 6.28 + i) * 14.0, 26, 230))
                    oy = int(np.clip(58 + ph * 140.0, 26, 230))
                    sz = 5 + (i % 6)
                    ang = ph * 6.28 + i
                    pts = [(ox + math.cos(ang + k * 1.57) * sz, oy + math.sin(ang + k * 1.57) * (sz * 0.65)) for k in range(4)]
                    alpha = int(max(0, 195 * math.sin(ph * math.pi)))
                    d.polygon(pts, fill=alpha)
                tile = _blur_alpha_only((236, 230, 218), am, radius=1.2)

            atlas.paste(tile, (cx, cy))
        p_out = VFX_OUT / f"{name}.png"
        atlas.save(p_out)
        rec = {
            "asset_id": name,
            "type": "vfx_flipbook",
            "path": str(p_out.relative_to(REPO_ROOT)),
            "resolution": "1024x1024",
            "grid": "4x4",
            "size_kb": round(p_out.stat().st_size / 1024.0, 2),
            "border_max_alpha": 0,
            "premultiplied_clean_rgb": True,
            "seamless_loop": True,
        }
        (VFX_OUT / f"{name}.stats.json").write_text(json.dumps(rec, indent=2))
        out_records.append(rec)
        print(f"[VFX] {name}: {rec['size_kb']} KB")
    return out_records


def main() -> None:
    eq = [
        build_ic40_low_optic(),
        build_ic48_quiet_soles(),
        build_ic58_coffee(),
        build_ic41_reflector(),
        build_ic55_paint_pot(),
        build_ic62_rainline_r18(),
        build_ic42_muzzle_brake(),
        build_ic50_mechanic_gloves(),
        build_ic63_kiln_bell_k4(),
    ]
    icon = generate_ic63_icon()
    vfx = generate_vfx_flipbooks()
    out = EXPORTS_14 / "equipment_vfx_manifest.json"
    out.write_text(json.dumps({"equipment": eq, "icons": [icon], "vfx_flipbooks": vfx}, indent=2))
    print(f"Equipment & VFX complete: {len(eq)} GLBs + 1 icon + {len(vfx)} flipbooks")


if __name__ == "__main__":
    main()
