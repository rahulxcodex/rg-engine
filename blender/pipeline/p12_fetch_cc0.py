"""Fetch missing CC0 PBR texture sets from ambientCG for Phase 1 & Phase 2 (hands).

All assets are strictly CC0 1.0 Universal (Public Domain). Existing sets in
`blender/textures/cc0/` are reused without re-downloading. Writes provenance to:
- `blender/manifests/p12_cc0_sources.json`
- `blender/docs/PHASE_1_2_LICENCES.md`
"""

from __future__ import annotations

import json
import urllib.parse
import urllib.request
import zipfile
from io import BytesIO
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
CC0_DIR = REPO_ROOT / "blender" / "textures" / "cc0"
MANIFEST_OUT = REPO_ROOT / "blender" / "manifests" / "p12_cc0_sources.json"
LICENCE_DOC = REPO_ROOT / "blender" / "docs" / "PHASE_1_2_LICENCES.md"

CC0_DIR.mkdir(parents=True, exist_ok=True)
MANIFEST_OUT.parent.mkdir(parents=True, exist_ok=True)
LICENCE_DOC.parent.mkdir(parents=True, exist_ok=True)

HEADERS = {"User-Agent": "rg-engine-blender-pipeline/1.0 (CC0 asset fetcher)"}

# (slot_name, search_query, preferred_ambientcg_ids)
TEXTURE_SLOTS = [
    ("metal_brushed", "brushed metal", ["Metal009", "Metal038", "Metal007"]),
    ("leather_dark", "dark leather", ["Leather026", "Leather011", "Leather009"]),
    ("leather_tan", "tan leather", ["Leather030", "Leather008", "Leather024"]),
    ("rubber", "rubber", ["Rubber004", "Rubber001", "Asphalt012"]),
    ("plastic", "plastic", ["Plastic013A", "Plastic010", "Plastic006"]),
    ("fabric_olive", "canvas fabric", ["Fabric036", "Fabric048", "Fabric032"]),
    ("fabric_denim", "denim fabric", ["Fabric061", "Fabric026", "Fabric029"]),
    ("fabric_knit", "knit fabric", ["Fabric024", "Fabric018", "Fabric014"]),
    ("moss_foliage", "moss ground", ["Moss002", "Ground037", "Moss003"]),
    ("sand_soil", "soil dirt", ["Ground054", "Ground033", "Ground022"]),
]


def fetch_json(url: str):
    req = urllib.request.Request(url, headers=HEADERS)
    with urllib.request.urlopen(req, timeout=25) as r:
        return json.loads(r.read().decode("utf-8"))


def download_bytes(url: str) -> bytes:
    req = urllib.request.Request(url, headers=HEADERS)
    with urllib.request.urlopen(req, timeout=90) as r:
        return r.read()


def _normalize_extracted(target_dir: Path, raw_bytes: bytes) -> list[str]:
    saved = []
    with zipfile.ZipFile(BytesIO(raw_bytes)) as zf:
        for info in zf.infolist():
            name = Path(info.filename).name
            if not name or info.is_dir():
                continue
            low = name.lower()
            out_name = None
            if "color" in low and low.endswith((".jpg", ".png")):
                out_name = "color.jpg" if low.endswith(".jpg") else "color.png"
            elif "normalgl" in low and low.endswith((".jpg", ".png")):
                out_name = "normal.jpg" if low.endswith(".jpg") else "normal.png"
            elif "roughness" in low and low.endswith((".jpg", ".png")):
                out_name = "roughness.jpg" if low.endswith(".jpg") else "roughness.png"
            elif "metalness" in low and low.endswith((".jpg", ".png")):
                out_name = "metallic.jpg" if low.endswith(".jpg") else "metallic.png"
            elif "ambientocclusion" in low and low.endswith((".jpg", ".png")):
                out_name = "ao.jpg" if low.endswith(".jpg") else "ao.png"
            if out_name:
                out_path = target_dir / out_name
                out_path.write_bytes(zf.read(info.filename))
                saved.append(out_name)
    return sorted(set(saved))


def download_slot(slot_name: str, query: str, preferred_ids: list[str], res_pref: str = "1K-JPG") -> dict:
    target_dir = CC0_DIR / slot_name
    if target_dir.exists() and (target_dir / "color.jpg").exists():
        print(f"SKIP {slot_name} (already cached)")
        return {
            "slot": slot_name,
            "asset_id": "cached",
            "resolution": res_pref,
            "source": "https://ambientcg.com",
            "author": "Lennart Demes / ambientCG",
            "licence": "CC0 1.0 Universal",
            "files": sorted(p.name for p in target_dir.iterdir() if p.is_file()),
        }

    target_dir.mkdir(parents=True, exist_ok=True)
    asset_info = None
    asset_id = None
    for pid in preferred_ids:
        try:
            d = fetch_json(f"https://ambientcg.com/api/v2/full_json?id={pid}&include=downloadData")
            found = d.get("foundAssets", [])
            if found:
                asset_info = found[0]
                asset_id = found[0].get("assetId", pid)
                break
        except Exception:
            pass

    if asset_info is None:
        q = urllib.parse.quote(query)
        d = fetch_json(f"https://ambientcg.com/api/v2/full_json?type=Material&q={q}&include=downloadData&limit=5")
        found = d.get("foundAssets", [])
        if found:
            asset_info = found[0]
            asset_id = found[0].get("assetId", query)

    if asset_info is None:
        raise RuntimeError(f"Could not locate ambientCG asset for {slot_name} ({query})")

    downloads = (
        asset_info.get("downloadFolders", {})
        .get("default", {})
        .get("downloadFiletypeCategories", {})
        .get("zip", {})
        .get("downloads", [])
    )
    chosen = None
    for want in (res_pref, "1K-JPG", "2K-JPG", "1K-PNG"):
        for item in downloads:
            if item.get("attribute") == want:
                chosen = item
                break
        if chosen:
            break
    if chosen is None and downloads:
        chosen = downloads[0]
    if chosen is None:
        raise RuntimeError(f"No zip download found for {asset_id}")

    url = chosen["downloadLink"]
    res_label = chosen.get("attribute", res_pref)
    print(f"DL {slot_name} <- {asset_id} ({res_label})")
    raw = download_bytes(url)
    files = _normalize_extracted(target_dir, raw)
    return {
        "slot": slot_name,
        "asset_id": asset_id,
        "resolution": res_label,
        "source": f"https://ambientcg.com/view?id={asset_id}",
        "author": "Lennart Demes / ambientCG",
        "licence": "CC0 1.0 Universal",
        "files": files,
    }


