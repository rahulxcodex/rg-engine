const assert = require('node:assert/strict');
const { chromium } = require('playwright');

(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM || '/usr/bin/chromium',
    args: ['--no-sandbox', '--enable-unsafe-swiftshader'],
  });
  try {
    const page = await browser.newPage();
    page.setDefaultTimeout(120000);
    const errors = [];
    const requests = [];
    page.on('pageerror', e => errors.push(String(e)));
    page.on('request', r => {
      if (r.url().endsWith('/Deadzone.html')) requests.push(r.url());
    });
    await page.goto(process.env.STORY_URL || 'http://127.0.0.1:3100/');
    const route = page.locator('#walk-route');
    await route.filter({hasText: 'Day zero'}).waitFor();
    assert.equal(requests.length, 0);
    const before = await route.textContent();
    await page.locator('#survival-open').click();
    const survival = page.frameLocator('#survival iframe');
    await survival.locator('#deploy').click();
    await survival.locator('#hud').waitFor({state:'visible'});
    assert.equal(requests.length, 1);
    await page.keyboard.press('Escape');
    await page.locator('#survival-close').click();
    await page.locator('#survival iframe').waitFor({state:'detached'});
    assert.equal(await route.textContent(), before);
    await page.locator('#walk-view').press('e');
    await route.filter({hasText: 'M01A'}).waitFor();
    assert.deepEqual(errors, []);
    console.log('West Road loaded on demand and the campaign resumed');
  } finally {
    await browser.close();
  }
})();
