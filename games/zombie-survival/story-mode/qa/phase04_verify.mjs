import assert from 'node:assert/strict';
import {
  ADS_FOV_DEG,
  HIP_FOV_DEG,
  PLATE_ABSORB_FRACTION,
  REQUIRED_BLENDER_SOCKETS,
  REQUIRED_SOCKET_KINDS,
  RESONANCE_REGEN_DELAY_TICKS,
  RESONANCE_REGEN_INTERVAL_TICKS,
  applyDamage,
  ballisticPosition,
  blendAds,
  classifyHitZone,
  computeBlastDamage,
  createAttachmentLoadout,
  createBlastResolver,
  createHandlingController,
  createImpactDeduplicator,
  createMeleeSwingTracker,
  createMuzzleEffectEmitter,
  createRecoilState,
  createReloadState,
  createResonanceLedger,
  createWeaponSwitcher,
  lookupImpactResponse,
  resolveSurfacePenetration,
  reticleImpactErrorPxBallistic,
  sweepBallisticToDistance,
  validateNamedWeaponSockets,
  validateWeaponArt,
} from '../combat-p04.js';
import { combat, encounter, getLastCombatEffect } from '../encounter.js';

// 043 · Weapon art (all 6 sockets required, <= 2 mm, Blender name bridge)
const expectedSockets = {};
const exportedSockets = {};
for (const s of REQUIRED_SOCKET_KINDS) {
  expectedSockets[s] = { x: 0, y: 0.1, z: 0.5 };
  exportedSockets[s] = { x: 0.001, y: 0.1, z: 0.5 };
}
assert.equal(validateWeaponArt({ weaponId: 'AR30', materialsComplete: true, expectedSockets, exportedSockets }).ok, true);
assert.equal(validateWeaponArt({ weaponId: 'AR30', materialsComplete: true, expectedSockets: {}, exportedSockets: {} }).ok, false);
assert.equal(validateNamedWeaponSockets('ar30', REQUIRED_BLENDER_SOCKETS).ok, true);
assert.equal(validateNamedWeaponSockets('ar30', ['Muzzle']).ok, false);

// 044 · Handling (no Holstered->Ready snap, 30 rapid transitions)
const h = createHandlingController(0.2);
h.requestState('Holstered');
for (let i = 0; i < 10; i++) h.tick();
assert.equal(h.canFire(), false);
h.requestState('Ready');
assert.equal(h.state, 'Raising');
assert.equal(h.canFire(), false);
for (let i = 0; i < 30; i++) {
  h.requestState(i % 2 === 0 ? 'Sprinting' : 'Ready');
  const b = h.tick();
  assert.ok(b >= 0 && b <= 1);
  if (h.state !== 'Ready') assert.equal(h.canFire(), false);
}

// 045 · Aiming ballistic zeroing <= 2 px & Tuning.csv FOV
const errPx = reticleImpactErrorPxBallistic(0.06, 50, 800, 50, (ADS_FOV_DEG * Math.PI) / 180, 1080);
assert.ok(Math.abs(errPx) <= 2, `045 reticle error ${errPx} > 2 px`);
assert.equal(blendAds(HIP_FOV_DEG, ADS_FOV_DEG, 0.5), 61);

// 046 · Recoil (separation + seed determinism matching Rust)
const r1 = createRecoilState(0.25, 0.15);
const r2 = createRecoilState(0.25, 0.15);
for (let s = 1; s <= 6; s++) {
  r1.applyShot(0.04, 0.02, 11, s >= 3 ? 1 + 0.15 * (s - 2) : 1);
  r2.applyShot(0.04, 0.02, 11, s >= 3 ? 1 + 0.15 * (s - 2) : 1);
}
assert.equal(r1.weaponKickRad, r2.weaponKickRad);
assert.equal(r1.weaponYawRad, r2.weaponYawRad);
assert.ok(r1.weaponKickRad > r1.cameraImpulseRad);

