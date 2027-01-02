import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { effects } from '../recordings.js';
import {
  INFECTED_ACTIONS,
  INFECTED_TYPES,
  SUPPLEMENTARY_EFFECTS,
  STEP_SURFACES,
  UI_ACTIONS,
  VEHICLE_KINDS,
  VEHICLE_STATES,
  WEAPON_EVENTS,
  WEAPON_IDS,
  allRoutedEffectIds,
  b03CaneEffect,
  infectedEffect,
  routeEffect,
  s11CupEffect,
  stepEffect,
  uiEffect,
  vehicleEffect,
  weaponEffect,
} from '../effect-events.js';
import { soundUrl, soundscape } from '../soundscape.js';

const manifestRows = readFileSync(new URL('../assets/audio/second-bell/manifest.tsv', import.meta.url), 'utf8')
  .trim().split(/\r?\n/).slice(1).map(line => line.split('\t'));
const manifestById = new Map(manifestRows.map(cols => [cols[0], {
  seconds: Number(cols[1]),
  loopCandidate: cols[13] === 'True',
  channels: Number(cols[14]),
}]));

test('every manifest effect and B03 cane tap supplement is routed to an existing OGG', () => {
  const routed = new Set(allRoutedEffectIds());
  const missing = [...effects].filter(id => !routed.has(id));
  assert.deepEqual(missing, [], 'Unrouted effects: ' + missing.join(', '));
  assert.equal(effects.size, 616);
  for (const id of [...effects, ...Object.values(SUPPLEMENTARY_EFFECTS)]) {
    const r = routeEffect(id);
    assert.ok(r, 'No route for ' + id);
    const url = soundUrl(id);
    assert.match(url, /\.ogg$/);
    assert.ok(existsSync(new URL('.' + url, import.meta.url)), 'Missing OGG for ' + id);
    const meta = manifestById.get(id);
    if (meta) {
      assert.ok(meta.seconds > 0, id);
      assert.ok(meta.channels >= 1, id);
    }
  }
});

test('parameterized effect builders cover all archetypes, weapons, surfaces, vehicles, UI, S11 cups, and B03 cane taps', () => {
  assert.equal(INFECTED_TYPES.length * INFECTED_ACTIONS.length * 3, 150);
  assert.equal(WEAPON_IDS.length * WEAPON_EVENTS.length, 84);
  assert.equal(STEP_SURFACES.length * 5, 45);
  assert.equal(VEHICLE_KINDS.length * VEHICLE_STATES.length, 12);
  assert.equal(UI_ACTIONS.length, 11);
  assert.equal(stepEffect('tile', 0), 'step_tile_1');
  assert.equal(stepEffect('asphalt', 4), 'step_asphalt_5');
  assert.equal(infectedEffect('bell_carrier', 'attack', 3), 'inf_bell_carrier_attack_1');
  assert.equal(weaponEffect('coil', 'valley'), 'gear_coil_valley');
  assert.equal(vehicleEffect('pickup', 'pull'), 'pickup_pull');
  assert.equal(uiEffect('unlock'), 'ui_unlock');
  assert.equal(s11CupEffect(5), 's11_cup_5');
  assert.equal(b03CaneEffect('wood'), 'cane_tap_wood');
  assert.equal(b03CaneEffect('tile'), 'cane_tap_tile');
});

test('soundscape.playEvent logs exact route metadata, loop flags, Choir silence, and mute behavior', t => {
  const prev = globalThis.Audio;
  const instances = [];
  t.after(() => { globalThis.Audio = prev; });
  globalThis.Audio = class {
    constructor(url) { this.url = url; this.loop = false; this.volume = 1; this.currentTime = 0; instances.push(this); }
    async play() {}
    pause() {}
  };
  const audio = soundscape();
  audio.playEvent('horn_idle', 0.35);
  assert.equal(instances.at(-1).loop, true);
  assert.equal(audio.getAudioTrace().at(-1).bus, 'ambience');
  assert.equal(audio.getAudioTrace().at(-1).event, 'horn_idle');

  audio.playEvent(b03CaneEffect('tile'), 0.4);
  assert.match(instances.at(-1).url, /cane_tap_tile\.ogg$/);
  assert.equal(audio.getAudioTrace().at(-1).event, 'b03_cane_tap');

  audio.setChoirSilence(true);
  audio.playEvent('clear', 0.4);
  assert.equal(audio.getAudioTrace().at(-1).stopReason, 'choir_silence');

  audio.setChoirSilence(false);
  audio.toggle();
  audio.playEvent('ui_confirm', 0.4);
  assert.equal(audio.getAudioTrace().at(-1).stopReason, 'muted');
});
