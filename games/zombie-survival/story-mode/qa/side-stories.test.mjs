// Comprehensive unit & integration tests for all 24 Second Bell side stories (S01-S24):
// multi-step physical field tasks, no single-press bypass, defer/resume, interruption/recovery,
// and branch-exclusive Three.js prop state directives.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {
  SIDE_STORY_SPECS,
  createSideTaskState,
  interruptSideTask,
  isSideStoryTask,
  resolveSideStoryPropState,
  stepSideTask,
  tickSideTask,
} from '../side-stories-field.js';

const JOB_FILES = [
  'phase1-jobs.json',
  'data/phase2/jobs.json',
  'data/phase3/jobs.json',
  'phase4-jobs.json',
  'phase5-jobs.json',
  'phase6-jobs.json',
  'phase7-jobs.json',
];

const allJobs = JOB_FILES.flatMap((f) => JSON.parse(fs.readFileSync(new URL(`../${f}`, import.meta.url), 'utf8')));

test('all 24 side stories S01-S24 are registered with multi-step tasks and valid A/B/fallback copy', () => {
  assert.equal(allJobs.length, 24);
  for (let n = 1; n <= 24; n++) {
    const code = `S${String(n).padStart(2, '0')}`;
    const spec = SIDE_STORY_SPECS[code];
    assert.ok(spec, `missing spec for ${code}`);
    assert.ok(spec.choiceA.length > 5);
    assert.ok(spec.choiceB.length > 5);
    assert.ok(spec.fallback.length > 5);
    const job = allJobs.find((j) => j.id === code);
    assert.ok(job, `missing job JSON for ${code}`);
    let totalSteps = 0;
    for (const task of job.tasks) {
      assert.ok(isSideStoryTask(task.id), `${task.id} not wired in side-stories-field.js`);
      totalSteps += spec.steps[task.id].length;
    }
    assert.ok(totalSteps >= job.tasks.length + 1, `${code} must contain multi-step physical tasks`);
  }
});

test('multi-step physical tasks cannot be bypassed with a single press and support interrupt/recovery', () => {
  // Check S01-1 (two steps: lift_tray_left -> steady_frost)
  const s01 = createSideTaskState('S01-1');
  assert.equal(s01.steps.length, 2);
  const first = stepSideTask(s01, false);
  assert.equal(first.ready, false);
  interruptSideTask(s01);
  const rec = stepSideTask(s01, false);
  assert.equal(rec.recovered, true);
  assert.equal(rec.ready, false);
  const done = stepSideTask(s01, false);
  assert.equal(done.ready, true);

  // Check S23-1 (three window wipes)
  const s23 = createSideTaskState('S23-1');
  assert.equal(s23.steps.length, 3);
  assert.equal(stepSideTask(s23, false).ready, false);
  assert.equal(stepSideTask(s23, false).ready, false);
  assert.equal(stepSideTask(s23, false).ready, true);
});

test('every side story supports offer defer/resume and Choice A vs Choice B completion', () => {
  for (let n = 1; n <= 24; n++) {
    const code = `S${String(n).padStart(2, '0')}`;
    const spec = SIDE_STORY_SPECS[code];
    const taskIds = Object.keys(spec.steps);
    // Defer at offer
    const offer = createSideTaskState(taskIds[0]);
    const def = stepSideTask(offer, true);
    assert.equal(def.deferred, true);
    assert.equal(def.ready, true);
    // Complete final task with Choice A and Choice B
    for (const isB of [false, true]) {
      const end = createSideTaskState(taskIds.at(-1));
      tickSideTask(end, 12);
      let res;
      for (let i = 0; i < end.steps.length; i++) res = stepSideTask(end, isB);
      assert.equal(res.ready, true);
      assert.equal(end.choice, isB ? 'B' : 'A');
    }
  }
});

test('prop staging state emits branch-exclusive animations and avoids showing unchosen close', () => {
  for (let n = 1; n <= 24; n++) {
    const code = `S${String(n).padStart(2, '0')}`;
    const a = resolveSideStoryPropState(code, 'ChoiceA', 3, 1.5);
    const b = resolveSideStoryPropState(code, 'ChoiceB', 3, 1.5);
    const u = resolveSideStoryPropState(code, 'Unstarted', 0, 1.5);
    assert.equal(a.showBranchA, true);
    assert.equal(a.showBranchB, false);
    assert.equal(b.showBranchA, false);
    assert.equal(b.showBranchB, true);
    assert.equal(u.showNeutral, true);
    assert.equal(u.showBranchA, false);
    assert.equal(u.showBranchB, false);
  }
  assert.ok(resolveSideStoryPropState('S01', 'Unstarted', 3, 0).frostScale < 0.5);
  assert.equal(resolveSideStoryPropState('S12', 'ChoiceA', 3, 0).curtainOpen, true);
  assert.equal(resolveSideStoryPropState('S12', 'ChoiceB', 3, 0).curtainOpen, false);
  assert.equal(resolveSideStoryPropState('S23', 'Unstarted', 3, 0).panesCleaned, 3);
  assert.ok(resolveSideStoryPropState('S24', 'ChoiceA', 3, 2.0).cylinderSpin > 0);
});
