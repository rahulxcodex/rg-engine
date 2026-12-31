import test from 'node:test';
import assert from 'node:assert/strict';
import * as T from 'three';
import { bodyMotion, crashResponse } from '../body-motion.js';
import { beginUse, advanceUse } from '../supplies.js';
import { plantGroves, groundShade } from '../groves.js';
import { createTreeBatches } from '../tree-batches.js';

test('landing, reach and ejection recover even after a skipped frame', () => {
  const rest = bodyMotion({}, 0);
  const land = { landTick: 50, impact: 6 };
  assert.ok(bodyMotion(land, 55).y < -0.08);
  assert.deepEqual(bodyMotion(land, 90), rest);
  assert.ok(bodyMotion({ reachTick: 0 }, 8).reach > 0.9);
  assert.ok(bodyMotion({ exitTick: 0 }, 9).roll > 0.09);
  assert.ok(bodyMotion({ air: { vyMps: 4 } }, 1).tilt > 0);
  assert.ok(bodyMotion({ air: { vyMps: -4 } }, 1).tilt < 0);
  assert.equal(bodyMotion({ useTick: null }, 20).use, 0);
});

test('all three cars can eject, blast triggers only at the damage transition', () => {
  for (const limit of [42, 45, 50]) {
    assert.equal(crashResponse(15, limit, 0, 9).eject, false);
    assert.equal(crashResponse(limit, limit, 0, 30).eject, true);
    assert.equal(crashResponse(20, limit, 95, 100).blast, true);
    assert.equal(crashResponse(20, limit, 100, 100).blast, false);
  }
});

test('treatment spends once at completion, damage cancels with no spend', () => {
  const local = {},
    fight = { hp: 70 },
    stamina = { value: 30 };
  const register = ['IC02', 'IC03', 'IC04'].map((ic_id) => ({ ic_id, carried: 1 }));
  const spent = [];
  const room = {
    inv_view: () => JSON.stringify({ register }),
    inv_action: (command) => {
      spent.push(command);
      return 'Use ' + command.slice(4) + ': Consumed';
    },
  };
  const start = (key) => beginUse(key, local, 0, fight, stamina, room);
  const step = (t) => advanceUse(local, t, fight, stamina, room, true);
  start('KeyU');
  step(57);
  fight.hurt = 42;
  step(58);
  assert.equal(spent.length, 0);
  fight.hurt = 0;
  for (const key of ['KeyU', 'KeyI', 'KeyO']) {
    start(key);
    step(58);
    step(59);
  }
  assert.deepEqual(spent, ['use:IC02', 'use:IC03', 'use:IC04']);
  assert.equal(fight.hp, 100);
  assert.equal(fight.armor, 25);
  assert.equal(stamina.value, 100);
});

test('groves are repeatable and avoid roads, water and house footprints', () => {
  function sample() {
    const trees = [],
      walls = [];
    plantGroves({
      width: 800,
      depth: 800,
      trees,
      walls,
      ground: () => 0,
      sites: [],
      footprints: [{ x: 400, z: 400, r: 85 }],
      roadDist: (x) => Math.abs(x - 250),
      water: { depth: (_, z) => (z < 110 ? 1 : 0) },
    });
    assert.ok(trees.length > 100);
    assert.equal(walls.length, trees.length);
    for (const t of trees) {
      assert.ok(Math.abs(t.x - 250) >= 7 && t.z >= 110);
      assert.ok(Math.max(Math.abs(t.x - 400), Math.abs(t.z - 400)) >= 85);
    }
    return trees;
  }
  assert.deepEqual(sample(), sample());
});

test('tree batches retire the old window after crossing the valley', () => {
  const pine = new T.Mesh(new T.BoxGeometry(), new T.MeshLambertMaterial());
  const trees = [10, 7500].map((x) => ({ x, z: 10, y: 0, angle: 0, type: 'pine', size: 1 }));
  const scene = new T.Scene();
  const batch = createTreeBatches(T, scene, { trees }, { pine });
  for (const x of [10, 7500, 10]) {
    batch.update({ x, z: 10 });
    assert.equal(batch.counts().liveTrees, 1);
    assert.equal(scene.children.length, 1);
  }
  batch.dispose();
  assert.equal(scene.children.length, 0);
});

test('contact shading fades to unmodified terrain outside nearby structures', () => {
  const shade = groundShade({
    trees: [{ x: 10, z: 20, size: 1 }],
    sites: [{ x: 40, z: 20, hx: 5, hz: 4 }],
    neighborhood: { footprints: [{ x: 70, z: 20, r: 6 }] },
  });
  assert.ok(shade(10, 20) < shade(13, 20));
  assert.ok(shade(46, 20) < 1);
  assert.ok(shade(74, 20) < 1);
  assert.equal(shade(85, 20), 1);
});
