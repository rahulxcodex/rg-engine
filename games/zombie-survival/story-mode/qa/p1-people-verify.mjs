// P1 Pillar 2 JS verifier: routines (daylight base, dusk refuge, night bell, remote phone),
// 4 follower orders (Wait/Come/CoverDoor/Return), rally, hand signals, tactics (retreat/cover/assist/fire).
import assert from 'node:assert/strict';
import { issue, orders, routine, tactics } from '../people-p06.js';

// 1. Routines: daylight base, dusk refuge, night bell, remote phone recovery.
assert.deepEqual(routine(9 * 60), { activity: 'work', service: 'base' });
assert.deepEqual(routine(12 * 60 + 30), { activity: 'food', service: 'refuge' });
assert.deepEqual(routine(19 * 60 + 30), { activity: 'food', service: 'refuge' });
assert.deepEqual(routine(22 * 60), { activity: 'rest', service: 'bell' });
assert.deepEqual(routine(6 * 60 + 30), { activity: 'travel', service: 'phone' });
assert.deepEqual(routine(18 * 60 + 30), { activity: 'travel', service: 'phone' });
assert.deepEqual(routine(22 * 60, true), { activity: 'work', service: 'field' });

// 2. All 4 follower orders + hand signal timer (60 ticks).
assert.deepEqual(orders, ['Wait', 'Come', 'CoverDoor', 'Return']);
for (const order of orders) {
  const s = { escort: { x: 956, z: 958 }, waypoint: 1 };
  assert.equal(issue(s, order, 7), true);
  assert.equal(s.order, order);
  assert.equal(s.signal, 60);
  assert.equal(s.stuck, 0);
  // Invalid step outside escort window rejects cleanly.
  assert.equal(issue(s, order, 2), false);
}

// 3. Tactics: retreat when injured/close, cover when available, assist injured ally, fire only when safe.
const clearAll = () => true;
const enemy = { x: 10, z: 0 };
assert.equal(tactics({ x: 0, z: 0, injured: true, armed: true }, enemy, [], [], clearAll).action, 'retreat');
assert.equal(tactics({ x: 9, z: 0, armed: true }, enemy, [], [], clearAll).action, 'retreat');
const shelter = { x: 2, z: 1, reserved: false };
assert.equal(
  tactics({ x: 0, z: 0, armed: true }, enemy, [], [shelter], (a, b) => !(a === enemy && b === shelter)).action,
  'cover',
);
assert.equal(
  tactics({ x: 0, z: 0, armed: true }, enemy, [{ x: 1, z: 0, injured: true }], [], clearAll).action,
  'assist',
);
assert.equal(tactics({ x: 0, z: 0, armed: true }, enemy, [], [], clearAll).action, 'fire');
// Friendly fire blocked when ally sits on line of sight!
assert.equal(
  tactics({ x: 0, z: 0, armed: true }, enemy, [{ x: 5, z: 0, injured: false }], [], clearAll).action,
  'retreat',
);

console.log('P1 PEOPLE VERIFY PASS:', JSON.stringify({
  services: ['base', 'refuge', 'bell', 'phone', 'field'],
  followerOrders: orders,
  tacticsVerified: ['retreat', 'cover', 'assist', 'fire', 'friendly_fire_block'],
}));
