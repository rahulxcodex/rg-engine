import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { dispatchVoice } from '../dispatch.js';
import { approvedTake, spokenLines, voicePlayer } from '../voice-p06.js';
import { enqueue, advancePeople } from '../people-p06.js';
import { soundUrl } from '../soundscape.js';
import { certificateSummary, jobOptions, scriptLines, districtBed } from '../campaign-prompts.js';

const read = path => readFileSync(new URL('../' + path, import.meta.url));
const json = path => JSON.parse(read(path + '.json'));

test('all staged takes have their manifest hashes and a desktop-safe filename', () => {
  const root = 'assets/audio/second-bell/';
  const rows = read(root + 'manifest.tsv').toString().trim().split(/\r?\n/).slice(1);
  assert.equal(rows.length, 1461);
  for (const row of rows) {
    const [id, ...fields] = row.split('\t');
    assert.match(id, /^[a-z0-9_]+$/);
    const bytes = read(root + 'staging/' + id + '.ogg');
    assert.equal(createHash('sha256').update(bytes).digest('hex'), fields.at(-1), id);
  }
});

test('dispatch plays six voices in order, then leaves the transition silent', () => {
  const takes = [0,6,12,26,45,59].map(t => approvedTake(dispatchVoice(t * 60)));
  assert.equal(new Set(takes.map(t => t.id)).size, 6);
  assert.ok(takes[0].tracks.CAST_Inez_Tal.length > 0);
  assert.equal(takes[0].tracks.CAST_Deni_Vale, undefined);
  assert.equal(dispatchVoice(65 * 60), null);
  assert.equal(approvedTake({ text: 'Ana · Dispatch. I’m here.' }), undefined);
});

test('M22 restores the tape and keeps public and private takes mutually exclusive', () => {
  const stops = json('phase6-stops');
  const splice = stops.find(q => q.id === 'splice_phrase');
  const choice = stops.find(q => q.id === 'voice_choice');
  for (const key of ['line', 'altLine']) {
    const queue = { hurt: 1 };
    enqueue(queue, 'splice', splice[key]);
    enqueue(queue, 'voice', choice[key]);
    assert.equal(queue.cues.length, 8);
    assert.ok(queue.cues.every(c => approvedTake(c)));
    assert.equal(queue.cues[0].cursor, 0);
    advancePeople(queue, [], () => false);
    assert.equal(queue.cues[0].cursor, 0);
    assert.equal(choice[key].includes('I cut ‘after'), key === 'line');
    assert.equal(choice[key].includes('I took out'), key === 'altLine');
  }
});

test('deferred jobs survive phase transitions and lock after muster', () => {
  const later = [4,5,6,7].map(n => json('phase' + n + '-jobs'));
  const state = { mission: 21, side: { 9: 'Deferred', 10: 'ChoiceA' } };
  const choices = () => jobOptions(state, [], later).map(o => later[o.phase-4][o.index].id);
  assert.ok(choices().includes('S09'));
  assert.ok(!choices().includes('S10'));
  assert.ok(choices().includes('S18'));
  assert.ok(!choices().includes('S19'));
  state.mission = 38;
  assert.ok(choices().includes('S24'));
  state.mission++;
  assert.deepEqual(choices(), []);
});

test('board lists only remaining sources and readback uses four distinct recordings', () => {
  const row = { certificate:'LINE', source_a:'S09', location_a:'H2', source_b:'S19', location_b:'B2', source_a_spent:true };
  assert.equal(certificateSummary({ rows:[row] }), 'LINE · S19 at B2');
  const lines = spokenLines(scriptLines('vo_m40b_seats_'));
  assert.equal(lines.length, 4);
  assert.ok(lines.every((line, i) => line.take.id.endsWith('1902' + i)));
  assert.match(soundUrl('asphalt-3'), /step_asphalt_4.ogg$/);
  assert.equal(soundUrl('room'), './pkg/room.wav');
  for (const id of 'ABCDEFGHIJKL') assert.match(soundUrl(districtBed({id}, 5)), /amb_.*\.ogg$/);
});

test('M22 plays the complete condition and only the public reply gets two taps', () => {
  const stops = json('phase6-stops');
  const [original, edit] = spokenLines(stops.find(q => q.id === 'splice_phrase').line);
  assert.equal(original.take.durationMs - edit.take.durationMs, 6000);
  assert.ok(original.take.durationMs >= 7500);
  const choice = stops.find(q => q.id === 'voice_choice');
  const samples = [];
  const play = voicePlayer(undefined, (url, bus) => {
    const sample = { url, bus, paused: true, currentTime: 0,
      async play() { this.paused = false; }, pause() { this.paused = true; } };
    samples.push(sample);
    return sample;
  });
  const cue = (key, cursor) => ({ text: spokenLines(choice[key])[1].text, cursor });
  play(cue('line', 149));
  play(cue('line', 150));
  assert.ok(samples[0].paused);
  assert.match(samples[1].url, /ana_pipe\.ogg$/);
  assert.equal(samples[1].bus, 'action');
  play(null);
  assert.ok(samples[1].paused);
  play(cue('line', 180));
  assert.equal(samples[2].currentTime, 0.5);
  play(cue('altLine', 180));
  assert.ok(samples[2].paused);
  assert.match(samples[3].url, /vo_m22d_lev_1268_4\.ogg$/);
});
