// Unified deterministic 60 Hz Boss Encounter Director for all 10 campaign bosses (B01–B10).
// Replaces direct one-press boss outcomes with live multi-step encounter play, tells,
// checkpoints, fail-attempt hints, slower telegraphs, and non-damage + evasion + defeat paths.

import {
  createRiggerState,
  createUsherState,
  createWhiteDogState,
  stepRigger,
  stepUsher,
  stepWhiteDog,
} from './phase4-5-field.js';
import {
  createApronState,
  createBathersState,
  stepApron,
  stepBathers,
} from './phase6-7-field.js';
import { createCoupledState, stepCoupled } from './phase8-9-field.js';
import { createChoirState, stepChoir } from './phase10-field.js';

export const BOSS_SPECS = {
  B01: {
    id: 'B01',
    name: 'The Conductor',
    mission: 8,
    anchor: 'K4',
    tellTicks: 96, // 1.6 s lantern raise
    slowScale: 1.4,
    visualTell: 'Lantern arc ↑ · white/red lamp flip on striped stop',
    audioTell: 'brass_lantern_clink',
    nonDamageResolution: 'contained',
    resolutions: ['contained', 'defeated'],
    diagram: 'B01 Conductor: Lantern up (1.6 s) → step off the stripe. Guide into carriage loop, throw opposite lever, pull second charge, shut baggage cage (or break harness 240 dmg).',
    asset: 'districts/boss_B01',
  },
  B02: {
    id: 'B02',
    name: 'Net Mother',
    mission: 12,
    anchor: 'L2',
    tellTicks: 78, // 1.3 s bubble sweep
    slowScale: 1.4,
    visualTell: 'Bubble line rises under pontoon plank',
    audioTell: 'water_bubble_sweep',
    nonDamageResolution: 'contained',
    resolutions: ['contained', 'defeated'],
    diagram: 'B02 Net Mother: Bubbles rising (1.3 s) → step off the plank to the white ring. Pull port and starboard handles, then cut the net (or break both float knots 90 each).',
    asset: 'districts/boss_B02',
  },
  B03: {
    id: 'B03',
    name: 'The Usher',
    mission: 16,
    anchor: 'F4',
    tellTicks: 60, // 1.0 s cane strike -> aisle dash
    slowScale: 1.4,
    visualTell: 'Cane strike sparks & velvet braid tightens across aisle',
    audioTell: 'cane_tap_wood',
    audioTellAlt: 'cane_tap_tile',
    nonDamageResolution: 'contained',
    resolutions: ['contained', 'evaded', 'defeated'],
    diagram: 'B03 Usher: cane strike → 1.0 s aisle dash (guide into free-standing rail). Move live mic between stations to clear walkers; trip both stage catches behind the curtain or break 2 rope buckles (100 each).',
    asset: 'districts/boss_B03',
  },
  B04: {
    id: 'B04',
    name: 'The Rigger',
    mission: 20,
    anchor: 'A3',
    tellTicks: 84, // 1.4 s grit shadow drop
    stuckTicks: 240, // 4.0 s suspended recovery
    slowScale: 1.4,
    visualTell: 'Scattering grit & expanding orange hoist shadow',
    audioTell: 'hoist_chain_clank',
    nonDamageResolution: 'contained',
    resolutions: ['contained', 'evaded', 'defeated'],
    diagram: 'B04 Rigger: scattering grit & shadow → 1.4 s drop (sticks 4 s). After 2 clanks jump or duck the shin-high loose chain; pull brake over empty cradle or damage hook pins (180 total).',
    asset: 'districts/boss_B04',
  },
  B05: {
    id: 'B05',
    name: 'The Bathers',
    mission: 24,
    anchor: 'C3',
    tellTicks: 90, // 1.5 s whistle + lit lane number
    slowScale: 1.4,
    visualTell: 'Lane number lights above rippling water surface',
    audioTell: 'pool_whistle_rush',
    nonDamageResolution: 'contained',
    resolutions: ['contained', 'evaded', 'defeated'],
    diagram: 'B05 Bathers: whistle + lit lane (1.5 s). Turn both drain valves in either order to lower the pool; drop lane dividers to corral all three, drain-escape, or break 3 anchor floats (75 each).',
    asset: 'districts/boss_B05',
  },
  B06: {
    id: 'B06',
    name: 'The Apron',
    mission: 28,
    anchor: 'H3',
    tellTicks: 102, // 1.7 s orange reflection sweep
    slowScale: 1.4,
    visualTell: 'Orange molten reflection widens on casting floor',
    audioTell: 'molten_apron_scrape',
    nonDamageResolution: 'contained',
    resolutions: ['contained', 'evaded', 'defeated'],
    diagram: 'B06 Apron: orange reflection (1.7 s) before sweeping blow. Lead onto both cooling grates and quench; close outer gate, take S09 crane crossing, or hit exposed rivet clusters (260 total).',
    asset: 'districts/boss_B06',
  },
  B07: {
    id: 'B07',
    name: 'The Coupled',
    mission: 32,
    anchor: 'K1',
    tellTicks: 72, // 1.2 s cable tightening gesture
    slowScale: 1.4,
    visualTell: 'Safety cable lifts taut across painted centerline',
    audioTell: 'cable_tension_creak',
    nonDamageResolution: 'contained',
    resolutions: ['contained', 'evaded', 'defeated'],
    diagram: 'B07 Coupled: stay on one side of centerline during 1.2 s tighten. Cross while slack, set brake lock (2 hand / 1 powered per CREW), catch cable in freight hook, uncouple wagon, or break both shackles (140 each).',
    asset: 'districts/boss_B07',
  },
  B08: {
    id: 'B08',
    name: 'The Choir',
    mission: 39,
    anchor: 'D4-D1',
    tellTicks: 120, // 2.0 s gate reversal warning
    slowScale: 1.4,
    visualTell: 'Vibrating horn cone, alternating white bars, red needle drop, gate chain tension',
    audioTell: 'horn_needle_drop',
    nonDamageResolution: 'contained',
    resolutions: ['contained', 'defeated'],
    // Scripted traversal across relay D4 -> gantry D2 -> bell platform D1.
    waypoints: [
      { id: 'D4', label: 'Gantry 1 · Relay mouth (D4)', x: 6644, z: 4662 },
      { id: 'D2', label: 'Gantry 2 · Gate bridge (D2)', x: 7152, z: 5662 },
      { id: 'D1', label: 'Gantry 3 · Bell platform (D1)', x: 6352, z: 5328 },
    ],
    diagram: 'B08 The Choir: (1) Watch vibrating cone and white bars; cut live horn when red needle falls. (2) Warning lamp & chain tension precede reversal by 2 s; send 3 groups of 4 across. (3) Pass 2 closing shutters with loose tape and pull stop lever in audible gap. High walkway remains viable without ammo.',
    asset: 'districts/boss_B08',
  },
  B09: {
    id: 'B09',
    name: 'White Dog',
    mission: 17,
    anchor: 'E3',
    tellTicks: 54, // 0.9 s pounce
    slowScale: 1.4,
    visualTell: 'White lime handprints appear on hopper lip; bare palm before rush',
    audioTell: 'hopper_palm_slap',
    nonDamageResolution: 'contained',
    resolutions: ['contained', 'evaded', 'defeated'],
    diagram: 'B09 White Dog: white handprints on hopper lip → 0.9 s pounce. Trigger empty conveyor or hanging bowl toward unused bin; close grille, take escape ladder, or break 2 side clasps (80 each).',
    asset: 'districts/boss_B09',
  },
  B10: {
    id: 'B10',
    name: 'The Wax Keeper',
    mission: 10,
    anchor: 'L3',
    tellTicks: 84, // 1.4 s raised vermilion sleeve
    slowScale: 1.4,
    visualTell: 'Vermilion sleeve lifts above desk; red rectangle flash',
    audioTell: 'customs_stamp_thud',
    nonDamageResolution: 'contained',
    resolutions: ['contained', 'defeated'],
    diagram: 'B10 Wax Keeper: vermilion sleeve up (1.4 s) → clear the tray. After missed stamp hits desk, place the docket to seal the record (or hunt/defeat).',
    asset: 'districts/boss_B10',
  },
};

