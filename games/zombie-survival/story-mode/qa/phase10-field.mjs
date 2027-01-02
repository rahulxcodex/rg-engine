// Checkpoint fixtures & live collision checks for Phase 10 (M37–M40, B08 The Choir,
// certificate board, protected M38 return save, all 3 departures, and shared 60 s ending).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as T from 'three';
import { Clinic, MissionHost, initSync } from '../pkg/second_bell.js';
import { landscape } from '../valley.js';
import { populateCampaign } from '../neighborhood.js';
import { createTaskState, taskActions, performTaskAction } from '../p0-field-engine.js';
import { departureCode, errandDialogue } from '../field-dialogue.js';
import { clear } from '../encounter.js';
import {
  RELAY_OPERATORS,
  TOTAL_MANIFEST_PEOPLE,
  buildDepartureManifest,
  buildSharedEndingTimeline,
  createCableLoadState,
  createChoirState,
  evaluateCertificateBoard,
  phase10Target,
  stepCableLoad,
  stepChoir,
} from '../phase10-field.js';

const read = (name) => readFileSync(new URL('../' + name, import.meta.url));
initSync({ module: read('pkg/second_bell_bg.wasm') });

const p10Stops = JSON.parse(read('phase10-stops.json'));
const layout = JSON.parse(read('data/karst_valley_layout.json'));

let room = Clinic.start_after_phase(9);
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

// 1. Verify MissionHost loads M37–M40 with sanitized dialogue cues.
for (const code of ['M37', 'M38', 'M39', 'M40']) {
  const host = MissionHost.load_registered(code);
  const view = JSON.parse(host.view());
  assert.equal(view.mission, code);
  if (view.subtitle) {
    assert.ok(!view.subtitle.speaker.includes(','));
    assert.ok(!view.subtitle.text.includes('['));
  }
  host.free();
}

// 2. Verify deterministic Phase 10 JS helpers (certs, manifests, B08, cable loads, 60s ending).
const lockedBoard = evaluateCertificateBoard(['LINE'], { S05: 'ChoiceB', S16: 'Skipped' });
assert.equal(lockedBoard.secondBellUnlocked, false);
assert.ok(lockedBoard.rows.find((r) => r.certificate === 'BRAKE').bothSpent);
assert.equal(evaluateCertificateBoard(['LINE', 'BRAKE', 'WITNESS']).secondBellUnlocked, true);

for (const branch of ['THE_LIST', 'THE_SWAP', 'SECOND_BELL']) {
  const m = buildDepartureManifest(branch);
  assert.equal(m.totalUniquePeople, TOTAL_MANIFEST_PEOPLE);
  assert.equal(m.excludedRelayOperators, RELAY_OPERATORS);
  assert.equal(m.excludedLev, true);
  assert.equal(m.clinicPowerOff, branch === 'SECOND_BELL');
}

const b08 = createChoirState({ m35Diversion: true, s23Outcome: 'ChoiceA', s24Outcome: 'ChoiceB' });
assert.equal(b08.reversalWarnTicks, 120);
assert.equal(b08.diversionActive, true);
assert.equal(b08.s24Mode, 'blank_air');
stepChoir(b08, 'needle_fall');
stepChoir(b08, 'cut_live_horn');
stepChoir(b08, 'send_group_of_4');
stepChoir(b08, 'missed_timing');
assert.equal(b08.groupsAcross, 1, 'missed timing must never reset prior gates');
stepChoir(b08, 'needle_fall');
stepChoir(b08, 'cut_live_horn');
stepChoir(b08, 'send_group_of_4');
stepChoir(b08, 'send_group_of_4');
stepChoir(b08, 'pass_shutter');
stepChoir(b08, 'pass_shutter');
stepChoir(b08, 'pull_stop_lever_contain');
assert.equal(b08.resolution, 'contained');

const b08High = createChoirState({ slower: true });
assert.equal(b08High.reversalWarnTicks, 168);
stepChoir(b08High, 'enter_high_walkway');
stepChoir(b08High, 'needle_fall');
stepChoir(b08High, 'cut_live_horn');
stepChoir(b08High, 'pull_stop_lever_defeat');
assert.equal(b08High.resolution, 'defeated');

const cable = createCableLoadState();
stepCableLoad(cable, 1);
assert.equal(cable.clinicPowerOff, true);
stepCableLoad(cable, 2);
stepCableLoad(cable, 3);
assert.equal(cable.allDocked, true);
assert.equal(cable.loads[2].bellRung, true);

