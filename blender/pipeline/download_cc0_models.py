#!/usr/bin/env python3
"""Download real studio-quality CC0 3D weapon & tool models from Poly Haven API.

Downloads the 2K .blend file plus all referenced texture files (preserving exact
relative paths) into blender/assets_cc0/models/<id>/, and logs full provenance
to blender/docs/LICENCES.md.
"""

from __future__ import annotations

import json
import urllib.request
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
MODELS_DIR = REPO_ROOT / "blender" / "assets_cc0" / "models"
LICENCES_MD = REPO_ROOT / "blender" / "docs" / "LICENCES.md"
UA = {"User-Agent": "rg-engine-blender-pipeline/1.0"}

# (polyhaven_id, local_role, resolution)
MODELS = [
    ("bolt_action_rifle_7_62", "ART17_ServiceRifle", "2k"),
    ("service_pistol", "ART04_P15_Sidearm", "2k"),
    ("hatchet", "ART16_WoodsHatchet", "2k"),
    ("crowbar_01", "ART16_PryBar", "2k"),
    ("ammo_box", "ART17_AmmoBox", "2k"),
]


def fetch_json(url: str) -> dict:
    req = urllib.request.Request(url, headers=UA)
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.loads(r.read().decode())


def download(url: str, dest: Path) -> int:
    if dest.exists() and dest.stat().st_size > 1024:
        return dest.stat().st_size
    dest.parent.mkdir(parents=True, exist_ok=True)
    req = urllib.request.Request(url, headers=UA)
    with urllib.request.urlopen(req, timeout=120) as r:
        data = r.read()
    dest.write_bytes(data)
    return len(data)


def main() -> None:
    MODELS_DIR.mkdir(parents=True, exist_ok=True)
    records = []

    for aid, role, res in MODELS:
        info = fetch_json(f"https://api.polyhaven.com/info/{aid}")
        files = fetch_json(f"https://api.polyhaven.com/files/{aid}")
        entry = files["blend"][res]["blend"]
        mdir = MODELS_DIR / aid
        mdir.mkdir(parents=True, exist_ok=True)

        blend_dest = mdir / f"{aid}_{res}.blend"
        bsz = download(entry["url"], blend_dest)
        inc_count = 0
        inc_bytes = 0
        for rel_path, inc_info in entry.get("include", {}).items():
            idest = mdir / rel_path
            isz = download(inc_info["url"], idest)
            inc_count += 1
            inc_bytes += isz

        authors = ", ".join(info.get("authors", {}).keys()) or "Poly Haven"
        print(f"  [MODEL] {aid:24s} -> {role:20s} | blend={bsz//1024}K + {inc_count} tex ({inc_bytes//1024}K) | by {authors}")
        records.append(
            f"| 3D Model ({role}) | `blender/assets_cc0/models/{aid}/` | https://polyhaven.com/a/{aid} | {authors} | CC0 1.0 (Public Domain) | {res} .blend + {inc_count} PBR textures |"
        )

    # Append section to LICENCES.md if not already present
    existing = LICENCES_MD.read_text(encoding="utf-8") if LICENCES_MD.exists() else ""
    marker = "## CC0 3D Weapon & Tool Base Meshes (Poly Haven)"
    if marker in existing:
        existing = existing[: existing.index(marker)].rstrip() + "\n"
    addition = [
        "",
        marker,
        "",
        "| Type | Local Path | Source URL | Author(s) | Licence | Notes |",
        "| --- | --- | --- | --- | --- | --- |",
        *records,
        "",
    ]
    LICENCES_MD.write_text(existing + "\n".join(addition), encoding="utf-8")
    print(f"Updated {LICENCES_MD} with {len(records)} model records.")


if __name__ == "__main__":
    main()
