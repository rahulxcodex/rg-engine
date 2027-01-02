import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dialogueEvents } from './dialogue-events.mjs';
import { choirDialogue, closingDialogue, departureCode, errandDialogue, fieldDialogue } from '../field-dialogue.js';
import { advancePeople, enqueue, restorePeople } from '../people-p06.js';
import { approvedTake, spokenLines } from '../voice-p06.js';
import { soundscape } from '../soundscape.js';
import { voices } from '../recordings.js';

const json = path => JSON.parse(readFileSync(new URL('../' + path + '.json', import.meta.url)));
const stops = [4,5,6,7,8,9,10].flatMap(n => json('phase' + n + '-stops'));
const jobs = ['phase1-jobs','data/phase2/jobs','data/phase3/jobs', ...[4,5,6,7].map(n => 'phase' + n + '-jobs')].flatMap(json);
const ids = fight => (fight.cues ?? []).map(c => approvedTake(c)?.id);
const hook = stops.find(q => q.id === 'hook_and_two_taps');

test('every conditional turn resolves to its saved speaker, words and take', () => {
  const cues = dialogueEvents(jobs, stops);
  for (const cue of cues) {
    assert.ok(cue.takeId, cue.text);
    assert.equal(approvedTake(cue).id, cue.takeId);
    assert.equal(approvedTake(cue).speaker, cue.speaker);
  }
  const seen = new Set(cues.map(c => c.takeId));
  assert.equal(voices.filter(([id]) => !seen.has(id) && /^vo_(follower_|contact_saye_|property_|common_lev_144_)/.test(id)).length, 0);
  for (const [id] of voices) {
    if (/^vo_(m40c_|m40d_|m40_late_|m38_|m30_entry_|m33_|m39c_.*1861|m32c_.*1659|follower_|contact_saye_|property_|common_lev_144_)/.test(id))
      assert.ok(seen.has(id), id);
  }
  assert.equal(cues.filter(c => c.takeId === 'vo_m40_late_bo_193').length, 1);
});

test('scripted alternates keep the speaker and turn order with zero unmatched spoken labels', () => {
  for (const q of stops) for (const text of [q.line, q.altLine].filter(Boolean)) {
    for (const c of spokenLines(text)) {
      if (q.id === 'service_galleries' || q.id === 'hook_and_two_taps') continue;
      assert.ok(c.take, q.id + ' ' + c.text);
    }
  }
  const speakers = id => spokenLines(stops.find(q => q.id === id).line).map(c => c.take.speaker);
  assert.deepEqual(speakers('deliver_coupling'), ['Min','Lev','Min']);
  assert.deepEqual(speakers('lead_in_tape'), ['Lev','Lev','Sal','Ana']);
  assert.deepEqual(speakers('pa_off_lanterns'), ['Lev','Volunteer','Inez']);
});

test('all decision vectors keep one witness, authority, steward, confession and memorial', () => {
  for (let mask = 0; mask < 256; mask++) {
    const choices = Object.fromEntries(['Power','Names','Voice','Crew','Tag','Chair','Steward','Scout']
      .map((key, i) => [key, mask & (1 << i) ? 'B' : 'A']));
    const state = { choices, side: { 8: mask & 1 ? { LateTurnIn: 'A' } : 'ChoiceB' } };
    const run = (value, ...actions) => {
      const fight = {};
      const task = { id: 'personal_errand', branch: departureCode(value) };
      for (const action of actions) errandDialogue(fight, state, task, action);
      return ids(fight);
    };
    const list = run('TheList', 'winter_order');
    assert.equal(list.at(-1), choices.Chair === 'A' ? 'vo_m40c_list_saye_1915_3' : 'vo_m40c_list_pavel_1915_4');
    const swap = run('TheSwap', 'steward', 'names_25_48_ordered', 'schoolroom_confession_dependent');
    assert.equal(swap[1], choices.Steward === 'A' ? 'vo_m40c_swap_nara_1921_1' : 'vo_m40c_swap_inez_1921_2');
    assert.deepEqual(swap.slice(2,4), ['vo_m40c_swap_ana_97','vo_m40c_swap_ana_98']);
    assert.equal(swap.at(-1), choices.Voice === 'A' ? 'vo_m40c_swap_lev_1922_2' : 'vo_m40c_swap_learner_1922_3');
    const cable = run('SecondBell', 'witness_selected', 'dock_load_1');
    assert.equal(cable[3], mask & 1 ? 'vo_m40c_cable_yara_1926_3' : 'vo_m40c_cable_pavel_1926');
    assert.ok(!cable.some(id => /192[89]|1930/.test(id)));
    const fight = {}, task = { id: hook.id, segment: 'memorial' };
    closingDialogue(fight, state, task, hook.line);
    closingDialogue(fight, state, structuredClone(task), hook.line);
    assert.deepEqual(ids(fight), choices.Voice === 'A' ? ['vo_m22d_lev_1268_2'] :
      ['vo_m22c_supervisor_1260','vo_m40d_ana_1938_1']);
    task.segment = 'ledger';
    closingDialogue(fight, state, task, hook.line);
    assert.equal(ids(fight).at(-1), choices.Chair === 'A' ? 'vo_m40d_saye_1939_1' : 'vo_m40d_saye_1939_3');
  }
});

