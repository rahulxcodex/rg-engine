"""Open a generated district master in Blender and run this script to check it.

Defaults match District A (400 tiles) and A+B (800 tiles). Pass args after `--`
for other districts, e.g.:
  blender -b Districts_CDE_LakeVela_SpillCrown_ChalkStep.blend --python-exit-code 1 \
    -P blender/scripts/phase11_map/check_district_map.py -- \
    --tiles 1200 --bldg 16 --home 18 --veh 26 --min-instances 30000 --prefix KarstCD,KarstE
"""

import argparse
from collections import Counter
import sys
import bpy


def parse_args():
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    p = argparse.ArgumentParser()
    p.add_argument("--tiles", type=int, default=0, help="Expected total 100m tiles (default: 400 or 800)")
    p.add_argument("--bldg", type=int, default=None, help="Expected BLDG_ object count")
    p.add_argument("--home", type=int, default=None, help="Expected HOME_ object count")
    p.add_argument("--veh", type=int, default=None, help="Expected VEH_ object count")
    p.add_argument("--min-instances", type=int, default=None, help="Minimum instancing points")
    p.add_argument("--prefix", type=str, default="Karst", help="Comma-separated tile name prefixes")
    p.add_argument("--min-res", type=str, default="1920x1080", help="Minimum render WxH")
    return p.parse_args(argv)


def check():
    args = parse_args()
    scene = bpy.context.scene
    objects = list(scene.objects)
    prefixes = tuple(s.strip() + "_" for s in args.prefix.split(",") if s.strip())
    tiles = [o for o in objects if o.name.startswith(prefixes)]
    if args.tiles:
        assert len(tiles) == args.tiles, f"expected {args.tiles} tiles, got {len(tiles)}"
    else:
        assert len(tiles) in (400, 800), len(tiles)
    districts = max(1, len(tiles) // 400)
    min_w, min_h = (int(x) for x in args.min_res.lower().split("x"))
    assert scene.render.resolution_x >= min_w and scene.render.resolution_y >= min_h, (
        scene.render.resolution_x,
        scene.render.resolution_y,
    )
    assert scene.cycles.samples > 40, scene.cycles.samples
    expectations = [
        ("BLDG_", args.bldg if args.bldg is not None else 5 * districts),
        ("HOME_", args.home if args.home is not None else 6 * districts),
        ("VEH_", args.veh if args.veh is not None else 8 * districts),
    ]
    for prefix, expected in expectations:
        count = sum(o.name.startswith(prefix) for o in objects)
        assert count == expected, (prefix, count, expected)
    bad = [o.name for o in objects if o.name.startswith(("MISSING_", "PAD_", "PULLOUT_"))]
    assert not bad, f"Unexpected placeholder/missing objects: {bad[:10]}"
    unpacked = [
        img.name
        for img in bpy.data.images
        if img.users and img.source == "FILE" and not img.packed_file
    ]
    assert not unpacked, f"Unpacked images: {unpacked[:10]}"
    edges = {}
    counts = Counter()
    coords_seen = {}
    max_seam_err = 0.0
    required_masks = (
        "Ballast",
        "Road",
        "Drainage",
        "Moss",
        "Litter",
        "Apron",
        "Dust",
    )
    for tile in tiles:
        parts = tile.name.split("_")
        grp, east, north, lod = "_".join(parts[:-3]), parts[-3], parts[-2], parts[-1]
        key = (grp, int(east), int(north))
        assert key not in coords_seen, f"Duplicate tile coordinate {key}: {coords_seen[key]} vs {tile.name}"
        coords_seen[key] = tile.name
        counts[lod] += 1
        mesh = tile.data
        assert all(name in mesh.attributes for name in required_masks), tile.name
        x0, y0 = int(east), int(north)
        boundary = set()
        for v in mesh.vertices:
            x, y, z = v.co
            if x in (x0, x0 + 100) or y in (y0, y0 + 100):
                boundary.add((x, y))
                prev = edges.setdefault((x, y), z)
                err = abs(prev - z)
                if err > max_seam_err:
                    max_seam_err = err
                assert err < 0.001, (tile.name, x, y, prev, z, err)
        assert len(boundary) == 400, (tile.name, len(boundary))
    # Verify contiguous rectangular coverage for each prefix group (no gaps!)
    groups = {}
    for (grp, ex, ny) in coords_seen:
        groups.setdefault(grp, set()).add((ex, ny))
    for grp, pts in groups.items():
        xs = sorted({p[0] for p in pts})
        ys = sorted({p[1] for p in pts})
        expected_pts = {(x, y) for x in range(xs[0], xs[-1] + 1, 100) for y in range(ys[0], ys[-1] + 1, 100)}
        missing = expected_pts - pts
        assert not missing, f"Missing tile coordinates in {grp}: {sorted(missing)[:10]}"
    assert set(counts) == {"1m", "2m", "5m"}, dict(counts)
    instances = sum(len(o.data.vertices) for o in objects if o.instance_type == "VERTS")
    min_inst = args.min_instances if args.min_instances is not None else 10000 * districts
    assert instances > min_inst, (instances, min_inst)
    print(
        f"Verified {len(tiles)} tiles {dict(counts)}, max_seam_err={max_seam_err:.6f}m, "
        f"{instances} instances, {sum(o.name.startswith('BLDG_') for o in objects)} BLDG, "
        f"{sum(o.name.startswith('HOME_') for o in objects)} HOME, "
        f"{sum(o.name.startswith('VEH_') for o in objects)} VEH"
    )


if __name__ == "__main__":
    check()
