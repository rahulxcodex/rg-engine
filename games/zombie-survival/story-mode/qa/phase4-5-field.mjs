// Checkpoint fixtures for Phase 4 (M13–M16, S09–S14, R04, B03) and Phase 5 (M17–M20, S15–S18, R05, B04, B09).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as T from 'three';
import { Clinic, MissionHost, initSync } from '../pkg/second_bell.js';
import { landscape } from '../valley.js';
import { populateCampaign } from '../neighborhood.js';
import { clear } from '../encounter.js';
import {
  EXCHANGE_CALL_SIGNS,
  WORKER_TABLES,
  availablePhaseJobs,
  createPumpState,
  createRiggerState,
  createUsherState,
  createWhiteDogState,
  extractorFanWindow,
  firePumpPulse,
  mirrorAligned,
  phaseTarget,
  pressRollerNoise,
  stepRigger,
  stepUsher,
  stepWhiteDog,
} from '../phase4-5-field.js';

const read = (name) => readFileSync(new URL('../' + name, import.meta.url));
initSync({ module: read('pkg/second_bell_bg.wasm') });

const p4Stops = JSON.parse(read('phase4-stops.json'));
const p4Jobs = JSON.parse(read('phase4-jobs.json'));
const p5Stops = JSON.parse(read('phase5-stops.json'));
const p5Jobs = JSON.parse(read('phase5-jobs.json'));
const layout = JSON.parse(read('pkg/campaign.json'));

let room = Clinic.start_after_phase(3);
const world = landscape(JSON.parse(room.valley_scene()), layout);
populateCampaign(T, new T.Scene(), world);
room.free();

const state = () => JSON.parse(room.travel_state());
function restore(location) {
  const snap = JSON.parse(new TextDecoder().decode(room.save()));
  if (location) snap.valley.travel.player = { x: location.x, z: location.z, yaw: 0 };
  room.free();
  room = Clinic.load(new TextEncoder().encode(JSON.stringify(snap)));
}
function approach(q) {
  const solid = (x, z) => world.blocked(x, z, 0.24);
  for (let i = 0; i < 24; i++) {
    const p = { x: q.x + 1.25 * Math.cos((i * Math.PI) / 12), z: q.z + 1.25 * Math.sin((i * Math.PI) / 12) };
    if (!solid(p.x, p.z) && clear(p, q, solid)) return restore(p);
  }
  assert.fail('Blocked approach ' + q.id + ' at ' + q.x + ',' + q.z);
}

// Verify MissionHost loads every Phase 4 & 5 mission (M13–M20) with sanitized dialogue scripts.
for (const code of ['M13', 'M14', 'M15', 'M16', 'M17', 'M18', 'M19', 'M20']) {
  const host = MissionHost.load_registered(code);
  const view = JSON.parse(host.view());
  assert.equal(view.mission, code);
  if (view.subtitle) {
    assert.ok(!view.subtitle.speaker.includes(','));
    assert.ok(!view.subtitle.text.includes('['));
  }
  host.free();
}

// Verify deterministic JS helpers for Phase 4 & 5 encounters.
assert.deepEqual(EXCHANGE_CALL_SIGNS, ['Mill', 'Exchange', 'Ridge']);
assert.equal(WORKER_TABLES.flat().length, 24);
assert.equal(pressRollerNoise(true), 0);
assert.ok(pressRollerNoise(false) > 30);
assert.ok(extractorFanWindow(10).safeToCross);
assert.ok(extractorFanWindow(200).dustFalling);
const pump = createPumpState();
assert.equal(firePumpPulse(pump).stage, 'channel');
assert.equal(firePumpPulse(pump).stage, 'nest');
assert.equal(firePumpPulse(pump).cleared, true);
assert.ok(mirrorAligned(0.5, 0.55));
assert.ok(!mirrorAligned(0.5, 1.2));

// Boss simulation checks: B03, B09, B04.
const b03 = createUsherState(true);
stepUsher(b03, 'telegraph');
assert.equal(b03.dashWindup, 84);
stepUsher(b03, 'rail_hit');
stepUsher(b03, 'move_mic');
stepUsher(b03, 'move_mic');
stepUsher(b03, 'catch_0');
stepUsher(b03, 'catch_1');
assert.equal(b03.resolution, 'contained');

const b09 = createWhiteDogState(false);
stepWhiteDog(b09, 'whistle');
assert.ok(b09.distantBark);
stepWhiteDog(b09, 'lure_conveyor');
stepWhiteDog(b09, 'close_grille');
assert.equal(b09.resolution, 'contained');

