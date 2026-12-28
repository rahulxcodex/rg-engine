import test from 'node:test';
import assert from 'node:assert/strict';
import {
  DIFFICULTY_TABLES,
  SURFACE_RESPONSE,
  createVehicleAudioSmoother,
  deriveVehicleLights,
  stealthDetectionRate,
} from '../vehicles-p09.js';
import {
  RELEASE_VIEWPORTS,
  applyDeadzone,
  contrastRatio,
  damageQuadrant,
  fitsWithExpansion,
  mapToWorld,
  worldToMap,
} from '../ui-a11y-p10.js';

test('P09 browser mirrors: surfaces, lights, audio smoother, stealth, difficulty', () => {
  assert.ok(SURFACE_RESPONSE.mud.brakingRatio > SURFACE_RESPONSE.dry_asphalt.brakingRatio);
  const lights = deriveVehicleLights({
    batteryPresent: true,
    engineOn: true,
    input: { headlights: true, highBeam: true, brake: 0.8, reverse: true, hazards: true },
    speedMps: 0,
  });
  assert.equal(lights.headlamps, true);
  assert.equal(lights.highBeam, true);
  assert.equal(lights.brakeLights, true);
  assert.equal(lights.leftIndicator, true);
  assert.equal(lights.rightIndicator, true);

  const dead = deriveVehicleLights({
    batteryPresent: false,
    engineOn: false,
    input: { headlights: true, brake: 1 },
    speedMps: 0,
  });
  assert.equal(dead.headlamps, false);
  assert.equal(dead.dashboardLit, false);

  const smoother = createVehicleAudioSmoother();
  for (let i = 0; i < 6; i++) smoother.update(3600, 2, 0.8, 0.1);
  assert.ok(smoother.smoothedRpm > 3400);

  const standing = stealthDetectionRate({ distanceM: 12, crouched: false, light01: 0.9, cover01: 0, noiseDb: 45 });
  const crouched = stealthDetectionRate({ distanceM: 12, crouched: true, light01: 0.4, cover01: 0.5, noiseDb: 22 });
  assert.ok(crouched < standing);

  assert.ok(DIFFICULTY_TABLES.assisted.enemyDamageMult < DIFFICULTY_TABLES.standard.enemyDamageMult);
  assert.ok(DIFFICULTY_TABLES.standard.enemyDamageMult < DIFFICULTY_TABLES.hard.enemyDamageMult);
});

test('P10 browser mirrors: deadzone, contrast, map inverse, quadrants, expansion', () => {
  assert.equal(applyDeadzone(0.1, 0.15), 0);
  assert.equal(applyDeadzone(1, 0.15), 1);
  assert.ok(contrastRatio([0xf6, 0xf5, 0xed], [0x13, 0x22, 0x25]) >= 4.5);

  const vp = { centerXM: 1000, centerZM: 1000, zoomPxPerM: 0.5, widthPx: 1920, heightPx: 1080 };
  const s = worldToMap(vp, 1234, 876);
  const w = mapToWorld(vp, s.x, s.y);
  assert.ok(Math.hypot(w.x - 1234, w.z - 876) < 0.01);

  assert.equal(damageQuadrant(0, 0, 5), 'front');
  assert.equal(damageQuadrant(0, 5, 0), 'right');
  assert.equal(damageQuadrant(0, 0, -5), 'back');
  assert.equal(damageQuadrant(0, -5, 0), 'left');
  assert.equal(fitsWithExpansion(10, 13), true);
  assert.equal(fitsWithExpansion(10, 12), false);
  assert.equal(RELEASE_VIEWPORTS.length, 6);
});
