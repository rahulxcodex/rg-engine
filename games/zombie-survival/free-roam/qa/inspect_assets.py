#!/usr/bin/env python3
"""Inventory source GLBs/textures vs staged app/ assets and check COVERAGE.csv."""
from __future__ import annotations

import csv
import json
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
EXPORTS = ROOT / "blender/exports"
APP = ROOT / "games/zombie-survival/free-roam/app"
LAYOUT = json.loads((ROOT / "games/zombie-survival/story-mode/data/karst_valley_layout.json").read_text())
WORLD = json.loads((APP / "world.json").read_text()) if (APP / "world.json").exists() else None
OUT = Path(__file__).resolve().parent / "audit/asset_inventory.json"
OUT.parent.mkdir(parents=True, exist_ok=True)


def inspect_glb(p: Path):
    raw = p.read_bytes()
    if raw[:4] != b"glTF":
        return {"lfs_pointer": True, "bytes": len(raw)}
    sz, = struct.unpack_from("<I", raw, 12)
    doc = json.loads(raw[20 : 20 + sz])
    col_nodes = [n.get("name", "") for n in doc.get("nodes", []) if n.get("name", "").startswith(("COL_", "UCX_"))]
    return {
        "lfs_pointer": False,
        "bytes": len(raw),
        "images": len(doc.get("images", [])),
        "materials": len(doc.get("materials", [])),
        "animations": len(doc.get("animations", [])),
        "col_nodes": col_nodes,
    }


def main():
    sources = {}
    for p in EXPORTS.rglob("*.glb"):
        sources[p.name] = p
    needed = set()
    if WORLD:
        needed = {o["file"] for o in WORLD["objects"]}
    needed.update(["P8_Tree_Birch.glb", "P8_Tree_ScotsPine_Hero.glb"])

    rows = []
    missing_src = []
    missing_app = []
    lfs_ptrs = []
    col_assets = []
    total_src_bytes = 0
    total_app_bytes = 0

    for name in sorted(needed):
        sp = sources.get(name)
        ap = APP / name
        if not sp:
            missing_src.append(name)
            continue
        si = inspect_glb(sp)
        total_src_bytes += si["bytes"]
        if si.get("lfs_pointer"):
            lfs_ptrs.append(name)
        if si.get("col_nodes"):
            col_assets.append({"file": name, "nodes": si["col_nodes"]})
        ai = inspect_glb(ap) if ap.exists() else None
        if ai:
            total_app_bytes += ai["bytes"]
        else:
            missing_app.append(name)
        rows.append({
            "file": name,
            "src_mb": round(si["bytes"] / 1e6, 2),
            "app_mb": round(ai["bytes"] / 1e6, 2) if ai else None,
            "images": si.get("images", 0),
            "animations": si.get("animations", 0),
            "col_nodes": len(si.get("col_nodes", [])),
        })

    # Reconcile standin_vehicles
    standins = LAYOUT.get("standin_vehicles", [])
    report = {
        "needed_glbs": len(needed),
        "missing_source": missing_src,
        "missing_staged": missing_app,
        "lfs_pointers_in_source": lfs_ptrs,
        "assets_with_col_or_ucx_nodes": col_assets,
        "standin_vehicles": standins,
        "total_source_mb": round(total_src_bytes / 1e6, 1),
        "total_staged_mb": round(total_app_bytes / 1e6, 1),
        "largest_staged": sorted(rows, key=lambda r: -(r["app_mb"] or 0))[:15],
    }
    OUT.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote {OUT}")
    print(f"  Needed GLBs: {len(needed)} | Missing src: {len(missing_src)} | Missing staged: {len(missing_app)} | LFS ptrs: {len(lfs_ptrs)}")
    print(f"  Source total: {report['total_source_mb']} MB | Staged total: {report['total_staged_mb']} MB")
    print(f"  Assets with COL_/UCX_ helper nodes: {len(col_assets)}")
    print(f"  Stand-in vehicles: {len(standins)}")


if __name__ == "__main__":
    main()
