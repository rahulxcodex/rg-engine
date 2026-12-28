import { test } from 'node:test';
import assert from 'node:assert/strict';
import { validateLedger } from './validate_ledger.mjs';

function makeRecord(overrides = {}) {
  return {
    phase: 'P02',
    item: '016',
    status: 'PASS',
    commit: 'abc1234',
    profile: 'devbox-linux',
    host: 'node-headless',
    fixture: 'R1',
    seed: 11,
    tools: ['node'],
    commands: ['node qa/phase02_verify.mjs'],
    asset_hashes: [],
    baseline: null,
    metric: 'border_height_err',
    unit: 'm',
    target: 0.01,
    comparator: '<=',
    observed: 0.0,
    sample_count: 768,
    checks: [true, true, true, true, true, true, true, true, true, null],
    evidence: ['qa/fixtures.json'],
    defects: [],
    attempts: [],
    reviewer: null,
    score: 9,
    next_action: 'none',
    synthetic: true,
    ...overrides,
  };
}

test('validator accepts valid synthetic record when explicitly allowed', () => {
  const res = validateLedger([makeRecord()], {
    expectedCommit: 'abc1234',
    requiredIds: ['016'],
    checkFiles: false,
    allowSynthetic: true,
  });
  assert.equal(res.ok, true, res.errors.join('; '));
  assert.equal(res.summary.phase_score, 9);
});

test('validator rejects synthetic record in release mode', () => {
  const res = validateLedger([makeRecord()], {
    expectedCommit: 'abc1234',
    requiredIds: ['016'],
    checkFiles: false,
  });
  assert.equal(res.ok, false);
  assert(res.errors.some((e) => e.includes('synthetic')));
});

test('validator rejects missing evidence, falsified score, stale commit, open blocker, and failed threshold', () => {
  const missingEv = validateLedger([makeRecord({ evidence: [] })], {
    requiredIds: ['016'],
    checkFiles: false,
    allowSynthetic: true,
  });
  assert.equal(missingEv.ok, false);
  assert(missingEv.errors.some((e) => e.includes('evidence')));

  const falsified = validateLedger(
    [makeRecord({ checks: [true, true, true, false, true, true, true, true, true, null], score: 9 })],
    { requiredIds: ['016'], checkFiles: false, allowSynthetic: true },
  );
  assert.equal(falsified.ok, false);
  assert(falsified.errors.some((e) => e.includes('unsupported score')));

  const stale = validateLedger([makeRecord({ commit: 'old0000' })], {
    expectedCommit: 'new1111',
    requiredIds: ['016'],
    checkFiles: false,
    allowSynthetic: true,
  });
  assert.equal(stale.ok, false);
  assert(stale.errors.some((e) => e.includes('stale commit')));

  const blocker = validateLedger(
    [makeRecord({ defects: [{ id: 'D1', severity: 'major', status: 'open', summary: 'gap' }] })],
    { requiredIds: ['016'], checkFiles: false, allowSynthetic: true },
  );
  assert.equal(blocker.ok, false);
  assert(blocker.errors.some((e) => e.includes('defect')));

  const badThreshold = validateLedger([makeRecord({ observed: 0.05, target: 0.01 })], {
    requiredIds: ['016'],
    checkFiles: false,
    allowSynthetic: true,
  });
  assert.equal(badThreshold.ok, false);
  assert(badThreshold.errors.some((e) => e.includes('threshold')));
});

test('validator rejects duplicate IDs and absent required IDs', () => {
  const dup = validateLedger([makeRecord(), makeRecord()], {
    requiredIds: ['016', '017'],
    checkFiles: false,
    allowSynthetic: true,
  });
  assert.equal(dup.ok, false);
  assert(dup.errors.some((e) => e.includes('duplicate')));
  assert(dup.errors.some((e) => e.includes('absent required item ID "017"')));
});

test('default coverage includes movement, combat, infected and people and checks phase ownership', () => {
  const result = validateLedger([makeRecord({ phase: 'P04' })], { checkFiles: false, allowSynthetic: true });
  for (const message of ['expected phase P02', 'absent required item ID "031"', 'absent required item ID "057"', 'absent required item ID "072"', 'absent required item ID "084"']) {
    assert.ok(result.errors.some((error) => error.includes(message)));
  }
});

test('strict validation requires passing evidence for every requested item', () => {
  const options = { strict: true, checkFiles: false, requiredIds: ['016'], allowSynthetic: true };
  const result = validateLedger([makeRecord({ status: 'UNVERIFIED' })], options);
  assert.ok(result.errors.includes('Only 0/1 required items verified'));
  assert.ok(validateLedger([makeRecord()], options).ok);
});
