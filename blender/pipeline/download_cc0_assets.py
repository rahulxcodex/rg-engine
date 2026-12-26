#!/usr/bin/env python3
"""Download curated CC0 HDRIs and PBR texture sets from Poly Haven API.

Saves files under blender/assets_cc0/{hdris,textures}/ and writes complete
attribution records (source URL, author(s), licence) to blender/docs/LICENCES.md.
"""

from __future__ import annotations

import json
import urllib.request
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
CC0_ROOT = REPO_ROOT / "blender" / "assets_cc0"
HDRI_DIR = CC0_ROOT / "hdris"
TEX_DIR = CC0_ROOT / "textures"
LICENCES_MD = REPO_ROOT / "blender" / "docs" / "LICENCES.md"

USER_AGENT = "rg-engine-blender-pipeline/1.0"

HDRIS = [
    ("overcast_industrial_courtyard", "overcast", "2k"),
    ("klippad_dawn_1", "cold_dawn", "2k"),
    ("modern_evening_street", "sodium_dusk", "2k"),
    ("courtyard_night", "moonlit_rain", "2k"),
    ("brown_photostudio_02", "studio", "2k"),
]

# (polyhaven_id, local_name, resolution)
TEXTURES = [
    ("metal_plate", "metal_plate", "1k"),
    ("rusty_metal_02", "rusty_metal", "1k"),
    ("green_metal_rust", "painted_metal", "1k"),
    ("american_walnut_veneer", "wood_walnut", "1k"),
    ("weathered_brown_planks", "wood_weathered", "1k"),
    ("concrete_wall_007", "concrete", "1k"),
    ("chipped_concrete", "concrete_damaged", "1k"),
    ("asphalt_02", "asphalt", "1k"),
    ("plastered_wall_02", "plaster", "1k"),
    ("damaged_plaster", "plaster_damaged", "1k"),
    ("red_brick_03", "brick", "1k"),
    ("rubber_tiles", "rubber", "1k"),
    ("caban", "fabric_olive", "1k"),
    ("brown_leather", "leather", "1k"),
    ("brown_mud_02", "mud", "1k"),
    ("brown_mud_rocks_01", "soil", "1k"),
    ("leafy_grass", "foliage", "1k"),
]


def fetch_json(url: str) -> dict:
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=30) as resp:
        return json.loads(resp.read().decode())


def download_file(url: str, dest: Path) -> int:
    if dest.exists() and dest.stat().st_size > 1024:
        return dest.stat().st_size
    dest.parent.mkdir(parents=True, exist_ok=True)
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=60) as resp:
        data = resp.read()
    dest.write_bytes(data)
    return len(data)


def main() -> None:
    HDRI_DIR.mkdir(parents=True, exist_ok=True)
    TEX_DIR.mkdir(parents=True, exist_ok=True)
    LICENCES_MD.parent.mkdir(parents=True, exist_ok=True)

    records = []

    print("=== Downloading CC0 HDRIs ===")
    for asset_id, look_name, res in HDRIS:
        info = fetch_json(f"https://api.polyhaven.com/info/{asset_id}")
        files = fetch_json(f"https://api.polyhaven.com/files/{asset_id}")
        hdri_res = files["hdri"].get(res) or files["hdri"].get("1k")
        entry = hdri_res.get("hdr") or hdri_res.get("exr")
        ext = "hdr" if "hdr" in hdri_res else "exr"
        dest = HDRI_DIR / f"{look_name}_{asset_id}_{res}.{ext}"
        sz = download_file(entry["url"], dest)
        authors = ", ".join(info.get("authors", {}).keys()) or "Poly Haven"
        print(f"  [HDRI] {dest.name} ({sz / 1024:.0f} KB)")
        records.append(
            {
                "type": "HDRI",
                "local": str(dest.relative_to(REPO_ROOT)),
                "source": f"https://polyhaven.com/a/{asset_id}",
                "author": authors,
                "licence": "CC0 1.0 (Public Domain)",
                "notes": f"Look preset: {look_name} ({res})",
            }
        )

    print("=== Downloading CC0 PBR Textures ===")
    for asset_id, local_name, res in TEXTURES:
        info = fetch_json(f"https://api.polyhaven.com/info/{asset_id}")
        files = fetch_json(f"https://api.polyhaven.com/files/{asset_id}")
        tdir = TEX_DIR / local_name
        tdir.mkdir(parents=True, exist_ok=True)
        got = []
        for map_key, out_suffix, prefer_fmt in [
            ("Diffuse", "diff", "jpg"),
            ("Rough", "rough", "jpg"),
            ("nor_gl", "nor_gl", "jpg"),
            ("AO", "ao", "jpg"),
            ("Metal", "metal", "jpg"),
        ]:
            if map_key not in files:
                continue
            rmap = files[map_key].get(res) or files[map_key].get("1k")
            if not rmap:
                continue
            fmt = prefer_fmt if prefer_fmt in rmap else next(iter(rmap.keys()))
            dest = tdir / f"{local_name}_{out_suffix}.{fmt}"
            sz = download_file(rmap[fmt]["url"], dest)
            got.append(f"{out_suffix}({sz // 1024}K)")
        authors = ", ".join(info.get("authors", {}).keys()) or "Poly Haven"
        print(f"  [TEX]  {local_name:18s} <- {asset_id:24s} : {', '.join(got)}")
        records.append(
            {
                "type": "PBR Texture Set",
                "local": f"blender/assets_cc0/textures/{local_name}/",
                "source": f"https://polyhaven.com/a/{asset_id}",
                "author": authors,
                "licence": "CC0 1.0 (Public Domain)",
                "notes": f"{res} ({', '.join(got)})",
            }
        )

    # Write LICENCES.md
    lines = [
        "# Third-Party Asset Licences & Provenance",
        "",
        "All external HDRIs and PBR texture scans imported into `blender/assets_cc0/` are sourced from **Poly Haven** under the **CC0 1.0 Universal (Public Domain Dedication)** licence — free for commercial and non-commercial redistribution without restriction.",
        "",
        "All 3D models, rigs, animations, procedural wear layers, and shaders authored under `blender/` are original project assets for **DEADZONE / Second Bell (rg-engine)**.",
        "",
        "| Type | Local Path | Source URL | Author(s) | Licence | Notes |",
        "| --- | --- | --- | --- | --- | --- |",
    ]
    for r in records:
        lines.append(
            f"| {r['type']} | `{r['local']}` | {r['source']} | {r['author']} | {r['licence']} | {r['notes']} |"
        )
    lines.append("")
    LICENCES_MD.write_text("\n".join(lines), encoding="utf-8")
    print(f"Wrote {LICENCES_MD} ({len(records)} records).")


if __name__ == "__main__":
    main()
