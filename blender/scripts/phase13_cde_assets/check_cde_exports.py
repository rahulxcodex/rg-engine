"""Check and optionally optimize Phase 13 Districts C/D/E GLB assets with glb_budget.py."""

import argparse
from io import BytesIO
from pathlib import Path
import json
import struct
import sys

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT))
from blender.pipeline.glb_budget import limit_textures, texture_limits


def inspect_glb(path: Path, apply_budget: bool = False, strict_limits: bool = True):
    if apply_budget:
        limit_textures(path, limit=1024)
    raw = path.read_bytes()
    magic, version, length, size, kind = struct.unpack_from("<4sIII4s", raw)
    assert (magic, version, length, kind) == (b"glTF", 2, len(raw), b"JSON"), (
        path,
        magic,
        version,
        length,
        kind,
    )
    doc = json.loads(raw[20 : 20 + size])
    data = memoryview(raw)[28 + size :]
    for view in doc.get("bufferViews", []):
        assert view.get("byteOffset", 0) + view["byteLength"] <= len(data), path
    limits = texture_limits(doc, limit=1024)
    decoded = 0
    over_limit = []
    for image in doc.get("images", []):
        v = doc["bufferViews"][image["bufferView"]]
        start = v.get("byteOffset", 0)
        im = Image.open(BytesIO(data[start : start + v["byteLength"]]))
        cap = limits[image["bufferView"]]
        if max(im.size) > cap:
            over_limit.append((image.get("name", "?"), im.size, cap))
        decoded += im.width * im.height * 4
        im.verify()
    if strict_limits and over_limit:
        raise AssertionError(f"{path.name} has images exceeding budget: {over_limit}")
    return length, decoded, len(doc.get("images", [])), over_limit


def load_entries(include_equipment: bool = False):
    base = ROOT / "blender/exports/phase13_cde_assets"
    entries = []
    for name in ("district_c_manifest.json", "district_d_manifest.json", "district_e_manifest.json"):
        entries.extend(json.loads((base / name).read_text()))
    if include_equipment:
        eq = json.loads((base / "equipment_vfx_manifest.json").read_text())
        entries.extend(eq.get("equipment", []))
    return entries


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--apply", action="store_true", help="Apply glb_budget.limit_textures(limit=1024) in-place")
    p.add_argument("--no-strict", action="store_true", help="Report over-limit images without failing")
    p.add_argument("--include-equipment", action="store_true", help="Include the 5 equipment GLBs")
    args = p.parse_args()

    entries = load_entries(include_equipment=args.include_equipment)
    totals = {}
    all_sizes = 0
    all_decoded = 0
    all_over = 0
    for e in entries:
        rel = e["path"]
        full = ROOT / rel
        size, decoded, n_imgs, over = inspect_glb(
            full, apply_budget=args.apply, strict_limits=not args.no_strict
        )
        cat = e.get("category", "other")
        t = totals.setdefault(cat, [0, 0, 0])
        t[0] += 1
        t[1] += size
        t[2] += decoded
        all_sizes += size
        all_decoded += decoded
        all_over += len(over)
        if over:
            print(f"OVER_LIMIT {rel}: {over}")

    for cat, (n, sz, dec) in sorted(totals.items()):
        print(f"  {cat}: {n} GLBs, {sz/1048576:.2f} MiB disk, {dec/1048576:.2f} MiB RGBA8 est")
    print(
        f"TOTAL: {len(entries)} GLBs, {all_sizes/1048576:.2f} MiB on disk, "
        f"{all_decoded/1048576:.2f} MiB at RGBA8 without mipmaps or sharing "
        f"(over_limit_images={all_over})"
    )


if __name__ == "__main__":
    main()
