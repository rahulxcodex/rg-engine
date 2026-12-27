import assert from 'node:assert/strict';
import {
  CROUCH_HEIGHT_M,
  CRAWL_HEIGHT_M,
  HEAD_CEILING_MARGIN_M,
  STAND_HEIGHT_M,
  aimDriftPx,
  cancelObjectUse,
  computeFullBodyVisibility,
  computeInjuryFeedback,
  createFixedTickAccumulator,
  createLocomotionConfig,
  createReducedMotionCameraConfig,
  createTuningLocomotionConfig,
  createVaultState,
  evaluateVault,
  sampleCameraOffsets,
  severityFromHp,
  solveFootPlacementContacts,
  solveOffhandGripVec,
  startObjectUse,
  stepClimb,
  stepJump,
  stepLocomotion,
  stepObjectUse,
  stepPosture,
  stepStamina,
} from '../movement-p03.js';

// 031 · Locomotion (diagonal parity, strafe/backward scales, NaN guard, Tuning.csv)
const cfg = createLocomotionConfig();
const fwd = { x: 0, z: 0, vx: 0, vz: 0, distanceM: 0 };
const diag = { x: 0, z: 0, vx: 0, vz: 0, distanceM: 0 };
const strafe = { x: 0, z: 0, vx: 0, vz: 0, distanceM: 0 };
const back = { x: 0, z: 0, vx: 0, vz: 0, distanceM: 0 };
for (let i = 0; i < 600; i += 1) {
  stepLocomotion(fwd, 1, 0, 0, cfg.walkSpeedMps, cfg);
  stepLocomotion(diag, 1, 1, 0, cfg.walkSpeedMps, cfg);
  stepLocomotion(strafe, 0, 1, 0, cfg.walkSpeedMps, cfg);
  stepLocomotion(back, -1, 0, 0, cfg.walkSpeedMps, cfg);
}
const relDiff = Math.abs(diag.distanceM - fwd.distanceM) / fwd.distanceM;
assert.ok(relDiff <= 0.01, `031 diagonal diff ${relDiff} > 1%`);
assert.ok(strafe.distanceM < fwd.distanceM && back.distanceM < strafe.distanceM, '031 scales applied');
const bad = { x: 0, z: 0, vx: 0, vz: 0, distanceM: 0 };
stepLocomotion(bad, NaN, Infinity, NaN, -5, cfg);
assert.ok(Number.isFinite(bad.x) && bad.vx === 0, '031 NaN safe');
assert.equal(createTuningLocomotionConfig().sprintSpeedMps, 7.8);

// 032 · Camera (zero drift when disabled)
const reduced = createReducedMotionCameraConfig();
for (let t = 0; t < 120; t += 1) {
  const camOff = sampleCameraOffsets(t, 6, 3, reduced);
  assert.equal(camOff.yM, 0);
  assert.equal(camOff.rollRad, 0);
  assert.equal(camOff.pitchRad, 0);
  assert.ok(Math.abs(aimDriftPx(camOff.pitchRad, (64 * Math.PI) / 180, 1080)) <= 1);
}

// 033 · Hands (3D socket constraint <= 2 cm across all 6 actions)
const socket = { x: 0.2, y: -0.15, z: -0.45 };
for (const action of ['idle', 'aim', 'fire', 'reload', 'melee', 'interact']) {
  const res = solveOffhandGripVec({ x: 0.32, y: -0.05, z: -0.40 }, socket, action);
  assert.ok(res.constrained && res.separationM <= 0.02 + 1e-12, `033 ${action} grip`);
}

// 034 · Full body (head hidden in FP, crouch lowers pelvis)
const standVis = computeFullBodyVisibility(0, false);
const crouchVis = computeFullBodyVisibility(-1.3, true);
assert.equal(standVis.renderHeadFirstPerson, false);
assert.equal(crouchVis.renderHeadFirstPerson, false);
assert.ok(crouchVis.pelvisYM < standVis.pelvisYM && crouchVis.torsoPitchRad < 0);

// 035 · Jumping (30/60/120 FPS parity <= 2%)
const jumps = [];
for (const fps of [30, 60, 120]) {
  const acc = createFixedTickAccumulator();
  const jump = { yM: 0, vyMps: 0, grounded: true, lastImpactSpeedMps: 0, coyoteTicks: 4 };
  let apex = 0;
  let range = 0;
  let fired = false;
  for (let f = 0; f < fps * 2; f += 1) {
    const ticks = acc.consume(1 / fps);
    for (let k = 0; k < ticks; k += 1) {
      const want = !fired;
      if (want) fired = true;
      stepJump(jump, want, 0);
      if (!jump.grounded) range += 3 / 60;
      if (jump.yM > apex) apex = jump.yM;
    }
  }
  assert.ok(jump.grounded && apex > 0.78 && apex < 0.84, `035 apex=${apex}`);
  jumps.push({ apex, range });
}
for (const j of jumps) {
  assert.ok(Math.abs(j.apex - jumps[1].apex) / jumps[1].apex <= 0.02);
  assert.ok(Math.abs(j.range - jumps[1].range) / jumps[1].range <= 0.02);
}