const ending = buildSharedEndingTimeline({ voiceBranch: 'B', chairBranch: 'B', waitForInez: true });
assert.equal(ending.durationSeconds, 60);
assert.equal(ending.sliverQuiet, true);
assert.equal(ending.autoGesturesDisabled, true);
assert.equal(ending.humanTwoTapVerified, true);
assert.equal(ending.segments.at(-1).promptsVisible, false);

// 3. Walk the entire live M37–M40 field route in WASM + Karst Valley collisions.
room = Clinic.start_after_phase(9);
const initBoard = JSON.parse(room.phase10_certificate_board());
assert.equal(initBoard.second_bell_unlocked, false, 'default fixture lacks certs so Second Bell is locked');
let threw = false;
try {
  room.phase10_select_departure('SECOND_BELL');
} catch {
  threw = true;
}
assert.ok(threw, 'Second Bell must reject selection when certs are missing');

const initMuster = JSON.parse(room.phase10_muster_plan());
assert.equal(initMuster.prompt, 'Keep this return point and go?');
assert.deepEqual(initMuster.available_departures, ['THE_LIST', 'THE_SWAP']);

for (const stop of p10Stops) {
  const cur = phase10Target(p10Stops, state().phase10);
  assert.equal(cur?.id, stop.id);
  approach(stop);
  if (stop.id === 'muster_plan_commit') {
    // Test "Keep searching" leaves valley open first.
    assert.equal(room.phase10_action(stop.id, true, ''), true);
    assert.equal(state().phase10.keep_searching_active, true);
    assert.equal(state().protected_m38_return_saved, false);
    assert.equal(state().departure_committed, false);
  }
  if (stop.id === 'choir_boss') {
    const h1 = JSON.parse(room.boss_fail_hint('B08'));
    assert.equal(h1.show_tell_diagram, false);
    const h2 = JSON.parse(room.boss_fail_hint('B08'));
    assert.equal(h2.show_tell_diagram, true);
    assert.ok(h2.diagram.includes('vibrating cone'));
    const h3 = JSON.parse(room.boss_fail_hint('B08'));
    assert.equal(h3.offer_slower_telegraphs, true);
  }
  if (stop.id === 'stamp_departure_board') {
    assert.equal(room.phase10_select_departure('THE_SWAP'), true);
    assert.equal(room.phase10_cancel_departure(), true);
    assert.equal(room.phase10_select_departure('THE_LIST'), true);
  }
  if (stop.id === 'personal_errand') {
    const resume = () => createTaskState(stop.id, {
      departureBranch: departureCode(state().phase10.committed_departure),
      completedSteps: state().phase10.errand_steps_completed,
    });
    const fight = {};
    let task = resume();
    assert.equal(task.branch, 'THE_LIST');
    for (let index = 0; index < 6; index++) {
      const action = taskActions(task)[0];
      assert.ok(performTaskAction(task, action.id).ok);
      room.phase10_errand_step(action.step);
      errandDialogue(fight, state(), task, action.id);
      restore();
      task = resume();
      assert.equal(task.errandStep, index + 1);
    }
    assert.ok(task.ready);
    assert.equal(fight.cues.filter(c => c.takeId === 'vo_m40c_ana_1890').length, 1);
    assert.ok(fight.cues.every(c => !/swap|cable|1914/.test(c.takeId)));
  }
  const ok = room.phase10_action(stop.id, false, stop.id === 'choir_boss' ? 'contained' : '');
  assert.equal(ok, true, 'Failed Phase 10 action ' + stop.id);
}

const finalState = state();
assert.equal(finalState.mission, null);
assert.equal(finalState.protected_m38_return_saved, true);
assert.equal(finalState.phase10.quiet_valley_committed, true);
assert.equal(finalState.phase10.personal_errand_done, true);

const retBytes = room.phase10_protected_return();
assert.ok(retBytes && retBytes.length > 100, 'Protected M38 return save must be preserved separately');
const album = JSON.parse(room.phase10_ending_album());
assert.equal(album.branch, 'TheList');
assert.equal(album.manifest.total_unique_people, 72);
assert.equal(album.sliver_quiet, true);
assert.equal(album.human_two_tap_verified, true);
assert.equal(album.two_tap_choice, 'tap_twice');

// Restoring the protected M38 return bytes must return cleanly to M38D before committing M39!
const retRoom = Clinic.load(retBytes);
const retState = JSON.parse(retRoom.travel_state());
assert.equal(retState.departure_committed, false);
assert.equal(retState.mission, 38);
assert.equal(retState.phase10.ending_album, null);
retRoom.free();
room.free();

console.log('PHASE 10 FIELD QA PASS: M37-M40, B08, certificate board, protected M38 return, 72-person manifest, 60s ending & Karst Valley collisions');
