// Checkpoint fixtures & live collision checks for Phase 6 (M21–M24, S19–S22, R06, B05)
// and Phase 7 (M25–M28, S23–S24, R07, B06).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as T from 'three';
import { Clinic, MissionHost, initSync } from '../pkg/second_bell.js';
import { landscape } from '../valley.js';
import { populateCampaign } from '../neighborhood.js';
import { clear } from '../encounter.js';
import {
  PRE_CUT_DIRECTIVE,
  availablePhase67Jobs,
  counterweightCycle,
  createApronState,
  createBathersState,
  floodWalkwayStatus,
  phase67Target,
  spliceTapeOrder,
  stepApron,
  stepBathers,
  warehouseRowLight,
} from '../phase6-7-field.js';

const read = (name) => readFileSync(new URL('../' + name, import.meta.url));
initSync({ module: read('pkg/second_bell_bg.wasm') });

const p6Stops = JSON.parse(read('phase6-stops.json'));
const p6Jobs = JSON.parse(read('phase6-jobs.json'));
const p7Stops = JSON.parse(read('phase7-stops.json'));
const p7Jobs = JSON.parse(read('phase7-jobs.json'));
const layout = JSON.parse(read('data/karst_valley_layout.json'));

let room = Clinic.start_after_phase(5);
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

// 1. Verify MissionHost loads M21–M28 with sanitized dialogue cues.
for (const code of ['M21', 'M22', 'M23', 'M24', 'M25', 'M26', 'M27', 'M28']) {
  const host = MissionHost.load_registered(code);
  const view = JSON.parse(host.view());
  assert.equal(view.mission, code);
  if (view.subtitle) {
    assert.ok(!view.subtitle.speaker.includes(','));
    assert.ok(!view.subtitle.text.includes('['));
  }
  host.free();
}

// 2. Verify deterministic Phase 6 & 7 JS gameplay helpers.
assert.equal(spliceTapeOrder(['date-1', 'date-2', 'date-3']).directive, PRE_CUT_DIRECTIVE);
assert.equal(spliceTapeOrder(['date-1', 'date-2', 'date-3']).missingSeconds, 6);
assert.equal(spliceTapeOrder(['date-3', 'date-1', 'date-2']).matched, false);
assert.equal(floodWalkwayStatus(2.2).dumbwaiterRequired, true);
assert.equal(floodWalkwayStatus(3.1).stormStage, 'SpillWarning');
assert.equal(counterweightCycle(30).safeToCross, false);
assert.equal(counterweightCycle(180).contraryFlagRising, true);
assert.equal(warehouseRowLight(1, 2, true).shadowExposed, true);
assert.equal(warehouseRowLight(1, 2, true).bellAlertRadiusM, 0);
assert.equal(warehouseRowLight(2, 2, false).bellAlertRadiusM, 45);

const b05 = createBathersState(true);
stepBathers(b05, 'telegraph');
assert.equal(b05.rushWindup, 126);
stepBathers(b05, 'valve_0');
stepBathers(b05, 'valve_1');
stepBathers(b05, 'drop_dividers');
assert.equal(b05.resolution, 'contained');

const b06 = createApronState(true, 'ChoiceA');
assert.ok(b06.craneCoverAvailable);
stepApron(b06, 'telegraph');
assert.equal(b06.sweepWindup, 143);
stepApron(b06, 'cool_bay_0');
stepApron(b06, 'cool_bay_1');
stepApron(b06, 'close_outer_gate');
assert.equal(b06.resolution, 'contained');

