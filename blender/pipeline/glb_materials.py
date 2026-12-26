"""Clamp out-of-spec GLB roughness factors without re-encoding geometry or textures."""

import json
from pathlib import Path
from struct import pack, unpack_from


def normalize_roughness(source: Path, destination: Path) -> int:
    """Write only changed files. The exporter can pass its fresh output as both paths."""
    data = source.read_bytes()
    magic, version, total, size, kind = unpack_from("<4sIII4s", data)
    end = 20 + size
    if (magic, version, total, kind) != (b"glTF", 2, len(data), b"JSON") or end > total:
        raise ValueError(f"Invalid GLB 2 header in {source}")
    scene = json.loads(data[20:end])
    count = 0
    for material in scene.get("materials", []):
        pbr = material.get("pbrMetallicRoughness", {})
        value = pbr.get("roughnessFactor", 1.0)
        if value < 0 or value > 1:
            pbr["roughnessFactor"] = min(1.0, max(0.0, value))
            count += 1
    if count:
        chunk = json.dumps(scene, separators=(",", ":"), ensure_ascii=False).encode()
        chunk += b" " * (-len(chunk) % 4)
        header = pack("<4sIII4s", magic, version, total - size + len(chunk), len(chunk), kind)
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(header + chunk + data[end:])
    return count


if __name__ == "__main__":
    root = Path(__file__).resolve().parents[2]
    exports = root / "blender" / "exports"
    for directory in ("phase07_buildings", "phase08_nature"):
        for asset in sorted((exports / directory).glob("*.glb")):
            output = root / "target" / "atlas" / asset.relative_to(exports)
            changes = normalize_roughness(asset, output)
            if changes:
                print(f"{output} ({changes} factors corrected)")
