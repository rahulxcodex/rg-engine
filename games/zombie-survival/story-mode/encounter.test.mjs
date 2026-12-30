import test from 'node:test';
import assert from 'node:assert/strict';
import { inspectLine, encounter, tick, combat, restoreEncounter, sound } from './encounter.js';
const street = {
  move(w, dx, dz) {
    w.x += dx;
    w.z += dz;
  },
};
const open = () => false;
function setup() {
  const s = encounter(),
    w = s.walkers[0];
  const p = { x: w.x, z: w.z - 1, yaw: 0, pitch: 0 };
  return { s, p, w };
}
test('reach gives 48 full ticks to dodge or interrupt', () => {
  for (const action of ['wait', 'dodge', 'shove', 'fire']) {
    const { s, p, w } = setup();
    for (let i = 0; i < 48; i++) tick(s, p, street, open, 1);
    assert.equal(s.hp, 100);
    assert.equal(w.windup, 1);
    if (action === 'dodge') p.x -= 3;
    if (action === 'shove') combat(s, p, 'Space', open, false);
    if (action === 'fire') combat(s, p, 'KeyF', open, false);
    tick(s, p, street, open, 1);
    assert.equal(s.hp, action === 'wait' ? 88 : 100);
    assert.equal(w.hp <= 0, action === 'fire');
  }
});
test('solid cover blocks sight and projectiles, sound has finite range', () => {
  const { s, p, w } = setup();
  const wall = () => true;
  sound(s, p, 12);
  assert.equal(w.memory, 720);
  assert.equal(s.walkers.at(-1).memory, 0);
  combat(s, p, 'KeyF', wall, false);
  assert.equal(w.hp, 82);
  tick(s, p, street, wall, 1);
  assert.equal(w.windup, 0);
});
test('charge, reload and save replay are deterministic', () => {
  const { s, p, w } = setup();
  s.charge = 100;
  combat(s, p, 'KeyV', open, false);
  assert.equal(s.charge, 100);
  combat(s, p, 'KeyV', open, true);
  assert.equal(s.charge, 80);
  assert.equal(w.stun, 120);
  for (let i = 0; i < 48; i++) tick(s, p, street, open, 1);
  combat(s, p, 'KeyF', open, true);
  for (let i = 0; i < 9; i++) tick(s, p, street, open, 1);
  combat(s, p, 'KeyR', open, true);
  const copy = restoreEncounter(JSON.parse(JSON.stringify(s)));
  for (const state of [s, copy]) for (let i = 0; i < 96; i++) tick(state, p, street, open, 1);
  assert.equal(s.rounds, 30);
  assert.equal(s.reserve, 89);
  assert.deepEqual(s, copy);
  assert.deepEqual(restoreEncounter({ ...s, walkers: [null] }), encounter());
});

test('phone needs two different returns and speaker tests survive a reload', () => {
  const s = encounter();
  assert.match(inspectLine(s, 'badge', false), /Line 2/);
  assert.match(inspectLine(s, 'badge', false), /Line 2/);
  assert.match(inspectLine(s, 'badge', true), /Line 3/);
  assert.equal(inspectLine(s, 'badge', false), '');
  assert.ok(inspectLine(s, 'west', false));
  const restored = restoreEncounter(JSON.parse(JSON.stringify(s)));
  assert.equal(inspectLine(restored, 'west', false), '');
  assert.ok(inspectLine(restored, 'east', false));
});

test('a level shot clears a nearby walker while airborne but hits when crouched', () => {
  for (const height of [1.05, 2.4]) {
    const { s, p, w } = setup();
    s.walkers = [w];
    const hp = w.hp;
    combat(s, p, 'KeyF', open, false, height);
    assert.equal(w.hp < hp, height === 1.05);
  }
});

test('headshots, grazing misses and one-layer timber penetration', () => {
  const shoot = (offset, cover, material) => {
    const {s,p,w} = setup();
    p.z -= 4;
    p.x += offset;
    s.walkers = [w];
    const solid = (x,z) => cover(z-p.z);
    solid.material = () => material;
    const result = combat(s,p,'KeyF',solid,false);
    return [result,w.hp];
  };
  const thin = d => d > 1 && d < 1.18;
  const [label,hp] = shoot(0,()=>false);
  assert.match(label,/Headshot/);
  assert.equal(hp,0);
  assert.equal(shoot(0.4,()=>false)[1],82);
  const [through,remaining] = shoot(0,thin,'timber');
  assert.match(through,/Through cover.*Headshot/);
  assert.ok(remaining>0 && remaining<82);
  assert.equal(shoot(0,thin,'concrete')[1],82);
  assert.equal(shoot(0,d=>thin(d)||thin(d-1),'timber')[1],82);
  assert.equal(shoot(0,d=>d>1 && d<2,'timber')[1],82);
});
