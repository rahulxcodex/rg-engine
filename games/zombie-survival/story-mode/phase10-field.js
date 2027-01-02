// Phase 10 (M37–M40, B08 The Choir, certificate board, departures, and shared 60 s ending)
// deterministic 60 Hz gameplay helpers.

export const TOTAL_RESIDENTS = 48;
export const TOTAL_WORKERS = 24;
export const TOTAL_MANIFEST_PEOPLE = TOTAL_RESIDENTS + TOTAL_WORKERS;
export const RELAY_OPERATORS = 12;

export function phase10Target(stops, phaseState) {
  return stops[phaseState?.step ?? 0] ?? null;
}

// M37D certificate board evaluator matching Rust phase10::evaluate_certificate_board.
export function evaluateCertificateBoard(certificates = [], sideOutcomes = {}) {
  const held = new Set(certificates);
  const spent = (code) => {
    const out = sideOutcomes[code];
    return out === 'ChoiceB' || out === 'Skipped' || out === 'LateTurnInB';
  };
  const specs = [
    ['LINE', 'S09', 'H2', 'S19', 'B2', 'Deni: I’ve heard the other side.', 'Bela has copper at H2. I can dig another line at B2.', 'loose plug'],
    ['BRAKE', 'S05', 'K1', 'S16', 'E2', 'Bo: Held under load.', 'Try the trial slope at K1 or Yun’s poles at E2.', 'cracked governor'],
    ['WITNESS', 'S08', 'L3', 'S14', 'F3', 'Pavel: There’s a name under the test.', 'Yara at the ferry or my register in the baths.', 'pulled-out empty chair'],
  ];
  const rows = specs.map(([certificate, sourceA, locationA, sourceB, locationB, presentLine, missingLine, missingProp]) => {
    const present = held.has(certificate);
    const sourceASpent = spent(sourceA);
    const sourceBSpent = spent(sourceB);
    const bothSpent = !present && sourceASpent && sourceBSpent;
    const dialogue = present
      ? presentLine
      : bothSpent
        ? 'Rafi: That work went elsewhere. We’ll prepare the ridge.'
        : missingLine;
    return { certificate, present, sourceA, locationA, sourceASpent, sourceB, locationB, sourceBSpent, bothSpent, dialogue, missingProp };
  });
  const secondBellUnlocked = rows.every((r) => r.present);
  const lockedReasons = rows
    .filter((r) => !r.present)
    .map((r) => (r.bothSpent ? `${r.certificate}: both sources spent` : `${r.certificate}: missing (${r.missingProp})`));
  return { rows, secondBellUnlocked, lockedReasons };
}

// M40B departure manifest enforcing 48 + 24 = 72 unique people (excluding 12 relay operators and Lev).
export function buildDepartureManifest(branch = 'THE_LIST') {
  const residents = Array.from({ length: TOTAL_RESIDENTS }, (_, i) => `RES${String(i + 1).padStart(2, '0')}`);
  const workers = Array.from({ length: TOTAL_WORKERS }, (_, i) => `W${String(i + 1).padStart(2, '0')}`);
  if (branch === 'THE_SWAP') {
    const trainIds = [...residents.slice(0, 24), ...workers];
    const ridgeIds = residents.slice(24);
    return {
      branch,
      trainIds,
      ridgeIds,
      cableLoads: [],
      clinicPowerOff: false,
      excludedRelayOperators: RELAY_OPERATORS,
      excludedLev: true,
      totalUniquePeople: new Set([...trainIds, ...ridgeIds]).size,
    };
  }
  if (branch === 'SECOND_BELL') {
    const cableLoads = [workers.slice(0, 8), workers.slice(8, 16), workers.slice(16, 24)];
    return {
      branch,
      trainIds: residents,
      ridgeIds: [],
      cableLoads,
      clinicPowerOff: true,
      excludedRelayOperators: RELAY_OPERATORS,
      excludedLev: true,
      totalUniquePeople: new Set([...residents, ...cableLoads.flat()]).size,
    };
  }
  return {
    branch: 'THE_LIST',
    trainIds: residents,
    ridgeIds: workers,
    cableLoads: [],
    clinicPowerOff: false,
    excludedRelayOperators: RELAY_OPERATORS,
    excludedLev: true,
    totalUniquePeople: new Set([...residents, ...workers]).size,
  };
}

// M39C / B08 The Choir (D2): 3 gantries, live horn feed, 3 groups of 4 across moving gates,
// 2 closing shutters, loose tape, and audible-gap stop lever.
// Reversal warning = 2 s = 120 ticks at 60 Hz.
export function createChoirState(opts = {}) {
  const scale = opts.slower ? 1.4 : 1;
  return {
    id: 'B08',
    phase: 1,
    reversalWarnTicks: Math.round(120 * scale),
    needleFalling: false,
    liveHornCut: false,
    groupsAcross: 0, // 0..=3 (3 × 4 = 12 rear-guard operators)
    shuttersPassed: 0, // 0..=2
    tapeCarried: false,
    diversionActive: Boolean(opts.m35Diversion),
    observersActive: opts.s23Outcome === 'ChoiceA',
    reflectiveTrail: opts.s23Outcome === 'ChoiceB',
    s24Mode: opts.s24Outcome === 'ChoiceA' ? 'inez_warning' : opts.s24Outcome === 'ChoiceB' ? 'blank_air' : 'manual',
    chairMode: opts.chairBranch === 'B' ? 'recorded_objection' : 'live_order',
    highWalkway: false,
    priorGatesPreserved: true,
    resolution: null,
  };
}

