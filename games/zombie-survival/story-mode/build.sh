#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --target-dir ../../../target --locked --release --target wasm32-unknown-unknown -p second-bell
wasm-bindgen ../../../target/wasm32-unknown-unknown/release/second_bell.wasm --target web --out-dir pkg

# Compile the local renderer and stage the repository art for the same-origin server.
if [ ! -x node_modules/.bin/esbuild ] || [ package-lock.json -nt node_modules/.package-lock.json ]; then
    npm ci --no-audit --no-fund
fi
node_modules/.bin/esbuild valley-render.js --bundle --format=esm --minify --outfile=pkg/valley-render.js
catalog=../../../blender/scripts/phase07_buildings/build_50plus_buildings_catalog.py
if [ ! -s pkg/catalog.glb ] || [ ! -s pkg/catalog_manifest.json ] || [ ! -s pkg/districts/homes_shared.glb ] || [ "$catalog" -nt pkg/catalog.glb ] || [ export_valley.py -nt pkg/catalog.glb ] || [ plan/master/Locations.csv -nt pkg/catalog.glb ]; then
    PYTHONDONTWRITEBYTECODE=1 blender -b --factory-startup --python-exit-code 1 -P export_valley.py -- --split-districts
fi
cast=../blender/scripts/phase06_characters_zombies_bosses.py
if [ ! -s pkg/worker.glb ] || [ "$cast" -nt pkg/worker.glb ] || [ export_cast.py -nt pkg/worker.glb ]; then
    blender -b --factory-startup --python-exit-code 1 -P export_cast.py
fi
if [ ! -s pkg/crown-atlas.png ] || [ bake_crown_atlas.py -nt pkg/crown-atlas.png ]; then
    blender -b --factory-startup --python-exit-code 1 -P bake_crown_atlas.py
fi
python3 prepare_valley.py --ktx2
python3 prepare_campaign.py

# Load the independent West Road map only when the player opens Survival.
(
    cd ../web/outbreak
    if [ ! -x node_modules/.bin/esbuild ] || [ ! -d node_modules/lucide ]; then
        npm install --no-save --ignore-scripts --no-audit --no-fund
    fi
    npm run portable
)
cp ../target/Deadzone.html pkg/Deadzone.html
