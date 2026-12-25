"""Fetch curated CC0 HDRIs (Poly Haven) and CC0 PBR texture sets (ambientCG).

All assets are strictly CC0 public domain. Logs exact source URL, author, asset ID,
resolution, and licence to blender/docs/PHASE_7_8_LICENCES.md.
"""

from __future__ import annotations

import json
import urllib.request
import zipfile
from io import BytesIO
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
CC0_DIR = REPO_ROOT / "blender" / "textures" / "cc0"
HDRI_DIR = REPO_ROOT / "blender" / "hdri"
LICENCE_DOC = REPO_ROOT / "blender" / "docs" / "PHASE_7_8_LICENCES.md"

CC0_DIR.mkdir(parents=True, exist_ok=True)
HDRI_DIR.mkdir(parents=True, exist_ok=True)

HEADERS = {"User-Agent": "rg-engine-blender-pipeline/1.0 (CC0 asset fetcher)"}


def fetch_json(url: str):
    req = urllib.request.Request(url, headers=HEADERS)
    with urllib.request.urlopen(req, timeout=25) as r:
        return json.loads(r.read().decode("utf-8"))


def download_bytes(url: str) -> bytes:
    req = urllib.request.Request(url, headers=HEADERS)
    with urllib.request.urlopen(req, timeout=60) as r:
        return r.read()


def search_polyhaven_hdri(query_cats: list[str], preferred: list[str]) -> tuple[str, dict] | None:
    for cat in query_cats:
        data = fetch_json(f"https://api.polyhaven.com/assets?t=hdris&c={cat}")
        for pid in preferred:
            if pid in data:
                return pid, data[pid]
        if data:
            k = sorted(data.keys())[0]
            return k, data[k]
    return None


def download_polyhaven_hdri(asset_id: str, out_name: str, res: str = "2k") -> dict | None:
    out_path = HDRI_DIR / out_name
    if out_path.exists() and out_path.stat().st_size > 100_000:
        print(f"SKIP HDRI {out_name} (exists)")
        return {"id": asset_id, "file": out_name, "source": f"https://polyhaven.com/a/{asset_id}", "licence": "CC0 1.0", "author": "Poly Haven", "cached": True}
    files = fetch_json(f"https://api.polyhaven.com/files/{asset_id}")
    info = fetch_json(f"https://api.polyhaven.com/info/{asset_id}")
    hdri_map = files.get("hdri", {})
    for rtry in (res, "2k", "1k"):
        entry = hdri_map.get(rtry, {})
        dl = entry.get("hdr") or entry.get("exr")
        if dl and "url" in dl:
            print(f"DL HDRI {asset_id} ({rtry}) -> {out_name}")
            out_path.write_bytes(download_bytes(dl["url"]))
            authors = ", ".join(info.get("authors", {}).keys()) or "Poly Haven"
            return {
                "id": asset_id,
                "file": f"blender/hdri/{out_name}",
                "source": f"https://polyhaven.com/a/{asset_id}",
                "author": authors,
                "licence": "CC0 1.0 Universal",
                "res": rtry,
            }
    return None