// 047 · Reload (interrupt every marker conserves rounds & restores mag before seat)
for (let stage = 0; stage < 4; stage++) {
  const rs = createReloadState(10, 30, 90);
  const total = rs.totalRounds();
  assert.equal(rs.beginReload(), true);
  if (stage >= 1) {
    rs.commitMagRemove();
    rs.commitMagRemove();
  }
  if (stage >= 2) {
    rs.commitMagInsert();
    rs.commitMagInsert();
  }
  if (stage >= 3) rs.commitChamber();
  else rs.interrupt();
  assert.equal(rs.totalRounds(), total, `047 stage ${stage}`);
  if (stage === 1) assert.equal(rs.magRounds, 10, '047 early cancel restores magazine');
  if (stage === 2) assert.equal(rs.magRounds, 30, '047 post-seat keeps committed mag');
}

// 048 · Ballistics (3D directions at 10, 25, 50 m within 5 cm + penetration/ricochet)
for (const d of [10, 25, 50]) {
  const origin = { x: 1, y: 1.5, z: 2 };
  const vel = { x: 565.685424949238, y: 12, z: 565.685424949238 };
  const hit = sweepBallisticToDistance(origin, vel, d, 4);
  const ana = ballisticPosition(origin, vel, d / Math.hypot(vel.x, vel.z));
  assert.ok(Math.hypot(hit.x - ana.x, hit.y - ana.y, hit.z - ana.z) <= 0.05);
}
assert.equal(resolveSurfacePenetration('steel', 0.05, 80, 0.5).ricocheted, true);
assert.equal(resolveSurfacePenetration('glass', 0.02, 0, 0.5).penetrated, true);

// 049 · Muzzle effects (100 shots, dry fire null, replay rejected)
const emitter = createMuzzleEffectEmitter();
for (let id = 1; id <= 100; id++) {
  assert.equal(emitter.emit(null), null);
  assert.ok(emitter.emit(id)?.flash);
  assert.equal(emitter.emit(id), null);
}

// 050 · Impact effects (tags + fallback + dedup)
const impDedup = createImpactDeduplicator();
for (const [i, tag] of ['steel', 'timber', 'glass', 'concrete', 'soil', 'flesh', 'unknown'].entries()) {
  assert.ok(impDedup.emitOnce(i, tag));
  assert.equal(impDedup.emitOnce(i, tag), null);
}
assert.equal(lookupImpactResponse('unknown').material, 'concrete');

// 051 · Melee (50 swings, arc & wall occlusion & unique victim)
const melee = createMeleeSwingTracker();
for (let i = 0; i < 50; i++) {
  melee.beginSwing();
  const o = { x: 0, y: 0, z: 0 };
  assert.equal(melee.trySweepHit('w', o, 0, 0.8, 2.4, { x: 0, y: 0, z: 1.5 }, true), false);
  assert.equal(melee.trySweepHit('b', o, 0, 0.8, 2.4, { x: 0, y: 0, z: -1.5 }, false), false);
  assert.equal(melee.trySweepHit(`v${i}`, o, 0, 0.8, 2.4, { x: 0.2, y: 0, z: 1.5 }, false), true);
  assert.equal(melee.trySweepHit(`v${i}`, o, 0, 0.8, 2.4, { x: 0.2, y: 0, z: 1.5 }, false), false);
}

// 052 · Hit detection (100 pose-aware samples)
let hits = 0;
for (let i = 0; i < 100; i++) {
  if (i % 4 === 0 && classifyHitZone(0.05, 1.65) === 'Head') hits++;
  if (i % 4 === 1 && classifyHitZone(0.10, 1.20) === 'Torso') hits++;
  if (i % 4 === 2 && classifyHitZone(0.10, 0.40) === 'Limb') hits++;
  if (i % 4 === 3 && classifyHitZone(0.60, 1.20) === 'Miss') hits++;
}
assert.ok(hits >= 98);
assert.equal(classifyHitZone(0.05, 1.65, 'crouched'), 'Miss');

// 053 · Damage matrix (PLATE_ABSORB_FRACTION = 0.75 + NaN safety)
const arm = applyDamage(40, 'Torso', 100, PLATE_ABSORB_FRACTION, 100, true);
assert.equal(arm.armorDamageApplied, 30);
assert.equal(arm.healthDamageApplied, 10);
assert.equal(applyDamage(NaN, 'Torso', NaN, NaN, 50, true).healthRemaining, 50);

