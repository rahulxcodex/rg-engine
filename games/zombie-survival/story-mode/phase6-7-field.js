// Phase 6 (M21–M24, S19–S22, R06, B05) and Phase 7 (M25–M28, S23–S24, R07, B06)
// deterministic 60 Hz gameplay helpers.

export const PRE_CUT_DIRECTIVE = 'Clear the square after a second bell from the far end.';
export const EDITED_PA_PHRASE = 'Clear the square.';
export const SIX_MISSING_SECONDS_TICKS = 360;

const PHASE6_ALT = {
  r06_chair: 'r06_chair',
  splice_phrase: 'splice_phrase',
  infirmary_supplies: 'infirmary_supplies',
};

const PHASE7_ALT = {
  r07_flag: 'r07_flag',
  seal_bypass: 'seal_bypass',
  penstock_descent: 'penstock_descent',
  furnace_islands: 'furnace_islands',
};

export function phase67Target(stops, jobs, phaseState, jobIndex, phaseKey) {
  const job = jobs[jobIndex];
  const taskIdx = phaseState?.jobs?.[jobIndex] ?? 0;
  if (job && taskIdx < job.tasks.length) return job.tasks[taskIdx];
  const stop = stops[phaseState?.step ?? 0];
  if (!stop) return null;
  const altMap = phaseKey === 'phase7' ? PHASE7_ALT : PHASE6_ALT;
  const altSource = altMap[stop.id];
  if (stop.other && altSource && phaseState?.choices?.includes(altSource)) {
    return { ...stop, ...stop.other };
  }
  return stop;
}

export function availablePhase67Jobs(jobs, state, phaseKey) {
  const completed = (state.mission ?? 41) - 1;
  const progress = state[phaseKey]?.jobs ?? jobs.map(() => 0);
  return jobs.flatMap((job, i) => {
    const resolved = state.side?.[job.sideId];
    const done = resolved && !['Unstarted', 'Deferred'].includes(resolved);
    return completed >= job.opensAfter && !done && progress[i] < job.tasks.length ? [i] : [];
  });
}

// M22C tape splice: both VOICE branches restore the exact same pre-cut directive.
export function spliceTapeOrder(stripOrder) {
  const canonical = ['date-1', 'date-2', 'date-3'];
  const ok =
    Array.isArray(stripOrder) &&
    stripOrder.length === 3 &&
    canonical.every((id, i) => stripOrder[i] === id);
  return {
    matched: ok,
    directive: ok ? PRE_CUT_DIRECTIVE : EDITED_PA_PHRASE,
    missingSeconds: ok ? 6 : 0,
  };
}

// M23B/C flood gauge readings: returns safe walkway status at given surge height (m).
export function floodWalkwayStatus(surgeM) {
  return {
    lowerPathFlooded: surgeM >= 1.8,
    dumbwaiterRequired: surgeM >= 1.8,
    upperWalkwayDry: surgeM < 3.4,
    stormStage: surgeM >= 3.0 ? 'SpillWarning' : 'Rising',
  };
}

// M25B counterweight hall (60 Hz ticks): safe movement on the slack stroke only.
export function counterweightCycle(ticks) {
  const phase = ticks % 240;
  return {
    stroke: phase < 120 ? 'down' : 'slack',
    safeToCross: phase >= 120,
    contraryFlagRising: phase >= 150 && phase < 210,
  };
}

// M26C warehouse light rows: alternating row power exposes Shadow (INF10) while BellCarrier (INF09) guards bay.
export function warehouseRowLight(activeRow, shadowRow, bellStrapCut = false) {
  const shadowExposed = activeRow !== shadowRow;
  return {
    activeRow,
    shadowExposed,
    shadowWindupTicks: shadowExposed ? 60 : 30,
    bellAlertRadiusM: bellStrapCut ? 0 : 45,
  };
}

// B05 The Bathers (C3, M24C): whistle + lit lane number (90t), two valves, drop dividers or 3x75 float hp.
export function createBathersState(slower = false) {
  const scale = slower ? 1.4 : 1;
  return {
    id: 'B05',
    phase: 1,
    telegraphTicks: Math.round(90 * scale),
    rushWindup: 0,
    laneLit: 0,
    valvesTurned: [false, false],
    waterLevel: 1.0,
    dividersDropped: false,
    floatHp: [75, 75, 75],
    resolution: null,
  };
}

export function stepBathers(boss, action) {
  if (boss.resolution) return boss;
  if (action === 'telegraph') {
    boss.rushWindup = boss.telegraphTicks;
    boss.laneLit = (boss.laneLit % 3) + 1;
  } else if (action === 'valve_0' || action === 'valve_1') {
    const idx = action === 'valve_0' ? 0 : 1;
    boss.valvesTurned[idx] = true;
    const count = boss.valvesTurned.filter(Boolean).length;
    boss.waterLevel = count === 2 ? 0.0 : 0.45;
    boss.phase = Math.max(boss.phase, count === 2 ? 3 : 2);
  } else if (action === 'drop_dividers' && boss.valvesTurned[0] && boss.valvesTurned[1]) {
    boss.dividersDropped = true;
    boss.resolution = 'contained';
  } else if (action.startsWith('hit_float_')) {
    const idx = Number(action.slice(-1));
    if (idx >= 0 && idx < 3) {
      boss.floatHp[idx] = Math.max(0, boss.floatHp[idx] - 25);
      if (boss.floatHp.every((hp) => hp === 0)) boss.resolution = 'defeated';
    }
  } else if (action === 'drain_escape' && boss.waterLevel === 0) {
    boss.resolution = 'evaded';
  }
  return boss;
}

// B06 The Apron (H3, M28C): orange reflection (102t sweep), two quench bays, steam tracking, 260 rivet hp.
export function createApronState(slower = false, s09Outcome = null) {
  const scale = slower ? 1.4 : 1;
  return {
    id: 'B06',
    phase: 1,
    telegraphTicks: Math.round(102 * scale),
    sweepWindup: 0,
    baysCooled: [false, false],
    steamActive: false,
    rivetHp: 260,
    craneCoverAvailable: s09Outcome === 'ChoiceA' || s09Outcome === 'ChoiceB',
    resolution: null,
  };
}

export function stepApron(boss, action) {
  if (boss.resolution) return boss;
  if (action === 'telegraph') {
    boss.sweepWindup = boss.telegraphTicks;
  } else if (action === 'cool_bay_0' || action === 'cool_bay_1') {
    const idx = action === 'cool_bay_0' ? 0 : 1;
    boss.baysCooled[idx] = true;
    boss.steamActive = true;
    const count = boss.baysCooled.filter(Boolean).length;
    boss.phase = Math.max(boss.phase, count === 2 ? 3 : 2);
  } else if (action === 'close_outer_gate' && boss.baysCooled[0] && boss.baysCooled[1]) {
    boss.resolution = 'contained';
  } else if (action === 'hit_rivets') {
    boss.rivetHp = Math.max(0, boss.rivetHp - 65);
    if (boss.rivetHp === 0) boss.resolution = 'defeated';
  } else if (action === 'crane_crossing') {
    boss.resolution = 'evaded';
  }
  return boss;
}
