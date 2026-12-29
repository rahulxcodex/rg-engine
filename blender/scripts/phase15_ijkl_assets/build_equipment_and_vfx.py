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
            for sx in (-0.11, 0.11):
                bm_box(bm, (sx, -0.11, 0.30), (0.05, 0.04, 0.44), mat_idx=1)
                bm_box(bm, (sx, 0.14, 0.36), (0.04, 0.03, 0.05), mat_idx=2)
        elif iid == "IC09_Weapon_Case":
            mats = _m(pal, "dark_iron", "olive_canvas", "brass")
            bm_box(bm, (0, 0, 0.09), (0.96, 0.34, 0.16), bevel=0.02, mat_idx=0)
            bm_box(bm, (0, 0, 0.17), (0.92, 0.30, 0.03), bevel=0.01, mat_idx=1)
            for lx in (-0.30, 0.30):
                bm_box(bm, (lx, 0.18, 0.10), (0.08, 0.04, 0.07), mat_idx=2)
            bm_box(bm, (0, 0.19, 0.10), (0.18, 0.05, 0.05), mat_idx=0)
        elif iid == "IC19_Dock_Hook":
            mats = _m(pal, "dark_iron", "coach_wood", "white_ring")
            bm_cyl(bm, (0, 0, 0.72), 0.022, 0.022, 1.4, segments=10, mat_idx=1)
            bm_torus(bm, (0.06, 0, 1.46), 0.07, 0.016, segs_maj=14, segs_min=6, mat_idx=0)
            bm_catenary(bm, (-0.04, 0, 0.22), (0.04, 0.04, 0.14), sag=0.08, segs=8, radius=0.01, mat_idx=2)
        elif iid == "IC20_Scrap_Bundle":
            mats = _m(pal, "galv_steel", "rubber_black")
            bm_box(bm, (0, 0, 0.03), (0.34, 0.22, 0.04), rot=(0, 0, 0.08), bevel=0.006, mat_idx=0)
            bm_box(bm, (0.02, 0.01, 0.08), (0.30, 0.20, 0.04), rot=(0, 0, -0.14), bevel=0.006, mat_idx=0)
            for bx in (-0.08, 0.08):
                bm_box(bm, (bx, 0, 0.06), (0.025, 0.26, 0.11), mat_idx=1)
        elif iid == "IC21_Cloth_Roll":
            mats = _m(pal, "blue_cable", "paper_cream")
            bm_cyl(bm, (0, 0, 0.08), 0.075, 0.075, 0.34, segments=18, rot=(0, math.pi * 0.5, 0), mat_idx=0)
            bm_box(bm, (0.08, 0.07, 0.02), (0.20, 0.12, 0.015), mat_idx=0)
            bm_cyl(bm, (0, 0, 0.08), 0.025, 0.025, 0.36, segments=10, rot=(0, math.pi * 0.5, 0), mat_idx=1)
        elif iid == "IC23_Wire_Spool":
            mats = _m(pal, "rubber_black", "copper")
            for sz in (0.02, 0.16):
                bm_cyl(bm, (0, 0, sz), 0.11, 0.11, 0.025, segments=18, mat_idx=0)
            bm_cyl(bm, (0, 0, 0.09), 0.08, 0.08, 0.12, segments=18, mat_idx=1)
            bm_catenary(bm, (0.08, 0, 0.10), (0.24, 0.08, 0.02), sag=0.03, segs=10, radius=0.008, mat_idx=1)
        elif iid == "IC24_Battery_Cell":
            mats = _m(pal, "dark_iron", "paper_cream", "copper", "emit_amber")
            bm_box(bm, (0, 0, 0.14), (0.28, 0.18, 0.24), bevel=0.018, mat_idx=0)
            for cx in (-0.12, 0.12):
                for cy in (-0.07, 0.07):
                    bm_box(bm, (cx, cy, 0.14), (0.06, 0.06, 0.26), mat_idx=1)
            for tx in (-0.07, 0.07):
                bm_cyl(bm, (tx, 0, 0.29), 0.024, 0.024, 0.06, segments=12, mat_idx=2)
            bm_box(bm, (0, 0.095, 0.18), (0.09, 0.01, 0.03), mat_idx=3)
        elif iid == "IC28_Patch_Lead":
            mats = _m(pal, "blue_cable", "cream_phone", "brass")
            bm_catenary(bm, (-0.18, 0, 0.06), (0.18, 0, 0.06), sag=0.05, segs=18, radius=0.014, mat_idx=0)
            for sx in (-0.21, 0.21):
                bm_cyl(bm, (sx, 0, 0.06), 0.022, 0.018, 0.06, segments=12, rot=(0, math.pi * 0.5, 0), mat_idx=1)
                bm_cyl(bm, (sx * 1.18, 0, 0.06), 0.009, 0.009, 0.04, segments=8, rot=(0, math.pi * 0.5, 0), mat_idx=2)
        elif iid == "IC29_Striker":
            mats = _m(pal, "brass", "rubber_black")
            bm_cyl(bm, (0, 0, 0.09), 0.018, 0.016, 0.14, segments=10, mat_idx=1)
            bm_box(bm, (0, 0, 0.18), (0.07, 0.018, 0.06), bevel=0.006, mat_idx=0)
            bm_torus(bm, (0, 0, 0.015), 0.028, 0.005, segs_maj=12, segs_min=6, mat_idx=1)
        elif iid == "IC30_Line_Launcher":
            mats = _m(pal, "ochre_rope", "dark_iron", "white_ring")
            bm_cyl(bm, (0, 0, 0.16), 0.11, 0.11, 0.09, segments=18, rot=(0, math.pi * 0.5, 0), mat_idx=0)
            for sx in (-0.07, 0.07):
                bm_box(bm, (sx, 0, 0.16), (0.025, 0.06, 0.26), mat_idx=1)
            bm_box(bm, (0, 0, 0.04), (0.17, 0.06, 0.04), mat_idx=1)
            bm_torus(bm, (0, 0.14, 0.16), 0.032, 0.008, segs_maj=12, segs_min=6, mat_idx=2)
        elif iid == "IC33_Hooded_Lamp":
            mats = _m(pal, "dark_iron", "emit_amber", "brass")
            bm_cyl(bm, (0, 0, 0.11), 0.09, 0.09, 0.18, segments=16, mat_idx=0)
            bm_cyl(bm, (0, 0.085, 0.12), 0.062, 0.062, 0.03, segments=16, rot=(math.pi * 0.5, 0, 0), mat_idx=1)
            bm_box(bm, (0, 0.105, 0.16), (0.14, 0.08, 0.03), rot=(0.3, 0, 0), mat_idx=0)
            bm_torus(bm, (0, 0, 0.23), 0.045, 0.009, segs_maj=12, segs_min=6, mat_idx=2)
        elif iid == "IC38_Flare_Refill":
            mats = _m(pal, "rail_red", "white_ring", "dark_iron")
            bm_cyl(bm, (0, 0, 0.06), 0.026, 0.026, 0.12, segments=16, mat_idx=0)
            bm_cyl(bm, (0, 0, 0.08), 0.0285, 0.0285, 0.018, segments=16, mat_idx=1)
            bm_cyl(bm, (0, 0, 0.122), 0.022, 0.022, 0.012, segments=16, mat_idx=2)
        elif iid == "IC39_Shift_Token":
            mats = _m(pal, "brass", "dark_iron")
            bm_cyl(bm, (0, 0, 0.015), 0.048, 0.048, 0.014, segments=22, mat_idx=0)
            bm_box(bm, (0.04, 0, 0.016), (0.024, 0.022, 0.018), mat_idx=1)
        elif iid == "IC44_Rubber_Grip":
            mats = _m(pal, "rubber_black", "dark_iron")
            bm_cyl(bm, (0, 0, 0.09), 0.028, 0.032, 0.16, segments=14, mat_idx=0)
            bm_box(bm, (0, 0.026, 0.09), (0.026, 0.012, 0.06), mat_idx=1)
        elif iid == "IC46_Rain_Shell":
            mats = _m(pal, "teal_shell", "dark_iron")
            bm_box(bm, (0, 0, 0.36), (0.46, 0.16, 0.62), bevel=0.04, mat_idx=0)
            for sx in (-0.30, 0.30):
                bm_box(bm, (sx, 0, 0.42), (0.16, 0.13, 0.44), rot=(0, -0.25 if sx > 0 else 0.25, 0), bevel=0.03, mat_idx=0)
            bm_box(bm, (0, -0.06, 0.70), (0.24, 0.14, 0.14), bevel=0.03, mat_idx=0)
            bm_box(bm, (0, 0.088, 0.36), (0.02, 0.02, 0.56), mat_idx=1)
        else:  # IC49_Wading_Boots
            mats = _m(pal, "rubber_blue", "ochre_rope", "rubber_black")
            for sx in (-0.11, 0.11):
                bm_cyl(bm, (sx, 0, 0.26), 0.068, 0.082, 0.46, segments=14, mat_idx=0)
                bm_box(bm, (sx, 0.07, 0.055), (0.12, 0.26, 0.09), bevel=0.02, mat_idx=0)
                bm_box(bm, (sx, 0.07, 0.012), (0.125, 0.27, 0.024), mat_idx=2)
                bm_torus(bm, (sx, 0.08, 0.48), 0.024, 0.008, segs_maj=10, segs_min=5, mat_idx=1)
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
    for name, kind in specs:
        atlas = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
        rng = np.random.default_rng(abs(hash(name)) & 0xFFFF)
        n_p = 14
        p_phase = rng.uniform(0.0, 1.0, n_p)
        p_x = rng.uniform(-46.0, 46.0, n_p)
        p_r = rng.uniform(12.0, 28.0, n_p)
        p_j = rng.uniform(-1.0, 1.0, n_p)

        for frame in range(16):
            t = frame / 16.0
            cx, cy = (frame % 4) * cell, (frame // 4) * cell
            am = Image.new("L", (cell, cell), 0)
            d = ImageDraw.Draw(am)

            if kind in ("flour_haze", "cold_frost"):
                col = (242, 232, 212) if kind == "flour_haze" else (208, 234, 250)
                for i in range(n_p):
                    ph = (t + p_phase[i]) % 1.0
                    ox = 128 + int(p_x[i] + math.sin(ph * 6.283 + p_j[i] * 3.0) * 18.0)
                    oy = int(np.clip(176 - ph * 96.0 if kind == "flour_haze" else 82 + ph * 96.0, 32, 224))
                    rr = int(p_r[i] * (0.7 + 0.5 * ph))
                    alpha = int(max(0, 134 * math.sin(ph * math.pi)))
                    d.ellipse([max(20, ox - rr), max(20, oy - rr), min(236, ox + rr), min(236, oy + rr)], fill=alpha)
                tile = _blur_alpha_only(col, am, radius=10.0)
            elif kind in ("rail_sparks", "wax_ember"):
                col = (255, 212, 118) if kind == "rail_sparks" else (255, 118, 68)
                core = (255, 248, 220) if kind == "rail_sparks" else (255, 214, 152)
                for i in range(n_p):
                    ph = (t + p_phase[i]) % 1.0
                    ox = int(np.clip(128 + p_x[i] * 1.15 + math.sin(ph * 6.283 + i) * 14.0, 28, 228))
                    oy = int(np.clip(204 - ph * 142.0, 28, 224))
                    vx = int(p_j[i] * 18.0 + (6 if kind == "rail_sparks" else 3))
                    vy = -int(14 + (i % 4) * 5)
                    alpha = int(max(0, 240 * math.sin(ph * math.pi)))
                    d.line([(ox, oy), (ox + vx, oy + vy)], fill=alpha, width=2 + (i % 2))
                    d.ellipse([ox + vx - 2, oy + vy - 2, ox + vx + 2, oy + vy + 2], fill=min(255, int(alpha * 1.1)))
                tile = _blur_alpha_only(col, am, radius=1.8)
                # Blend subtle hot white-yellow core dot into RGB where alpha peaks
                arr = np.asarray(tile, dtype=np.uint8).copy()
                hot = arr[:, :, 3] > 170
                arr[hot, 0] = core[0]
                arr[hot, 1] = core[1]
                arr[hot, 2] = core[2]
                tile = Image.fromarray(arr, mode="RGBA")
            elif kind == "reed_wake":
                for ring in range(3):
                    ph = (t + ring / 3.0) % 1.0
                    rx = int(20 + ph * 76)
                    ry = int(12 + ph * 46)
                    alpha = int(max(0, 210 * (1.0 - ph * 0.72) * math.sin(min(1.0, ph * 3.0) * math.pi * 0.5)))
                    d.ellipse([128 - rx, 128 - ry, 128 + rx, 128 + ry], outline=alpha, width=7)
                tile = _blur_alpha_only((206, 232, 234), am, radius=3.5)
            else:  # tide_bubbles
                for i in range(n_p):
                    ph = (t + p_phase[i]) % 1.0
                    ox = int(np.clip(128 + p_x[i] * 0.9 + math.sin(ph * 6.283 + i) * 9.0, 32, 224))
                    oy = int(np.clip(190 - ph * 120.0, 32, 220))
                    rr = 8 + (i % 4) * 4
                    alpha = int(max(0, 215 * math.sin(ph * math.pi)))
                    d.ellipse([ox - rr, oy - rr, ox + rr, oy + rr], outline=alpha, width=4)
                tile = _blur_alpha_only((214, 240, 248), am, radius=2.2)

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