// 036 · Crouch and crawl (30 low passages, zero capsule or eye penetration)
for (let i = 0; i < 30; i += 1) {
  const clearance = 0.72 + i * 0.02;
  const posture = { posture: 'stand', capsuleHeightM: STAND_HEIGHT_M, eyeHeightM: 1.62 };
  for (let t = 0; t < 40; t += 1) {
    stepPosture(posture, 'stand', clearance);
    assert.ok(posture.capsuleHeightM <= clearance + 1e-9);
    assert.ok(posture.eyeHeightM <= Math.max(0.1, clearance - HEAD_CEILING_MARGIN_M) + 1e-9);
  }
  if (clearance < CROUCH_HEIGHT_M) assert.equal(posture.posture, 'crawl');
}

// 037 · Vaulting (30 valid + unsafe rejections)
let validVaults = 0;
for (let i = 0; i < 30; i += 1) {
  const v = createVaultState();
  const ok = v.tryStart(
    { obstacleHeightM: 0.5 + i * 0.025, farClearanceM: 1.5, farDropM: 0.8, hasSolidLanding: true },
    { x: 0, y: 0, z: 0 },
    { x: 0, y: 0, z: 1.8 },
    18,
  );
  if (ok) {
    validVaults += 1;
    let last = null;
    while (v.active) last = v.step();
    assert.ok(Math.abs(last.z - 1.8) < 1e-9);
  }
}
assert.ok(validVaults >= 29);
assert.equal(evaluateVault({ obstacleHeightM: 0.9, farClearanceM: 1.5, farDropM: 4.0, hasSolidLanding: false }), false);
assert.equal(evaluateVault({ obstacleHeightM: NaN, farClearanceM: 1.5, farDropM: 0.5, hasSolidLanding: true }), false);

// 038 · Climbing (30 climbs + closed-top clamp)
const anchor = { bottomYM: 0, topYM: 3, rungSpacingM: 0.3, hasTopExit: true };
for (let i = 0; i < 30; i += 1) {
  const c = { active: true, yM: 0, snappedRungYM: 0, contactErrorM: 0 };
  for (let t = 0; t < 180; t += 1) {
    stepClimb(c, anchor, 1);
    assert.ok(c.contactErrorM <= 0.04 && c.yM <= 3);
  }
  assert.equal(c.active, false);
}
const closed = { active: true, yM: 2.5, snappedRungYM: 2.4, contactErrorM: 0 };
for (let t = 0; t < 120; t += 1) stepClimb(closed, { ...anchor, hasTopExit: false }, 1);
assert.equal(closed.yM, 3);

// 039 · Stamina (10 cycles + light burden regen cap)
for (let cycle = 0; cycle < 10; cycle += 1) {
  const stam = { value: 100, exhausted: false, delayTicks: 0 };
  let drainTicks = 0;
  while (!stam.exhausted) {
    stepStamina(stam, true, 1.0);
    assert.ok(stam.value >= 0 && stam.value <= 100);
    drainTicks += 1;
  }
  assert.ok(Math.abs(drainTicks - 300) <= 1);
  for (let t = 0; t < 600; t += 1) stepStamina(stam, false, 1.0);
  assert.equal(stam.exhausted, false);
}
const light = { value: 0, exhausted: true, delayTicks: 0 };
const norm = { value: 0, exhausted: true, delayTicks: 0 };
for (let t = 0; t < 60; t += 1) {
  stepStamina(light, false, 0.5);
  stepStamina(norm, false, 1.0);
}
assert.ok(Math.abs(light.value - norm.value) < 1e-9, '039 light burden must not double regen');

// 040 · Foot placement (real stance slide <= 3 cm)
const fp = solveFootPlacementContacts(
  { planted: true, lockedPos: { x: 0, y: 0, z: 0 }, desiredPos: { x: 0.02, y: 0, z: 0 }, groundYM: 0 },
  { planted: true, lockedPos: { x: 0, y: 0.2, z: 0 }, desiredPos: { x: 0, y: 0.2, z: 0.015 }, groundYM: 0.2 },
);
assert.ok(fp.maxStanceSlideM <= 0.03 && fp.pelvisOffsetM < 0);

// 041 · Object use (30 pickups/doors, single commit + cancel)
for (let i = 0; i < 30; i += 1) {
  const u = startObjectUse(12, 24, { x: 0.018, y: 0, z: 0 }, { x: 0, y: 0, z: 0 });
  assert.ok(u.handMissM <= 0.03);
  let commits = 0;
  for (let t = 0; t < 30; t += 1) {
    if (i % 3 === 0 && t === 6) assert.equal(cancelObjectUse(u), true);
    if (stepObjectUse(u)) commits += 1;
    if (i % 3 === 1 && t === 15) cancelObjectUse(u);
  }
  assert.equal(commits, i % 3 === 0 ? 0 : 1);
}

// 042 · Injury feedback (HP linked, clears cleanly)
assert.equal(severityFromHp(100, 100), 'none');
assert.equal(severityFromHp(20, 100), 'severe');
const severe = computeInjuryFeedback('severe');
const none = computeInjuryFeedback('none');
assert.ok(severe.speedScale < 0.7 && none.speedScale === 1 && none.limpStrength === 0);

console.log(
  `Phase 03 JS verification passed (ALL 12 items 031-042): diagonalDiff=${relDiff.toFixed(6)}, apex=${jumps[1].apex.toFixed(3)}m, validVaults=${validVaults}/30, crawlHeight=${CRAWL_HEIGHT_M}m`,
);
