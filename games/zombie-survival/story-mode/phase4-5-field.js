// Phase 4 (M13–M16, S09–S14, B03) and Phase 5 (M17–M20, S15–S18, B04, B09) deterministic 60 Hz helpers.

const PHASE4_ALT = { tag_crate: 'min_access' };

export const EXCHANGE_CALL_SIGNS = ['Mill', 'Exchange', 'Ridge'];
export const WORKER_TABLES = [
  ['Alma Venn', 'Daro Kite', 'Pia Lorn', 'Ben Orel', 'Sena Fox', 'Teo Grant', 'Lia Voss', 'Abel Hart'],
  ['Mira Dane', 'Ruy Mossel', 'Ivo Kelm', 'Sofi Bell', 'Arlo Kai', 'Mae Stone', 'Jules Orr', 'Nia Oat'],
  ['Oli March', 'Tara Wynn', 'San Birch', 'Mikel Rain', 'Bea Frost', 'Leon Wood', 'Eve Noon', 'Ana Orra'],
];

export function phaseTarget(stops, jobs, phaseState, jobIndex, altMap = PHASE4_ALT) {
  const job = jobs[jobIndex];
  const taskIdx = phaseState?.jobs?.[jobIndex] ?? 0;
  if (job && taskIdx < job.tasks.length) return job.tasks[taskIdx];
  const stop = stops[phaseState?.step ?? 0];
  if (!stop) return null;
  const altSource = altMap[stop.id];
  if (stop.other && altSource && phaseState?.choices?.includes(altSource)) {
    return { ...stop, ...stop.other };
  }
  return stop;
}

export function availablePhaseJobs(jobs, state, phaseKey) {
  const completed = (state.mission ?? 41) - 1;
  const progress = state[phaseKey]?.jobs ?? jobs.map(() => 0);
  return jobs.flatMap((job, i) => {
    const resolved = state.side?.[job.sideId];
    const done = resolved && !['Unstarted', 'Deferred'].includes(resolved);
    return completed >= job.opensAfter && !done && progress[i] < job.tasks.length ? [i] : [];
  });
}

// H2 Paper Press: stopping rollers cuts mechanical drum noise so listeners disperse.
export function pressRollerNoise(pressStopped) {
  return pressStopped ? 0 : 38;
}

// M19C extractor fan cycles (60 Hz ticks): safe movement windows between two fan banks.
export function extractorFanWindow(ticks) {
  const phase = ticks % 360;
  return {
    loud: phase >= 60 && phase < 240,
    dustFalling: phase >= 180 && phase < 240,
    safeToCross: phase < 60 || phase >= 240,
  };
}

// E4 sump pump: route three distinct pulses (channel -> nest -> door).
export function createPumpState() {
  return { pulses: 0, stages: ['channel', 'nest', 'door'] };
}
export function firePumpPulse(pump) {
  if (pump.pulses >= 3) return { pulses: pump.pulses, stage: null, cleared: true };
  const stage = pump.stages[pump.pulses];
  pump.pulses += 1;
  return { pulses: pump.pulses, stage, cleared: pump.pulses === 3 };
}

// R05 Survey rim: align reflected beam within tolerance (radians).
export function mirrorAligned(angleRad, targetRad, tolerance = 0.14) {
  const diff = Math.abs(Math.atan2(Math.sin(angleRad - targetRad), Math.cos(angleRad - targetRad)));
  return diff <= tolerance;
}

