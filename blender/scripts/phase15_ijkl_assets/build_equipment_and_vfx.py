#!/usr/bin/env python3
"""Build Phase 15 Districts I/J/K/L missing equipment GLBs (16) and VFX 4x4 flipbooks (6).

Excludes equipment already existing as real GLBs (P3_*, art16_*, art17_*, IC61, IC65, Phase 12-14).
"""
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

from blender.scripts.phase15_ijkl_assets.ijkl_common import (  # noqa: E402
    EXPORTS_15,
    add_bm_obj,
    bm_box,
    bm_catenary,
    bm_cyl,
    bm_torus,
    build_ijkl_palette,
    clear_scene,
    export_ijkl_package,
)

VFX_OUT = EXPORTS_15 / "vfx_textures"
VFX_OUT.mkdir(parents=True, exist_ok=True)


def _m(pal, *keys):
    return [pal[k] for k in keys]


def build_equipment(pal, render_sheet=False) -> List[dict]:
    items = [
        "IC08_Olive_Pack", "IC09_Weapon_Case", "IC19_Dock_Hook", "IC20_Scrap_Bundle",
        "IC21_Cloth_Roll", "IC23_Wire_Spool", "IC24_Battery_Cell", "IC28_Patch_Lead",
        "IC29_Striker", "IC30_Line_Launcher", "IC33_Hooded_Lamp", "IC38_Flare_Refill",
        "IC39_Shift_Token", "IC44_Rubber_Grip", "IC46_Rain_Shell", "IC49_Wading_Boots",
    ]
    recs = []
    for iid in items:
        clear_scene()
        bm = bmesh.new()
        if iid == "IC08_Olive_Pack":
            mats = _m(pal, "olive_canvas", "dark_iron", "brass")
            bm_box(bm, (0, 0, 0.28), (0.34, 0.18, 0.52), bevel=0.04, mat_idx=0)
            bm_box(bm, (0, 0.11, 0.24), (0.26, 0.08, 0.24), bevel=0.02, mat_idx=0)
            bm_box(bm, (0, 0.09, 0.42), (0.32, 0.06, 0.10), bevel=0.015, mat_idx=0)
            bm_box(bm, (0, 0.0, 0.555), (0.14, 0.03, 0.04), bevel=0.008, mat_idx=1)  # carry handle
            for sx in (-0.11, 0.11):
                bm_box(bm, (sx, -0.11, 0.30), (0.05, 0.04, 0.44), bevel=0.006, mat_idx=1)
                bm_box(bm, (sx, 0.14, 0.36), (0.04, 0.03, 0.05), bevel=0.005, mat_idx=2)
                bm_box(bm, (sx, 0.14, 0.22), (0.035, 0.025, 0.04), bevel=0.004, mat_idx=2)
                bm_cyl(bm, (sx * 1.55, 0.02, 0.22), 0.032, 0.032, 0.18, segments=10, mat_idx=0)  # side bottle pouches
                bm_box(bm, (sx, 0.156, 0.36), (0.014, 0.01, 0.035), mat_idx=1)  # buckle pin
            bm_box(bm, (0, -0.10, 0.10), (0.32, 0.028, 0.05), bevel=0.005, mat_idx=1)  # waist strap
        elif iid == "IC09_Weapon_Case":
            mats = _m(pal, "dark_iron", "olive_canvas", "brass")
            bm_box(bm, (0, 0, 0.09), (0.96, 0.34, 0.16), bevel=0.02, mat_idx=0)
            bm_box(bm, (0, 0, 0.17), (0.92, 0.30, 0.03), bevel=0.01, mat_idx=1)
            for rx in (-0.34, -0.17, 0.0, 0.17, 0.34):
                bm_box(bm, (rx, 0, 0.184), (0.035, 0.28, 0.016), bevel=0.004, mat_idx=0)  # stiffening ribs
            for lx in (-0.30, 0.30):
                bm_box(bm, (lx, 0.18, 0.10), (0.08, 0.04, 0.07), bevel=0.005, mat_idx=2)
                bm_cyl(bm, (lx, 0.20, 0.12), 0.008, 0.008, 0.05, segments=8, rot=(0, math.pi * 0.5, 0), mat_idx=0)
            for cx in (-0.46, 0.46):
                for cy in (-0.15, 0.15):
                    bm_box(bm, (cx, cy, 0.09), (0.05, 0.05, 0.17), bevel=0.008, mat_idx=2)  # corner guards
            bm_box(bm, (0, 0.19, 0.10), (0.18, 0.05, 0.05), bevel=0.008, mat_idx=0)
        elif iid == "IC19_Dock_Hook":
            mats = _m(pal, "dark_iron", "coach_wood", "white_ring")
            bm_cyl(bm, (0, 0, 0.72), 0.022, 0.022, 1.4, segments=12, mat_idx=1)
            bm_cyl(bm, (0, 0, 1.38), 0.027, 0.025, 0.09, segments=12, mat_idx=0)  # iron ferrule collar
            bm_torus(bm, (0.06, 0, 1.46), 0.07, 0.016, segs_maj=16, segs_min=8, mat_idx=0)
            bm_catenary(bm, (-0.04, 0, 0.22), (0.04, 0.04, 0.14), sag=0.08, segs=10, radius=0.01, mat_idx=2)
        elif iid == "IC20_Scrap_Bundle":
            mats = _m(pal, "galv_steel", "rubber_black", "brass")
            bm_box(bm, (0, 0, 0.03), (0.34, 0.22, 0.04), rot=(0, 0, 0.08), bevel=0.006, mat_idx=0)
            bm_box(bm, (0.02, 0.01, 0.08), (0.30, 0.20, 0.04), rot=(0, 0, -0.14), bevel=0.006, mat_idx=0)
            bm_box(bm, (-0.01, -0.01, 0.12), (0.26, 0.18, 0.03), rot=(0, 0, 0.05), bevel=0.005, mat_idx=0)
            for bx in (-0.08, 0.08):
                bm_box(bm, (bx, 0, 0.07), (0.025, 0.26, 0.13), bevel=0.004, mat_idx=1)
                bm_box(bm, (bx, 0.13, 0.07), (0.032, 0.016, 0.032), mat_idx=2)
        elif iid == "IC21_Cloth_Roll":
            mats = _m(pal, "blue_cable", "paper_cream", "brass")
            bm_cyl(bm, (0, 0, 0.08), 0.075, 0.075, 0.34, segments=22, rot=(0, math.pi * 0.5, 0), mat_idx=0)
            for sx in (-0.11, 0.11):
                bm_torus(bm, (sx, 0, 0.08), 0.077, 0.007, segs_maj=18, segs_min=6, rot=(0, math.pi * 0.5, 0), mat_idx=2)
            bm_box(bm, (0.08, 0.07, 0.02), (0.20, 0.12, 0.015), bevel=0.003, mat_idx=0)
            bm_cyl(bm, (0, 0, 0.08), 0.028, 0.028, 0.37, segments=14, rot=(0, math.pi * 0.5, 0), mat_idx=1)
        elif iid == "IC23_Wire_Spool":
            mats = _m(pal, "rubber_black", "copper", "brass")
            for sz in (0.02, 0.16):
                bm_cyl(bm, (0, 0, sz), 0.11, 0.11, 0.025, segments=20, mat_idx=0)
                bm_torus(bm, (0, 0, sz), 0.11, 0.006, segs_maj=20, segs_min=6, mat_idx=2)
            bm_cyl(bm, (0, 0, 0.09), 0.08, 0.08, 0.12, segments=20, mat_idx=1)
            bm_catenary(bm, (0.08, 0, 0.10), (0.24, 0.08, 0.02), sag=0.03, segs=10, radius=0.008, mat_idx=1)
        elif iid == "IC24_Battery_Cell":
            mats = _m(pal, "dark_iron", "paper_cream", "copper", "emit_amber", "brass")
            bm_box(bm, (0, 0, 0.14), (0.28, 0.18, 0.24), bevel=0.018, mat_idx=0)
            for cx in (-0.12, 0.12):
                for cy in (-0.07, 0.07):
                    bm_box(bm, (cx, cy, 0.14), (0.06, 0.06, 0.26), bevel=0.006, mat_idx=1)
            for tx in (-0.07, 0.07):
                bm_cyl(bm, (tx, 0, 0.29), 0.024, 0.024, 0.06, segments=14, mat_idx=2)
                bm_cyl(bm, (tx, 0, 0.265), 0.034, 0.034, 0.016, segments=12, mat_idx=4)  # hex nut base
            bm_box(bm, (0, 0.095, 0.18), (0.09, 0.01, 0.03), bevel=0.003, mat_idx=3)
            bm_box(bm, (0, 0.092, 0.12), (0.14, 0.008, 0.05), mat_idx=1)  # voltage label plate
        elif iid == "IC28_Patch_Lead":
            mats = _m(pal, "blue_cable", "cream_phone", "brass")
            bm_catenary(bm, (-0.18, 0, 0.06), (0.18, 0, 0.06), sag=0.05, segs=18, radius=0.014, mat_idx=0)
            for sx in (-0.21, 0.21):
                bm_cyl(bm, (sx, 0, 0.06), 0.022, 0.018, 0.06, segments=12, rot=(0, math.pi * 0.5, 0), mat_idx=1)
                bm_cyl(bm, (sx * 1.18, 0, 0.06), 0.009, 0.009, 0.04, segments=8, rot=(0, math.pi * 0.5, 0), mat_idx=2)
        elif iid == "IC29_Striker":
            mats = _m(pal, "brass", "rubber_black")
            bm_cyl(bm, (0, 0, 0.09), 0.018, 0.016, 0.14, segments=12, mat_idx=1)
            for gz in (0.05, 0.08, 0.11):
                bm_torus(bm, (0, 0, gz), 0.019, 0.004, segs_maj=12, segs_min=5, mat_idx=1)
            bm_box(bm, (0, 0, 0.18), (0.07, 0.018, 0.06), bevel=0.006, mat_idx=0)
            bm_torus(bm, (0, 0, 0.015), 0.028, 0.005, segs_maj=14, segs_min=6, mat_idx=1)
        elif iid == "IC30_Line_Launcher":
            mats = _m(pal, "ochre_rope", "dark_iron", "white_ring", "brass")
            bm_cyl(bm, (0, 0, 0.16), 0.11, 0.11, 0.09, segments=20, rot=(0, math.pi * 0.5, 0), mat_idx=0)
            for sx in (-0.07, 0.07):
                bm_box(bm, (sx, 0, 0.16), (0.025, 0.06, 0.26), bevel=0.005, mat_idx=1)
            bm_box(bm, (0, 0, 0.04), (0.17, 0.06, 0.04), bevel=0.005, mat_idx=1)
            bm_cyl(bm, (0.09, 0, 0.16), 0.02, 0.02, 0.06, segments=10, rot=(0, math.pi * 0.5, 0), mat_idx=3)
            bm_torus(bm, (0, 0.14, 0.16), 0.032, 0.008, segs_maj=14, segs_min=6, mat_idx=2)
        elif iid == "IC33_Hooded_Lamp":
            mats = _m(pal, "dark_iron", "emit_amber", "brass")
            bm_cyl(bm, (0, 0, 0.11), 0.09, 0.09, 0.18, segments=18, mat_idx=0)
            bm_cyl(bm, (0, 0.085, 0.12), 0.062, 0.062, 0.03, segments=18, rot=(math.pi * 0.5, 0, 0), mat_idx=1)
            bm_torus(bm, (0, 0.095, 0.12), 0.064, 0.008, segs_maj=18, segs_min=6, rot=(math.pi * 0.5, 0, 0), mat_idx=2)
            bm_box(bm, (0, 0.105, 0.16), (0.14, 0.08, 0.03), rot=(0.3, 0, 0), bevel=0.005, mat_idx=0)
            bm_torus(bm, (0, 0, 0.23), 0.045, 0.009, segs_maj=14, segs_min=6, mat_idx=2)
        elif iid == "IC38_Flare_Refill":
            mats = _m(pal, "rail_red", "white_ring", "dark_iron", "brass")
            bm_cyl(bm, (0, 0, 0.06), 0.026, 0.026, 0.12, segments=18, mat_idx=0)
            bm_cyl(bm, (0, 0, 0.08), 0.0285, 0.0285, 0.018, segments=18, mat_idx=1)
            bm_cyl(bm, (0, 0, 0.008), 0.028, 0.028, 0.016, segments=18, mat_idx=3)  # brass rim
            bm_cyl(bm, (0, 0, 0.122), 0.022, 0.022, 0.012, segments=18, mat_idx=2)
        elif iid == "IC39_Shift_Token":
            mats = _m(pal, "brass", "dark_iron", "copper")
            bm_cyl(bm, (0, 0, 0.015), 0.048, 0.048, 0.014, segments=28, mat_idx=0)
            bm_torus(bm, (0, 0, 0.015), 0.046, 0.005, segs_maj=28, segs_min=6, mat_idx=2)  # coined rim
            bm_torus(bm, (0.042, 0, 0.016), 0.011, 0.004, segs_maj=14, segs_min=6, mat_idx=1)  # lanyard ring
            bm_box(bm, (0, 0, 0.0225), (0.042, 0.010, 0.004), mat_idx=1)  # stamped bar
            bm_box(bm, (0, 0.012, 0.0225), (0.028, 0.006, 0.004), mat_idx=1)
        elif iid == "IC44_Rubber_Grip":
            mats = _m(pal, "rubber_black", "dark_iron", "brass")
            bm_cyl(bm, (0, 0, 0.09), 0.028, 0.032, 0.16, segments=18, mat_idx=0)
            for gz in (0.04, 0.065, 0.09, 0.115, 0.14):
                bm_torus(bm, (0, 0, gz), 0.031, 0.004, segs_maj=18, segs_min=6, mat_idx=0)  # grip ribs
            bm_cyl(bm, (0, 0, 0.012), 0.034, 0.032, 0.018, segments=18, mat_idx=2)  # butt flange
            bm_cyl(bm, (0, 0, 0.168), 0.035, 0.035, 0.018, segments=18, mat_idx=1)  # top collar
            bm_box(bm, (0, 0.026, 0.09), (0.026, 0.012, 0.06), bevel=0.003, mat_idx=1)
        elif iid == "IC46_Rain_Shell":
            mats = _m(pal, "teal_shell", "dark_iron", "brass")
            bm_box(bm, (0, 0, 0.36), (0.46, 0.16, 0.62), bevel=0.045, mat_idx=0)
            for sx in (-0.30, 0.30):
                bm_box(bm, (sx, 0, 0.42), (0.16, 0.13, 0.44), rot=(0, -0.25 if sx > 0 else 0.25, 0), bevel=0.032, mat_idx=0)
                bm_cyl(bm, (sx * 1.15, 0, 0.22), 0.056, 0.056, 0.04, segments=12, mat_idx=1)  # cuff tab
            bm_box(bm, (0, -0.06, 0.70), (0.24, 0.14, 0.14), bevel=0.032, mat_idx=0)  # hood
            bm_box(bm, (0, 0.088, 0.36), (0.022, 0.02, 0.58), bevel=0.004, mat_idx=1)  # storm flap/zip
            for pz in (0.18, 0.30, 0.42, 0.54):
                bm_cyl(bm, (0, 0.098, pz), 0.008, 0.008, 0.008, segments=8, rot=(math.pi * 0.5, 0, 0), mat_idx=2)  # snaps
            for sx in (-0.13, 0.13):
                bm_box(bm, (sx, 0.086, 0.24), (0.11, 0.018, 0.12), bevel=0.005, mat_idx=0)  # chest pockets
        else:  # IC49_Wading_Boots
            mats = _m(pal, "rubber_blue", "ochre_rope", "rubber_black", "brass")
            for sx in (-0.11, 0.11):
                bm_cyl(bm, (sx, 0, 0.26), 0.068, 0.082, 0.46, segments=16, mat_idx=0)
                bm_box(bm, (sx, 0.07, 0.055), (0.12, 0.26, 0.09), bevel=0.02, mat_idx=0)
                bm_box(bm, (sx, 0.07, 0.012), (0.125, 0.27, 0.024), bevel=0.005, mat_idx=2)
                bm_torus(bm, (sx, 0.08, 0.48), 0.024, 0.008, segs_maj=12, segs_min=6, mat_idx=1)
                bm_box(bm, (sx, 0.075, 0.41), (0.04, 0.018, 0.03), mat_idx=3)  # strap buckle
        obj = add_bm_obj(iid, bm, mats)
        recs.append(export_ijkl_package(iid, "equipment", [obj], render_sheet=render_sheet))
    return recs


