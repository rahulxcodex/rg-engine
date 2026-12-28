# Rendering checks

Run from the story-mode directory with the pinned npm dependencies and staged game assets.
The clinic check needs both `pkg/clinic.glb` and `pkg/rifle-hero.glb` from `prepare_valley.py`.

```sh
node --test qa/phase01.test.mjs
node_modules/.bin/esbuild qa/phase01_webgl.js qa/phase01_clinic.js --bundle --outdir=pkg
printf '<body><script src="phase01_webgl.js"></script></body>' > pkg/smoke.html
printf '<body><script src="phase01_clinic.js"></script></body>' > pkg/clinic.html
python3 -m http.server 8124 --bind 127.0.0.1 -d pkg
```

Open `/smoke.html` in WebGL 2 and check the 12 RGB readings across both quality paths.
Open `/clinic.html` and evaluate `await window.replay` in the console. The replay checks texture
bindings on the clinic and rifle, then draws the clinic at three bookmarks at dawn, noon
and night. Each result reports elapsed game seconds, north coordinate, mean display value,
and fractions of near-black and near-white pixels. It rejects empty frames, GL errors and
frames with over 1% near-white pixels.

These fixtures omit the full campaign, actors, UI and terrain. Display values cannot
establish linear radiance error or replace the reference chart, motion and gameplay checks.
