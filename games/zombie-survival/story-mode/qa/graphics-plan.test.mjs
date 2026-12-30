import test from 'node:test';
import assert from 'node:assert/strict';
import * as T from 'three';
import {
  createDiagnostics,
  formatDiagnosticsCsvHeader,
  formatDiagnosticsCsvRow,
  measureUniqueGeometryBytes,
} from '../valley-diagnostics.js';
import {
  attachKtx2Loader,
  createAssetStream,
  getKtx2Policy,
  loadGlbWithKtx2Fallback,
  loadKtx2Manifest,
  resolveGlbUrl,
} from '../asset-streaming.js';
import { nextTreeLod, TREE_CELL_SIZE_M, TREE_HYSTERESIS_M, treeCellKey } from '../tree-batches.js';
import { combat, encounter, measureCrosshairOffset, TARGET_BONES } from '../encounter.js';
import { canExposeSwapKey, resolveWeaponProfile } from '../weapon-profiles.js';
import { createDirectorState, selectActiveDirectors, stepDirector } from '../encounter-director.js';
import { landscape } from '../valley.js';
import { populateCampaign } from '../neighborhood.js';
import { checkTerrainSeams } from './terrain-check.mjs';

test('diagnostics samples at 2 Hz, deduplicates across scenes, tracks renderTargets, and resets on clock rewind', () => {
  const sharedGeo = new T.BoxGeometry(1, 1, 1);
  const sharedMat = new T.MeshBasicMaterial();
  const scene = new T.Scene();
  const weaponScene = new T.Scene();
  // Same geometry buffer shared across both world & weapon scenes -> counted once.
  scene.add(new T.Mesh(sharedGeo, sharedMat), new T.Mesh(sharedGeo, sharedMat));
  weaponScene.add(new T.Mesh(sharedGeo, sharedMat));

  const geoStats = measureUniqueGeometryBytes([scene, weaponScene]);
  assert.equal(geoStats.geometries, 1);
  const expectedAttrBytes =
    sharedGeo.index.array.byteLength +
    sharedGeo.attributes.position.array.byteLength +
    sharedGeo.attributes.normal.array.byteLength +
    sharedGeo.attributes.uv.array.byteLength;
  assert.equal(geoStats.bytes, expectedAttrBytes);

  const diag = createDiagnostics({ sampleIntervalSec: 0.5, enabled: true });
  const mockRenderer = {
    domElement: { width: 720, height: 360 },
    info: { memory: { geometries: 1, textures: 0 }, render: { calls: 4, triangles: 24 } },
  };
  const s0 = diag.sample({
    seconds: 1.0,
    renderer: mockRenderer,
    scene,
    weaponScene,
    renderTargets: [{ width: 720, height: 360, depthBuffer: true, texture: { format: 1023, type: 1009, generateMipmaps: false } }],
    liveTrees: 12,
    impostorTrees: 40,
    visibleBuildings: 5,
    activeCast: 2,
  });
  assert.ok(s0.bytes.renderTargetBytes > 0);
  // Inside 0.5 s window -> throttled.
  const s1 = diag.sample({ seconds: 1.25, renderer: mockRenderer, scene, weaponScene, liveTrees: 99 });
  assert.equal(s1, s0);
  // Clock rewind -> resets timer and samples immediately.
  const sRewind = diag.sample({ seconds: 0.1, renderer: mockRenderer, scene, weaponScene, liveTrees: 7 });
  assert.equal(sRewind.counts.liveTrees, 7);
  // At +0.5 s -> samples again.
  const s2 = diag.sample({
    seconds: 0.6,
    renderer: mockRenderer,
    scene,
    weaponScene,
    liveTrees: 15,
    envProbes: [{ width: 128, height: 128, texture: { format: 1023, type: 1009, generateMipmaps: true } }],
    shadowMaps: [{ width: 1024, height: 1024 }],
  });
  assert.equal(s2.counts.liveTrees, 15);
  assert.ok(s2.bytes.environmentProbeBytes > 0);
  assert.equal(s2.bytes.shadowAndDepthBytes, 1024 * 1024 * 4);
  assert.equal(s2.bytes.driverStatus, 'UNTESTED');
  const csvHeader = formatDiagnosticsCsvHeader().split(',');
  const csvRow = formatDiagnosticsCsvRow(s2).split(',');
  assert.equal(csvRow.length, csvHeader.length);
});