export function createBossEncounter(bossId, opts = {}) {
  const spec = BOSS_SPECS[bossId];
  if (!spec) throw new Error('Unknown boss id: ' + bossId);
  const slower = Boolean(opts.slower);
  const tellDuration = Math.round(spec.tellTicks * (slower ? spec.slowScale : 1));
  const kitStock = opts.kitStock ?? 2;
  const cache = opts.cache ?? 1;
  const isPractice = Boolean(opts.isPractice);

  let inner;
  if (bossId === 'B03') inner = createUsherState(slower);
  else if (bossId === 'B04') inner = createRiggerState(slower, opts.s15Outcome ?? null);
  else if (bossId === 'B05') inner = createBathersState(slower);
  else if (bossId === 'B06') inner = createApronState(slower, opts.s09Outcome ?? null);
  else if (bossId === 'B07') inner = createCoupledState(slower, opts.crewBranch ?? 'A', opts.s05Outcome ?? null, opts.s06Outcome ?? null);
  else if (bossId === 'B08') inner = createChoirState({
    slower,
    m35Diversion: opts.m35Diversion,
    s23Outcome: opts.s23Outcome,
    s24Outcome: opts.s24Outcome,
    chairBranch: opts.chairBranch,
  });
  else if (bossId === 'B09') inner = createWhiteDogState(slower);
  else {
    inner = {
      id: bossId,
      phase: 1,
      telegraphTicks: tellDuration,
      staggered: false,
      routeSteps: 0,
      damageHp: bossId === 'B01' ? 240 : bossId === 'B02' ? 180 : 120,
      resolution: null,
    };
  }

  const enc = {
    id: bossId,
    phase: 1,
    ticks: 0,
    tellDuration,
    tellLeft: tellDuration,
    windowReady: false,
    failedAttempts: opts.failedAttempts ?? 0,
    showDiagram: (opts.failedAttempts ?? 0) >= 2,
    offerSlower: (opts.failedAttempts ?? 0) >= 3,
    slower,
    isPractice,
    rewardsAwarded: 0,
    kitStock,
    cache,
    lastSignal: spec.visualTell,
    lastAudio: spec.audioTell,
    waypointIndex: 0,
    accessibility: {
      muted: Boolean(opts.muted),
      noVibration: Boolean(opts.noVibration),
      noPowers: Boolean(opts.noPowers),
      interruptedRadio: Boolean(opts.interruptedRadio),
      injuredEscort: Boolean(opts.injuredEscort),
      powerLoss: Boolean(opts.powerLoss),
    },
    inner,
    checkpoints: [],
    resolution: null,
  };
  savePhaseCheckpoint(enc, 'phase_1_entry');
  return enc;
}

