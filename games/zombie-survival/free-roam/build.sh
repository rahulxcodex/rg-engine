#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
npm ci --no-audit --no-fund
cargo build --manifest-path ../../../Cargo.toml --target-dir ../../../target --locked --release --target wasm32-unknown-unknown -p rg-modes --example outbreak
mkdir -p app
cp ../../../target/wasm32-unknown-unknown/release/examples/outbreak.wasm app/rg.wasm
PYTHONDONTWRITEBYTECODE=1 blender -b --factory-startup --python-exit-code 1 -P export.py
python3 ../story-mode/prepare_valley.py --free-roam
cp ../../../blender/textures/cc0/forest_floor/color.jpg app/forest.jpg
cp ../../../blender/textures/cc0/asphalt/color.jpg app/road.jpg
cp ../art/deadzone/{shot,reload,growl}.wav app/
cp index.html main.cjs package.json app/
cp node_modules/three/LICENSE app/THREE-LICENSE.txt
cp ../../../blender/docs/*LICENCES*.md app/
node_modules/.bin/esbuild game.js --bundle --outfile=app/game.js
npm test