test('asset streaming ranks same-tick requests nearest/velocity first, caps concurrency at 2, propagates waiter errors, expires generations, and ref-counts disposal', async () => {
  const started = [];
  const disposed = [];
  const resolvers = new Map();
  const stream = createAssetStream({
    maxConcurrent: 2,
    prefetchSeconds: 2.0,
    loadFn: (key) =>
      new Promise((resolve) => {
        started.push(key);
        resolvers.set(key, () => resolve({ key }));
      }),
    disposeFn: (asset) => {
      if (asset) disposed.push(asset.key);
    },
  });

  stream.setView({ x: 0, z: 0 }, { x: 15, z: 0 });
  // Enqueue far, behind, near, and ahead in the same tick.
  const pFar = stream.request('far', 'ownerA', { x: 200, z: 0 });
  const pBehind = stream.request('behind', 'ownerA', { x: -40, z: 0 });
  const pNear = stream.request('near', 'ownerA', { x: 10, z: 0 });
  const pAhead = stream.request('ahead', 'ownerB', { x: 30, z: 0 });

  // Flush microtask pump + loadFn dispatch -> top 2 MUST be 'near' and 'ahead' (NOT 'far'!).
  await new Promise((r) => setImmediate(r));
  assert.equal(stream.stats().active, 2);
  assert.equal(stream.stats().peakActive, 2);
  assert.deepEqual([...started].sort(), ['ahead', 'near']);

  // Second waiter on in-flight 'near' joins the same request cleanly.
  const pNear2 = stream.request('near', 'ownerC', { x: 10, z: 0 });
  resolvers.get('near')();
  const [r1, r2] = await Promise.all([pNear, pNear2]);
  assert.equal(r1.key, 'near');
  assert.equal(r2.key, 'near');
  assert.equal(stream.owners('near'), 2);
  assert.equal(stream.release('near', 'ownerA'), false);
  assert.deepEqual(disposed, []);
  assert.equal(stream.release('near', 'ownerC'), true);
  assert.deepEqual(disposed, ['near']);

  // Generation bump expires remaining queued & in-flight requests cleanly.
  stream.bumpGeneration();
  for (const fn of resolvers.values()) fn();
  assert.equal(await pAhead, null);
  assert.equal(await pFar, null);
  assert.equal(await pBehind, null);
  assert.equal(stream.has('far'), false);
  assert.ok(disposed.includes('ahead'));

  // KTX2 policy and detectSupport invocation check.
  const policy = getKtx2Policy(true);
  assert.equal(policy.opaqueAlbedoCodec, 'ETC1S');
  assert.equal(policy.dataAndCutoutCodec, 'UASTC');
  assert.equal(policy.maxDimensionPx.prop, 256);
  assert.equal(policy.maxDimensionPx.structure, 512);
  assert.equal(policy.maxDimensionPx.firstPerson, 1024);

  let detected = false;
  let pathSet = null;
  let attached = false;
  class MockKTX2 {
    setTranscoderPath(p) { pathSet = p; }
    detectSupport() { detected = true; }
  }
  const res = await attachKtx2Loader(
    { setKTX2Loader() { attached = true; } },
    {},
    { baseUrl: './pkg/basis/', KTX2LoaderClass: MockKTX2 },
  );
  assert.equal(res.enabled, true);
  assert.equal(detected, true);
  assert.equal(pathSet, './pkg/basis/');
  assert.equal(attached, true);

  const manifest = await loadKtx2Manifest('./pkg/ktx2/ktx2_staging_report.json', async () => ({
    ok: true,
    json: async () => [
      { file: 'rifle.glb', raw_bytes: 1000, ktx2_bytes: 400 },
      { file: 'broken.glb', raw_bytes: 1000, error: 'toktx failed' },
    ],
  }));
  assert.equal(manifest.has('rifle.glb'), true);
  assert.equal(manifest.has('broken.glb'), false);

  const base = 'http://127.0.0.1:3100/pkg/valley-render.js';
  assert.equal(resolveGlbUrl('rifle', base, { enabled: true, availableFiles: manifest }).isKtx2, true);
  assert.equal(resolveGlbUrl('broken', base, { enabled: true, availableFiles: manifest }).isKtx2, false);
  assert.equal(resolveGlbUrl('rifle', base, { enabled: false, availableFiles: manifest }).isKtx2, false);

  const tried = [];
  const fallbackResult = await loadGlbWithKtx2Fallback(
    {
      loadAsync: async (url) => {
        tried.push(url);
        if (url.includes('/ktx2/')) throw new Error('transcode failed');
        return { scene: 'raw-fallback' };
      },
    },
    'rifle',
    base,
    { enabled: true, availableFiles: manifest },
  );
  assert.equal(tried.length, 2);
  assert.ok(tried[0].includes('/ktx2/rifle.glb'));
  assert.ok(tried[1].endsWith('/pkg/rifle.glb'));
  assert.equal(fallbackResult.scene, 'raw-fallback');
});

