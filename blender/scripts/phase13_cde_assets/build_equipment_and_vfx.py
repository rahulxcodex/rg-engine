#!/usr/bin/env python3
"""Build & export all 5 District C/D/E Equipment GLBs + 5 VFX 4x4 flipbook textures."""
from __future__ import annotations

import json
import math
import sys
from pathlib import Path
from typing import Dict, List

import bmesh
import bpy
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

REPO_ROOT = Path(__file__).resolve().parents[3]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from blender.scripts.phase13_cde_assets.cde_common import (  # noqa: E402
    _pick_mat,
    add_bm_obj,
    bm_box,
    bm_cyl,
    bm_strut,
    bm_torus,
    build_cde_palette,
    clear_scene,
    export_cde_package,
)

VFX_OUT = REPO_ROOT / "blender" / "exports" / "phase13_cde_assets" / "vfx_textures"
VFX_OUT.mkdir(parents=True, exist_ok=True)


def _mats(p: Dict[str, bpy.types.Material]):
    p = build_cde_palette()
    return [
        _pick_mat(p, "canvas_slate"),                        # 0: slate canvas
        _pick_mat(p, "rope_orange"),                         # 1: orange rope
        _pick_mat(p, "brass_clean", "brass_aged"),           # 2: clean tarnished brass rim
        _pick_mat(p, "rust_iron", "steel_dark"),             # 3: steel/silver clip
        _pick_mat(p, "paint_yellow"),                        # 4: clean painted safety yellow
        _pick_mat(p, "chalk_limestone"),                     # 5: chalk dust pouch
        _pick_mat(p, "wood_dark", "wood_aged"),              # 6: reinforced palm/leather
        _pick_mat(p, "glass_lens", "water_pool"),            # 7: clean survey lens glass
    ]


