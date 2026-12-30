import {terrainSpacing} from '../terrain-grid.js';
/**
 * Compare visual mesh height (matching valley-render.js triangle sampling) against
 * collision ground height every 0.25 m along road edges, thresholds, and stair landings.
 * Flags settled gaps above 5 cm (0.05 m).
 */

export function sampleMeshHeight(x, z, groundFn, cellSizeM = 2.5) {
  cellSizeM = terrainSpacing(x, z, cellSizeM);
  const gx = Math.floor(x / cellSizeM) * cellSizeM;
  const gz = Math.floor(z / cellSizeM) * cellSizeM;
  const u = (x - gx) / cellSizeM;
  const v = (z - gz) / cellSizeM;
  const sw = groundFn(gx, gz);
  const se = groundFn(gx + cellSizeM, gz);
  const nw = groundFn(gx, gz + cellSizeM);
  const ne = groundFn(gx + cellSizeM, gz + cellSizeM);
  return u + v <= 1 ? sw + (se - sw) * u + (nw - sw) * v : ne + (nw - ne) * (1 - u) + (se - ne) * (1 - v);
}

export function checkTerrainSeams(world, { stepM = 0.25, maxGapM = 0.05, cellSizeM = 2.5 } = {}) {
  const gaps = [];
  let checked = 0;

  // Sample the terrain under both shoulders of every lane, including West Road.
  for (const lane of world.lanes) {
    const len = Math.max(0.25, lane.len);
    const nx = lane.dz / len;
    const nz = -lane.dx / len;
    for (let d = 0; d <= len; d += stepM) {
      for (const side of [-0.4*(lane.width??8),0.4*(lane.width??8)]) {
        const x = lane.x + (lane.dx * d) / len + nx * side;
        const z = lane.z + (lane.dz * d) / len + nz * side;
        const visualY = sampleMeshHeight(x, z, world.ground, cellSizeM);
        const colY = world.ground(x, z);
        const gap = Math.abs(visualY - colY);
        checked++;
        if (gap > maxGapM) {
          gaps.push({ kind: 'road_edge', x: +x.toFixed(2), z: +z.toFixed(2), gapM: +gap.toFixed(4) });
        }
      }
    }
  }

  // Check thresholds at I1 and I01.
  for (const id of ['I1', 'I01']) {
    const s = world.byId.get(id);
    if (!s) continue;
    for (const sign of [-1, 1]) {
      for (let off = -1; off <= 1; off += stepM) {
        const x = s.x + off;
        const z = s.z + sign * (s.d / 2 + 0.5);
        const visualY = sampleMeshHeight(x, z, world.ground, cellSizeM);
        const colY = world.ground(x, z);
        const gap = Math.abs(visualY - colY);
        checked++;
        if (gap > maxGapM) {
          gaps.push({ kind: `threshold_${id}`, x: +x.toFixed(2), z: +z.toFixed(2), gapM: +gap.toFixed(4) });
        }
      }
    }
  }

  // Check terrain beneath I01 landing positions. Interior heights are tested separately.
  const i01 = world.byId.get('I01');
  if (i01) {
    for (const zOff of [-1.35, 2.7]) {
      for (let xOff = -0.5; xOff <= 0.5; xOff += stepM) {
        const x = i01.x + 2.15 + xOff;
        const z = i01.z + zOff;
        const visualY = sampleMeshHeight(x, z, world.ground, cellSizeM);
        const colY = world.ground(x, z);
        const gap = Math.abs(visualY - colY);
        checked++;
        if (gap > maxGapM) {
          gaps.push({ kind: 'landing_I01', x: +x.toFixed(2), z: +z.toFixed(2), gapM: +gap.toFixed(4) });
        }
      }
    }
  }

  return { checked, cellSizeM, maxGapM, gaps, ok: gaps.length === 0 };
}
