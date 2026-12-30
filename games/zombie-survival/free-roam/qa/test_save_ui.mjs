import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { spawn } from "node:child_process";

const dir = path.resolve(process.argv[2] || "app");
const MIME = { ".html": "text/html", ".js": "application/javascript", ".json": "application/json", ".wasm": "application/wasm", ".glb": "model/gltf-binary", ".jpg": "image/jpeg", ".png": "image/png", ".wav": "audio/wav", ".bin": "application/octet-stream" };
const srv = http.createServer((req, res) => {
  const u = (req.url || "/").split("?")[0];
  const f = path.join(dir, u === "/" ? "index.html" : u.slice(1));
  if (!fs.existsSync(f) || fs.statSync(f).isDirectory()) { res.writeHead(404); return res.end(); }
  res.writeHead(200, { "Content-Type": MIME[path.extname(f)] || "application/octet-stream" });
  fs.createReadStream(f).pipe(res);
});
await new Promise((r) => srv.listen(0, "127.0.0.1", r));
const port = srv.address().port;
const dbgPort = 9700 + Math.floor(Math.random() * 200);
const ud = fs.mkdtempSync("/tmp/kvs-");
const ch = spawn(process.env.CHROME || "/usr/bin/google-chrome", [
  "--headless=new", "--no-sandbox", "--disable-gpu-sandbox", "--ignore-gpu-blocklist",
  "--use-gl=angle", "--use-angle=swiftshader-webgl", "--enable-unsafe-swiftshader",
  "--window-size=960,540", `--remote-debugging-port=${dbgPort}`, `--user-data-dir=${ud}`, "--mute-audio", "about:blank",
], { stdio: "ignore" });
const kill = () => { try { ch.kill("SIGKILL"); } catch {} try { srv.close(); } catch {} try { fs.rmSync(ud, { recursive: true, force: true }); } catch {} };