// B03 The Usher (F4): cane strike (60t telegraph) -> rail stagger, mic lures, curtain catches or 2x100 buckles.
export function createUsherState(slower = false) {
  const scale = slower ? 1.4 : 1;
  return {
    id: 'B03',
    phase: 1,
    telegraphTicks: Math.round(60 * scale),
    dashWindup: 0,
    railHit: false,
    micStation: 0,
    walkersCleared: 0,
    stageCatches: [false, false],
    buckleHp: [100, 100],
    resolution: null,
  };
}
export function stepUsher(boss, action) {
  if (boss.resolution) return boss;
  if (action === 'telegraph') boss.dashWindup = boss.telegraphTicks;
  else if (action === 'rail_hit') {
    boss.dashWindup = 0;
    boss.railHit = true;
    boss.phase = Math.max(boss.phase, 2);
  } else if (action === 'move_mic') {
    boss.micStation = (boss.micStation + 1) % 3;
    boss.walkersCleared = Math.min(6, boss.walkersCleared + 3);
    if (boss.walkersCleared >= 6) boss.phase = 3;
  } else if (action === 'catch_0' || action === 'catch_1') {
    boss.stageCatches[action === 'catch_0' ? 0 : 1] = true;
    if (boss.stageCatches[0] && boss.stageCatches[1]) boss.resolution = 'contained';
  } else if (action === 'hit_buckle_0' || action === 'hit_buckle_1') {
    const i = action === 'hit_buckle_0' ? 0 : 1;
    boss.buckleHp[i] = Math.max(0, boss.buckleHp[i] - 50);
    if (boss.buckleHp[0] === 0 && boss.buckleHp[1] === 0) boss.resolution = 'defeated';
  } else if (action === 'evade') {
    boss.resolution = 'evaded';
  }
  return boss;
}

// B09 White Dog (E3, S15): white handprints (54t pounce), conveyor/bowl lure, grille or 2x80 clasps.
export function createWhiteDogState(slower = false) {
  const scale = slower ? 1.4 : 1;
  return {
    id: 'B09',
    phase: 1,
    telegraphTicks: Math.round(54 * scale),
    pounceWindup: 0,
    luredToBin: false,
    grilleClosed: false,
    claspHp: [80, 80],
    distantBark: false,
    resolution: null,
  };
}
export function stepWhiteDog(boss, action) {
  if (boss.resolution) return boss;
  if (action === 'telegraph') boss.pounceWindup = boss.telegraphTicks;
  else if (action === 'whistle') boss.distantBark = true;
  else if (action === 'lure_conveyor' || action === 'knock_bowl') {
    boss.luredToBin = true;
    boss.phase = 2;
  } else if (action === 'close_grille' && boss.luredToBin) {
    boss.grilleClosed = true;
    boss.resolution = 'contained';
  } else if (action === 'hit_clasp_0' || action === 'hit_clasp_1') {
    const i = action === 'hit_clasp_0' ? 0 : 1;
    boss.claspHp[i] = Math.max(0, boss.claspHp[i] - 40);
    if (boss.claspHp[0] === 0 && boss.claspHp[1] === 0) boss.resolution = 'defeated';
  } else if (action === 'escape_ladder') {
    boss.resolution = 'evaded';
  }
  return boss;
}

// B04 The Rigger (A3, M20C): grit shadow (84t drop, 240t stick), counterweight swap, 2-clank chain sweep, 180 pin hp.
export function createRiggerState(slower = false, s15Outcome = null) {
  const scale = slower ? 1.4 : 1;
  return {
    id: 'B04',
    phase: 1,
    telegraphTicks: Math.round(84 * scale),
    stuckTicks: 0,
    deck: 0,
    clanks: 0,
    chainSweep: false,
    pinHp: 180,
    catchAvailable: s15Outcome === 'ChoiceA',
    extraPlatform: s15Outcome === 'ChoiceB',
    resolution: null,
  };
}
export function stepRigger(boss, action) {
  if (boss.resolution) return boss;
  if (action === 'drop_miss') {
    boss.stuckTicks = 240;
    boss.phase = Math.max(boss.phase, 2);
  } else if (action === 'swap_deck') {
    boss.deck = 1 - boss.deck;
    boss.clanks = Math.min(2, boss.clanks + 1);
    boss.chainSweep = boss.clanks === 2;
    if (boss.chainSweep) boss.phase = 3;
  } else if (action === 'pull_brake') {
    boss.resolution = 'contained';
  } else if (action === 'damage_pins') {
    boss.pinHp = Math.max(0, boss.pinHp - 60);
    if (boss.pinHp === 0) boss.resolution = 'defeated';
  } else if (action === 'safety_catch') {
    boss.resolution = 'evaded';
  }
  return boss;
}
