// Independent continuous traversal. No checkpoint edits, waypoint warps or journal confirmations.
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
(async () => {
  const browser = await chromium.launch({
    executablePath: process.env.CHROMIUM || '/usr/bin/chromium',
    args: ['--no-sandbox', '--enable-unsafe-swiftshader'],
  });
  try {
    const page = await browser.newPage({ viewport: { width: 1220, height: 850 } });
    page.setDefaultTimeout(120000);
    const errors = [];
    page.on('pageerror', (e) => errors.push(String(e)));
    page.on('console', (msg) => {
      if (msg.type() === 'error') console.error(msg.text());
    });
    await page.goto('http://127.0.0.1:3100/?story');
    const canvas = page.locator('#walk-view');
    const route = page.locator('#walk-route');
    await route.filter({ hasText: 'Day zero' }).waitFor({ timeout: 60000 });
    await canvas.press('e');
    await route.filter({ hasText: 'M01A' }).waitFor();
    await canvas.focus();
    await page.keyboard.down('w');
    await page.locator('#walk-actions').filter({ hasText: 'Take pack' }).waitFor();
    await page.keyboard.up('w');
    await canvas.press('e');
    await route.filter({ hasText: 'horn' }).waitFor();
    await page.locator('#walk-save').click();
    await page.locator('#walk-message').filter({ hasText: 'Saved' }).waitFor();
    await page.reload();
    await route.filter({ hasText: 'Day zero' }).waitFor({ timeout: 60000 });
    await page.locator('#walk-load').click();
    await route.filter({ hasText: 'horn' }).waitFor();
    await canvas.press('p');
    const runs = await page.evaluate(async () => {
      const { Clinic } = await import('./pkg/second_bell.js');
      const { landscape } = await import('./valley.js');
      const { clear, encounter, tick, sound, distance, inspectLine } = await import('./encounter.js');
      const stops = await (await fetch('./opening.json')).json();
      const runs = [];
      for (const alt of [false, true]) {
        let room = Clinic.new_story();
        const read = () => JSON.parse(room.travel_state());
        const world = landscape(JSON.parse(room.valley_scene()),await (await fetch('./pkg/campaign.json')).json());
        const { player: p, parked } = read().travel;
        const solid = (x, z) =>
          world.blocked(x, z, 0.22) ||
          parked.some((c) => Math.abs(c.x - x) < 1.35 && Math.abs(c.z - z) < 2.65);
        const fight = encounter();
        const check = (ok, what) => {
          if (!ok) throw Error(what + ' at ' + JSON.stringify(p));
        };
        check(!room.confirm_beat('') && !room.opening_action('pack', false, false), 'remote action');
        room.finish_dispatch();
        // Use an independent half-metre search around blocking geometry.
        function path(target) {
          const start = { x: p.x, z: p.z, cost: 0 };
          const frontier = [start],
            seen = new Set();
          for (let n = 0; n < 40000 && frontier.length; n++) {
            const a = frontier.pop();
            if (distance(a, target) < 1.3 && clear(a, target, solid)) {
              const result = [];
              for (let b = a; b.prev; b = b.prev) result.unshift(b);
              return result;
            }
            for (let x = -1; x <= 1; x++)
              for (let z = -1; z <= 1; z++) {
                const b = { x: a.x + 0.5 * x, z: a.z + 0.5 * z, prev: a };
                const key = b.x + ',' + b.z;
                if (seen.has(key) || solid(b.x, b.z) || !clear(a, b, solid)) continue;
                seen.add(key);
                b.cost = distance(b, target);
                let l = 0,
                  r = frontier.length;
                while (l < r) {
                  const m = (l + r) >> 1;
                  if (frontier[m].cost > b.cost) l = m + 1;
                  else r = m;
                }
                frontier.splice(l, 0, b);
              }
          }
          throw Error('No route to ' + target.id);
        }
        const visited = [];
        while (read().mission < 3) {
          const i = read().travel.opening.step,
            q = stops[i];
          check(!!q && visited.length <= 20, 'invalid step');
          for (const v of path(alt ? (q.pharmacy ?? q.copy ?? q) : q)) {
            const steps = Math.ceil(distance(p, v) * 6);
            for (let j = steps; j > 0; j--) {
              p.x += (v.x - p.x) / j;
              p.z += (v.z - p.z) / j;
              room.travel_move(p.x, p.z, 0, false, false, 0);
              tick(fight, p, world, solid, i);
              check(fight.hp > 0, 'fatal damage before ' + q.id);
            }
          }
          check(!room.confirm_beat(''), 'journal bypass');
          if (q.id === 'badge') {
            check(inspectLine(fight, q.id, false) && inspectLine(fight, q.id, true), 'line comparison');
          }
          if (q.id === 'west' || q.id === 'east') {
            check(inspectLine(fight, q.id, false), 'speaker test');
            sound(fight, q, 18);
          }
          check(!inspectLine(fight, q.id, false), 'return or plate missing');
          if (q.id === 'band')
            check(!room.opening_action('band', true, false), 'wrong wristband accepted');
          check(
            room.opening_action(
              q.id,
              alt && ['shutter', 'hatch', 'window1', 'window2', 'window3', 'garden'].includes(q.id),
              false,
            ),
            q.id,
          );
          if (['car', 'horn', 'garden'].includes(q.id)) sound(fight, q, 27);
          if (q.id === 'slide') fight.smoke = 420;
          check(!room.opening_action(q.id, false, false), 'duplicate ' + q.id);
          if (q.id === 'badge') {
            const handoff = read();
            check(handoff.mission === 2, 'M02 handoff');
            const items = handoff.travel.opening.inventory;
            for (const item of ['Knock', 'Pocket receiver', 'Dry cot'])
              check(items.filter(x => x === item).length === 1, item);
            check(!items.includes('Medical case'), 'case still held');
          }
          visited.push(q.id);
          room.save_encounter(JSON.stringify(fight));
          const bytes = room.save();
          room.free();
          room = Clinic.load(bytes);
          check(read().travel.opening.encounter.ticks === fight.ticks, 'save');
        }
        const state = read();
        runs.push({
          visited,
          inventory: state.travel.opening.inventory,
          fragments: state.fragments,
          hp: fight.hp,
          mission: state.mission,
        });
        room.free();
      }
      return runs;
    });
    for (const [i, r] of runs.entries()) {
      assert.equal(r.visited.length, 19 + i);
      assert.equal(r.visited.includes('attic'), i === 1);
      assert.deepEqual(r.fragments, [1]);
      assert.equal(r.mission, 3);
      for (const item of [
        'Knock',
        'Pocket receiver',
        'Dry cot',
        'West plate',
        'East plate',
        'Two-channel patch lead',
      ])
        assert(r.inventory.includes(item));
    }
    assert.deepEqual(errors, []);
    console.log(runs);
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
