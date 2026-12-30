#!/usr/bin/env node
/**
 * Reproducible headless Chrome (CDP + SwiftShader WebGL2) screenshot & profiling harness
 * for Karst Valley Free Roam. Zero npm dependencies (Node 22 native WebSocket).
 *
 * Usage:
 *   node qa/capture.mjs --dir app --out qa/baseline --mode baseline
 *   node qa/capture.mjs --dir app --out qa/after --mode after
 *   node qa/capture.mjs --dir app --out qa/districts --mode districts
 *   node qa/capture.mjs --dir app --out qa/weather --mode weather
 *   node qa/capture.mjs --dir app --out qa/presets --mode presets
 */
import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { spawn } from "node:child_process";

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".mjs": "application/javascript; charset=utf-8",
  ".cjs": "application/javascript; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".wasm": "application/wasm",
  ".glb": "model/gltf-binary",
  ".jpg": "image/jpeg",
  ".jpeg": "image/jpeg",
  ".png": "image/png",
  ".wav": "audio/wav",
  ".bin": "application/octet-stream",
  ".css": "text/css",
  ".txt": "text/plain",
};

function parseArgs() {
  const args = {
    dir: "app",
    out: "qa/shots",
    mode: "baseline",
    width: 1280,
    height: 720,
    settleFrames: 12,
    port: 0,
    chrome: "/usr/bin/google-chrome",
  };
  for (let i = 2; i < process.argv.length; i++) {
    const k = process.argv[i];
    if (k.startsWith("--")) {
      const key = k.slice(2);
      const val = process.argv[i + 1];
      if (key === "width" || key === "height" || key === "settleFrames" || key === "port") {
        args[key] = Number(val);
      } else {
        args[key] = val;
      }
      i++;
    }
  }
  return args;
}

function startServer(rootDir, port = 0) {
  const absRoot = path.resolve(rootDir);
  return new Promise((resolve, reject) => {
    const server = http.createServer((req, res) => {
      const urlPath = (req.url || "/").split("?")[0];
      const rel = urlPath === "/" ? "index.html" : urlPath.replace(/^\/+/, "");
      const filePath = path.join(absRoot, rel);
      if (!filePath.startsWith(absRoot) || !fs.existsSync(filePath) || fs.statSync(filePath).isDirectory()) {
        res.writeHead(404);
        res.end("Not found");
        return;
      }
      const ext = path.extname(filePath).toLowerCase();
      res.writeHead(200, { "Content-Type": MIME[ext] || "application/octet-stream" });
      fs.createReadStream(filePath).pipe(res);
    });
    server.on("error", reject);
    server.listen(port, "127.0.0.1", () => {
      const addr = server.address();
      resolve({ server, url: `http://127.0.0.1:${addr.port}/` });
    });
  });
}

class CDP {
  constructor(wsUrl) {
    this.ws = new WebSocket(wsUrl);
    this.id = 0;
    this.pending = new Map();
    this.events = [];
    this.ready = new Promise((resolve, reject) => {
      this.ws.addEventListener("open", resolve);
      this.ws.addEventListener("error", reject);
    });
    this.ws.addEventListener("message", (ev) => {
      const msg = JSON.parse(ev.data);
      if (msg.id && this.pending.has(msg.id)) {
        const { resolve, reject } = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        if (msg.error) reject(new Error(msg.error.message || JSON.stringify(msg.error)));
        else resolve(msg.result);
      } else if (msg.method) {
        this.events.push(msg);
      }
    });
  }
  send(method, params = {}) {
    const id = ++this.id;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }
  async eval(expression, awaitPromise = true) {
    const res = await this.send("Runtime.evaluate", {
      expression,
      awaitPromise,
      returnByValue: true,
    });
    if (res.exceptionDetails) {
      throw new Error("JS exception: " + JSON.stringify(res.exceptionDetails.exception?.description || res.exceptionDetails.text));
    }
    return res.result?.value;
  }
  close() {
    try { this.ws.close(); } catch {}
  }
}

async function waitForJSON(url, timeoutMs = 15000) {
  const start = Date.now();
  while (Date.now() - start < timeoutMs) {
    try {
      const r = await fetch(url);
      if (r.ok) return await r.json();
    } catch {}
    await new Promise((r) => setTimeout(r, 150));
  }
  throw new Error("Timed out waiting for " + url);
}

async function waitFrames(cdp, n = 10) {
  await cdp.eval(`new Promise(resolve => {
    let i = 0;
    function step() {
      if (++i >= ${n}) return resolve(i);
      requestAnimationFrame(step);
    }
    requestAnimationFrame(step);
  })`);
}

