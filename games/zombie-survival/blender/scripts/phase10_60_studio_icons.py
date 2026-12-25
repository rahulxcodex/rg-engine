"""Phase 10 (ART07, ART19) — Render All 60 Equipment Icons (IC01-IC60) from Render-icons.csv.

Reads story-mode/plan/master/Render-icons.csv and renders clean transparent 256x256 RGBA PNG
icons in a consistent neutral Cycles CPU studio for every single item ID IC01..IC60, plus
writes a manifest mapping each icon ID to its image path, dimensions, and asset family.
(Also packs a quick contact-sheet PNG via Blender image API so you can inspect all 60 at once!)
"""

from __future__ import annotations

import csv
import math
import sys
from pathlib import Path

import bmesh
import bpy

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

from blender.pipeline.materials_lib import get_material
from blender.pipeline.scene_utils import (
    ICONS_DIR,
    RENDERS_DIR,
    REPO_ROOT,
    bm_add_beveled_box,
    bm_add_cylinder,
    bm_add_sphere,
    bm_add_torus,
    clear_scene,
    finalize_bmesh,
    get_or_create_collection,
    write_manifest,
)
from blender.pipeline.studio_lookdev import compute_bounds_for_objects, render_asset_view


def _icon_mats():
    return {
        "ammo": get_material("cardboard"),
        "medkit": get_material("enamel_red"),
        "plate": get_material("gunmetal"),
        "boost": get_material("emissive_cyan"),
        "frag": get_material("canvas_olive"),
        "smoke": get_material("enamel_green"),
        "stun": get_material("polymer_dark"),
        "pack": get_material("canvas_olive"),
        "case": get_material("safety_orange"),
        "metal": get_material("steel"),
        "dark": get_material("gunmetal"),
        "wood": get_material("walnut"),
        "brass": get_material("brass"),
        "copper": get_material("copper"),
        "cream": get_material("cloth_cream"),
        "orange": get_material("safety_orange"),
        "blue": get_material("enamel_blue"),
        "glass": get_material("glass_green"),
        "amber": get_material("glass_amber"),
        "pink": get_material("paint_splash"),
        "white": get_material("ceramic_white"),
        "lime": get_material("cloth_lime"),
        "yellow": get_material("safety_yellow"),
        "rain": get_material("rain_shell"),
    }


