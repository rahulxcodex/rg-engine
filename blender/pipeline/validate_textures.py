#!/usr/bin/env python3
"""Validate UVs, image textures, missing files, and procedural-only materials.

Usage:
  blender -b <file.blend> --python-exit-code 1 -P blender/pipeline/validate_textures.py -- [--require-baked] [--json out.json]
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

import bpy


def parse_args() -> dict:
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    opts = {"require_baked": True, "json": None}
    i = 0
    while i < len(argv):
        if argv[i] == "--no-require-baked":
            opts["require_baked"] = False
            i += 1
        elif argv[i] == "--json" and i + 1 < len(argv):
            opts["json"] = argv[i + 1]
            i += 2
        else:
            i += 1
    return opts


def main() -> None:
    opts = parse_args()
    errors: list[str] = []
    warnings: list[str] = []

    meshes_checked = 0
    meshes_no_uv = []
    for obj in sorted(bpy.data.objects, key=lambda o: o.name):
        if obj.type != "MESH" or obj.hide_render or obj.name.startswith("LD_"):
            continue
        meshes_checked += 1
        if len(obj.data.uv_layers) == 0:
            meshes_no_uv.append(obj.name)
            errors.append(f"{obj.name}: missing UV map")
        elif len(obj.data.polygons) > 0:
            uv_data = obj.data.uv_layers.active.data
            all_zero = all(abs(d.uv[0]) < 1e-6 and abs(d.uv[1]) < 1e-6 for d in uv_data[: min(64, len(uv_data))])
            if all_zero:
                errors.append(f"{obj.name}: active UV map appears collapsed to (0,0)")

    mats_total = 0
    mats_with_img = 0
    mats_procedural = []
    missing_images = []

    for mat in sorted(bpy.data.materials, key=lambda m: m.name):
        if mat.name in ("Dots Stroke",):
            continue
        mats_total += 1
        has_img = False
        if mat.node_tree:
            for node in mat.node_tree.nodes:
                if node.type == "TEX_IMAGE" and node.image is not None:
                    has_img = True
                    img = node.image
                    if not img.packed_file:
                        fp = Path(bpy.path.abspath(img.filepath))
                        if not img.filepath or not fp.exists():
                            missing_images.append(f"{mat.name} -> {img.name} ({img.filepath})")
                            errors.append(f"Missing image texture on {mat.name}: {img.filepath}")
        if has_img:
            mats_with_img += 1
        else:
            mats_procedural.append(mat.name)

    if opts["require_baked"] and mats_total > 0 and mats_with_img == 0:
        errors.append("Zero materials contain image textures (all materials are procedural-only and will be lost on GLB export)")
    elif opts["require_baked"] and len(mats_procedural) > 0:
        for pm in mats_procedural:
            # Allow purely refractive/emissive/optical helper shaders without diffuse textures
            if any(k in pm.lower() for k in ("glass", "water", "emissive", "optic", "reticle", "chrome")):
                continue
            warnings.append(f"Material without image texture: {pm}")

    report = {
        "file": bpy.data.filepath,
        "meshes_checked": meshes_checked,
        "meshes_no_uv": meshes_no_uv,
        "materials_total": mats_total,
        "materials_with_image": mats_with_img,
        "materials_procedural_only": mats_procedural,
        "missing_images": missing_images,
        "warnings": warnings,
        "errors": errors,
        "passed": len(errors) == 0,
    }
    if opts["json"]:
        p = Path(opts["json"])
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(json.dumps(report, indent=2), encoding="utf-8")

    print(
        f"[validate_textures] file={Path(bpy.data.filepath).name} "
        f"meshes={meshes_checked} mats={mats_with_img}/{mats_total}_img warnings={len(warnings)} errors={len(errors)}"
    )
    for e in errors[:30]:
        print("  ERROR:", e)
    for w in warnings[:10]:
        print("  WARN:", w)
    if errors:
        sys.exit(1)
    print("[validate_textures] PASS")


if __name__ == "__main__":
    main()
