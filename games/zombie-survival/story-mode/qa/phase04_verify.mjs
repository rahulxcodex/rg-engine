import assert from "node:assert/strict";
import {
  reticleImpactErrorPx,
  ballisticPosition,
  computeBlastDamage,
  createResonanceLedger,
} from "../combat-p04.js";

// 045 · Aiming zeroing error <= 2 px
const errPx = reticleImpactErrorPx(0.06, 50, 50, (60 * Math.PI) / 180, 1080);
assert.ok(Math.abs(errPx) <= 2, `reticle error ${errPx} > 2 px`);

// 048 · Ballistic drop check
const p = ballisticPosition({ x: 0, y: 1.5, z: 0 }, { x: 0, y: 0, z: 800 }, 50 / 800);
assert.ok(p.z === 50 && p.y < 1.5);

// 056 · Explosive falloff & cover separation
assert.equal(computeBlastDamage(100, 10, 5, "none"), 50);
assert.equal(computeBlastDamage(100, 10, 5, "soft"), 20);
assert.equal(computeBlastDamage(100, 10, 5, "hard"), 0);

// 057 · Resonance ledger: 5 knocks exhaust 100, 6th rejected, replay rejected
const ledger = createResonanceLedger(100);
for (let i = 1; i <= 5; i++) {
  assert.equal(ledger.spendKnock(i).ok, true);
}
assert.equal(ledger.getCharge(), 0);
assert.equal(ledger.spendKnock(6).ok, false);
assert.equal(ledger.spendKnock(1).ok, false);

console.log("phase04_verify: all browser combat KPI checks passed");
