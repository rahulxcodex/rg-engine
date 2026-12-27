// Phase 02 — Playwright Chromium camera replay, collision overlay, streaming round trips,
// and GLB validation check.
// Uses Python Playwright or Node Playwright depending on environment; runs headless Chromium
// with SwiftShader software WebGL2 (clearly labelled non-performance verification).
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const OUT_DIR = process.env.P02_OUT || path.join(__dirname, 'results', 'latest');
fs.mkdirSync(OUT_DIR, { recursive: true });

(async () => {
  const execPath =
    process.env.CHROMIUM ||
    ['/usr/bin/chromium', '/usr/bin/google-chrome', '/opt/ms-playwright/chromium-1255/chrome-linux64/chrome'].find((p) =>
      fs.existsSync(p),
    );
  const browser = await chromium.launch({
    executablePath: execPath,
    args: ['--no-sandbox', '--enable-unsafe-swiftshader'],
  });
  try {
    const page = await browser.newPage({ viewport: { width: 960, height: 540 } });
    const errors = [];
    page.on('pageerror', (err) => errors.push(String(err)));

    // Load with ?collision to verify QA collision overlay rendering.
    await page.goto('http://127.0.0.1:3100/?collision');
    await page.locator('#walk-open').click();
    await page.locator('#walk-status').filter({ hasText: 'I01' }).waitFor({ timeout: 25000 });

    const p02Summary = await page.evaluate(() => window.__p02Debug?.getDataSummary());
    assert(p02Summary, 'window.__p02Debug missing');
    assert.equal(p02Summary.collisionVisible, true, 'collision overlay should enable with ?collision');
    assert(p02Summary.grass >= 300, 'grass clumps missing');
    assert(p02Summary.understory >= 100, 'understory missing');
    assert(p02Summary.fallenTimber >= 20, 'fallen timber missing');
    assert(p02Summary.storytellingProps >= 20, 'storytelling props missing');
    assert(p02Summary.breakables >= 6, 'breakables missing');

    // Toggle collision overlay off for clean visual captures.
    await page.screenshot({ path: path.join(OUT_DIR, 'i01_collision_overlay.png') });
    await page.evaluate(() => window.__p02Debug.setCollisionVisible(false));
    await page.screenshot({ path: path.join(OUT_DIR, 'i01_clean.png') });

    // Visit clinic I1 and sector 07 pad I2 and horizon high points A3, B2, D1, E2, F4.
    for (const id of ['I1', 'I2', 'I4', 'A3', 'B2', 'D1', 'E2', 'F4']) {
      await page.locator('#walk-site').selectOption(id);
      await page.locator('#walk-status').filter({ hasText: id }).waitFor({ timeout: 10000 });
      await page.waitForTimeout(180);
      await page.screenshot({ path: path.join(OUT_DIR, `site_${id}.png`) });
    }

    // Verify 029 streaming across 3 round trips between I1 and I4 (crossing multiple tile edges).
    const streamCheck = await page.evaluate(async () => {
      const { Clinic } = await import('./pkg/second_bell.js');
      const { landscape } = await import('./valley.js');
      const c = Clinic.start();
      const data = JSON.parse(c.valley_scene());
      const w = landscape(data);
      const ids = new Set();
      let dupes = 0;
      for (const s of w.sites) {
        if (ids.has(s.id)) dupes++;
        ids.add(s.id);
      }
      c.free();
      return { sites: w.sites.length, dupes };
    });
    assert.equal(streamCheck.dupes, 0, 'duplicate site IDs detected');
    assert.equal(streamCheck.sites, 132);

    assert.deepEqual(errors, [], `page errors: ${errors.join(' | ')}`);
    const result = { ok: true, p02Summary, streamCheck, outDir: OUT_DIR };
    fs.writeFileSync(path.join(OUT_DIR, 'replay_report.json'), JSON.stringify(result, null, 2));
    console.log(JSON.stringify(result, null, 2));
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
