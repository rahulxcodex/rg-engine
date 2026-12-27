import assert from 'node:assert/strict';
import {
  computeFullBodyVisibility,
  computeInjuryFeedback,
  createLocomotionConfig,
  evaluateVault,
  sampleCameraOffsets,
  solveOffhandGrip,
  stepJump,
  stepLocomotion,
  stepPosture,
  stepStamina,
  STAND_HEIGHT_M,
} from '../movement-p03.js';

const cfg = createLocomotionConfig();
const fwd = { x: 0, z: 0, vx: 0, vz: 0, distanceM: 0 };
const diag = { x: 0, z: 0, vx: 0, vz: 0, distanceM: 0 };
for (let i = 0; i < 600; i += 1) {
  stepLocomotion(fwd, 1, 0, 0, cfg.walkSpeedMps, cfg);
  stepLocomotion(diag, 1, 1, 0, cfg.walkSpeedMps, cfg);
}
const relDiff = Math.abs(diag.distanceM - fwd.distanceM) / fwd.distanceM;
assert.ok(relDiff <= 0.01, `031 diagonal diff ${relDiff} > 1%`);

const camOff = sampleCameraOffsets(120, 0, 0, { bobEnabled: false, bobScale: 0, breathScale: 0, impulseScale: 0 });
assert.equal(camOff.yM, 0, '032 stationary disabled bob must be 0');
assert.equal(camOff.rollRad, 0, '032 stationary disabled roll must be 0');
assert.equal(camOff.pitchRad, 0, '032 stationary disabled pitch must be 0');

assert.ok(solveOffhandGrip(0.08, 'reload').separationM <= 0.02, '033 offhand grip <= 2 cm');
assert.equal(computeFullBodyVisibility().renderHeadFirstPerson, false, '034 head hidden in FP');

const jump = { yM: 0, vyMps: 0, grounded: true, lastImpactSpeedMps: 0 };
let apex = 0;
for (let i = 0; i < 120; i += 1) {
  stepJump(jump, i === 0, 0);
  if (jump.yM > apex) apex = jump.yM;
}
assert.ok(jump.grounded && Math.abs(apex - 0.81) < 0.08, `035 apex=${apex}`);

const posture = { posture: 'stand', capsuleHeightM: STAND_HEIGHT_M, eyeHeightM: 1.62 };
for (let i = 0; i < 30; i += 1) stepPosture(posture, 'stand', 1.0);
assert.equal(posture.posture, 'crawl', '036 low clearance forces crawl');
assert.ok(posture.capsuleHeightM <= 1.0, '036 capsule height clamped below ceiling');

assert.equal(evaluateVault({ obstacleHeightM: 0.9, farClearanceM: 1.5, farDropM: 1.0, hasSolidLanding: true }), true);
assert.equal(evaluateVault({ obstacleHeightM: 0.9, farClearanceM: 1.5, farDropM: 4.0, hasSolidLanding: false }), false);

const stam = { value: 100, exhausted: false, delayTicks: 0 };
for (let i = 0; i < 400; i += 1) {
  stepStamina(stam, true, 1.0);
  assert.ok(stam.value >= 0 && stam.value <= 100, '039 stamina bounds');
}
assert.equal(stam.exhausted, true, '039 exhaustion triggered');

const severe = computeInjuryFeedback('severe');
const none = computeInjuryFeedback('none');
assert.ok(severe.speedScale < 1 && none.speedScale === 1 && none.limpStrength === 0, '042 injury clears cleanly');

console.log('Phase 03 JS verification passed (031-042): diagonalDiff=' + relDiff.toFixed(6) + ', apex=' + apex.toFixed(3) + 'm');
