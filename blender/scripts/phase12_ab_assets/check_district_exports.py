"""Run with Python + Pillow against a hydrated Phase 12 checkout."""

from io import BytesIO
from pathlib import Path
import json
import struct

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]


def check(path):
    raw = path.read_bytes()
    magic, version, length, size, kind = struct.unpack_from("<4sIII4s", raw)
    assert (magic, version, length, kind) == (b"glTF", 2, len(raw), b"JSON"), path
    doc = json.loads(raw[20 : 20 + size])
    data = memoryview(raw)[28 + size :]
    for view in doc["bufferViews"]:
        assert view.get("byteOffset", 0) + view["byteLength"] <= len(data), path
    for image in doc["images"]:
        v = doc["bufferViews"][image["bufferView"]]
        start = v.get("byteOffset", 0)
        im = Image.open(BytesIO(data[start : start + v["byteLength"]]))
        assert max(im.size) <= 1024, (path, im.size)
        im.verify()
    if path.stem.startswith("BLDG_"):
        assert any(
            m.get("occlusionTexture", {}).get("index", -1)
            == m.get("pbrMetallicRoughness", {})
            .get("metallicRoughnessTexture", {})
            .get("index")
            for m in doc["materials"]
        ), path
    if path.stem.startswith("VEH_"):
        assert all("Icosphere" not in n.get("name", "") for n in doc["nodes"])
        assert any("CinderBlocks" in n.get("name", "") for n in doc["nodes"])

        # ART10 derivatives have world-baked positions, glTF uses Y up.
        def bottom(mesh):
            return min(
                doc["accessors"][p["attributes"]["POSITION"]]["min"][1]
                for p in mesh["primitives"]
            )

        assert abs(min(bottom(m) for m in doc["meshes"])) < 1e-5
        assert (
            abs(min(bottom(m) for m in doc["meshes"] if "Wheel_" in m["name"])) < 1e-5
        )
    if path.stem.endswith("_Hind"):
        assert doc["skins"] and len(doc["animations"]) == 4
        assert any(i["name"] == "coat_deer_hind_pale_ear" for i in doc["images"])
        assert "WEIGHTS_0" in doc["meshes"][0]["primitives"][0]["attributes"]
    return length


if __name__ == "__main__":
    manifest = json.loads(
        (ROOT / "blender/manifests/phase12_ab_assets_manifest.json").read_text()
    )
    paths = [
        ROOT / a["path"]
        for a in manifest["glb_assets"]
        if a["category"] in ("district_a", "district_b", "vehicles_wildlife", "homes")
    ]
    assert len(paths) == 38
    print(f"{len(paths)} GLBs, {sum(check(p) for p in paths)/1048576:.2f} MiB")