test('32 m tree LOD uses 8 m hysteresis and never drops an active obstacle from both LODs', () => {
  assert.equal(TREE_CELL_SIZE_M, 32);
  assert.equal(TREE_HYSTERESIS_M, 8);
  assert.equal(treeCellKey(33, 65), '1,2');
  const detailR = 65;
  const impR = 190;
  assert.equal(nextTreeLod('hidden', 60 * 60, detailR, impR), 'detail');
  assert.equal(nextTreeLod('detail', 70 * 70, detailR, impR), 'detail');
  assert.equal(nextTreeLod('detail', 74 * 74, detailR, impR), 'impostor');
  assert.equal(nextTreeLod('impostor', 195 * 195, detailR, impR), 'impostor');
  assert.equal(nextTreeLod('impostor', 64 * 64, detailR, impR), 'detail');
  assert.equal(nextTreeLod('impostor', 200 * 200, detailR, impR), 'hidden');
});

test('elevation-aware combat aligns bones with classifyHitZone and reports crosshair offsets for Hip and ADS at 5, 25, 50 m', () => {
  assert.equal(TARGET_BONES.standing.headTop, 1.9);
  assert.ok(Math.abs(TARGET_BONES.staggered.headTop - 1.9 * 0.92) < 1e-9);

  const s = encounter();
  const w = s.walkers[0];
  s.walkers = [w];
  const p = { x: w.x, z: w.z - 10, yaw: 0, pitch: 0 };

  // Target stands 4 m higher on a ridge: a level shot misses beneath its feet.
  const ridgeGround = (x, z) => (Math.abs(z - w.z) < 2 ? 4.0 : 0.0);
  const startHp = w.hp;
  combat(s, p, 'KeyF', () => false, false, 1.6, null, ridgeGround);
  assert.equal(w.hp, startHp);

  // Pitching up to aim at the ridge hits the walker (including staggered windup check).
  p.pitch = Math.atan2(4.0, 10.0);
  s.cooldown = 0;
  w.windup = 12;
  combat(s, p, 'KeyF', () => false, false, 1.6, null, ridgeGround);
  assert.ok(w.hp < startHp);

  // Record crosshair-to-impact offsets at 5, 25, and 50 m for both Hip/Low and ADS/720p on level and sloped ground.
  for (const cfg of [
    { vFovDeg: 74, viewportHeightPx: 360, isSlantRange: false },
    { vFovDeg: 48, viewportHeightPx: 720, isSlantRange: true },
  ]) {
    for (const slope of [0, 3.5, -2.5]) {
      for (const range of [5, 25, 50]) {
        const m = measureCrosshairOffset(range, slope, cfg);
        assert.ok(Number.isFinite(m.offsetM) && Number.isFinite(m.offsetPx));
        if (range === 50 && slope === 0) assert.ok(Math.abs(m.offsetM) < 0.02);
      }
    }
  }
});

test('weapon profile registry gates swap key honestly and encounter director uses maxActive and elevationOffsetM', () => {
  assert.equal(resolveWeaponProfile('IC10').id, 'AR30');
  assert.equal(resolveWeaponProfile('IC61').id, 'TramClerk');
  // IC61–IC65 now have full 13-clip coverage and 18k+ tri meshes.
  assert.equal(canExposeSwapKey(['AR30', 'Rainline']), true);
  assert.equal(canExposeSwapKey(['AR30', 'KilnBell']), true);
  assert.equal(canExposeSwapKey(['TramClerk', 'Snowglass', 'Ferryman']), true);
  // Weapons missing dedicated reload clips remain honestly gated.
  assert.equal(canExposeSwapKey(['AR30', 'ServiceRifle']), false);
  assert.equal(canExposeSwapKey(['AR30', 'P15']), false);

  const world = {
    byId: new Map([['E3', { x: 1330, z: 3040, y: 20 }]]),
    ground: () => 20,
  };
  assert.deepEqual(selectActiveDirectors(2, { x: 1330, z: 3040 }, world), []);
  const active = selectActiveDirectors(9, { x: 1320, z: 3035 }, world);
  assert.equal(active.length, 1);
  const dState = createDirectorState(71);
  const spawned = stepDirector(dState, active[0], { x: 1320, z: 3035 }, world, 100);
  // E3 has maxActive=5 and elevationOffsetM=4.5.
  assert.equal(spawned.length, 5);
  assert.equal(spawned[0].y, 24.5);
  assert.deepEqual(stepDirector(dState, active[0], { x: 1320, z: 3035 }, world, 400), []);
});

