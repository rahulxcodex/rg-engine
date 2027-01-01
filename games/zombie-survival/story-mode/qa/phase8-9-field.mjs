// Checkpoint fixtures & live collision checks for Phase 8 (M29–M32, R08, B07, TAG, CHAIR)
// and Phase 9 (M33–M36, R09, STEWARD, SCOUT).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as T from 'three';
import { Clinic, MissionHost, initSync } from '../pkg/second_bell.js';
import { landscape } from '../valley.js';
import { populateCampaign } from '../neighborhood.js';
import { clear } from '../encounter.js';
import {
  SEAT_RESOLUTION_SUMMARY,
  TOTAL_RESIDENTS,
  arriveGroup,
  bowlHornStatus,
  createCoupledState,
  createGroupTransferState,
  phase89Target,
  resolveSeatConflict,
  stepCoupled,
} from '../phase8-9-field.js';

const read = (name) => readFileSync(new URL('../' + name, import.meta.url));
initSync({ module: read('pkg/second_bell_bg.wasm') });

const p8Stops = JSON.parse(read('phase8-stops.json'));
const p9Stops = JSON.parse(read('phase9-stops.json'));
const layout = JSON.parse(read('data/karst_valley_layout.json'));

let room = Clinic.start_after_phase(7);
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

// 1. Verify MissionHost loads M29–M36 with sanitized dialogue cues.
for (const code of ['M29', 'M30', 'M31', 'M32', 'M33', 'M34', 'M35', 'M36']) {
  const host = MissionHost.load_registered(code);
  const view = JSON.parse(host.view());
  assert.equal(view.mission, code);
  if (view.subtitle) {
    assert.ok(!view.subtitle.speaker.includes(','));
    assert.ok(!view.subtitle.text.includes('['));
  }
  host.free();
}

// 2. Verify deterministic Phase 8 & 9 JS gameplay helpers.
assert.equal(resolveSeatConflict('A', 'A').summary, SEAT_RESOLUTION_SUMMARY);
assert.equal(resolveSeatConflict('B', 'B').entryGate, 'pavel_aligns_impressions');

const b07Hand = createCoupledState(false, 'A', 'ChoiceA', 'ChoiceA');
assert.equal(b07Hand.locksRequired, 2);
assert.equal(b07Hand.extraRunnersDrawn, 0);
stepCoupled(b07Hand, 'telegraph');
assert.equal(b07Hand.cableWindup, 72);
stepCoupled(b07Hand, 'push_edge');
assert.equal(b07Hand.onHandrail, true);
stepCoupled(b07Hand, 'climb_handrail');
assert.equal(b07Hand.onHandrail, false);
stepCoupled(b07Hand, 'slack');
stepCoupled(b07Hand, 'set_lock');
stepCoupled(b07Hand, 'set_lock');
stepCoupled(b07Hand, 'freight_hook');
assert.equal(b07Hand.resolution, 'contained');

const b07Pow = createCoupledState(true, 'B', 'ChoiceB', 'ChoiceB');
assert.equal(b07Pow.locksRequired, 1);
assert.equal(b07Pow.extraRunnersDrawn, 2);
assert.equal(b07Pow.oneCarSealed, true);
stepCoupled(b07Pow, 'telegraph');
assert.equal(b07Pow.cableWindup, 101);
stepCoupled(b07Pow, 'hit_shackle_0');
stepCoupled(b07Pow, 'hit_shackle_0');
stepCoupled(b07Pow, 'hit_shackle_1');
stepCoupled(b07Pow, 'hit_shackle_1');
assert.equal(b07Pow.resolution, 'defeated');

assert.equal(bowlHornStatus([0, 45, 90]).m39DiversionEarned, true);
assert.equal(bowlHornStatus([0, 20, 90]).corridorCleared, false);

const tr = createGroupTransferState('B', 'ChoiceB');
arriveGroup(tr, 1);
arriveGroup(tr, 2, true);
arriveGroup(tr, 3);
assert.equal(tr.totalArrived, TOTAL_RESIDENTS);
assert.equal(tr.tokenPunched, true);
assert.equal(tr.groups[1].route, 'service_landing');

// 3. Full WASM playthrough of Phase 8 (primary & alt routes, R08, B07 fail hints, TAG, CHAIR).
for (const alt of [false, true]) {
  room = Clinic.start_after_phase(7);
  assert.equal(state().mission, 29);

  assert.equal(JSON.parse(room.boss_fail_hint('B07')).show_tell_diagram, false);
  assert.equal(JSON.parse(room.boss_fail_hint('B07')).show_tell_diagram, true);
  assert.equal(JSON.parse(room.boss_fail_hint('B07')).offer_slower_telegraphs, true);

  for (const stop of p8Stops) {
    const useAlt = alt && !!stop.alt;
    const target = useAlt && stop.other ? { ...stop, ...stop.other } : stop;
    approach(target);
    assert.equal(phase89Target(p8Stops, state().phase8, 'phase8').id, stop.id);
    assert.equal(room.phase8_action(stop.id, useAlt, useAlt ? 'defeated' : 'contained'), true, 'Failed ' + stop.id);
  }
  const s8 = state();
  assert.equal(s8.mission, 33);
  assert.equal(s8.choices.Tag, alt ? 'B' : 'A');
  assert.equal(s8.choices.Chair, alt ? 'B' : 'A');
  assert.ok(s8.fragments.includes(8));
  assert.equal(s8.phase8.seat_resolution, SEAT_RESOLUTION_SUMMARY);
  assert.equal(s8.phase8.final_timetable_unlocked, true);
  assert.equal(s8.phase8.washout_coach_seen, true);
  room.free();
}

// 4. Full WASM playthrough of Phase 9 (primary & alt routes, R09, STEWARD, SCOUT, 3x8 routes).
for (const alt of [false, true]) {
  room = Clinic.start_after_phase(8);
  assert.equal(state().mission, 33);

  for (const stop of p9Stops) {
    const useAlt = alt && !!stop.alt;
    const target = useAlt && stop.other ? { ...stop, ...stop.other } : stop;
    approach(target);
    assert.equal(phase89Target(p9Stops, state().phase9, 'phase9').id, stop.id);
    assert.equal(room.phase9_action(stop.id, useAlt), true, 'Failed ' + stop.id);
  }
  const s9 = state();
  assert.equal(s9.mission, 37);
  assert.equal(s9.choices.Steward, alt ? 'B' : 'A');
  assert.equal(s9.choices.Scout, alt ? 'B' : 'A');
  assert.ok(s9.fragments.includes(9));
  assert.equal(s9.phase9.hooded_lamp_granted, true);
  assert.equal(s9.phase9.ridge_store_granted, true);
  assert.equal(s9.phase9.m39_diversion_earned, true);
  assert.equal(s9.phase9.r09_return_path_intact, true);
  assert.equal(s9.phase9.token_punched, true);
  assert.equal(s9.phase9.residents_counted, 24);
  room.free();
}

console.log('PASS: Phase 8 (M29-M32, R08, B07, TAG, CHAIR) & Phase 9 (M33-M36, R09, STEWARD, SCOUT) live field QA');