export function savePhaseCheckpoint(enc, objectiveState) {
  enc.checkpoints.push({
    boss: enc.id,
    phase: enc.phase,
    objectiveState,
    kitStock: enc.kitStock,
    remainingCache: enc.cache,
    tick: enc.ticks,
    inner: structuredClone(enc.inner),
    waypointIndex: enc.waypointIndex,
  });
}

export function restoreBossCheckpoint(enc) {
  const cp = enc.checkpoints.at(-1);
  if (!cp) return enc;
  enc.phase = cp.phase;
  enc.kitStock = cp.kitStock;
  enc.cache = cp.remainingCache;
  enc.inner = structuredClone(cp.inner);
  enc.waypointIndex = cp.waypointIndex;
  enc.tellLeft = enc.tellDuration;
  enc.windowReady = false;
  return enc;
}

export function recordBossFailure(enc) {
  enc.failedAttempts += 1;
  enc.showDiagram = enc.failedAttempts >= 2;
  enc.offerSlower = enc.failedAttempts >= 3;
  // Preserve prior phase progress & kit instead of resetting the district.
  restoreBossCheckpoint(enc);
  return {
    boss: enc.id,
    failedAttempts: enc.failedAttempts,
    showDiagram: enc.showDiagram,
    offerSlower: enc.offerSlower,
    diagram: enc.showDiagram ? BOSS_SPECS[enc.id].diagram : null,
  };
}

