/**
 * Phase 04 — Weapons and combat browser helpers (`043`–`057`).
 * Mirrors deterministic 60 Hz logic from `src/systems/combat_p04.rs`.
 */

export const TICK_HZ = 60;
export const DT_SEC = 1 / TICK_HZ;
export const GRAVITY_MPS2 = 9.81;
export const MAX_SOCKET_ERROR_M = 0.002;
export const BASE_RESONANCE_MAX_CHARGE = 100;
export const BASE_KNOCK_COST = 20;

export function reticleImpactErrorPx(sightHeightM, zeroDistM, distM, vFovRad, viewportHeightPx) {
  if (distM <= 0 || vFovRad <= 0) return 0;
  const zeroPitch = Math.atan(sightHeightM / zeroDistM);
  const boreY = distM * Math.tan(zeroPitch) - sightHeightM;
  const angleErr = Math.atan(boreY / distM);
  const ndc = Math.tan(angleErr) / Math.tan(vFovRad * 0.5);
  return ndc * (viewportHeightPx * 0.5);
}

export function ballisticPosition(origin, velocity, tSec) {
  return {
    x: origin.x + velocity.x * tSec,
    y: origin.y + velocity.y * tSec - 0.5 * GRAVITY_MPS2 * tSec * tSec,
    z: origin.z + velocity.z * tSec,
  };
}

export function computeBlastDamage(peakDamage, radiusM, distanceM, cover) {
  if (radiusM <= 0 || distanceM >= radiusM) return 0;
  const falloff = Math.max(0, Math.min(1, 1 - Math.max(0, distanceM) / radiusM));
  const occlusion = cover === "hard" ? 0 : cover === "soft" ? 0.4 : 1;
  return Math.max(0, peakDamage) * falloff * occlusion;
}

export function createResonanceLedger(maxCharge = BASE_RESONANCE_MAX_CHARGE) {
  let charge = maxCharge;
  const seen = new Set();
  return {
    getCharge: () => charge,
    spend(eventId, cost) {
      if (seen.has(eventId)) return { ok: false, error: "replayed resonance event" };
      if (charge < cost) return { ok: false, error: "insufficient resonance charge" };
      charge -= cost;
      seen.add(eventId);
      return { ok: true, charge };
    },
    spendKnock(eventId) {
      return this.spend(eventId, BASE_KNOCK_COST);
    },
  };
}