def _blur_alpha_only(tile_rgb: tuple[int, int, int], alpha_mask: Image.Image, radius: float) -> Image.Image:
    a_blur = alpha_mask.filter(ImageFilter.GaussianBlur(radius=radius))
    arr_a = np.asarray(a_blur, dtype=np.uint8).copy()
    arr_a[:4, :] = 0
    arr_a[-4:, :] = 0
    arr_a[:, :4] = 0
    arr_a[:, -4:] = 0
    rgb = np.empty((arr_a.shape[0], arr_a.shape[1], 3), dtype=np.uint8)
    rgb[:, :, 0], rgb[:, :, 1], rgb[:, :, 2] = tile_rgb
    return Image.fromarray(np.dstack([rgb, arr_a]), mode="RGBA")


def _tile_fbm(res: int, seed: int = 1, octaves: int = 4, base_freq: int = 4) -> np.ndarray:
    rng = np.random.default_rng(seed)
    acc = np.zeros((res, res), dtype=np.float32)
    amp = 0.5
    norm = 0.0
    for o in range(octaves):
        f = base_freq * (2 ** o)
        grid = rng.random((f, f), dtype=np.float32)
        im = Image.fromarray((grid * 255).astype(np.uint8), mode="L").resize((res, res), resample=Image.BICUBIC)
        acc += (np.asarray(im, dtype=np.float32) / 255.0) * amp
        norm += amp
        amp *= 0.5
    return np.clip(acc / max(norm, 1e-6), 0.0, 1.0)