async function measureFrames(cdp, sampleCount = 30) {
  return await cdp.eval(`new Promise(resolve => {
    const times = [];
    let last = performance.now();
    function step(now) {
      times.push(now - last);
      last = now;
      if (times.length >= ${sampleCount + 2}) {
        const dt = times.slice(2).sort((a, b) => a - b);
        const avg = dt.reduce((s, x) => s + x, 0) / dt.length;
        const med = dt[Math.floor(dt.length / 2)];
        const p95 = dt[Math.floor(dt.length * 0.95)];
        const p99 = dt[Math.min(dt.length - 1, Math.floor(dt.length * 0.99))];
        const over50 = dt.filter(x => x > 50).length;
        const mem = performance.memory ? Math.round(performance.memory.usedJSHeapSize / 1048576 * 10) / 10 : null;
        const qa = window.__karstQA ? window.__karstQA.stats() : null;
        resolve({ samples: dt.length, avg_ms: +avg.toFixed(2), median_ms: +med.toFixed(2), p95_ms: +p95.toFixed(2), p99_ms: +p99.toFixed(2), over_50ms: over50, fps_median: +(1000 / Math.max(med, 0.1)).toFixed(2), fps_1pct_low: +(1000 / Math.max(p99, 0.1)).toFixed(2), js_heap_mb: mem, renderer_stats: qa });
        return;
      }
      requestAnimationFrame(step);
    }
    requestAnimationFrame(step);
  })`);
}

async function shot(cdp, outPath, settle = 10) {
  await waitFrames(cdp, settle);
  const { data } = await cdp.send("Page.captureScreenshot", { format: "png" });
  fs.writeFileSync(outPath, Buffer.from(data, "base64"));
}

async function travelTo(cdp, siteId, settle = 14) {
  await cdp.eval(`(async () => {
    const s = document.getElementById('sites');
    s.value = ${JSON.stringify(siteId)};
    document.getElementById('travel').click();
    if (window.__karstQA) await window.__karstQA.waitReady();
  })()`);
  await new Promise((r) => setTimeout(r, 900));
  await waitFrames(cdp, settle);
}

