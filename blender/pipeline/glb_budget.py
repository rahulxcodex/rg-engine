"""Finish single-buffer Blender GLBs. Blender can copy source JPEGs past image.scale."""

from io import BytesIO
import json
import struct

from PIL import Image


def texture_limits(doc, limit=1024):
    """Keep the highest budget when different channels share one image."""
    budgets = {}

    def allow(texture, size):
        if texture is None:
            return
        image = doc["textures"][texture["index"]]["source"]
        view = doc["images"][image]["bufferView"]
        budgets[view] = max(size, budgets.get(view, 0))

    for mat in doc.get("materials", []):
        pbr = mat.get("pbrMetallicRoughness", {})
        allow(pbr.get("baseColorTexture"), limit)
        allow(mat.get("normalTexture"), limit)
        allow(mat.get("emissiveTexture"), limit)
        allow(mat.get("occlusionTexture"), min(limit, 512))
        allow(pbr.get("metallicRoughnessTexture"), min(limit, 512))
    return {
        im["bufferView"]: budgets.get(im["bufferView"], limit)
        for im in doc.get("images", [])
    }


def limit_textures(path, limit=1024):
    raw = path.read_bytes()
    (size,) = struct.unpack_from("<I", raw, 12)
    doc = json.loads(raw[20 : 20 + size])
    binary = memoryview(raw)[28 + size :]
    images = texture_limits(doc, limit)
    for mat in doc.get("materials", []):
        pbr = mat.get("pbrMetallicRoughness", {})
        if pbr.get("roughnessFactor", 1) > 1:
            pbr["roughnessFactor"] = 1
    buf = bytearray()
    for index, view in enumerate(doc["bufferViews"]):
        start = view.get("byteOffset", 0)
        data = binary[start : start + view["byteLength"]]
        if index in images:
            with Image.open(BytesIO(data)) as im:
                cap = images[index]
                if max(im.size) > cap or (
                    im.format == "JPEG" and len(data) > im.width * im.height
                ):
                    out = BytesIO()
                    im.thumbnail((cap, cap), Image.Resampling.LANCZOS)
                    im.save(out, im.format, quality=92, subsampling=0)
                    data = out.getvalue()
        buf.extend(bytes(-len(buf) % 4))
        view.update(byteOffset=len(buf), byteLength=len(data))
        buf.extend(data)
    doc["buffers"][0]["byteLength"] = len(buf)
    buf.extend(bytes(-len(buf) % 4))
    meta = json.dumps(doc, separators=(",", ":")).encode()
    meta += b" " * (-len(meta) % 4)
    header = struct.pack(
        "<4sIII4s", b"glTF", 2, 28 + len(meta) + len(buf), len(meta), b"JSON"
    )
    path.write_bytes(header + meta + struct.pack("<I4s", len(buf), b"BIN\0") + buf)
