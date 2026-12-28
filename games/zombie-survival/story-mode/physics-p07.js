// Phase 07 — Physics & interaction helpers mirrored at 60 Hz for the browser host.
// Pure deterministic state; never couples gameplay outcomes to display frame rate.

export const TICK_RATE_HZ = 60;
export const DT_S = 1 / TICK_RATE_HZ;
export const GRAVITY_MPS2 = 9.81;
export const WATER_DENSITY_KG_M3 = 1000;

export const MATERIALS = Object.freeze({
  concrete: Object.freeze({ density: 2400, friction: 0.65, restitution: 0.1, sleepSpeed: 0.03 }),
  wood: Object.freeze({ density: 650, friction: 0.5, restitution: 0.25, sleepSpeed: 0.03 }),
  steel: Object.freeze({ density: 7850, friction: 0.35, restitution: 0.35, sleepSpeed: 0.03 }),
  glass: Object.freeze({ density: 2500, friction: 0.25, restitution: 0.05, sleepSpeed: 0.03 }),
  mud: Object.freeze({ density: 1700, friction: 0.85, restitution: 0.02, sleepSpeed: 0.05 }),
  gravel: Object.freeze({ density: 1600, friction: 0.75, restitution: 0.08, sleepSpeed: 0.05 }),
  rubber: Object.freeze({ density: 1100, friction: 0.9, restitution: 0.75, sleepSpeed: 0.03 }),
});

/** Swept segment vs expanded AABB in metres. Returns { t, normal } or null. */
export function sweepAabb(aabb, start, end, radius = 0) {
  const dir = { x: end.x - start.x, y: end.y - start.y, z: end.z - start.z };
  let tMin = 0;
  let tMax = 1;
  let normal = { x: 0, y: 0, z: 0 };
  const axes = [
    ['x', start.x, dir.x, aabb.min.x - radius, aabb.max.x + radius],
    ['y', start.y, dir.y, aabb.min.y - radius, aabb.max.y + radius],
    ['z', start.z, dir.z, aabb.min.z - radius, aabb.max.z + radius],
  ];
  for (const [axis, o, d, bMin, bMax] of axes) {
    if (Math.abs(d) <= 1e-12) {
      if (o < bMin || o > bMax) return null;
    } else {
      let t1 = (bMin - o) / d;
      let t2 = (bMax - o) / d;
      let sign = -1;
      if (t1 > t2) {
        const tmp = t1;
        t1 = t2;
        t2 = tmp;
        sign = 1;
      }
      if (t1 > tMin) {
        tMin = t1;
        normal = { x: axis === 'x' ? sign : 0, y: axis === 'y' ? sign : 0, z: axis === 'z' ? sign : 0 };
      }
      tMax = Math.min(tMax, t2);
      if (tMin > tMax) return null;
    }
  }
  return { t: tMin, normal };
}

/** Tracks breakable accumulated damage and caps spawned debris count. */
export function createBreakable(id, material = 'wood', threshold = 50, maxDebris = 8) {
  return {
    id,
    material,
    threshold: Math.max(1, threshold),
    damage: 0,
    broken: false,
    colliderActive: true,
    debrisCount: 0,
    maxDebris,
  };
}

export function damageBreakable(obj, amount) {
  if (obj.broken || amount <= 0) return false;
  obj.damage += amount;
  if (obj.damage >= obj.threshold) {
    obj.broken = true;
    obj.colliderActive = false;
    obj.debrisCount = Math.min(obj.maxDebris, obj.material === 'glass' ? 12 : 8);
    return true;
  }
  return false;
}

/** One-shot splash & buoyancy helper (equilibrium within 5 cm). */
export function createBuoyantBody(y, heightM, densityKgM3) {
  return {
    y,
    vy: 0,
    heightM: Math.max(0.05, heightM),
    densityKgM3: Math.max(10, densityKgM3),
    submergedPrev: false,
    splashCount: 0,
  };
}

export function equilibriumWaterY(body, waterY) {
  const ratio = Math.max(0, Math.min(1, body.densityKgM3 / WATER_DENSITY_KG_M3));
  return waterY + (0.5 - ratio) * body.heightM;
}

export function stepBuoyantBody(body, waterY) {
  const bottom = body.y - body.heightM * 0.5;
  const submergedFrac = Math.max(0, Math.min(1, (waterY - bottom) / body.heightM));
  const netAccel = GRAVITY_MPS2 * (WATER_DENSITY_KG_M3 / body.densityKgM3) * submergedFrac - GRAVITY_MPS2;
  body.vy += netAccel * DT_S;
  if (submergedFrac > 0) body.vy *= 0.94;
  body.y += body.vy * DT_S;
  const nowSubmerged = submergedFrac > 0.02;
  const splash = nowSubmerged && !body.submergedPrev;
  if (splash) body.splashCount += 1;
  body.submergedPrev = nowSubmerged;
  return splash;
}

/** Vegetation bend and footprint decay. */
export function stepVegetationPatch(patch, actorPos) {
  const dx = patch.x - actorPos.x;
  const dz = patch.z - actorPos.z;
  const dist = Math.hypot(dx, dz);
  if (dist <= patch.radius) {
    const weight = Math.max(0, Math.min(1, 1 - dist / patch.radius));
    patch.bend = Math.max(patch.bend, weight);
    patch.footprint = Math.min(1, patch.footprint + weight * 0.5);
  } else {
    patch.bend = Math.max(0, patch.bend - 0.08);
    patch.footprint = Math.max(0, patch.footprint - 0.015);
  }
  return patch;
}

/** One-shot trap state machine (persists triggered before firing effect). */
export function createTrap(id) {
  return { id, state: 'armed', fireCount: 0 };
}

export function triggerTrap(trap) {
  if (trap.state !== 'armed') return false;
  trap.state = 'triggered';
  trap.fireCount += 1;
  return true;
}

export function disarmTrap(trap) {
  if (trap.state !== 'armed') return false;
  trap.state = 'disarmed';
  return true;
}

export function resetTrap(trap) {
  trap.state = 'armed';
  return trap;
}
