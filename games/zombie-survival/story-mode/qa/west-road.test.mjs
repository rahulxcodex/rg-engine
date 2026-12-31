import test from 'node:test';
import assert from 'node:assert/strict';
import { notes, loseCase, recoverCase } from '../west-road.js';
import { encounter, restoreEncounter, inspectLine } from '../encounter.js';

test('regroup preserves the shutter choice and requires recovery at the desk', () => {
  for (const step of [2, 3, 4, 5]) {
    const opening = {step, inventory: ['Medical case', 'Chalk map']};
    const fight = encounter();
    loseCase(opening, fight);
    const restored = restoreEncounter(JSON.parse(JSON.stringify(fight)));
    if (step === 2 || step === 5) {
      assert.ok(!restored.caseLost);
      continue;
    }
    assert.match(notes(opening, restored), /MISSING/);
    assert.equal(recoverCase(restored, 2, true), false);
    assert.equal(recoverCase(restored, 1, false), false);
    assert.equal(recoverCase(restored, 1, true), true);
    assert.equal(recoverCase(restored, 1, true), false);
    if (step === 4) assert.match(notes(opening, restored), /CHALK MAP/);
  }
});
test('both phone orders require unique returns before matching the badge', () => {
  for (const first of [true,false]) {
    const s = encounter();
    inspectLine(s, 'badge', first);
    inspectLine(s, 'badge', first);
    assert.doesNotMatch(notes({step:10}, s), /Match all/);
    inspectLine(s, 'badge', !first);
    assert.match(notes({step:10}, s), /Match all/);
    assert.match(notes({step:11}, s), /COMPLETE/);
    assert.equal(notes({step:12}, s), '');
  }
});