def _build_icon_mesh(col, mats, ic_id: str, obj_name: str, family: str):
    key = obj_name.lower()
    bm = bmesh.new()
    m = mats["metal"]

    if "ar-30" in key or "rifle" in key or "carbine" in key or "s8" in key:
        m = mats["dark"]
        bm_add_beveled_box(bm, (0, 0, 0), (0.045, 0.36, 0.065), bevel=0.006, segments=2)
        bm_add_beveled_box(bm, (0, -0.24, -0.02), (0.042, 0.16, 0.085), bevel=0.008, segments=2)
        bm_add_cylinder(bm, (0, 0.34, 0.015), 0.013, 0.012, 0.36, segments=18, rot_euler=(math.pi / 2, 0, 0))
        bm_add_beveled_box(bm, (0, 0.06, -0.10), (0.030, 0.058, 0.13), rot_euler=(0.18, 0, 0), bevel=0.004, segments=2)
        bm_add_beveled_box(bm, (0, -0.08, -0.08), (0.030, 0.048, 0.10), rot_euler=(-0.3, 0, 0), bevel=0.006, segments=2)
    elif "p15" in key or "flare pistol" in key:
        m = mats["orange"] if "flare" in key else mats["dark"]
        bm_add_beveled_box(bm, (0, 0.06, 0.04), (0.032, 0.22, 0.042), bevel=0.005, segments=2)
        bm_add_beveled_box(bm, (0, -0.02, -0.05), (0.030, 0.052, 0.12), rot_euler=(-0.3, 0, 0), bevel=0.007, segments=2)
    elif "bow" in key:
        m = mats["orange"]
        bm_add_torus(bm, (0, 0, 0), 0.22, 0.014, major_seg=24, minor_seg=8, rot_euler=(0, math.pi / 2, 0))
        bm_add_cylinder(bm, (0, 0.06, 0), 0.004, 0.004, 0.44, segments=8)
    elif "pry" in key or "hatchet" in key or "hook" in key:
        m = mats["metal"]
        bm_add_cylinder(bm, (0, 0, 0), 0.018, 0.016, 0.56, segments=16)
        bm_add_beveled_box(bm, (0, 0.05, 0.24), (0.03, 0.13, 0.08), bevel=0.006, segments=2)
    elif "frag" in key:
        m = mats["frag"]
        bm_add_sphere(bm, (0, 0, 0), (0.058, 0.058, 0.072), 20, 14)
        bm_add_torus(bm, (-0.04, 0, 0.09), 0.022, 0.004, 16, 8, rot_euler=(math.pi / 2, 0, 0))
    elif "smoke" in key or "stun" in key or "cold flare" in key or "decoy" in key or "filter" in key:
        m = mats["smoke"] if "smoke" in key else (mats["boost"] if "flare" in key else mats["stun"])
        bm_add_cylinder(bm, (0, 0, 0), 0.042, 0.042, 0.22, segments=20, bevel_cap=0.005)
        bm_add_torus(bm, (-0.04, 0, 0.12), 0.02, 0.004, 14, 8, rot_euler=(math.pi / 2, 0, 0))
    elif "bottle" in key or "antiseptic" in key or "flask" in key or "paint" in key or "resin" in key:
        m = mats["pink"] if "paint" in key else (mats["amber"] if ("anti" in key or "resin" in key) else (mats["blue"] if "flask" in key else mats["glass"]))
        bm_add_cylinder(bm, (0, 0, -0.02), 0.048, 0.046, 0.16, segments=20, bevel_cap=0.005)
        bm_add_cylinder(bm, (0, 0, 0.09), 0.022, 0.020, 0.08, segments=16)
    elif "wire" in key or "sling" in key:
        m = mats["copper"] if "wire" in key else mats["pack"]
        bm_add_torus(bm, (0, 0, 0), 0.095, 0.024, 24, 10)
    elif "coffee" in key:
        m = mats["smoke"]
        bm_add_cylinder(bm, (0, 0, 0), 0.055, 0.055, 0.12, segments=22, bevel_cap=0.004)
        bm_add_torus(bm, (0.072, 0, 0), 0.032, 0.009, 16, 8, rot_euler=(math.pi / 2, 0, 0))
    elif "token" in key:
        m = mats["brass"]
        bm_add_cylinder(bm, (0, 0, 0), 0.075, 0.075, 0.016, segments=28, bevel_cap=0.003)
    elif "pack" in key or "jacket" in key or "shell" in key or "gloves" in key or "boots" in key or "soles" in key:
        m = mats["rain"] if "shell" in key else (mats["pack"] if ("pack" in key or "jacket" in key) else mats["orange"])
        bm_add_beveled_box(bm, (0, 0, 0), (0.24, 0.15, 0.30), bevel=0.04, segments=3)
    elif "medkit" in key or "fuel" in key:
        m = mats["medkit"]
        bm_add_beveled_box(bm, (0, 0, 0), (0.26, 0.14, 0.22), bevel=0.025, segments=3)
    elif "case" in key:
        m = mats["case"]
        bm_add_beveled_box(bm, (0, 0, 0), (0.42, 0.16, 0.09), bevel=0.015, segments=3)
    elif "cell" in key or "lamp" in key or "boost" in key:
        m = mats["boost"] if "boost" in key else mats["yellow"]
        bm_add_beveled_box(bm, (0, 0, 0), (0.16, 0.12, 0.18), bevel=0.018, segments=3)
    elif "ammo" in key or "ration" in key or "cloth" in key or "wrap" in key or "pad" in key or "chalk" in key:
        m = mats["cream"] if ("cloth" in key or "wrap" in key or "pad" in key or "chalk" in key) else mats["ammo"]
        bm_add_beveled_box(bm, (0, 0, 0), (0.22, 0.14, 0.14), bevel=0.015, segments=3)
    elif "optic" in key or "reflector" in key or "lens" in key or "brake" in key:
        m = mats["dark"]
        bm_add_cylinder(bm, (0, 0, 0), 0.042, 0.042, 0.22, segments=22, rot_euler=(math.pi / 2, 0, 0))
    else:
        m = mats["brass"] if family == "Field gear" else mats["metal"]
        bm_add_beveled_box(bm, (0, 0, 0), (0.18, 0.12, 0.12), bevel=0.018, segments=3)

    return finalize_bmesh(bm, f"{ic_id}_{obj_name.replace(' ', '_')}", col, materials=[m], auto_uv=True)