const b04 = createRiggerState(false, 'ChoiceA');
assert.ok(b04.catchAvailable);
stepRigger(b04, 'drop_miss');
stepRigger(b04, 'swap_deck');
stepRigger(b04, 'swap_deck');
assert.ok(b04.chainSweep);
stepRigger(b04, 'pull_brake');
assert.equal(b04.resolution, 'contained');

// Full WASM playthrough of Phase 4 (both branches, R04, B03 fail hints, S09–S14).
for (const alt of [false, true]) {
  room = Clinic.start_after_phase(3);
  assert.equal(state().mission, 13);
  assert.equal(room.phase4_job('S09-0', false), false);

  // Common boss contract hints (attempt 2 tell diagram, attempt 3 slower telegraphs).
  assert.equal(JSON.parse(room.boss_fail_hint('B03')).show_tell_diagram, false);
  assert.equal(JSON.parse(room.boss_fail_hint('B03')).show_tell_diagram, true);
  assert.equal(JSON.parse(room.boss_fail_hint('B03')).offer_slower_telegraphs, true);

  while (state().mission < 17) {
    const before = state();
    const q = phaseTarget(p4Stops, p4Jobs, before.phase4, null);
    const useAlt = alt && !!q.alt;
    const loc = useAlt && q.other ? { ...q, ...q.other } : q;
    approach(loc);
    assert.equal(room.phase4_action('unknown', false, ''), false);
    const res = q.boss === 'B03' ? (alt ? 'evaded' : 'contained') : '';
    assert.ok(room.phase4_action(q.id, useAlt, res), q.id);
    assert.equal(room.phase4_action(q.id, useAlt, res), false);
    const after = state();
    restore();
    assert.deepEqual(state(), after, q.id);
  }
  assert.equal(state().mission, 17);
  assert.equal(state().choices.Names, alt ? 'B' : 'A');
  assert.ok(state().fragments.includes(4), 'R04 collected');

  for (const job of p4Jobs) {
    for (const task of job.tasks) {
      approach(task);
      if (task.offer) assert.ok(room.phase4_job(task.id, true));
      assert.ok(room.phase4_job(task.id, alt && !!task.end), task.id);
      assert.equal(room.phase4_job(task.id, false), false);
      restore();
    }
  }
  assert.equal(availablePhaseJobs(p4Jobs, state(), 'phase4').length, 0);
  if (!alt) {
    assert.ok(state().certificates.includes('Line'));
    assert.ok(state().certificates.includes('Witness'));
  }
  room.free();
}

// Full WASM playthrough of Phase 5 (both branches, R05, B09, B04 fail hints, S15–S18).
for (const alt of [false, true]) {
  room = Clinic.start_after_phase(4);
  assert.equal(state().mission, 17);
  assert.equal(room.phase5_job('S15-0', false, ''), false);

  assert.equal(JSON.parse(room.boss_fail_hint('B04')).show_tell_diagram, false);
  assert.equal(JSON.parse(room.boss_fail_hint('B04')).show_tell_diagram, true);
  assert.equal(JSON.parse(room.boss_fail_hint('B04')).offer_slower_telegraphs, true);

  while (state().mission < 21) {
    const before = state();
    const q = phaseTarget(p5Stops, p5Jobs, before.phase5, null, {});
    const useAlt = alt && !!q.alt;
    const loc = useAlt && q.other ? { ...q, ...q.other } : q;
    approach(loc);
    const res = q.boss === 'B04' ? (alt ? 'defeated' : 'contained') : '';
    assert.ok(room.phase5_action(q.id, useAlt, res), q.id);
    assert.equal(room.phase5_action(q.id, useAlt, res), false);
    const after = state();
    restore();
    assert.deepEqual(state(), after, q.id);
  }
  assert.equal(state().mission, 21);
  assert.ok(state().fragments.includes(5), 'R05 collected');
  assert.equal(state().phase5.dinner_count, 24);
  assert.equal(state().phase5.radio_with_kim, false);

  for (const job of p5Jobs) {
    for (const task of job.tasks) {
      approach(task);
      if (task.offer) assert.ok(room.phase5_job(task.id, true, ''));
      const res = task.boss === 'B09' ? (alt ? 'evaded' : 'contained') : '';
      assert.ok(room.phase5_job(task.id, alt && !!task.end, res), task.id);
      restore();
    }
  }
  assert.equal(availablePhaseJobs(p5Jobs, state(), 'phase5').length, 0);
  if (!alt) assert.ok(state().certificates.includes('Brake'));
  room.free();
}

console.log('Phase 4 & 5 field host passed both routes, R04/R05, B03/B04/B09 contracts, and S09–S18 outcomes');