def build_ic32_descent_kit(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # 25 cm slate canvas bag, 3 orange rope turns, silver oval clip & conformed web belt + buckle
    bm_box(bm, (0, 0, 0.14), (0.25, 0.14, 0.28), bevel=0.025, mat_idx=0)
    bm_box(bm, (0, 0, 0.27), (0.26, 0.15, 0.05), bevel=0.015, mat_idx=0)
    for i in range(3):
        bm_torus(bm, (0.0, 0.088, 0.12 + i * 0.044), 0.088, 0.016, major_seg=22, minor_seg=8, rot=(math.pi * 0.5, 0, 0), mat_idx=1)
    bm_torus(bm, (0.145, 0.0, 0.20), 0.042, 0.008, major_seg=18, minor_seg=8, rot=(0, math.pi * 0.5, 0), mat_idx=3)
    # Conformed web belt wrapped around bag + steel buckle
    bm_box(bm, (0.0, 0.0, 0.14), (0.266, 0.156, 0.042), bevel=0.006, mat_idx=0)
    bm_box(bm, (0.0, -0.086, 0.14), (0.064, 0.018, 0.052), bevel=0.005, mat_idx=3)
    obj = add_bm_obj("IC32_Descent_Kit", bm, m, uv_scale=2.0)
    return export_cde_package("IC32_Descent_Kit", "equipment", [obj])


def build_ic36_door_brace(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # Exact collinear brace axis from grounded floor foot to upper door saddle
    from mathutils import Vector
    p_floor = Vector((0.36, 0.0, 0.045))
    p_mid = Vector((0.08, 0.0, 0.44))
    p_top = Vector((-0.34, 0.0, 0.88))
    # Outer yellow tubular sleeve (upper half)
    bm_strut(bm, p_mid, p_top, r=0.030, mat_idx=4)
    # Inner steel telescoping shaft (lower half, overlaps cleanly inside sleeve)
    bm_strut(bm, p_floor, p_mid.lerp(p_top, 0.18), r=0.022, mat_idx=3)
    # Welded steel locking collar & adjustment pin at overlap junction
    bm_strut(bm, p_mid.lerp(p_top, -0.05), p_mid.lerp(p_top, 0.08), r=0.038, mat_idx=3)
    bm_box(bm, (p_mid.x, 0.046, p_mid.z), (0.042, 0.048, 0.042), bevel=0.006, mat_idx=4)
    # Rubberized grounded floor foot + welded clevis knuckle
    bm_box(bm, (p_floor.x, 0.0, 0.025), (0.17, 0.12, 0.05), bevel=0.008, mat_idx=3)
    bm_box(bm, (p_floor.x, 0.0, 0.062), (0.075, 0.068, 0.052), bevel=0.006, mat_idx=3)
    # Top door-handle saddle fork welded directly onto p_top
    bm_box(bm, (p_top.x - 0.02, 0.0, p_top.z + 0.02), (0.14, 0.10, 0.055), rot=(0, -0.18, 0), bevel=0.008, mat_idx=3)
    bm_box(bm, (p_top.x - 0.06, -0.04, p_top.z + 0.055), (0.035, 0.025, 0.055), bevel=0.004, mat_idx=3)
    bm_box(bm, (p_top.x - 0.06, 0.04, p_top.z + 0.055), (0.035, 0.025, 0.055), bevel=0.004, mat_idx=3)
    obj = add_bm_obj("IC36_Door_Brace", bm, m, uv_scale=2.0)
    return export_cde_package("IC36_Door_Brace", "equipment", [obj])


def build_ic31_survey_lens(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # Clean brass rim, clear glass lens, crosshair & separate focus collar
    bm_torus(bm, (0, 0, 0.022), 0.065, 0.012, major_seg=28, minor_seg=12, mat_idx=2)
    bm_cyl(bm, (0, 0, 0.022), 0.056, 0.056, 0.012, segments=24, mat_idx=7)
    bm_box(bm, (0, 0, 0.030), (0.105, 0.0028, 0.0028), mat_idx=3)
    bm_box(bm, (0, 0, 0.030), (0.0028, 0.105, 0.0028), mat_idx=3)
    bm_torus(bm, (0, 0, 0.012), 0.072, 0.010, major_seg=28, minor_seg=10, mat_idx=3)
    bm_cyl(bm, (0, -0.11, 0.018), 0.014, 0.016, 0.14, segments=14, rot=(math.pi * 0.5, 0, 0), mat_idx=6)
    obj = add_bm_obj("IC31_Survey_Lens", bm, m, uv_scale=3.0)
    return export_cde_package("IC31_Survey_Lens", "equipment", [obj])


def build_ic51_climber_gloves(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # World/3P pair matching P2 V3 reinforced palm
    for side in (-1, 1):
        ox = side * 0.11
        bm_box(bm, (ox, 0, 0.03), (0.095, 0.13, 0.042), bevel=0.012, mat_idx=0)
        bm_box(bm, (ox, -0.005, 0.014), (0.082, 0.095, 0.014), bevel=0.005, mat_idx=6)
        bm_box(bm, (ox, -0.095, 0.032), (0.088, 0.075, 0.044), bevel=0.01, mat_idx=0)
        for fi in range(4):
            fx = ox - 0.034 + fi * 0.022
            bm_cyl(bm, (fx, 0.095, 0.03), 0.010, 0.009, 0.068, segments=8, rot=(math.pi * 0.5, 0, 0), mat_idx=6)
        bm_cyl(bm, (ox - side * 0.062, 0.028, 0.03), 0.011, 0.010, 0.056, segments=8, rot=(math.pi * 0.5, 0, side * 0.6), mat_idx=6)
    obj = add_bm_obj("IC51_Climber_Gloves", bm, m, uv_scale=3.0)
    return export_cde_package("IC51_Climber_Gloves", "equipment", [obj])


def build_ic53_chalk_pouch(p) -> dict:
    clear_scene()
    m = _mats(p)
    bm = bmesh.new()
    # Standalone chalk-dust pouch with drawstring collar
    bm_cyl(bm, (0, 0, 0.11), 0.075, 0.058, 0.19, segments=18, mat_idx=0)
    bm_torus(bm, (0, 0, 0.195), 0.062, 0.012, major_seg=20, minor_seg=8, mat_idx=1)
    bm_cyl(bm, (0, 0, 0.21), 0.054, 0.050, 0.02, segments=16, mat_idx=5)
    bm_box(bm, (0, -0.075, 0.16), (0.09, 0.025, 0.04), bevel=0.006, mat_idx=3)
    obj = add_bm_obj("IC53_Chalk_Pouch", bm, m, uv_scale=3.0)
    return export_cde_package("IC53_Chalk_Pouch", "equipment", [obj])


def generate_vfx_flipbooks() -> List[dict]:
    """Generate 5 clean 1024x1024 4x4 RGBA flipbook atlases with zero-alpha borders."""
    specs = [
        ("VFX_Lake_Shore_Ripples_4x4", "ripple"),
        ("VFX_Dam_Spillway_Mist_4x4", "mist"),
        ("VFX_Choir_Warning_Pulse_4x4", "pulse"),
        ("VFX_Chalk_Dust_Cloud_4x4", "dust"),
        ("VFX_Sump_Water_Bands_4x4", "bands"),
    ]
    out_records = []
    cell = 256
    for name, kind in specs:
        atlas = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
        rng = np.random.default_rng(hash(name) & 0xFFFF)
        for frame in range(16):
            t = frame / 15.0
            cx, cy = (frame % 4) * cell, (frame // 4) * cell
            tile = Image.new("RGBA", (cell, cell), (0, 0, 0, 0))
            d = ImageDraw.Draw(tile)
            if kind == "ripple":
                for ring in range(3):
                    phase = (t + ring * 0.33) % 1.0
                    rad = 18.0 + phase * 88.0
                    alpha = int(max(0, 200 * (1.0 - phase * 0.78) * math.sin(phase * math.pi)))
                    pts = []
                    for s in range(37):
                        ang = (s / 36.0) * math.pi * 2.0
                        wobble = math.sin(ang * 5.0 + t * 6.28 + ring * 2.1) * (4.0 + phase * 3.5) + float(rng.normal(0, 1.4))
                        pts.append((128 + math.cos(ang) * (rad + wobble), 128 + math.sin(ang) * (rad + wobble)))
                    d.line(pts, fill=(196, 236, 242, alpha), width=max(2, int(8 * (1.0 - phase * 0.6))))
                tile = tile.filter(ImageFilter.GaussianBlur(radius=2.2))
            elif kind == "mist":
                for _ in range(9):
                    ox = 128 + int(rng.normal(0, 26 + t * 28))
                    oy = 152 - int(t * 62) + int(rng.normal(0, 20))
                    rr = int(28 + rng.uniform(0, 24) + t * 18)
                    alpha = int(max(18, 125 * (0.35 + 0.65 * math.sin(t * math.pi))))
                    d.ellipse([ox - rr, oy - rr, ox + rr, oy + rr], fill=(224, 238, 244, alpha))
                tile = tile.filter(ImageFilter.GaussianBlur(radius=9))
            elif kind == "pulse":
                rad = int(24 + t * 78)
                alpha = int(max(24, 225 * (1.0 - t * 0.72)))
                col_core = (255, 118, 72, alpha) if frame % 2 == 0 else (255, 200, 74, alpha)
                col_halo = (232, 48, 36, int(alpha * 0.45)) if frame % 2 == 0 else (238, 152, 32, int(alpha * 0.45))
                d.ellipse([128 - rad - 10, 128 - rad - 10, 128 + rad + 10, 128 + rad + 10], outline=col_halo, width=18)
                d.ellipse([128 - rad, 128 - rad, 128 + rad, 128 + rad], outline=col_core, width=8)
                d.ellipse([128 - 22, 128 - 22, 128 + 22, 128 + 22], fill=(255, 224, 168, int(alpha * 0.75)))
                tile = tile.filter(ImageFilter.GaussianBlur(radius=4.5))
            elif kind == "dust":
                for _ in range(11):
                    ox = 128 + int(rng.normal(0, 28 + t * 34))
                    oy = 128 + int(rng.normal(0, 24 + t * 24))
                    rr = int(24 + rng.uniform(0, 28) + t * 16)
                    alpha = int(max(20, 145 * (0.35 + 0.65 * math.sin(t * math.pi))))
                    d.ellipse([ox - rr, oy - rr, ox + rr, oy + rr], fill=(242, 240, 234, alpha))
                tile = tile.filter(ImageFilter.GaussianBlur(radius=8))
            elif kind == "bands":
                for b in range(4):
                    bx = 42 + b * 52
                    by = int(((t * 1.4 + b * 0.25) % 1.0) * 190) + 12
                    bh = 56
                    alpha = int(max(0, 175 * math.sin(min(1.0, (by / 220.0)) * math.pi)))
                    d.rounded_rectangle([bx, by, bx + 24, min(244, by + bh)], radius=10, fill=(134, 198, 218, alpha))
                tile = tile.filter(ImageFilter.GaussianBlur(radius=4))
            # Enforce zero-alpha border (4 px margin)
            arr = np.array(tile)
            arr[:4, :, 3] = 0
            arr[-4:, :, 3] = 0
            arr[:, :4, 3] = 0
            arr[:, -4:, 3] = 0
            atlas.paste(Image.fromarray(arr, mode="RGBA"), (cx, cy))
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
        }
        (VFX_OUT / f"{name}.stats.json").write_text(json.dumps(rec, indent=2))
        out_records.append(rec)
        print(f"[VFX] {name}: {rec['size_kb']} KB")
    return out_records


def main() -> None:
    p = build_cde_palette()
    eq = [
        build_ic32_descent_kit(p),
        build_ic36_door_brace(p),
        build_ic31_survey_lens(p),
        build_ic51_climber_gloves(p),
        build_ic53_chalk_pouch(p),
    ]
    vfx = generate_vfx_flipbooks()
    out = REPO_ROOT / "blender" / "exports" / "phase13_cde_assets" / "equipment_vfx_manifest.json"
    out.write_text(json.dumps({"equipment": eq, "vfx_flipbooks": vfx}, indent=2))
    print(f"Equipment & VFX complete: {len(eq)} GLBs + {len(vfx)} flipbooks")


if __name__ == "__main__":
    main()
