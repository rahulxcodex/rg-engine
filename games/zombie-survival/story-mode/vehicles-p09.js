/**
 * Phase 09 · Vehicles & Survival browser mirror (`095`–`103` and `114`–`124`).
 * Pure deterministic helpers matching `src/systems/vehicles_survival_p09.rs`.
 */

export const SURFACE_RESPONSE = Object.freeze({
  dry_asphalt: Object.freeze({ mu: 0.90, drag: 0.14, sinkM: 0.0, brakingRatio: 1.0 }),
  wet_asphalt: Object.freeze({ mu: 0.70, drag: 0.18, sinkM: 0.0, brakingRatio: 0.90 / 0.70 }),
  gravel: Object.freeze({ mu: 0.62, drag: 0.28, sinkM: 0.02, brakingRatio: 0.90 / 0.62 }),
  mud: Object.freeze({ mu: 0.45, drag: 0.55, sinkM: 0.08, brakingRatio: 0.90 / 0.45 }),
  water: Object.freeze({ mu: 0.38, drag: 0.75, sinkM: 0.14, brakingRatio: 0.90 / 0.38 }),
});

export function deriveVehicleLights({ batteryPresent, engineOn, input, speedMps = 0 }) {
  if (!batteryPresent) {
    return {
      headlamps: false,
      highBeam: false,
      brakeLights: false,
      reverseLights: false,
      leftIndicator: false,
      rightIndicator: false,
      dashboardLit: false,
    };
  }
  return {
    headlamps: Boolean(input.headlights),
    highBeam: Boolean(input.headlights && input.highBeam),
    brakeLights: Number(input.brake || 0) > 0.05,
    reverseLights: Boolean(input.reverse && speedMps <= 0.05),
    leftIndicator: Boolean(input.leftIndicator || input.hazards),
    rightIndicator: Boolean(input.rightIndicator || input.hazards),
    dashboardLit: Boolean(engineOn || input.headlights),
  };
}

export function createVehicleAudioSmoother() {
  return {
    smoothedRpm: 850,
    lastGear: 1,
    load01: 0,
    tyreSlip01: 0,
    crossfadeTicks: 0,
    update(targetRpm, gear, throttle, slip) {
      if (gear !== this.lastGear) {
        this.lastGear = gear;
        this.crossfadeTicks = 6;
      } else if (this.crossfadeTicks > 0) {
        this.crossfadeTicks -= 1;
      }
      const clamped = Math.max(700, Math.min(6500, targetRpm));
      this.smoothedRpm += (clamped - this.smoothedRpm) * 0.45;
      this.load01 = Math.max(0, Math.min(1, throttle));
      this.tyreSlip01 = Math.max(0, Math.min(1, slip));
      return this;
    },
  };
}

export const DIFFICULTY_TABLES = Object.freeze({
  assisted: Object.freeze({ enemyDamageMult: 0.70, resourceMult: 1.35, enemyHpMult: 0.85, preservesStoryFlags: true }),
  standard: Object.freeze({ enemyDamageMult: 1.00, resourceMult: 1.00, enemyHpMult: 1.00, preservesStoryFlags: true }),
  hard: Object.freeze({ enemyDamageMult: 1.40, resourceMult: 0.72, enemyHpMult: 1.25, preservesStoryFlags: true }),
});

export function stealthDetectionRate({ distanceM, crouched, light01, cover01, noiseDb }) {
  const stance = crouched ? 0.48 : 1.0;
  const vis = Math.max(0.1, Math.min(1.0, light01)) * (1 - Math.max(0, Math.min(0.85, cover01)));
  const distFactor = Math.min(1.5, 1 / (Math.max(1, distanceM) * 0.14 + 0.5));
  const noiseFactor = Math.max(0, Math.min(1.4, Math.max(0, noiseDb - 20) / 50));
  return Math.max(0, stance * vis * distFactor + noiseFactor * 0.55);
}
