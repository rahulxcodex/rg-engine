// Exercise the browser controls from a new journey, without editing the save or player position.
const assert = require('node:assert/strict');
const { chromium } = require('playwright');

(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM || '/usr/bin/chromium',
    args: ['--no-sandbox', '--enable-unsafe-swiftshader'],
  });
  const page = await browser.newPage({ viewport: { width: 1100, height: 800 } });
  const errors = [];
  page.on('pageerror', e => errors.push(String(e)));
  page.setDefaultTimeout(240000);
  const canvas = page.locator('#walk-view');
  const waitFor = (id, text) => page.locator('#walk-' + id).filter({ hasText: text }).waitFor();
  const press = key => page.keyboard.press(key);
  async function walkUntil(key, text) {
    await page.keyboard.down(key);
    try {
      await waitFor('actions', text);
    } finally {
      await page.keyboard.up(key);
    }
  }
  try {
    await page.goto('http://127.0.0.1:3100/');
    await waitFor('actions', 'Skip dispatch');
    await press('e');
    await waitFor('route', 'M01A');
    await walkUntil('w', 'Take pack');
    await press('e');
    await waitFor('route', 'horn');
    await page.locator('#walk-save').click();
    await waitFor('message', 'Saved');
    await page.locator('#walk-load').click();
    await waitFor('message', 'Restored');
    assert.ok(await canvas.evaluate(el => document.activeElement === el));
    await page.keyboard.down('w');
    await waitFor('route', /\s2 m\s+Lean on the horn/);
    await page.keyboard.up('w');
    await walkUntil('a', 'Lean on the horn');
    await press('e');
    await waitFor('actions', 'Take key');
    await press('e');
    await waitFor('actions', 'Start vehicle');
    await press('g');
    await waitFor('actions', 'Exit vehicle');
    await page.keyboard.down('w');
    await waitFor('route', /[1-9]\d* km\/h/);
    await page.keyboard.up('w');
    await page.keyboard.down('Space');
    await waitFor('actions', 'Exit vehicle');
    await page.keyboard.up('Space');
    await press('e');
    await waitFor('status', 'G · Start vehicle');
    const ammo = async () => (await page.locator('#readout').innerText()).match(/\d+ · \d+/)[0];
    const initialAmmo = await ammo();
    await canvas.click();
    await page.waitForFunction(() => document.pointerLockElement?.id === 'walk-view');
    const heading = () => document.querySelector('#walk-status').textContent.match(/\d+°/)[0];
    const before = await page.evaluate(heading);
    await page.mouse.move(670, 300);
    await page.waitForFunction(old => document.querySelector('#walk-status').textContent.match(/\d+°/)[0] !== old, before);
    assert.equal(await ammo(), initialAmmo);
    await page.mouse.click(670, 300);
    await page.waitForFunction(old => !document.querySelector('#readout').innerText.includes(old), initialAmmo);
    await press('p');
    await page.waitForFunction(() => !document.pointerLockElement);
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
})();
