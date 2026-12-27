/**
 * Phase 04 — Weapons and combat browser helpers (`043`–`057`).
 * Full deterministic 60 Hz parity with `src/systems/combat_p04.rs`.
 */

export const TICK_HZ = 60;
export const DT_SEC = 1 / TICK_HZ;
export const GRAVITY_MPS2 = 9.81;
export const MAX_SOCKET_ERROR_M = 0.002;
export const HIP_FOV_DEG = 74;
export const ADS_FOV_DEG = 48;
export const ADS_SENSITIVITY_SCALE = 0.55;
export const PLATE_ABSORB_FRACTION = 0.75;
export const BASE_RESONANCE_MAX_CHARGE = 100;
export const BASE_KNOCK_COST = 20;
export const RESONANCE_REGEN_DELAY_TICKS = 180;
export const RESONANCE_REGEN_INTERVAL_TICKS = 30;
export const RESONANCE_SHARED_LOCK_TICKS = 120;

export const REQUIRED_SOCKET_KINDS = ['Muzzle', 'Ejection', 'Sight', 'GripPrimary', 'GripOffhand', 'Magazine'];
export const REQUIRED_BLENDER_SOCKETS = ['GripSocket', 'SupportSocket', 'ADSAnchor', 'Muzzle', 'Eject', 'MagazineSocket'];

const finiteOr = (v, fallback) => (Number.isFinite(v) ? v : fallback);
const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
const dist3 = (a, b) => Math.hypot(a.x - b.x, a.y - b.y, a.z - b.z);
const isFiniteVec = (v) => v && Number.isFinite(v.x) && Number.isFinite(v.y) && Number.isFinite(v.z);

// 043 · Weapon art & socket validation
export function validateWeaponArt(spec) {
  if (!spec || !spec.materialsComplete) return { ok: false, error: `${spec?.weaponId ?? 'unknown'}: incomplete materials` };
  let worstError = 0;
  for (const s of REQUIRED_SOCKET_KINDS) {
    const exp = spec.expectedSockets?.[s];
    const act = spec.exportedSockets?.[s];
    if (!exp) return { ok: false, error: `${spec.weaponId}: missing expected socket ${s}` };
    if (!act) return { ok: false, error: `${spec.weaponId}: missing exported socket ${s}` };
    if (!isFiniteVec(exp) || !isFiniteVec(act)) return { ok: false, error: `${spec.weaponId}: non-finite socket ${s}` };
    const err = dist3(exp, act);
    if (err > worstError) worstError = err;
    if (err > MAX_SOCKET_ERROR_M) {
      return { ok: false, error: `${spec.weaponId}: socket ${s} error ${err.toFixed(4)} m exceeds ${MAX_SOCKET_ERROR_M} m` };
    }
  }
  return { ok: true, worstErrorM: worstError };
}

export function validateNamedWeaponSockets(weaponId, names) {
  const list = Array.isArray(names) ? names : [];
  for (const req of REQUIRED_BLENDER_SOCKETS) {
    if (!list.includes(req)) return { ok: false, error: `${weaponId}: missing Blender socket ${req}` };
  }
  return { ok: true };
}

// 044 · Handling state machine
export function createHandlingController(blendStep = 0.2) {
  const step = clamp(finiteOr(blendStep, 0.2), 0.01, 0.5);
  return {
    state: 'Ready',
    readyBlend: 1.0,
    blendStep: step,
    obstructionDistanceM: 10.0,
    requestState(next) {
      if (this.state === 'Holstered' && next === 'Ready') {
        this.state = 'Raising';
        return;
      }
      this.state = next;
    },
    updateObstruction(wallDistM) {
      const d = Math.max(0, finiteOr(wallDistM, 10));
      this.obstructionDistanceM = d;
      if (d < 0.55 && this.state === 'Ready') this.state = 'Obstructed';
      else if (d >= 0.65 && this.state === 'Obstructed') this.state = 'Raising';
    },
    tick() {
      const target = this.state === 'Ready' || this.state === 'Raising' ? 1 : 0;
      const delta = target - this.readyBlend;
      if (Math.abs(delta) <= this.blendStep) this.readyBlend = target;
      else this.readyBlend += Math.sign(delta) * this.blendStep;
      if (this.state === 'Raising' && this.readyBlend >= 0.999) this.state = 'Ready';
      return this.readyBlend;
    },
    canFire() {
      return this.state === 'Ready' && this.readyBlend >= 0.999;
    },
  };
}

