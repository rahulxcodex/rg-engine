import test from 'node:test';
import assert from 'node:assert/strict';
import * as T from 'three';
import { booth } from '../booth.js';
import { bindWheels } from '../fleet.js';
import { bindRifle } from '../rifle-animation.js';
import { soundscape, updateLev } from '../soundscape.js';

test('dispatch dust is transient and a replay restores the clean state', () => {
  const draw = booth();
  const frames = [];
  const renderer = { render(scene) {
    scene.traverseVisible(o => { if (o.isPoints) frames.push(o.material.opacity); });
  }};
  for (const t of [0, 26, 31, 0]) draw(renderer, t * 60);
  assert.equal(frames.length, 1);
  assert.ok(frames[0] > 0);
});

test('wheel travel is absolute and isolated per vehicle', () => {
  const wheels = [new T.Bone(), new T.Bone()];
  wheels.forEach(w => w.name = 'Wheel_FL');
  const roll = wheels.map(bindWheels);
  roll[1](0.000315);
  roll[1](0.000315);
  assert.equal(wheels[0].rotation.y, 0);
  assert.ok(Math.abs(wheels[1].rotation.y - 1) < 1e-6);
});

test('rifle samples fire and both reloads then restores the bind pose', () => {
  const model = new T.Group();
  const part = new T.Bone();
  part.name = 'Magazine';
  model.add(part);
  const clips = ['Fire', 'Reload_Empty', 'Reload_Tactical'].map((name, i) =>
    new T.AnimationClip('ART02_AR30_' + name, 2, [
      new T.NumberKeyframeTrack('Magazine.position[y]', [0, 2], [0, 2 * (i + 1)]),
    ]));
  const pose = bindRifle(model, clips);
  for (const [state, y] of [[{shot:3},1], [{reload:48, rounds:0},2], [{reload:48, rounds:4},3], [{},0]]) {
    pose(state);
    assert.equal(part.position.y, y);
  }
});

test('Hush suppresses footfalls while Lev remains audible', t => {
  const heard = [];
  const original = globalThis.Audio;
  t.after(() => { globalThis.Audio = original; });
  globalThis.Audio = class {
    constructor(url) { this.url = url; }
    async play() { if (this.volume > 0) heard.push(this.url); }
  };
  const audio = soundscape();
  const states = [{}, {exhausted:true}, {hurt:42}, {hurt:1, exposed:true},
    {hurt:1, coughing:true}, {submerged:true}, {submerged:false, speed:0}];
  states.forEach((s, i) => assert.equal(updateLev(audio, i * 30, {speed:2, hush:1, ...s}), 0));
  assert.deepEqual(heard, ['breath_brisk','breath_exhausted','pain_breath','cold','cough','dive','surface']
    .map(name => './assets/audio/second-bell/staging/' + name + '.ogg'));
});

import { districtSubtitle } from '../district-dialogue.js';

test('district dialogue uses local clocks and leaves the PA clear after 12 seconds', () => {
  for (const [id, name] of [['B3_reel','Ana'], ['K4_fifth_stamp','Bo'], ['L1_beached_row','Ota']])
    assert.equal(districtSubtitle(id, 0).speaker, name);
  for (let i = 0; i < 720; i++) assert.ok(districtSubtitle('PA_buy_time', i));
  assert.equal(districtSubtitle('PA_buy_time', 720), null);
});

import { centerVehicle } from '../fleet.js';
import { fitAdult } from '../cast-p06.js';

test('lineup offsets disappear before applying vehicle yaw', () => {
  for (const x of [-4.4, 0, 4.4]) {
    const car = new T.Group();
    const body = new T.Mesh(new T.BoxGeometry(2, 2, 5));
    body.position.set(x, 1, 0);
    car.add(body);
    const root = centerVehicle(car);
    root.rotation.y = 1.3;
    assert.ok(body.getWorldPosition(new T.Vector3()).distanceTo(new T.Vector3(0,1,0)) < 1e-6);
  }
});

test('six adult fits preserve sole height and scale attached details together', () => {
  const fits = new Set();
  for (const height of [0,1,2]) for (const broad of [true,false]) {
    const model = new T.Group();
    fitAdult(model, height, broad);
    fits.add(model.scale.toArray().join());
    assert.equal(model.position.y, 0);
  }
  assert.equal(fits.size, 6);
});
