#!/usr/bin/env bash
# Stage only the campaign runtime in a fresh Electron app directory.
set -euo pipefail
cd "$(dirname "$0")"
out=${1:?Supply a new app directory}
for asset in second_bell.js second_bell_bg.wasm valley-render.js catalog.glb worker.glb rifle.glb routes.json; do
  test -s "pkg/$asset" || { echo "Missing pkg/$asset. Run story-mode/build.sh first." >&2; exit 1; }
done
mkdir "$out"
mkdir "$out/pkg"
cp ./*.js index.html opening.json ../free-roam/main.cjs "$out/"
cp pkg/*.{js,wasm,glb,jpg,json,wav} "$out/pkg/"
cp node_modules/three/LICENSE "$out/THREE-LICENSE.txt"
printf '%s\n' '{"name":"second-bell","version":"0.1.0","private":true,"main":"main.cjs"}' > "$out/package.json"
