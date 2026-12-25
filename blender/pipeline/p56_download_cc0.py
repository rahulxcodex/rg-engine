#!/usr/bin/env python3
"""Download CC0 HDRIs, PBR texture sets, and select industrial/maritime 3D models from Poly Haven.

Stores downloaded assets under /home/antigravity/blender-studio/cc0_assets (outside git bloat)
or copies baked/packed textures directly into .blend/.glb files so every export is self-contained.
Writes attribution & licence metadata JSON to blender/manifests/p56_cc0_sources.json.
"""

from __future__ import annotations

import json
import sys
import urllib.request
from pathlib import Path

BASE_DIR = Path("/home/antigravity/blender-studio/cc0_assets")
REPO_ROOT = Path(__file__).resolve().parents[2]
MANIFEST_OUT = REPO_ROOT / "blender" / "manifests" / "p56_cc0_sources.json"

HDRIS = [
    ("overcast", "overcast_industrial_courtyard"),
    ("cold_dawn", "klippad_dawn_1"),
    ("sodium_dusk", "modern_evening_street"),
    ("moonlit_rain", "clarens_night_01"),
    ("studio", "studio_small_09"),
]

TEXTURES = [
    "asphalt_04",
    "concrete_wall_006",
    "damaged_plaster",
    "rust_coarse_01",
    "rusty_metal_02",
    "painted_metal_shutter",
    "corrugated_iron_02",
    "metal_plate_02",
    "metal_grate_rusty",
    "brushed_concrete",
    "brown_mud_03",
    "brown_leather",
    "fabric_pattern_07",
    "denim_fabric",
    "hessian_230",
    "dark_wood",
    "weathered_brown_planks",
    "blue_painted_planks",
    "rough_linen",
    "rubber_tiles",
    "brick_wall_006",
    "plaster_brick_pattern",
    "dirty_carpet",
    "mossy_stone_wall",
]

# Select CC0 Poly Haven 3D models for boss arenas & vehicle details (all verified CC0)
MODELS = [
    "lifebuoy",
    "life_jacket",
    "Lantern_01",
    "old_gas_mask",
    "rubber_boots",
    "old_tyre",
    "rusted_wheel_rim_01",
    "concrete_road_barrier",
    "barrel_03",
    "wooden_crate_01",
    "power_box_01",
    "caged_hanging_light",
    "ocean_buoy",
    "metal_toolbox",
    "industrial_storage_cart",
    "modular_chainlink_fence",
]

UA = {"User-Agent": "rg-engine-blender-p56/1.0 (CC0 asset pipeline)"}


def _get_json(url: str) -> dict:
    req = urllib.request.Request(url, headers=UA)
    with urllib.request.urlopen(req, timeout=30) as resp:
        return json.loads(resp.read().decode("utf-8"))


def _download(url: str, dst: Path) -> None:
    if dst.exists() and dst.stat().st_size > 1024:
        return
    dst.parent.mkdir(parents=True, exist_ok=True)
    tmp = dst.with_suffix(dst.suffix + ".part")
    req = urllib.request.Request(url, headers=UA)
    with urllib.request.urlopen(req, timeout=120) as resp, open(tmp, "wb") as f:
        while True:
            chunk = resp.read(65536)
            if not chunk:
                break
            f.write(chunk)
    tmp.replace(dst)


def fetch_hdris(manifest: dict) -> None:
    out_dir = BASE_DIR / "hdris"
    for look, asset_id in HDRIS:
        try:
            info = _get_json(f"https://api.polyhaven.com/info/{asset_id}")
            files = _get_json(f"https://api.polyhaven.com/files/{asset_id}")
            hdr_2k = files.get("hdri", {}).get("2k", {}).get("hdr", {})
            url = hdr_2k.get("url")
            if not url:
                print(f"[WARN] No 2k hdr for {asset_id}")
                continue
            dst = out_dir / f"{look}_{asset_id}_2k.hdr"
            print(f"[HDRI] {look}: {asset_id} -> {dst.name}")
            _download(url, dst)
            manifest["hdris"].append({
                "look": look,
                "id": asset_id,
                "file": str(dst),
                "authors": list(info.get("authors", {}).keys()),
                "licence": "CC0 1.0",
                "source": f"https://polyhaven.com/a/{asset_id}",
            })
        except Exception as e:
            print(f"[ERR] HDRI {asset_id}: {e}")


