const { chromium } = require('playwright');
const assert = require('node:assert/strict');
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM || '/usr/bin/chromium',
    args: ['--no-sandbox', '--enable-unsafe-swiftshader'],
  });
  try {
    const page = await browser.newPage();
    page.setDefaultTimeout(120000);
    const errors = [];
    page.on('pageerror', (error) => errors.push(error));
    await page.goto('http://127.0.0.1:3100/?practice');
    await page.getByText('Knock · 20 charge').waitFor();
    // Move a checkpoint fixture to each route approach to isolate campaign logic from driving.
    const journal = await page.evaluate(async () => {
      const { Clinic } = await import('./pkg/second_bell.js');
      let room = Clinic.start();
      const data = JSON.parse(room.valley_scene());
      const routes = await (await fetch('./pkg/routes.json')).json();
      const place = (id, dz) => {
        const snapshot = JSON.parse(new TextDecoder().decode(room.save()));
        const site = data.sites.find((s) => s.id === id);
        snapshot.valley.travel.player = { x: site.x, z: site.z + dz, yaw: 0 };
        room.free();
        room = Clinic.load(new TextEncoder().encode(JSON.stringify(snapshot)));
      };
      if (room.confirm_beat('')) throw Error('Remote objective accepted');
      place('I01', -7);
      if (!room.cottage_action(0, true) || room.cottage_action(0, false)) throw Error('Porch choice');
      place('I01', 0);
      room.inspect_site('I01');
      for (const f of data.fragments.slice(1)) {
        place(f.anchor, -12);
        room.inspect_site(f.id);
        room.inspect_site(f.id);
      }
      const field = await (await fetch('./opening.json')).json();
      while (JSON.parse(room.travel_state()).mission <= 4) {
        const state = JSON.parse(room.travel_state());
        const q = field[state.travel.opening.step];
        const snap = JSON.parse(new TextDecoder().decode(room.save()));
        snap.valley.travel.player = { x: q.x, z: q.z, yaw: 0 };
        room.free();
        room = Clinic.load(new TextEncoder().encode(JSON.stringify(snap)));
        if (room.confirm_beat('A') || !room.opening_action(q.id, false, false))
          throw Error('Field objective ' + q.id);
      }
      for (const row of routes.slice(4)) {
        const stops = row.Route.split('–');
        for (let beat = 0; beat < 4; beat++) {
          place(stops[Math.round(((stops.length - 1) * beat) / 3)], -16);
          const state = JSON.parse(room.travel_state());
          if (
            state.mission !== Number(row.ID.slice(1)) ||
            state.beat !== beat ||
            !room.confirm_beat('A')
          )
            throw Error(row.ID + ' beat ' + beat);
        }
      }
      place('I1', -16);
      const result = JSON.parse(room.travel_state());
      room.free();
      return result;
    });
    assert.equal(journal.mission, null);
    assert.equal(Object.keys(journal.choices).length, 8);
    assert.deepEqual(journal.travel.inspected, ['I01']);
    assert.equal(journal.cottage.door_angle_deg, 45);
    assert.equal(journal.fragments.length, 9);
    await page.locator('#walk-open').click();
    await page.locator('#walk-status').filter({ hasText: 'I01' }).waitFor({ timeout: 120000 });
    assert.equal(await page.locator('#walk-site option').count(), 132);
    const view = page.locator('#walk-view');
    if (process.env.WALK_SCREENSHOT) await view.screenshot({ path: process.env.WALK_SCREENSHOT });
    const result = await page.evaluate(async () => {
      const { landscape } = await import('./valley.js');
      const { Clinic } = await import('./pkg/second_bell.js');
      const clinic = Clinic.start();
      const data = JSON.parse(clinic.valley_scene());
      clinic.free();
      const world = landscape(data,await (await fetch('./pkg/campaign.json')).json());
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
    await page.locator('#walk-status').filter({ hasText: 'Flour' }).waitFor({ timeout: 120000 });
    await page.keyboard.up('w');
    await page.keyboard.up('Shift');
    await page.locator('#walk-site').selectOption('A1');
    await page.locator('#valley-grid').filter({ hasText: 'District A' }).waitFor();
    await page.locator('#walk-mode').click();
    await page.locator('#walk-route').filter({ hasText: 'M03' }).waitFor();
    const status = page.locator('#walk-message');
    const controls = page.locator('#walk-actions');
    const press = async (key, until) => {
      await view.focus();
      await page.keyboard.down(key);
      try {
        await until.waitFor({ timeout: 120000 });
      } finally {
        await page.keyboard.up(key);
      }
    };
    await page.keyboard.down('Shift');
    await press('w', page.locator('#walk-route').filter({ hasText: /hatchback . [45] m/ }));
    await page.keyboard.up('Shift');
    await press('a', controls.filter({ hasText: 'Take key' }));
    await controls.getByText('Take key', { exact: false }).click();
    await controls.getByText('Start vehicle', { exact: false }).click();
    await status.filter({ hasText: 'Engine started' }).waitFor();
    const hud = page.locator('#walk-route');
    await press('w', hud.filter({ hasText: 'Fuel 5.99' }));
    await press('Space', controls.filter({ hasText: 'Exit vehicle' }));
    await page.locator('#walk-save').click();
    await status.filter({ hasText: 'Saved' }).waitFor();
    await controls.getByText('Exit vehicle', { exact: false }).click();
    await status.filter({ hasText: 'Parked' }).waitFor();
    await page.locator('#walk-load').click();
    await status.filter({ hasText: 'Restored' }).waitFor();
    await controls.filter({ hasText: 'Exit vehicle' }).waitFor();
    assert.match(await hud.innerText(), /Fuel 5\.99/);
    assert.deepEqual(errors, []);
    console.log('Valley walk passed');
  } finally {
    await browser.close();
  }
})();