export function stepChoir(boss, action) {
  if (boss.resolution) return boss;
  if (action === 'enter_high_walkway') {
    boss.highWalkway = true;
  } else if (action === 'needle_fall') {
    boss.needleFalling = true;
  } else if (action === 'cut_live_horn' && boss.needleFalling) {
    boss.liveHornCut = true;
    boss.phase = Math.max(boss.phase, 2);
  } else if (action === 'send_group_of_4' && boss.liveHornCut && boss.groupsAcross < 3) {
    boss.groupsAcross += 1;
    if (boss.groupsAcross === 3) boss.phase = Math.max(boss.phase, 3);
  } else if (action === 'missed_timing') {
    // Missed timing reopens only the last loop and never resets prior gates.
    boss.needleFalling = false;
    boss.priorGatesPreserved = true;
  } else if (action === 'pass_shutter' && boss.groupsAcross === 3 && boss.shuttersPassed < 2) {
    boss.tapeCarried = true;
    boss.shuttersPassed += 1;
  } else if (action === 'pull_stop_lever_contain' && boss.shuttersPassed === 2) {
    boss.resolution = 'contained';
  } else if (action === 'pull_stop_lever_defeat' && boss.highWalkway && boss.liveHornCut) {
    boss.resolution = 'defeated';
  }
  return boss;
}

// M40C Second Bell 3-load cable desk helper (W01-08, W09-16, W17-24).
export function createCableLoadState() {
  return {
    loads: [
      { id: 1, workers: 'W01-W08', docked: false, clipSet: false, bellRung: false },
      { id: 2, workers: 'W09-W16', docked: false, clipSet: false, bellRung: false },
      { id: 3, workers: 'W17-W24', docked: false, clipSet: false, bellRung: false },
    ],
    clinicPowerOff: false,
    allDocked: false,
  };
}

export function stepCableLoad(state, loadId) {
  const load = state.loads.find((l) => l.id === loadId);
  if (!load || load.docked) return state;
  load.docked = true;
  load.clipSet = true;
  if (loadId === 1) state.clinicPowerOff = true;
  if (loadId === 3) load.bellRung = true;
  state.allDocked = state.loads.every((l) => l.docked);
  return state;
}

// Structured M40B hinged departure board mirror (3 leaves, 48 holes, 4 groups, 3 spring clips).
export function createDepartureBoardState() {
  return {
    hingedLeaves: 3,
    holeCount: 48,
    cardGroups: ['Medical 01-24', 'Resident 25-48', 'Worker W01-W12', 'Worker W13-W24'],
    springClips: [false, false, false],
    expandedGroup: null,
    inspectedCardId: null,
    readbackComplete: false,
    accessibleSinglePress: true,
  };
}

// Per-branch M40C errand step checklists mirroring Rust phase10::errand_steps_for.
export const ERRAND_STEPS_BY_BRANCH = Object.freeze({
  THE_LIST: Object.freeze([
    'six_windows',
    'kettle_and_stamp',
    'twenty_four_lamps',
    'accessible_bed_layout',
    'letter',
    'winter_order',
  ]),
  THE_SWAP: Object.freeze([
    'boarding_order_24_24',
    'two_baggage_passes',
    'lena',
    'kettle',
    'steward',
    'names_25_48_ordered',
    'register',
    'schoolroom_confession_dependent',
  ]),
  SECOND_BELL: Object.freeze([
    'witness_selected',
    'load_1_clinic_blackout',
    'load_2_return_hesitation',
    'load_3_ana_and_bell',
    'medicine_delivery',
    'radio_count',
  ]),
});

// M40D shared 60-second clinic memorial timeline (all 3 departures converge here).
export function buildSharedEndingTimeline({ voiceBranch = 'A', chairBranch = 'A', waitForInez = false } = {}) {
  return {
    durationSeconds: 60,
    sliverQuiet: true,
    autoGesturesDisabled: true,
    humanTwoTapVerified: true,
    segments: [
      {
        start: 0,
        end: 15,
        id: 'memorial',
        audio: voiceBranch === 'A' ? 'lev_uncut_admission' : 'ana_copy_missing_six_seconds',
      },
      {
        start: 15,
        end: 26,
        id: 'ledger',
        audio: chairBranch === 'A' ? 'saye_dictates_forty_eight' : 'pavel_questions_seventeen',
      },
      {
        start: 26,
        end: 40,
        id: 'cup_hook',
        audio: 'inez_and_lev_cup_exchange',
      },
      {
        start: 40,
        end: 57,
        id: 'two_taps',
        audio: waitForInez ? 'inez_initiates_two_taps' : 'lev_taps_twice_living_reply',
      },
      {
        start: 57,
        end: 60,
        id: 'empty_door',
        promptsVisible: false,
      },
    ],
  };
}