// 3. Full WASM playthrough of Phase 6 (both primary & alt routes, R06, B05 fail hints, S19–S22).
for (const alt of [false, true]) {
  room = Clinic.start_after_phase(5);
  assert.equal(state().mission, 21);
  assert.equal(room.phase6_job('S19-0', false), false);

  assert.equal(JSON.parse(room.boss_fail_hint('B05')).show_tell_diagram, false);
  assert.equal(JSON.parse(room.boss_fail_hint('B05')).show_tell_diagram, true);
  assert.equal(JSON.parse(room.boss_fail_hint('B05')).offer_slower_telegraphs, true);

  for (const stop of p6Stops) {
    const useAlt = alt && !!stop.alt;
    const target = useAlt && stop.other ? { ...stop, ...stop.other } : stop;
    approach(target);
    assert.equal(phase67Target(p6Stops, p6Jobs, state().phase6, null, 'phase6').id, stop.id);
    assert.equal(room.phase6_action(stop.id, useAlt, useAlt ? 'defeated' : 'contained'), true, 'Failed ' + stop.id);
  }
  const s6 = state();
  assert.equal(s6.mission, 25);
  assert.equal(s6.choices.Voice, alt ? 'B' : 'A');
  assert.equal(s6.storm, 'SpillWarning');
  assert.ok(s6.fragments.includes(6));
  assert.equal(s6.phase6.route_instruction, PRE_CUT_DIRECTIVE);
  assert.equal(availablePhase67Jobs(p6Jobs, s6, 'phase6').length, 4);

  for (const job of p6Jobs) {
    for (const [ti, task] of job.tasks.entries()) {
      approach(task);
      if (ti === 0) {
        assert.equal(room.phase6_job(task.id, true), true);
        assert.equal(state().side[job.sideId], 'Deferred');
      }
      assert.equal(room.phase6_job(task.id, alt && !!task.end), true, 'Failed ' + task.id);
    }
    const expectedOutcome = s6.mission > job.targetMission
      ? { LateTurnIn: alt ? 'B' : 'A' }
      : (alt ? 'ChoiceB' : 'ChoiceA');
    assert.deepEqual(state().side[job.sideId], expectedOutcome);
  }
  room.free();
}

// 4. Full WASM playthrough of Phase 7 (both primary & alt routes, R07, B06 fail hints, S23–S24).
for (const alt of [false, true]) {
  room = Clinic.start_after_phase(6);
  assert.equal(state().mission, 25);
  assert.equal(room.phase7_job('S23-0', false), false);

  assert.equal(JSON.parse(room.boss_fail_hint('B06')).show_tell_diagram, false);
  assert.equal(JSON.parse(room.boss_fail_hint('B06')).show_tell_diagram, true);
  assert.equal(JSON.parse(room.boss_fail_hint('B06')).offer_slower_telegraphs, true);

  for (const stop of p7Stops) {
    const useAlt = alt && !!stop.alt;
    const target = useAlt && stop.other ? { ...stop, ...stop.other } : stop;
    approach(target);
    assert.equal(phase67Target(p7Stops, p7Jobs, state().phase7, null, 'phase7').id, stop.id);
    assert.equal(room.phase7_action(stop.id, useAlt, useAlt ? 'defeated' : 'contained'), true, 'Failed ' + stop.id);
  }
  const s7 = state();
  assert.equal(s7.mission, 29);
  assert.equal(s7.choices.Crew, alt ? 'B' : 'A');
  assert.ok(s7.fragments.includes(7));
  assert.equal(s7.phase7.coil_carbine_unlocked, true);
  assert.equal(s7.phase7.saye_phone_revealed, true);
  assert.equal(availablePhase67Jobs(p7Jobs, s7, 'phase7').length, 2);

  for (const job of p7Jobs) {
    for (const [ti, task] of job.tasks.entries()) {
      approach(task);
      if (ti === 0) {
        assert.equal(room.phase7_job(task.id, true), true);
        assert.equal(state().side[job.sideId], 'Deferred');
      }
      assert.equal(room.phase7_job(task.id, alt && !!task.end), true, 'Failed ' + task.id);
    }
    assert.equal(state().side[job.sideId], alt ? 'ChoiceB' : 'ChoiceA');
  }
  room.free();
}

console.log('PASS: Phase 6 (M21-M24, S19-S22, R06, B05) & Phase 7 (M25-M28, S23-S24, R07, B06) live field QA');
