// Phase 03 — First-Person Movement (031–042)
// Deterministic 60 Hz movement helpers matching src/systems/movement_p03.rs.

export const TICK_RATE_HZ = 60;
export const DT = 1 / TICK_RATE_HZ;
export const CAPSULE_RADIUS_M = 0.35;
export const STAND_HEIGHT_M = 1.80;
export const STAND_EYE_M = 1.62;
export const CROUCH_HEIGHT_M = 1.20;
export const CROUCH_EYE_M = 1.05;
export const CRAWL_HEIGHT_M = 0.65;
export const CRAWL_EYE_M = 0.48;
export const HEAD_CEILING_MARGIN_M = 0.10;
export const TUNING_VAULT_CLEARANCE_M = 1.1;
export const GRAVITY_MPS2 = 18.0;
export const JUMP_VELOCITY_MPS = 5.4;

const finiteOr = (v, fallback) => (Number.isFinite(v) ? v : fallback);
const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));

// 031 · Locomotion
export function createLocomotionConfig() {
  return {
    walkSpeedMps: 3.0,
    sprintSpeedMps: 7.8,
    crouchSpeedMps: 1.9,
    crawlSpeedMps: 1.3,
    strafeScale: 0.9,
    backwardScale: 0.85,
    accelMps2: 24.0,
    brakeMps2: 28.0,
  };
}

export function createTuningLocomotionConfig() {
  return {
    walkSpeedMps: 4.7,
    sprintSpeedMps: 7.8,
    crouchSpeedMps: 2.75,
    crawlSpeedMps: 1.3,
    strafeScale: 0.9,
    backwardScale: 0.85,
    accelMps2: 24.0,
    brakeMps2: 28.0,
  };
}