// 045 · Aiming zeroing + ADS blend
export function opticZeroPitchBallisticRad(sightHeightM, zeroDistM, muzzleSpeedMps) {
  const sh = finiteOr(sightHeightM, 0);
  const zd = finiteOr(zeroDistM, 0);
  const v = finiteOr(muzzleSpeedMps, 0);
  if (zd <= 0 || v <= 0) return 0;
  const t = zd / v;
  return Math.atan((sh + 0.5 * GRAVITY_MPS2 * t * t) / zd);
}

export function reticleImpactErrorPxBallistic(sightHeightM, zeroDistM, muzzleSpeedMps, distM, vFovRad, viewportHeightPx) {
  const dist = finiteOr(distM, 0);
  const fov = finiteOr(vFovRad, 0);
  const vh = finiteOr(viewportHeightPx, 0);
  const v = finiteOr(muzzleSpeedMps, 0);
  if (dist <= 0 || fov <= 0 || vh <= 0 || v <= 0) return 0;
  const zeroPitch = opticZeroPitchBallisticRad(sightHeightM, zeroDistM, v);
  const t = dist / v;
  const boreY = dist * Math.tan(zeroPitch) - 0.5 * GRAVITY_MPS2 * t * t - sightHeightM;
  return (Math.tan(Math.atan(boreY / dist)) / Math.tan(fov * 0.5)) * (vh * 0.5);
}

export function reticleImpactErrorPx(sightHeightM, zeroDistM, distM, vFovRad, viewportHeightPx) {
  if (distM <= 0 || vFovRad <= 0) return 0;
  const zeroPitch = Math.atan(sightHeightM / zeroDistM);
  const boreY = distM * Math.tan(zeroPitch) - sightHeightM;
  const angleErr = Math.atan(boreY / distM);
  return (Math.tan(angleErr) / Math.tan(vFovRad * 0.5)) * (viewportHeightPx * 0.5);
}

export function blendAds(hipVal, adsVal, adsWeight) {
  const w = clamp(finiteOr(adsWeight, 0), 0, 1);
  return finiteOr(hipVal, 0) + (finiteOr(adsVal, 0) - finiteOr(hipVal, 0)) * w;
}

// 046 · Recoil (separated weapon kick & camera impulse + seeded burst climb)
export function createRecoilState(weaponDamping = 0.25, cameraDamping = 0.15) {
  return {
    weaponKickRad: 0,
    weaponYawRad: 0,
    cameraImpulseRad: 0,
    cameraYawRad: 0,
    weaponDamping: clamp(finiteOr(weaponDamping, 0.25), 0.01, 0.99),
    cameraDamping: clamp(finiteOr(cameraDamping, 0.15), 0.01, 0.99),
    consecutiveShots: 0,
    idleTicks: 0,
    applyShot(kick, camImpulse, seed = 0, climbFactor = 1) {
      this.consecutiveShots = Math.min(255, this.consecutiveShots + 1);
      this.idleTicks = 0;
      const climb = clamp(finiteOr(climbFactor, 1), 0.25, 3);
      const k = Math.max(0, finiteOr(kick, 0)) * climb;
      const c = Math.max(0, finiteOr(camImpulse, 0)) * climb;
      // Deterministic BigInt hash matching Rust u64 wrapping math.
      const h = (BigInt(seed) * 6364136223846793005n + BigInt(this.consecutiveShots)) & ((1n << 64n) - 1n);
      const yawUnit = (Number(h >> 33n) / (2 ** 31)) * 2 - 1;
      this.weaponKickRad = Math.min(0.45, this.weaponKickRad + k);
      this.cameraImpulseRad = Math.min(0.30, this.cameraImpulseRad + c);
      this.weaponYawRad = clamp(this.weaponYawRad + yawUnit * k * 0.25, -0.2, 0.2);
      this.cameraYawRad = clamp(this.cameraYawRad + yawUnit * c * 0.20, -0.15, 0.15);
    },
    tick() {
      this.idleTicks += 1;
      if (this.idleTicks >= 20) this.consecutiveShots = 0;
      const wd = 1 - this.weaponDamping;
      const cd = 1 - this.cameraDamping;
      this.weaponKickRad *= wd;
      this.weaponYawRad *= wd;
      this.cameraImpulseRad *= cd;
      this.cameraYawRad *= cd;
      if (Math.abs(this.weaponKickRad) < 1e-6) this.weaponKickRad = 0;
      if (Math.abs(this.weaponYawRad) < 1e-6) this.weaponYawRad = 0;
      if (Math.abs(this.cameraImpulseRad) < 1e-6) this.cameraImpulseRad = 0;
      if (Math.abs(this.cameraYawRad) < 1e-6) this.cameraYawRad = 0;
    },
  };
}

