#!/usr/bin/env python3
"""Validates GLB binary headers, chunk integrity, bufferView bounds, materials,
scales, and triangle counts for all staged Phase 02 web GLBs (and repo phase07/08 exports).
"""
import json
import struct
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
story_dir = here.parent
repo_root = story_dir.parents[2]


def validate_glb(path: Path) -> dict:
    raw = path.read_bytes()
    if len(raw) < 28:
        return {"path": str(path), "ok": False, "error": f"too small / LFS pointer ({len(raw)} B)"}
    magic, version, total_len = struct.unpack_from("<4sII", raw, 0)
    if magic != b"glTF":
        return {"path": str(path), "ok": False, "error": "invalid magic (not glTF)"}
    if version != 2:
        return {"path": str(path), "ok": False, "error": f"unsupported version {version}"}
    if total_len != len(raw):
        return {"path": str(path), "ok": False, "error": f"length mismatch header={total_len} file={len(raw)}"}

    json_len, json_type = struct.unpack_from("<I4s", raw, 12)
    if json_type != b"JSON":
        return {"path": str(path), "ok": False, "error": "first chunk is not JSON"}
    doc = json.loads(raw[20 : 20 + json_len].decode("utf-8"))

    bin_offset = 20 + json_len
    bin_len = 0
    if bin_offset < len(raw):
        bin_len, bin_type = struct.unpack_from("<I4s", raw, bin_offset)
        if bin_type != b"BIN\0":
            return {"path": str(path), "ok": False, "error": "second chunk is not BIN"}

    issues = []
    for i, bv in enumerate(doc.get("bufferViews", [])):
        end = bv.get("byteOffset", 0) + bv.get("byteLength", 0)
        if end > bin_len:
            issues.append(f"bufferView[{i}] exceeds BIN chunk ({end} > {bin_len})")

    neg_scales = []
    for i, node in enumerate(doc.get("nodes", [])):
        sc = node.get("scale")
        if sc and any(v < 0 for v in sc):
            neg_scales.append(node.get("name", f"node_{i}"))

    mats = doc.get("materials", [])
    missing_mat_prims = 0
    tris = 0
    accessors = doc.get("accessors", [])
    for mesh in doc.get("meshes", []):
        for prim in mesh.get("primitives", []):
            if "material" not in prim:
                missing_mat_prims += 1
            if "indices" in prim and prim["indices"] < len(accessors):
                tris += accessors[prim["indices"]]["count"] // 3
            elif "POSITION" in prim.get("attributes", {}):
                pos_idx = prim["attributes"]["POSITION"]
                if pos_idx < len(accessors):
                    tris += accessors[pos_idx]["count"] // 3

    khronos_errors = None
    import shutil
    import subprocess
    kv = shutil.which("gltf-validator") or shutil.which("gltf_validator")
    if kv:
        kv_res = subprocess.run([kv, "-o", str(path)], capture_output=True, text=True)
        try:
            kv_doc = json.loads(kv_res.stdout)
            khronos_errors = kv_doc.get("issues", {}).get("numErrors", 0)
            if khronos_errors:
                issues.append(f"gltf-validator reported {khronos_errors} error(s)")
            elif kv_res.returncode != 0:
                issues.append(f"gltf-validator exited with status {kv_res.returncode}")
        except Exception as exc:
            khronos_errors = -1
            issues.append(f"gltf-validator failed to parse output (exit {kv_res.returncode}): {exc}")

    ok = len(issues) == 0
    return {
        "path": str(path.relative_to(repo_root)),
        "ok": ok,
        "bytes": len(raw),
        "meshes": len(doc.get("meshes", [])),
        "nodes": len(doc.get("nodes", [])),
        "materials": len(mats),
        "missing_mat_prims": missing_mat_prims,
        "negative_scale_nodes": neg_scales,
        "triangles": tris,
        "khronos_errors": khronos_errors if khronos_errors is not None else "UNTESTED",
        "issues": issues,
    }


def main():
    targets = []
    pkg = story_dir / "pkg"
    if pkg.exists():
        targets.extend(sorted(pkg.glob("*.glb")))
        districts = pkg / "districts"
        if districts.exists():
            targets.extend(sorted(districts.glob("*.glb")))
    for rel in [
        "blender/exports/phase07_buildings/ART09_I1_WestRoad_Clinic.glb",
        "blender/exports/phase07_buildings/ART11_I4_Deni_Cottage.glb",
        "blender/exports/phase07_buildings/BLDG_D4_Master_relay.glb",
        "blender/exports/phase07_buildings/P7_ModularKit_And_Interactions.glb",
        "blender/exports/phase08_nature/P8_Karst_Rocks.glb",
        "blender/exports/phase08_nature/P8_Tree_Birch.glb",
        "blender/exports/phase08_nature/P8_Tree_ScotsPine_Hero.glb",
        "blender/exports/p6_art10_west_road_hatchback.glb",
        "blender/exports/p6_art20_utility_van.glb",
        "blender/exports/p6_art20_service_pickup.glb",
        "blender/exports/p5_inf01_walker.glb",
    ]:
        p = repo_root / rel
        if p.exists():
            targets.append(p)

    results = [validate_glb(p) for p in targets]
    failed = [r for r in results if not r["ok"]]
    out = {"total": len(results), "passed": len(results) - len(failed), "failed": len(failed), "results": results}
    print(json.dumps(out, indent=2))
    if failed:
        sys.exit(1)


if __name__ == "__main__":
    main()
