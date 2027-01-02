import assert from 'node:assert/strict';
import fs from 'node:fs';
import test from 'node:test';
import * as T from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import {
  BOSS_SPECS,
  bossEncounterActions,
  createBossEncounter,
  enableSlowerTells,
  performBossAction,
  restoreBossCheckpoint,
  stepBossEncounter,
} from '../boss-encounters.js';
import { BOSS_PERFORMANCE_SPECS, bindBossPerformance } from '../performance-bosses.js';

globalThis.self = globalThis;
globalThis.createImageBitmap = async () => ({ width: 1, height: 1 });

const repoRoot = new URL('../../../../', import.meta.url);
const audit = JSON.parse(
  fs.readFileSync(new URL('../data/boss_production_audit.json', import.meta.url), 'utf8'),
);

async function loadGlb(relPath) {
  const raw = fs.readFileSync(new URL(relPath, repoRoot));
  return new GLTFLoader().parseAsync(
    raw.buffer.slice(raw.byteOffset, raw.byteOffset + raw.byteLength),
    '',
  );
}

test('boss production audit covers all 10 real boss GLBs and Blender 4.0.2 verification', () => {
  assert.equal(audit.summary.total, 10);
  assert.equal(audit.summary.passed, 10);
  assert.equal(audit.summary.blender_4_0_2_pass, '10/10');
  for (let i = 1; i <= 10; i++) {
    const id = `B${String(i).padStart(2, '0')}`;
    const entry = audit.bosses[id];
    assert.ok(entry, `missing audit entry ${id}`);
    assert.equal(entry.pass, true, `${id} audit failed`);
    assert.equal(entry.required_clips_present, true, `${id} missing required clips`);
    assert.equal(entry.required_clips_have_motion, true, `${id} has static required clip`);
    assert.ok(entry.blender_4_0_2.triangles > 50000, `${id} unexpectedly low tris`);
  }
});

test('B03 has distinct matching wood and tile cane tap OGG recordings', () => {
  const wood = new URL('../assets/audio/second-bell/staging/cane_tap_wood.ogg', import.meta.url);
  const tile = new URL('../assets/audio/second-bell/staging/cane_tap_tile.ogg', import.meta.url);
  assert.ok(fs.existsSync(wood), 'missing cane_tap_wood.ogg');
  assert.ok(fs.existsSync(tile), 'missing cane_tap_tile.ogg');
  const wb = fs.readFileSync(wood);
  const tb = fs.readFileSync(tile);
  assert.ok(wb.length > 2000 && tb.length > 2000, 'cane tap recordings too small');
  assert.equal(wb.subarray(0, 4).toString('ascii'), 'OggS');
  assert.equal(tb.subarray(0, 4).toString('ascii'), 'OggS');
  assert.notEqual(Buffer.compare(wb, tb), 0, 'wood and tile recordings must differ');
  assert.equal(BOSS_SPECS.B03.audioTell, 'cane_tap_wood');
  assert.equal(BOSS_SPECS.B03.audioTellAlt, 'cane_tap_tile');
});