test('blank cylinder suppresses the objection and repeated spent rows speak once', () => {
  const fight = {}, state = { choices: { Chair: 'A' }, side: {24:'ChoiceB'} };
  choirDialogue(fight, state, {});
  assert.deepEqual(ids(fight), []);
  const row = { dialogue: 'Rafi: That work went elsewhere. We’ll prepare the ridge.' };
  fieldDialogue(fight, state, { id:'certificate_board_review' }, false, null, { rows:[row,row,row] });
  assert.deepEqual(ids(fight), ['vo_m37d_rafi_1806_7']);
});

test('trace retains exact take, branch and cursor across interruption, mute and restore', t => {
  const old = globalThis.Audio;
  t.after(() => { globalThis.Audio = old; });
  globalThis.Audio = class {
    paused = true;
    currentTime = 0;
    async play() { this.paused = false; }
    pause() { this.paused = true; }
  };
  const fight = {}, audio = soundscape();
  enqueue(fight, 'lead_in_tape', stops.find(q => q.id === 'lead_in_tape').line, 'A');
  for (let i=0; i<80; i++) {
    advancePeople(fight, [], () => true);
    audio.voice(fight.cues[0]);
  }
  audio.voice(null, 'danger');
  const saved = restorePeople(JSON.parse(JSON.stringify(fight)));
  audio.voice(saved.cues[0]);
  audio.toggle();
  const trace = audio.getAudioTrace().filter(e => e.event === 'voice');
  assert.deepEqual(trace.map(e => e.stopReason), ['playing','danger','playing','muted']);
  assert.equal(trace[1].cursor, 80);
  assert.ok(trace.every(e => e.take === 'vo_m21d_lev_1214' && e.branch === 'A' && e.speaker === 'Lev'));
});

test('saved IDs cannot select another speaker or bypass the M22 choice', () => {
  const q = stops.find(q => q.id === 'voice_choice');
  const privateLine = spokenLines(q.altLine)[2];
  const publicLine = spokenLines(q.line)[2];
  assert.equal(approvedTake({ text: privateLine.text, takeId: publicLine.take.id }), undefined);
  assert.equal(approvedTake({ text: privateLine.text }).id, privateLine.take.id);
  assert.equal(approvedTake({ text: privateLine.text.replace('Lev', 'Ana') }), undefined);
});

test('all 19 companions, Saye contact, property restitution, and silent HUD banners behave cleanly', async () => {
  const { contactDialogue, propertyDialogue } = await import('../field-dialogue.js');
  const { enqueueHud, follow, followers, issue, orders } = await import('../people-p06.js');
  assert.equal(followers.length, 19);
  for (const name of followers) {
    const f = { companion: name, walkers: [] };
    for (const order of orders) issue(f, order, 6, name);
    f.order = 'Come';
    f.stuck = 60;
    f.injured = true;
    follow(f, 6, { x: 0, z: 0 }, null, { move() {} }, () => false, name);
    f.injured = false;
    follow(f, 6, { x: 0, z: 0 }, null, { move() {} }, () => false, name);
    const own = f.cues.filter(c => c.speaker === name).map(c => c.takeId);
    assert.equal(new Set(own).size, 7, name);
    assert.ok(own.every(id => id.startsWith('vo_follower_' + name.toLowerCase() + '_')));
  }
  const cf = {};
  contactDialogue(cf, 'Saye', 'saye_offer', 'defer');
  contactDialogue(cf, 'Saye', 'saye_offer', 'return');
  assert.deepEqual(ids(cf), ['vo_common_lev_142_0', 'vo_contact_saye_1421', 'vo_contact_saye_1423']);
  const pf = {}, st = {};
  propertyDialogue(pf, st, 'take');
  assert.equal(st.property.owed, 1);
  assert.equal(st.property.witnessBlocked, false);
  propertyDialogue(pf, st, 'account', { repaid: false });
  assert.equal(st.property.outside, true);
  propertyDialogue(pf, st, 'return');
  assert.equal(st.property.owed, 0);
  assert.equal(st.property.outside, false);
  assert.deepEqual(ids(pf), [
    'vo_property_resident_144_0', 'vo_common_lev_144_2', 'vo_property_resident_144_4',
    'vo_common_lev_144_1', 'vo_property_resident_144_3',
  ]);
  const hf = {}, audio = soundscape();
  enqueueHud(hf, 'slide', 'Intake 09 · Transfer tomorrow · Cancelled yesterday');
  audio.voice(hf.cues[0]);
  assert.equal(audio.getAudioTrace().at(-1).stopReason, 'silent_hud');
});
