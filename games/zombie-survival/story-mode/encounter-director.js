/**
 * Data-driven encounter directors beyond the opening missions (M03+).
 * Keeps M01/M02 opening encounter logic untouched while defining deterministic,
 * district-scoped encounter zones, wave caps, and fallback patrol anchors.
 */

export const DISTRICT_DIRECTORS = [
  {
    id: 'dir_M03_cottage_perimeter',
    mission: 3,
    district: 'I',
    anchor: 'I4',
    radiusM: 55,
    maxActive: 3,
    allowedKinds: ['Walker', 'Runner'],
    elevationOffsetM: 0,
    trigger: 'approach_anchor',
  },
  {
    id: 'dir_M04_clinic_power',
    mission: 4,
    district: 'I',
    anchor: 'I1',
    radiusM: 48,
    maxActive: 4,
    allowedKinds: ['Walker', 'Listener'],
    elevationOffsetM: 0,
    trigger: 'decision_power',
  },
  {
    id: 'dir_M06_market_courtyard',
    mission: 6,
    district: 'J',
    anchor: 'J1',
    radiusM: 60,
    maxActive: 5,
    allowedKinds: ['Walker', 'Runner', 'Breaker'],
    elevationOffsetM: 0,
    trigger: 'approach_anchor',
  },
  {
    id: 'dir_M09_quarry_rim',
    mission: 9,
    district: 'E',
    anchor: 'E3',
    radiusM: 70,
    maxActive: 5,
    allowedKinds: ['Walker', 'Brute', 'Sleeper'],
    elevationOffsetM: 4.5,
    trigger: 'approach_anchor',
  },
  {
    id: 'dir_M11_lake_lock',
    mission: 11,
    district: 'C',
    anchor: 'C1',
    radiusM: 65,
    maxActive: 4,
    allowedKinds: ['Walker', 'Wader'],
    elevationOffsetM: -1.2,
    trigger: 'approach_anchor',
  },
  {
    id: 'dir_M16_rail_station',
    mission: 16,
    district: 'K',
    anchor: 'K2',
    radiusM: 75,
    maxActive: 6,
    allowedKinds: ['Walker', 'Runner', 'BellCarrier'],
    elevationOffsetM: 0,
    trigger: 'decision_names',
  },
  {
    id: 'dir_M24_spillway_watch',
    mission: 24,
    district: 'D',
    anchor: 'D4',
    radiusM: 80,
    maxActive: 6,
    allowedKinds: ['Walker', 'Clinger', 'Listener'],
    elevationOffsetM: 6.0,
    trigger: 'approach_anchor',
  },
  {
    id: 'dir_M30_ridge_post',
    mission: 30,
    district: 'B',
    anchor: 'B2',
    radiusM: 65,
    maxActive: 5,
    allowedKinds: ['Walker', 'Runner', 'Shadow'],
    elevationOffsetM: 8.5,
    trigger: 'decision_chair',
  },
];

export function selectActiveDirectors(mission, pos, world) {
  if (!mission || mission <= 2 || !pos || !world?.byId) return [];
  const active = [];
  for (const dir of DISTRICT_DIRECTORS) {
    if (mission < dir.mission) continue;
    const site = world.byId.get(dir.anchor);
    if (!site) continue;
    const dist = Math.hypot(pos.x - site.x, pos.z - site.z);
    if (dist <= dir.radiusM) {
      active.push({
        ...dir,
        distanceM: dist,
        center: { x: site.x, z: site.z, y: site.y ?? world.ground?.(site.x, site.z) ?? 0 },
      });
    }
  }
  return active;
}

export function createDirectorState(seed = 71) {
  return { seed, spawnedIds: new Set(), cooldownTicks: 0 };
}

export function stepDirector(state, director, pos, world, nowTick = 0) {
  if (!state || !director || !pos) return [];
  if (state.cooldownTicks > 0) {
    state.cooldownTicks--;
    return [];
  }
  const key = `${director.id}:${director.mission}`;
  if (state.spawnedIds.has(key)) return [];
  state.spawnedIds.add(key);
  state.cooldownTicks = 180;

  // Deterministic perimeter spawn points snapped to true terrain elevation + director offset.
  const out = [];
  const count = Math.max(0, director.maxActive);
  for (let i = 0; i < count; i++) {
    const angle = ((i * 2 * Math.PI) / Math.max(1, count)) + (state.seed % 17) * 0.1;
    const radius = Math.min(director.radiusM * 0.55, 22 + (i % 2) * 6);
    const x = director.center.x + Math.cos(angle) * radius;
    const z = director.center.z + Math.sin(angle) * radius;
    const baseY = world.ground ? world.ground(x, z) : director.center.y;
    const y = baseY + (director.elevationOffsetM ?? 0);
    const kind = director.allowedKinds[i % director.allowedKinds.length];
    out.push({ id: `${director.id}_${i}`, kind, x, y, z, spawnedAt: nowTick });
  }
  return out;
}
