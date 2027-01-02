// P2 Release Evidence — Headless Electron verification of staged desktop app (karst://valley).
// Run via: xvfb-run -a <electron-bin> qa/p2-electron-verify.cjs <staged-app-dir> <evidence-out-dir>
const { app, BrowserWindow, protocol, net } = require('electron');
const path = require('node:path');
const fs = require('node:fs');
const { pathToFileURL } = require('node:url');

const positional = process.argv.slice(1).filter((a) => !a.startsWith('-') && path.resolve(a) !== __filename);
const stagedDir = path.resolve(process.env.STAGED_DIR || positional[0] || '');
const outDir = path.resolve(process.env.EVIDENCE_DIR || positional[1] || path.join(__dirname, '..', 'plan', 'p2-evidence'));
if (!stagedDir || !fs.existsSync(path.join(stagedDir, 'index.html'))) {
  console.error('Usage: electron p2-electron-verify.cjs <staged-app-dir> <evidence-out-dir>');
  process.exit(1);
}
fs.mkdirSync(outDir, { recursive: true });

app.commandLine.appendSwitch('no-sandbox');
app.commandLine.appendSwitch('disable-gpu-sandbox');
app.commandLine.appendSwitch('disable-dev-shm-usage');
app.commandLine.appendSwitch('use-gl', 'angle');
app.commandLine.appendSwitch('use-angle', 'swiftshader-webgl');
app.commandLine.appendSwitch('enable-unsafe-swiftshader');
app.commandLine.appendSwitch('ignore-gpu-blocklist');

protocol.registerSchemesAsPrivileged([
  {
    scheme: 'karst',
    privileges: { standard: true, secure: true, supportFetchAPI: true, stream: true },
  },
]);

const missingAssets = [];
const consoleErrors = [];
const pageErrors = [];
let servedCount = 0;

