// Phase 03 — First-Person Movement (031–042)
// Deterministic 60 Hz movement helpers matching src/systems/movement_p03.rs.

export const TICK_RATE_HZ = 60;
export const DT = 1 / TICK_RATE_HZ;
export const STAND_HEIGHT_M = 1.80;
export const STAND_EYE_M = 1.62;
export const CROUCH_HEIGHT_M = 1.20;
export const CROUCH_EYE_M = 1.05;
export const CRAWL_HEIGHT_M = 0.65;
export const CRAWL_EYE_M = 0.48;
export const GRAVITY_MPS2 = 18.0;
export const JUMP_VELOCITY_MPS = 5.4;

export function createLocomotionConfig() {
  return {
    walkSpeedMps: 3.0,
    sprintSpeedMps: 6.2,
    crouchSpeedMps: 1.9,
    crawlSpeedMps: 1.3,
    strafeScale: 0.9,
    backwardScale: 0.85,
    accelMps2: 24.0,
    brakeMps2: 28.0,
  };
}

export function stepLocomotion(state, forwardIn, rightIn, yawRad, maxSpeedMps, cfg = createLocomotionConfig()) {
  const mag = Math.hypot(forwardIn, rightIn);
  const nf = mag > 1 ? forwardIn / mag : forwardIn;
  const nr = mag > 1 ? rightIn / mag : rightIn;
  const sin = Math.sin(yawRad);
  const cos = Math.cos(yawRad);
  const targetVx = (nf * sin + nr * cos) * maxSpeedMps;
  const targetVz = (nf * cos - nr * sin) * maxSpeedMps;
  const rate = mag > 1e-6 ? cfg.accelMps2 : cfg.brakeMps2;
  const maxDelta = rate * DT;
  const dvx = targetVx - state.vx;
  const dvz = targetVz - state.vz;
  const dmag = Math.hypot(dvx, dvz);
  if (dmag <= maxDelta || dmag <= 1e-12) {
    state.vx = targetVx;
    state.vz = targetVz;
  } else {
    const s = maxDelta / dmag;
    state.vx += dvx * s;
    state.vz += dvz * s;
  }
  const dx = state.vx * DT;
  const dz = state.vz * DT;
  state.x += dx;
  state.z += dz;
  state.distanceM += Math.hypot(dx, dz);
  return state;
}

export function sampleCameraOffsets(tick, speedMps, landingImpulse, cfg = { bobEnabled: true, bobScale: 1, breathScale: 1, impulseScale: 1 }) {
  const t = tick * DT;
  const bobAmp = cfg.bobEnabled && speedMps > 0.05 ? Math.min(1, speedMps / 6) * 0.032 * Math.max(0, Math.min(1, cfg.bobScale)) : 0;
  return {
    yM: Math.sin(t * 10) * bobAmp + Math.sin(t * 1.6) * 0.004 * Math.max(0, Math.min(1, cfg.breathScale)),
    rollRad: Math.cos(t * 5) * bobAmp * 0.25 || 0,
    pitchRad: landingImpulse * 0.015 * Math.max(0, Math.min(1, cfg.impulseScale)),
  };
}

export function solveOffhandGrip(rawErrorM, action = 'idle') {
  const maxSep = action === 'reload' || action === 'interact' ? 0.02 : 0.015;
  const absErr = Math.abs(rawErrorM);
  return { separationM: Math.min(absErr, maxSep), constrained: absErr > maxSep };
}

export function computeFullBodyVisibility() {
  return { showTorso: true, showBoots: true, showEquipment: true, castHeadShadow: true, renderHeadFirstPerson: false };
}

export function stepJump(state, wantJump, floorYM) {
  state.lastImpactSpeedMps = 0;
  if (wantJump && state.grounded) {
    state.vyMps = JUMP_VELOCITY_MPS;
    state.grounded = false;
  }
  if (!state.grounded) {
    state.vyMps -= GRAVITY_MPS2 * DT;
    state.yM += state.vyMps * DT;
    if (state.yM <= floorYM) {
      state.lastImpactSpeedMps = Math.max(0, -state.vyMps);
      state.yM = floorYM;
      state.vyMps = 0;
      state.grounded = true;
    }
  } else {
    state.yM = floorYM;
    state.vyMps = 0;
  }
  return state;
}

export function stepPosture(state, requested, ceilingClearanceM) {
  const targets = {
    stand: [STAND_HEIGHT_M, STAND_EYE_M],
    crouch: [CROUCH_HEIGHT_M, CROUCH_EYE_M],
    crawl: [CRAWL_HEIGHT_M, CRAWL_EYE_M],
  };
  let allowed = requested;
  if (targets[requested][0] > ceilingClearanceM) {
    allowed = targets.crouch[0] <= ceilingClearanceM ? 'crouch' : 'crawl';
  }
  state.posture = allowed;
  const [th, te] = targets[allowed];
  state.capsuleHeightM = Math.min(ceilingClearanceM, state.capsuleHeightM + (th - state.capsuleHeightM) * 0.25);
  state.eyeHeightM += (te - state.eyeHeightM) * 0.25;
  return state;
}

export function evaluateVault(probe) {
  return Boolean(
    probe.hasSolidLanding &&
      probe.obstacleHeightM >= 0.45 &&
      probe.obstacleHeightM <= 1.25 &&
      probe.farClearanceM >= CROUCH_HEIGHT_M &&
      probe.farDropM <= 2.2,
  );
}

export function stepStamina(state, sprinting, burdenFactor = 1.0, cfg = { max: 100, sprintDrainPerSec: 20, regenPerSec: 16, recoveryDelayTicks: 45 }) {
  const burden = Math.max(0.5, burdenFactor);
  if (sprinting && !state.exhausted && state.value > 0) {
    state.value = Math.max(0, state.value - cfg.sprintDrainPerSec * burden * DT);
    state.delayTicks = cfg.recoveryDelayTicks;
    if (state.value <= 0) state.exhausted = true;
  } else if (state.delayTicks > 0) {
    state.delayTicks -= 1;
  } else {
    state.value = Math.min(cfg.max, state.value + (cfg.regenPerSec / burden) * DT);
    if (state.exhausted && state.value >= cfg.max * 0.25) state.exhausted = false;
  }
  return state;
}

export function computeInjuryFeedback(severity = 'none') {
  const table = {
    none: { speedScale: 1.0, limpStrength: 0.0, breathIntensity: 0.0, flinchScale: 0.0 },
    light: { speedScale: 0.92, limpStrength: 0.25, breathIntensity: 0.30, flinchScale: 0.35 },
    moderate: { speedScale: 0.78, limpStrength: 0.60, breathIntensity: 0.65, flinchScale: 0.65 },
    severe: { speedScale: 0.58, limpStrength: 1.0, breathIntensity: 1.0, flinchScale: 1.0 },
  };
  return table[severity] || table.none;
}
