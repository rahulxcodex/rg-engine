import test from 'node:test';
import assert from 'node:assert/strict';
import { Scene } from 'three';
import { attachWorldP02 } from '../world-p02.js';

test('fresh and legacy saves clear broken surfaces from a previous session', () => {
  const world = {
    sites: [], trees: [], walls: [], byId: new Map(),
    ground: () => 0, onRoad: () => false,
  };
  const layer = attachWorldP02(new Scene(), world, {}, true);
  const surface = layer.data.breakables[0];
  for (const save of [undefined, {}]) {
    layer.applyWorldDeltas({ entries: { [surface.id]: { BrokenSurface: { state: 'Broken' } } } });
    assert.equal(surface.state, 'Broken');
    layer.applyWorldDeltas(save);
    assert.equal(surface.state, 'Intact');
  }
});
