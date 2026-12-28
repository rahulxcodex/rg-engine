import test from 'node:test';
import assert from 'node:assert/strict';
import {
  MATERIALS,
  createBreakable,
  createBuoyantBody,
  createTrap,
  damageBreakable,
  disarmTrap,
  equilibriumWaterY,
  resetTrap,
  stepBuoyantBody,
  stepVegetationPatch,
  sweepAabb,
  triggerTrap,
} from '../physics-p07.js';
import {
  AUDIO_BUSES,
  INFECTED_VOCAL_PALETTES,
  REVERB_ZONES,
  blendReverbZone,
  computeOcclusion,
  createAdaptiveScore,
  effectiveBusDb,
  soundscape,
  spatializeSource,
} from '../soundscape.js';

test('P07-085/086/088/091/092/094 JS physics mirrors', () => {
  assert.ok(MATERIALS.concrete.friction > MATERIALS.steel.friction);
  const hit = sweepAabb(
    { min: { x: 5, y: 0, z: -2 }, max: { x: 5.05, y: 4, z: 2 } },
    { x: 0, y: 1, z: 0 },
    { x: 20, y: 1, z: 0 },
    0.1,
  );
  assert.ok(hit && Math.abs(hit.t * 20 - 4.9) <= 0.03);

  const b = createBreakable('win_1', 'glass', 40, 12);
  assert.equal(damageBreakable(b, 20), false);
  assert.equal(damageBreakable(b, 25), true);
  assert.equal(damageBreakable(b, 50), false);
  assert.equal(b.colliderActive, false);

  const body = createBuoyantBody(4, 1, 500);
  for (let i = 0; i < 600; i++) stepBuoyantBody(body, 2);
  assert.ok(Math.abs(body.y - equilibriumWaterY(body, 2)) <= 0.05);
  assert.equal(body.splashCount, 1);

  const patch = { x: 0, z: 0, radius: 1, bend: 0, footprint: 0 };
  stepVegetationPatch(patch, { x: 0, z: 0 });
  assert.ok(patch.bend > 0.5);
  for (let i = 0; i < 90; i++) stepVegetationPatch(patch, { x: 5, z: 0 });
  assert.equal(patch.bend, 0);

  const trap = createTrap('t1');
  assert.equal(triggerTrap(trap), true);
  assert.equal(triggerTrap(trap), false);
  resetTrap(trap);
  assert.equal(disarmTrap(trap), true);
  assert.equal(triggerTrap(trap), false);
});

test('P08-104..113 JS soundscape contracts', () => {
  assert.equal(AUDIO_BUSES.length, 5);
  assert.equal(Object.keys(INFECTED_VOCAL_PALETTES).length, 10);

  const right = spatializeSource({ x: 0, y: 0, z: 0 }, { x: 0, z: 1 }, { x: 4, y: 0, z: 0 });
  assert.ok(right.pan > 0.9);
  assert.ok(right.attenDb < -10);

  const open = computeOcclusion(0, 0);
  const door = computeOcclusion(0, 1);
  assert.ok(open.attenuationDb - door.attenuationDb >= 6);

  const blended = blendReverbZone(REVERB_ZONES.exterior, REVERB_ZONES.clinicWard, 0.5);
  assert.ok(blended.rt60S > REVERB_ZONES.exterior.rt60S);

  const score = createAdaptiveScore(120, 4);
  score.request('danger');
  assert.equal(score.step(10), false);
  assert.equal(score.step(score.barTicks), true);
  assert.equal(score.current, 'danger');

  assert.ok(effectiveBusDb('ambience', true) < effectiveBusDb('ambience', false) - 5);

  const audio = soundscape();
  assert.equal(audio.isMuted(), false);
  assert.equal(audio.toggle(), true);
  assert.equal(audio.updateExertion(0, 'brisk'), 'breath_brisk');
  assert.equal(audio.updateExertion(5, 'exhausted'), null);
  assert.equal(audio.updateExertion(30, 'exhausted'), 'breath_exhausted');
  assert.equal(audio.updateExertion(31, 'rest'), null);
});
