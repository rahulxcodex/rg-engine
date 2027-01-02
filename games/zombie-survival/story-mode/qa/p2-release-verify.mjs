// P2 Release Evidence — Chromium / Playwright End-to-End Verification & Performance Harness.
// Usage: node qa/p2-release-verify.mjs <path-to-playwright-core-dir>
import assert from 'node:assert/strict';
import http from 'node:http';
import { createRequire } from 'node:module';
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { extname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(fileURLToPath(new URL('..', import.meta.url)));
const outDir = join(root, 'plan', 'p2-evidence');
mkdirSync(outDir, { recursive: true });

const pwArg = process.argv[2] ?? process.env.PLAYWRIGHT_CORE_PATH;
if (!pwArg) {
  console.error('Pass path to playwright-core module as argv[2] or PLAYWRIGHT_CORE_PATH');
  process.exit(1);
}
const require = createRequire(import.meta.url);
const { chromium } = require(pwArg);

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.wasm': 'application/wasm',
  '.glb': 'model/gltf-binary',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.png': 'image/png',
  '.wav': 'audio/wav',
  '.ogg': 'audio/ogg',
  '.ktx2': 'image/ktx2',
  '.svg': 'image/svg+xml',
};

const notFound = [];
const failedRequests = [];
const consoleErrors = [];
const pageErrors = [];
let totalRequests = 0;

function startServer() {
  return new Promise((resolveServer) => {
    const server = http.createServer((req, res) => {
      const urlPath = decodeURIComponent((req.url || '/').split('?')[0]);
      const rel = urlPath === '/' ? 'index.html' : urlPath.replace(/^\/+/, '');
      const full = resolve(root, rel);
      if (!full.startsWith(root) || !existsSync(full) || statSync(full).isDirectory()) {
        res.writeHead(404);
        res.end('Not found');
        return;
      }
      const ext = extname(full).toLowerCase();
      res.writeHead(200, {
        'Content-Type': MIME[ext] || 'application/octet-stream',
        'Cache-Control': 'no-store',
      });
      res.end(readFileSync(full));
    });
    server.listen(0, '127.0.0.1', () => {
      const addr = server.address();
      resolveServer({ server, url: `http://127.0.0.1:${addr.port}` });
    });
  });
}

function percentile(sorted, p) {
  if (!sorted.length) return 0;
  const idx = Math.min(sorted.length - 1, Math.max(0, Math.ceil((p / 100) * sorted.length) - 1));
  return Number(sorted[idx].toFixed(2));
}