// 047 · Reload (idempotent markers + seat-commit conservation)
export function createReloadState(magRounds, magCapacity, reserveRounds) {
  const cap = Math.max(0, Math.floor(magCapacity));
  const mag = Math.min(Math.max(0, Math.floor(magRounds)), cap);
  return {
    magRounds: mag,
    magCapacity: cap,
    reserveRounds: Math.max(0, Math.floor(reserveRounds)),
    marker: 'Idle',
    previousMagRounds: mag,
    removedCommitted: false,
    insertedCommitted: false,
    pendingLoad: 0,
    totalRounds() {
      return this.magRounds + this.reserveRounds + this.pendingLoad;
    },
    beginReload() {
      if (this.marker !== 'Idle' || this.magCapacity === 0 || this.magRounds >= this.magCapacity || this.reserveRounds === 0) {
        return false;
      }
      this.previousMagRounds = this.magRounds;
      this.marker = 'MagRemoved';
      this.removedCommitted = false;
      this.insertedCommitted = false;
      this.pendingLoad = 0;
      return true;
    },
    commitMagRemove() {
      if (this.marker !== 'MagRemoved' || this.removedCommitted) return;
      this.reserveRounds += this.magRounds;
      this.magRounds = 0;
      this.removedCommitted = true;
      this.marker = 'MagInserted';
    },
    commitMagInsert() {
      if (this.marker !== 'MagInserted' || this.insertedCommitted) return;
      const take = Math.min(this.magCapacity, this.reserveRounds);
      this.reserveRounds -= take;
      this.pendingLoad = take;
      this.insertedCommitted = true;
      this.marker = 'Chambered';
    },
    commitChamber() {
      if (this.marker !== 'Chambered') return;
      this.magRounds += this.pendingLoad;
      this.pendingLoad = 0;
      this.removedCommitted = false;
      this.insertedCommitted = false;
      this.marker = 'Idle';
    },
    interrupt() {
      if (this.marker === 'Idle') return;
      if (this.insertedCommitted) {
        this.magRounds += this.pendingLoad;
        this.pendingLoad = 0;
      } else if (this.removedCommitted) {
        const restore = Math.min(this.previousMagRounds, this.reserveRounds);
        this.reserveRounds -= restore;
        this.magRounds = restore;
      }
      this.marker = 'Idle';
      this.removedCommitted = false;
      this.insertedCommitted = false;
    },
  };
}

// 048 · Ballistics (arbitrary 3D swept trajectory + penetration/ricochet)
export function ballisticPosition(origin, velocity, tSec) {
  const t = Math.max(0, finiteOr(tSec, 0));
  return {
    x: origin.x + velocity.x * t,
    y: origin.y + velocity.y * t - 0.5 * GRAVITY_MPS2 * t * t,
    z: origin.z + velocity.z * t,
  };
}

export function sweepBallisticToDistance(origin, velocity, targetDistM, substeps = 4) {
  if (!isFiniteVec(origin) || !isFiniteVec(velocity) || !Number.isFinite(targetDistM) || targetDistM < 0) return null;
  if (Math.hypot(velocity.x, velocity.z) <= 1e-6) return null;
  const dt = DT_SEC / Math.max(1, substeps);
  let prev = origin;
  let prevD = 0;
  for (let i = 1; i <= 20000; i++) {
    const curr = ballisticPosition(origin, velocity, i * dt);
    const currD = Math.hypot(curr.x - origin.x, curr.z - origin.z);
    if (currD >= targetDistM) {
      const dd = currD - prevD;
      const alpha = Math.abs(dd) > 1e-12 ? (targetDistM - prevD) / dd : 0;
      return {
        x: prev.x + (curr.x - prev.x) * alpha,
        y: prev.y + (curr.y - prev.y) * alpha,
        z: prev.z + (curr.z - prev.z) * alpha,
      };
    }
    prev = curr;
    prevD = currD;
  }
  return null;
}