export function enableSlowerTells(enc) {
  if (!enc.offerSlower && enc.failedAttempts < 3) return false;
  const spec = BOSS_SPECS[enc.id];
  enc.slower = true;
  enc.tellDuration = Math.round(spec.tellTicks * spec.slowScale);
  enc.tellLeft = enc.tellDuration;
  if ('telegraphTicks' in enc.inner) enc.inner.telegraphTicks = enc.tellDuration;
  if ('reversalWarnTicks' in enc.inner) enc.inner.reversalWarnTicks = enc.tellDuration;
  return true;
}

export function stepBossEncounter(enc, playerMovedClear = false) {
  if (enc.resolution) return { event: 'resolved', resolution: enc.resolution };
  enc.ticks += 1;
  if (enc.tellLeft > 0) {
    enc.tellLeft -= 1;
    if (enc.tellLeft === 0) {
      enc.windowReady = true;
      // Trigger corresponding telegraph state inside the boss model.
      if (enc.id === 'B03') stepUsher(enc.inner, 'telegraph');
      else if (enc.id === 'B05') stepBathers(enc.inner, 'telegraph');
      else if (enc.id === 'B06') stepApron(enc.inner, 'telegraph');
      else if (enc.id === 'B07') stepCoupled(enc.inner, 'slack');
      else if (enc.id === 'B08') stepChoir(enc.inner, 'needle_fall');
      else if (enc.id === 'B09') stepWhiteDog(enc.inner, 'telegraph');
      else if (enc.id === 'B04') stepRigger(enc.inner, 'drop_miss');
      else enc.inner.staggered = true;
      return {
        event: playerMovedClear ? 'tell_dodged' : 'window_open',
        signal: BOSS_SPECS[enc.id].visualTell,
        audio: BOSS_SPECS[enc.id].audioTell,
      };
    }
    return { event: 'telegraphing', ticksLeft: enc.tellLeft };
  }
  return { event: 'window_open', signal: enc.lastSignal };
}

export function activeBossWaypoint(enc) {
  const wps = BOSS_SPECS[enc.id]?.waypoints;
  if (!wps?.length) return null;
  return wps[Math.min(enc.waypointIndex, wps.length - 1)];
}