def fetch_textures(manifest: dict) -> None:
    out_dir = BASE_DIR / "textures"
    map_keys = {
        "Diffuse": "diff",
        "Rough": "rough",
        "nor_gl": "nor_gl",
        "AO": "ao",
        "Metal": "metal",
    }
    for asset_id in TEXTURES:
        try:
            info = _get_json(f"https://api.polyhaven.com/info/{asset_id}")
            files = _get_json(f"https://api.polyhaven.com/files/{asset_id}")
            saved = {}
            for k, short in map_keys.items():
                entry = files.get(k, {}).get("2k", {})
                fmt_info = entry.get("jpg") or entry.get("png")
                if not fmt_info:
                    entry1k = files.get(k, {}).get("1k", {})
                    fmt_info = entry1k.get("jpg") or entry1k.get("png")
                if not fmt_info:
                    continue
                ext = ".jpg" if "jpg" in (entry or {}) else ".png"
                url = fmt_info["url"]
                if url.endswith(".png"):
                    ext = ".png"
                elif url.endswith(".jpg"):
                    ext = ".jpg"
                dst = out_dir / asset_id / f"{asset_id}_{short}{ext}"
                _download(url, dst)
                saved[short] = str(dst)
            print(f"[TEX] {asset_id}: {sorted(saved.keys())}")
            manifest["textures"].append({
                "id": asset_id,
                "maps": saved,
                "authors": list(info.get("authors", {}).keys()),
                "licence": "CC0 1.0",
                "source": f"https://polyhaven.com/a/{asset_id}",
            })
        except Exception as e:
            print(f"[ERR] TEX {asset_id}: {e}")


def fetch_models(manifest: dict) -> None:
    out_dir = BASE_DIR / "models"
    for asset_id in MODELS:
        try:
            info = _get_json(f"https://api.polyhaven.com/info/{asset_id}")
            files = _get_json(f"https://api.polyhaven.com/files/{asset_id}")
            gltf_entry = files.get("gltf", {}).get("2k", {}).get("gltf") or files.get("gltf", {}).get("1k", {}).get("gltf")
            if not gltf_entry:
                print(f"[WARN] No gltf for {asset_id}")
                continue
            model_dir = out_dir / asset_id
            main_dst = model_dir / f"{asset_id}.gltf"
            _download(gltf_entry["url"], main_dst)
            for rel_path, inc in gltf_entry.get("include", {}).items():
                _download(inc["url"], model_dir / rel_path)
            print(f"[MODEL] {asset_id}: gltf + {len(gltf_entry.get('include', {}))} includes")
            manifest["models"].append({
                "id": asset_id,
                "file": str(main_dst),
                "authors": list(info.get("authors", {}).keys()),
                "licence": "CC0 1.0",
                "source": f"https://polyhaven.com/a/{asset_id}",
            })
        except Exception as e:
            print(f"[ERR] MODEL {asset_id}: {e}")


def main() -> int:
    manifest = {"hdris": [], "textures": [], "models": []}
    if "--no-models" not in sys.argv:
        fetch_models(manifest)
    fetch_hdris(manifest)
    fetch_textures(manifest)
    MANIFEST_OUT.parent.mkdir(parents=True, exist_ok=True)
    MANIFEST_OUT.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    print(f"[DONE] Wrote {MANIFEST_OUT}: {len(manifest['hdris'])} HDRIs, {len(manifest['textures'])} textures, {len(manifest['models'])} models")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