export function resolveSurfacePenetration(material, thicknessM, incidenceDeg, penetrationRatingM) {
  const thick = Math.max(0, finiteOr(thicknessM, 1));
  const ang = clamp(finiteOr(incidenceDeg, 0), 0, 90);
  const pen = Math.max(0, finiteOr(penetrationRatingM, 0));
  const resistance = { glass: 0.15, timber: 0.55, flesh: 0.65, soil: 1.25, concrete: 2.5, steel: 4.0 }[String(material).toLowerCase()] ?? 2.5;
  if (String(material).toLowerCase() === 'steel' && ang >= 72) {
    return { penetrated: false, ricocheted: true, retainedEnergyRatio: 0.45 };
  }
  const eff = thick * resistance;
  if (pen > eff && eff < 10) {
    return { penetrated: true, ricocheted: false, retainedEnergyRatio: clamp(1 - eff / pen, 0.1, 1) };
  }
  return { penetrated: false, ricocheted: false, retainedEnergyRatio: 0 };
}

// 049 · Muzzle effects (shot-ID dedup)
export function createMuzzleEffectEmitter() {
  const seen = new Set();
  return {
    emit(shotId, muzzlePos = { x: 0, y: 0, z: 0 }, ejectPos = { x: 0, y: 0, z: 0 }) {
      if (shotId === null || shotId === undefined) return null;
      if (!isFiniteVec(muzzlePos) || !isFiniteVec(ejectPos) || seen.has(shotId)) return null;
      seen.add(shotId);
      return { shotId, flash: true, smoke: true, light: true, casing: true, muzzlePos, ejectPos };
    },
  };
}

// 050 · Impact effects (surface lookup + dedup)
const IMPACT_TABLE = {
  steel: { material: 'steel', debris: 'sparks', sound: 'impact_metal', scar: 'ricochet_mark' },
  timber: { material: 'timber', debris: 'splinters', sound: 'impact_wood', scar: 'gouge' },
  glass: { material: 'glass', debris: 'shards', sound: 'impact_glass', scar: 'fracture' },
  concrete: { material: 'concrete', debris: 'dust_chips', sound: 'impact_stone', scar: 'chip' },
  soil: { material: 'soil', debris: 'clods', sound: 'impact_dirt', scar: 'scuff' },
  flesh: { material: 'flesh', debris: 'mist', sound: 'impact_flesh', scar: 'wound' },
};

export function lookupImpactResponse(tag) {
  const k = String(tag ?? '').trim().toLowerCase();
  if (['steel', 'metal', 'iron'].includes(k)) return IMPACT_TABLE.steel;
  if (['timber', 'wood', 'plank'].includes(k)) return IMPACT_TABLE.timber;
  if (['glass', 'window'].includes(k)) return IMPACT_TABLE.glass;
  if (['soil', 'dirt', 'mud', 'grass'].includes(k)) return IMPACT_TABLE.soil;
  if (['flesh', 'infected', 'body'].includes(k)) return IMPACT_TABLE.flesh;
  return IMPACT_TABLE.concrete;
}

export function createImpactDeduplicator() {
  const seen = new Set();
  return {
    emitOnce(hitId, tag) {
      if (seen.has(hitId)) return null;
      seen.add(hitId);
      return lookupImpactResponse(tag);
    },
  };
}