app.whenReady().then(async () => {
  // Exact same karst:// protocol routing rule as free-roam/main.cjs
  protocol.handle('karst', (request) => {
    const url = new URL(request.url);
    if (
      url.host !== 'valley' ||
      !/^\/(?:(?:pkg\/(?:(?:ktx2\/)?(?:districts\/)?)?)?[\w.-]+\.(html|js|glb|jpg|png|wav|json|bin|wasm|css|ktx2)|assets\/audio\/second-bell\/staging\/[a-z0-9_]+\.ogg|pkg\/basis\/basis_transcoder\.(js|wasm))$/.test(
        url.pathname,
      )
    ) {
      missingAssets.push({ status: 404, url: request.url, reason: 'blocked_or_unmatched_route' });
      return new Response(null, { status: 404 });
    }
    const target = path.join(stagedDir, url.pathname);
    if (!fs.existsSync(target)) {
      missingAssets.push({ status: 404, url: request.url, reason: 'file_missing_in_stage' });
      return new Response(null, { status: 404 });
    }
    servedCount += 1;
    const ext = path.extname(target).toLowerCase();
    const mime = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm', '.json': 'application/json', '.glb': 'model/gltf-binary', '.jpg': 'image/jpeg', '.png': 'image/png', '.wav': 'audio/wav', '.ogg': 'audio/ogg', '.css': 'text/css', '.ktx2': 'image/ktx2' }[ext] || 'application/octet-stream';
    return new Response(fs.readFileSync(target), { status: 200, headers: { 'Content-Type': mime } });
  });

  const win = new BrowserWindow({
    width: 1280,
    height: 720,
    show: false,
    backgroundColor: '#101917',
    webPreferences: {
      sandbox: true,
      contextIsolation: true,
      nodeIntegration: false,
    },
  });

  win.webContents.on('console-message', (_event, level, message) => {
    if (level >= 3) consoleErrors.push(message);
  });
  win.webContents.on('did-fail-load', (_event, code, desc, url) => {
    console.error('did-fail-load', code, desc, url);
    pageErrors.push(`did-fail-load ${code} ${desc} ${url}`);
  });
  win.webContents.on('render-process-gone', (_event, details) => {
    console.error('render-process-gone', details);
    pageErrors.push(`render-process-gone: ${JSON.stringify(details)}`);
  });

  await win.loadURL('karst://valley/index.html');
  await new Promise((r) => setTimeout(r, 2000));

  const titleCheck = await win.webContents.executeJavaScript(`({
    hasTitle: !!document.getElementById('title-screen'),
    buttons: [...document.querySelectorAll('#title-screen button')].map(b => b.textContent),
    hasGraphics: !!document.getElementById('quality'),
  })`);
  const titleImg = await win.webContents.capturePage();
  fs.writeFileSync(path.join(outDir, 'electron-title.png'), titleImg.toPNG());

  // Click Start Game and wait for openWalk() to finish loading GLBs/WASM.
  await win.webContents.executeJavaScript(`document.querySelector('#title-screen button')?.click()`);
  const deadline = Date.now() + 90000;
  while (Date.now() < deadline) {
    const ready = await win.webContents.executeJavaScript(`!!document.getElementById('walk-open')?.hidden`).catch(() => false);
    if (ready) break;
    await new Promise((r) => setTimeout(r, 500));
  }
  await new Promise((r) => setTimeout(r, 1500));

  const gameCheck = await win.webContents.executeJavaScript(`(async () => {
    const rec = await import('./recordings.js');
    const firstVoice = rec.voices[0]?.[0];
    const firstEffect = [...rec.effects][0];
    const vResp = await fetch('./assets/audio/second-bell/staging/' + firstVoice + '.ogg');
    const eResp = await fetch('./assets/audio/second-bell/staging/' + firstEffect + '.ogg');
    const vBuf = vResp.ok ? await vResp.arrayBuffer() : new ArrayBuffer(0);
    const eBuf = eResp.ok ? await eResp.arrayBuffer() : new ArrayBuffer(0);

    // Check pause menu and a11y panel wiring in desktop Electron mode.
    window.dispatchEvent(new KeyboardEvent('keydown', { code: 'KeyP', bubbles: true }));
    const pauseOpen = !!document.getElementById('pause-menu')?.open;
    const hasA11yPanel = !!document.getElementById('a11y-panel');
    const hasSave = !!document.getElementById('walk-save');
    const hasLoad = !!document.getElementById('walk-load');
    const hasLargeCap = !!document.getElementById('opt-large-captions');
    const hasReduced = !!document.getElementById('opt-reduced-motion');
    const hasMute = !!document.getElementById('opt-mute');
    const hasBindInteract = !!document.getElementById('bind-interact');

    // Verify WASM save & reload + 3 departures inside sandboxed Electron renderer.
    const { Clinic } = await import('./pkg/second_bell.js');
    const r = Clinic.new_story();
    const bytes = r.save();
    const r2 = Clinic.load(bytes);
    const saveRoundtripOk = r2.save().length === bytes.length;
    r.free(); r2.free();

    const p10Stops = await fetch('./phase10-stops.json').then(r => r.json());
    const enc = new TextEncoder();
    const dec = new TextDecoder();
    const branchPairs = [['THE_LIST', 'TheList'], ['THE_SWAP', 'TheSwap'], ['SECOND_BELL', 'SecondBell']];
    const branches = branchPairs.map(([code, expected]) => {
      let b = Clinic.start_after_phase(9);
      const snap = JSON.parse(dec.decode(b.save()));
      if (code === 'SECOND_BELL') {
        snap.campaign.flags.certificates = ['Line', 'Brake', 'Witness'];
      }
      b.free();
      b = Clinic.load(enc.encode(JSON.stringify(snap)));
      for (const stop of p10Stops) {
        const s = JSON.parse(dec.decode(b.save()));
        s.valley.travel.player = { x: stop.x, z: stop.z, yaw: 0 };
        b.free();
        b = Clinic.load(enc.encode(JSON.stringify(s)));
        if (stop.id === 'stamp_departure_board') {
          if (!b.phase10_select_departure(code)) throw new Error('select failed ' + code);
        }
        if (code === 'SECOND_BELL' && stop.id === 'personal_errand') {
          b.phase10_dock_cable_load(1);
          b.phase10_dock_cable_load(2);
          b.phase10_dock_cable_load(3);
        }
        const ok = b.phase10_action(stop.id, false, stop.id === 'choir_boss' ? 'contained' : '');
        if (!ok) throw new Error('action failed ' + code + ' ' + stop.id);
      }
      const album = JSON.parse(b.phase10_ending_album());
      b.free();
      return { branch: expected, ok: album.branch === expected, total: album.manifest.total_unique_people };
    });

    // Close pause menu for clean screenshot.
    document.getElementById('pause-menu')?.close();

    return {
      voiceStatus: vResp.status,
      voiceBytes: vBuf.byteLength,
      effectStatus: eResp.status,
      effectBytes: eBuf.byteLength,
      pauseOpen,
      hasA11yPanel,
      hasSave,
      hasLoad,
      hasLargeCap,
      hasReduced,
      hasMute,
      hasBindInteract,
      saveRoundtripOk,
      branches,
      walkStatus: document.getElementById('walk-status')?.textContent || '',
      hasCanvas: !!document.getElementById('walk-view'),
    };
  })()`);

  await new Promise((r) => setTimeout(r, 800));
  const fieldImg = await win.webContents.capturePage();
  fs.writeFileSync(path.join(outDir, 'electron-field.png'), fieldImg.toPNG());

  const report = {
    timestamp: new Date().toISOString(),
    electronVersion: process.versions.electron,
    chromeVersion: process.versions.chrome,
    stagedDir,
    servedCount,
    missingAssetsCount: missingAssets.length,
    missingAssets,
    consoleErrorsCount: consoleErrors.length,
    consoleErrors,
    pageErrorsCount: pageErrors.length,
    pageErrors,
    titleCheck,
    gameCheck,
  };
  fs.writeFileSync(path.join(outDir, 'electron-metrics.json'), JSON.stringify(report, null, 2));
  console.log(JSON.stringify(report, null, 2));

  const failed =
    missingAssets.length > 0 ||
    pageErrors.length > 0 ||
    !titleCheck.hasTitle ||
    gameCheck.voiceStatus !== 200 ||
    gameCheck.effectStatus !== 200 ||
    !gameCheck.pauseOpen ||
    !gameCheck.hasA11yPanel ||
    !gameCheck.saveRoundtripOk ||
    !gameCheck.branches.every((b) => b.ok && b.total === 72);

  app.exit(failed ? 1 : 0);
}).catch((err) => {
  console.error(err);
  app.exit(1);
});