async function main() {
  const args = parseArgs();
  fs.mkdirSync(args.out, { recursive: true });
  const { server, url } = await startServer(args.dir, args.port);
  const debugPort = 9222 + Math.floor(Math.random() * 500);
  const userData = fs.mkdtempSync("/tmp/karst-chrome-");
  const chrome = spawn(args.chrome, [
    "--headless=new",
    "--no-sandbox",
    "--disable-gpu-sandbox",
    "--ignore-gpu-blocklist",
    "--use-gl=angle",
    "--use-angle=swiftshader-webgl",
    "--enable-unsafe-swiftshader",
    `--window-size=${args.width},${args.height}`,
    `--remote-debugging-port=${debugPort}`,
    `--user-data-dir=${userData}`,
    "--mute-audio",
    "about:blank",
  ], { stdio: "ignore" });

  let cdp;
  const consoleErrors = [];
  const report = {
    mode: args.mode,
    dir: args.dir,
    resolution: `${args.width}x${args.height}`,
    backend: "Chrome Headless / WebGL2 SwiftShader (CPU software rasterizer)",
    timestamp: new Date().toISOString(),
    captures: [],
    console_errors: consoleErrors,
  };

  try {
    const targets = await waitForJSON(`http://127.0.0.1:${debugPort}/json/list`, 15000);
    const page = targets.find((t) => t.type === "page") || targets[0];
    cdp = new CDP(page.webSocketDebuggerUrl);
    await cdp.ready;
    await cdp.send("Page.enable");
    await cdp.send("Runtime.enable");
    await cdp.send("Emulation.setDeviceMetricsOverride", {
      width: args.width,
      height: args.height,
      deviceScaleFactor: 1,
      mobile: false,
    });

    // Block pointer lock errors from breaking headless flow
    await cdp.send("Page.addScriptToEvaluateOnNewDocument", {
      source: `
        const origLock = Element.prototype.requestPointerLock;
        Element.prototype.requestPointerLock = function() {
          return Promise.resolve();
        };
      `,
    });

    const t0 = Date.now();
    await cdp.send("Page.navigate", { url });
    // Wait until #play is enabled
    const maxWait = 120000;
    while (Date.now() - t0 < maxWait) {
      try {
        const ready = await cdp.eval(`(() => {
          const b = document.getElementById('play');
          return b && !b.disabled;
        })()`);
        if (ready) break;
      } catch {}
      await new Promise((r) => setTimeout(r, 400));
    }
    report.cold_load_ms = Date.now() - t0;
    console.log(`Cold load ready in ${report.cold_load_ms} ms`);

    // Collect console errors
    const collectErrors = () => {
      for (const ev of cdp.events) {
        if (ev.method === "Runtime.exceptionThrown") {
          consoleErrors.push(ev.params?.exceptionDetails?.exception?.description || ev.params?.exceptionDetails?.text || "exception");
        } else if (ev.method === "Runtime.consoleAPICalled" && ev.params?.type === "error") {
          consoleErrors.push(ev.params.args?.map((a) => a.value ?? a.description).join(" "));
        }
      }
      cdp.events.length = 0;
    };

    // Wait a moment for initial assets to settle
    await new Promise((r) => setTimeout(r, 500));
    await waitFrames(cdp, 2);
    // Capture title/menu view first
    await shot(cdp, path.join(args.out, "00_menu.png"), 1);
    console.log("Captured 00_menu.png");

    // Dismiss menu and enter scene
    await cdp.eval(`document.getElementById('play').click()`);
    await waitFrames(cdp, args.settleFrames);

    const hasQA = await cdp.eval(`!!window.__karstQA`);
    report.has_qa_hook = hasQA;

    if (args.mode === "baseline" || args.mode === "after") {
      // Exact matched default spawn view at I1 (works identically on baseline & upgraded!)
      const views = [
        { name: "01_I1_spawn", site: "I1" },
        { name: "02_A1_crown_mine", site: "A1" },
        { name: "03_A4_listening_post", site: "A4" },
        { name: "04_C1_lake_vela", site: "C1" },
        { name: "05_D1_spill_crown", site: "D1" },
        { name: "06_L2_reed_port", site: "L2" },
      ];
      for (const v of views) {
        await travelTo(cdp, v.site, args.settleFrames);
        const outPath = path.join(args.out, `${v.name}.png`);
        await shot(cdp, outPath, 1);
        const perf = await measureFrames(cdp, 3);
        collectErrors();
        report.captures.push({ name: v.name, site: v.site, file: path.basename(outPath), perf });
        console.log(`Captured ${v.name}: median=${perf.median_ms}ms (${perf.fps_median} fps)`);
      }

      if (hasQA) {
        // Extra West Road benchmark camera angles (eye, close-up, rooftop, aerial, combat)
        await travelTo(cdp, "I1", 10);
        const extra = [
          { name: "10_I1_ground_closeup", pose: { x: 952, z: 942, dy: 0.45, yaw: -0.35, pitch: -0.22 } },
          { name: "11_I1_road_junction", pose: { x: 970, z: 945, dy: 1.72, yaw: -0.55, pitch: -0.05 } },
          { name: "12_I1_rooftop_height", pose: { x: 942, z: 932, dy: 11.0, yaw: -0.62, pitch: -0.35 } },
          { name: "13_I1_aerial_500m", pose: { x: 959, z: 810, dy: 88.0, yaw: 0.0, pitch: -0.58 } },
          { name: "14_I1_vehicle_contact", pose: { x: 937, z: 972, dy: 1.35, yaw: -0.6, pitch: -0.18 } },
          { name: "15_I1_sunset", pose: { x: 959, z: 927, dy: 1.72, yaw: 0.0, pitch: 0.04 }, env: "sunset" },
          { name: "16_I1_night_flashlight", pose: { x: 959, z: 927, dy: 1.72, yaw: 0.0, pitch: -0.02 }, env: "night", flash: true },
          { name: "17_I1_fog", pose: { x: 959, z: 927, dy: 1.72, yaw: 0.0, pitch: 0.0 }, env: "fog" },
          { name: "18_I1_rain", pose: { x: 959, z: 927, dy: 1.72, yaw: 0.0, pitch: -0.03 }, env: "rain" },
          { name: "19_I1_combat", pose: { x: 959, z: 927, dy: 1.72, yaw: 0.0, pitch: -0.02 }, env: "midday", flash: false, peace: false },
          { name: "20_A4_downhill_cabin", pose: { x: 1690, z: 5518, dy: 2.5, yaw: 0.0, pitch: -0.02 }, env: "midday", peace: true },
          { name: "21_D1_dam_wall", pose: { x: 6410, z: 5260, dy: 24.0, yaw: 0.9, pitch: -0.25 }, env: "midday", peace: true },
          { name: "22_K4_bridge_crossing", pose: { x: 5050, z: 1112, dy: 3.5, yaw: 0.0, pitch: 0.12 }, env: "midday", peace: true },
        ];
        for (const e of extra) {
          await cdp.eval(`(async () => {
            window.__karstQA.setState(${JSON.stringify({ env: e.env || "midday", flash: !!e.flash, peace: e.peace !== false, pose: e.pose })});
            await window.__karstQA.waitReady();
          })()`);
          await waitFrames(cdp, 8);
          const outPath = path.join(args.out, `${e.name}.png`);
          await shot(cdp, outPath, 4);
          collectErrors();
          report.captures.push({ name: e.name, file: path.basename(outPath), env: e.env || "midday" });
          console.log(`Captured ${e.name}`);
        }
      }
    } else if (args.mode === "districts") {
      const anchors = [
        ["A", "A1", { x: 530, z: 4270, dy: 18, yaw: -0.45, pitch: -0.22 }],
        ["B", "B2", { x: 2575, z: 4500, dy: 16, yaw: -0.5, pitch: -0.18 }],
        ["C", "C1", { x: 4285, z: 4510, dy: 18, yaw: -0.55, pitch: -0.2 }],
        ["D", "D1", { x: 6300, z: 5280, dy: 24, yaw: -0.55, pitch: -0.22 }],
        ["E", "E3", { x: 1640, z: 2375, dy: 24, yaw: -0.45, pitch: -0.24 }],
        ["F", "F1", { x: 3505, z: 2635, dy: 18, yaw: -0.55, pitch: -0.2 }],
        ["G", "G1", { x: 5645, z: 3005, dy: 18, yaw: -0.55, pitch: -0.2 }],
        ["H", "H1", { x: 6545, z: 2420, dy: 16, yaw: -0.55, pitch: -0.2 }],
        ["I", "I1", { x: 935, z: 922, dy: 10, yaw: -0.52, pitch: -0.18 }],
        ["J", "J1", { x: 2325, z: 1150, dy: 14, yaw: -0.55, pitch: -0.2 }],
        ["K", "K2", { x: 4855, z: 1148, dy: 14, yaw: -0.55, pitch: -0.2 }],
        ["L", "L2", { x: 6815, z: 1455, dy: 14, yaw: -0.55, pitch: -0.2 }],
      ];
      for (const [d, site, elevPose] of anchors) {
        await travelTo(cdp, site, 10);
        const p1 = path.join(args.out, `D_${d}_${site}_ground.png`);
        await shot(cdp, p1, 4);
        if (hasQA) {
          await cdp.eval(`window.__karstQA.setState({ pose: ${JSON.stringify(elevPose)}, env: "midday", peace: true })`);
          const p2 = path.join(args.out, `D_${d}_${site}_elevated.png`);
          await shot(cdp, p2, 6);
          report.captures.push({ district: d, site, ground: path.basename(p1), elevated: path.basename(p2) });
        } else {
          report.captures.push({ district: d, site, ground: path.basename(p1) });
        }
        console.log(`Captured district ${d} (${site})`);
      }
    } else if (args.mode === "presets" && hasQA) {
      await travelTo(cdp, "I1", 10);
      for (const preset of ["low", "medium", "high", "ultra"]) {
        await cdp.eval(`window.__karstQA.setState({ preset: ${JSON.stringify(preset)}, env: "midday", peace: true, pose: { x: 959, z: 927, dy: 1.72, yaw: 0.0, pitch: -0.02 } })`);
        await waitFrames(cdp, 10);
        const outPath = path.join(args.out, `preset_${preset}.png`);
        await shot(cdp, outPath, 4);
        const perf = await measureFrames(cdp, 24);
        report.captures.push({ preset, file: path.basename(outPath), perf });
        console.log(`Preset ${preset}: median=${perf.median_ms}ms (${perf.fps_median} fps), draws=${perf.renderer_stats?.draw_calls}, tris=${perf.renderer_stats?.triangles}`);
      }
    }

    collectErrors();
    fs.writeFileSync(path.join(args.out, "report.json"), JSON.stringify(report, null, 2) + "\n");
    console.log(`Saved report to ${path.join(args.out, "report.json")} (errors: ${consoleErrors.length})`);
  } finally {
    if (cdp) cdp.close();
    chrome.kill("SIGKILL");
    server.close();
    try { fs.rmSync(userData, { recursive: true, force: true }); } catch {}
  }
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
