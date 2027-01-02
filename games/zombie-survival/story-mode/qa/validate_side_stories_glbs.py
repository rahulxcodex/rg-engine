#!/usr/bin/env python3
"""Validate all 24 exported Second Bell side-story hero prop GLBs (s01.glb..s24.glb)."""
import hashlib
import json
import struct
import sys
from pathlib import Path

STORY_DIR = Path(__file__).resolve().parents[1]
EXPORTS_DIR = STORY_DIR.parent / "blender" / "exports" / "side_stories"
STAGED_DIR = STORY_DIR / "data" / "props"


def check_glb(path: Path):
    raw = path.read_bytes()
    if len(raw) < 28:
        return {"file": path.name, "ok": False, "error": f"too small ({len(raw)} B)"}
    magic, version, total_len = struct.unpack_from("<4sII", raw, 0)
    if magic != b"glTF" or version != 2 or total_len != len(raw):
        return {"file": path.name, "ok": False, "error": "invalid GLB header/length"}
    json_len, json_type = struct.unpack_from("<I4s", raw, 12)
    if json_type != b"JSON":
        return {"file": path.name, "ok": False, "error": "missing JSON chunk"}
    doc = json.loads(raw[20 : 20 + json_len].decode("utf-8"))
    bin_off = 20 + json_len
    bin_len = 0
    if bin_off < len(raw):
        bin_len, bin_type = struct.unpack_from("<I4s", raw, bin_off)
        if bin_type != b"BIN\0":
            return {"file": path.name, "ok": False, "error": "missing BIN chunk"}
    issues = []
    for i, bv in enumerate(doc.get("bufferViews", [])):
        if bv.get("byteOffset", 0) + bv.get("byteLength", 0) > bin_len:
            issues.append(f"bufferView[{i}] out of bounds")
    for i, node in enumerate(doc.get("nodes", [])):
        sc = node.get("scale")
        if sc and any(v < 0 for v in sc):
            issues.append(f"negative scale on {node.get('name', i)}")
    tris = 0
    missing_mat = 0
    acc = doc.get("accessors", [])
    for mesh in doc.get("meshes", []):
        for prim in mesh.get("primitives", []):
            if "material" not in prim:
                missing_mat += 1
            if "indices" in prim:
                tris += acc[prim["indices"]]["count"] // 3
            elif "POSITION" in prim.get("attributes", {}):
                tris += acc[prim["attributes"]["POSITION"]]["count"] // 3
    if missing_mat:
        issues.append(f"{missing_mat} primitive(s) missing material")
    if tris == 0:
        issues.append("zero triangles")
    return {
        "file": path.name,
        "ok": len(issues) == 0,
        "bytes": len(raw),
        "meshes": len(doc.get("meshes", [])),
        "materials": len(doc.get("materials", [])),
        "images": len(doc.get("images", [])),
        "triangles": tris,
        "issues": issues,
    }


def main():
    results = []
    failed = 0
    for i in range(1, 25):
        name = f"s{i:02d}.glb"
        exp = EXPORTS_DIR / name
        stg = STAGED_DIR / name
        if not exp.exists() or not stg.exists():
            results.append({"file": name, "ok": False, "error": "missing export or staged copy"})
            failed += 1
            continue
        r = check_glb(stg)
        if hashlib.sha256(exp.read_bytes()).digest() != hashlib.sha256(stg.read_bytes()).digest():
            r["ok"] = False
            r.setdefault("issues", []).append("staged copy does not match export hash")
        if not r["ok"]:
            failed += 1
        results.append(r)
    print(json.dumps({"total": len(results), "passed": len(results) - failed, "failed": failed, "results": results}, indent=2))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