const results = {};
const errors = [];
let ws;
try {
  let page;
  for (let i = 0; i < 40; i++) {
    try {
      const list = await (await fetch(`http://127.0.0.1:${dbgPort}/json/list`)).json();
      page = list.find((t) => t.type === "page");
      if (page) break;
    } catch {}
    await new Promise((r) => setTimeout(r, 200));
  }
  ws = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((r) => ws.addEventListener("open", r));
  let id = 0;
  const pend = new Map();
  ws.addEventListener("message", (ev) => {
    const m = JSON.parse(ev.data);
    if (m.id && pend.has(m.id)) {
      const { res, rej } = pend.get(m.id);
      pend.delete(m.id);
      m.error ? rej(new Error(JSON.stringify(m.error))) : res(m.result);
    } else if (m.method === "Runtime.exceptionThrown") {
      errors.push(m.params?.exceptionDetails?.exception?.description || m.params?.exceptionDetails?.text);
    }
  });
  const send = (method, params = {}, ms = 60000) => new Promise((res, rej) => {
    const i = ++id;
    const t = setTimeout(() => { pend.delete(i); rej(new Error("TIMEOUT " + method)); }, ms);
    pend.set(i, { res: (v) => { clearTimeout(t); res(v); }, rej: (e) => { clearTimeout(t); rej(e); } });
    ws.send(JSON.stringify({ id: i, method, params }));
  });
  const ev = async (expr) => (await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true })).result?.value;

  await send("Page.enable");
  await send("Runtime.enable");
  await send("Page.addScriptToEvaluateOnNewDocument", {
    source: `
      Element.prototype.requestPointerLock = () => Promise.resolve();
      const _origRAF = window.requestAnimationFrame.bind(window);
      window.requestAnimationFrame = (cb) => { setTimeout(() => window.requestAnimationFrame(cb), 400); return 0; };
    `,
  });

  const waitReady = async () => {
    const t0 = Date.now();
    while (Date.now() - t0 < 90000) {
      try { if (await ev("!document.getElementById('play').disabled")) return true; } catch {}
      await new Promise((r) => setTimeout(r, 350));
    }
    return false;
  };

  await send("Page.navigate", { url: `http://127.0.0.1:${port}/` });
  results.loaded = await waitReady();

  // 1. Test Manual 1/2/3 save & load round-trip (karst.roam.v1.* schema compatibility)
  results.manual_save_load = await ev(`(() => {
    const slots = document.getElementById('slots');
    const saveBtn = document.getElementById('save');
    const loadBtn = document.getElementById('load');
    const status = document.getElementById('status');
    const out = {};
    for (const s of ['Manual 1', 'Manual 2', 'Manual 3']) {
      slots.value = s;
      slots.onchange();
      saveBtn.click();
      out[s + '_save'] = status.textContent;
      const raw = localStorage.getItem('karst.roam.v1.' + s);
      const parsed = JSON.parse(raw);
      out[s + '_schema_ok'] = Array.isArray(parsed.stats) && parsed.stats.length === 10 && Array.isArray(parsed.actors) && parsed.p && typeof parsed.site === 'string';
    }
    // Load back Manual 1
    slots.value = 'Manual 1';
    slots.onchange();
    loadBtn.click();
    out.manual1_load = status.textContent;
    // Auto slot must disable Save button
    slots.value = 'Auto';
    slots.onchange();
    out.auto_save_disabled = saveBtn.disabled;
    return out;
  })()`);

  // 2. Test corrupted save rejection
  results.corrupt_reject = await ev(`(() => {
    const slots = document.getElementById('slots');
    const loadBtn = document.getElementById('load');
    const status = document.getElementById('status');
    localStorage.setItem('karst.roam.v1.Manual 2', '{bad json');
    slots.value = 'Manual 2'; slots.onchange(); loadBtn.click();
    const msg1 = status.textContent;
    localStorage.setItem('karst.roam.v1.Manual 3', JSON.stringify({ date: 'x', p: { x: 99999, z: 0, yaw: 0, pitch: 0 }, stats: [], actors: [], site: 'I1' }));
    slots.value = 'Manual 3'; slots.onchange(); loadBtn.click();
    const msg2 = status.textContent;
    return { bad_json: msg1, out_of_bounds: msg2 };
  })()`);

  // 3. Test settings persistence across reload + Reset defaults
  await ev(`(() => {
    const p = document.getElementById('preset'); p.value = 'medium'; p.onchange();
    const w = document.getElementById('weather'); w.value = 'sunset'; w.onchange();
    const fov = document.getElementById('fov'); fov.value = '90'; fov.onchange();
    const rf = document.getElementById('reducedFlash'); rf.checked = true; rf.onchange();
  })()`);
  await send("Page.navigate", { url: `http://127.0.0.1:${port}/` });
  results.reloaded = await waitReady();
  results.settings_persisted = await ev(`({
    preset: document.getElementById('preset').value,
    weather: document.getElementById('weather').value,
    fov: document.getElementById('fov').value,
    reducedFlash: document.getElementById('reducedFlash').checked,
    manual1_survives_reload: !!localStorage.getItem('karst.roam.v1.Manual 1'),
  })`);
  results.after_reset = await ev(`(() => {
    document.getElementById('resetSettings').click();
    return {
      preset: document.getElementById('preset').value,
      weather: document.getElementById('weather').value,
      fov: document.getElementById('fov').value,
      reducedFlash: document.getElementById('reducedFlash').checked,
    };
  })()`);

  // 4. Test F5 quick save / F9 quick load & legacy save compatibility
  results.quick_and_legacy = await ev(`(() => {
    document.getElementById('play').click();
    window.dispatchEvent(new KeyboardEvent('keydown', { code: 'F5' }));
    const f5Status = document.getElementById('status').textContent;
    window.dispatchEvent(new KeyboardEvent('keydown', { code: 'F9' }));
    const f9Status = document.getElementById('status').textContent;
    const raw = JSON.parse(localStorage.getItem('karst.roam.v1.Quick'));
    const hasNoStoryOverwrite = !Object.keys(localStorage).some(k => k.includes('story'));
    return { f5Status, f9Status, quick_exists: !!raw, hasNoStoryOverwrite };
  })()`);

  results.console_errors = errors;
  const outPath = path.resolve(process.argv[3] || "qa/audit/save_ui_test.json");
  fs.mkdirSync(path.dirname(outPath), { recursive: true });
  fs.writeFileSync(outPath, JSON.stringify(results, null, 2) + "\n");
  console.log(JSON.stringify(results, null, 2));
} finally {
  try { ws?.close(); } catch {}
  kill();
  process.exit(errors.length ? 1 : 0);
}
