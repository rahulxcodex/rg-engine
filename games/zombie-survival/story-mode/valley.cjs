const { chromium } = require('playwright');
const assert = require('node:assert/strict');
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM || '/usr/bin/chromium',
    args: ['--no-sandbox', '--enable-unsafe-swiftshader'],
  });
  try {
    const page = await browser.newPage();
    const errors = [];
    page.on('pageerror', (error) => errors.push(error));
    await page.goto('http://127.0.0.1:3100/');
    await page.locator('#walk-open').click();
    await page.locator('#walk-status').filter({ hasText: 'I01' }).waitFor({ timeout: 10000 });
    assert.equal(await page.locator('#walk-site option').count(), 132);
    const view = page.locator('#walk-view');
    if (process.env.WALK_SCREENSHOT) await view.screenshot({ path: process.env.WALK_SCREENSHOT });
    const result = await page.evaluate(async () => {
      const { landscape } = await import('./valley.js');
      const { Clinic } = await import('./pkg/second_bell.js');
      const clinic = Clinic.start();
      const data = JSON.parse(clinic.valley_scene());
      clinic.free();
      const world = landscape(data);
      const homes = world.sites.filter((s) => s.kind === 'home');
      const failures = [];
      for (const { id, x, z } of homes) {
        const player = { x, z: z - 16 };
        for (let i = 0; i < 160; i++) world.move(player, 0, 0.1);
        if (Math.abs(player.z - z) > 0.01) failures.push(id + ' doorway');
        for (let i = 0; i < 80; i++) world.move(player, 0.1, 0);
        if (player.x - x < 4 || player.x - x > 5) failures.push(id + ' wall');
      }
      return { count: homes.length, failures, corners: [world.ground(0, 0), world.ground(8000, 6000)] };
    });
    assert.equal(result.count, 72);
    assert.deepEqual(result.failures, []);
    assert(result.corners.every(Number.isFinite));
    await page.keyboard.down('Shift');
    await page.keyboard.down('w');
    await page.locator('#walk-status').filter({ hasText: 'Flour' }).waitFor({ timeout: 10000 });
    await page.keyboard.up('w');
    await page.keyboard.up('Shift');
    await page.locator('#walk-site').selectOption('A1');
    await page.locator('#valley-grid').filter({ hasText: 'District A' }).waitFor();
    assert.deepEqual(errors, []);
    console.log('Valley walk passed');
  } finally {
    await browser.close();
  }
})();