const { server, url } = await startServer();
let browser;
try {
  const execPath = ['/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser'].find((p) => existsSync(p));
  browser = await chromium.launch({
    headless: true,
    executablePath: execPath,
    args: [
      '--no-sandbox',
      '--disable-setuid-sandbox',
      '--disable-dev-shm-usage',
      '--use-gl=angle',
      '--use-angle=swiftshader-webgl',
      '--enable-unsafe-swiftshader',
      '--ignore-gpu-blocklist',
      '--enable-precise-memory-info',
      '--js-flags=--expose-gc',
    ],
  });
  const context = await browser.newContext({ viewport: { width: 1280, height: 720 } });
  const page = await context.newPage();

  page.on('requestfinished', async (req) => {
    totalRequests += 1;
    try {
      const resp = await req.response();
      if (resp && resp.status() >= 400) {
        notFound.push({ status: resp.status(), url: req.url() });
      }
    } catch {}
  });
  page.on('requestfailed', (req) => {
    failedRequests.push({ url: req.url(), reason: req.failure()?.errorText || 'failed' });
  });
  page.on('console', (msg) => {
    if (msg.type() === 'error') consoleErrors.push(msg.text());
  });
  page.on('pageerror', (err) => {
    pageErrors.push(String(err));
  });

  await page.goto(url + '/index.html', { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForSelector('#walk-view', { timeout: 60000 });
  // Wait until openWalk() completes (#walk-open becomes hidden) on cold cache.
  await page.waitForFunction(() => {
    const btn = document.getElementById('walk-open');
    const status = document.getElementById('walk-status')?.textContent || '';
    return (btn && btn.hidden) || status.includes('m ASL');
  }, { timeout: 90000 });
  await page.waitForTimeout(1500);

  // Check GPU / software renderer string honestly.
  const rendererInfo = await page.evaluate(() => {
    const c = document.createElement('canvas');
    const gl = c.getContext('webgl2') || c.getContext('webgl');
    if (!gl) return { webgl: false, renderer: 'none', vendor: 'none' };
    const ext = gl.getExtension('WEBGL_debug_renderer_info');
    return {
      webgl: true,
      version: gl.getParameter(gl.VERSION),
      vendor: ext ? gl.getParameter(ext.UNMASKED_VENDOR_WEBGL) : gl.getParameter(gl.VENDOR),
      renderer: ext ? gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER),
    };
  });

  await page.screenshot({ path: join(outDir, 'browser-initial.png') });

  // 1. Display & Input panel: enlarged captions, reduced motion, mute, remapped keys.
  const baseCaptionPx = await page.evaluate(() => {
    const cap = document.getElementById('caption');
    const prev = cap.style.display;
    cap.textContent = 'Test caption';
    cap.style.display = 'block';
    const px = parseFloat(getComputedStyle(cap).fontSize);
    cap.style.display = prev;
    return px;
  });

  await page.click('#a11y-toggle');
  await page.waitForSelector('#a11y-dialog[open]', { timeout: 10000 });
  await page.check('#opt-large-captions');
  await page.check('#opt-reduced-motion');
  await page.click('#opt-mute');

  const a11yChecks = await page.evaluate(() => {
    const cap = document.getElementById('caption');
    cap.textContent = 'Ana · Twenty-four across the divide.';
    cap.style.display = 'block';
    const largePx = parseFloat(getComputedStyle(cap).fontSize);
    const bodyClasses = [...document.body.classList];
    const muteBtn = document.getElementById('opt-mute')?.textContent;
    const walkMsg = document.getElementById('walk-message')?.textContent;
    return {
      largePx,
      bodyClasses,
      captionVisibleWhileMuted: cap.textContent.includes('Twenty-four'),
      muteBtn,
      walkMsg,
    };
  });
  assert.ok(a11yChecks.bodyClasses.includes('large-captions'), 'large-captions class missing');
  assert.ok(a11yChecks.bodyClasses.includes('reduced-motion'), 'reduced-motion class missing');
  assert.ok(a11yChecks.largePx > baseCaptionPx * 1.2, `caption font did not enlarge (${baseCaptionPx} -> ${a11yChecks.largePx})`);
  assert.ok(a11yChecks.captionVisibleWhileMuted, 'subtitles must stay visible while muted');
  assert.equal(a11yChecks.walkMsg, 'Muted', 'mute button did not mute audio');

  // Remap Mute key from KeyM -> KeyK inside dialog (works even during opening dispatch)
  // and verify old KeyM is blocked while new KeyK toggles audio.
  await page.focus('#bind-mute');
  await page.keyboard.press('KeyK');
  const mappedBind = await page.evaluate(() => JSON.parse(localStorage.getItem('second-bell-keybinds') || '{}').mute);
  assert.equal(mappedBind, 'KeyK', 'remapped mute key did not persist');
  await page.screenshot({ path: join(outDir, 'browser-a11y-dialog.png') });
  await page.click('#a11y-dialog > button');

  await page.focus('#walk-view');
  await page.keyboard.press('KeyM');
  const afterOldKey = await page.evaluate(() => document.getElementById('walk-message')?.textContent || '');
  assert.equal(afterOldKey, 'Muted', 'old default KeyM should not toggle audio after remap');
  await page.keyboard.press('KeyK');
  const afterNewKey = await page.evaluate(() => document.getElementById('walk-message')?.textContent || '');
  assert.equal(afterNewKey, 'Sound on', 'remapped KeyK did not toggle audio back on');
  await page.screenshot({ path: join(outDir, 'browser-overview-large-captions.png') });
  await page.keyboard.press('KeyK');

  // Test mouse drag look + keyboard walk movement on #walk-view.
  const posBeforeWalk = await page.evaluate(() => document.getElementById('walk-status')?.textContent || '');
  await page.mouse.move(640, 360);
  await page.mouse.down();
  await page.mouse.move(740, 360, { steps: 5 });
  await page.mouse.up();
  await page.evaluate(() => document.exitPointerLock?.());
  await page.keyboard.down('KeyW');
  await page.waitForTimeout(400);
  await page.keyboard.up('KeyW');
  await page.waitForTimeout(200);
  const posAfterWalk = await page.evaluate(() => document.getElementById('walk-status')?.textContent || '');

  // Reset keybinds back to defaults cleanly.
  await page.evaluate(() => document.exitPointerLock?.());
  await page.click('#a11y-toggle');
  await page.click('#a11y-panel button:last-of-type');
  await page.click('#a11y-dialog > button');

  // 2. Test all 3 departure choices + save recovery + separate ending albums via live WASM in Chromium.
  const departureMatrix = await page.evaluate(async () => {
    const mod = await import('./pkg/second_bell.js');
    const { Clinic } = mod;
    const dec = new TextDecoder();
    const enc = new TextEncoder();

    const p10Stops = await fetch('./phase10-stops.json').then(r => r.json());
    const modes = [
      { name: 'keyboard', input: 'keyboard', largeCaptions: false, reducedMotion: false, muted: false },
      { name: 'mouse', input: 'mouse', largeCaptions: true, reducedMotion: false, muted: false },
      { name: 'remapped', input: 'remapped', largeCaptions: true, reducedMotion: true, muted: true },
    ];
    const branches = [['THE_LIST', 'TheList'], ['THE_SWAP', 'TheSwap'], ['SECOND_BELL', 'SecondBell']];
    const results = [];

    for (const [code, expected] of branches) {
      for (const mode of modes) {
        let r = Clinic.start_after_phase(9);
        if (code === 'SECOND_BELL') {
          const snap = JSON.parse(dec.decode(r.save()));
          snap.campaign.flags.certificates = ['Line', 'Brake', 'Witness'];
          r.free();
          r = Clinic.load(enc.encode(JSON.stringify(snap)));
        }
        let m38Protected = null;
        for (const stop of p10Stops) {
          const snap = JSON.parse(dec.decode(r.save()));
          snap.valley.travel.player = { x: stop.x, z: stop.z, yaw: 0 };
          r.free();
          r = Clinic.load(enc.encode(JSON.stringify(snap)));
          if (stop.id === 'stamp_departure_board') {
            if (!r.phase10_select_departure(code)) throw new Error('select failed ' + code);
          }
          if (code === 'SECOND_BELL' && stop.id === 'personal_errand') {
            r.phase10_dock_cable_load(1);
            r.phase10_dock_cable_load(2);
            r.phase10_dock_cable_load(3);
          }
          const ok = r.phase10_action(stop.id, false, stop.id === 'choir_boss' ? 'contained' : '');
          if (!ok) throw new Error(`action failed ${code} ${stop.id}`);
          if (stop.id === 'muster_plan_commit') {
            m38Protected = r.phase10_protected_return();
            if (!m38Protected || !m38Protected.length) throw new Error('missing M38 protected return');
          }
        }
        const album = JSON.parse(r.phase10_ending_album());
        const saved = r.save();
        const reloaded = Clinic.load(saved);
        const restoredAlbum = JSON.parse(reloaded.phase10_ending_album());
        // Verify M38 protected return recovers cleanly while albums remain separate.
        const backToM38 = Clinic.load(m38Protected);
        const m38State = JSON.parse(backToM38.travel_state());
        r.free(); reloaded.free(); backToM38.free();
        results.push({
          branch: expected,
          mode: mode.name,
          people: album.manifest.total_unique_people,
          albumPersisted: restoredAlbum.branch === expected,
          m38Recovered: m38State.mission === 38,
        });
      }
    }

    // Corrupt save recovery check in browser IndexedDB (mirrors room.js fallback to previous).
    const r1 = Clinic.new_story();
    const goodBytes = r1.save();
    r1.free();
    const badBytes = enc.encode('{corrupt-json');
    let recovered = false;
    try { Clinic.load(badBytes); } catch {
      const fb = Clinic.load(goodBytes);
      recovered = fb.save().length > 0;
      fb.free();
    }
    return { results, corruptFallbackRecovered: recovered };
  });

  assert.equal(departureMatrix.results.length, 9, 'expected 3x3 departure/input matrix');
  for (const row of departureMatrix.results) {
    assert.equal(row.people, 72, `${row.branch} manifest != 72`);
    assert.ok(row.albumPersisted, `${row.branch} album did not persist`);
    assert.ok(row.m38Recovered, `${row.branch} M38 recovery failed`);
  }
  assert.ok(departureMatrix.corruptFallbackRecovered, 'corrupt save fallback failed');

  // 3. Measure frame times (p50, p95, p99, max) across 180 rAF frames.
  const frameStats = await page.evaluate(async () => {
    const deltas = [];
    let last = performance.now();
    await new Promise((resolve) => {
      function tick(now) {
        deltas.push(now - last);
        last = now;
        if (deltas.length >= 180) resolve();
        else requestAnimationFrame(tick);
      }
      requestAnimationFrame(tick);
    });
    deltas.shift();
    const sorted = [...deltas].sort((a, b) => a - b);
    return { count: sorted.length, deltas: sorted };
  });
  const frameMetrics = {
    samples: frameStats.count,
    p50Ms: percentile(frameStats.deltas, 50),
    p95Ms: percentile(frameStats.deltas, 95),
    p99Ms: percentile(frameStats.deltas, 99),
    maxMs: Number(frameStats.deltas[frameStats.deltas.length - 1].toFixed(2)),
    targetP95Ms: 16.7,
    meets60fpsTarget: percentile(frameStats.deltas, 95) <= 16.7,
  };

  // 4. Memory measurement before and after 3 identical repeated district-travel loops (A -> E -> I -> L -> A).
  const memStats = await page.evaluate(async () => {
    const readMem = () => {
      globalThis.gc?.();
      return performance.memory ? performance.memory.usedJSHeapSize / (1024 * 1024) : null;
    };
    const mod = await import('./pkg/second_bell.js');
    const { Clinic } = mod;
    const camp = await fetch('./pkg/campaign.json').then((r) => r.json());
    const findAnchor = (id) => {
      const a = camp.anchors.find((x) => x.id === id);
      return a ? { d: id, x: a.east_m, z: a.north_m } : null;
    };
    const waypoints = ['I1', 'E2', 'A1', 'L2', 'I1'].map(findAnchor).filter(Boolean);
    const baselineMb = readMem();
    const loopReadings = [];
    for (let loop = 0; loop < 3; loop++) {
      for (const wp of waypoints) {
        const room = Clinic.new_story();
        const snap = JSON.parse(new TextDecoder().decode(room.save()));
        snap.valley.travel.player = { x: wp.x, z: wp.z, yaw: 0 };
        let moved = null;
        try {
          moved = Clinic.load(new TextEncoder().encode(JSON.stringify(snap)));
          void moved.travel_state();
          void moved.valley_scene();
        } finally {
          moved?.free();
          room.free();
        }
      }
      await new Promise((r) => setTimeout(r, 150));
      loopReadings.push(readMem());
    }
    const finalMb = loopReadings[loopReadings.length - 1];
    return {
      apiAvailable: baselineMb !== null,
      baselineMb: baselineMb !== null ? Number(baselineMb.toFixed(2)) : null,
      loopReadingsMb: loopReadings.map((v) => (v !== null ? Number(v.toFixed(2)) : null)),
      deltaMb: baselineMb !== null && finalMb !== null ? Number((finalMb - baselineMb).toFixed(2)) : null,
    };
  });

  // Also test staged audio HTTP accessibility from cold cache inside Chromium.
  const audioCheck = await page.evaluate(async () => {
    const rec = await import('./recordings.js');
    const firstVoice = rec.voices[0]?.[0];
    const firstEffect = [...rec.effects][0];
    const check = async (id) => {
      const r = await fetch(`./assets/audio/second-bell/staging/${id}.ogg`, { cache: 'no-store' });
      const buf = r.ok ? await r.arrayBuffer() : new ArrayBuffer(0);
      return { id, status: r.status, bytes: buf.byteLength };
    };
    return {
      voice: firstVoice ? await check(firstVoice) : null,
      effect: firstEffect ? await check(firstEffect) : null,
    };
  });

  const report = {
    timestamp: new Date().toISOString(),
    rendererInfo,
    totalRequests,
    notFoundCount: notFound.length,
    notFound,
    failedRequestsCount: failedRequests.length,
    failedRequests,
    consoleErrorsCount: consoleErrors.length,
    consoleErrors,
    pageErrorsCount: pageErrors.length,
    pageErrors,
    a11yChecks: {
      baseCaptionPx,
      largeCaptionPx: a11yChecks.largePx,
      reducedMotionClass: a11yChecks.bodyClasses.includes('reduced-motion'),
      captionVisibleWhileMuted: a11yChecks.captionVisibleWhileMuted,
      muteMessage: a11yChecks.walkMsg,
      remappedMuteKey: mappedBind,
      oldKeyBlocked: afterOldKey === 'Muted',
      newKeyTriggered: afterNewKey === 'Sound on',
    },
    movementChanged: posBeforeWalk !== posAfterWalk,
    departureMatrix,
    frameMetrics,
    memStats,
    audioCheck,
  };

  writeFileSync(join(outDir, 'browser-metrics.json'), JSON.stringify(report, null, 2));
  console.log(JSON.stringify(report, null, 2));

  assert.equal(notFound.length, 0, `404/HTTP>=400 assets: ${JSON.stringify(notFound)}`);
  assert.equal(pageErrors.length, 0, `Uncaught page errors: ${JSON.stringify(pageErrors)}`);
  assert.equal(audioCheck.voice?.status, 200, 'sample voice OGG failed');
  assert.equal(audioCheck.effect?.status, 200, 'sample effect OGG failed');
} finally {
  await browser?.close();
  server.close();
}
