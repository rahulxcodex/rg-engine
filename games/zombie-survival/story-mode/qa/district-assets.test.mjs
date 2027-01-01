import assert from 'node:assert/strict';
import test from 'node:test';
import { Group, Mesh, MeshStandardMaterial } from 'three';
import { shorelines } from '../valley-water.js';
import { exposureAt } from '../valley-exposure.js';
import { fitMechanism } from '../weapon-fittings.js';
import { roll, rollPage } from '../evacuation.js';
import { soundscape } from '../soundscape.js';

test('rain, shelter, the smoke radius and shore depth drive edge-triggered sounds', t => {
  const heard = [];
  const original = globalThis.Audio;
  t.after(() => { globalThis.Audio = original; });
  globalThis.Audio = class {
    constructor(url) { this.url = url; }
    async play() { heard.push(this.url); }
  };
  const audio = soundscape();
  const hotel = { x: 100, z: 100, w: 10, d: 10 };
  const water = shorelines(new Map([['C3', hotel]]), () => 5);
  const world = { sites: [hotel], water };
  const sample = (z, seconds, smoke, inCar = false) => {
    const env = exposureAt(world, { x: 100, z }, seconds, 1.65, smoke, inCar);
    audio.updateExposure(env);
    audio.updateExposure(env);
    return env;
  };
  assert.equal(sample(100, 160).exposed, false);
  assert.equal(sample(110, 160, null, true).exposed, false);
  assert.equal(sample(110, 160).exposed, true);
  const smoke = { x: 100, z: 114 };
  assert.equal(sample(110, 20, smoke).coughing, false);
  assert.equal(sample(111, 20, smoke).coughing, true);
  assert.equal(sample(123, 20).submerged, false);
  assert.equal(sample(130, 20).submerged, true);
  assert.equal(sample(140, 20).submerged, false);
  for (let z = 122; z <= 138; z++)
    assert.equal(water.terrain(100, z, 5) + water.depth(100, z), 5);
  assert.deepEqual(heard, ['cold', 'cough', 'dive', 'surface'].map(id => './assets/audio/second-bell/staging/' + id + '.ogg'));
});

test('the two claimants and Ana occupy distinct roll slots', () => {
  assert.equal(new Set(roll.map(x => x.id)).size, 72);
  assert.equal(new Set(roll.map(x => x.name)).size, 72);
  assert.equal(roll[16].baggage, 'Checked bag');
  assert.equal(roll[24].baggage, 'White kettle');
  assert.equal(roll[71].id, 'W24');
  assert.match(rollPage(5), /W24 Ana Orra/);
});

test('all three fittings move independently and return to rest', () => {
  for (const [site, name] of [['B2', 'FeltLeaf'], ['H3', 'CatchingWeight'], ['G1', 'CopperPointer']]) {
    const model = new Group();
    const pointer = new Mesh(undefined, new MeshStandardMaterial({ name: 'Mat_CopperPointer' }));
    model.add(pointer);
    const pose = fitMechanism(model, site);
    const pivot = model.getObjectByName(name);
    pose({ hush: true, caught: true, markAngle: 0.6 });
    assert.ok(Math.abs(pivot.rotation.x) > 0.5);
    assert.equal(model.rotation.x, 0);
    pose({});
    assert.equal(pivot.rotation.x, 0);
    if (site === 'G1') {
      assert.equal(pointer.parent, pivot);
      for (const shotTicks of [2, 9]) {
        pose({ shotTicks });
        assert.ok(pivot.rotation.x > 0);
      }
    }
  }
});
