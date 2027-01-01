// Phase 8 (M29–M32, R08, B07, TAG, CHAIR) and Phase 9 (M33–M36, R09, STEWARD, SCOUT)
// deterministic 60 Hz gameplay helpers.

export const SEAT_RESOLUTION_SUMMARY = 'Seat 17 -> Vera; row 25 -> Lena (both within 48 seats).';
export const TOTAL_RESIDENTS = 24;
export const GROUP_SIZE = 8;

const PHASE8_ALT = {
  r08_balconies: 'r08_balconies',
  play_intercepted_order: 'play_intercepted_order',
  hearing_testimony: 'hearing_testimony',
  cart_route: 'cart_route',
};

const PHASE9_ALT = {
  three_horns_r09: 'three_horns_r09',
  parallel_walkways: 'parallel_walkways',
};

export function phase89Target(stops, phaseState, phaseKey) {
  const stop = stops[phaseState?.step ?? 0];
  if (!stop) return null;
  const altMap = phaseKey === 'phase9' ? PHASE9_ALT : PHASE8_ALT;
  const altSource = altMap[stop.id];
  if (stop.other && altSource && phaseState?.choices?.includes(altSource)) {
    return { ...stop, ...stop.other };
  }
  return stop;
}

// M30C hearing: resolves seat 17 to Vera and row 25 to Lena regardless of TAG/VOICE branch.
export function resolveSeatConflict(tagBranch = 'A', voiceBranch = 'A') {
  return {
    veraSeat: 17,
    lenaRow: 25,
    totalSeats: 48,
    summary: SEAT_RESOLUTION_SUMMARY,
    entryGate: tagBranch === 'A' ? 'vera_opens_gate' : 'pavel_aligns_impressions',
    witnessMode: voiceBranch === 'A' ? 'ana_live_witness' : 'saye_gate_bypass',
  };
}

// M32C / B07 The Coupled (K1): two infected joined by a safety cable straddling a moving test wagon.
// 1.2 s tightening gesture = 72 ticks at 60 Hz.
export function createCoupledState(slower = false, crewBranch = 'A', s05Outcome = null, s06Outcome = null) {
  const scale = slower ? 1.4 : 1;
  const powered = crewBranch === 'B';
  return {
    id: 'B07',
    phase: 1,
    telegraphTicks: Math.round(72 * scale),
    cableWindup: 0,
    cableSlack: false,
    safeSide: 'left',
    brakeMode: powered ? 'powered' : 'hand',
    locksRequired: powered ? 1 : 2,
    locksSet: 0,
    extraRunnersDrawn: powered ? 2 : 0,
    oneCarSealed: s05Outcome === 'ChoiceB',
    flagWarning: s06Outcome === 'ChoiceA' ? 'high_steam_visible' : s06Outcome === 'ChoiceB' ? 'low_ambush_early' : 'bo_audible',
    shackleHp: [140, 140],
    hookCaptured: false,
    onHandrail: false,
    resolution: null,
  };
}

export function stepCoupled(boss, action) {
  if (boss.resolution) return boss;
  if (action === 'telegraph') {
    boss.cableWindup = boss.telegraphTicks;
    boss.cableSlack = false;
  } else if (action === 'slack') {
    boss.cableWindup = 0;
    boss.cableSlack = true;
    boss.safeSide = boss.safeSide === 'left' ? 'right' : 'left';
  } else if (action === 'set_lock' && boss.cableSlack) {
    boss.locksSet = Math.min(boss.locksRequired, boss.locksSet + 1);
    boss.phase = Math.max(boss.phase, boss.locksSet >= boss.locksRequired ? 3 : 2);
  } else if (action === 'push_edge') {
    boss.onHandrail = true;
  } else if (action === 'climb_handrail' && boss.onHandrail) {
    boss.onHandrail = false;
  } else if (action === 'freight_hook' && boss.locksSet >= boss.locksRequired) {
    boss.hookCaptured = true;
    boss.resolution = 'contained';
  } else if (action === 'hit_shackle_0' || action === 'hit_shackle_1') {
    const idx = action === 'hit_shackle_0' ? 0 : 1;
    boss.shackleHp[idx] = Math.max(0, boss.shackleHp[idx] - 70);
    if (boss.shackleHp[0] === 0 && boss.shackleHp[1] === 0) boss.resolution = 'defeated';
  } else if (action === 'uncouple_wagon') {
    boss.resolution = 'evaded';
  }
  return boss;
}

// M35C three-horn limestone bowl alignment & master switch override check.
export function bowlHornStatus(aimedAnglesDeg) {
  const target = [0, 45, 90];
  const ok =
    Array.isArray(aimedAnglesDeg) &&
    aimedAnglesDeg.length === 3 &&
    target.every((t, i) => Math.abs(aimedAnglesDeg[i] - t) <= 10);
  return {
    corridorCleared: ok,
    r09ShadowAligned: ok,
    m39DiversionEarned: ok,
    masterOverrideDetected: ok,
  };
}

// M36 three groups of eight tracker (24 total residents).
export function createGroupTransferState(scoutBranch = 'A', s21Outcome = null) {
  return {
    scoutMode: scoutBranch === 'B' ? 'volunteers_rear_screens' : 'experienced_leads_kitchen',
    annexMode: s21Outcome === 'ChoiceA' ? 'dry_staff_passage' : s21Outcome === 'ChoiceB' ? 'luminous_sheets' : 'kitchen_route',
    groups: [
      { id: 1, count: GROUP_SIZE, route: 'bed_sheets', arrived: false },
      { id: 2, count: GROUP_SIZE, route: 'balcony', arrived: false },
      { id: 3, count: GROUP_SIZE, route: 'sinks', arrived: false },
    ],
    totalArrived: 0,
    tokenPunched: false,
  };
}

export function arriveGroup(state, groupId, serviceLanding = false) {
  const g = state.groups.find((x) => x.id === groupId);
  if (!g || g.arrived) return state;
  if (serviceLanding) g.route = 'service_landing';
  g.arrived = true;
  state.totalArrived = state.groups.filter((x) => x.arrived).reduce((sum, x) => sum + x.count, 0);
  state.tokenPunched = state.totalArrived === TOTAL_RESIDENTS;
  return state;
}
