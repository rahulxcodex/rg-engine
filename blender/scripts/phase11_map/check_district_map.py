"""Open either generated master in Blender and run this script to check it."""

from collections import Counter
import bpy


def check():
    scene = bpy.context.scene
    objects = list(scene.objects)
    tiles = [o for o in objects if o.name.startswith("Karst_")]
    assert len(tiles) in (400, 800), len(tiles)
    districts = len(tiles) // 400
    assert scene.render.resolution_x >= 1920 and scene.render.resolution_y >= 1080
    assert scene.cycles.samples > 40
    for prefix, expected in (("BLDG_", 5), ("HOME_", 6), ("VEH_", 8)):
        count = sum(o.name.startswith(prefix) for o in objects)
        assert count == expected * districts, (prefix, count)
    assert not any(o.name.startswith(("MISSING_", "PAD_", "PULLOUT_")) for o in objects)
    assert not [
        img.name
        for img in bpy.data.images
        if img.users and img.source == "FILE" and not img.packed_file
    ]
    edges = {}
    counts = Counter()
    for tile in tiles:
        _, east, north, lod = tile.name.split("_")
        counts[lod] += 1
        mesh = tile.data
        assert all(
            name in mesh.attributes
            for name in (
                "Ballast",
                "Road",
                "Drainage",
                "Moss",
                "Litter",
                "Apron",
                "Dust",
            )
        )
        x0, y0 = int(east), int(north)
        boundary = set()
        for v in mesh.vertices:
            x, y, z = v.co
            if x in (x0, x0 + 100) or y in (y0, y0 + 100):
                boundary.add((x, y))
                assert abs(edges.setdefault((x, y), z) - z) < 0.001, (x, y, z)
        assert len(boundary) == 400, tile.name
    assert set(counts) == {"1m", "2m", "5m"}
    instances = sum(len(o.data.vertices) for o in objects if o.instance_type == "VERTS")
    assert instances > 10000 * districts
    print("Verified", dict(counts), "tiles and", instances, "instances")


if __name__ == "__main__":
    check()