export function bossEncounterActions(enc) {
  if (enc.resolution) return [];
  const i = enc.inner;
  switch (enc.id) {
    case 'B03': {
      const list = [];
      if (!i.railHit) list.push({ id: 'rail_hit', label: 'Guide dash into rail' });
      if (i.walkersCleared < 6) list.push({ id: 'move_mic', label: `Move live mic (${i.walkersCleared}/6 cleared)` });
      if (!i.stageCatches[0]) list.push({ id: 'catch_0', label: 'Trip stage catch 1' });
      if (!i.stageCatches[1]) list.push({ id: 'catch_1', label: 'Trip stage catch 2' });
      if (i.buckleHp[0] > 0) list.push({ id: 'hit_buckle_0', label: `Break left buckle (${i.buckleHp[0]} HP)` });
      if (i.buckleHp[1] > 0) list.push({ id: 'hit_buckle_1', label: `Break right buckle (${i.buckleHp[1]} HP)` });
      list.push({ id: 'evade', label: 'Evade through stage exit' });
      return list;
    }
    case 'B04': {
      const list = [];
      if (i.stuckTicks === 0 && i.phase === 1) list.push({ id: 'drop_miss', label: 'Bait hook drop (4 s stick)' });
      if (i.clanks < 2) list.push({ id: 'swap_deck', label: `Swap counterweight deck (${i.clanks}/2 clanks)` });
      list.push({ id: 'pull_brake', label: 'Pull brake over empty cradle (contain)' });
      if (i.pinHp > 0) list.push({ id: 'damage_pins', label: `Damage hook pins (${i.pinHp} HP)` });
      list.push({ id: 'safety_catch', label: i.catchAvailable ? 'Use S15 safety catch (evade)' : 'Manual safety catch (evade)' });
      return list;
    }
    case 'B05': {
      const list = [];
      if (!i.valvesTurned[0]) list.push({ id: 'valve_0', label: 'Turn drain valve 1' });
      if (!i.valvesTurned[1]) list.push({ id: 'valve_1', label: 'Turn drain valve 2' });
      if (i.valvesTurned[0] && i.valvesTurned[1]) {
        list.push({ id: 'drop_dividers', label: 'Drop lane dividers (contain)' });
        list.push({ id: 'drain_escape', label: 'Escape across drained pool (evade)' });
      }
      for (let idx = 0; idx < 3; idx++) {
        if (i.floatHp[idx] > 0) list.push({ id: `hit_float_${idx}`, label: `Break float ${idx + 1} (${i.floatHp[idx]} HP)` });
      }
      return list;
    }
    case 'B06': {
      const list = [];
      if (!i.baysCooled[0]) list.push({ id: 'cool_bay_0', label: 'Quench cooling bay 1' });
      if (!i.baysCooled[1]) list.push({ id: 'cool_bay_1', label: 'Quench cooling bay 2' });
      if (i.baysCooled[0] && i.baysCooled[1]) list.push({ id: 'close_outer_gate', label: 'Close outer gate (contain)' });
      if (i.rivetHp > 0) list.push({ id: 'hit_rivets', label: `Break rivet cluster (${i.rivetHp} HP)` });
      list.push({ id: 'crane_crossing', label: i.craneCoverAvailable ? 'Cross Bela’s crane (S09 evade)' : 'Overhead crane crossing (evade)' });
      return list;
    }
    case 'B07': {
      const list = [];
      if (!i.cableSlack) list.push({ id: 'slack', label: 'Wait for slack cable' });
      if (i.cableSlack && i.locksSet < i.locksRequired) {
        list.push({ id: 'set_lock', label: `Set ${i.brakeMode} brake lock (${i.locksSet}/${i.locksRequired})` });
      }
      if (i.onHandrail) list.push({ id: 'climb_handrail', label: 'Climb back from handrail' });
      if (i.locksSet >= i.locksRequired) list.push({ id: 'freight_hook', label: 'Catch cable in freight hook (contain)' });
      if (i.shackleHp[0] > 0) list.push({ id: 'hit_shackle_0', label: `Break shackle 1 (${i.shackleHp[0]} HP)` });
      if (i.shackleHp[1] > 0) list.push({ id: 'hit_shackle_1', label: `Break shackle 2 (${i.shackleHp[1]} HP)` });
      list.push({ id: 'uncouple_wagon', label: 'Uncouple test wagon (evade)' });
      return list;
    }
    case 'B08': {
      const list = [];
      if (!i.needleFalling && !i.liveHornCut) list.push({ id: 'needle_fall', label: 'Watch red needle drop' });
      if (i.needleFalling && !i.liveHornCut) list.push({ id: 'cut_live_horn', label: 'Cut live horn local feed' });
      if (i.liveHornCut && i.groupsAcross < 3) {
        list.push({ id: 'send_group_of_4', label: `Send group of 4 (${i.groupsAcross}/3 across)` });
      }
      if (i.groupsAcross === 3 && i.shuttersPassed < 2) {
        list.push({ id: 'pass_shutter', label: `Pass shutter with loose tape (${i.shuttersPassed}/2)` });
      }
      if (i.shuttersPassed === 2) list.push({ id: 'pull_stop_lever_contain', label: 'Pull stop lever in audible gap (contain)' });
      if (!i.highWalkway) list.push({ id: 'enter_high_walkway', label: 'Take high walkway (no ammo)' });
      if (i.highWalkway && i.liveHornCut) list.push({ id: 'pull_stop_lever_defeat', label: 'Cut feed from high walkway (defeat)' });
      return list;
    }
    case 'B09': {
      const list = [];
      if (!i.distantBark) list.push({ id: 'whistle', label: 'Whistle toward ridge kennel' });
      if (!i.luredToBin) {
        list.push({ id: 'lure_conveyor', label: 'Trigger empty conveyor lure' });
        list.push({ id: 'knock_bowl', label: 'Knock hanging bowl lure' });
      }
      if (i.luredToBin && !i.grilleClosed) list.push({ id: 'close_grille', label: 'Close hopper grille (contain)' });
      if (i.claspHp[0] > 0) list.push({ id: 'hit_clasp_0', label: `Break clasp 1 (${i.claspHp[0]} HP)` });
      if (i.claspHp[1] > 0) list.push({ id: 'hit_clasp_1', label: `Break clasp 2 (${i.claspHp[1]} HP)` });
      list.push({ id: 'escape_ladder', label: 'Take escape ladder (evade)' });
      return list;
    }
    default: {
      // B01, B02, B10 (already staged in rail-port.js; mirrored here for unified contract)
      return [
        { id: 'dodge_tell', label: 'Dodge tell & open punish window' },
        { id: 'advance_mechanic', label: `Advance ${enc.id} mechanism (${i.routeSteps}/2)` },
        ...(i.routeSteps >= 2 ? [{ id: 'contain', label: `Contain ${enc.id}` }] : []),
        { id: 'damage_weakpoint', label: `Strike weak point (${i.damageHp} HP)` },
      ];
    }
  }
}

