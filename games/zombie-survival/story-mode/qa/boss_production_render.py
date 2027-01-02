#!/usr/bin/env python3
"""Headless Chromium WebGL contact-sheet renderer for Second Bell Boss Production Checks.

Loads all 10 real p5_boss_*.glb files through performance-bosses.js and renders
compact contact sheets into --out-dir (default: artifact dir scratch) covering:
  - boss_hero_sheet_1.png (B01, B10, B02, B03, B09: Hero/Telegraph vs Contained/Recovery)
  - boss_hero_sheet_2.png (B04, B05, B06, B07, B08: Hero/Telegraph vs Contained/Recovery + B08 high path)
"""
from __future__ import annotations

import argparse
import functools
import http.server
import socketserver
import threading
from pathlib import Path
from PIL import Image, ImageDraw
from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
STORY_DIR = HERE.parent
REPO_ROOT = STORY_DIR.parents[2]

HTML = """<!doctype html>
<html>
<head>
<meta charset="utf-8">
<style>body{margin:0;background:#12171c;overflow:hidden}</style>
<script type="importmap">
{
  "imports": {
    "three": "/games/zombie-survival/story-mode/node_modules/three/build/three.module.js",
    "three/addons/": "/games/zombie-survival/story-mode/node_modules/three/examples/jsm/"
  }
}
</script>
</head>
<body>
<canvas id="c" width="420" height="420"></canvas>
<script type="module">
import * as T from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { clone as cloneSkinned } from 'three/addons/utils/SkeletonUtils.js';
import { BOSS_PERFORMANCE_SPECS, bindBossPerformance } from '/games/zombie-survival/story-mode/performance-bosses.js';

const canvas = document.getElementById('c');
const renderer = new T.WebGLRenderer({ canvas, antialias: true, preserveDrawingBuffer: true });
renderer.setSize(420, 420, false);
renderer.outputColorSpace = T.SRGBColorSpace;
renderer.toneMapping = T.ACESFilmicToneMapping;
renderer.toneMappingExposure = 1.15;

const loader = new GLTFLoader();
const cache = new Map();

async function getGlb(url) {
  if (!cache.has(url)) cache.set(url, loader.loadAsync(url));
  return cache.get(url);
}

function makeStage(isAlert = false) {
  const scene = new T.Scene();
  scene.background = new T.Color(isAlert ? 0x1e1819 : 0x1a222b);
  const key = new T.DirectionalLight(isAlert ? 0xffdfc4 : 0xfff4e0, 2.3);
  key.position.set(3.2, 4.8, 4.5);
  const fill = new T.HemisphereLight(0xbcd4ec, 0x2c3238, 0.95);
  const rim = new T.DirectionalLight(0x7caad8, 1.35);
  rim.position.set(-3.0, 3.0, -3.5);
  const floor = new T.Mesh(
    new T.CircleGeometry(4.2, 32),
    new T.MeshStandardMaterial({ color: 0x2b3239, roughness: 0.9 }),
  );
  floor.rotation.x = -Math.PI / 2;
  scene.add(key, fill, rim, floor);
  return scene;
}

window.__renderBoss = async (bossId, mode, state = {}) => {
  const spec = BOSS_PERFORMANCE_SPECS[bossId];
  const { scene: raw, animations } = await getGlb('/blender/exports/' + spec.glb);
  const model = cloneSkinned(raw);
  const scene = makeStage(mode === 'telegraph');
  const mixer = new T.AnimationMixer(model);
  const want = mode === 'telegraph' ? ['Telegraph', 'Attack', 'Idle'] : mode === 'contained' ? ['Stagger', 'PhaseChange', 'Idle'] : ['Idle'];
  let clip = null;
  for (const w of want) {
    clip = animations.find(a => a.name.endsWith('_' + w));
    if (clip) break;
  }
  if (!clip) clip = animations[0];
  if (clip) {
    mixer.clipAction(clip).play();
    mixer.setTime(0.42);
  }
  // Ground directly at floor y=0 after binding (avoids Box3 bind-pose sink artifacts on skinned GLBs)
  const perf = bindBossPerformance(model, bossId);
  model.position.y = 0;
  const info = perf.update(state.t ?? 0.85, state);
  scene.add(model);

  const camera = new T.PerspectiveCamera(38, 1, 0.05, 40);
  if (bossId === 'B08' && mode === 'high_path') {
    camera.position.set(2.8, 3.8, 7.6);
    camera.lookAt(0, 2.5, 0.2);
  } else if (bossId === 'B08') {
    camera.position.set(1.4, 2.5, 8.2);
    camera.lookAt(0, 2.1, 0.2);
  } else if (bossId === 'B05') {
    camera.position.set(0.4, 1.8, 4.9);
    camera.lookAt(0, 0.95, 0);
  } else if (bossId === 'B07') {
    camera.position.set(0.5, 1.55, 4.1);
    camera.lookAt(0, 0.95, 0);
  } else if (bossId === 'B04') {
    camera.position.set(1.1, 1.85, 5.2);
    camera.lookAt(0, 1.45, 0);
  } else if (bossId === 'B06') {
    camera.position.set(1.0, 1.35, 4.5);
    camera.lookAt(0, 1.05, 0);
  } else if (bossId === 'B09') {
    camera.position.set(1.5, 1.15, 3.0);
    camera.lookAt(0.05, 0.55, 0);
  } else {
    camera.position.set(1.05, 1.25, 3.9);
    camera.lookAt(0, 0.95, 0);
  }
  renderer.render(scene, camera);
  perf.dispose();
  return info;
};
window.__ready = true;
</script>
</body>
</html>
"""


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, format, *args):
        pass