def download_ambientcg_mat(slot_name: str, query: str, preferred_ids: list[str], res_pref: str = "2K-JPG") -> dict | None:
    target_dir = CC0_DIR / slot_name
    if target_dir.exists() and any(target_dir.glob("*Color*.jpg")):
        print(f"SKIP MAT {slot_name} (exists)")
        return {"slot": slot_name, "id": "cached", "source": "https://ambientcg.com", "author": "Lennart Demes / ambientCG", "licence": "CC0 1.0"}
    target_dir.mkdir(parents=True, exist_ok=True)
    # Try preferred IDs directly first
    asset_info = None
    asset_id = None
    for pid in preferred_ids:
        try:
            d = fetch_json(f"https://ambientcg.com/api/v2/full_json?id={pid}&include=downloadData")
            found = d.get("foundAssets", [])
            if found:
                asset_info = found[0]
                asset_id = pid
                break
        except Exception:
            pass
    if asset_info is None:
        q = urllib.parse.quote(query)
        d = fetch_json(f"https://ambientcg.com/api/v2/full_json?type=Material&q={q}&include=downloadData&limit=5")
        found = d.get("foundAssets", [])
        if found:
            asset_info = found[0]
            asset_id = asset_info["assetId"]
    if not asset_info:
        print(f"MISS MAT {slot_name} ({query})")
        return None

    dl_list = asset_info.get("downloadFolders", {}).get("default", {}).get("downloadFiletypeCategories", {})
    zip_url = None
    chosen_attr = None
    # Flatten downloads list
    dls = dl_list.get("zip", {}).get("downloads", []) if isinstance(dl_list, dict) else []
    for want in (res_pref, "2K-JPG", "1K-JPG", "2K-PNG"):
        for item in dls:
            if item.get("attribute") == want:
                zip_url = item.get("downloadLink") or item.get("fullDownloadPath")
                chosen_attr = want
                break
        if zip_url:
            break
    if not zip_url and dls:
        zip_url = dls[0].get("downloadLink") or dls[0].get("fullDownloadPath")
        chosen_attr = dls[0].get("attribute")
    if not zip_url:
        print(f"NO ZIP {slot_name} ({asset_id})")
        return None

    print(f"DL MAT {slot_name} <- {asset_id} ({chosen_attr})")
    blob = download_bytes(zip_url)
    with zipfile.ZipFile(BytesIO(blob)) as zf:
        for member in zf.namelist():
            low = member.lower()
            if low.endswith((".jpg", ".png")) and any(
                k in low for k in ("color", "normalgl", "roughness", "ambientocclusion", "metalness", "displacement")
            ):
                # Store cleanly with canonical suffix
                if "normalgl" in low:
                    out_n = "normal.jpg" if low.endswith(".jpg") else "normal.png"
                elif "roughness" in low:
                    out_n = "roughness.jpg" if low.endswith(".jpg") else "roughness.png"
                elif "ambientocclusion" in low:
                    out_n = "ao.jpg" if low.endswith(".jpg") else "ao.png"
                elif "metalness" in low:
                    out_n = "metallic.jpg" if low.endswith(".jpg") else "metallic.png"
                elif "displacement" in low:
                    out_n = "displacement.jpg" if low.endswith(".jpg") else "displacement.png"
                elif "color" in low:
                    out_n = "color.jpg" if low.endswith(".jpg") else "color.png"
                else:
                    continue
                (target_dir / out_n).write_bytes(zf.read(member))
    return {
        "slot": slot_name,
        "id": asset_id,
        "res": chosen_attr,
        "source": f"https://ambientcg.com/view?id={asset_id}",
        "author": "Lennart Demes / ambientCG",
        "licence": "CC0 1.0 Universal",
    }


