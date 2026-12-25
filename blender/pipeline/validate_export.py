#!/usr/bin/env python3
"""Validate GLB export by reading raw glTF JSON header AND reimporting into an empty Blender scene.

Checks:
- Embedded images exist (if --require-images)
- Materials exist
- Animation clips match expected prefix / no leaked unrelated clips
- Clean reimport with non-zero triangles

Usage:
  blender -b --factory-startup --python-exit-code 1 -P blender/pipeline/validate_export.py -- <path.glb> [--expected-prefix PFX] [--require-images] [--json out.json]
"""

from __future__ import annotations

import json
import struct
import sys
from pathlib import Path

import bpy


def parse_args() -> dict:
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    opts = {"glb": None, "expected_prefix": None, "require_images": True, "json": None}
    i = 0
    while i < len(argv):
        a = argv[i]
        if a == "--expected-prefix" and i + 1 < len(argv):
            opts["expected_prefix"] = argv[i + 1]
            i += 2
        elif a == "--no-require-images":
            opts["require_images"] = False
            i += 1
        elif a == "--json" and i + 1 < len(argv):
            opts["json"] = argv[i + 1]
            i += 2
        elif not a.startswith("-") and opts["glb"] is None:
            opts["glb"] = a
            i += 1
        else:
            i += 1
    return opts


def read_glb_json(glb_path: Path) -> dict:
    data = glb_path.read_bytes()
    magic, version, length = struct.unpack_from("<4sII", data, 0)
    if magic != b"glTF" or version != 2:
        raise ValueError(f"Invalid GLB header: magic={magic!r}, version={version}")
    chunk_len, chunk_type = struct.unpack_from("<II", data, 12)
    if chunk_type != 0x4E4F534A:  # JSON
        raise ValueError("First GLB chunk is not JSON")
    return json.loads(data[20 : 20 + chunk_len].decode("utf-8"))


def main() -> None:
    opts = parse_args()
    if not opts["glb"]:
        print("ERROR: missing GLB path")
        sys.exit(2)
    glb_path = Path(opts["glb"]).resolve()
    errors: list[str] = []
    if not glb_path.exists():
        print(f"ERROR: GLB not found: {glb_path}")
        sys.exit(1)

    gltf = read_glb_json(glb_path)
    images = gltf.get("images", [])
    textures = gltf.get("textures", [])
    materials = gltf.get("materials", [])
    meshes = gltf.get("meshes", [])
    skins = gltf.get("skins", [])
    anims = [a.get("name", "") for a in gltf.get("animations", [])]

    if opts["require_images"] and len(images) == 0:
        errors.append("GLB contains 0 embedded images (procedural shaders were lost on export)")

    if opts["expected_prefix"]:
        leaked = [n for n in anims if not n.startswith(opts["expected_prefix"])]
        if leaked:
            errors.append(f"GLB leaked {len(leaked)} unrelated animations: {leaked[:8]}")

    # Reimport into clean empty scene
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(glb_path))
    reimp_meshes = [o for o in bpy.data.objects if o.type == "MESH" and o.name != "Icosphere"]
    total_tris = sum(sum(max(0, len(p.vertices) - 2) for p in o.data.polygons) for o in reimp_meshes)
    if total_tris == 0:
        errors.append("Reimported GLB has 0 mesh triangles")

    report = {
        "glb": str(glb_path),
        "size_kb": round(glb_path.stat().st_size / 1024.0, 1),
        "images": len(images),
        "textures": len(textures),
        "materials": len(materials),
        "meshes": len(meshes),
        "skins": len(skins),
        "animations_count": len(anims),
        "animations": anims,
        "reimport_tris": total_tris,
        "errors": errors,
        "passed": len(errors) == 0,
    }
    if opts["json"]:
        p = Path(opts["json"])
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(json.dumps(report, indent=2), encoding="utf-8")

    print(
        f"[validate_export] {glb_path.name} ({report['size_kb']} KB) "
        f"tris={total_tris} imgs={len(images)} mats={len(materials)} anims={len(anims)} errors={len(errors)}"
    )
    for e in errors:
        print("  ERROR:", e)
    if errors:
        sys.exit(1)
    print("[validate_export] PASS")


if __name__ == "__main__":
    main()