export function stepLocomotion(state, forwardIn, rightIn, yawRad, maxSpeedMps, cfg = createLocomotionConfig()) {
  const f = finiteOr(forwardIn, 0);
  const r = finiteOr(rightIn, 0);
  const yaw = finiteOr(yawRad, 0);
  const baseSpeed = Math.max(0, finiteOr(maxSpeedMps, 0));
  const mag = Math.hypot(f, r);
  const nf = mag > 1 ? f / mag : f;
  const nr = mag > 1 ? r / mag : r;

  const dirScale =
    mag <= 1e-6
      ? 0
      : nf < -1e-6
        ? clamp(finiteOr(cfg.backwardScale, 0.85), 0.1, 1)
        : Math.abs(nf) <= 1e-6 && Math.abs(nr) > 1e-6
          ? clamp(finiteOr(cfg.strafeScale, 0.9), 0.1, 1)
          : 1;
  const speed = baseSpeed * dirScale;

  const sin = Math.sin(yaw);
  const cos = Math.cos(yaw);
  const targetVx = (nf * sin + nr * cos) * speed;
  const targetVz = (nf * cos - nr * sin) * speed;
  const rate = Math.max(0, finiteOr(mag > 1e-6 && speed > 0 ? cfg.accelMps2 : cfg.brakeMps2, 24));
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

// 032 · Camera
export function createReducedMotionCameraConfig() {
  return { bobEnabled: false, bobScale: 0, breathScale: 0, impulseScale: 0 };
}

export function sampleCameraOffsets(tick, speedMps, landingImpulse, cfg = { bobEnabled: true, bobScale: 1, breathScale: 1, impulseScale: 1 }) {
  const t = tick * DT;
  const speed = Math.max(0, finiteOr(speedMps, 0));
  const impulse = clamp(finiteOr(landingImpulse, 0), 0, 20);
  const bobS = clamp(finiteOr(cfg.bobScale, 0), 0, 1);
  const breathS = clamp(finiteOr(cfg.breathScale, 0), 0, 1);
  const impS = clamp(finiteOr(cfg.impulseScale, 0), 0, 1);

  const bobAmp = cfg.bobEnabled && speed > 0.05 ? Math.min(1, speed / 6) * 0.032 * bobS : 0;
  return {
    yM: Math.sin(t * 10) * bobAmp + Math.sin(t * 1.6) * 0.004 * breathS,
    rollRad: Math.cos(t * 5) * bobAmp * 0.25 || 0,
    pitchRad: impulse * 0.015 * impS,
  };
}

export function aimDriftPx(pitchRad, verticalFovRad, viewportHeightPx) {
  const fov = finiteOr(verticalFovRad, 0);
  const h = finiteOr(viewportHeightPx, 0);
  const pitch = finiteOr(pitchRad, 0);
  if (fov <= 0 || h <= 0) return 0;
  return (Math.tan(pitch) / Math.tan(fov * 0.5)) * (h * 0.5);
}

// 033 · Hands (3D offhand grip socket constraint)
export function solveOffhandGripVec(handPos, socketPos, action = 'idle') {
  const finiteVec = (v) => v && Number.isFinite(v.x) && Number.isFinite(v.y) && Number.isFinite(v.z);
  if (!finiteVec(handPos) || !finiteVec(socketPos)) {
    return { constrainedPos: { x: 0, y: 0, z: 0 }, rawSeparationM: 0, separationM: 0, constrained: true };
  }
  const maxSep = action === 'reload' || action === 'interact' ? 0.02 : 0.015;
  const dx = handPos.x - socketPos.x;
  const dy = handPos.y - socketPos.y;
  const dz = handPos.z - socketPos.z;
  const raw = Math.hypot(dx, dy, dz);
  if (raw <= maxSep || raw <= 1e-12) {
    return { constrainedPos: { ...handPos }, rawSeparationM: raw, separationM: raw, constrained: false };
  }
  const s = maxSep / raw;
  const constrainedPos = { x: socketPos.x + dx * s, y: socketPos.y + dy * s, z: socketPos.z + dz * s };
  return {
    constrainedPos,
    rawSeparationM: raw,
    separationM: Math.hypot(constrainedPos.x - socketPos.x, constrainedPos.y - socketPos.y, constrainedPos.z - socketPos.z),
    constrained: true,
  };
}

export function solveOffhandGrip(rawErrorM, action = 'idle') {
  return solveOffhandGripVec({ x: finiteOr(rawErrorM, 0), y: 0, z: 0 }, { x: 0, y: 0, z: 0 }, action);
}

// 034 · Full body
export function computeFullBodyVisibility(pitchRad = 0, crouched = false) {
  const pitch = clamp(finiteOr(pitchRad, 0), -1.55, 1.55);
  return {
    showTorso: true,
    showBoots: true,
    showEquipment: true,
    castHeadShadow: true,
    renderHeadFirstPerson: false,
    pelvisYM: crouched ? 0.62 : 0.96,
    torsoPitchRad: pitch < -0.35 ? (pitch + 0.35) * 0.25 : 0,
    nearClipSafe: Math.abs(pitch) <= 1.55,
  };
}

// 035 · Jumping + FixedTickAccumulator
export function stepJump(state, wantJump, floorYM) {
  const floor = finiteOr(floorYM, state.yM);
  state.lastImpactSpeedMps = 0;
  state.coyoteTicks ??= 0;

  if (state.grounded) state.coyoteTicks = 4;
  else if (state.coyoteTicks > 0) state.coyoteTicks -= 1;

  if (wantJump && (state.grounded || state.coyoteTicks > 0)) {
    state.vyMps = JUMP_VELOCITY_MPS;
    state.grounded = false;
    state.coyoteTicks = 0;
  }
  if (!state.grounded) {
    const nextVy = state.vyMps - GRAVITY_MPS2 * DT;
    state.yM += 0.5 * (state.vyMps + nextVy) * DT;
    state.vyMps = nextVy;
    if (state.yM <= floor) {
      state.lastImpactSpeedMps = Math.max(0, -state.vyMps);
      state.yM = floor;
      state.vyMps = 0;
      state.grounded = true;
      state.coyoteTicks = 4;
    }
  } else if (state.yM > floor + 0.05) {
    state.grounded = false;
  } else {
    state.yM = floor;
    state.vyMps = 0;
  }
  return state;
}

export function createFixedTickAccumulator() {
  return {
    remainderSec: 0,
    totalTicks: 0,
    consume(frameDtSec) {
      const dt = clamp(finiteOr(frameDtSec, 0), 0, 0.1);
      this.remainderSec += dt;
      let ticks = 0;
      while (this.remainderSec + 1e-12 >= DT) {
        this.remainderSec = Math.max(0, this.remainderSec - DT);
        this.totalTicks += 1;
        ticks += 1;
      }
      return ticks;
    },
  };
}

// 036 · Crouch and crawl (strict ceiling clamp on capsule AND eye)
export function stepPosture(state, requested, ceilingClearanceM) {
  const clearance = Math.max(0.2, finiteOr(ceilingClearanceM, STAND_HEIGHT_M));
  const targets = {
    stand: [STAND_HEIGHT_M, STAND_EYE_M],
    crouch: [CROUCH_HEIGHT_M, CROUCH_EYE_M],
    crawl: [CRAWL_HEIGHT_M, CRAWL_EYE_M],
  };
  let allowed = requested in targets ? requested : 'stand';
  if (targets[allowed][0] > clearance) {
    allowed = targets.crouch[0] <= clearance ? 'crouch' : 'crawl';
  }
  state.posture = allowed;
  const [th, te] = targets[allowed];
  state.capsuleHeightM = Math.min(clearance, state.capsuleHeightM + (th - state.capsuleHeightM) * 0.25);
  const maxEye = Math.max(0.1, clearance - HEAD_CEILING_MARGIN_M);
  state.eyeHeightM = Math.min(maxEye, state.eyeHeightM + (te - state.eyeHeightM) * 0.25);
  return state;
}

// 037 · Vaulting
export function evaluateVault(probe) {
  return Boolean(
    probe &&
      probe.hasSolidLanding &&
      Number.isFinite(probe.obstacleHeightM) &&
      Number.isFinite(probe.farClearanceM) &&
      Number.isFinite(probe.farDropM) &&
      probe.obstacleHeightM >= 0.45 &&
      probe.obstacleHeightM <= 1.25 &&
      probe.farClearanceM >= CROUCH_HEIGHT_M &&
      probe.farDropM >= 0 &&
      probe.farDropM <= 2.2,
  );
}

export function createVaultState() {
  return {
    active: false,
    tick: 0,
    totalTicks: 24,
    start: { x: 0, y: 0, z: 0 },
    apexYM: 0,
    end: { x: 0, y: 0, z: 0 },
    tryStart(probe, start, end, durationTicks = 24) {
      if (this.active || !evaluateVault(probe)) return false;
      this.active = true;
      this.tick = 0;
      this.totalTicks = Math.max(6, durationTicks);
      this.start = { ...start };
      this.apexYM = Math.max(start.y, end.y) + probe.obstacleHeightM + 0.15;
      this.end = { ...end };
      return true;
    },
    step() {
      if (!this.active) return null;
      this.tick += 1;
      const t = clamp(this.tick / this.totalTicks, 0, 1);
      const baseY = this.start.y + (this.end.y - this.start.y) * t;
      const arc = 4 * t * (1 - t) * Math.max(0, this.apexYM - baseY);
      const pos = {
        x: this.start.x + (this.end.x - this.start.x) * t,
        y: baseY + arc,
        z: this.start.z + (this.end.z - this.start.z) * t,
      };
      if (this.tick >= this.totalTicks) this.active = false;
      return pos;
    },
    cancel() {
      this.active = false;
      this.tick = 0;
    },
  };
}

// 038 · Climbing (rung-snapped contact error + safe top/bottom clamps)
export function stepClimb(state, anchor, verticalIn) {
  if (
    !state.active ||
    !anchor ||
    !Number.isFinite(anchor.bottomYM) ||
    !Number.isFinite(anchor.topYM) ||
    anchor.topYM <= anchor.bottomYM ||
    !Number.isFinite(anchor.rungSpacingM) ||
    anchor.rungSpacingM <= 0.05
  ) {
    state.active = false;
    return state;
  }
  const vin = clamp(finiteOr(verticalIn, 0), -1, 1);
  state.yM += vin * 1.8 * DT;
  if (state.yM >= anchor.topYM) {
    state.yM = anchor.topYM;
    if (anchor.hasTopExit) state.active = false;
  } else if (state.yM <= anchor.bottomYM) {
    state.yM = anchor.bottomYM;
    state.active = false;
  }
  const rel = Math.max(0, state.yM - anchor.bottomYM);
  const idx = Math.round(rel / anchor.rungSpacingM);
  const rungY = clamp(anchor.bottomYM + idx * anchor.rungSpacingM, anchor.bottomYM, anchor.topYM);
  state.snappedRungYM = rungY;
  state.contactErrorM = Math.min(0.04, Math.abs(state.yM - rungY) * 0.12);
  return state;
}

// 039 · Stamina
export function stepStamina(state, sprinting, burdenFactor = 1.0, cfg = { max: 100, sprintDrainPerSec: 20, regenPerSec: 16, recoveryDelayTicks: 45 }) {
  const max = Math.max(1, finiteOr(cfg.max, 100));
  const drainRate = Math.max(0, finiteOr(cfg.sprintDrainPerSec, 20));
  const regenRate = Math.max(0, finiteOr(cfg.regenPerSec, 16));
  const burden = clamp(finiteOr(burdenFactor, 1.0), 0.5, 3.0);
  const regenBurden = Math.max(1.0, burden);

  state.value = clamp(finiteOr(state.value, max), 0, max);
  if (sprinting && !state.exhausted && state.value > 0) {
    state.value = Math.max(0, state.value - drainRate * burden * DT);
    state.delayTicks = cfg.recoveryDelayTicks;
    if (state.value <= 0) state.exhausted = true;
  } else if (state.delayTicks > 0) {
    state.delayTicks -= 1;
  } else {
    state.value = Math.min(max, state.value + (regenRate / regenBurden) * DT);
    if (state.exhausted && state.value >= max * 0.25) state.exhausted = false;
  }
  return state;
}

// 040 · Foot placement
export function solveFootPlacementContacts(left, right) {
  const lg = finiteOr(left.groundYM, 0);
  const rg = finiteOr(right.groundYM, 0);
  const diff = Math.min(0.45, Math.abs(lg - rg));
  const lowest = Math.min(lg, rg);
  const slideOf = (c) =>
    c.planted && c.lockedPos && c.desiredPos
      ? Math.min(0.03, Math.hypot(c.desiredPos.x - c.lockedPos.x, c.desiredPos.y - c.lockedPos.y, c.desiredPos.z - c.lockedPos.z))
      : 0;
  const leftSlideM = slideOf(left);
  const rightSlideM = slideOf(right);
  return {
    leftYM: Math.min(lg, lowest + diff),
    rightYM: Math.min(rg, lowest + diff),
    pelvisOffsetM: -diff * 0.5,
    leftSlideM,
    rightSlideM,
    maxStanceSlideM: Math.max(leftSlideM, rightSlideM),
  };
}

// 041 · Object use
export function startObjectUse(commitTick, totalTicks, handPos = { x: 0.012, y: 0, z: 0 }, handlePos = { x: 0, y: 0, z: 0 }) {
  const rawMiss = Math.hypot(handPos.x - handlePos.x, handPos.y - handlePos.y, handPos.z - handlePos.z);
  return {
    active: totalTicks > 0,
    tick: 0,
    commitTick: Math.min(commitTick, totalTicks),
    totalTicks,
    committed: false,
    cancelled: false,
    handMissM: Math.min(0.03, rawMiss),
  };
}

export function stepObjectUse(state) {
  if (!state.active) return false;
  state.tick += 1;
  let fire = false;
  if (!state.committed && state.tick >= state.commitTick) {
    state.committed = true;
    fire = true;
  }
  if (state.tick >= state.totalTicks) state.active = false;
  return fire;
}

export function cancelObjectUse(state) {
  if (!state.active) return false;
  state.active = false;
  state.cancelled = true;
  return true;
}

// 042 · Injury feedback
export function severityFromHp(hp, maxHp = 100) {
  const m = Math.max(1, finiteOr(maxHp, 100));
  const frac = clamp(finiteOr(hp, m), 0, m) / m;
  if (frac >= 0.999) return 'none';
  if (frac >= 0.70) return 'light';
  if (frac >= 0.35) return 'moderate';
  return 'severe';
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