def main():
    import urllib.parse  # noqa: F401
    globals()["urllib"] = urllib

    hdris = [
        ("overcast_soil_puresky", "overcast.hdr", ["overcast", "outdoor"], ["overcast_soil_puresky", "kloofendal_48d_partly_cloudy_puresky", "cloud_layers", "drakensberg_solitary_mountain"]),
        ("syferfontein_0d_clear_puresky", "cold_dawn.hdr", ["sunrise-sunset", "morning-afternoon"], ["kloofendal_misty_morning_puresky", "lilienstein", "industrial_sunset_02_puresky"]),
        ("industrial_sunset_puresky", "sodium_dusk.hdr", ["dusk", "sunrise-sunset"], ["industrial_sunset_02_puresky", "kiara_1_dawn", "quarry_04_puresky"]),
        ("moonlit_golf", "moonlit_rain.hdr", ["night"], ["moonlit_golf", "qwantani_night_puresky", "rooitou_park_night"]),
    ]
    hdri_records = []
    # Pick known-great real Poly Haven IDs with fallback
    for pref_id, fname, cats, fallbacks in hdris:
        rec = None
        for cand in [pref_id] + fallbacks:
            try:
                rec = download_polyhaven_hdri(cand, fname, res="1k")
                if rec:
                    break
            except Exception as e:
                print(f"  try {cand} failed: {e}")
        if rec:
            hdri_records.append(rec)

    mats_spec = [
        ("plaster", "plaster wall", ["Plaster001", "Plaster002", "Plaster007"]),
        ("plaster_damaged", "damaged plaster", ["Plaster003", "Plaster004", "PaintedPlaster009"]),
        ("red_brick", "brick wall", ["Bricks059", "Bricks075", "Bricks051"]),
        ("concrete", "concrete", ["Concrete034", "Concrete042", "Concrete044"]),
        ("concrete_damaged", "weathered concrete", ["Concrete031", "Concrete032", "Concrete026"]),
        ("limestone", "limestone rock", ["Rock030", "Rock035", "Rock051"]),
        ("rock_cliff", "cliff rock", ["Rock029", "Rock037", "Rock020"]),
        ("slate_roof", "roof slate", ["RoofingTiles009", "RoofingTiles007", "RoofingTiles003"]),
        ("corrugated_metal", "corrugated steel", ["CorrugatedSteel007", "CorrugatedSteel005", "CorrugatedSteel003"]),
        ("wood_planks", "wood planks weathered", ["Planks023", "Planks019", "Planks037"]),
        ("wood_floor", "wood floor", ["WoodFloor040", "WoodFloor051", "WoodFloor039"]),
        ("asphalt", "asphalt road", ["Asphalt012", "Asphalt026", "Asphalt023"]),
        ("gravel", "gravel", ["Gravel023", "Gravel015", "Gravel021"]),
        ("mud_soil", "mud ground", ["Ground054", "Ground048", "Ground037"]),
        ("forest_floor", "forest ground", ["Ground048", "Ground068", "ForestGround001"]),
        ("bark_pine", "pine bark", ["Bark012", "Bark007", "Bark001"]),
        ("bark_birch", "birch bark", ["Bark013", "Bark008", "Bark006"]),
        ("rust_metal", "rusty metal", ["Rust004", "Metal034", "Rust006"]),
        ("painted_metal", "metal painted", ["Metal032", "Metal035", "Metal027"]),
        ("pool_tile", "ceramic tiles", ["Tiles074", "Tiles093", "Tiles107"]),
        ("ceramic_floor", "floor tiles", ["Tiles036", "Tiles078", "Tiles081"]),
        ("fabric_burlap", "burlap fabric", ["Fabric030", "Fabric042", "Fabric026"]),
    ]
    mat_records = []
    for slot, q, pids in mats_spec:
        try:
            rec = download_ambientcg_mat(slot, q, pids, res_pref="1K-JPG")
            if rec:
                mat_records.append(rec)
        except Exception as e:
            print(f"  ERR MAT {slot}: {e}")

    # Save licence doc
    lines = [
        "# Phase 7 & 8 — External CC0 Asset Licences",
        "",
        "All downloaded HDRIs and photogrammetry PBR textures below are licensed under **CC0 1.0 Universal (Public Domain)** and stored locally inside `blender/` so every `.blend` master works offline after a fresh clone.",
        "",
        "## HDRI Environments (Poly Haven)",
        "",
        "| Local File | Asset ID | Author | Resolution | Source | Licence |",
        "|---|---|---|---|---|---|",
    ]
    for h in hdri_records:
        lines.append(f"| `{h['file']}` | `{h['id']}` | {h['author']} | {h.get('res', '1k')} | {h['source']} | {h['licence']} |")
    lines += [
        "",
        "## PBR Material Sets (ambientCG)",
        "",
        "| Local Slot | Asset ID | Author | Resolution | Source | Licence |",
        "|---|---|---|---|---|---|",
    ]
    for m in mat_records:
        lines.append(f"| `blender/textures/cc0/{m['slot']}/` | `{m['id']}` | {m['author']} | {m.get('res', '1K-JPG')} | {m['source']} | {m['licence']} |")
    lines += [
        "",
        "## Procedurally Generated Textures & Signage",
        "",
        "All botanical alpha-cutout atlases (Scots pine needles, birch leaves, fern fronds, wetland reeds, grass tuft cards), building signage textures, interior floor plans/posters, and baked normal/roughness/AO/albedo maps under `blender/textures/phase07/` and `blender/textures/phase08/` are original works authored specifically for `rg-engine` (DEADZONE / Second Bell).",
        "",
    ]
    LICENCE_DOC.write_text("\n".join(lines), encoding="utf-8")
    (REPO_ROOT / "blender" / "manifests" / "phase78_cc0_sources.json").write_text(
        json.dumps({"hdris": hdri_records, "materials": mat_records}, indent=2), encoding="utf-8"
    )
    print(f"DONE CC0: {len(hdri_records)} HDRIs, {len(mat_records)} PBR sets")


if __name__ == "__main__":
    main()