def start_server():
    handler = functools.partial(QuietHandler, directory=str(REPO_ROOT))
    httpd = socketserver.TCPServer(("127.0.0.1", 0), handler)
    port = httpd.server_address[1]
    t = threading.Thread(target=httpd.serve_forever, daemon=True)
    t.start()
    return httpd, port


def make_sheet(tiles: list[tuple[str, Image.Image]], cols: int, out_path: Path):
    tw, th = 420, 420
    rows = (len(tiles) + cols - 1) // cols
    sheet = Image.new("RGB", (cols * tw, rows * th), (18, 23, 28))
    draw = ImageDraw.Draw(sheet)
    for idx, (label, img) in enumerate(tiles):
        r, c = divmod(idx, cols)
        sheet.paste(img, (c * tw, r * th))
        draw.rectangle([c * tw, r * th, c * tw + tw, r * th + 26], fill=(10, 14, 18))
        draw.text((c * tw + 8, r * th + 7), label, fill=(235, 240, 245))
    sheet.save(out_path)
    print(f"Saved {out_path} ({sheet.width}x{sheet.height}, {len(tiles)} tiles)")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out-dir", type=Path, required=True)
    args = parser.parse_args()
    args.out_dir.mkdir(parents=True, exist_ok=True)

    html_path = args.out_dir / "_boss_render.html"
    # Write temporary harness next to repo so relative /games and /blender resolve cleanly
    harness_path = STORY_DIR / "qa" / "_boss_render_tmp.html"
    harness_path.write_text(HTML)

    httpd, port = start_server()
    try:
        with sync_playwright() as p:
            browser = p.chromium.launch(
                headless=True,
                args=[
                    "--use-gl=angle",
                    "--use-angle=swiftshader",
                    "--enable-webgl",
                    "--ignore-gpu-blocklist",
                ],
            )
            page = browser.new_page(viewport={"width": 420, "height": 420})
            errors = []
            page.on("pageerror", lambda e: errors.append(str(e)))
            page.goto(f"http://127.0.0.1:{port}/games/zombie-survival/story-mode/qa/_boss_render_tmp.html")
            page.wait_for_function("window.__ready === true", timeout=20000)

            group1 = [
                ("B01", "telegraph", {"phase": 1, "warning": True}),
                ("B01", "contained", {"phase": 3, "resolution": "contained", "inner": {"routeSteps": 2, "damageHp": 120}}),
                ("B10", "telegraph", {"phase": 1, "warning": True}),
                ("B10", "contained", {"phase": 3, "resolution": "contained", "inner": {"routeSteps": 2}}),
                ("B02", "telegraph", {"phase": 1, "warning": True}),
                ("B02", "contained", {"phase": 3, "resolution": "contained"}),
                ("B03", "telegraph", {"phase": 1, "warning": True, "caneSurface": "wood"}),
                ("B03", "contained", {"phase": 3, "resolution": "contained", "caneSurface": "tile", "inner": {"buckleHp": [0, 0]}}),
                ("B09", "telegraph", {"phase": 1, "warning": True}),
                ("B09", "contained", {"phase": 3, "resolution": "contained", "inner": {"claspHp": [0, 0]}}),
            ]
            group2 = [
                ("B04", "telegraph", {"phase": 2, "warning": True, "inner": {"stuckTicks": 240, "clanks": 2}}),
                ("B04", "contained", {"phase": 3, "resolution": "contained", "inner": {"stuckTicks": 0, "clanks": 2}}),
                ("B05", "telegraph", {"phase": 1, "warning": True, "rippleLane": 1}),
                ("B05", "contained", {"phase": 3, "resolution": "contained", "inner": {"valvesTurned": [True, True]}}),
                ("B06", "telegraph", {"phase": 1, "warning": True, "inner": {"baysCooled": [False, False], "rivetHp": 260}}),
                ("B06", "contained", {"phase": 3, "resolution": "contained", "inner": {"baysCooled": [True, True], "rivetHp": 130}}),
                ("B07", "telegraph", {"phase": 1, "warning": True, "inner": {"cableSlack": False}}),
                ("B07", "contained", {"phase": 3, "resolution": "contained", "inner": {"cableSlack": True, "freightHooked": True}}),
                ("B08", "telegraph", {"phase": 1, "warning": True, "inner": {"groupsAcross": 1, "shuttersPassed": 0}}),
                ("B08", "high_path", {"phase": 3, "resolution": "contained", "inner": {"liveHornCut": True, "groupsAcross": 3, "shuttersPassed": 2}}),
            ]

            for sheet_name, jobs in (("boss_sheet_1.png", group1), ("boss_sheet_2.png", group2)):
                tiles = []
                for bid, mode, st in jobs:
                    info = page.evaluate("([b, m, s]) => window.__renderBoss(b, m, s)", [bid, mode, st])
                    tmp_png = args.out_dir / f"_{bid}_{mode}.png"
                    page.locator("#c").screenshot(path=str(tmp_png))
                    img = Image.open(tmp_png).convert("RGB")
                    tiles.append((f"{bid} · {mode}", img))
                    tmp_png.unlink(missing_ok=True)
                    print(f"  rendered {bid} {mode} (parts={info.get('partsAttached')})")
                make_sheet(tiles, 2, args.out_dir / sheet_name)

            browser.close()
            if errors:
                print("PAGE ERRORS:", errors)
                raise SystemExit(1)
    finally:
        httpd.shutdown()
        harness_path.unlink(missing_ok=True)
        html_path.unlink(missing_ok=True)


if __name__ == "__main__":
    main()