test('all 10 real boss GLBs bind live performance rigs, state swaps, recovery, and dispose cleanly', async () => {
  const ids = Object.keys(BOSS_PERFORMANCE_SPECS);
  assert.equal(ids.length, 10);

  for (const id of ids) {
    const spec = BOSS_PERFORMANCE_SPECS[id];
    const { scene, animations } = await loadGlb(`blender/exports/${spec.glb}`);
    assert.ok(animations.length >= 4, `${id} missing animations`);

    const perf = bindBossPerformance(scene, id);
    const baseInfo = perf.inspect();
    assert.deepEqual(baseInfo.missingRequiredParts, [], `${id} missing parts: ${baseInfo.missingRequiredParts.join(',')}`);

    // Telegraph pass
    const tele = perf.update(0.75, { phase: 1, warning: true, ready: false });
    // Recovery / phase 2 pass
    const rec = perf.update(1.2, {
      phase: 2,
      warning: false,
      ready: true,
      inner: {
        routeSteps: 1,
        damageHp: 120,
        stuckTicks: 240,
        clanks: 2,
        baysCooled: [true, false],
        valvesTurned: [true, false],
        groupsAcross: 1,
        shuttersPassed: 1,
        buckleHp: [0, 100],
        claspHp: [0, 80],
        shackleHp: [0, 140],
        floatHp: [0, 75, 75],
      },
      caneSurface: 'tile',
    });
    // Containment / no-damage pass
    const done = perf.update(2.1, {
      phase: 3,
      warning: false,
      ready: false,
      resolution: 'contained',
      inner: {
        routeSteps: 2,
        damageHp: 120,
        baysCooled: [true, true],
        valvesTurned: [true, true],
        liveHornCut: true,
        groupsAcross: 3,
        shuttersPassed: 2,
        freightHooked: true,
        buckleHp: [0, 0],
        claspHp: [0, 0],
        shackleHp: [0, 0],
        floatHp: [0, 0, 0],
      },
    });

    if (id === 'B01') {
      assert.equal(rec.leftPlateDislodged, true);
      assert.equal(done.rightPlateDislodged, true);
      assert.equal(done.checkingAir, true);
    } else if (id === 'B10') {
      assert.equal(tele.clipMode, 'desk_contact');
      assert.equal(rec.clipMode, 'missed_stamp');
      assert.equal(done.redRectanglesOnPaper, 3);
    } else if (id === 'B02') {
      assert.equal(rec.floatChainsWeighted, 3);
      assert.equal(rec.missedGrip, true);
      assert.equal(done.slackNetDrift, true);
    } else if (id === 'B03') {
      assert.equal(tele.caneTapCue, 'cane_tap_wood');
      assert.equal(rec.caneTapCue, 'cane_tap_tile');
      assert.equal(rec.bucklesIntact, 1);
      assert.equal(done.bucklesIntact, 0);
    } else if (id === 'B09') {
      assert.equal(tele.onAllFours, true);
      assert.equal(tele.barePalmRevealed, true);
      assert.equal(rec.claspsIntact, 1);
      assert.equal(done.harnessDropped, true);
    } else if (id === 'B04') {
      assert.equal(rec.independentLineAboveSpine, true);
      assert.equal(rec.suspendedRecovery4s, true);
      assert.equal(rec.stuckTicks, 240);
      assert.equal(rec.looseChainActive, true);
    } else if (id === 'B05') {
      assert.equal(baseInfo.swimmers, 3);
      assert.ok(tele.headSubmerged.some(Boolean), 'B05 must keep waiting swimmers below water until their ripple');
      assert.equal(done.laneRopesDropped, true);
    } else if (id === 'B06') {
      assert.equal(baseInfo.skirtPlateCount, 6);
      assert.ok(rec.cooledSurfaceRatio > 0 && rec.cooledSurfaceRatio < 1);
      assert.equal(done.cooledSurfaceRatio, 1);
    } else if (id === 'B07') {
      assert.notEqual(tele.oppositeLimpOffset, 0);
      assert.equal(done.midpointHookedAtCapture, true);
    } else if (id === 'B08') {
      assert.equal(baseInfo.liveHornMouthVisibleFromHighPath, true);
      assert.equal(tele.tensionBarsSynced, true);
      assert.equal(done.liveHornCut, true);
    }

    perf.dispose();
    assert.equal(scene.userData.bossPerf, undefined);
  }
});

test('all 10 bosses pass phase progression, checkpoint recovery, slow-tell hint, and no-damage containment/evasion', () => {
  const noDamageScripts = {
    B01: ['dodge_tell', 'advance_mechanic', 'advance_mechanic', 'contain'],
    B02: ['dodge_tell', 'advance_mechanic', 'advance_mechanic', 'contain'],
    B03: ['rail_hit', 'move_mic', 'move_mic', 'catch_0', 'catch_1'],
    B04: ['drop_miss', 'swap_deck', 'swap_deck', 'pull_brake'],
    B05: ['valve_0', 'valve_1', 'drop_dividers'],
    B06: ['cool_bay_0', 'cool_bay_1', 'close_outer_gate'],
    B07: ['slack', 'set_lock', 'set_lock', 'freight_hook'],
    B08: ['needle_fall', 'cut_live_horn', 'send_group_of_4', 'send_group_of_4', 'send_group_of_4', 'pass_shutter', 'pass_shutter', 'pull_stop_lever_contain'],
    B09: ['lure_conveyor', 'close_grille'],
    B10: ['dodge_tell', 'advance_mechanic', 'advance_mechanic', 'contain'],
  };

  for (const [id, actions] of Object.entries(noDamageScripts)) {
    const enc = createBossEncounter(id, { kitStock: 3, cache: 2 });
    // Advance one telegraph tick and test failure + recovery flow (3 failures -> diagram + slow-tell)
    stepBossEncounter(enc, true);
    assert.ok(bossEncounterActions(enc).length > 0);
    const f1 = performBossAction(enc, 'missed_timing');
    const f2 = performBossAction(enc, 'missed_timing');
    const f3 = performBossAction(enc, 'missed_timing');
    assert.equal(f1.ok, true);
    assert.equal(f2.showDiagram, true, `${id} should display tell diagram on 2nd fail`);
    assert.equal(f3.offerSlower, true, `${id} should offer slower telegraphs on 3rd fail`);
    assert.equal(enableSlowerTells(enc), true);
    restoreBossCheckpoint(enc);
    assert.equal(enc.kitStock, 3, `${id} recovery lost kit`);
    assert.equal(enc.cache, 2, `${id} recovery lost cache`);

    // Complete entire encounter via no-damage containment/evasion route
    for (const act of actions) {
      const res = performBossAction(enc, act);
      assert.equal(res.ok, true, `${id} action ${act} failed: ${JSON.stringify(res)}`);
    }
    assert.ok(
      enc.resolution === 'contained' || enc.resolution === 'evaded',
      `${id} did not resolve non-lethally: ${enc.resolution}`,
    );
    assert.equal(enc.rewardsAwarded, 1, `${id} should award 1 reward on non-practice resolve`);
  }
});
