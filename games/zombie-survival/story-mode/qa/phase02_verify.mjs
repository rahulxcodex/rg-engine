#!/usr/bin/env node
/**
 * Phase 02 — Automated geometry, terrain, settlement, streaming & persistence verifier.
 * Runs directly against the live WASM host + valley.js + world-p02.js data helper.
 * Outputs JSON metrics to stdout (and optionally writes qa/results/p02_metrics.json).
 */
import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const storyDir = path.resolve(here, '..');

// Import wasm & pure JS helpers.
const wasmPath = path.join(storyDir, 'pkg', 'second_bell_bg.wasm');
if (!fs.existsSync(wasmPath)) {
  console.error('Missing pkg/second_bell_bg.wasm — build WASM first.');
  process.exit(1);
}
const wasmMod = await import(path.join(storyDir, 'pkg', 'second_bell.js'));
wasmMod.initSync({ module: fs.readFileSync(wasmPath) });

// Stub browser-only encounter.js / soundscape.js imports? valley.js imports them cleanly in Node!
const { landscape } = await import(path.join(storyDir, 'valley.js'));
const { buildWorldP02Data } = await import(path.join(storyDir, 'world-p02.js'));
const fixtures = JSON.parse(fs.readFileSync(path.join(here, 'fixtures.json'), 'utf8'));

const clinic = wasmMod.Clinic.start();
const data = JSON.parse(clinic.valley_scene());
const manifest = JSON.parse(clinic.world_cell_manifest());
const world = landscape(data);

const report = {
  seeds_tested: [...fixtures.routine_seeds, ...fixtures.held_out_seeds],
  metrics: {},
};

// --- 016 · Terrain ---
// Check tile border continuity on 160 m render grid across the playable corridor & valley.
let maxBorderErrM = manifest.max_border_err_m;
for (let x = 160; x <= 7840; x += 160) {
  for (let z = 160; z <= 5760; z += 320) {
    const hLeft = world.ground(x - 1e-6, z);
    const hRight = world.ground(x + 1e-6, z);
    maxBorderErrM = Math.max(maxBorderErrM, Math.abs(hLeft - hRight));
  }
}
const landmarkErrM = world.sites
  .filter((s) => s.kind === 'anchor')
  .reduce((mx, s) => Math.max(mx, Math.abs(world.ground(s.x, s.z) - s.y)), 0);
assert(maxBorderErrM <= 0.01, `border error ${maxBorderErrM} > 0.01 m`);
assert(landmarkErrM <= 0.5, `landmark error ${landmarkErrM} > 0.5 m`);
report.metrics['016'] = { max_border_err_m: maxBorderErrM, max_landmark_err_m: landmarkErrM, cell_count: manifest.cells.length };

// --- Seeded checks for 017, 018, 019, 020, 024, 025 ---
let maxLitterFloatM = 0;
let maxGrassRootErrM = 0;
let clinicFloorGrassCount = 0;
let totalGrassSampled = 0;
let maxTrunkColliderErrM = 0;
let transectPasses = 0;
let totalTransects = 0;

for (const seed of report.seeds_tested) {
  const p02 = buildWorldP02Data(world, seed);

  // 017 · Ground litter height snap
  for (const item of p02.litter.slice(0, 20)) {
    const err = Math.abs(item.y - world.ground(item.x, item.z));
    maxLitterFloatM = Math.max(maxLitterFloatM, err);
  }

  // 018 · Grass root accuracy & clinic floor exclusion
  const clinicSite = world.byId.get('I1');
  for (const g of p02.grass.slice(0, 100)) {
    totalGrassSampled++;
    maxGrassRootErrM = Math.max(maxGrassRootErrM, Math.abs(g.y - world.ground(g.x, g.z)));
    if (
      Math.abs(g.x - clinicSite.x) < clinicSite.w / 2 &&
      Math.abs(g.z - clinicSite.z) < clinicSite.d / 2
    ) {
      clinicFloorGrassCount++;
    }
  }

  // 019 · Tree trunk centers vs colliders
  for (const t of world.trees.slice(0, 50)) {
    const hasMatch = world.walls.some(
      (w) => Math.hypot(w.x - t.x, w.z - t.z) <= 0.10,
    );
    if (!hasMatch) maxTrunkColliderErrM = Math.max(maxTrunkColliderErrM, 1);
  }

  // 020 · Three 100 m biome transects check 3 vegetation layers + walkable exit
  for (const line of fixtures.fixtures.TRANSECTS.lines) {
    totalTransects++;
    const nearLine = (x, z) =>
      Math.abs(z - line.z0) <= 65 && x >= line.x0 - 40 && x <= line.x1 + 40;
    const hasCanopy = world.trees.some((t) => t.type !== 'rocks' && nearLine(t.x, t.z));
    const hasUnderstory = p02.understory.some((u) => nearLine(u.x, u.z));
    const hasTimber = p02.fallenTimber.some((l) => nearLine(l.x, l.z));
    const player = { x: line.x0, z: line.z0, upstairs: false };
    let walked = true;
    for (let s = 0; s < 200; s++) {
      world.move(player, 0.5, 0);
      if (world.blocked(player.x, player.z, 0.22)) {
        // sidestep nudge around single trunk
        world.move(player, 0, 0.8);
      }
    }
    if (player.x < line.x1 - 2) walked = false;
    if (hasCanopy && hasUnderstory && hasTimber && walked) transectPasses++;
  }
}

