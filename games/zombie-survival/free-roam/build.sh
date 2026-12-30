#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ "${SKIP_NPM_CI:-0}" != "1" ]]; then
  npm ci --no-audit --no-fund
fi
cargo build --manifest-path ../../../Cargo.toml --target-dir ../../../target --locked --release --target wasm32-unknown-unknown -p rg-modes --example outbreak
mkdir -p app
cp ../../../target/wasm32-unknown-unknown/release/examples/outbreak.wasm app/rg.wasm
if command -v blender >/dev/null 2>&1; then
  PYTHONDONTWRITEBYTECODE=1 blender -b --factory-startup --python-exit-code 1 -P export.py
elif [[ -x /home/antigravity/tools/blender ]]; then
  PYTHONDONTWRITEBYTECODE=1 /home/antigravity/tools/blender -b --factory-startup --python-exit-code 1 -P export.py
else
  echo "Blender not found on PATH" >&2
  exit 1
fi
python3 ../story-mode/prepare_valley.py --free-roam

# Stage CC0 PBR ground layers (color, normal, roughness, ao where present)
python3 - <<'EOF'
from pathlib import Path
from PIL import Image

cc0 = Path("../../../blender/textures/cc0")
app = Path("app")
sets = [
    ("limestone", "limestone"),
    ("sand_soil", "sand"),
    ("forest_floor", "forest"),
    ("moss_foliage", "moss"),
    ("mud_soil", "mud"),
    ("concrete_damaged", "apron"),
    ("gravel", "gravel"),
    ("asphalt", "road"),
    ("concrete", "concrete"),
    ("rock_cliff", "cliff"),
]
for src_dir, prefix in sets:
    for ch in ("color", "normal", "roughness", "ao"):
        sp = cc0 / src_dir / f"{ch}.jpg"
        if not sp.exists():
            continue
        dp = app / f"tex_{prefix}_{ch}.jpg"
        if dp.exists() and dp.stat().st_mtime >= sp.stat().st_mtime:
            continue
        im = Image.open(sp)
        size = 1024 if ch in ("color", "normal") else 512
        if max(im.size) > size:
            im.thumbnail((size, size), Image.Resampling.LANCZOS)
        im.convert("RGB").save(dp, format="JPEG", quality=88 if ch == "color" else 84, optimize=True)
# Backwards-compatible legacy filenames checked by test.mjs
for src, dst in [("forest_floor/color.jpg", "forest.jpg"), ("asphalt/color.jpg", "road.jpg")]:
    (app / dst).write_bytes((cc0 / src).read_bytes())
EOF

# Stage Phase 08 alpha-cutout foliage cards
for f in grass_clump_dry.png grass_clump_meadow.png grass_clump_sedge.png fern_frond.png shrub_spray.png; do
  cp "../../../blender/textures/phase08/$f" "app/$f"
done

cp ../art/deadzone/{shot,reload,growl}.wav app/
cp index.html main.cjs package.json app/
cp node_modules/three/LICENSE app/THREE-LICENSE.txt
cp node_modules/three-mesh-bvh/LICENSE app/THREE-MESH-BVH-LICENSE.txt
cp ../../../blender/docs/*LICENCES*.md app/
node_modules/.bin/esbuild game.js --bundle --minify --outfile=app/game.js
npm test
