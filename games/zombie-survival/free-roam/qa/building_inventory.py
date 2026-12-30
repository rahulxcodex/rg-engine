"""Inventory door pivots in staged buildings without inferring entry from a name."""
import csv
import json
import re
import struct
from pathlib import Path

root = Path(__file__).resolve().parents[1]
app = root / "app"
world = json.loads((app / "world.json").read_text())
roles = {"homes", "anchors", "extra_structures"}
pattern = re.compile(r"^Door_(South|North|Front|Rear|East|West)", re.I)

with (root / "qa" / "building_inventory.csv").open("w", newline="") as output:
    rows = csv.writer(output, lineterminator="\n")
    rows.writerow(["ID", "Role", "East", "North", "File", "Exterior pivot candidates", "Review"])
    for obj in world["objects"]:
        if obj["role"] not in roles:
            continue
        with (app / obj["file"]).open("rb") as source:
            magic, version, _, length, tag = struct.unpack("<4sIII4s", source.read(20))
            assert (magic, version, tag) == (b"glTF", 2, b"JSON")
            nodes = json.loads(source.read(length))["nodes"]
        doors = [n["name"] for n in nodes if pattern.match(n.get("name", ""))]
        review = "Test hinge and collision" if doors else "Inspect for open passage or baked facade"
        rows.writerow([obj["name"], obj["role"], obj["x"], obj["z"], obj["file"],
                       " | ".join(doors), review])