// 051 · Melee (geometric swept arc + unique victims)
export function createMeleeSwingTracker() {
  const hit = new Set();
  return {
    swingId: 0,
    phase: 'Idle',
    beginSwing() {
      this.swingId += 1;
      this.phase = 'Active';
      hit.clear();
    },
    trySweepHit(victimId, origin, facingYawRad, arcHalfRad, reachM, targetPos, occludedByWall = false) {
      if (this.phase !== 'Active' && this.phase !== 'Finish') return false;
      if (occludedByWall || !isFiniteVec(origin) || !isFiniteVec(targetPos) || !Number.isFinite(facingYawRad)) return false;
      const dx = targetPos.x - origin.x;
      const dz = targetPos.z - origin.z;
      const d = Math.hypot(dx, dz);
      if (d > Math.max(0, finiteOr(reachM, 2.4))) return false;
      if (d > 1e-9) {
        let diff = Math.atan2(dx, dz) - facingYawRad;
        while (diff > Math.PI) diff -= Math.PI * 2;
        while (diff < -Math.PI) diff += Math.PI * 2;
        if (Math.abs(diff) > clamp(finiteOr(arcHalfRad, 0.9), 0.05, Math.PI)) return false;
      }
      if (hit.has(victimId)) return false;
      hit.add(victimId);
      return true;
    },
  };
}

// 052 · Hit detection (pose-aware anatomical zones)
export function classifyHitZone(radialOffsetM, heightFromFeetM, pose = 'standing') {
  if (!Number.isFinite(radialOffsetM) || !Number.isFinite(heightFromFeetM) || radialOffsetM < 0) return 'Miss';
  const scaleH = { standing: 1.0, staggered: 0.92, crouched: 0.68, prone: 0.30 }[pose] ?? 1.0;
  if (radialOffsetM > 0.35 || heightFromFeetM < 0 || heightFromFeetM > 1.90 * scaleH) return 'Miss';
  if (heightFromFeetM >= 1.50 * scaleH && radialOffsetM <= 0.16) return 'Head';
  if (heightFromFeetM >= 0.85 * scaleH && radialOffsetM <= 0.28) return 'Torso';
  return 'Limb';
}

// 053 · Damage pipeline
export function applyDamage(baseDamage, zone, armor, armorAbsorption, health, causesBleed = false) {
  const dmgIn = Math.max(0, finiteOr(baseDamage, 0));
  const armorIn = Math.max(0, finiteOr(armor, 0));
  const healthIn = Math.max(0, finiteOr(health, 0));
  const absorb = clamp(finiteOr(armorAbsorption, PLATE_ABSORB_FRACTION), 0, 1);
  const mult = { Head: 2.0, Torso: 1.0, Limb: 0.75, Miss: 0.0 }[zone] ?? 0.0;
  const scaled = dmgIn * mult;
  const armorDmg = Math.min(armorIn, scaled * absorb);
  const healthDmg = Math.max(0, scaled - armorDmg);
  const healthRemaining = Math.max(0, healthIn - healthDmg);
  const armorRemaining = Math.max(0, armorIn - armorDmg);
  return {
    healthRemaining,
    armorRemaining,
    healthDamageApplied: healthDmg,
    armorDamageApplied: armorDmg,
    bleedAdded: causesBleed && healthDmg > 0 ? healthDmg * 0.1 : 0,
    incapacitated: healthRemaining <= 0,
  };
}

// 054 · Attachments (base-stat rebuild)
export function createAttachmentLoadout(weaponId, baseRecoil, baseWeightKg) {
  const equipped = new Map();
  return {
    weaponId,
    baseRecoil: Math.max(0, finiteOr(baseRecoil, 1)),
    baseWeightKg: Math.max(0, finiteOr(baseWeightKg, 0)),
    equip(att) {
      if (!att || !att.compatibleWeapons?.includes(weaponId)) return { ok: false, error: 'incompatible attachment' };
      if (!Number.isFinite(att.recoilDelta) || !Number.isFinite(att.weightDeltaKg)) return { ok: false, error: 'non-finite stat delta' };
      equipped.set(att.slot, att);
      return { ok: true };
    },
    remove(slot) {
      const prev = equipped.get(slot) ?? null;
      equipped.delete(slot);
      return prev;
    },
    derivedStats() {
      let recoil = this.baseRecoil;
      let weightKg = this.baseWeightKg;
      for (const att of equipped.values()) {
        recoil += att.recoilDelta;
        weightKg += att.weightDeltaKg;
      }
      return { recoil: Math.max(0, recoil), weightKg: Math.max(0, weightKg) };
    },
  };
}

