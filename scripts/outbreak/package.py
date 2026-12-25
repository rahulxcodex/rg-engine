"""Verify the release bundles, then archive just the hosted game files."""

import base64
import json
import re
import zipfile
from pathlib import Path

root = Path(__file__).resolve().parents[2]
dist = root / "web/outbreak/dist"
game = (root / "target/Deadzone.html").read_text()
inventory = json.loads((root / "art/deadzone/inventory.json").read_text())
data = json.loads(re.search(r"const EMBEDDED_ASSETS=(\{.*?\});\n", game)[1])
assert "window.review" not in (dist / "main.js").read_text()
assert 'src="main.js"' not in game and 'href="./main.css"' not in game
files = ["index.html", "main.css", "main.js", "outbreak.wasm"]
for item in inventory:
    path = "assets/" + Path(item["export"]).name
    files.append(path)
    assert (dist / path).stat().st_size == item["bytes"], path
    assert (dist / path).read_bytes() == (root / item["export"]).read_bytes(), path
assert set(data) == set(files[3:]) - {"assets/valley.png"}
for name, url in data.items():
    assert base64.b64decode(url.split(",")[1]) == (dist / name).read_bytes(), name
for name in re.findall(r'url\("?\./([^)"]+)', (dist / "main.css").read_text()):
    assert base64.b64encode((dist / name).read_bytes()).decode() in game, name
    files.append(name)
for path in (dist / "licenses").glob("*.txt"):
    files.append(path.relative_to(dist).as_posix())
assert "https://polyhaven.com/license" in game
with zipfile.ZipFile(
    root / "target/Deadzone-hosted.zip", "w", zipfile.ZIP_DEFLATED
) as z:
    for name in sorted(set(files)):
        z.write(dist / name, name)
print("Verified", len(inventory), "assets in both builds")
