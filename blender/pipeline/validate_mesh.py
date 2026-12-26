#!/usr/bin/env python3
"""Validate mesh topology, scale, transforms, normals, duplicates, and naming.

Usage:
  blender -b <file.blend> --python-exit-code 1 -P blender/pipeline/validate_mesh.py -- [--min-tris N] [--max-tris N] [--json out.json] [--allow-open-edges]
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

import bmesh
import bpy
from mathutils import Vector
from mathutils.kdtree import KDTree


def parse_args() -> dict:
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    opts = {"min_tris": 0, "max_tris": 5_000_000, "json": None, "allow_open_edges": False}
    i = 0
    while i < len(argv):
        a = argv[i]
        if a == "--min-tris" and i + 1 < len(argv):
            opts["min_tris"] = int(argv[i + 1])
            i += 2
        elif a == "--max-tris" and i + 1 < len(argv):
            opts["max_tris"] = int(argv[i + 1])
            i += 2
        elif a == "--json" and i + 1 < len(argv):
            opts["json"] = argv[i + 1]
            i += 2
        elif a == "--allow-open-edges":
            opts["allow_open_edges"] = True
            i += 1
        else:
            i += 1
    return opts


def audit_mesh_obj(obj: bpy.types.Object, depsgraph, allow_open: bool = False) -> tuple[dict, list[str]]:
    errors: list[str] = []
    if obj.name.startswith("LD_") or obj.name.startswith("_"):
        return {"name": obj.name, "skipped": True}, errors

    sx, sy, sz = obj.scale
    if any(abs(v - 1.0) > 1e-3 for v in (sx, sy, sz)):
        errors.append(f"{obj.name}: unapplied scale ({sx:.3f}, {sy:.3f}, {sz:.3f})")

    eval_obj = obj.evaluated_get(depsgraph)
    mesh = eval_obj.to_mesh()
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bm.edges.ensure_lookup_table()
    bm.faces.ensure_lookup_table()
    bm.verts.ensure_lookup_table()

    tris = sum(max(0, len(f.verts) - 2) for f in bm.faces)
    non_manifold_strict = sum(1 for e in bm.edges if len(e.link_faces) > 2)
    boundary = sum(1 for e in bm.edges if len(e.link_faces) == 1)
    wire = sum(1 for e in bm.edges if len(e.link_faces) == 0)
    loose_verts = sum(1 for v in bm.verts if len(v.link_edges) == 0)
    zero_area = sum(1 for f in bm.faces if f.calc_area() < 1e-10)

    dup_verts = 0
    if len(bm.verts) > 0:
        kd = KDTree(len(bm.verts))
        for idx, v in enumerate(bm.verts):
            kd.insert(v.co, idx)
        kd.balance()
        seen = set()
        for idx, v in enumerate(bm.verts):
            if idx in seen:
                continue
            hits = kd.find_range(v.co, 1e-5)
            if len(hits) > 1:
                for _, hidx, _ in hits:
                    seen.add(hidx)
                dup_verts += len(hits) - 1

    closed_neg_vol = False
    if boundary == 0 and non_manifold_strict == 0 and wire == 0 and len(bm.faces) > 0:
        vol = bm.calc_volume(signed=True)
        if vol < -1e-6:
            closed_neg_vol = True

    if non_manifold_strict > 0:
        errors.append(f"{obj.name}: {non_manifold_strict} non-manifold edges (>2 faces)")
    if wire > 0:
        errors.append(f"{obj.name}: {wire} wire edges")
    if loose_verts > 0:
        errors.append(f"{obj.name}: {loose_verts} loose vertices")
    if not allow_open and boundary > 0 and not obj.name.endswith("_Plane") and "Tile_" not in obj.name and "LOD" not in obj.name:
        errors.append(f"{obj.name}: {boundary} open boundary edges (non-closed mesh)")
    if closed_neg_vol:
        errors.append(f"{obj.name}: inverted/negative signed volume (flipped normals)")
    if dup_verts > 0:
        errors.append(f"{obj.name}: {dup_verts} exact duplicate vertices")
    if zero_area > 0:
        errors.append(f"{obj.name}: {zero_area} zero-area degenerate faces")

    # Naming check
    if "Cube" in obj.name or "Sphere" in obj.name or obj.name.startswith("Object"):
        if not obj.name.startswith("ART") and "Test" not in obj.name:
            errors.append(f"{obj.name}: generic uncleaned default name")

    dims = [round(float(d), 4) for d in obj.dimensions]
    bm.free()
    eval_obj.to_mesh_clear()

    info = {
        "name": obj.name,
        "tris": tris,
        "dims_m": dims,
        "scale": [round(float(v), 4) for v in obj.scale],
        "non_manifold_strict": non_manifold_strict,
        "boundary_edges": boundary,
        "wire_edges": wire,
        "loose_verts": loose_verts,
        "dup_verts": dup_verts,
        "zero_area_faces": zero_area,
        "closed_neg_vol": closed_neg_vol,
    }
    return info, errors


def main() -> None:
    opts = parse_args()
    depsgraph = bpy.context.evaluated_depsgraph_get()
    all_errors: list[str] = []
    meshes_report = []
    total_tris = 0

    for obj in sorted(bpy.data.objects, key=lambda o: o.name):
        if obj.type != "MESH" or obj.hide_render:
            continue
        info, errs = audit_mesh_obj(obj, depsgraph, allow_open=opts["allow_open_edges"])
        if info.get("skipped"):
            continue
        total_tris += info["tris"]
        meshes_report.append(info)
        all_errors.extend(errs)

    if total_tris < opts["min_tris"]:
        all_errors.append(f"Total triangles {total_tris} below minimum target {opts['min_tris']}")
    if total_tris > opts["max_tris"]:
        all_errors.append(f"Total triangles {total_tris} exceeds maximum budget {opts['max_tris']}")

    report = {
        "file": bpy.data.filepath,
        "total_tris": total_tris,
        "mesh_count": len(meshes_report),
        "error_count": len(all_errors),
        "errors": all_errors,
        "passed": len(all_errors) == 0,
        "meshes": meshes_report,
    }
    if opts["json"]:
        p = Path(opts["json"])
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(json.dumps(report, indent=2), encoding="utf-8")

    print(f"[validate_mesh] file={Path(bpy.data.filepath).name} meshes={len(meshes_report)} tris={total_tris} errors={len(all_errors)}")
    for e in all_errors[:40]:
        print("  ERROR:", e)
    if all_errors:
        sys.exit(1)
    print("[validate_mesh] PASS")


if __name__ == "__main__":
    main()