// 054 · Attachments (incompatible rejected, removal restores base stats)
const lo = createAttachmentLoadout('AR30', 1.0, 3.2);
assert.equal(lo.equip({ id: 'bad', slot: 'Optic', compatibleWeapons: ['P15'], recoilDelta: -0.2, weightDeltaKg: 0.2 }).ok, false);
assert.equal(lo.equip({ id: 'rd', slot: 'Optic', compatibleWeapons: ['AR30'], recoilDelta: -0.2, weightDeltaKg: 0.3 }).ok, true);
assert.ok(Math.abs(lo.derivedStats().recoil - 0.8) < 1e-9);
lo.remove('Optic');
assert.ok(Math.abs(lo.derivedStats().recoil - 1.0) < 1e-9);

// 055 · Switching (100 swaps + cancel back to active)
const sw = createWeaponSwitcher('AR30', ['P15', 'AR30']);
assert.equal(sw.requestSwap('P15', 10), true);
assert.equal(sw.requestSwap('AR30', 10), true);
assert.equal(sw.pendingWeapon, null);
for (let i = 0; i < 100; i++) {
  sw.requestSwap(i % 2 === 0 ? 'P15' : 'AR30', 2);
  sw.tick();
  sw.tick();
  assert.equal(sw.inventory.size, 2);
  assert.ok(sw.inventory.has(sw.activeWeapon));
}

// 056 · Explosives (10 radii x 3 covers + dedup + ignition)
for (let d = 0; d < 10; d++) {
  const open = computeBlastDamage(100, 10, d, 'none');
  assert.ok(Math.abs(open - (100 - d * 10)) < 1e-9);
  assert.ok(Math.abs(computeBlastDamage(100, 10, d, 'soft') - open * 0.4) < 1e-9);
  assert.equal(computeBlastDamage(100, 10, d, 'hard'), 0);
}
const br = createBlastResolver();
assert.equal(br.applyOnce('w1', 100, 10, 5, 'none', true).ignited, true);
assert.equal(br.applyOnce('w1', 100, 10, 5, 'none', true), null);

// 057 · Resonance ledger (zero-cost/locked/replay rejected, 5 knocks exhaust 100, 210-tick regen)
const ledger = createResonanceLedger(100);
assert.equal(ledger.spend(999, 0).ok, false);
ledger.setUnlocked(false);
assert.equal(ledger.spendKnock(998).ok, false);
ledger.setUnlocked(true);
for (let i = 1; i <= 5; i++) assert.equal(ledger.spendKnock(i).ok, true);
assert.equal(ledger.getCharge(), 0);
assert.equal(ledger.spendKnock(6).ok, false);
assert.equal(ledger.spendKnock(1).ok, false);
for (let t = 0; t < RESONANCE_REGEN_DELAY_TICKS + RESONANCE_REGEN_INTERVAL_TICKS - 1; t++) {
  ledger.tick();
  assert.equal(ledger.getCharge(), 0);
}
ledger.tick();
assert.equal(ledger.getCharge(), 1);

// Live encounter.js integration check (dry fire emits null muzzle effect; real shot emits shotId=1 + flesh impact)
const enc = encounter();
const w = enc.walkers[0];
const p = { x: w.x, z: w.z - 1, yaw: 0, pitch: 0 };
enc.rounds = 0;
assert.equal(combat(enc, p, 'KeyF', () => false, false), 'R · Reload');
assert.equal(getLastCombatEffect(enc).lastMuzzle, null);
enc.rounds = 2;
combat(enc, p, 'KeyF', () => false, false);
const fx1 = getLastCombatEffect(enc);
assert.equal(fx1.lastMuzzle.shotId, 1);
assert.equal(fx1.lastImpact.material, 'flesh');
assert.ok(fx1.lastBallistic && Math.abs(fx1.lastBallistic.distanceM - 1) < 1e-6);

// At 50m (AR-30 zero), live ballistic sweep returns impact height equal to sight line height (1.6 m) within 1 cm.
enc.cooldown = 0;
combat(enc, { x: 0, z: 0, yaw: 0, pitch: 0 }, 'KeyF', () => false, false);
const fx50 = getLastCombatEffect(enc);
assert.ok(fx50.lastBallistic && Math.abs(fx50.lastBallistic.distanceM - 50) < 1e-6);
assert.ok(Math.abs(fx50.lastBallistic.impactY - 1.6) < 0.01, `50m zero impactY=${fx50.lastBallistic.impactY}`);

console.log('Phase 04 JS verification passed (ALL 15 items 043-057 + live encounter.js ballistic/effect integration)');