def main():
    results = []
    for slot, query, prefs in TEXTURE_SLOTS:
        try:
            rec = download_slot(slot, query, prefs, res_pref="1K-JPG")
            results.append(rec)
        except Exception as exc:
            print(f"WARN {slot}: {exc}")
            results.append({"slot": slot, "error": str(exc)})

    manifest = {
        "description": "CC0 1.0 PBR texture sources fetched for Phase 1 & Phase 2 (hands only)",
        "hdris": [
            {"file": "blender/hdri/overcast.hdr", "asset_id": "overcast_soil_puresky", "source": "https://polyhaven.com/a/overcast_soil_puresky", "author": "Poly Haven", "licence": "CC0 1.0 Universal"},
            {"file": "blender/hdri/cold_dawn.hdr", "asset_id": "syferfontein_0d_clear_puresky", "source": "https://polyhaven.com/a/syferfontein_0d_clear_puresky", "author": "Poly Haven", "licence": "CC0 1.0 Universal"},
            {"file": "blender/hdri/sodium_dusk.hdr", "asset_id": "industrial_sunset_puresky", "source": "https://polyhaven.com/a/industrial_sunset_puresky", "author": "Poly Haven", "licence": "CC0 1.0 Universal"},
            {"file": "blender/hdri/moonlit_rain.hdr", "asset_id": "moonlit_golf", "source": "https://polyhaven.com/a/moonlit_golf", "author": "Poly Haven", "licence": "CC0 1.0 Universal"},
        ],
        "new_textures": results,
    }
    MANIFEST_OUT.write_text(json.dumps(manifest, indent=2) + "\n")

    lines = [
        "# Phase 1 & Phase 2 (Hands Only) — External CC0 Asset Licences",
        "",
        "All HDRIs and PBR texture sets used by Phase 1 (Materials & Lighting) and Phase 2 (FPS Arms, 4 variants — **no weapons**) are strictly **CC0 1.0 Universal (Public Domain)** and stored locally inside `blender/` so every `.blend` master works offline after a fresh clone.",
        "",
        "## Reused HDRI Environments (Poly Haven)",
        "",
        "| Local File | Asset ID | Author | Source | Licence |",
        "|---|---|---|---|---|",
    ]
    for h in manifest["hdris"]:
        lines.append(f"| `{h['file']}` | `{h['asset_id']}` | {h['author']} | {h['source']} | {h['licence']} |")

    lines += [
        "",
        "## Newly Fetched PBR Texture Sets (ambientCG)",
        "",
        "| Local Slot | Asset ID | Resolution | Author | Source | Licence |",
        "|---|---|---|---|---|---|",
    ]
    for r in results:
        if "error" in r:
            lines.append(f"| `blender/textures/cc0/{r['slot']}/` | ERROR | — | — | {r['error']} | — |")
        else:
            lines.append(f"| `blender/textures/cc0/{r['slot']}/` | `{r['asset_id']}` | {r['resolution']} | {r['author']} | {r['source']} | {r['licence']} |")

    lines += [
        "",
        "## Reused CC0 PBR Texture Sets (from Phase 7/8)",
        "",
        "Also reused directly from `blender/textures/cc0/` (all documented in `blender/docs/PHASE_7_8_LICENCES.md`): `asphalt`, `concrete`, `concrete_damaged`, `plaster`, `plaster_damaged`, `red_brick`, `corrugated_metal`, `painted_metal`, `rust_metal`, `wood_planks`, `wood_floor`, `fabric_burlap`, `mud_soil`, `forest_floor`, `gravel`, `limestone`, `rock_cliff`, `slate_roof`, `pool_tile`, `ceramic_floor`, `bark_pine`, `bark_birch`.",
        "",
        "## Procedurally Synthesized Seamless Maps",
        "",
        "Human skin micro-pore / vein albedo+normal+roughness maps, seamless multi-octave water ripple normal+roughness maps, wet-puddle roughness/specular modulation masks, and tactical stitching/knuckle bump maps generated locally under `blender/textures/phase01/` and `blender/textures/phase02/` are original works authored specifically for `rg-engine`.",
        "",
    ]
    LICENCE_DOC.write_text("\n".join(lines))
    print(f"Wrote {MANIFEST_OUT} and {LICENCE_DOC}")


if __name__ == "__main__":
    main()