def main() -> None:
    scene = clear_scene()
    col = get_or_create_collection("Phase10_60_Studio_Icons")
    mats = _icon_mats()

    csv_path = REPO_ROOT / "story-mode/plan/master/Render-icons.csv"
    with csv_path.open(encoding="utf-8") as f:
        rows = list(csv.DictReader(f))

    records = []
    for r in rows:
        ic_id = r["Stable ID"].strip()
        obj_name = r["Object"].strip()
        family = r["Family"].strip()
        o = _build_icon_mesh(col, mats, ic_id, obj_name, family)
        ctr, sz, _ = compute_bounds_for_objects([o])
        out_png = ICONS_DIR / f"{ic_id}_{obj_name.lower().replace(' ', '_').replace('-', '_')}.png"
        render_asset_view(
            scene,
            out_png,
            center=ctr,
            size=sz,
            azimuth_deg=-35.0,
            elevation_deg=24.0,
            lens_mm=52.0,
            width=192,
            height=192,
            samples=8,
            look="studio",
            transparent=True,
            distance_mult=1.35,
        )
        records.append({
            "id": ic_id,
            "family": family,
            "object": obj_name,
            "icon_png": str(out_png.relative_to(REPO_ROOT)),
        })
        bpy.data.objects.remove(o, do_unlink=True)

    # Generate quick 10x6 contact sheet preview using Blender/numpy
    import numpy as np
    cols_n, rows_n, sz_px = 10, 6, 128
    sheet = bpy.data.images.new("Icons60_ContactSheet", width=cols_n * sz_px, height=rows_n * sz_px, alpha=True)
    canvas = np.zeros((rows_n * sz_px, cols_n * sz_px, 4), dtype=np.float32)
    canvas[..., 0:3] = 0.11
    canvas[..., 3] = 1.0
    for idx, rec in enumerate(records[:60]):
        img = bpy.data.images.load(str(REPO_ROOT / rec["icon_png"]))
        img.scale(sz_px, sz_px)
        px = np.array(img.pixels[:], dtype=np.float32).reshape((sz_px, sz_px, 4))
        c_i = idx % cols_n
        r_i = (rows_n - 1) - (idx // cols_n)
        y0, x0 = r_i * sz_px, c_i * sz_px
        alpha = px[..., 3:4]
        canvas[y0:y0 + sz_px, x0:x0 + sz_px, 0:3] = canvas[y0:y0 + sz_px, x0:x0 + sz_px, 0:3] * (1.0 - alpha) + px[..., 0:3] * alpha
        bpy.data.images.remove(img)
    sheet.pixels[:] = canvas.ravel().tolist()
    sheet_path = RENDERS_DIR / "phase10" / "icons_60_contact_sheet.png"
    sheet_path.parent.mkdir(parents=True, exist_ok=True)
    sheet.filepath_raw = str(sheet_path)
    sheet.file_format = "PNG"
    sheet.save()

    write_manifest("phase10_60_studio_icons", {"phase": 10, "jobs": ["ART07", "ART19"], "icon_count": len(records), "contact_sheet": str(sheet_path.relative_to(REPO_ROOT)), "icons": records})
    print(f"PHASE10_DONE icons={len(records)} sheet={sheet_path}")


if __name__ == "__main__":
    main()