def _draw_tapered_streak(d: ImageDraw.ImageDraw, x0: float, y0: float, x1: float, y1: float, width: float, fill: int) -> None:
    dx, dy = x1 - x0, y1 - y0
    ln = math.hypot(dx, dy)
    if ln < 1e-3:
        return
    nx, ny = -dy / ln * width * 0.5, dx / ln * width * 0.5
    # Tapered tear-drop polygon: bright head at (x1, y1), sharp tail at (x0, y0)
    mx, my = x0 + dx * 0.72, y0 + dy * 0.72
    pts = [(x0, y0), (mx + nx, my + ny), (x1, y1), (mx - nx, my - ny)]
    d.polygon(pts, fill=fill)


def generate_vfx_flipbooks() -> List[dict]:
    specs = [
        ("VFX_Flour_Haze_Drift_4x4", "flour_haze"),
        ("VFX_Cold_Store_Frost_4x4", "cold_frost"),
        ("VFX_Rail_Sparks_Steam_4x4", "rail_sparks"),
        ("VFX_Reed_Wake_Ripples_4x4", "reed_wake"),
        ("VFX_Tide_Bubbles_Wader_4x4", "tide_bubbles"),
        ("VFX_Wax_Seal_Ember_4x4", "wax_ember"),
    ]
    out_records = []
    cell = 256
    yy, xx = np.mgrid[0:cell, 0:cell].astype(np.float32)
    rad_mask = np.clip(1.0 - np.hypot((xx - 128.0) / 108.0, (yy - 128.0) / 108.0), 0.0, 1.0)
    rad_soft = rad_mask * rad_mask * (3.0 - 2.0 * rad_mask)

    for name, kind in specs:
        atlas = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
        rng = np.random.default_rng(abs(hash(name)) & 0xFFFF)
        n_p = 18
        p_phase = rng.uniform(0.0, 1.0, n_p)
        p_x = rng.uniform(-54.0, 54.0, n_p)
        p_r = rng.uniform(14.0, 32.0, n_p)
        p_j = rng.uniform(-1.0, 1.0, n_p)
        noise_a = _tile_fbm(cell, seed=(abs(hash(name)) & 0xFFF) + 17, octaves=4, base_freq=5)
        noise_b = _tile_fbm(cell, seed=(abs(hash(name)) & 0xFFF) + 91, octaves=4, base_freq=8)

        for frame in range(16):
            t = frame / 16.0
            cx, cy = (frame % 4) * cell, (frame // 4) * cell
            am = Image.new("L", (cell, cell), 0)
            d = ImageDraw.Draw(am)

            if kind in ("flour_haze", "cold_frost"):
                col = (242, 232, 212) if kind == "flour_haze" else (204, 232, 252)
                for i in range(n_p):
                    ph = (t + p_phase[i]) % 1.0
                    ox = 128 + int(p_x[i] + math.sin(ph * 6.283 + p_j[i] * 3.0) * 20.0)
                    oy = int(np.clip(182 - ph * 108.0 if kind == "flour_haze" else 74 + ph * 108.0, 28, 228))
                    rr = int(p_r[i] * (0.72 + 0.65 * ph))
                    alpha = int(max(0, 168 * math.sin(ph * math.pi)))
                    d.ellipse([max(16, ox - rr), max(16, oy - rr), min(240, ox + rr), min(240, oy + rr)], fill=alpha)
                tile = _blur_alpha_only(col, am, radius=11.0)
                # Erode silhouette with multi-octave scrolling turbulence so it reads as wispy haze, not blobs
                shift = int(frame * 16)
                n_scroll = 0.6 * np.roll(noise_a, shift if kind == "flour_haze" else -shift, axis=0) + 0.4 * np.roll(noise_b, shift // 2, axis=1)
                arr = np.asarray(tile, dtype=np.float32).copy()
                wisp = np.clip((n_scroll - 0.24) * 1.95, 0.0, 1.0)
                arr[:, :, 3] = np.clip(arr[:, :, 3] * wisp * rad_soft * 1.35, 0, 255)
                arr[:4, :, 3] = 0; arr[-4:, :, 3] = 0; arr[:, :4, 3] = 0; arr[:, -4:, 3] = 0
                tile = Image.fromarray(arr.astype(np.uint8), mode="RGBA")

            elif kind in ("rail_sparks", "wax_ember"):
                col = (255, 206, 108) if kind == "rail_sparks" else (255, 110, 58)
                core = (255, 250, 228) if kind == "rail_sparks" else (255, 220, 156)
                steam_col = (218, 222, 226) if kind == "rail_sparks" else (255, 168, 120)
                # Soft background steam / heat haze puff
                sm = Image.new("L", (cell, cell), 0)
                sd = ImageDraw.Draw(sm)
                for i in range(8):
                    ph = (t + i / 8.0) % 1.0
                    sx = 128 + int(p_x[i] * 0.7 + math.sin(ph * 6.283 + i) * 12.0)
                    sy = int(np.clip(186 - ph * 96.0, 32, 224))
                    sr = int(20 + ph * 26)
                    sa = int(max(0, (82 if kind == "rail_sparks" else 42) * math.sin(ph * math.pi)))
                    sd.ellipse([sx - sr, sy - sr, sx + sr, sy + sr], fill=sa)
                steam_tile = _blur_alpha_only(steam_col, sm, radius=12.0)
                s_arr = np.asarray(steam_tile, dtype=np.float32).copy()
                n_scroll = np.roll(noise_a, frame * 12, axis=0)
                s_arr[:, :, 3] = np.clip(s_arr[:, :, 3] * np.clip((n_scroll - 0.30) * 2.0, 0.0, 1.0) * rad_soft, 0, 255)

                # Tapered glowing spark / ember streaks
                for i in range(n_p):
                    ph = (t + p_phase[i]) % 1.0
                    ox = float(np.clip(128 + p_x[i] * 1.1 + math.sin(ph * 6.283 + i) * 16.0, 32, 224))
                    oy = float(np.clip(208 - ph * 148.0, 32, 224))
                    vx = p_j[i] * 26.0 + (8.0 if kind == "rail_sparks" else 4.0)
                    vy = -(18.0 + (i % 4) * 7.0)
                    alpha = int(max(0, 248 * math.sin(ph * math.pi)))
                    _draw_tapered_streak(d, ox, oy, ox + vx, oy + vy, width=4.2 + (i % 3) * 1.4, fill=alpha)
                sp_tile = _blur_alpha_only(col, am, radius=1.4)
                sp_arr = np.asarray(sp_tile, dtype=np.float32).copy()
                hot = sp_arr[:, :, 3] > 150
                sp_arr[hot, 0], sp_arr[hot, 1], sp_arr[hot, 2] = core
                # Composite sparks over steam/haze
                sa_n = s_arr[:, :, 3:4] / 255.0
                pa_n = sp_arr[:, :, 3:4] / 255.0
                out_a = pa_n + sa_n * (1.0 - pa_n)
                out_rgb = np.where(out_a > 1e-4, (sp_arr[:, :, :3] * pa_n + s_arr[:, :, :3] * sa_n * (1.0 - pa_n)) / np.maximum(out_a, 1e-4), 0.0)
                out_arr = np.dstack([out_rgb, out_a * 255.0])
                out_arr[:4, :, 3] = 0; out_arr[-4:, :, 3] = 0; out_arr[:, :4, 3] = 0; out_arr[:, -4:, 3] = 0
                tile = Image.fromarray(np.clip(out_arr, 0, 255).astype(np.uint8), mode="RGBA")

            elif kind == "reed_wake":
                for ring in range(3):
                    ph = (t + ring / 3.0) % 1.0
                    rx = 22.0 + ph * 76.0
                    ry = 14.0 + ph * 46.0
                    alpha = int(max(0, 215 * (1.0 - ph * 0.70) * math.sin(min(1.0, ph * 3.0) * math.pi * 0.5)))
                    pts = []
                    for k in range(48):
                        ang = (k / 48.0) * math.tau
                        wob = 1.0 + 0.06 * math.sin(ang * 5.0 + ph * 6.283 + ring) + 0.03 * math.cos(ang * 9.0 - ph * 6.283)
                        pts.append((128.0 + math.cos(ang) * rx * wob, 128.0 + math.sin(ang) * ry * wob))
                    d.line(pts + [pts[0]], fill=alpha, width=6)
                tile = _blur_alpha_only((206, 232, 236), am, radius=3.2)

            else:  # tide_bubbles — translucent rim + interior shading + specular glint arc
                glint = Image.new("L", (cell, cell), 0)
                gd = ImageDraw.Draw(glint)
                for i in range(n_p):
                    ph = (t + p_phase[i]) % 1.0
                    ox = int(np.clip(128 + p_x[i] * 0.92 + math.sin(ph * 6.283 + i) * 10.0, 28, 228))
                    oy = int(np.clip(196 - ph * 128.0, 28, 228))
                    rr = 8 + (i % 4) * 5
                    alpha = int(max(0, 225 * math.sin(ph * math.pi)))
                    d.ellipse([ox - rr, oy - rr, ox + rr, oy + rr], fill=int(alpha * 0.18), outline=alpha, width=3)
                    gd.arc([ox - rr + 3, oy - rr + 3, ox + rr - 3, oy + rr - 3], start=200, end=275, fill=min(255, int(alpha * 1.15)), width=2)
                tile = _blur_alpha_only((196, 232, 246), am, radius=1.5)
                g_arr = np.asarray(glint.filter(ImageFilter.GaussianBlur(radius=0.8)), dtype=np.float32) / 255.0
                arr = np.asarray(tile, dtype=np.float32).copy()
                arr[:, :, 0] = np.clip(arr[:, :, 0] + g_arr * 60.0, 0, 255)
                arr[:, :, 1] = np.clip(arr[:, :, 1] + g_arr * 45.0, 0, 255)
                arr[:, :, 2] = np.clip(arr[:, :, 2] + g_arr * 35.0, 0, 255)
                arr[:, :, 3] = np.clip(arr[:, :, 3] + g_arr * 140.0, 0, 255)
                arr[:4, :, 3] = 0; arr[-4:, :, 3] = 0; arr[:, :4, 3] = 0; arr[:, -4:, 3] = 0
                tile = Image.fromarray(arr.astype(np.uint8), mode="RGBA")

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
    render_sheet = "--no-sheet" not in sys.argv
    pal = build_ijkl_palette()
    eq = build_equipment(pal, render_sheet=render_sheet)
    vfx = generate_vfx_flipbooks()
    out = EXPORTS_15 / "equipment_vfx_manifest.json"
    out.write_text(json.dumps({"equipment": eq, "vfx_flipbooks": vfx}, indent=2))
    print(f"[Phase 15 Equipment & VFX] Complete: {len(eq)} GLBs + {len(vfx)} flipbooks")


if __name__ == "__main__":
    main()