test('240 m neighborhood cells preserve door indices, expose timber door lookup, and terrain seams stay <= 5 cm on sloped terrain', () => {
  const cols = 41, rows = 41, step = 50;
  const heights = new Float32Array(cols * rows);
  // Undulating sloped terrain (not flat!).
  for (let r = 0; r < rows; r++) {
    for (let c = 0; c < cols; c++) {
      heights[r * cols + c] = 10 + 0.35 * c + 0.25 * r + 1.5 * Math.sin(c * 0.4) * Math.cos(r * 0.35);
    }
  }
  const sites = [
    { id: 'I1', kind: 'anchor', name: 'BLDG_I1_Clinic', x: 959, z: 959 },
    { id: 'I2', kind: 'anchor', name: 'BLDG_I2_Pad', x: 987, z: 1013 },
    { id: 'I3', kind: 'anchor', name: 'BLDG_I3_Laundry', x: 1040, z: 1060 },
    { id: 'I4', kind: 'anchor', name: 'BLDG_I4_Garden', x: 1658, z: 1368 },
    { id: 'C3', kind: 'home', name: 'C3_Hotel', x: 700, z: 700 },
    { id: 'I01', kind: 'home', name: 'I01_Deni', x: 1624, z: 1332 },
  ];
  const world = landscape({
    cols,
    rows,
    step,
    heights,
    sites,
    homes: { I01: 'HOME_Keeper_Cabin_Adapted', C3: 'HOME_Keeper_Cabin_Adapted' },
    roads: [['I1', 'I2', 0], ['I2', 'I4', 0]],
    fragments: [{ anchor: 'I1', id: 'R01', site: 'clinic', action: 'Take', index: 1 }],
  });
  const scene = new T.Scene();
  populateCampaign(T, scene, world);
  const nb = world.neighborhood;
  assert.equal(nb.cellSizeM, 240);
  assert.equal(nb.doorThicknessM, 0.12);
  assert.ok(nb.cellCount >= 1);
  assert.equal(nb.doorCount, nb.houseCount + nb.shedCount);

  // Verify closed infill doors report 'timber' material matching penetration query.
  if (nb.doorCount > 0) {
    const m = nb.getDoorMatrix(0);
    const doorPos = new T.Vector3().setFromMatrixPosition(m);
    assert.equal(world.material(doorPos.x, -doorPos.z), 'timber');
  }

  // Verify trim LOD toggle tightens nearRadius properly.
  nb.updateLod({ x: 9999, z: 9999 }, 140);
  const infill = scene.getObjectByName('SettlementInfill');
  let anyTrimVisible = false;
  infill.traverse((o) => {
    if (o.name.startsWith('Trim_') && o.visible) anyTrimVisible = true;
  });
  assert.equal(anyTrimVisible, false);

  // Save/restore roundtrip preserves exact door indices across cells.
  const indices = nb.doorCount > 1 ? [0, nb.doorCount - 1] : [0];
  nb.restorePanels(indices);
  assert.deepEqual(nb.openPanels(), indices);
  nb.restorePanels([]);
  assert.deepEqual(nb.openPanels(), []);

  // Near (2.5 m) and mid (4 m) LODs must stay <= 5 cm everywhere on sloped terrain.
  // Far (8 m) LOD stays outside near roads/thresholds and within 10 cm across the drainage dip.
  for (const [cellSizeM, maxGapM] of [[2.5, 0.05], [4, 0.05], [8, 0.1]]) {
    const seam = checkTerrainSeams(world, { stepM: 0.25, maxGapM, cellSizeM });
    assert.ok(seam.checked > 100);
    assert.equal(seam.ok, true, `cellSizeM=${cellSizeM}: ${JSON.stringify(seam.gaps.slice(0, 5))}`);
  }
});

test('Deni cottage uses independent shooter and target elevations', async () => {
  const {roomHeight} = await import('../valley.js');
  const site = {id:'I01', x:10, z:20, y:100, floor:0.32};
  const actor = {x:12.15, z:20.675};
  assert.equal(roomHeight(site, actor), 100.32);
  assert.equal(roomHeight(site, {...actor, upstairs:true}), 103.05);
  assert.ok(Math.abs(roomHeight(site, {...actor, stairs:true}) - 101.685) < 1e-8);
});

test('off-centre cliff stays inside the rock collider at both detail levels', async () => {
  const {createTreeBatches} = await import('../tree-batches.js');
  const scene = new T.Scene();
  const rocks = new T.Mesh(new T.BoxGeometry(42, 10, 49).translate(0, 5, -13));
  const rock = {type:'rocks', x:16, y:10, z:16, angle:4.22, size:0.42};
  const batches = createTreeBatches(T, scene, {trees:[rock]}, {rocks});
  for (const x of [16, 120, 16]) {
    batches.update({x,z:16});
    const bounds = new T.Box3().setFromObject(scene);
    assert.ok(!bounds.isEmpty());
    assert.ok(bounds.min.x >= 14.499 && bounds.max.x <= 17.501);
    assert.ok(bounds.min.z >= -17.501 && bounds.max.z <= -14.499);
    assert.ok(bounds.min.y < 10 && bounds.max.y > 11);
  }
  batches.dispose();
});
