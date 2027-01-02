#!/usr/bin/env python3
"""Headless Chromium WebGL renderer for Second Bell Performance Checks.
Loads real P4_*.glb and p5_inf*.glb files through performance-cast.js and
performance-infected.js and renders compact contact sheets into the artifact
directory (or --out-dir) for visual inspection.
"""
import argparse
import functools
import http.server
import json
import os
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
<style>body{margin:0;background:#111518;overflow:hidden}</style>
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
<canvas id="c" width="384" height="384"></canvas>
<script type="module">
import * as T from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { clone as cloneSkinned } from 'three/addons/utils/SkeletonUtils.js';
import { CAST_PERFORMANCE_SPECS, LIGHTING_PROFILES, bindCastPerformance } from '/games/zombie-survival/story-mode/performance-cast.js';
import { INFECTED_PERFORMANCE_SPECS, bindInfectedPerformance, applyInfectedPerformance } from '/games/zombie-survival/story-mode/performance-infected.js';

const canvas = document.getElementById('c');
const renderer = new T.WebGLRenderer({ canvas, antialias: true, preserveDrawingBuffer: true });
renderer.setSize(384, 384, false);
renderer.outputColorSpace = T.SRGBColorSpace;
renderer.toneMapping = T.ACESFilmicToneMapping;
renderer.toneMappingExposure = 1.1;

const loader = new GLTFLoader();
const cache = new Map();

async function getGlb(url) {
  if (!cache.has(url)) cache.set(url, loader.loadAsync(url));
  return cache.get(url);
}

function makeStage(lightingName) {
  const prof = LIGHTING_PROFILES[lightingName] ?? LIGHTING_PROFILES.daylight;
  const scene = new T.Scene();
  scene.background = new T.Color(lightingName === 'low_light' ? 0x10171f : lightingName === 'close_conversation' ? 0x202932 : 0x3b4852);
  const key = new T.DirectionalLight(lightingName === 'low_light' ? 0xffcc90 : 0xfff3de, lightingName === 'low_light' ? 0.95 : prof.keyIntensity * 1.15);
  key.position.set(2.2, 3.2, 3.0);
  const fill = new T.HemisphereLight(0xc8dcf2, 0x3a4046, lightingName === 'low_light' ? 0.45 : prof.fillIntensity);
  const rim = new T.DirectionalLight(0x88b4e8, prof.rimIntensity * 1.2);
  rim.position.set(-2.2, 2.2, -2.6);
  const floor = new T.Mesh(new T.CircleGeometry(2.2, 24), new T.MeshStandardMaterial({ color: 0x2a3137, roughness: 0.9 }));
  floor.rotation.x = -Math.PI / 2;
  scene.add(key, fill, rim, floor);
  return scene;
}

window.__renderCast = async (id, mode, lighting, extra = {}) => {
  const spec = CAST_PERFORMANCE_SPECS[id];
  const { scene: raw, animations } = await getGlb('/blender/exports/phase04/' + spec.glb);
  const model = cloneSkinned(raw);
  const scene = makeStage(lighting);
  const perf = bindCastPerformance(model, id, animations, { mode, lighting, lowDetail: !!extra.lowDetail });
  perf.update(extra.t ?? 0.65, mode === 'conversation', extra.look ?? 0.12, { mode, lighting, ...extra });
  scene.add(model);
  const camera = new T.PerspectiveCamera(36, 1, 0.05, 30);
  if (extra.closeup) {
    camera.position.set(0.28, spec.heightCm / 100 - 0.16, 0.85);
    camera.lookAt(0, spec.heightCm / 100 - 0.18, 0);
  } else {
    camera.position.set(0.55, 1.12, 3.15);
    camera.lookAt(0, 0.88, 0);
  }
  renderer.render(scene, camera);
  const info = perf.inspect();
  perf.dispose();
  return info;
};

window.__renderInfected = async (kind, state = {}) => {
  const spec = INFECTED_PERFORMANCE_SPECS[kind];
  const { scene: raw, animations } = await getGlb('/blender/exports/' + spec.glb);
  const model = cloneSkinned(raw);
  model.traverse(o => { if (o.name.endsWith('_Rig')) { o.position.x = 0; o.position.z = 0; } });
  const scene = makeStage(state.lowLight ? 'low_light' : 'daylight');
  const perf = bindInfectedPerformance(model, kind);
  const mixer = new T.AnimationMixer(model);
  const clip = animations.find(a => a.name.endsWith('_' + (state.pose ?? 'Attack'))) ?? animations[0];
  const action = clip ? mixer.clipAction(clip).play() : null;
  const c = { m: model, mixer, action, perf };
  const w = { x: 0, z: 0, yaw: 0, hp: 100, pose: state.pose ?? 'Walk', windup: state.windup ?? 0, last: state.last ?? null, disabled: !!state.disabled, tell: state.tell ?? null, awake: state.awake ?? true, stun: state.stun ?? 0 };
  mixer.setTime(0.45);
  applyInfectedPerformance(c, w, 1 / 60);
  scene.add(model);
  const camera = new T.PerspectiveCamera(38, 1, 0.05, 30);
  camera.position.set(0.75, 1.25, 3.3);
  camera.lookAt(0, 0.9, 0);
  renderer.render(scene, camera);
  const info = model.userData.infectedPerf;
  return info;
};
window.__ready = true;
</script>
</body>
</html>
"""


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out-dir", required=True)
    args = parser.parse_args()
    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    # Write temporary harness HTML
    harness = STORY_DIR / "qa" / "_perf_harness.html"
    harness.write_text(HTML, encoding="utf-8")

    handler = functools.partial(QuietHandler, directory=str(REPO_ROOT))
    httpd = socketserver.TCPServer(("127.0.0.1", 0), handler)
    port = httpd.server_address[1]
    thread = threading.Thread(target=httpd.serve_forever, daemon=True)
    thread.start()

    errors = []
    results = {"cast": [], "infected": []}
    try:
        with sync_playwright() as p:
            browser = p.chromium.launch(
                headless=True,
                args=[
                    "--use-gl=angle",
                    "--use-angle=swiftshader",
                    "--enable-unsafe-swiftshader",
                    "--ignore-gpu-blocklist",
                ],
            )
            page = browser.new_page(viewport={"width": 400, "height": 400})
            page.on("pageerror", lambda e: errors.append(str(e)))
            page.goto(f"http://127.0.0.1:{port}/games/zombie-survival/story-mode/qa/_perf_harness.html")
            page.wait_for_function("window.__ready === true", timeout=30000)

            # Sheet 1: Key principals across conversation, traversal, low light & Min Roe LOD fallback
            cast_shots = [
                ("CAST_Lev_Orra", "conversation", "close_conversation", {"paActive": True}, "Lev PA swallow (conv)"),
                ("CAST_Lev_Orra", "traversal", "daylight", {"speed": 1.4}, "Lev traversal"),
                ("CAST_Ana_Orra", "conversation", "close_conversation", {"admitted": False}, "Ana standing (pre-admit)"),
                ("CAST_Ana_Orra", "conversation", "low_light", {"admitted": True}, "Ana seated (admitted, low)"),
                ("CAST_Inez_Tal", "conversation", "close_conversation", {"action": "cup_push", "rescued": True}, "Inez cup push (rescued)"),
                ("CAST_Min_Roe", "conversation", "close_conversation", {"closeup": True, "lowDetail": False}, "Min lens translucent"),
                ("CAST_Min_Roe", "conversation", "close_conversation", {"closeup": True, "lowDetail": True}, "Min lens opaque fallback"),
                ("CAST_Deni_Vale", "idle", "low_light", {}, "Deni copper stitch (low)"),
            ]
            tiles = []
            for idx, (cid, mode, lighting, extra, label) in enumerate(cast_shots):
                info = page.evaluate("([a,b,c,d]) => window.__renderCast(a,b,c,d)", [cid, mode, lighting, extra])
                results["cast"].append({"id": cid, "label": label, "mode": info["mode"], "lighting": info["lighting"], "lensMode": info["lensMode"], "activeGesture": info["activeGesture"]})
                tmp = out_dir / f"_c{idx}.png"
                page.locator("#c").screenshot(path=str(tmp))
                tiles.append((Image.open(tmp).convert("RGB"), label))

            sheet1 = Image.new("RGB", (384 * 4, 384 * 2), (17, 21, 24))
            draw = ImageDraw.Draw(sheet1)
            for i, (im, label) in enumerate(tiles):
                x, y = (i % 4) * 384, (i // 4) * 384
                sheet1.paste(im, (x, y))
                draw.rectangle([x, y, x + 384, y + 24], fill=(10, 14, 18))
                draw.text((x + 8, y + 6), label, fill=(210, 238, 224))
            sheet1.save(out_dir / "cast_modes_sheet.png")

            # Sheet 2: All 10 infected archetypes + INF09 severed strap
            inf_shots = [
                ("Walker", {"pose": "Walk"}, "INF01 Walker"),
                ("Runner", {"pose": "Run"}, "INF02 Runner"),
                ("Breaker", {"pose": "Attack", "windup": 30}, "INF03 Breaker"),
                ("Brute", {"pose": "Stagger", "last": "contact", "stun": 10}, "INF04 Brute (knee drop)"),
                ("Wader", {"pose": "Walk"}, "INF05 Wader (3-bone hem)"),
                ("Listener", {"pose": "Idle", "windup": 18}, "INF06 Listener"),
                ("Sleeper", {"pose": "Idle", "awake": False, "windup": 54}, "INF07 Sleeper (wake)"),
                ("Clinger", {"pose": "Attack", "tell": "shadow", "windup": 40}, "INF08 Clinger (shadow)"),
                ("BellCarrier", {"pose": "Attack", "windup": 60, "disabled": False}, "INF09 Bell (intact)"),
                ("BellCarrier", {"pose": "Walk", "disabled": True}, "INF09 Bell (severed)"),
                ("Shadow", {"pose": "Idle", "windup": 30, "lowLight": True}, "INF10 Shadow (elbows)"),
                ("Walker", {"pose": "Walk", "lowLight": True}, "INF01 Low light"),
            ]
            itiles = []
            for idx, (kind, st, label) in enumerate(inf_shots):
                info = page.evaluate("([a,b]) => window.__renderInfected(a,b)", [kind, st])
                results["infected"].append({"kind": kind, "label": label, "phaseState": info["phaseState"], "severed": info["severed"]})
                tmp = out_dir / f"_i{idx}.png"
                page.locator("#c").screenshot(path=str(tmp))
                itiles.append((Image.open(tmp).convert("RGB"), label))

            sheet2 = Image.new("RGB", (384 * 4, 384 * 3), (17, 21, 24))
            draw2 = ImageDraw.Draw(sheet2)
            for i, (im, label) in enumerate(itiles):
                x, y = (i % 4) * 384, (i // 4) * 384
                sheet2.paste(im, (x, y))
                draw2.rectangle([x, y, x + 384, y + 24], fill=(10, 14, 18))
                draw2.text((x + 8, y + 6), label, fill=(210, 238, 224))
            sheet2.save(out_dir / "infected_tells_sheet.png")

            browser.close()
    finally:
        httpd.shutdown()
        if harness.exists():
            harness.unlink()
        for f in out_dir.glob("_*.png"):
            f.unlink()

    print(json.dumps({"errors": errors, "cast_rendered": len(results["cast"]), "infected_rendered": len(results["infected"]), "results": results}, indent=2))
    if errors:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