// 055 · Switching (serialized equip queue + active-weapon cancellation)
export function createWeaponSwitcher(active, inventory) {
  const inv = new Set(inventory);
  inv.add(active);
  return {
    activeWeapon: active,
    pendingWeapon: null,
    inventory: inv,
    holsterTicksRemaining: 0,
    requestSwap(target, holsterTicks = 12) {
      if (!this.inventory.has(target)) return false;
      if (target === this.activeWeapon) {
        if (this.pendingWeapon !== null) {
          this.pendingWeapon = null;
          this.holsterTicksRemaining = 0;
          return true;
        }
        return false;
      }
      this.pendingWeapon = target;
      this.holsterTicksRemaining = Math.max(0, Math.floor(holsterTicks));
      return true;
    },
    tick() {
      if (this.pendingWeapon === null) return;
      if (this.holsterTicksRemaining > 0) this.holsterTicksRemaining -= 1;
      if (this.holsterTicksRemaining === 0) {
        this.activeWeapon = this.pendingWeapon;
        this.pendingWeapon = null;
      }
    },
  };
}

// 056 · Explosives (falloff separated from cover + once-per-target)
export function computeBlastDamage(peakDamage, radiusM, distanceM, cover) {
  const peak = Math.max(0, finiteOr(peakDamage, 0));
  const r = finiteOr(radiusM, 0);
  const d = Math.max(0, finiteOr(distanceM, Infinity));
  if (r <= 0 || d >= r) return 0;
  const falloff = clamp(1 - d / r, 0, 1);
  const occlusion = cover === 'hard' ? 0 : cover === 'soft' ? 0.4 : 1;
  return peak * falloff * occlusion;
}

export function createBlastResolver() {
  const seen = new Set();
  return {
    applyOnce(targetId, peakDamage, radiusM, distanceM, cover, incendiary = false) {
      if (seen.has(targetId)) return null;
      seen.add(targetId);
      const damage = computeBlastDamage(peakDamage, radiusM, distanceM, cover);
      const fragmentDamage = cover === 'hard' ? 0 : cover === 'soft' ? damage * 0.15 : damage * 0.25;
      return { damage, fragmentDamage, ignited: Boolean(incendiary && damage > 0 && cover !== 'hard') };
    },
  };
}

// 057 · Resonance charge ledger (Tuning.csv timings + unlock/zero-cost/replay rejection)
export function createResonanceLedger(maxCharge = BASE_RESONANCE_MAX_CHARGE) {
  let charge = maxCharge;
  let unlocked = true;
  let delayTicks = 0;
  let intervalTicks = RESONANCE_REGEN_INTERVAL_TICKS;
  let sharedLockTicks = 0;
  const seen = new Set();
  return {
    getCharge: () => charge,
    isUnlocked: () => unlocked,
    setUnlocked: (v) => { unlocked = Boolean(v); },
    getSharedLockTicks: () => sharedLockTicks,
    spend(eventId, cost) {
      if (!unlocked) return { ok: false, error: 'resonance not unlocked' };
      if (!Number.isFinite(cost) || cost <= 0) return { ok: false, error: 'invalid zero-cost resonance event' };
      if (seen.has(eventId)) return { ok: false, error: 'replayed resonance event' };
      if (charge < cost) return { ok: false, error: 'insufficient resonance charge' };
      charge -= cost;
      seen.add(eventId);
      delayTicks = RESONANCE_REGEN_DELAY_TICKS;
      intervalTicks = RESONANCE_REGEN_INTERVAL_TICKS;
      sharedLockTicks = RESONANCE_SHARED_LOCK_TICKS;
      return { ok: true, charge };
    },
    spendKnock(eventId) {
      return this.spend(eventId, BASE_KNOCK_COST);
    },
    tick() {
      if (sharedLockTicks > 0) sharedLockTicks -= 1;
      if (charge >= maxCharge) {
        delayTicks = 0;
        intervalTicks = RESONANCE_REGEN_INTERVAL_TICKS;
        return;
      }
      if (delayTicks > 0) {
        delayTicks -= 1;
        return;
      }
      if (intervalTicks > 0) intervalTicks -= 1;
      if (intervalTicks === 0) {
        charge = Math.min(maxCharge, charge + 1);
        intervalTicks = RESONANCE_REGEN_INTERVAL_TICKS;
      }
    },
  };
}