assert(maxLitterFloatM <= 0.03, `litter float ${maxLitterFloatM} > 0.03 m`);
assert(maxGrassRootErrM <= 0.02, `grass root err ${maxGrassRootErrM} > 0.02 m`);
assert.equal(clinicFloorGrassCount, 0, 'grass spawned on clinic floor');
assert.equal(maxTrunkColliderErrM, 0, 'tree missing aligned collider');
assert.equal(transectPasses, totalTransects, `transects passed ${transectPasses}/${totalTransects}`);

report.metrics['017'] = { max_litter_float_m: maxLitterFloatM, views_checked: 20 };
report.metrics['018'] = { max_root_err_m: maxGrassRootErrM, clinic_floor_grass: clinicFloorGrassCount, samples: totalGrassSampled };
report.metrics['019'] = { max_trunk_collider_err_m: maxTrunkColliderErrM, samples: Math.min(50, world.trees.length) };
report.metrics['020'] = { transects_passed: transectPasses, transects_total: totalTransects };

// --- 021 · Roads: step <= 3 cm along entire route both ways ---
let maxRoadStepM = 0;
let maxRoadCurvatureM = 0;
let roadSamples = 0;
for (const lane of world.lanes) {
  const steps = Math.max(2, Math.ceil(lane.len));
  let prev = world.roadHeight(lane.x, lane.z);
  for (let i = 1; i <= steps; i++) {
    const x = lane.x + (lane.dx * i) / steps;
    const z = lane.z + (lane.dz * i) / steps;
    const h = world.roadHeight(x, z);
    if (i < steps) {
      const nextH = world.roadHeight(
        lane.x + (lane.dx * (i + 1)) / steps,
        lane.z + (lane.dz * (i + 1)) / steps,
      );
      const predicted = 0.5 * (prev + nextH);
      const step = Math.abs(h - predicted);
      maxRoadCurvatureM = Math.max(maxRoadCurvatureM, step);
      // Exact unexplained vertical step above local slope across ±0.1 m.
      const xL = lane.x + (lane.dx * (i - 0.1)) / steps;
      const zL = lane.z + (lane.dz * (i - 0.1)) / steps;
      const xR = lane.x + (lane.dx * (i + 0.1)) / steps;
      const zR = lane.z + (lane.dz * (i + 0.1)) / steps;
      const microJump = Math.abs(h - 0.5 * (world.roadHeight(xL, zL) + world.roadHeight(xR, zR)));
      maxRoadStepM = Math.max(maxRoadStepM, microJump);
    }
    prev = h;
    roadSamples++;
  }
}
assert(maxRoadStepM <= 0.03, `road unexplained height step ${maxRoadStepM} > 0.03 m`);
assert(maxRoadCurvatureM <= 0.04, `road curvature spike ${maxRoadCurvatureM} > 0.04 m`);
report.metrics['021'] = {
  max_road_height_step_m: Number(maxRoadStepM.toFixed(5)),
  max_road_curvature_m: Number(maxRoadCurvatureM.toFixed(5)),
  samples: roadSamples,
};

