import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { Vector3 } from 'three';
import { collapse } from '../body-p05.js';
import {
  spawn,
  advance,
  arena,
  specs,
  hear,
  sees,
  impact,
  mobility,
  damage,
  floor,
  migrate,
} from '../infected-p05.js';
const make = (kind = 'Walker', x = 0, z = 0) => spawn(kind, kind, x, z, 26);
const player = () => ({ x: 0, z: 1, deep: true, moving: true });
function run(w, p, n, env = {}) {
  let hits = 0;
  for (let i = 0; i < n; i++) hits += arena([w], p, env);
  return hits;
}
test('ten contracts agree with Rust, quests one and two exclude later types', () => {
  const rust = fs.readFileSync(new URL('../src/contracts.rs', import.meta.url), 'utf8');
  assert.equal(Object.keys(specs).length, 10);
  for (const [k, s] of Object.entries(specs)) {
    const block = rust.split('Self::' + k + ' => EnemySpec {')[1].split('},')[0];
    assert.deepEqual(
      [...block.matchAll(/(?:new\(|hp: |speed_mps: |damage: |telegraph_ticks: )([\d.]+)/g)].map(
        (m) => +m[1],
      ),
      [s.debut, s.hp, s.speed, s.damage, s.ticks],
    );
    if (k !== 'Walker') for (const m of [1, 2]) assert.throws(() => spawn(k, 0, 0, 0, m));
  }
});
for (const [kind, s] of Object.entries(specs)) {
  test(kind + ' contact, missed action, stun and opaque cover', () => {
    for (const mode of ['hit', 'miss', 'interrupt', 'wall']) {
      const w = make(kind),
        p = player();
      const env = mode === 'wall' ? { solid: () => true } : {};
      if (kind === 'Sleeper') w.awake = true;
      if (kind === 'BellCarrier') w.disabled = true;
      assert.equal(run(w, p, s.ticks, env), 0);
      if (mode === 'miss') p.x = 10;
      if (mode === 'interrupt') w.stun = 20;
      const dealt = run(w, p, 15, env);
      assert.equal(dealt, mode === 'hit' ? s.damage : 0, mode);
    }
  });
}
test('door tests and breach, reinforced and climb capability', () => {
  for (let i = 0; i < 30; i++) {
    for (const weak of [true, false]) {
      const door = { x: 0, z: 0.5, closed: true, weak },
        w = make('Breaker');
      const env = { door, solid: () => door.closed };
      assert.equal(run(w, player(), 60, env), 0);
      assert.equal(door.closed, true);
      if (weak) assert.equal(w.tests, 2);
      run(w, player(), 1, env);
      assert.equal(door.closed, !weak);
    }
    const link = { from: 0, to: 2, kinds: ['Clinger'] };
    const path = floor(3, 1, (x) => x === 1, [link]);
    assert.equal(path(0, 2, 'Walker'), null);
    assert.equal(path(0, 2, 'Clinger').length, 1);
    link.closed = true;
    assert.equal(path(0, 2, 'Clinger'), null);
  }
});
test('sensory special cases', () => {
  const listener = make('Listener'),
    p = { x: 0, z: 12 };
  hear([listener], { x: 4, z: 0 }, 8);
  run(listener, p, 37);
  assert.equal(listener.clicks, 2);
  run(listener, p, 30);
  assert.ok(listener.x > 0);
  assert.ok(Math.abs(listener.z) < 1e-9);
  const w = make('Wader');
  run(w, player(), 61);
  assert.ok(w.pulling);
  run(w, { ...player(), deep: false }, 1);
  assert.equal(w.pulling, false);
  const sleeper = make('Sleeper');
  run(sleeper, { ...player(), quiet: true }, 109);
  run(sleeper, { ...player(), z: 4.1 }, 109);
  assert.ok(!sleeper.awake);
  run(sleeper, player(), 109);
  assert.ok(sleeper.awake);
  const clinger = make('Clinger');
  run(clinger, player(), 31);
  assert.equal(clinger.tell, 'shadow');
  clinger.broken = true;
  assert.equal(run(clinger, player(), 43), 0);
  const shadow = make('Shadow');
  run(shadow, { ...player(), reflective: true }, 70, { shade: { x: -4, z: 0 } });
  assert.ok(shadow.x < 0);
  for (const disabled of [false, true]) {
    const bell = make('BellCarrier'),
      a = make('Walker', 45),
      b = make('Walker', 45.1);
    run(bell, player(), 120);
    bell.disabled = disabled;
    advance(bell, player(), [bell, a, b]);
    assert.equal(a.memory, disabled ? 0 : 720);
    assert.equal(b.memory, 0);
  }
});
test('material loss, field of view, occlusion and memory expiry', () => {
  for (const walls of [0, 1, 2]) {
    const block = (x) => (walls >= 1 && x > 1 && x < 2) || (walls === 2 && x > 3 && x < 4);
    for (const r of [7, 8, 16, 32]) {
      const w = make();
      hear([w], { x: 8, z: 0 }, r, block);
      assert.equal(!!w.memory, r >= 8 * 2 ** walls);
    }
  }
  for (let i = 0; i < 100; i++) {
    const w = make(),
      p = { x: 0, z: 1 + (i % 40) };
    assert.equal(
      sees(w, p, () => i % 3 === 0),
      i % 3 !== 0 && p.z <= 32,
    );
    assert.ok(!sees(w, { x: 0, z: -10 }));
  }
  const w = make();
  advance(w, { x: 0, z: 5 }, [w]);
  run(w, { x: 15, z: 0, smoke: true }, 719);
  assert.equal(w.goal.z, 5);
  run(w, { x: 15, z: 0, smoke: true }, 1);
  assert.equal(w.goal, null);
});
test('100 shortest paths around a wall and 100 stable migrations', () => {
  const route = floor(12, 12, (x, z) => x === 5 && z !== 10);
  const w = make();
  for (let i = 0; i < 100; i++) {
    const a = i % 10,
      b = Math.floor(i / 10);
    assert.equal(route(12 * a, 11 + 12 * b).length, 31 - a - b);
    const lane = { x: 35 + i, z: 0 };
    assert.ok(!migrate([w], w.id, i, lane, player(), () => true));
    assert.ok(migrate([w], w.id, i, lane, player(), () => false));
    assert.equal(w.x, lane.x);
  }
});
test('50 articulated falls and 100 local hit directions, persistent injuries', () => {
  for (let i = 0; i < 100; i++) {
    const w = make();
    w.yaw = i / 10;
    const angle = w.yaw + ((i % 4) * Math.PI) / 2;
    impact(w, { x: Math.sin(angle), z: Math.cos(angle) }, 20, i % 2 ? 'arm' : 'leg');
    assert.equal(w.hit, ['Front', 'Right', 'Back', 'Left'][i % 4]);
    const restored = JSON.parse(JSON.stringify(w));
    assert.ok(i % 2 ? damage(restored) < 12 : mobility(restored) < 1);
    if (i >= 50) continue;
    const body = collapse(
      [0.8, 1.25, 1.65].map((y) => new Vector3(0, y, 0)),
      new Vector3(i / 20, 0, -2),
    );
    for (let j = 0; j < 480; j++) {
      body.step();
      assert.ok(body.joints.every((p) => p.y >= 0));
    }
    assert.ok(body.asleep);
  }
});
