#!/usr/bin/env bash
# Stage only the campaign runtime in a fresh Electron app directory.
set -euo pipefail
cd "$(dirname "$0")"
out=${1:?Supply a new app directory}
for asset in second_bell.js second_bell_bg.wasm valley-render.js catalog.glb worker.glb deer.glb rifle.glb forest_floor_normal.jpg forest_floor_roughness.jpg asphalt_normal.jpg asphalt_roughness.jpg gravel_normal.jpg gravel_roughness.jpg Deadzone.html pack-v1.glb medkit-v1.glb routes.json; do
  test -s "pkg/$asset" || { echo "Missing pkg/$asset. Run story-mode/build.sh first." >&2; exit 1; }
done
mkdir "$out"
mkdir "$out/pkg"
audio=assets/audio/second-bell
mkdir -p "$out/$audio"
cp -R "$audio/staging" "$audio/README.txt" "$audio/MODEL_CARD" "$out/$audio/"
cp ./*.js index.html opening.json phase1-jobs.json phase4-stops.json phase4-jobs.json phase5-stops.json phase5-jobs.json phase6-stops.json phase6-jobs.json phase7-stops.json phase7-jobs.json phase8-stops.json phase9-stops.json phase10-stops.json ../free-roam/main.cjs "$out/"
for ext in html js wasm glb jpg png json wav ktx2; do
  if compgen -G "pkg/*.$ext" > /dev/null; then
    cp pkg/*."$ext" "$out/pkg/"
  fi
done
if [ -d pkg/basis ]; then
  mkdir -p "$out/pkg/basis"
  cp pkg/basis/* "$out/pkg/basis/"
fi
if [ -d pkg/districts ]; then
  mkdir -p "$out/pkg/districts"
  cp pkg/districts/*.glb "$out/pkg/districts/" 2>/dev/null || true
fi
if [ -d pkg/ktx2 ]; then
  mkdir -p "$out/pkg/ktx2"
  cp pkg/ktx2/*.glb "$out/pkg/ktx2/" 2>/dev/null || true
  cp pkg/ktx2/*.json "$out/pkg/ktx2/" 2>/dev/null || true
  if [ -d pkg/ktx2/districts ]; then
    mkdir -p "$out/pkg/ktx2/districts"
    cp pkg/ktx2/districts/*.glb "$out/pkg/ktx2/districts/" 2>/dev/null || true
  fi
fi
# The runtime reads this manifest even when all textures use standard GLB.
if [[ ! -f "$out/pkg/ktx2/ktx2_staging_report.json" ]]; then
  mkdir -p "$out/pkg/ktx2"
  printf '[]\n' > "$out/pkg/ktx2/ktx2_staging_report.json"
fi
if [ -d data/props ]; then
  mkdir -p "$out/data/props"
  cp data/props/*.glb "$out/data/props/" 2>/dev/null || true
fi
cp node_modules/three/LICENSE "$out/THREE-LICENSE.txt"
printf '%s\n' '{"name":"second-bell","version":"0.1.0","private":true,"main":"main.cjs","fullscreen":true}' > "$out/package.json"
