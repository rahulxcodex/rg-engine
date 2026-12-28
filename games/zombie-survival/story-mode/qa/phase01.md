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

## Visual assessment follow-up

The browser checks use Chromium with SwiftShader. These are exploratory results.
The comparison fixture uses the staged clinic, a flat matte ground, an exterior
reflection capture on High and a 64° camera at 640 × 360. It excludes campaign
logic, the full surrounding valley, moving characters and HUD. The comparison
baseline is 908fa0c. Each preset has six bookmarks per lighting state. The night
sample also has rain. The pan bookmark is a second still, not a motion test.

| Item | Evidence and remaining work |
| --- | --- |
| 001 Global illumination | Sealed partition rejected bright probes. Still needs twelve linear patches against a converged path trace. |
| 002 Shadows | Cascades now refit at 64° → 40° → 64°. Foot and fence gap measurements and acne inspection remain open. |
| 003 Materials | Clinic and rifle channel checks cover 245 bindings. Approved wet and dry swatches and the remaining hero assets are missing. |
| 004 Textures | On the staged rifle, 37.14% of textured area was below target. Retiling reduced this to zero across 22 mapped meshes. Minimum 1030.39 texels/m. Two solid meshes excluded. Hand maps and mip streaming during a pan remain open. |
| 005 Ambient occlusion | A 1920 × 1080 synthetic edge showed one pixel over 5% deviation on the sampled row and zero deviation beyond two pixels. More geometry and angles needed. |
| 006 Reflections | Clinic stills exercise an environment capture. Full rotations at glass, steel and puddles remain open. |
| 007 Volumetrics | Depth and shadow sampling exercised in High views. No flashlight sweep or sealed-door trail measurement. |
| 008 Sky | Both quality paths passed the 2° direction limit at all 1440 game minutes. Pixel-space shadow bearings remain unmeasured. |
| 009 Weather | Ten storms over 600 sampled frames had 146 indoor endpoints before and zero after. The camera translation test passed. Roof geometry beyond the rectangular fixture remains untested. |
| 010 Day and night | Daylight curve passed minute sampling including wrap. Total scene luminance including lamps and lightning remains unverified. |
| 011 Post-processing | Nine clinic frames checked for empty or blown-out output. Reference chart and UI invariance remain open. |
| 012 Anti-aliasing | Temporal and spatial paths rendered. Subpixel drift and moving-fence ghost frames remain unmeasured. |
| 013 Water | 94 centre samples across three speeds showed transitions without black frames. Does not establish seam or depth inversion absence. |
| 014 Particles | After 100 shots, 128 live pooled particles returned to zero within one second. Mixed distant emitters remain unverified. |
| 015 Decals | Full containment on 100 oblique box-corner hits improved from 0 to 100. Session restore passed. A bounding box cannot prove containment on concave meshes or irregular edges. |

All 15 items remain unverified under the plan. The mandatory reference hardware,
independent review and held-out reproduction evidence is missing. Do not assign a
9/10 from these checks or treat the screenshots as approved references.

### Reproduce the additional fixtures

After staging the assets, run the following from story-mode and use the local
server described above.

```sh
node_modules/.bin/esbuild qa/phase01_{lab,density,views}.js --bundle --outdir=pkg
for fixture in lab density views; do
  printf '<body><script>window.framesByName={};window.capture=(name,url)=>{framesByName[name]=url}</script><script src="phase01_%s.js"></script></body>' "$fixture" > "pkg/$fixture.html"
done
```

Open /lab.html for the edge and water JSON. On /density.html evaluate
`await window.replay` for per-mesh density. On /views.html wait for
`await window.replay` and inspect `window.framesByName` for the 36 PNG data URLs.
Use the same fixture code for both renderer revisions.