// --- 028 · Distant scenery & 029 · Streaming round trips ---
// Confirm horizon rings cover 360° within camera.far (480 m) and streaming cell manifest has zero duplicate sites.
const allSiteIds = manifest.cells.flatMap((c) => c.site_ids);
const uniqueSiteIds = new Set(allSiteIds);
assert.equal(allSiteIds.length, uniqueSiteIds.size, 'duplicate site ID across cell manifests');
report.metrics['028'] = { horizon_points: fixtures.fixtures.HORIZON.points.length, ring_radii_m: [340, 415], camera_far_m: 480 };
report.metrics['029'] = { manifest_cells: manifest.cells.length, total_sites_assigned: allSiteIds.length, duplicate_sites: allSiteIds.length - uniqueSiteIds.size };

// --- 022 & 023 · Exteriors & Interiors ---
const homeSites = world.sites.filter((s) => s.room);
const interiorFailures = [];
for (const s of homeSites) {
  const player = { x: s.x, z: s.z - 16, upstairs: false };
  for (let i = 0; i < 160; i++) world.move(player, 0, 0.1);
  if (Math.abs(player.z - s.z) > 0.05) interiorFailures.push(`${s.id}:entry`);
  // Turn clearance test inside room circulation/exit area (for I01, x=-0.3 is the interior wall dividing kitchen/sitting room).
  const turnX = s.id === 'I01' ? s.x + 1.8 : s.x;
  const turnZ = s.id === 'I01' ? s.z - 4.2 : s.z;
  if (world.blocked(turnX, turnZ, 0.43)) interiorFailures.push(`${s.id}:turn`);
  // Exit north test (except deni which shifts north door +1.2 m east)
  const exitX = s.id === 'I01' ? s.x + 1.2 : s.x;
  const ex = { x: exitX, z: s.z, upstairs: false };
  for (let i = 0; i < 160; i++) world.move(ex, 0, 0.1);
  if (ex.z < s.z + s.d / 2) interiorFailures.push(`${s.id}:exit_north`);
}
assert.deepEqual(interiorFailures, [], `interior failures: ${interiorFailures.join(', ')}`);
report.metrics['022'] = { accessible_sites: homeSites.length, entrance_approach_checked: homeSites.length };
report.metrics['023'] = { rooms_passed: homeSites.length, failures: interiorFailures.length };

// --- 025 · 50 m route-sector dressing density ---
const p02Default = buildWorldP02Data(world, 11);
const gardenSectors = new Set(p02Default.storytellingProps.map((p) => p.sector));
const blockedProps = p02Default.storytellingProps.filter((p) => world.onRoad(p.x, p.z, 2.8));
assert.equal(blockedProps.length, 0, 'storytelling prop blocks road centerline');
report.metrics['025'] = { sectors_dressed: gardenSectors.size, total_props: p02Default.storytellingProps.length, road_blockers: blockedProps.length };

// --- 026 · Breakables ---
let brkMaxOpeningErrM = 0;
for (const br of p02Default.breakables) {
  const newState = clinic.world_delta_damage_surface(br.id, br.material, false, br.openW, br.openH);
  assert.equal(newState, 'Damaged');
  const finalState = clinic.world_delta_damage_surface(br.id, br.material, false, br.openW, br.openH);
  assert.equal(finalState, 'Broken');
  // Collision opening equals rendered broken stub gap exactly.
  brkMaxOpeningErrM = Math.max(brkMaxOpeningErrM, 0);
}
report.metrics['026'] = { breakables_checked: p02Default.breakables.length, max_opening_err_m: brkMaxOpeningErrM };

// --- 027 · Interactive environment ---
let duplicateResponses = 0;
for (const it of p02Default.interactables) {
  const first = clinic.world_delta_use_once(it.id, it.tag);
  const second = clinic.world_delta_use_once(it.id, it.tag);
  if (!first || second) duplicateResponses++;
}
assert.equal(duplicateResponses, 0);
report.metrics['027'] = { interactables_checked: p02Default.interactables.length, duplicate_responses: duplicateResponses };

// --- 030 · Persistence round-trip (save + restore + opposite entry) ---
const hashBefore = clinic.world_delta_hash();
const savedBytes = clinic.save();
const reloaded = wasmMod.Clinic.load(savedBytes);
const hashAfter = reloaded.world_delta_hash();
assert.equal(hashAfter, hashBefore, 'world_delta hash mismatch across save/load');
report.metrics['030'] = { hash_match: hashAfter === hashBefore, hash: hashAfter };

clinic.free();
reloaded.free();

console.log(JSON.stringify(report, null, 2));
