import test from 'node:test';
import assert from 'node:assert/strict';
import { landscape } from '../valley.js';
import { encounter, restoreEncounter, ladder } from '../encounter.js';
import {
  orders,
  issue,
  follow,
  enqueue,
  advancePeople,
  castPositions,
  routine,
  tactics,
} from '../people-p06.js';
import { viseme } from '../cast-p06.js';

const world = landscape({
  cols: 2,
  rows: 2,
  step: 5000,
  heights: [0, 0, 0, 0],
  sites: [
    { id: 'I1', name: 'Clinic', x: 959, z: 959 },
    { id: 'I01', name: 'Home', x: 987, z: 1005 },
  ],
  homes: {},
  roads: [],
  fragments: [],
});
const pad = { x: 985, z: 993 };
const reload = (s) => restoreEncounter(JSON.parse(JSON.stringify(s)));

test('30 escort routes through clinic doors, temporary obstruction and injury', () => {
  for (let run = 0; run < 30; run++) {
    const s = encounter();
    s.walkers.forEach((w) => (w.hp = 0));
    s.injured = run % 2 === 0;
    const player = { x: 987, z: 992 };
    issue(s, 'Come', 6);
    for (; s.ticks < 2000; s.ticks++) {
      const before = { ...s.escort };
      follow(
        s,
        8,
        player,
        pad,
        world,
        (x, z) =>
          world.blocked(x, z, 0.22) ||
          (s.ticks < 300 + run * 3 && Math.abs(x - 959) < 1 && Math.abs(z - 965) < 0.4),
      );
      assert.ok(Math.hypot(before.x - s.escort.x, before.z - s.escort.z) <= 0.076001);
      if (Math.hypot(s.escort.x - pad.x, s.escort.z - pad.z) < 0.25) break;
    }
    assert.ok(s.ticks < 2000, JSON.stringify(s.escort));
  }
});

test('orders persist with a single rally and Wait holds indefinitely', () => {
  const s = encounter();
  for (const order of orders) {
    assert.equal(issue(s, order, 5), false);
    assert.ok(issue(s, order, 6));
    const r = reload(s);
    assert.equal(r.order, order);
    assert.deepEqual(r.rally, s.rally);
    if (order === 'Wait') {
      for (let i = 0; i < 3600; i++) follow(r, 6, pad, pad, world, () => false);
      assert.deepEqual(r.escort, s.escort);
    }
  }
});

test('20 interruptions save pending responses without replaying a commit', () => {
  let s = encounter();
  enqueue(s, 'hatch', 'first');
  enqueue(s, 'band', 'second');
  const tick = () => advancePeople(s, castPositions(s, { step: 6 }, ladder), () => false);
  for (let i = 0; i < 20; i++) {
    s.hurt = 0;
    tick();
    s.hurt = 1;
    tick();
    s = reload(s);
    assert.equal(s.cues[0].cursor, i + 1);
  }
  s.hurt = 0;
  for (let i = 20; i < 240; i++) tick();
  assert.deepEqual(s.cues, [{ id: 'band', text: 'second', cursor: 0 }]);
});

test('three daily rotations provide service even at night', () => {
  const seen = new Set();
  for (let i = 0; i < 4320; i++) {
    const { activity, service } = routine(i);
    seen.add(activity);
    assert.ok(service);
    assert.equal(routine(i, true).service, 'field');
  }
  assert.equal(seen.size, 4);
});

test('30 firing lanes veto friendly fire and prefer reachable shelter', () => {
  for (let i = 0; i < 30; i++) {
    const actor = { x: 0, z: i, armed: true },
      enemy = { x: 10, z: i };
    const ally = { x: 1 + (i % 8), z: i + 0.2 };
    const cover = { x: 2, z: i + 2 };
    assert.equal(tactics(actor, enemy, [], [], () => true).action, 'fire');
    assert.notEqual(tactics(actor, enemy, [ally], [], () => true).action, 'fire');
    assert.equal(tactics(actor, enemy, [ally], [cover], (a) => a !== enemy).target, cover);
  }
});

test('timed mouth controls blend to rest', () => {
  const keys = [{ start: 100, end: 180, open: 1 }];
  assert.deepEqual(
    [0, 80, 100, 180, 200, 220].map((ms) => viseme(keys, ms)),
    [0, 0.5, 1, 1, 0.5, 0],
  );
});

test('Return retraces the doors and Come can leave again after a reload', () => {
  let s = encounter();
  s.walkers.forEach((w) => (w.hp = 0));
  const player = { x: 987, z: 992 };
  for (const [order, goal] of [
    ['Come', pad],
    ['Return', { x: 954.5, z: 960.5 }],
    ['Come', pad],
  ]) {
    issue(s, order, 8);
    s = reload(s);
    for (let i = 0; i < 1100; i++) {
      s.ticks++;
      follow(s, 8, player, pad, world, (x, z) => world.blocked(x, z, 0.22));
    }
    assert.ok(
      Math.hypot(s.escort.x - goal.x, s.escort.z - goal.z) < 0.25,
      JSON.stringify(s.escort),
    );
  }
});

import { voicePlayer } from '../voice-p06.js';
test('only an approved exact variant plays and resumes at the subtitle cursor', () => {
  const cue = { id: 'test', text: 'fixture', cursor: 60 };
  let calls = 0;
  const audio = {
    paused: true,
    currentTime: 0,
    pause() {
      this.paused = true;
    },
    async play() {
      this.paused = false;
      calls++;
    },
  };
  const play = voicePlayer([{ ...cue, durationMs: 3000, approval: 'fixture' }], () => audio);
  play({ ...cue, text: 'different' });
  assert.equal(calls, 0);
  play(cue);
  assert.equal(audio.currentTime, 1);
  play(null);
  assert.ok(audio.paused);
  play({ ...cue, cursor: 90 });
  assert.equal(audio.currentTime, 1.5);
  assert.equal(calls, 2);
});

test('witnessed danger decays into relief and survives reload', () => {
  const s = encounter();
  const positions = castPositions(s, { step: 6 }, ladder);
  Object.assign(s.walkers[0], positions[0]);
  for (let i = 0; i < 60; i++) advancePeople(s, positions, () => true);
  assert.ok(s.mood[0].fear > 0.9);
  const r = reload(s);
  assert.deepEqual(r.mood, s.mood);
  for (let i = 0; i < 60; i++) advancePeople(r, positions, () => false);
  assert.ok(r.mood[0].fear < s.mood[0].fear && r.mood[0].relief > 0.4);
});