export function performBossAction(enc, actionId) {
  if (enc.resolution) return { ok: false, reason: 'already_resolved', resolution: enc.resolution };
  const prevPhase = enc.phase;
  const i = enc.inner;
  if (actionId === 'missed_timing') {
    if (enc.id === 'B08') {
      const preserved = {
        liveHornCut: i.liveHornCut,
        groupsAcross: i.groupsAcross,
        shuttersPassed: i.shuttersPassed,
        tapeCarried: i.tapeCarried,
        highWalkway: i.highWalkway,
        waypointIndex: enc.waypointIndex,
      };
      stepChoir(i, 'missed_timing');
      const hint = recordBossFailure(enc);
      Object.assign(enc.inner, preserved, { needleFalling: false, priorGatesPreserved: true });
      enc.waypointIndex = preserved.waypointIndex;
      return { ok: true, ...hint };
    }
    return { ok: true, ...recordBossFailure(enc) };
  }
  if (enc.id === 'B03') stepUsher(i, actionId);
  else if (enc.id === 'B04') stepRigger(i, actionId);
  else if (enc.id === 'B05') stepBathers(i, actionId);
  else if (enc.id === 'B06') stepApron(i, actionId);
  else if (enc.id === 'B07') stepCoupled(i, actionId);
  else if (enc.id === 'B08') {
    stepChoir(i, actionId);
    // Advance physical gantry waypoint D4 -> D2 -> D1 as B08 progresses.
    if (i.liveHornCut && enc.waypointIndex < 1) enc.waypointIndex = 1;
    if (i.groupsAcross >= 3 && enc.waypointIndex < 2) enc.waypointIndex = 2;
  } else if (enc.id === 'B09') stepWhiteDog(i, actionId);
  else {
    if (actionId === 'dodge_tell') {
      i.staggered = true;
      enc.tellLeft = 0;
      enc.windowReady = true;
    } else if (actionId === 'advance_mechanic') {
      i.routeSteps += 1;
      i.phase = Math.min(3, 1 + i.routeSteps);
      enc.tellLeft = enc.tellDuration;
      enc.windowReady = false;
    } else if (actionId === 'contain' && i.routeSteps >= 2) {
      i.resolution = 'contained';
    } else if (actionId === 'damage_weakpoint') {
      const dmg = enc.id === 'B01' ? 120 : enc.id === 'B02' ? 90 : 60;
      i.damageHp = Math.max(0, i.damageHp - dmg);
      if (i.damageHp === 0) i.resolution = 'defeated';
    } else {
      return { ok: false, reason: 'invalid_action' };
    }
  }

  enc.phase = i.phase ?? enc.phase;
  if (enc.phase > prevPhase) {
    savePhaseCheckpoint(enc, `phase_${enc.phase}_reached`);
  }
  if (i.resolution) {
    enc.resolution = i.resolution;
    if (!enc.isPractice) enc.rewardsAwarded = 1;
  }
  return {
    ok: true,
    boss: enc.id,
    phase: enc.phase,
    resolution: enc.resolution,
    rewardsAwarded: enc.rewardsAwarded,
    waypoint: activeBossWaypoint(enc),
    priorGatesPreserved: enc.id === 'B08' ? Boolean(i.priorGatesPreserved) : true,
  };
}
